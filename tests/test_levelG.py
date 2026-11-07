"""Level G: the fast path (out/fast-path-plan.md; INVOLVE-GOAL.md, level G).

Rung G.1 - guides in the scene, their analytic queries (guides.py, NumPy and
Warp), check.guides_on_mesh, the design check (design.py) and mk2's exporter
writing them.  All on the CPU.

The guides' unit tests (test_G_1_guide_*): each kind of guide against a
tessellation of the same primitive made with involve.meshing at the
deflection mk2's exporter meshes at (scene.mesh_deflection()), queried by
proximity.MeshQuery (exact queries on the triangles) over random points
within WRAP_REACH cord radii of the patch, into free space and into the
material: the signed distances agree within that deflection (the
tessellation's own error: its chords stand within it of the surface), with
the same sign wherever either is further than it from the surface, and the
outward directions within the polygon's half-angle (a facet's normal turns
that far from the surface's) plus the angle the deflection subtends at the
point.
"""

import math
import os

import numpy as np
import pytest

from involve import guides as G
from involve.proximity import MeshQuery

import levelG
from level4 import exporter

OUT = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "out", "levelG")
N_POINTS = 1500


def _delta():
    """The deflection mk2's exporter meshes at (m)."""
    return exporter().mesh_deflection() * 1e-3


def _reach():
    """WRAP_REACH cord radii of r4's string (m): the distance within which
    the solver ever asks a body where its surface is."""
    from involve import solver
    ex = exporter()
    return float(solver.WRAP_REACH) * ex.layout("r4").p.string_diameter / 2 * 1e-3


@pytest.fixture(scope="module")
def cases():
    return {c["name"]: c for c in levelG.primitive_cases(_delta(), _reach())}


def _shrunk(g, m):
    """The guide `g` with every range pulled in by `m` (m of surface) at
    each end: test points over its interior only - near a patch's boundary
    the mesh's nearest feature is another face of the part, which no guide
    claims to be."""
    g = dict(g)
    if "z0" in g and g["kind"] != "helix":
        g["z0"], g["z1"] = g["z0"] + m, g["z1"] - m
    R = {"cylinder": g.get("radius"), "bore": g.get("radius"),
         "edge": (g.get("radius_major") or 0) + (g.get("radius_minor") or 0),
         "face": g.get("radius_out")}.get(g["kind"])
    if "a0" in g and R:
        g["a0"], g["a1"] = g["a0"] + m / R, g["a1"] - m / R
    if g["kind"] == "edge" and g.get("radius_minor") and g["b1"] > g["b0"]:
        if g.get("radius_major"):
            db = min(m / g["radius_minor"], (g["b1"] - g["b0"]) / 4)
            g["b0"], g["b1"] = g["b0"] + db, g["b1"] - db
    if g["kind"] == "face":
        if "u0" in g:
            g.update(u0=g["u0"] + m, u1=g["u1"] - m, v0=g["v0"] + m, v1=g["v1"] - m)
        else:
            g.update(radius_in=g["radius_in"] + m, radius_out=g["radius_out"] - m)
    if g["kind"] == "aperture":
        g.update(radius=g["radius"] + m, radius_out=g["radius_out"] - m)
    if g["kind"] == "helix":
        # the groove's turns within reach of its ends (where the mesh's
        # groove stops square across) are not compared
        k = math.ceil((m + g["groove_radius"]) / g["pitch"])
        g["z0"], g["z1"] = g["z0"] + k * g["pitch"], g["z1"] - k * g["pitch"]
        g["extent"] = levelG.HELIX_TEST_BETA
    return g


def _points(case, reach, rng, n=N_POINTS):
    """Random points within `reach` of the case's patch interior: a random
    sample of the patch moved along its normal by t in [-reach, reach]
    (into the material and into free space) - for the helix t only up to
    the cutter's radius on the free side (past the centre line another
    part of the groove is nearer), for a sharp edge along the outward
    wedge between its two faces' normals."""
    g = _shrunk(case["guide"], reach)
    C = G.compile_guide(g)
    X, N = G.sample(C, reach / (64 if "wedge" in case else 8))     # a rim is a curve: sampled finer
    k = rng.choice(len(X), size=min(n, len(X)), replace=False)
    X, N = X[k], N[k]
    if "wedge" in case:
        # a rim: along the wedge between its two faces' outward normals,
        # where the rim is a point's nearest feature
        n1, n2 = case["wedge"](C, X)
        phi = rng.uniform(0.05, math.pi / 2 - 0.05, len(X))
        dirn = np.cos(phi)[:, None] * n1 + np.sin(phi)[:, None] * n2
        dirn /= np.linalg.norm(dirn, axis=1)[:, None]
        return X + rng.uniform(0, reach, len(X))[:, None] * dirn
    if case["name"] == "edge_sharp":
        ax, er = C["ax"], (X - C["p"] - ((X - C["p"]) @ C["ax"])[:, None] * C["ax"])
        er = er / np.linalg.norm(er, axis=1)[:, None]
        phi = rng.uniform(0.05, math.pi / 2 - 0.05, len(X))
        dirn = np.cos(phi)[:, None] * (-er) + np.sin(phi)[:, None] * ax
        return X + rng.uniform(0, reach, len(X))[:, None] * dirn
    lo = -reach
    hi = min(reach, 0.9 * C["rm"]) if case["name"] == "helix" else reach
    if case["name"] == "edge_straight":
        lo = -min(reach, 0.45e-3)       # the tube's 1 mm wall
    return X + rng.uniform(lo, hi, len(X))[:, None] * N


def _compare(case, P, delta):
    C = G.compile_guide(case["guide"])
    sd, cp, n = G.query(C, P)
    tm = case["mesh"]
    mq = MeshQuery.from_trimesh(tm)
    msd, mcp, mu, face = mq.query(P, 3 * _reach())
    assert np.all(face >= 0), "a test point with no face near it"
    err = np.abs(sd - msd)
    far = (np.abs(sd) > delta) | (np.abs(msd) > delta)
    sign_bad = far & (np.sign(sd) != np.sign(msd))
    out = {"err": float(err.max()), "sign_bad": int(sign_bad.sum()), "n": len(P)}
    if case["tol"]["normal"] is not None:
        cosang = np.clip(np.einsum("ij,ij->i", n, mu), -1, 1)
        ang = np.arccos(cosang)
        lim = case["tol"]["normal"] + np.arcsin(np.minimum(1.0, 2 * delta / np.maximum(np.abs(sd), 1e-30)))
        out["normal_bad"] = int(np.sum(ang > lim + 1e-9))
        out["normal_worst"] = float(np.max(ang - lim))
    return out, sd, msd


@pytest.mark.parametrize("name", ["cylinder", "bore", "edge_straight", "edge_torus", "edge_sharp", "helix",
                                  "aperture", "face_annulus", "face_rect", "rim_plane", "rim_cylinder"])
def test_G_1_guide_vs_mesh(cases, name):
    """Each guide kind against MeshQuery on its tessellation at the
    exporter's deflection: |sd - sd_mesh| <= deflection, the signs agree
    wherever either is more than a deflection from the surface, the
    outward directions agree within the facets' half-angle plus the angle
    the deflection subtends at the point."""
    delta, reach = _delta(), _reach()
    case = cases[name]
    P = _points(case, reach, np.random.default_rng(7))
    r, sd, msd = _compare(case, P, delta)
    print(name, r)
    assert r["err"] <= case["tol"]["sd"] * (1 + 1e-6), r
    assert r["sign_bad"] == 0, r
    assert r.get("normal_bad", 0) == 0, r
    # the points really were on both sides of the surface (except the
    # sharp edge's wedge, all free space)
    assert (sd > delta).any()
    if name != "edge_sharp" and not name.startswith("rim"):
        assert (sd < -delta).any()


def test_G_1_guide_helix_groove_position(cases):
    """The helix guide's groove is where meshing cuts it: a cord of r4's
    string resting in the groove on the winding radius (its centre on
    r_w along the groove's centre turn) is r from the guide and from the
    mesh, within the deflection; half a pitch along the axis (on the
    ridge between turns) it is inside the material by the same amount on
    both."""
    delta = _delta()
    case = cases["helix"]
    g = case["guide"]
    r_w, r = case["cord"]["r_w"], case["cord"]["r"]
    zs = np.linspace(g["z0"] + g["pitch"], g["z1"] - g["pitch"], 200)
    th = g["phase"] + g["hand"] * 2 * math.pi * (zs - g["z0"]) / g["pitch"]
    P = np.c_[r_w * np.cos(th), r_w * np.sin(th), zs]
    C = G.compile_guide(g)
    sd, _, _ = G.query(C, P)
    mq = MeshQuery.from_trimesh(case["mesh"])
    msd, _, _, _ = mq.query(P, 3 * _reach())
    assert np.abs(sd - r).max() < 1e-12              # the guide: exactly r (the cord rests on the floor)
    assert np.abs(msd - r).max() <= delta * (1 + 1e-6)
    Q = P + np.c_[0 * zs, 0 * zs, 0 * zs + g["pitch"] / 2]
    sq, _, _ = G.query(C, Q)
    mq_, _, _, _ = mq.query(Q, 3 * _reach())
    assert (sq < 0).all() and (mq_ < 0).all()


def test_G_1_guide_aperture_hole(cases):
    """The aperture's hole is free space on both: a point on the axis in
    the plate's plane is the hole's radius from the rim on the guide and
    from the mesh's bore (within the deflection), signed free; a bead
    centred above the hole touches the rim where its radius reaches it."""
    delta = _delta()
    case = cases["aperture"]
    g = case["guide"]
    C = G.compile_guide(g)
    zt = g["point"][2]
    hs = np.linspace(0.0, 2 * g["radius"], 50)
    P = np.c_[0 * hs, 0 * hs, zt + hs]
    sd, _, _ = G.query(C, P)
    assert np.allclose(sd, np.hypot(g["radius"], hs), rtol=0, atol=1e-15)
    mq = MeshQuery.from_trimesh(case["mesh"])
    msd, _, _, _ = mq.query(P, 3 * _reach())
    assert (sd > 0).all() and (msd > 0).all()
    assert np.abs(sd - msd).max() <= delta * (1 + 1e-6)
    # inside the hole, below the top: free on both (the guide only claims
    # the top plane: the distance to the rim circle; the mesh's bore is
    # nearer - only the sign is the guide's claim there)
    Pin = np.c_[0.3 * g["radius"] * np.ones(5), np.zeros(5), zt - np.linspace(0.1, 0.9, 5) * 1e-3]
    s2, _, _ = G.query(C, Pin)
    m2, _, _, _ = mq.query(Pin, 3 * _reach())
    assert (s2 > 0).all() and (m2 > 0).all()


def test_G_1_guide_warp_matches_numpy(cases):
    """The Warp float64 functions are the NumPy arithmetic: over every
    case's guide and its test points (and points far off), the nearest
    patch, signed distance, closest point and direction agree to 1e-12 m."""
    from involve import _guides_warp as W
    rng = np.random.default_rng(3)
    Cs = [G.compile_guide(c["guide"]) for c in cases.values()]
    for c, C in zip(cases.values(), Cs):
        P = np.r_[_points(c, _reach(), rng, 300), rng.uniform(-6e-3, 6e-3, (300, 3))]
        sd, cp, n, wh = G.query_many([C], P)
        s2, c2, n2, w2 = W.nearest([C], P, device="cpu")
        assert np.abs(sd - s2).max() < 1e-12, c["name"]
        assert np.abs(cp - c2).max() < 1e-12, c["name"]
        assert np.abs(n - n2).max() < 1e-9, c["name"]
    P = rng.uniform(-6e-3, 6e-3, (2000, 3))
    sd, cp, n, wh = G.query_many(Cs, P)
    s2, c2, n2, w2 = W.nearest(Cs, P, device="cpu")
    assert (wh == w2).all()
    assert np.abs(sd - s2).max() < 1e-12


def test_G_1_guide_interior(cases):
    """guides.interior (the design check's class 7 measures the resin
    behind a guide over its interior only): every sample of the interior
    is where the whole guide puts it (the same signed distance from both:
    the interior is the same surface) and at least min(m, a quarter of
    the range) inside each of its ranges; a range narrower than 2 m keeps
    its middle half, so a groove's floor is never lost."""
    m = 5 * _delta()
    for name, c in cases.items():
        g = c["guide"]
        if g["kind"] in ("rim", "aperture"):
            continue
        gi = G.interior(g, m)
        assert gi is not None, name
        C, Ci = G.compile_guide(g), G.compile_guide(gi)
        X, _ = G.sample(Ci, 4 * m)
        e = np.abs(G.query(C, X)[0] - G.query(Ci, X)[0])
        assert np.max(e) < 1e-12, (name, np.max(e))
        for lo, hi in (("z0", "z1"), ("u0", "u1"), ("v0", "v1")):
            if lo in g and g["kind"] != "helix":
                d = min(m, (g[hi] - g[lo]) / 4)
                assert gi[lo] == pytest.approx(g[lo] + d) and gi[hi] == pytest.approx(g[hi] - d), (name, lo)
    narrow = {"kind": "face", "name": "floor", "point": [0, 0, 0], "normal": [1, 0, 0], "u": [0, 0, 1],
              "u0": 0.0, "u1": 10 * m, "v0": -m / 2, "v1": m / 2}
    gi = G.interior(narrow, m)
    assert gi["v0"] == pytest.approx(-m / 4) and gi["v1"] == pytest.approx(m / 4)


def test_G_1_scene_format():
    """Scene format 2: the fields rung G.1 adds are optional (a version-1
    scene loads and saves bit-identical but for the version), a scene with
    guides round-trips, a bad guide or a stop naming a missing face is
    refused at load, and Solver.mode takes only 'dynamic' or
    'quasistatic' (stored only: the quasi-static stepping is rung G.3)."""
    import json
    from involve.scene import Scene, SceneError, SCENE_VERSION, READ_VERSIONS
    assert SCENE_VERSION == 2 and READ_VERSIONS == (1, 2)
    folder = os.path.join(OUT, "format")
    path = levelG.off_mesh(folder, 0.0, _delta(), 3e-4)
    s = Scene.load(path)
    assert s.bodies[0].guides[0]["kind"] == "bore" and s.mesh_deflection == _delta()
    assert s.solver.mode == "dynamic"
    d = json.load(open(path))
    s.save(os.path.join(folder, "again.json"))
    assert json.load(open(os.path.join(folder, "again.json"))) == d
    for bad, what in ((lambda d: d["bodies"][0]["guides"][0].update(kind="spline"), "kind"),
                      (lambda d: d["solver"].update(mode="implicit"), "mode"),
                      (lambda d: d["scenario"].update(stops=[{"body_a": "tube", "face_a": 0, "body_b": "tube",
                                                               "face_b": 0}]), "stop"),
                      (lambda d: d.pop("mesh_deflection"), "deflection")):
        dd = json.loads(json.dumps(d))
        bad(dd)
        p = os.path.join(folder, f"bad_{what}.json")
        json.dump(dd, open(p, "w"))
        with pytest.raises(SceneError):
            Scene.load(p)


def test_G_1_guides_on_mesh_refuses_offset():
    """check.guides_on_mesh: a bore guide on its tube's bore passes; the
    same guide 0.1 mm off is refused with a guide_off_mesh event naming
    the guide and its worst sample (0.1 mm off, against a tolerance of
    twice the deflection), and the solver refuses to start on it."""
    from involve import check
    from involve.scene import Scene
    delta = _delta()
    ok = Scene.load(levelG.off_mesh(os.path.join(OUT, "on_mesh"), 0.0, delta, 3e-4))
    assert check.guides_on_mesh(ok) == []
    off = Scene.load(levelG.off_mesh(os.path.join(OUT, "off_mesh"), 1e-4, delta, 3e-4))
    ev = check.guides_on_mesh(off)
    assert len(ev) == 1 and ev[0].monitor == "guide_off_mesh" and ev[0].body == "tube"
    d = ev[0].detail
    assert d["guide"] == 0 and d["name"] == "bore"
    assert d["tolerance"] == pytest.approx(2 * delta)
    assert d["worst"] == pytest.approx(1e-4, abs=delta)
    assert d["samples_off"] == d["samples"]
    with pytest.raises(check.GuideOffMesh, match="bore"):
        from involve.solver import Solver
        Solver(off)


# ---------------------------------------------------------------------------
# r4's exported guides and the design check (rung G.1)
# ---------------------------------------------------------------------------
@pytest.mark.parametrize("f0", [0.0, 0.5, 1.0])
def test_G_1_guides_r4_on_mesh(f0):
    """mk2's exporter writes r4's guides (variant fairleads: the squared
    fairleads with the skirt corner fixed) from mechanics, and every one
    lies on its part's mesh within twice the deflection, facing the
    part's free space, at f = 0, 0.5 and 1 (check.guides_on_mesh: empty).
    Every body the cords touch carries guides, and the stops name the
    lands against the collars and the foot's lip against B."""
    from involve import check
    from involve.scene import Scene
    path, _ = levelG.whole("fairleads", f0, guides=True)
    sc = Scene.load(path)
    assert {b.name for b in sc.bodies if b.guides} == {"A", "B", "C", "D", "Foot", "Bulkhead", "Drum"}
    kinds = {g["kind"] for b in sc.bodies for g in b.guides}
    assert kinds >= {"cylinder", "bore", "edge", "rim", "helix", "aperture", "face"}
    assert {(s["body_a"], s["body_b"]) for s in sc.scenario.stops} == {("A", "B"), ("B", "C"), ("C", "D"),
                                                                       ("Foot", "B")}
    ev = check.guides_on_mesh(sc)
    assert ev == [], [(e.body, e.detail["name"], e.detail["worst"]) for e in ev]


def _design(variant):
    """The design check's report on r4 with `variant` at f = 0 (the
    exporter's design-check scene, levelG.whole) and the exporter's
    expected() (its statics' pin ratios)."""
    from involve.design import design_check
    from involve.scene import Scene
    path, ex = levelG.whole(variant, 0.0, guides=True)
    return design_check(Scene.load(path)), ex


def _regions(rep, sev):
    return {f.region for f in rep.findings if f.severity == sev}


COLUMNS = ("ACE_0", "ACE_1", "ACE_2")
STRINGS = ("S_0", "S_1", "S_2")


def _anchor_warns(rep, ex):
    """A's top anchor: a class 6 WARN on every column, its ratio the
    exporter's statics' (expected()['pin_ratio'] of a pin on the column's
    cord) and its
    threshold the capacity the pin declares - mechanics' wraps."""
    for c in COLUMNS:
        f = [x for x in rep.findings if x.region == f"A/{c}/c6"]
        assert len(f) == 1 and f[0].severity == "WARN", c
        # the exporter's ratio is T before / T after the pin along the
        # cord; the check's the larger over the smaller (A's anchor holds
        # the drive's run against the chain's: 1 / 0.157)
        ratios = [max(v, 1 / v) for k, v in ex["pin_ratio"].items() if k.startswith(c + "@")]
        assert any(f[0].number == pytest.approx(r, rel=1e-6) for r in ratios), (f[0].number, ratios)
        assert f[0].number > f[0].threshold


AUDIT = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "out", "geometry-audit",
                     "regions.csv")

# The audit's severities in the check's terms (out/geometry-audit/
# REPORT.md: "solver cannot run" is what the check REFUSES; "real part" and
# "solver limitation" what it WARNs; "handled" / "cosmetic" its NOTEs).
AUDIT_REFUSE = ("solver cannot run", "exporter refuses", "solver runs it: the stack is not held")


def _audit_sev(s):
    if s.startswith(AUDIT_REFUSE):
        return "REFUSE"
    return "WARN" if s.startswith(("real", "solver limitation")) else "NOTE"


def _agrees_with_audit(rep, variant, misses=()):
    """The check against the geometry audit's regions (out/geometry-audit/
    regions.csv, r4 at f = 0, the cords' regions: body / cable / class):
    every region the audit REFUSES the check REFUSES and no other; every
    region the audit WARNs the check WARNs (or refuses) - except `misses`,
    the regions the check measures differently (each named, with why, in
    the test that passes them).  The audit is the prototype, git-ignored
    in out/: skipped without it."""
    import csv
    if not os.path.exists(AUDIT):
        pytest.skip("the geometry audit's regions.csv is not here")
    A = {"REFUSE": set(), "WARN": set()}
    for r in csv.DictReader(open(AUDIT)):
        if r["layout"] == "r4" and r["variant"] == str(variant) and float(r["f"] or 0) == 0.0:
            sev = _audit_sev(r["severity"])
            if sev in A:
                A[sev].add(f"{r['body']}/{r['cable']}/c{r['class']}")
    cords = {f.region for f in rep.findings if f.cable}
    ours = {sev: _regions(rep, sev) & cords for sev in ("REFUSE", "WARN")}
    assert ours["REFUSE"] == A["REFUSE"], (sorted(ours["REFUSE"] - A["REFUSE"]), sorted(A["REFUSE"] - ours["REFUSE"]))
    assert A["WARN"] - ours["WARN"] - ours["REFUSE"] == set(misses), sorted(A["WARN"] - ours["WARN"] - ours["REFUSE"])


def test_G_1_design_fairleads():
    """Variant fairleads (the squared fairleads, the skirt corner whole,
    the hole clear of it): RUNS - no REFUSE - with the WARNs the plan
    names: A's top anchor's ratio over its wraps' capacity (6.33 by the
    plan's statics; the scene's own, 6.38, rung 4.4a's measured pin_ratio)
    and the foot ring's resin under the drive grooves' floors.

    The foot ring: the audit (finding 7a) computed 0.47 mm against
    min_resin_wall 0.5 - the groove's floor at r_groove - d/2 - 0.1
    (build_foot's radial_box) over A's relief bore (A.relief / 2).  The
    check measures the part, and the floor's thinnest resin is 0.05 mm
    less: under the lip's notches (build_foot's arc_slot, cut out to
    A.relief / 2 + 0.05 for the cord's room under B's base - a literal in
    build.py, quoted here with its source) the floor stands 0.42 mm over
    the notch.  The audit's figure is the ring's; the check's the part's
    (mk2 GOAL.md, Involve rung G.1)."""
    rep, ex = _design("fairleads")
    assert rep.refusals() == [], [e.detail["region"] for e in rep.refusals()]
    _anchor_warns(rep, ex)
    import scene as mk2scene
    L = mk2scene.layout("r4", "fairleads")
    floor = L.r_groove - L.p.string_diameter / 2 - 0.1                         # mm, build_foot's radial_box
    notch = L.secs[0].relief / 2 + 0.05                                        # mm, build_foot's arc_slot
    foot = [x for x in rep.findings if x.region == "Foot/groove_floor/c7"]
    assert len(foot) == 1 and foot[0].severity == "WARN", "the foot ring's resin under the groove floor"
    assert foot[0].number == pytest.approx((floor - notch) * 1e-3, abs=2 * _delta())
    assert foot[0].threshold == pytest.approx(L.p.min_resin_wall * 1e-3 - 2 * _delta())


def test_G_1_design_fairleads_4a():
    """Variant fairleads_4a (rung 4.4a's squared fairleads, the skirt's
    round cut short by the slot's top and its hole): REFUSED at the
    bulkhead skirt's corner - saddles where the hole's end cuts the round
    (S_1 and S_2: S_0's round stands clear by its eye's height) - and
    nowhere else: the squared finger fairleads at the foot run."""
    rep, _ = _design("fairleads_4a")
    ref = _regions(rep, "REFUSE")
    assert {"Bulkhead/S_1/c2", "Bulkhead/S_2/c2"} <= ref
    assert all(r.startswith("Bulkhead/S_") for r in ref), ref
    # the audit ran this geometry as its `fairleads`.  Its class 7 at A's
    # top hole (0.33 mm, ACE_0) and beside the skirt's tangent-slot wedge
    # (S_1 0.024, S_2 0.12 mm) are rays from particles at sharp corners: a
    # wall ray from a particle at a convex edge reads whichever face it
    # leaves through, and which particle the lay puts nearest the corner
    # decides it (the audit's own 7d: "a ray probe at a hole can read
    # across a neighbouring feature").  The check's laid particles stand
    # elsewhere at those corners; it reads S_0's wedge instead (0.11 mm)
    _agrees_with_audit(rep, "fairleads", misses={"A/ACE_0/c7", "Bulkhead/S_1/c7", "Bulkhead/S_2/c7"})


def test_G_1_design_None():
    """r4 as designed (variant None): REFUSED - the foot's finger groove
    and the skirt's radial groove each turn the cord over a square edge
    into a floor-and-wall corner (saddles on every drive cord and every
    string: rung 4.4's finding), and the foot's crest narrower than a
    particle."""
    rep, _ = _design(None)
    ref = _regions(rep, "REFUSE")
    assert {f"Foot/{c}/c2" for c in COLUMNS} <= ref
    assert {f"Bulkhead/{s}/c2" for s in STRINGS} <= ref
    _agrees_with_audit(rep, None)


def test_G_1_design_no_hop():
    """Variant no_hop (the drive cord straight off the hub, no hop over
    B's web): REFUSED, beside the design's faults, at B - the cord's
    oblique approach to the web's square edge beside a saddle (rung 4.3's
    finding, which the hop answers)."""
    rep, _ = _design("no_hop")
    ref = _regions(rep, "REFUSE")
    assert {f"B/{c}/c1" for c in COLUMNS} <= ref and {f"B/{c}/c2" for c in COLUMNS} <= ref
    _agrees_with_audit(rep, "no_hop")


def test_G_1_design_drive_web():
    """Variant drive_web (the tackle over B's unfilleted radial web):
    REFUSED at B - the loop over the web's square base edges."""
    rep, _ = _design("drive_web")
    assert any(r.startswith("B/") for r in _regions(rep, "REFUSE"))
    _agrees_with_audit(rep, "drive_web")


def test_G_1_design_f3():
    """Variant f3 (a third chain stage that does not hold the stack):
    REFUSED - its statics do not close (class 6)."""
    rep, _ = _design("f3")
    assert any(r.endswith("/c6") for r in _regions(rep, "REFUSE"))
