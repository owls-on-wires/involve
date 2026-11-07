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
