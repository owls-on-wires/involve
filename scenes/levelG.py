"""Level G scenes: the fast path (fast-path-plan.md; INVOLVE-GOAL.md, level G).

Rung G.1 - guides in the scene, their analytic queries, guides_on_mesh, the
design check, the exporter writing them:

    primitive_cases(delta, reach)
                         one tessellation per guide kind, each made with
                         involve.meshing at the deflection `delta`, and the
                         guide that describes it exactly: the unit tests
                         compare guides.query against proximity.MeshQuery
                         on the mesh over points within `reach` of it
    off_mesh(folder, offset)
                         a small scene whose one body carries a bore guide
                         `offset` off its mesh's bore (guides_on_mesh must
                         refuse it) - and the same at offset 0 (it passes)
    whole(variant, f0, guides, layout)
                         the whole r4 (or mk2) as the exporter writes a
                         design-check scene at extension f0: rung 4.4's
                         extend() settings (wraps, the even string lay, the
                         lay settle, the adaptive substep), held at rest -
                         the scene the design check and guides_on_mesh read

Every number in a primitive case comes from its arguments and the meshers'
own rules (a polygon's chord within `delta` of its circle); every number in
a whole-saber scene from mk2's exporter (level4.exporter()).
"""

import math
import os

import numpy as np

from level4 import EXTEND_ADAPTIVE, exporter


# ---------------------------------------------------------------------------
# Primitive tessellations (rung G.1 (b))
# ---------------------------------------------------------------------------
def sections_for(R, delta):
    """Polygon columns whose chord stands within `delta` of a circle of
    radius R (vertices on the circle): R (1 - cos(pi / n)) <= delta."""
    return int(math.ceil(math.pi / math.acos(1.0 - delta / R)))


def arc_steps(rho, span, delta):
    """Segments of an arc of radius rho over `span` rad whose chords stand
    within `delta` of it."""
    return max(1, int(math.ceil(span / (2.0 * math.acos(1.0 - delta / rho)))))


def _revolve(rows, n):
    from involve import meshing
    tm = meshing.revolve_rows(rows, n)
    assert tm.is_watertight and tm.is_volume
    return tm


def primitive_cases(delta, reach):
    """[{name, mesh (trimesh, m), guide (dict), region (a test-point rule),
    tol}] - every guide kind on a mesh of the same primitive at deflection
    `delta`.  `region(G)` gives the points to compare at: on the patch at
    least `reach` from its boundary, offset along its normal by up to
    `reach` either side (into free space and into the material).  `tol`
    {sd, normal (rad)} - the tessellation's own error: the deflection, and
    the polygon's half-angle (the facets' normals turn by up to that from
    the surface's).  Sizes are those of mk2's parts (a few mm) but any
    would do: each comparison is held to the deflection it was meshed at."""
    out = []
    # cylinder (outside) and bore (inside): a tube with walls of both
    R, h = 4e-3, 6e-3
    n = sections_for(R + 1e-3, delta)
    tube = _revolve([(R, 0.0), (R + 1e-3, 0.0), (R + 1e-3, h), (R, h)], n)
    half = math.pi / sections_for(R, delta)
    out.append({"name": "bore", "mesh": tube, "guide": {"kind": "bore", "point": [0, 0, 0], "axis": [0, 0, 1],
                                                          "radius": R, "z0": 0.0, "z1": h},
                "tol": {"sd": delta, "normal": half}})
    out.append({"name": "cylinder", "mesh": tube, "guide": {"kind": "cylinder", "point": [0, 0, 0],
                                                              "axis": [0, 0, 1], "radius": R + 1e-3, "z0": 0.0,
                                                              "z1": h, "a0": 0.4, "a1": 2.9},
                "tol": {"sd": delta, "normal": math.pi / n}})
    # a straight fillet: the same tube's outside about its own axis, over a
    # quarter (the straight-edge form of `edge`: radius_major 0)
    out.append({"name": "edge_straight", "mesh": tube,
                "guide": {"kind": "edge", "point": [0, 0, 0], "axis": [0, 0, 1], "radius_major": 0.0,
                          "radius_minor": R + 1e-3, "z0": 0.0, "z1": h, "b0": -0.3, "b1": math.pi / 2 - 0.3},
                "tol": {"sd": delta, "normal": math.pi / n}})
    # a hole's rim rounded at rho (the torus patch), and a hole's sharp rim
    rh, rho, W, H = 1.0e-3, 0.5e-3, 2.0e-3, 3.0e-3
    k = arc_steps(rho, math.pi / 2, delta)
    arc = [(rh + rho + rho * math.cos(t), H - rho + rho * math.sin(t))
           for t in np.linspace(math.pi / 2, math.pi, k + 1)]
    n2 = sections_for(rh + W, delta)
    rim = _revolve([(rh, 0.0), (rh + W, 0.0), (rh + W, H)] + arc + [(rh, 0.0 + 1e-9)][:0], n2)
    out.append({"name": "edge_torus", "mesh": rim,
                "guide": {"kind": "edge", "point": [0, 0, H - rho], "axis": [0, 0, 1], "radius_major": rh + rho,
                          "radius_minor": rho, "b0": math.pi / 2, "b1": math.pi},
                "tol": {"sd": delta, "normal": max(math.pi / sections_for(rh, delta),
                                                   math.pi / 2 / k)}})
    sharp = _revolve([(rh, 0.0), (rh + W, 0.0), (rh + W, H), (rh, H)], n2)
    out.append({"name": "edge_sharp", "mesh": sharp,
                "guide": {"kind": "edge", "point": [0, 0, H], "axis": [0, 0, 1], "radius_major": rh,
                          "radius_minor": 0.0, "b0": 0.0, "b1": 0.0},
                "tol": {"sd": delta, "normal": None}})
    # a drum groove: grooved_band with one helix, as mk2's exporter meshes
    # its drum (rows and columns each held to half the deflection, so the
    # quads' two directions together stay within it)
    out.append(helix_case(delta))
    # an aperture: a plate with a hole (the plane outside the hole), and the
    # plate's top as an annular face sector
    rin, rout, t = 0.43e-3, 2.5e-3, 1.0e-3
    n3 = sections_for(rout, delta)
    plate = _revolve([(rin, 0.0), (rout, 0.0), (rout, t), (rin, t)], n3)
    out.append({"name": "aperture", "mesh": plate,
                "guide": {"kind": "aperture", "point": [0, 0, t], "normal": [0, 0, 1], "radius": rin,
                          "radius_out": rout},
                "tol": {"sd": delta, "normal": math.pi / sections_for(rin, delta)}})
    out.append({"name": "face_annulus", "mesh": plate,
                "guide": {"kind": "face", "point": [0, 0, t], "normal": [0, 0, 1], "radius_in": rin,
                          "radius_out": rout, "a0": 0.2, "a1": 2.0},
                "tol": {"sd": delta, "normal": 0.0}})
    import trimesh
    box = trimesh.creation.box(extents=[4e-3, 3e-3, 2e-3])
    out.append({"name": "face_rect", "mesh": box,
                "guide": {"kind": "face", "point": [0, 0, 1e-3], "normal": [0, 0, 1], "u": [1, 0, 0],
                          "u0": -2e-3, "u1": 2e-3, "v0": -1.5e-3, "v1": 1.5e-3},
                "tol": {"sd": delta, "normal": 0.0}})
    out += rim_cases(delta)
    return out


def rim_cases(delta):
    """The two rims mk2's holes make, each tessellated as the exporter
    tessellates a part (CadQuery, then scene._tessellate at its deflection,
    `delta` - asserted to be the exporter's): `rim_plane`, a hole slanted
    8.5 deg (the bulkhead's string holes' slant) through a plate, its rim
    at the plate's top an ellipse; `rim_cylinder`, a radial hole through a
    tube's wall, its rim at the bore a saddle curve (a section's top hole,
    A's 8 mm bore and 0.8 mm hole).  Each with `wedge(points)`: the two
    faces' outward normals at rim points (the hole's wall: toward the
    hole's axis; the surface's), between which a point's nearest feature
    is the rim."""
    import cadquery as cq
    ex = exporter()
    assert abs(ex.mesh_deflection() * 1e-3 - delta) < 1e-15
    mm = 1e-3
    out = []

    def mesh(shape):
        tm = ex._tessellate(shape)
        tm.apply_scale(mm)
        return tm
    # a slanted hole through a plate
    a, t, tilt = 0.43, 1.0, math.radians(8.5)
    u = np.array([math.sin(tilt), 0.0, math.cos(tilt)])
    p0 = np.array([0.0, 0.0, t]) - u * (t / u[2] + 0.5)     # from below the plate, through (0, 0, t) at the top
    plate = cq.Workplane("XY").box(4.0, 4.0, t, centered=(True, True, False))
    hole = cq.Solid.makeCylinder(a, t / u[2] + 1.0, cq.Vector(*p0), cq.Vector(*u))
    g = {"kind": "rim", "point": [0.0, 0.0, t * mm], "axis": u.tolist(), "radius": a * mm,
         "surface": {"type": "plane", "point": [0.0, 0.0, t * mm], "normal": [0.0, 0.0, 1.0]}}

    def wedge_plane(G, X):
        q = X - G["p"]
        er = q - (q @ G["ax"])[:, None] * G["ax"]
        er /= np.linalg.norm(er, axis=1)[:, None]
        return -er, np.broadcast_to(np.array([0.0, 0.0, 1.0]), X.shape)
    out.append({"name": "rim_plane", "mesh": mesh(plate.cut(cq.Workplane("XY").add(hole)).val()), "guide": g,
                "wedge": wedge_plane, "tol": {"sd": delta, "normal": None}})
    # a radial hole through a tube, its rim at the bore
    Ri, Ro, H, a2 = 8.0, 9.0, 4.0, 0.4
    tube = cq.Workplane("XY").circle(Ro).circle(Ri).extrude(H)
    hole = cq.Solid.makeCylinder(a2, Ro - Ri + 2.0, cq.Vector(Ri - 1.0, 0, H / 2), cq.Vector(1, 0, 0))
    g = {"kind": "rim", "point": [Ri * mm, 0.0, H / 2 * mm], "axis": [1.0, 0.0, 0.0], "radius": a2 * mm,
         "ref": [0.0, 1.0, 0.0],
         "surface": {"type": "cylinder", "point": [0.0, 0.0, 0.0], "axis": [0.0, 0.0, 1.0], "radius": Ri * mm}}

    def wedge_cyl(G, X):
        q = X - G["p"]
        er = q - (q @ G["ax"])[:, None] * G["ax"]
        er /= np.linalg.norm(er, axis=1)[:, None]
        rad = X * np.array([1.0, 1.0, 0.0])
        rad /= np.linalg.norm(rad, axis=1)[:, None]
        return -er, -rad                               # into the hole; into the bore (toward the tube's axis)
    out.append({"name": "rim_cylinder", "mesh": mesh(tube.cut(cq.Workplane("XY").add(hole)).val()), "guide": g,
                "wedge": wedge_cyl, "tol": {"sd": delta, "normal": None}})
    return out


def helix_case(delta):
    """mk2's barrel groove (r4's layout: winding radius, pitch, the groove's
    cutter radius and depth, the cord's diameter) on a short drum, meshed
    by involve.meshing.grooved_band at `delta`, and its helix guide - the
    cutter's centre line at r_w + rho - d / 2 (meshing.groove_profile's
    convention: the RESTING cord centre on r_w) and the groove's angular
    extent below the crest (groove_profile's a_e)."""
    from involve import meshing
    ex = exporter()
    L = ex.layout("r4")
    p = L.p
    mm = 1e-3
    r_w, pitch, rho, d, depth = L.r_w * mm, p.drum_groove_pitch * mm, p.drum_groove_radius * mm, \
        p.string_diameter * mm, p.drum_groove_depth * mm
    _, Rg, Rc, w = meshing.groove_profile(r_w, pitch, rho, depth, d, 16)
    a_e = math.pi / 2 if Rc >= Rg else math.acos((Rg - Rc) / rho)
    z0, z1 = 1.0e-3, 1.0e-3 + 4.5 * pitch
    groove = {"r_w": r_w, "pitch": pitch, "groove_radius": rho, "diameter": d, "hand": -1, "phase": 0.3,
              "z0": z0, "z1": z1}
    # The band is a height field r(theta, z) (grooved_band): between rows
    # dz apart its error on the groove's wall at angle beta from the floor
    # is dz^2 / (8 rho cos^3 beta) (the wall's r'' along z), which grows
    # without bound toward the equator, where the wall stands vertical.
    # The rows are set to hold half the deflection up to the wall angle
    # the comparison is made over (HELIX_TEST_BETA); the columns' share
    # (the groove's shift between columns, pitch / n) is three orders
    # under it at n columns.
    n = sections_for(Rc, delta / 2)
    dz = math.sqrt(8 * rho * math.cos(HELIX_TEST_BETA) ** 3 * delta / 2)
    top = z1 + 1.0e-3
    band = meshing.grooved_band([(0.0, top, Rc)], [groove], n, dz, max_row=dz)
    rb = 2e-3
    tm = _revolve([(rb, 0.0)] + band + [(rb, top)], n)
    g = {"kind": "helix", "point": [0, 0, 0], "axis": [0, 0, 1], "radius": Rg, "pitch": pitch, "hand": -1,
         "phase": 0.3, "z0": z0, "z1": z1, "groove_radius": rho, "extent": a_e}
    half = max(math.pi / n, math.acos(1.0 - (delta / 2) / rho))
    return {"name": "helix", "mesh": tm, "guide": g, "tol": {"sd": delta, "normal": 2 * half},
            "cord": {"r_w": r_w, "r": d / 2}, "test_extent": HELIX_TEST_BETA}


# The groove wall's angle from the floor up to which the helix case's mesh
# holds the deflection (helix_case): a cord in its groove bears on the floor
# and, fleeting, on the wall beside it - at r4's fleet angles (a few deg)
# well under this; up to the crest a meshed groove is coarser than its
# deflection, the guide exact.
HELIX_TEST_BETA = math.radians(60.0)


# ---------------------------------------------------------------------------
# guides_on_mesh's refusal (rung G.1 (c))
# ---------------------------------------------------------------------------
def off_mesh(folder, offset, delta, spacing):
    """A scene with one fixed tube (mesh at deflection `delta`) carrying a
    bore guide whose radius is the tube's bore plus `offset`; no cables.
    The scene declares mesh_deflection = delta."""
    from involve import Scene
    os.makedirs(folder, exist_ok=True)
    R, h = 4e-3, 6e-3
    tm = _revolve([(R, 0.0), (R + 1e-3, 0.0), (R + 1e-3, h), (R, h)], sections_for(R + 1e-3, delta))
    tm.export(os.path.join(folder, "tube.stl"))
    sc = Scene()
    sc.add_body(name="tube", kind="fixed", mesh="tube.stl",
                guides=[{"kind": "bore", "name": "bore", "point": [0, 0, 0], "axis": [0, 0, 1],
                         "radius": R + offset, "z0": 0.5e-3, "z1": h - 0.5e-3}])
    sc.mesh_deflection = delta
    sc.solver.spacing = spacing
    sc.save(os.path.join(folder, "scene.json"))
    return sc.path


# ---------------------------------------------------------------------------
# The whole saber, as a design-check scene (rung G.1 (c) - (e))
# ---------------------------------------------------------------------------
def whole(variant=None, f0=0.0, guides=True, layout="r4", hold=0.005):
    """The exporter's design-check scene of `layout` (r4: the whole of it)
    with `variant` at extension f0, at rest for `hold` s: rung 4.4's
    extend() settings (wraps on, the strings' even lay, the lay settle,
    the adaptive substep at EXTEND_ADAPTIVE), `guides` written.  Returns
    (scene path, the exporter's expected())."""
    ex = exporter()
    kw = {"sections": 4} if layout == "r4" else {}
    name = f"G1_{layout}_f{f0:g}_{variant}" + ("" if guides else "_noguides")
    return ex.export(layout, f0=f0, tier=1, drive="angle", hold=hold, variant=variant, adaptive=EXTEND_ADAPTIVE,
                     wrap=True, name=name, design=True, guides=guides, **kw)


# ---------------------------------------------------------------------------
# Rung G.2: the calibration cases on guides
# ---------------------------------------------------------------------------
# Each generator below builds the ladder's own scene (level1 / level2 /
# level4, the same arguments, the same answer) and gives its body the
# guides that describe the part the mesh was tessellated from - every
# dimension from the generator's own arguments, the mesh kept (rendering,
# body-body contact, guides_on_mesh, which proves every guide lies on it
# within twice the mesh's deflection).  The cord then contacts the guides,
# not the facets (_guide_contact); the answer is the mesh version's,
# unchanged, and the test holds it to the mesh version's tolerance.

def polygon_deflection(R, sections):
    """The deflection of a regular `sections`-gon with its vertices on a
    circle of radius R: its chords' sagitta, R (1 - cos(pi / n))."""
    return R * (1.0 - math.cos(math.pi / sections))


def with_guides(sc, path, guides, deflection):
    """`sc` with `guides` ({body name: [guide, ...]}) on its bodies and
    mesh_deflection set, saved to `path` (its meshes beside it, as
    before).  Returns sc."""
    for b in sc.bodies:
        if b.name in guides:
            b.guides = list(guides[b.name])
    sc.mesh_deflection = float(deflection)
    sc.save(path)
    return sc


def capstan(folder, **kw):
    """Rung 1.2's capstan (level1.capstan, the same arguments and answer)
    on a cylinder guide: the mesh's own cylinder (trimesh.creation.cylinder,
    axis z, centred, `radius`, the height the generator chose), its lateral
    face as a `cylinder` guide over its whole height."""
    import level1
    import trimesh
    sc, ans = level1.capstan(folder, **kw)
    tm = trimesh.load(os.path.join(folder, "cylinder.stl"))
    radius = float(kw.get("radius", 0.02))
    z0, z1 = float(tm.bounds[0][2]), float(tm.bounds[1][2])
    sections = int(kw.get("sections", 1024))
    g = {"kind": "cylinder", "name": "drum", "point": [0.0, 0.0, 0.0], "axis": [0.0, 0.0, 1.0],
         "radius": radius, "z0": z0, "z1": z1}
    with_guides(sc, os.path.join(folder, "capstan_g.json"), {"cylinder": [g]}, polygon_deflection(radius, sections))
    return sc, ans


def apothem_deflection(R, sections):
    """The deflection of a regular `sections`-gon whose FLATS are on a
    circle of radius R (meshing.revolve, level1.holed_plate): its vertices
    stand R (1 / cos(pi / n) - 1) outside the circle."""
    return R * (1.0 / math.cos(math.pi / sections) - 1.0)


# A mesh of flat faces stands on its planes exactly; its guides are then
# off it only by the rounding of the coordinates written to the STL
# (float32: ~6e-8 of a coordinate, 3 nm at the lip's 40 mm).  The deflection
# such a scene declares: 10 nm, above that rounding and far below anything
# the ladder measures.
FLAT_DEFLECTION = 1e-8


def pulley(folder, **kw):
    """Rung 1.1's pulley (level1.pulley) on a cylinder guide: the mesh's
    cylinder (pulley_cylinder: trimesh's, vertices on `radius`, ten cord
    diameters long, centred, axis z)."""
    import level1
    sc, ans = level1.pulley(folder, **kw)
    radius = float(kw.get("radius", 0.02))
    half = 5 * float(kw.get("diameter", 1e-3))
    g = {"kind": "cylinder", "name": "pulley", "point": [0.0, 0.0, 0.0], "axis": [0.0, 0.0, 1.0],
         "radius": radius, "z0": -half, "z1": half}
    with_guides(sc, os.path.join(folder, "pulley_g.json"), {"cylinder": [g]},
                polygon_deflection(radius, int(kw.get("sections", 4096))))
    return sc, ans


def _holed_plate_guides(R_h, radius_out, thickness, name):
    """A holed_plate's guides (level1: hole axis z, faces at +-thickness/2):
    its two faces as apertures (the hole's cylinder free space), the
    hole's wall as a bore."""
    h = thickness / 2
    return [{"kind": "aperture", "name": f"{name}_bottom", "point": [0.0, 0.0, -h], "normal": [0.0, 0.0, -1.0],
             "radius": R_h, "radius_out": radius_out},
            {"kind": "bore", "name": f"{name}_hole", "point": [0.0, 0.0, -h], "axis": [0.0, 0.0, 1.0],
             "radius": R_h, "z0": 0.0, "z1": thickness},
            {"kind": "aperture", "name": f"{name}_top", "point": [0.0, 0.0, h], "normal": [0.0, 0.0, 1.0],
             "radius": R_h, "radius_out": radius_out}]


def knot(folder, hole_d=1.2, **kw):
    """Rung 1.5's knot (level1.knot) on aperture guides: the plate's two
    faces round the hole (the bead stops on the bottom one's rim; a
    particle, and a bead that fits, pass) and the hole's wall."""
    import level1
    sc, ans = level1.knot(folder, hole_d=hole_d, **kw)
    sections = int(kw.get("sections", 64))
    radius_out = float(kw.get("radius_out", 5e-3))
    gs = _holed_plate_guides(ans["R_h"], radius_out, ans["thickness"], "plate")
    with_guides(sc, os.path.join(folder, "knot_g.json"), {"plate": gs}, apothem_deflection(radius_out, sections))
    return sc, ans


def lip(folder, **kw):
    """Rung 1.4's lip (level1.lip) on guides: the lip's sharp edge (an
    `edge` of radius 0 along the world y axis, over the 90 deg - 2 clear
    wedge's cone of normals) and the two faces either side of it
    (rectangles), every dimension from level1.wall_prism's."""
    import level1
    sc, ans = level1.lip(folder, **kw)
    diameter = float(kw.get("diameter", 0.36e-3))
    c = math.radians(float(kw.get("clear_deg", 5.0)))
    t = float(kw.get("thickness", 0.5e-3))
    depth = float(kw.get("wall_depth", 5e-3))
    length = kw.get("wall_length") or 40 * diameter
    h = length / 2
    n_out = np.array([math.cos(c), 0.0, -math.sin(c)])
    n_top = np.array([-math.sin(c), 0.0, math.cos(c)])
    # angles about +y from +x (guides.default_ref): e_r(b) = cos b x - sin b z;
    # the edge's normals run from the top face's (b = -(pi/2 + c)) to the outer face's (b = c)
    gs = [{"kind": "edge", "name": "lip", "point": [0.0, -h, 0.0], "axis": [0.0, 1.0, 0.0], "ref": [1.0, 0.0, 0.0],
           "radius_major": 0.0, "radius_minor": 0.0, "z0": 0.0, "z1": length, "b0": -(math.pi / 2 + c), "b1": c},
          {"kind": "face", "name": "outer", "point": [0.0, 0.0, 0.0], "normal": list(n_out), "u": [0.0, 1.0, 0.0],
           "u0": -h, "u1": h, "v0": -depth, "v1": 0.0},
          {"kind": "face", "name": "top", "point": [0.0, 0.0, 0.0], "normal": list(n_top), "u": [0.0, 1.0, 0.0],
           "u0": -h, "u1": h, "v0": 0.0, "v1": t / math.cos(2 * c)}]
    assert np.allclose(n_out, ans["n_out"]) and np.allclose(n_top, ans["n_top"])
    with_guides(sc, os.path.join(folder, "lip_g.json"), {"wall": gs}, FLAT_DEFLECTION)
    return sc, ans


def hang(folder, **kw):
    """Rung 2.3's hang (level2.hang) on guides: the bobbin's (level2.bobbin,
    a revolve: flats on every radius) top face round the neck and the
    neck's bottom (the shoulder the bead seats on) as apertures, the neck
    and the counterbore as bores, its outside as a cylinder and its bottom
    face as an annulus."""
    import level2
    sc, ans = level2.hang(folder, **kw)
    d = float(kw.get("diameter", 0.36e-3))
    R_h = float(kw.get("hole_d", 1.2)) * d / 2
    R_o = float(kw.get("radius_out", 8e-3))
    H = float(kw.get("height", 16e-3))
    neck = float(kw.get("neck", 1e-3))
    R_b = float(kw.get("radius_bore", 3e-3))
    z = [0.0, 0.0, 1.0]
    gs = [{"kind": "aperture", "name": "top", "point": [0.0, 0.0, 0.0], "normal": z, "radius": R_h, "radius_out": R_o},
          {"kind": "bore", "name": "neck", "point": [0.0, 0.0, -neck], "axis": z, "radius": R_h, "z0": 0.0,
           "z1": neck},
          {"kind": "aperture", "name": "shoulder", "point": [0.0, 0.0, -neck], "normal": [0.0, 0.0, -1.0],
           "radius": R_h, "radius_out": R_b},
          {"kind": "bore", "name": "counterbore", "point": [0.0, 0.0, -H], "axis": z, "radius": R_b, "z0": 0.0,
           "z1": H - neck},
          {"kind": "cylinder", "name": "outside", "point": [0.0, 0.0, -H], "axis": z, "radius": R_o, "z0": 0.0,
           "z1": H},
          {"kind": "face", "name": "bottom", "point": [0.0, 0.0, -H], "normal": [0.0, 0.0, -1.0], "radius_in": R_b,
           "radius_out": R_o}]
    with_guides(sc, os.path.join(folder, "hang_g.json"), {"bobbin": gs},
                apothem_deflection(R_o, int(kw.get("sections", 64))))
    return sc, ans


def tackle(folder, **kw):
    """Rung 2.7's tackle (level2.tackle) on a cylinder guide: the block is
    rung 1.1's cylinder (pulley_cylinder)."""
    import level2
    sc, ans = level2.tackle(folder, **kw)
    radius = float(kw.get("radius", 0.02))
    half = 5 * float(kw.get("diameter", 1e-3))
    g = {"kind": "cylinder", "name": "sheave", "point": [0.0, 0.0, 0.0], "axis": [0.0, 0.0, 1.0],
         "radius": radius, "z0": -half, "z1": half}
    with_guides(sc, os.path.join(folder, "tackle_g.json"), {sc.bodies[0].name: [g]},
                polygon_deflection(radius, int(kw.get("sections", 4096))))
    return sc, ans


def collar_tackle(folder, **kw):
    """Rung 2.8's collar tackle (level2.collar_tackle) on guides: the slot's
    floor (a cylinder), its two walls (annular faces facing into the slot),
    the rims where the walls meet the collar's outside (sharp circular
    edges, radius_minor 0, over the quarter turn of normals between the
    wall's and the outside's) and the collar's outside either side of the
    slot (cylinders) - every dimension the generator's (its answer)."""
    import level2
    sc, ans = level2.collar_tackle(folder, **kw)
    R_f, R_o = ans["radius_floor"], ans["radius_collar"]
    hw, hl = ans["slot_width"] / 2, ans["tube_length"] / 2
    z = [0.0, 0.0, 1.0]
    gs = [{"kind": "cylinder", "name": "floor", "point": [0.0, 0.0, -hw], "axis": z, "radius": R_f, "z0": 0.0,
           "z1": 2 * hw},
          {"kind": "face", "name": "wall_hi", "point": [0.0, 0.0, hw], "normal": [0.0, 0.0, -1.0], "radius_in": R_f,
           "radius_out": R_o},
          {"kind": "face", "name": "wall_lo", "point": [0.0, 0.0, -hw], "normal": z, "radius_in": R_f,
           "radius_out": R_o},
          {"kind": "edge", "name": "rim_hi", "point": [0.0, 0.0, hw], "axis": z, "radius_major": R_o,
           "radius_minor": 0.0, "b0": -math.pi / 2, "b1": 0.0},
          {"kind": "edge", "name": "rim_lo", "point": [0.0, 0.0, -hw], "axis": z, "radius_major": R_o,
           "radius_minor": 0.0, "b0": 0.0, "b1": math.pi / 2},
          {"kind": "cylinder", "name": "outside_hi", "point": [0.0, 0.0, hw], "axis": z, "radius": R_o, "z0": 0.0,
           "z1": hl - hw},
          {"kind": "cylinder", "name": "outside_lo", "point": [0.0, 0.0, -hl], "axis": z, "radius": R_o, "z0": 0.0,
           "z1": hl - hw}]
    with_guides(sc, os.path.join(folder, "collar_g.json"), {sc.bodies[0].name: gs},
                apothem_deflection(R_o, int(kw.get("sections", 4096))))
    return sc, ans


def drum(folder, **kw):
    """Rung 2.4's drum (level2.drum, the same arguments: rung 2.5's short
    zone and reversed hand too) on guides: the drum's groove as ONE helix
    guide with its crest - the cutter's centre line (meshing.groove_profile:
    Rg, the cutter's rho; the groove's centre z0 .. z1, its hand), the
    tube to its equator (or to the crest, if that is lower), the straight
    walls above, and the land at the crest's radius Rc over the barrel
    between its flat ends (the plain periods at either end included) - and
    the fairlead ring as a torus `edge` (trimesh's torus: major
    hole_d d / 2 + ring_radius, minor ring_radius, axis z).  Nothing
    holds the cord in the groove but this geometry: whether it stays there
    (cable_off_groove, Body.grooves, a monitor's parameter as before) is
    measured, not guarded."""
    import level2
    import trimesh
    from involve.meshing import groove_profile
    sc, ans = level2.drum(folder, **kw)
    d = ans["diameter"]
    rho = float(kw.get("groove_radius", 0.21e-3))
    arc = int(kw.get("arc_segments", 17))
    _, Rg, Rc, w = groove_profile(ans["r_w"], ans["pitch"], rho, float(kw.get("groove_depth", 0.20e-3)), d, arc)
    ext = math.pi / 2 if Rc >= Rg else math.acos((Rg - Rc) / rho)
    gr = sc.bodies[0].grooves[0]
    za, zb = sorted((float(gr["z0"]), float(gr["z1"])))
    n_cut = ans["n_cut"]
    zb = za + n_cut * ans["pitch"]
    sections = int(kw.get("sections", 1024))
    # the groove stops square across at its ends between two of the mesh's
    # columns (meshing.helix_groove_radius), and the triangles there span
    # the cut and the uncut barrel: the guide's tube stops two columns
    # short of each end (as mk2's _drum_guides), its phase moved to match
    trim = 2.0 / sections
    dz = ans["pitch"] * trim
    phase = ans["hand"] * 2 * math.pi * trim
    tm = trimesh.load(os.path.join(folder, "drum.stl"))
    g = {"kind": "helix", "name": "groove", "point": [0.0, 0.0, 0.0], "axis": [0.0, 0.0, 1.0], "ref": [1.0, 0.0, 0.0],
         "radius": Rg, "pitch": ans["pitch"], "hand": ans["hand"], "phase": phase, "z0": za + dz, "z1": zb - dz,
         "groove_radius": rho, "extent": ext, "crest": Rc, "crest_z0": float(tm.bounds[0][2]),
         "crest_z1": float(tm.bounds[1][2])}
    ring_r = float(kw.get("ring_radius", 0.5e-3))
    R_ring = float(kw.get("hole_d", 3.0)) * d / 2 + ring_r
    fl = {"kind": "edge", "name": "ring", "point": [0.0, 0.0, 0.0], "axis": [0.0, 0.0, 1.0], "radius_major": R_ring,
          "radius_minor": ring_r}
    ring_sections = int(kw.get("ring_sections", 256))
    # the deflections: the drum's columns on its crest's circle (vertices
    # on the profile), its groove's arc chords (arc segments over the
    # floor, groove_profile), and the ring's two polygons (trimesh's torus:
    # vertices on the torus)
    a_arc = 2 * ext / max(arc - 1, 1)
    defl = max(polygon_deflection(Rc, sections) + rho * (1 - math.cos(a_arc / 2)),
               polygon_deflection(R_ring + ring_r, ring_sections) + polygon_deflection(ring_r, 64))
    with_guides(sc, os.path.join(folder, "drum_g.json"), {"drum": [g], "fairlead": [fl]}, defl)
    ans = dict(ans, guide=g)
    return sc, ans


def saddle(folder, **kw):
    """Rung 4.3b's calibration (level4.saddle, the same arguments) on B's
    guides: the web's base fillets as the straight `edge`s mk2 cuts them
    as, its walls and base as faces (the exporter's saddle(guides=True))."""
    import level4
    return level4.saddle(folder, guides=True, **kw)


def tackle43c(**kw):
    """Rung 4.3c's tackle (level4.tackle, the same arguments) on the
    guided A-B-C subset (export(guides=True))."""
    import level4
    return level4.tackle(guides=True, **kw)
