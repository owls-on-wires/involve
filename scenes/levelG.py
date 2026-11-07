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
def whole(variant="fairleads", f0=0.0, guides=True, layout="r4", hold=0.005):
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
