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

import functools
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
    # version 3 (rung T.1: the tendons section) is read too; a scene without tendons is still written as 2
    assert SCENE_VERSION == 2 and READ_VERSIONS == (1, 2, 3)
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
    """mk2's exporter writes r4's guides (the design: the squared fairleads
    with the skirt corner fixed - the exporter's variant `fairleads` until
    mk2's rung G.1b made it the design) from mechanics, and every one
    lies on its part's mesh within twice the deflection, facing the
    part's free space, at f = 0, 0.5 and 1 (check.guides_on_mesh: empty).
    Every body the cords touch carries guides, and the stops name the
    lands against the collars and the foot's lip against B."""
    from involve import check
    from involve.scene import Scene
    path, _ = levelG.whole(None, f0, guides=True)
    sc = Scene.load(path)
    assert {b.name for b in sc.bodies if b.guides} == {"A", "B", "C", "D", "Foot", "Bulkhead", "Drum"}
    kinds = {g["kind"] for b in sc.bodies for g in b.guides}
    assert kinds >= {"cylinder", "bore", "edge", "rim", "helix", "aperture", "face"}
    assert {(s["body_a"], s["body_b"]) for s in sc.scenario.stops} == {("A", "B"), ("B", "C"), ("C", "D"),
                                                                       ("Foot", "B")}
    ev = check.guides_on_mesh(sc)
    assert ev == [], [(e.body, e.detail["name"], e.detail["worst"]) for e in ev]


@functools.lru_cache(maxsize=None)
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


def _severe(rep):
    return sorted((f.severity, f.region) for f in rep.findings if f.severity in ("REFUSE", "WARN"))


def test_G_1b_class1_valley_rim():
    """Class 1 (an oblique pull along a sharp edge) judges straight edges
    and ridge rims, not a valley rim: a round hole's rim curving up towards
    the cord either side of where it crosses self-centres the cord (rung
    G.1b: the check's own fault - r4's chain cords at C's top holes, 86.6
    deg to the nearest rim edge, 0.051 - 0.054 against mu 0.05).  The same
    region - a cord turning 90 deg over the line at 86.6 deg to it, along /
    across 0.054 (C's top holes' worst) against mu 0.05 - is a class 1 WARN on a straight line
    and on a ridge, and a class 4 valley NOTE with no class 1 on a valley."""
    from involve import design
    th = {"WRAP_MIN_TURN_DEG": (design.solver_constant("WRAP_MIN_TURN_DEG"), ""),
          "SEAT_ANGLE_DEG": (design.solver_constant("SEAT_ANGLE_DEG"), ""),
          "SEAT_TOUCH": (design.solver_constant("SEAT_TOUCH"), ""), "spacing": (3e-4, "")}
    app = math.radians(86.6)
    e = np.array([math.cos(app), math.sin(app), 0.0])
    nb = np.array([0.0, 0.0, 1.0])

    def region(curved, kappa):
        ln = {"touch": True, "phi_deg": 90.0, "along": 0.054 * math.sqrt(2), "perp": math.sqrt(2),
              "e": e, "segs": [3, 4], "curved": curved, "kappa": kappa, "nb": nb, "mid": np.zeros(3),
              "approach_deg": 86.6, "dihedral_deg": 90.0, "p0s": np.zeros((1, 3)), "p1s": np.zeros((1, 3))}
        return {"at_pin": False, "mu": 0.05, "lines": [ln], "turn_deg": 90.0, "crease": []}

    def classes(reg):
        return {(c[0], c[1]) for c in design._classify(reg, 1.8e-4, th, 0.0, True)}
    assert (1, "WARN") in classes(region(False, np.zeros(3)))
    assert (1, "WARN") in classes(region(True, -50.0 * nb))           # a ridge rim
    valley = classes(region(True, 50.0 * nb))
    assert not any(c == 1 for c, _ in valley) and (4, "NOTE") in valley, valley


def test_G_1b_design_r4():
    """r4 as designed since mk2's rung G.1b (the owner's decision of
    2026-11-07: every REFUSE and WARN the design check found is fixed in
    the design): RUNS with no REFUSE and no WARN - no laid cord inside a
    part (check.path_invalid), every guide on its mesh, and of the check's
    own classes only NOTEs.  The numbers the fixes were sized against:
    - A's top anchor (class 6, which speaks only over capacity; the
      audit's 6a): each column's static ratio at A (the exporter's
      pin_ratio) no more than the capacity its pin declares, mechanics'
      anchor_wraps (5 on r4, sized on the collapsed ratio with
      capstan_margin) - no class 6 finding at all;
    - the drum's take-off (class 8; the audit's 8a on mk2): each drive
      cord's chord ripple a NOTE under its running tension, the fairleads
      mid-walk (mechanics.HUB_EYE_AT);
    - the foot ring's groove floor (class 7; the audit's 7a): no class 7
      finding on the foot (it WARNed at G.1)."""
    from involve import check
    from involve.scene import Scene
    rep, ex = _design(None)
    path, _ = levelG.whole(None, 0.0, guides=True)
    sc = Scene.load(path)
    assert check.path_invalid(sc) == []
    assert check.guides_on_mesh(sc) == []
    assert _severe(rep) == [], _severe(rep)
    assert not any(x.region.endswith("/c6") for x in rep.findings)
    assert not any(x.region.startswith("Foot/") and x.region.endswith("/c7") for x in rep.findings)
    for c in COLUMNS:
        rip = [x for x in rep.findings if x.region == f"Drum/{c}/c8"]
        assert len(rip) == 1 and rip[0].number < rip[0].threshold, (c, [(x.number, x.threshold) for x in rip])
        ratios = [max(v, 1 / v) for k, v in ex["pin_ratio"].items() if k.startswith(c + "@")]
        caps = [f["capacity"] for cb in sc.cables if cb.name == c for f in cb.features
                if f.get("type") == "pin" and f.get("body") == "A"]
        assert len(ratios) == 1 and len(caps) == 1 and 1.0 < ratios[0] <= caps[0], (c, ratios, caps)


def test_G_1b_design_short_round():
    """Fault variant short_round (rung 4.4a's squared skirt fairleads, the
    exporter's `fairleads_4a` until mk2's rung G.1b: the skirt's round cut
    short by the bulkhead's body and its hole): REFUSED at the skirt's
    corner - saddles where the hole's end cuts the round (S_1 and S_2:
    S_0's round stands clear by its eye's height) - and nowhere else.

    Not compared with the geometry audit (G.1's test_G_1_design_
    fairleads_4a did, at 391217d): the audit ran the parts as they were
    on 2026-11-06, and the variant now differs from them in everything
    rung G.1b changed in the design (the string holes' width and skin,
    the fingers, the hub's fairleads, A's anchor) - its fault is the one
    thing it keeps."""
    rep, _ = _design("short_round")
    ref = _regions(rep, "REFUSE")
    assert {"Bulkhead/S_1/c2", "Bulkhead/S_2/c2"} <= ref
    assert all(r.startswith("Bulkhead/S_") for r in ref), ref


def test_G_1b_design_as_built():
    """Fault variant as_built (r4's fingers' and skirt's fairleads and
    string holes as first built - G.1's variant None): REFUSED - the
    foot's finger groove and the skirt's radial groove each turn the cord
    over a square edge into a floor-and-wall corner (saddles on every
    drive cord and every string: rung 4.4's finding).  Not compared with
    the audit, for test_G_1b_design_short_round's reason."""
    rep, _ = _design("as_built")
    ref = _regions(rep, "REFUSE")
    assert {f"Foot/{c}/c2" for c in COLUMNS} <= ref
    assert {f"Bulkhead/{s}/c2" for s in STRINGS} <= ref


def test_G_1b_design_sharp_foot():
    """Fault variant sharp_foot (the fingers' fairleads alone as first
    built): REFUSED at the foot's saddles on every drive cord, the skirt
    clean."""
    rep, _ = _design("sharp_foot")
    ref = _regions(rep, "REFUSE")
    assert {f"Foot/{c}/c2" for c in COLUMNS} <= ref
    assert not any(r.startswith("Bulkhead/") for r in ref), ref


def test_G_1b_design_narrow_holes():
    """Fault variant narrow_holes (the strings' holes at cord_hole_diameter,
    as built until 2026-11-07): the strings lie inside Involve's contact
    margin of the slanted holes' walls - the check's class 5 WARNs it (the
    audit's 5a) - and nothing else is refused."""
    rep, _ = _design("narrow_holes")
    assert any(r.startswith("Bulkhead/S_") and r.endswith("/c5") for r in _regions(rep, "WARN")), _severe(rep)


def _web_refusals():
    """B's square web: an oblique pull along its edge (class 1) and a
    saddle (class 2) on every drive column - rung 4.3's finding."""
    return {f"B/{c}/c{k}" for c in COLUMNS for k in (1, 2)}


def test_G_1_design_no_hop():
    """Variant no_hop (the drive cord straight off the hub, no hop over
    B's web; built on drive_web, so on as_built's fairleads and holes):
    REFUSED exactly where as_built is (its foot and skirt saddles, the
    foot's narrow crest) and at B - the cord's oblique approach to the
    web's square edge beside a saddle (rung 4.3's finding, which the hop
    answers) - and nowhere else.

    Not compared with the geometry audit any more (G.1 did, at 391217d):
    since mk2's rung G.1b the variant carries the design's anchor wraps,
    eyes and tip holes, which the audit's parts of 2026-11-06 did not; the
    expectation is the check's own run on as_built, the variant's base
    (rung G.1c)."""
    rep, _ = _design("no_hop")
    base, _ = _design("as_built")
    assert not any(r.startswith("B/") for r in _regions(base, "REFUSE"))
    assert _regions(rep, "REFUSE") == _regions(base, "REFUSE") | _web_refusals(), _severe(rep)


def test_G_1_design_drive_web():
    """Variant drive_web (the tackle over B's unfilleted radial web, on
    as_built's fairleads and holes): REFUSED exactly where as_built is and
    at B - the loop over the web's square base edges - and nowhere else
    (test_G_1_design_no_hop's reason for no audit, rung G.1c)."""
    rep, _ = _design("drive_web")
    base, _ = _design("as_built")
    assert _regions(rep, "REFUSE") == _regions(base, "REFUSE") | _web_refusals(), _severe(rep)


def test_G_1_design_f3():
    """Variant f3 (a third chain stage that does not hold the stack):
    REFUSED - its statics do not close (class 6)."""
    rep, _ = _design("f3")
    assert any(r.endswith("/c6") for r in _regions(rep, "REFUSE"))


# ---------------------------------------------------------------------------
# Rung G.1c: mk2's two open items acknowledged, the design runs on them
# ---------------------------------------------------------------------------
def test_G_1c_acknowledged_refusals_run():
    """Scene.acknowledged on a scene the design check refuses (fault
    variant short_round: its skirt saddles): the start checks pass once
    every refusal is acknowledged - the run starts, its summary says "ran
    on acknowledged faults" with each reason, the refusals still listed
    as events - and an acknowledgement that leaves one region out still
    refuses on that region alone.  mk2's exporter writes the owner's
    acknowledgements so (its REFUSE rows of data/design_open_items.csv,
    rung G.1c); nothing in the check changes for it."""
    from involve import check
    from involve.design import design_check
    from involve.scene import Scene
    path, _ = levelG.whole("short_round", 0.0, guides=True)
    sc = Scene.load(path)
    assert sc.acknowledged == []               # a fault variant is never acknowledged
    ref = sorted(e.detail["region"] for e in design_check(sc).refusals())
    assert ref, "short_round is refused"
    why = "acknowledged in test_G_1c"
    sc.acknowledged = [{"region": r, "reason": why} for r in ref]
    ev, exc, rep = check.start_checks(sc, report=True)
    assert ev == [] and exc is None, [e.detail["region"] for e in ev]
    assert sorted(f.region for f in rep.acknowledged()) == ref
    assert any(n.startswith("ran on acknowledged faults") and why in n for n in rep.notes())
    assert sorted(e.detail["region"] for e in check.design_events(rep)
                  if e.monitor == "design_unrunnable" and e.detail.get("acknowledged") == why) == ref
    sc.acknowledged = [{"region": r, "reason": why} for r in ref[1:]]
    ev, exc = check.start_checks(sc)
    assert exc is check.DesignUnrunnable and [e.detail["region"] for e in ev] == ref[:1]


def test_G_1c_mk2_runs_on_its_open_items():
    """mk2 as designed at f = 0 (mk2's src/verify_design.py, its record
    output/design-check.json): the design check refuses exactly two items
    - the drum's chord ripple on every drive column (Drum/<column>/c8) and
    the blade strings' route drift (route/<string>/c8) - and nothing else
    (no WARN, every guide on its mesh), and the scene RUNS: each refusal
    acknowledged by the exporter (scene.acknowledged: the REFUSE rows of
    mk2's data/design_open_items.csv, the owner's open decision of
    2026-11-07) with that row's reason.  r4 and every fault variant carry
    no acknowledgement.  The columns and strings are the scene's own
    cables, not a list typed here."""
    import fnmatch
    import json
    from involve.scene import Scene
    ex = exporter()
    assert ex.acknowledged("r4") == [] and ex.acknowledged("mk2", "as_built") == []
    ack = ex.acknowledged("mk2")
    assert ack and all(a["reason"] for a in ack)
    rec = os.path.join(ex.ROOT, "output", "design-check.json")
    got = [r for r in json.load(open(rec))["results"] if r["layout"] == "mk2" and r["f"] == 0.0 and r["variant"] is None]
    assert len(got) == 1, "run mk2's python3 src/verify_design.py --layouts mk2"
    r = got[0]
    sc = Scene.load(os.path.join(ex.ROOT, r["scene"]))
    assert sc.acknowledged == ack
    columns = sorted(c.name for c in sc.cables if c.name.startswith("ACE_"))
    strings = sorted(c.name for c in sc.cables if c.name.startswith("S_"))
    assert columns and strings
    want = {f"Drum/{c}/c8" for c in columns} | {f"route/{s}/c8" for s in strings}
    sev = {x["region"]: x for x in r["findings"] if x["severity"] in ("REFUSE", "WARN")}
    assert set(sev) == want and all(x["severity"] == "REFUSE" for x in sev.values()), sorted(sev)
    assert r["guides_off"] == [] and r["path_invalid"] == []
    assert r["refused_by"] is None
    for reg, x in sev.items():
        rows = [a for a in ack if fnmatch.fnmatch(reg, a["region"])]
        assert len(rows) == 1 and x["acknowledged"] == rows[0]["reason"], reg
        assert x["number"] > x["threshold"]        # a real refusal, acknowledged - not a pass
    # every acknowledgement covers one of them: none is stale
    assert all(any(fnmatch.fnmatch(reg, a["region"]) for reg in want) for a in ack)


# ---------------------------------------------------------------------------
# Rung G.2: the dynamic solver on guides - the calibration carried over
# ---------------------------------------------------------------------------
# Every case below is the ladder's own: the same scene (the generator's,
# the same arguments), the same answer, the same run and the SAME pass
# (the check_* helper the mesh test calls, imported from its test module),
# with one change - the body the cord touches carries the guides of the
# part its mesh was tessellated from (levelG's G.2 generators), so every
# cord contact on it is against the guides (involve/_guide_contact.py), not
# the facets.  Both versions stay in the ladder.
import test_level1 as L1       # noqa: E402  (the ladder's own checks)
import test_level2 as L2       # noqa: E402
import test_level4 as L4       # noqa: E402


def test_G_2_bound_sphere(cases):
    """guides.bound_sphere (the solver's culling, _guide_contact "Cost")
    holds its patch: every sample of every primitive and rim case's guide
    (guides.sample at 1/200 of the sphere's radius) lies inside its
    sphere, and the culled Warp search (k_guides_nearest) picks the same
    guide as the unculled NumPy one over points scattered round all of
    them together (with test_G_1_guide_warp_matches_numpy: the culling
    changes no answer)."""
    from involve import _guides_warp as W
    gs = [c["guide"] for c in cases.values()] + [c["guide"] for c in levelG.rim_cases(_delta())]
    Cs = [G.compile_guide(g) for g in gs]
    for g, C in zip(gs, Cs):
        c, R = G.bound_sphere(C)
        X = G.sample(C, R / 200)[0]
        d = np.linalg.norm(X - c, axis=1).max()
        assert d <= R, (g.get("name"), d, R)
    rng = np.random.default_rng(5)
    P = rng.uniform(-6e-3, 6e-3, (4000, 3))
    sd, cp, n, wh = G.query_many(Cs, P)
    s2, c2, n2, w2 = W.nearest(Cs, P, device="cpu")
    assert (wh == w2).all()
    assert np.abs(sd - s2).max() < 1e-12


@pytest.mark.parametrize("wrap,mu", L1.CAPSTAN, ids=[f"{w:.0f}deg-mu{mu:.2f}" for w, mu in L1.CAPSTAN])
def test_G_2_capstan(tmp_path, wrap, mu):
    """Calibration case 1 (rung 1.2) on a cylinder guide: the holding and
    the sliding ratio within 5 % of e^(mu theta) (L1.check_capstan)."""
    L1.check_capstan(str(tmp_path), wrap, mu, make=levelG.capstan)


def test_G_2_pulley(tmp_path):
    """Calibration case 2 (rung 1.1) on a cylinder guide: motion out equal
    to motion in within 0.1 %, the two sides' tensions within 0.1 %
    (L1.check_pulley)."""
    L1.check_pulley(str(tmp_path), make=levelG.pulley)


@pytest.mark.parametrize("hole_d", L1.KNOT, ids=[f"hole{h:.1f}d" for h in L1.KNOT])
def test_G_2_knot(tmp_path, hole_d):
    """Calibration case 6 (rung 1.5) on aperture guides: the 2d bead holds
    100 N at 1.2 d (and 1.5 d, 1.8 d), knot_through silent; passes 3 d,
    knot_through firing once as it crosses (L1.check_knot).  The seat is
    the guides' (_guide_contact: the hole's rim as RING_N points)."""
    L1.check_knot(str(tmp_path), hole_d, make=levelG.knot)


@pytest.mark.parametrize("mu", L1.LIP)
def test_G_2_lip(tmp_path, mu):
    """Rung 1.4 on an edge guide: 440 mm/s over the 0.5 mm lip for 2 s, no
    particle ever on the wrong side, the ratio e^(mu pi / 2) within 5 % in
    every window, the bend 90 deg within 1 deg (L1.check_lip)."""
    L1.check_lip(str(tmp_path), mu, make=levelG.lip)


def test_G_2_convergence_capstan(tmp_path):
    """Calibration case 9, rung 1.2's half, on the guide (rung 1.6:
    L1.check_capstan_convergence)."""
    L1.check_capstan_convergence(tmp_path, make=levelG.capstan)


def test_G_2_convergence_lip(tmp_path):
    """Calibration case 9, rung 1.4's half, on the edge guide (rung 1.6:
    L1.check_lip_convergence)."""
    L1.check_lip_convergence(tmp_path, make=levelG.lip)


@pytest.mark.parametrize("case", list(L2.HANG_CASES))
def test_G_2_hang(tmp_path, case):
    """Rung 2.3 on guides: the free bobbin hung by its knot bead on the
    neck's shoulder (an aperture: the guides' seat) - it hangs, the knot
    bears the weight, nothing drifts (L2.check_hang)."""
    sc, ans = levelG.hang(str(tmp_path), **L2.HANG_CASES[case])
    L2.check_hang(sc, ans, case)


@pytest.mark.parametrize("mu", [0.0, 0.1])
def test_G_2_tackle(tmp_path, mu):
    """Rung 2.7 on a cylinder guide: the block at half the pull's speed
    within 1 %, frictionless T = W / 2 within 1 %, with friction the
    strands e^(mu pi) apart within 5 % (L2.check_tackle)."""
    sc, ans = levelG.tackle(str(tmp_path), mu=mu)
    L2.check_tackle(sc, ans, mu)


@pytest.mark.parametrize("lay,mu", [("centred", 0.0), ("centred", 0.1), ("lean", 0.0), ("lean", 0.1)])
def test_G_2_collar(tmp_path, lay, mu):
    """Rung 2.8 on guides (the slot's floor, walls and rims): the loop
    stays in the slot, the ratios of 2.7 (L2.check_collar)."""
    sc, ans = levelG.collar_tackle(str(tmp_path), mu=mu, lean=L2.COLLAR_LEAN if lay == "lean" else None)
    L2.check_collar(sc, ans, lay, mu)


def test_G_2_drum(tmp_path):
    """Calibration case 3 (rung 2.4) on a helix guide: payout n sqrt((2 pi
    r)^2 + p^2) within 0.1 %, the mass's descent too, cable_off_groove (and
    cable_climb) silent, the pin within the wound turn's capstan
    (L2.check_drum_payout).  r is the resting centre's radius in the
    groove: on the guide's exact floor, r_w (the mesh version's r_rest
    carries the facets' 0.9 um, which the guide does not have; the
    payout's own figure, the generator's, is the faceted one and differs
    from r_w's by 7e-5 of it, inside the 0.1 %)."""
    sc, ans = levelG.drum(str(tmp_path))
    L2.check_drum_payout(sc, ans)


def test_G_2_fleet_sweep(tmp_path):
    """Rung 2.4's fleet sweep (10 -> 38 deg) on the helix guide: the groove
    holds the cord while the fleet is under the derived critical angle
    (cable_off_groove silent) and lets it go before 38 deg (the monitor
    fires, |zeta| over half a pitch) - the guide's groove is geometry, so
    whether the cord stays is measured, not guarded (L2.check_fleet_sweep)."""
    L2.check_fleet_sweep(str(tmp_path), make=levelG.drum)


def test_G_2_climb_short(tmp_path):
    """Rung 2.5's short groove zone on the helix guide (its crest's land
    carrying the barrel beyond the cut): cable_climb fires, clause 'lag',
    once the take-off has reached the helix's end (L2.check_climb_short)."""
    L2.check_climb_short(str(tmp_path), make=levelG.drum)


@pytest.mark.parametrize("case", ["mechanics", "frictionless"])
def test_G_2_saddle(tmp_path, case):
    """Rung 4.3b's saddle calibration on a guided B (the web's fillets as
    edges): every criterion of test_4_3b_saddle (L4.check_saddle), its
    bound derived the same way - the facet term from the mesh where the
    cord lies, which on guides only over-allows."""
    L4.check_saddle(tmp_path, case, make=levelG.saddle)


def test_G_2_tackle43c(tmp_path):
    """Rung 4.3c's tackle on the guided A-B-C subset: rate 2 within 1 %,
    T_h / T_a within 10 %, the pin's ratio within 10 % - every criterion
    of test_4_3c_tackle (L4.check_tackle43c)."""
    L4.check_tackle43c(tmp_path, make=levelG.tackle43c)


def test_G_2_ripple_on_helix(tmp_path):
    """Class 8 (the chord ripple) re-derived for a drum on a helix guide
    (design._ripple): the solver wraps no guided body, so the take-off's
    segment is a chord whatever Body.wrap says, and the corner it turns
    over is the guide's crest (as sharp as the part): the finding is the
    same spacing (1 - cos(theta / 2)) EA / run, theta the laid take-off's
    fleet.  On rung 2.4's drum on its helix guide (levelG.drum), its Body
    .wrap set true (so only the guide makes it a chord): the finding is
    there; theta and the run agree with the same rule read off the
    GUIDES (involve.guides.GuideQuery: which particles touch the drum's
    helix and the fairlead's ring) to 0.1 deg and two spacings; the
    severity turns on the declared running tension (REFUSE at or under
    the ripple, NOTE over it); and without the guides (the mesh alone, a
    wrapped body) there is no class-8 finding on the drum.  (The cord laid
    by the generator runs through the ring's centre to the hanging mass,
    touching nothing after the drum, and class 8 needs a contact to end
    the free run: the ring is moved across the cord until its guide
    touches it - a probe of the check's geometry, nothing is run.)"""
    from involve.check import particles
    from involve.design import design_check, thresholds
    from involve.guides import GuideQuery
    sc, ans = levelG.drum(str(tmp_path))
    sc.design_check = True
    drum = [b for b in sc.bodies if b.name == "drum"][0]
    drum.wrap = True
    c = sc.cables[0]
    x, s, _ = particles(sc, c)
    r = float(c.diameter / 2)
    ring = [b for b in sc.bodies if b.name == "fairlead"][0]
    sd, _, u, _ = GuideQuery(ring.guides, ring.position, ring.quaternion).query(x, 1e-2)
    j = int(np.argmin(sd))
    ring.position = (np.asarray(ring.position, float) + u[j] * (sd[j] - r)).tolist()
    th = thresholds(sc)
    tol = th["SEAT_TOUCH"][0] * r
    h = th["spacing"][0]
    on = {}
    for b in sc.bodies:
        if b.guides:
            gq = GuideQuery(b.guides, b.position, b.quaternion)
            on[b.name] = gq.query(x, 4 * r)[0] <= r + tol
    i = int(np.nonzero(on["drum"])[0].max())             # the take-off: the last particle on the drum
    k = i + 1 + int(np.nonzero(on["fairlead"][i + 1:])[0][0])
    t = (x[i + 1] - x[i]) / np.linalg.norm(x[i + 1] - x[i])
    theta = math.asin(abs(float(t[2])))
    run = float(s[k] - s[i])
    rip = h * (1 - math.cos(theta / 2)) * float(c.EA) / run
    for T_run, sev in ((0.5 * rip, "REFUSE"), (2.0 * rip, "NOTE")):
        c.running_tension = T_run
        rep = design_check(sc, cache=False)
        f = [f for f in rep.findings if f.cls == 8 and f.region == f"drum/{c.name}/c8"]
        assert len(f) == 1, [x.region for x in rep.findings if x.cls == 8]
        f = f[0]
        print(f"\n  ripple {f.number:.4g} N at the {f.detail['fleet_deg']:.2f} deg fleet over {f.detail['run'] * 1e3:.2f} mm "
              f"(guides: {math.degrees(theta):.2f} deg, {run * 1e3:.2f} mm, {rip:.4g} N); running {T_run:.4g} N: {f.severity}")
        assert f.severity == sev
        assert abs(f.detail["fleet_deg"] - math.degrees(theta)) < 0.1
        assert abs(f.detail["run"] - run) <= 2 * h
        assert abs(f.detail["err"] - h * (1 - math.cos(math.radians(f.detail["fleet_deg"]) / 2))) < 1e-15
    drum.guides = []
    sc.cables[0].running_tension = 0.5 * rip
    rep = design_check(sc, cache=False)
    assert not [f for f in rep.findings if f.cls == 8 and f.region.startswith("drum/")]


def test_G_2_determinism(tmp_path):
    """Calibration case 8 (rung 1.7) on a guide: rung 1.2's capstan on its
    cylinder guide at 180 deg and mu 0.30 (it holds, then slides: contacts
    stuck and slipping, every decision from a computed value - here the
    guides' query, not the BVH) run twice in this process from fresh
    Solvers - every frame's every array (L1.DET_FIELDS) equal to the bit -
    and in two separate processes, the SHA-256 of the whole trajectory
    equal to this process's; the control: one ulp on one particle at t = 0
    changes the digest."""
    import subprocess
    import sys
    from involve.solver import C_SLIP, C_STICK
    sc, ans = levelG.capstan(str(tmp_path), wrap_deg=180.0, mu=0.30)
    sc.scenario.output_rate = 1.0 / (10 * sc.solver.substep)
    sc.save(sc.path)
    path = sc.path
    a = L1._det_trajectory(path)
    b = L1._det_trajectory(path)
    assert all(np.all(np.isfinite(fr["x"])) for fr in a)
    ct = np.array([fr["ctype"] for fr in a])
    assert (ct == C_STICK).any() and (ct == C_SLIP).any(), "the run never both stuck and slipped"
    differ = [(i, f) for i, (fa, fb) in enumerate(zip(a, b)) for f in L1.DET_FIELDS
              if not np.array_equal(fa[f], fb[f])]
    print(f"\n  in process: {len(a)} frames; differing (frame, array) {len(differ)}, first {differ[:1]}")
    assert len(a) == len(b) and not differ
    digest = L1._det_digest(a)
    c = L1._det_trajectory(path, nudge=True)
    assert L1._det_digest(c) != digest, "a one-ulp change at t = 0 left the trajectory's digest unchanged"
    tests = os.path.dirname(os.path.abspath(__file__))
    root = os.path.dirname(tests)
    code = (f"import sys; sys.path[:0] = {[root, os.path.join(root, 'scenes'), tests]!r}; "
            f"import test_level1; test_level1._det_child({path!r})")
    digests = []
    for _ in range(2):
        r = subprocess.run([sys.executable, "-c", code], capture_output=True, text=True, timeout=900)
        assert r.returncode == 0, r.stderr[-2000:]
        line = [ln for ln in r.stdout.splitlines() if ln.startswith("DIGEST ")]
        assert line, r.stdout[-2000:]
        digests.append(line[-1].split()[1])
    print(f"  SHA-256: this process {digest}; processes {digests}")
    assert digests[0] == digests[1] == digest


# ---------------------------------------------------------------------------
# Rung G.3t: solver throughput (the same answers, a cheaper substep)
# ---------------------------------------------------------------------------
# The rung's changes are exact by construction - each only skips work whose
# answer would have been discarded, or moves work to other threads - so its
# tests check the property each relies on (a bound that never exceeds the
# distance it bounds; a prefilter that never says "clear" where the full
# query counts), the run-to-run determinism on the GPU, and measure the
# substep.  The bit-identity with G.2's solver on the CPU backend is the
# out-of-band comparison the design record quotes (out/g3t/bitid.py, the
# trajectories of the FAST subset's scenes, two guided calibration cases,
# 4.1's guided cascade and 4.3c's guided tackle, file for file).

def _r4_guides():
    """The exporter's guides on 4.1's guided cascade (A, B, C) and on the
    whole r4 at f = 0 (every guided body), compiled, with their bodies'
    meshes' extents (m, the body frame of the scene)."""
    from involve.scene import Scene
    import level4
    out = []
    sc41, _ = level4.cascade(guides=True)
    path, _ = levelG.whole(None, 0.0, guides=True)
    for sc in (sc41, Scene.load(path)):
        for b in sc.bodies:
            if b.guides:
                out.append((f"{os.path.basename(os.path.dirname(sc.path))}/{b.name}",
                            [G.compile_guide(g) for g in b.guides]))
    return out


def test_G_3t_guide_lower(cases):
    """_guides_warp.guide_lower (the culling's surface bound, rung G.3t)
    never exceeds the distance it bounds: for every primitive and rim case
    and every guide the exporter writes on r4 (4.1's cascade and the whole
    r4 at f = 0), at points on and off every guide of the set (its samples
    moved up to 3 mm along random directions, and points scattered over
    the set's extent), guide_lower <= |sd| of the guide's own query - and
    the culled nearest-guide search (k_guides_nearest, culled by guide_far)
    finds the least |sd| of every guide's own Warp query, the guide of
    the unculled search (its first least, the order the kernel visits
    them) wherever that least is not a tie, and its distance is the NumPy
    query's.  Not the index at a tie: the sets hold guides at the same
    distance from a point (a primitive case and a rim case on one surface;
    a face and the bore it meets), and two compilations of guide_query
    (k_guides_nearest, k_guides_lower; or NumPy) round them 1 ulp apart -
    46 of 8000 points on `cases` against NumPy, 2 on r4's B between the
    kernels, every one a tie within 4e-18 m.  The solver's own searches
    are proved unchanged by the design record's bit-identity runs."""
    from involve import _guides_warp as W
    rng = np.random.default_rng(11)
    sets = [("cases", [G.compile_guide(c["guide"]) for c in cases.values()]
             + [G.compile_guide(c["guide"]) for c in levelG.rim_cases(_delta())])] + _r4_guides()
    for name, Cs in sets:
        S = np.concatenate([G.sample(C, 5e-4, along=5e-4)[0] for C in Cs])
        S = S[rng.choice(len(S), min(len(S), 3000), replace=False)]
        u = rng.normal(size=S.shape)
        u /= np.linalg.norm(u, axis=1)[:, None]
        P = np.concatenate([S, S + u * rng.uniform(0, 3e-3, len(S))[:, None],
                            rng.uniform(S.min(0) - 2e-3, S.max(0) + 2e-3, (2000, 3))])
        lb, sd = W.lower_bounds(Cs, P)
        worst = float(np.max(lb - sd))
        culled = float(np.mean(lb > 4e-4))
        print(f"\n  {name}: {len(Cs)} guides x {len(P)} points: max(bound - |sd|) {worst:.3e} m; "
              f"bound past 0.4 mm on {100 * culled:.1f} % of the pairs")
        assert worst <= 0.0, (name, worst)
        sdn, cpn, nn, wh = G.query_many(Cs, P)
        s2, c2, n2, w2 = W.nearest(Cs, P)
        ref = np.argmin(sd, axis=1)
        least = sd[np.arange(len(P)), ref]
        tie = np.abs(sd[np.arange(len(P)), w2] - least) <= 1e-15 * least + 1e-18
        assert ((ref == w2) | tie).all(), (name, int((~((ref == w2) | tie)).sum()))
        assert int((ref != w2).sum()) <= 0.01 * len(P), (name, int((ref != w2).sum()))
        assert np.abs(sdn - s2).max() < 1e-12


def test_G_3t_sharp_clear():
    """solver.sharp_clear (the wrap queries' prefilter, rung G.3t) never
    says 'clear' where the full mesh query at the same reach returns a
    face whose closest feature is a wrap feature (k_wrap_detect's and
    wrap_owned's count), on 4.1's guided cascade: at points over each
    body's sharp faces and over its whole surface, moved up to two
    reaches off it (the solver's own meshes, body frame); and it does
    clear most of the surface (what the rung buys)."""
    import _g3t_kernels as K
    import level4
    from involve.gpu import warp
    from involve.solver import Solver, WRAP_MIN_TURN_DEG, WRAP_REACH, DEVICE
    wp = warp()
    sc, _ = level4.cascade(guides=True)
    sol = Solver(sc)
    rng = np.random.default_rng(12)
    r = float(np.min(sol.rad.numpy()[:sol.n]))
    reach = r * float(WRAP_REACH)
    ft = sol.fturn.numpy().reshape(-1, 6)
    fo = sol.face_off.numpy()
    for b, tm in enumerate(sol.trimeshes):
        if tm is None or sol.sharp_meshes[b] is None:
            continue
        nf = len(tm.faces)
        sharp = np.flatnonzero((ft[fo[b]:fo[b] + nf] >= math.radians(WRAP_MIN_TURN_DEG)).any(axis=1))
        pts = []
        for faces in (sharp, np.arange(nf)):
            f = rng.choice(faces, 20000)
            w = rng.dirichlet(np.ones(3), len(f))
            q = np.einsum("ij,ijk->ik", w, tm.vertices[tm.faces[f]])
            u = rng.normal(size=q.shape)
            u /= np.linalg.norm(u, axis=1)[:, None]
            pts.append(q + u * rng.uniform(0, 2 * reach, len(q))[:, None])
        P = np.concatenate(pts)
        p = wp.array(P, dtype=wp.vec3d, device=DEVICE)
        counted = wp.zeros(len(P), dtype=int, device=DEVICE)
        clear = wp.zeros(len(P), dtype=int, device=DEVICE)
        wp.launch(K.k_sharp_probe, dim=len(P), device=DEVICE, inputs=[
            p, b, reach, sol.mesh_id, sol.sharp_id, sol.mverts, sol.mfaces, sol.vert_off, sol.face_off, sol.fpn,
            sol.fturn, counted, clear])
        cn, cl = counted.numpy(), clear.numpy()
        print(f"\n  {sol.bodies[b].name}: {len(sharp)} of {nf} faces sharp; {len(P)} points, {int(cn.sum())} counted "
              f"by the full query, {int(cl.sum())} cleared by sharp_clear, missed {int((cn & cl).sum())}")
        assert int(cn.sum()) > 0
        assert int((cn & cl).sum()) == 0
        assert cl[len(P) // 2:].mean() > 0.5


G3T_SCENES = {"4.1 cascade": lambda: __import__("level4").cascade(guides=True)[0].path,
              "4.3c tackle": lambda: __import__("level4").tackle(guides=True)[0].path,
              "r4 f 0": lambda: levelG.whole(None, 0.0, guides=True)[0]}


@pytest.mark.parametrize("name", list(G3T_SCENES))
def test_G_3t_throughput(name):
    """The substep's cost after rung G.3t at true inertia, and the GPU's
    run-to-run determinism: two fresh Solvers of the scene run the same
    substeps (its adaptive substep, from t = 0), their states equal to the
    bit (every array of Solver.state()); the wall time a substep over the
    second run's last half, printed with the scene's size (the design
    record's table).  The answers are G.2's (bit-identical on the CPU,
    the design record), so this measures cost alone."""
    import hashlib
    import time
    from involve.gpu import warp
    from involve.scene import Scene
    from involve.solver import Solver
    wp = warp()
    sc = Scene.load(G3T_SCENES[name]())
    sc.design_check = False
    K = 60
    digests, wall = [], None
    for run in range(2):
        sol = Solver(sc)
        for k in range(K):
            if k == K // 2:
                wp.synchronize()
                t0 = time.time()
            sol.substep()
        wp.synchronize()
        wall = (time.time() - t0) / (K - K // 2)
        st = sol.state()
        h = hashlib.sha256()
        for key in sorted(st):
            if isinstance(st[key], np.ndarray):
                h.update(key.encode())
                h.update(np.ascontiguousarray(st[key]).tobytes())
        digests.append(h.hexdigest())
    print(f"\n  {name}: {sol.n} particles, {sol.nb} bodies, dt {sol.dt * 1e6:.2f} us, {wall * 1e3:.2f} ms a substep; "
          f"state sha {digests[0][:16]} / {digests[1][:16]}")
    assert digests[0] == digests[1]
