"""The design check: what a design's geometry asks of the solver, judged at
scene load, before the solver is built (rung G.1).

WHY.  The level-4 ladder found, one rung at a time at hours a rung, the
same class of design fault three times - a cord turning over a SQUARE edge
it crosses obliquely, pulled along it far over mu into a floor-and-wall
corner: a saddle the solver cannot run and a corner a real cord wears on
(B's tackle web, the foot's finger fairlead, the bulkhead skirt's
fairlead) - and the other limits of the model one run at a time (crests
narrower than a particle, cords inside the contact margin of two walls,
anchors whose statics their wraps cannot hold, a drum whose chords cut
its crests).  The user asked on 2026-11-06 for a check that finds every
instance of them on the geometry, before a run: this module.  Its
prototype is the geometry audit (out/geometry-audit/audit.py, REPORT.md),
which laid the design's routes itself; here the scene's own laid cords
(Cable.points, the particles the solver starts from) are judged against
the scene's own meshes, with the solver's own constants, and nothing of
the design is known but what the scene says.

WHAT IS JUDGED (classes; every threshold from the constant it stands for,
`thresholds()`; numbers in the scene's units):
1 oblique approach to a sharp straight edge: a sharp feature line (faces
  turning >= WRAP_MIN_TURN_DEG, convex - solver.feature_turns' rule;
  edges whose directions turn under it at a vertex are one line) that
  carries part of the cord's turn (>= WRAP_MIN_TURN_DEG of it), where the
  pull of the cord's two runs has a component ALONG the edge over mu (the
  scene's friction table, the cord on that body) times its component
  across it, and over the lay's own noise (the largest net pull per unit
  tension on the cable's free particles, measured on the scene): a single
  edge cannot hold that by friction, the cord walks along it.
2 saddle: two sharp lines more than SEAT_ANGLE_DEG apart, both carrying
  the turn within a segment of each other (two edges crossing at a
  corner); or a sharp line carrying the turn beside a crease (the cord
  bearing on two faces' interiors more than SEAT_ANGLE_DEG apart: a
  floor-and-wall corner).  The wrap cannot measure a cord round both: a
  segment is short by about spacing (1 - cos(phi / 2)) of the lesser
  turn phi (the short read).
3 a ridge or gap narrower than a particle: two near-parallel sharp lines
  (within SEAT_ANGLE_DEG) closer than the solver's spacing, one touched
  and the other within WRAP_REACH r.  On a body the solver does not wrap
  (Body.wrap false, the drum) it runs as chords, which class 8's ripple
  guard judges.
4 tessellated rims: a curved sharp line (its vertices turning more than
  RIM_MIN_TURN x 1e3) the cord touches - a valley rim (a hole's or a
  slot's rim, the material outside the curve) is handled by rung 4.3c's
  rim interpolant; a ridge rim is the open limitation (the kinked max);
  a straight square edge turned over alone; a graze.
5 long clearance holes: a stretch of cord enclosed by one body (every one
  of HOLE_RAYS rays across it hits that body within the probe, d + 2
  contact_margin) longer than 2 spacings, whose nearest wall is inside the
  contact margin: a block of free particles each tracked against the
  hole's walls (rung 4.4a's chatter and strikes).
6 anchors: the ratio across every mid-cord pin from the scene's laid
  statics (the declared pretension of the runs either side) against the
  capacity the pin declares; the statics themselves - each moving body's
  balance along its joint under the declared tensions, gravity and the
  loads at t = 0, the cords' pull summed over the particles that bear on
  it (laid within LAY_TOUCH, a pin, a knot's bead) - must close to the
  lay's own noise times the tension on the body; and no run pushes.
7 resin: the material under every cord contact and under every guide's
  patch (rays along the inward normal) against Scene.min_wall less 2
  mesh_deflection (the mesh's own error, both faces).  A guide is
  measured over its interior (guides.interior: min_wall in from each
  edge): at its edge a ray leaves through the cut that ends it, a
  corner's reading, not a wall's.
8 the model's other limits: a drawn waypoint (Cable.drawn) the laid cord
  leaves by more than 2 spacings past its allowance (the exporter's own
  lay rule); a cord inside the contact margin of two bodies at once (a
  bridge; at tier 2 a free body's play can pinch it); the chord ripple of
  a cord taking off a body the solver does not wrap - its segment cuts
  the crest corner the take-off turns over by spacing (1 - cos(theta /
  2)), theta the take-off's fleet (its angle out of the plane normal to
  the body's axis), which over the free run to the next contact is EA
  err / run of tension - against the running tension the cable declares.

SEVERITIES.  REFUSE: the solver cannot run it (a saddle, an oblique edge
beside one, a ridge narrower than a particle on a wrapped body, statics
that do not close or a run that pushes, drift beyond the lay's rule, a
ripple over the running tension): raises check.DesignUnrunnable at load,
events `design_unrunnable` {region, class, number, threshold, source, at,
proposal}.  WARN: it runs, a real part misbehaves or the solver reports it
(an oblique edge alone, a ridge rim, a long tight hole, an anchor over its
capacity, thin resin, a tier-2 pinch): `design_warning` events in the run's
summary.  NOTE: known and handled (valley rims, square edges turned over,
grazes, tier-1 bridges, the drum's crests).  A refusal is overridable only
by Scene.acknowledged [{region, reason}] (fnmatch patterns on the region,
`<body>/<cable>/c<class>`): the run starts, and its summary says "ran on
acknowledged faults".  The check proposes fixes in design terms (design.md
beside summary.md) and NEVER alters the geometry or the scene.

WHAT IT DOES NOT FIND (by construction): faults of a cord state the scene
does not lay (slack, a cut chain, a retraction's reversal - a taut lay
cannot place them), cable-cable contact (Involve has none), the wraps a
pin stands for (anchors are pins), and anything between t = 0 and the
run's end: it judges the geometry at the scene's start, so a design is
checked at several extensions by exporting several scenes (mk2's
src/verify_design.py).
"""

import fnmatch
import hashlib
import math
import os
import re
from dataclasses import dataclass, field

import numpy as np

from .monitors import Event

SEVERITIES = ("REFUSE", "WARN", "NOTE")
HOLE_RAYS = 8                 # directions across the cord for the hole test (class 5)
WALL_DEPTH = 5e-3             # m: how deep a wall ray looks (class 7; thicker walls are not the matter)
_SOLVER_SRC = None


def solver_constant(name):
    """A module constant of involve/solver.py, read from its source - so the
    design check needs no Warp (it runs before the solver is built, and on
    machines without a GPU): `NAME = value` or `NAME = wp.constant(f64(value))`."""
    global _SOLVER_SRC
    if _SOLVER_SRC is None:
        with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "solver.py")) as fh:
            _SOLVER_SRC = fh.read()
    m = re.search(rf"^{name}\s*=\s*(?:wp\.constant\((?:f64\()?)?([-+0-9.eE]+)", _SOLVER_SRC, re.M)
    if not m:
        raise KeyError(name)
    return float(m.group(1))


def thresholds(scene):
    """{name: (value, source)} of every threshold the check uses, each from
    its constant or the scene's own numbers (written into design.md)."""
    from .lay import LAY_TOUCH
    s = scene.solver
    return {
        "WRAP_MIN_TURN_DEG": (solver_constant("WRAP_MIN_TURN_DEG"), "solver.WRAP_MIN_TURN_DEG: a sharp feature, "
                              "and the least share of a cord's turn over a line that counts"),
        "SEAT_ANGLE_DEG": (solver_constant("SEAT_ANGLE_DEG"), "solver.SEAT_ANGLE_DEG: two lines or two walls apart"),
        "SEAT_TOUCH": (solver_constant("SEAT_TOUCH"), "solver.SEAT_TOUCH: touching, within SEAT_TOUCH r"),
        "WRAP_REACH": (solver_constant("WRAP_REACH"), "solver.WRAP_REACH: features within WRAP_REACH r"),
        "RIM_MIN_TURN": (solver_constant("RIM_MIN_TURN"), "solver.RIM_MIN_TURN: collinear edges are one line"),
        "spacing": (float(s.spacing), "scene.solver.spacing"),
        "contact_margin": (float(s.contact_margin), "scene.solver.contact_margin"),
        "LAY_TOUCH": (LAY_TOUCH, "lay.LAY_TOUCH: a laid particle bears on a body within it"),
        "mesh_deflection": (scene.mesh_deflection, "scene.mesh_deflection"),
        "min_wall": (scene.min_wall, "scene.min_wall"),
    }


# ---------------------------------------------------------------------------
# Findings and the report
# ---------------------------------------------------------------------------
@dataclass
class Finding:
    cls: int
    severity: str
    region: str                 # "<body>/<cable>/c<class>"
    what: str
    number: float | None
    threshold: float | None
    source: str
    cable: str | None = None
    body: str | None = None
    at: list | None = None      # m, world (the scene's frame at t = 0)
    proposal: str = ""
    detail: dict = field(default_factory=dict)
    acknowledged: str | None = None   # the reason, when Scene.acknowledged covers a refusal

    def event(self):
        mon = {"REFUSE": "design_unrunnable", "WARN": "design_warning", "NOTE": "design_note"}[self.severity]
        d = {"region": self.region, "class": self.cls, "severity": self.severity, "what": self.what,
             "number": self.number, "threshold": self.threshold, "source": self.source,
             "at_mm": None if self.at is None else [round(v * 1e3, 4) for v in self.at]}
        if self.acknowledged:
            d["acknowledged"] = self.acknowledged
        return Event(t=0.0, monitor=mon, cable=self.cable, body=self.body, detail=d)


@dataclass
class Report:
    findings: list
    thresholds: dict
    scene_path: str | None = None
    wall: float = 0.0
    stats: dict = field(default_factory=dict)

    def refusals(self):
        """The `design_unrunnable` events no acknowledgement covers."""
        return [f.event() for f in self.findings if f.severity == "REFUSE" and not f.acknowledged]

    def events(self):
        """Every finding as an event (refusals included; acknowledged ones carry their reason)."""
        return [f.event() for f in self.findings]

    def acknowledged(self):
        return [f for f in self.findings if f.acknowledged]

    def by(self, severity):
        return [f for f in self.findings if f.severity == severity]

    def notes(self):
        """Lines for a run's summary.md."""
        out = [f"design check: {len(self.by('REFUSE'))} REFUSE, {len(self.by('WARN'))} WARN, "
               f"{len(self.by('NOTE'))} NOTE ({self.wall:.1f} s; design.md)"]
        if self.acknowledged():
            out.append("ran on acknowledged faults: " + "; ".join(f"{f.region} ({f.acknowledged})"
                                                                  for f in self.acknowledged()))
        return out

    def write(self, path, title="Design check"):
        """design.md: every finding by severity, its number against its
        threshold and the threshold's source, where, and the fix it
        proposes in design terms; then the thresholds."""
        lines = [f"# {title}", ""]
        if self.scene_path:
            lines.append(f"- scene: {self.scene_path}")
        lines += [f"- {n}" for n in self.notes()]
        for k, v in self.stats.items():
            lines.append(f"- {k}: {v}")
        for sev in SEVERITIES:
            fs = self.by(sev)
            lines += ["", f"## {sev} ({len(fs)})", ""]
            if not fs:
                lines.append("None.")
            for f in fs:
                ack = f" - ACKNOWLEDGED: {f.acknowledged}" if f.acknowledged else ""
                num = "" if f.number is None else f"{f.number:.6g}"
                thr = "" if f.threshold is None else f"{f.threshold:.6g}"
                at = "" if f.at is None else f" at {np.round(np.asarray(f.at) * 1e3, 3).tolist()} mm"
                lines.append(f"- **{f.region}** (class {f.cls}) {f.what}: {num} against {thr} ({f.source}){at}{ack}")
                if f.proposal:
                    lines.append(f"  - proposed: {f.proposal}")
        lines += ["", "## Thresholds", ""]
        for k, (v, src) in self.thresholds.items():
            lines.append(f"- {k} = {v}: {src}")
        with open(path, "w") as fh:
            fh.write("\n".join(lines) + "\n")
        return path


# ---------------------------------------------------------------------------
# Geometry helpers (the audit's, unchanged in substance)
# ---------------------------------------------------------------------------
def _unit(v):
    n = np.linalg.norm(v)
    return v / n if n > 0 else v


def _ang(u, v):
    return math.degrees(math.acos(max(-1.0, min(1.0, float(_unit(u) @ _unit(v))))))


def _line_ang(u, v):
    return math.degrees(math.acos(min(1.0, abs(float(_unit(u) @ _unit(v))))))


def _dir(X, i):
    i = max(0, min(len(X) - 2, i))
    return _unit(X[i + 1] - X[i])


def _runs(mask, gap=1):
    idx = np.nonzero(mask)[0]
    if len(idx) == 0:
        return []
    out = [[idx[0], idx[0]]]
    for i in idx[1:]:
        if i - out[-1][1] <= gap + 1:
            out[-1][1] = i
        else:
            out.append([i, i])
    return [tuple(x) for x in out]


def seg_seg(P0, P1, Q0, Q1):
    """Closest distance between segments P0P1 and Q0Q1 (row-wise)."""
    d1, d2, r = P1 - P0, Q1 - Q0, P0 - Q0
    a = np.einsum("ij,ij->i", d1, d1)
    e = np.einsum("ij,ij->i", d2, d2)
    f = np.einsum("ij,ij->i", d2, r)
    c = np.einsum("ij,ij->i", d1, r)
    b = np.einsum("ij,ij->i", d1, d2)
    den = a * e - b * b
    s = np.where(den > 1e-30, np.clip((b * f - c * e) / np.where(den > 1e-30, den, 1.0), 0, 1), 0.0)
    t = (b * s + f) / np.maximum(e, 1e-300)
    t1 = np.clip(t, 0, 1)
    s = np.where(t != t1, np.clip((b * t1 - c) / np.maximum(a, 1e-300), 0, 1), s)
    D = (P0 + d1 * s[:, None]) - (Q0 + d2 * t1[:, None])
    return np.linalg.norm(D, axis=1)


def _seg_dist(P, Q):
    """Distance from each point P to the polyline Q."""
    P, Q = np.asarray(P, float), np.asarray(Q, float)
    A, B = Q[:-1], Q[1:]
    AB = B - A
    L2 = np.maximum(np.einsum("ij,ij->i", AB, AB), 1e-300)
    out = np.empty(len(P))
    for k, p in enumerate(P):
        t = np.clip(np.einsum("ij,ij->i", p - A, AB) / L2, 0, 1)
        out[k] = float(np.min(np.linalg.norm(A + AB * t[:, None] - p, axis=1)))
    return out


def _make_mq(V, F, name=None):
    """proximity.MeshQuery of a CROPPED mesh, kept in its whole mesh's
    winding (MeshQuery's constructor re-winds a mesh of negative signed
    volume, which means nothing for an open crop)."""
    from scipy.spatial import cKDTree

    from .proximity import MeshQuery, pseudo_normals
    mq = MeshQuery.__new__(MeshQuery)
    mq.name = name
    mq.V = np.asarray(V, float)
    mq.F = np.asarray(F, np.int64)
    mq.pn = pseudo_normals(mq.V, mq.F)
    mq.T = mq.V[mq.F]
    mq.lo, mq.hi = mq.T.min(axis=1), mq.T.max(axis=1)
    mq.centre = 0.5 * (mq.lo + mq.hi)
    mq.rad = np.linalg.norm(mq.hi - mq.lo, axis=1) / 2
    med = float(np.median(mq.rad)) if len(mq.rad) else 0.0
    small = mq.rad <= 4.0 * med
    mq.small = np.nonzero(small)[0]
    mq.big = np.nonzero(~small)[0]
    mq.r_small = float(mq.rad[mq.small].max()) if len(mq.small) else 0.0
    mq.tree = cKDTree(mq.centre[mq.small]) if len(mq.small) else None
    mq.bbox = (mq.V.min(axis=0), mq.V.max(axis=0)) if len(mq.V) else (np.zeros(3), np.zeros(3))
    return mq


def sharp_features(tm, min_turn_deg, rim_min_turn):
    """The sharp convex edges of trimesh `tm` (faces turning >= min_turn_deg:
    solver.feature_turns' rule) and their LINES (edges meeting at a vertex
    whose directions turn under min_turn_deg, joined transitively:
    rim_neighbours' rule): per edge its ends, direction, length, turn, the
    face normals and their bisector, the line, the line's curvature there
    and whether the line is curved (a vertex turn over rim_min_turn x 1e3)."""
    V = np.asarray(tm.vertices, float)
    adj = np.asarray(tm.face_adjacency, np.int64)
    ae = np.asarray(tm.face_adjacency_edges, np.int64)
    ang = np.asarray(tm.face_adjacency_angles, float)
    cvx = np.asarray(tm.face_adjacency_convex)
    fn = np.asarray(tm.face_normals, float)
    sel = cvx & (ang >= math.radians(min_turn_deg))
    ae, ang, adj = ae[sel], ang[sel], adj[sel]
    p0, p1 = V[ae[:, 0]], V[ae[:, 1]]
    ln = np.linalg.norm(p1 - p0, axis=1)
    e = (p1 - p0) / np.maximum(ln, 1e-300)[:, None]
    n1, n2 = fn[adj[:, 0]], fn[adj[:, 1]]
    nb = n1 + n2
    nb /= np.maximum(np.linalg.norm(nb, axis=1), 1e-300)[:, None]
    m = len(ae)
    parent = np.arange(m)

    def root(i):
        while parent[i] != i:
            parent[i] = parent[parent[i]]
            i = parent[i]
        return i
    inc = {}
    for j, (u, v) in enumerate(ae):
        inc.setdefault(int(u), []).append(j)
        inc.setdefault(int(v), []).append(j)
    lim = math.radians(min_turn_deg)
    vturn = np.zeros(m)
    nbr = [[] for _ in range(m)]
    for vtx, js in inc.items():
        for a_ in range(len(js)):
            for b_ in range(a_ + 1, len(js)):
                i, j = js[a_], js[b_]
                di = e[i] if ae[i, 1] == vtx else -e[i]
                dj = e[j] if ae[j, 0] == vtx else -e[j]
                t = math.acos(max(-1.0, min(1.0, float(di @ dj))))
                if t < lim:
                    ri, rj = root(i), root(j)
                    if ri != rj:
                        parent[ri] = rj
                    vturn[i] = max(vturn[i], t)
                    vturn[j] = max(vturn[j], t)
                    nbr[i].append((j, di, dj, t))
                    nbr[j].append((i, -dj, -di, t))
    line = np.array([root(i) for i in range(m)], np.int64)
    kappa = np.zeros((m, 3))
    for i in range(m):
        ks = []
        for j, di, dj, t in nbr[i]:
            if t > rim_min_turn:
                k = dj - di
                nk = np.linalg.norm(k)
                if nk > 0:
                    ks.append(k / nk * (t / (0.5 * (ln[i] + ln[j]))))
        if ks:
            kappa[i] = np.mean(ks, axis=0)
    curved = np.zeros(m, bool)
    for lid in np.unique(line):
        idx = np.nonzero(line == lid)[0]
        curved[idx] = bool((vturn[idx] > rim_min_turn * 1e3).any())
    return {"p0": p0, "p1": p1, "mid": 0.5 * (p0 + p1), "e": e, "len": ln, "turn": ang, "n1": n1, "n2": n2,
            "nb": nb, "line": line, "kappa": kappa, "vturn": vturn, "curved": curved}


def _seg_edges(X, E, tree, reach):
    """(segment i, edge j, distance) for every segment of X and sharp edge
    within `reach` of each other."""
    if tree is None or len(X) < 2:
        return np.zeros(0, np.int64), np.zeros(0, np.int64), np.zeros(0)
    A, B = X[:-1], X[1:]
    mid = 0.5 * (A + B)
    half = 0.5 * np.linalg.norm(B - A, axis=1)
    hmax = 0.5 * float(E["len"].max())
    lists = tree.query_ball_point(mid, half + hmax + reach)
    si = np.concatenate([np.full(len(l_), i, np.int64) for i, l_ in enumerate(lists)]) if len(lists) else np.zeros(0, int)
    ej = np.concatenate([np.asarray(l_, np.int64) for l_ in lists]) if len(lists) else np.zeros(0, int)
    if len(si) == 0:
        return si, ej, np.zeros(0)
    d = seg_seg(A[si], B[si], E["p0"][ej], E["p1"][ej])
    ok = d <= reach
    return si[ok], ej[ok], d[ok]


# MeshQuery.segment_hits builds every (segment, face) candidate pair at
# once - each face whose bounding sphere meets the sphere round the
# segment's middle - ~24 floats a pair.  A wall ray WALL_DEPTH long on a
# fine mesh (mk2's parts at 0.5 um deflection) has ~10k faces in that
# sphere: mk2's guides' rays asked for 31 M pairs at once, then 21 M for
# 2000 rays, past the box's 20 GB cgroup (killed twice, rung G.1).  So the
# rays are cut into pieces no longer than twice the mesh's largest small
# face (the sphere round a piece then holds only the faces along it) and
# the pieces queried HITS_CHUNK at a time.  The answer is the same hits
# (each piece's crossings are its segment's, t mapped back); a crossing
# exactly at a piece's end can be counted twice, which wall_under (the
# next crossing must be 0.1 um further on) and _holes (the nearest hit)
# do not see.
HITS_CHUNK = 20000


def segment_hits_chunked(mq, P0, P1, chunk=HITS_CHUNK):
    """mq.segment_hits(P0, P1) in short pieces, `chunk` pieces a call: the
    same (segment, face, t) crossings, t along the whole segment."""
    P0, P1 = np.asarray(P0, float), np.asarray(P1, float)
    if len(P0) == 0:
        return np.zeros(0, np.int64), np.zeros(0, np.int64), np.zeros(0)
    piece = 2.0 * max(float(mq.r_small), 1e-9)
    L = np.linalg.norm(P1 - P0, axis=1)
    m = np.maximum(1, np.ceil(L / piece)).astype(np.int64)
    seg = np.repeat(np.arange(len(P0)), m)
    j = np.arange(len(seg)) - np.repeat(np.cumsum(m) - m, m)
    mm = m[seg].astype(float)
    D = P1 - P0
    A = P0[seg] + D[seg] * (j / mm)[:, None]
    B = P0[seg] + D[seg] * ((j + 1) / mm)[:, None]
    S, Fh, T = [], [], []
    for a in range(0, len(seg), chunk):
        si, fi, t = mq.segment_hits(A[a:a + chunk], B[a:a + chunk])
        k = si + a
        S.append(seg[k])
        Fh.append(fi)
        T.append((j[k] + t) / mm[k])
    return np.concatenate(S), np.concatenate(Fh), np.concatenate(T)


def wall_under(mq, P, U, depth=WALL_DEPTH):
    """Material thickness (m) under surface points P along -U (their
    outward normals): a ray from 1 um outside, the distance between its
    entry (within 3 um of P, else nan: the point is off the material) and
    its next crossing."""
    if len(P) == 0:
        return np.zeros(0)
    eps = 1e-6
    P0 = P + U * eps
    P1 = P - U * depth
    si, fi, t = segment_hits_chunked(mq, P0, P1)
    out = np.full(len(P), np.nan)
    Lr = depth + eps
    order = np.argsort(si, kind="stable")
    si, t = si[order], t[order]
    bounds = np.searchsorted(si, np.arange(len(P) + 1))
    for k in range(len(P)):
        tk = np.sort(t[bounds[k]:bounds[k + 1]]) * Lr
        if len(tk) >= 2 and tk[0] < 3 * eps:
            nxt = tk[tk > tk[0] + 1e-7]
            if len(nxt):
                out[k] = nxt[0] - tk[0]
    return out


def _creases(mq, X, pts, reach, seat_cos):
    """Indices of the points touching two faces of the body by their
    interiors whose normals are more than SEAT_ANGLE_DEG apart (a cord in
    a concave corner, pressed on both: the solver's crease)."""
    from .proximity import closest_on_triangles
    if not pts:
        return []
    P = X[pts]
    pi, fi = mq.candidates(P, reach)
    if len(pi) == 0:
        return []
    T = mq.T[fi]
    c, feat = closest_on_triangles(P[pi], T[:, 0], T[:, 1], T[:, 2])
    d = np.linalg.norm(P[pi] - c, axis=1)
    ok = (feat == 6) & (d <= reach)
    out = []
    for k in np.unique(pi[ok]):
        m = ok & (pi == k)
        n = mq.pn[fi[m], 6]
        if len(n) > 1 and (n @ n.T).min() < seat_cos:
            out.append(int(pts[k]))
    return out


# ---------------------------------------------------------------------------
# Bodies: cropped meshes in their own frames, their sharp features (cached)
# ---------------------------------------------------------------------------
CROP = 6e-3        # m: the mesh kept within this of the scene's cords (memory; the wall rays look WALL_DEPTH deep)


def _inv_pose(b, X):
    from .proximity import rotate_rows
    P = np.asarray(X, float) - np.asarray(b.position, float)
    q = b.quaternion
    if q is not None:
        P = rotate_rows([-q[0], -q[1], -q[2], q[3]], P)
    return P


def _rot(b, V):
    from .proximity import rotate_rows
    return np.asarray(V, float) if b.quaternion is None else rotate_rows(b.quaternion, np.asarray(V, float))


class _Body:
    """One body's mesh cropped to CROP of the scene's cords, in its own
    frame, with its sharp features (cached beside the mesh on the mesh's
    bytes, the crop and the thresholds)."""

    def __init__(self, scene, b, roi, th, cache=True):
        import trimesh
        from scipy.spatial import cKDTree
        self.b = b
        path = scene.mesh_path(b)
        h = hashlib.sha256()
        with open(path, "rb") as fh:
            h.update(fh.read())
        h.update(np.round(roi, 5).tobytes())
        h.update(repr((CROP, th["WRAP_MIN_TURN_DEG"][0], th["RIM_MIN_TURN"][0], 1)).encode())
        ck = os.path.join(os.path.dirname(path), f".design-{os.path.basename(path)[:-4]}-{h.hexdigest()[:12]}.npz")
        if cache and os.path.exists(ck):
            z = np.load(ck, allow_pickle=True)
            self.V, self.F, self.E = z["V"], z["F"], z["E"].item()
        else:
            tm = trimesh.load(path, force="mesh")
            if len(roi):
                tree = cKDTree(roi)
                dmin, _ = tree.query(tm.vertices, k=1, distance_upper_bound=CROP)
                keepf = np.isfinite(dmin)[tm.faces].any(axis=1)
            else:
                keepf = np.zeros(len(tm.faces), bool)
            sub = trimesh.Trimesh(tm.vertices, tm.faces[keepf], process=False)
            sub.remove_unreferenced_vertices()
            self.V = np.asarray(sub.vertices, float)
            self.F = np.asarray(sub.faces, np.int64)
            self.E = sharp_features(sub, th["WRAP_MIN_TURN_DEG"][0], th["RIM_MIN_TURN"][0]) if len(self.F) else None
            if cache:
                try:
                    np.savez(ck, V=self.V, F=self.F, E=np.array(self.E, dtype=object))
                except OSError:
                    pass
        self.mq = _make_mq(self.V, self.F, name=b.name) if len(self.F) else None
        self.tree = cKDTree(self.E["mid"]) if self.E is not None and len(self.E["mid"]) else None


# ---------------------------------------------------------------------------
# The check
# ---------------------------------------------------------------------------
def _mu(scene, cable, body):
    for a, b, mu in scene.friction:
        if {a, b} == {cable.material, body.material}:
            return float(mu)
    return 0.0


def _lay_noise(X, sd_min, r, tol, held):
    """The lay's own noise on one cable: the largest net pull per unit
    tension, |u_i - u_(i-1)|, on its free particles (touching nothing,
    held by nothing) - an along-edge pull smaller than this cannot be told
    from the lay's settle."""
    if len(X) < 3:
        return 0.0
    u = np.diff(X, axis=0)
    u /= np.maximum(np.linalg.norm(u, axis=1), 1e-300)[:, None]
    f = np.linalg.norm(u[1:] - u[:-1], axis=1)          # at particles 1..n-2
    free = sd_min[1:-1] > r + tol
    for h in held:
        lo, hi = max(0, h - 3), min(len(f), h + 2)
        free[lo:hi] = False
    return float(f[free].max()) if free.any() else 0.0


def _region(X, i0, i1, held, sd, cp, uu, si, ej, dse, E, mq, r, th, mu):
    """The numbers of one contact region (the audit's _region): turn, the
    sharp lines touched and their share of the turn, walls, creases, the
    material under the cord."""
    tol = th["SEAT_TOUCH"][0] * r
    n = len(X)
    at_pin = any(h in held for h in range(max(0, i0 - 2), min(n, i1 + 3)))
    t_in, t_out = _dir(X, i0 - 1), _dir(X, i1)
    turn = _ang(t_in, t_out)
    segs = np.arange(max(0, i0 - 1), min(n - 1, i1 + 1))
    inreg = np.isin(si, segs)
    s_r, e_r, d_r = si[inreg], ej[inreg], dse[inreg]
    lines = {}
    for s_, e_, d_ in zip(s_r, e_r, d_r):
        lid = int(E["line"][e_])
        L_ = lines.setdefault(lid, {"edges": set(), "segs": set(), "dmin": np.inf, "touch": False, "best": e_,
                                    "bestd": np.inf})
        L_["edges"].add(int(e_))
        if d_ < L_["bestd"]:
            L_["bestd"], L_["best"] = d_, int(e_)
        L_["dmin"] = min(L_["dmin"], d_)
        if d_ <= r + tol:
            L_["touch"] = True
            L_["segs"].add(int(s_))
    out_lines = []
    step = float(np.median(np.linalg.norm(np.diff(X, axis=0), axis=1)))
    for lid, L_ in lines.items():
        j = L_["best"]
        e = E["e"][j]
        if L_["touch"]:
            s_lo, s_hi = min(L_["segs"]), max(L_["segs"])
            k = int(math.ceil(2 * r / max(step, 1e-12)))      # a cord diameter beyond its touches
            ta, tb = _dir(X, max(i0 - 1, s_lo - k)), _dir(X, min(i1, s_hi + k))
            phi = 0.0
            for i in range(max(1, s_lo), min(n - 1, s_hi + 2)):
                phi += _ang(X[i] - X[i - 1], X[i + 1] - X[i])
        else:
            ta = tb = t_in
            phi = 0.0
        Dl = tb - ta
        along = abs(float(Dl @ e))
        perp = float(np.linalg.norm(Dl - (Dl @ e) * e))
        idx = np.asarray(sorted(L_["edges"]))
        out_lines.append({"line": lid, "touch": L_["touch"], "clear": L_["dmin"] - r, "e": e, "mid": E["mid"][j],
                          "nb": E["nb"][j], "n1": E["n1"][j], "n2": E["n2"][j],
                          "dihedral_deg": math.degrees(float(E["turn"][idx].max())), "curved": bool(E["curved"][j]),
                          "kappa": E["kappa"][j], "edge_len": float(np.median(E["len"][idx])), "phi_deg": phi,
                          "along": along, "perp": perp,
                          "approach_deg": math.degrees(math.acos(min(1.0, abs(float(t_in @ e))))),
                          "p0s": E["p0"][idx], "p1s": E["p1"][idx], "segs": sorted(L_["segs"])})
    pts = [i for i in range(i0, i1 + 1) if sd[i] <= r + tol and np.isfinite(sd[i])]
    crease = _creases(mq, X, pts, r + th["LAY_TOUCH"][0], math.cos(math.radians(th["SEAT_ANGLE_DEG"][0])))
    P, U = [], []
    for i in pts:
        if np.all(np.isfinite(cp[i])) and np.all(np.isfinite(uu[i])):
            P.append(cp[i])
            U.append(uu[i])
    for ln in out_lines:
        if ln["touch"]:
            e = ln["e"]
            for n_a, n_b in ((ln["n1"], ln["n2"]), (ln["n2"], ln["n1"])):
                w = _unit(np.cross(n_a, e))
                if w @ n_b > 0:
                    w = -w
                P.append(ln["mid"] + w * r)
                U.append(n_a)
    thick = wall_under(mq, np.array(P), np.array(U)) if P else np.zeros(0)
    k_thin = int(np.nanargmin(thick)) if len(thick) and np.isfinite(thick).any() else None
    return {"i0": int(i0), "i1": int(i1), "at_pin": at_pin, "mu": mu, "turn_deg": turn, "lines": out_lines,
            "crease": crease, "at": np.mean(X[i0:i1 + 1], axis=0),
            "wall_min": None if k_thin is None else float(thick[k_thin]),
            "wall_at": None if k_thin is None else np.asarray(P[k_thin])}


def _line_sep(a, b):
    i, j = np.meshgrid(np.arange(len(a["p0s"])), np.arange(len(b["p0s"])), indexing="ij")
    i, j = i.ravel(), j.ravel()
    return float(seg_seg(a["p0s"][i], a["p1s"][i], b["p0s"][j], b["p1s"][j]).min())


def _classify(reg, r, th, noise, wrapped):
    """[(class, severity, what, number, threshold, source, at (body frame), proposal, detail)] for one region."""
    out = []
    if reg["at_pin"]:
        return out             # the wraps a pin stands for: class 6
    WMIN = th["WRAP_MIN_TURN_DEG"][0]
    SEAT = th["SEAT_ANGLE_DEG"][0]
    spacing = th["spacing"][0]
    mu = reg["mu"]
    touched = [ln for ln in reg["lines"] if ln["touch"]]
    carrying = [ln for ln in touched if ln["phi_deg"] > 0.0]
    turn = reg["turn_deg"]
    floor = max(noise, 0.0)
    # Class 1 judges a STRAIGHT sharp edge, which a cord pulled along walks
    # down to its end (a wall, a corner).  A curved line that is a valley
    # under the cord - a round hole's rim, curving up towards the cord either
    # side of its low point (class 4's valley) - self-centres it: pulled
    # along, the cord rides up the rim until it crosses it square, a few
    # microns on (24 um for 3.4 deg on a 0.4 mm hole), and the solver runs
    # such rims with its interpolant (rung 4.3c).  Its along / across pull
    # was read off the one edge nearest the cord, while the cord, a diameter
    # across, spans a dozen 28 um rim edges turning 4 deg each: r4's chain
    # cords through C's top holes read 86.6 deg to the edge, 0.051 - 0.054
    # against mu 0.05 (rung G.1's WARN; rung G.1b found it a fault of the
    # check: test_G_1b_class1_valley_rim).  Ridge rims and straight lines
    # are judged as before.
    obl = [ln for ln in (carrying if wrapped else [])
           if ln["phi_deg"] >= WMIN and ln["along"] > max(mu * ln["perp"], floor)
           and not (ln["curved"] and float(ln["kappa"] @ ln["nb"]) > 0)]
    saddle = None
    for a in range(len(carrying)):
        for b in range(a + 1, len(carrying)):
            A_, B_ = carrying[a], carrying[b]
            if _line_ang(A_["e"], B_["e"]) > SEAT and min(A_["phi_deg"], B_["phi_deg"]) >= WMIN and \
                    min(abs(i - j) for i in A_["segs"] for j in B_["segs"]) <= 1:
                saddle = ("two sharp edges crossing", A_, B_)
                break
        if saddle:
            break
    cr = reg["crease"]
    if saddle is None and cr and turn >= WMIN:
        near = [ln for ln in carrying if ln["phi_deg"] >= WMIN and min(abs(i - j) for i in ln["segs"] for j in cr) <= 1]
        if near:
            saddle = ("a sharp edge beside a second wall (a floor-and-wall corner)", near[0], None)
    if not wrapped:
        saddle = None if saddle is None or saddle[2] is None else saddle    # chords on an unwrapped body: class 3/8
    fix_round = ("round the edge the cord turns over (a radius it crosses square) or turn the fairlead square to "
                 "the cord's approach, so the cord crosses one rounded edge at right angles and nothing pulls it "
                 "along the edge into a wall")
    if obl:
        ln = max(obl, key=lambda q: q["along"] / max(q["perp"], 1e-12))
        ratio = ln["along"] / max(ln["perp"], 1e-12)
        out.append((1, "REFUSE" if saddle else "WARN",
                    f"oblique approach to a sharp edge: along / across pull ({ln['approach_deg']:.1f} deg to the edge, "
                    f"{ln['phi_deg']:.1f} deg of the turn on it)" + (", beside a saddle" if saddle else
                                                                     ": a real cord walks along it"),
                    ratio, max(mu, floor / max(ln["perp"], 1e-12)), "the friction table's mu (cord on this body); "
                    "the lay's noise", ln["mid"], fix_round, {"approach_deg": ln["approach_deg"]}))
    if saddle:
        d = {"pattern": saddle[0], "turn_deg": turn}
        if saddle[2] is not None:
            ph = min(saddle[1]["phi_deg"], saddle[2]["phi_deg"])
            short = spacing * (1 - math.cos(math.radians(ph) / 2))
            num, thr, src = _line_ang(saddle[1]["e"], saddle[2]["e"]), SEAT, "solver.SEAT_ANGLE_DEG (edges apart)"
            d.update(phi_deg=ph, short_read=short)
        else:
            num, thr, src = saddle[1]["phi_deg"], WMIN, "solver.WRAP_MIN_TURN_DEG (turn on the edge, beside a crease)"
        out.append((2, "REFUSE", f"saddle: {saddle[0]}" + (f", the wrap reads {d['short_read'] * 1e6:.1f} um short"
                                                           if "short_read" in d else ""),
                    num, thr, src, saddle[1]["mid"],
                    "a corner the cord turns over two edges of at once: round it whole (one fillet under the whole "
                    "turn), or move the cut that makes the second edge clear of the turn " + "(" + fix_round + ")", d))
    nr = None
    for a_ in touched:
        for b_ in reg["lines"]:
            if b_ is a_ or _line_ang(a_["e"], b_["e"]) > SEAT:
                continue
            sep = _line_sep(a_, b_)
            if th["SEAT_TOUCH"][0] * r * 1e-3 < sep < spacing:
                ridge = float((b_["nb"] - a_["nb"]) @ (b_["mid"] - a_["mid"])) > 0
                if nr is None or sep < nr[0]:
                    nr = (sep, "ridge" if ridge else "gap", a_["mid"])
    if nr:
        out.append((3, "REFUSE" if wrapped else "NOTE",
                    f"a {nr[1]} between two sharp lines narrower than a particle" +
                    ("" if wrapped else " (an unwrapped body: chords, judged by the ripple guard, class 8)"),
                    nr[0], spacing, "scene.solver.spacing", nr[2],
                    "widen the " + nr[1] + " to at least the particle spacing, or round both its edges into one", {}))
    for ln in (touched if wrapped else []):
        if ln["curved"]:
            valley = float(ln["kappa"] @ ln["nb"]) > 0
            out.append((4, "NOTE" if valley else "WARN",
                        "a tessellated rim, " + ("valley (rung 4.3c's rim interpolant)" if valley else
                                                 "ridge (the kinked max: the open limitation)"),
                        ln["dihedral_deg"], WMIN, "solver.WRAP_MIN_TURN_DEG", ln["mid"],
                        "" if valley else "round the rim (a fillet the cord bears on) so no sharp ridge carries it",
                        {"shape": "valley" if valley else "ridge"}))
        elif ln["phi_deg"] >= WMIN and not saddle and ln not in obl:
            out.append((4, "NOTE", "a square edge the cord turns over (wrapped; a real cord wears on it)",
                        ln["phi_deg"], WMIN, "solver.WRAP_MIN_TURN_DEG", ln["mid"],
                        "a radius on the edge would spare the cord", {"shape": "square edge"}))
        elif ln["phi_deg"] < WMIN and not saddle and ln not in obl:
            out.append((4, "NOTE", "the cord grazes a sharp edge (its turn there under WRAP_MIN_TURN_DEG)",
                        ln["phi_deg"], WMIN, "solver.WRAP_MIN_TURN_DEG", ln["mid"], "", {"shape": "graze"}))
    return out


def design_check(scene, meshes=None, cache=True):
    """The design check of `scene` (module docstring): a Report.  `meshes`
    is unused (each body's mesh is read and cropped here, in its own
    frame); kept for check.start_checks' signature."""
    import time

    import trimesh  # noqa: F401  (the bodies)

    from .check import particles
    t_start = time.time()
    th = thresholds(scene)
    reach_f = th["WRAP_REACH"][0]
    touch_f = th["SEAT_TOUCH"][0]
    spacing = th["spacing"][0]
    margin = th["contact_margin"][0]
    findings = []
    # every cable's particles as the solver lays them (world, t = 0)
    cab = []
    for c in scene.cables:
        x, s, rr = particles(scene, c)
        held = set()
        for f in c.features:
            if f.get("type") in ("pin", "knot", "fixed"):
                held.add(int(np.argmin(np.abs(s - f["s"]))))
        cab.append((c, x, s, rr, held))
    meshed = [b for b in scene.bodies if b.mesh is not None]
    bodies = {}
    for b in meshed:
        roi = np.concatenate([_inv_pose(b, x) for _, x, _, _, _ in cab]) if cab else np.zeros((0, 3))
        bodies[b.name] = _Body(scene, b, roi, th, cache=cache)

    def world(b, P):
        return None if P is None else (_rot(b, np.asarray(P, float)) + np.asarray(b.position, float)).tolist()

    def add(cls, sev, region, what, number, thr, src, cable=None, body=None, at=None, proposal="", detail=None):
        findings.append(Finding(cls, sev, region, what, None if number is None else float(number),
                                None if thr is None else float(thr), src, cable, body, at, proposal, detail or {}))
    sd_world = {}
    noises = {}
    # -- classes 1 - 4 and 7 (contacts) ----------------------------------
    for c, x, s, rr, held in cab:
        r = float(c.diameter / 2)
        tol = touch_f * r
        reach = reach_f * r
        sd_min = np.full(len(x), np.inf)
        per = {}
        for name, B in bodies.items():
            if B.mq is None:
                continue
            X = _inv_pose(B.b, x)
            sd, cp, uu, _ = B.mq.query(X, reach + r + margin)
            per[name] = (X, sd, cp, uu)
            sd_min = np.minimum(sd_min, sd)
        sd_world[c.name] = {k: v[1] for k, v in per.items()}
        noise = _lay_noise(x, sd_min, r, tol, held)
        noises[c.name] = noise
        for name, (X, sd, cp, uu) in per.items():
            B = bodies[name]
            if B.E is None or not np.any(sd <= r + tol):
                continue
            si, ej, dse = _seg_edges(X, B.E, B.tree, reach)
            touch_seg = np.zeros(len(X) - 1, bool)
            touch_seg[si[dse <= r + tol]] = True
            mask = sd <= r + tol
            mask[:-1] |= touch_seg
            mask[1:] |= touch_seg
            for h in held:
                mask[max(0, h - 2):h + 3] = False
            mu = _mu(scene, c, B.b)
            worst = {}
            for i0, i1 in _runs(mask):
                reg = _region(X, i0, i1, held, sd, cp, uu, si, ej, dse, B.E, B.mq, r, th, mu)
                for cl in _classify(reg, r, th, noise, B.b.wrap):
                    k = (cl[0], cl[1])
                    if k not in worst or _worse(cl, worst[k]):
                        worst[k] = cl
                # class 7: the resin under the cord (on a body the solver
                # wraps: on an unwrapped one - the drum - a contact by a
                # sharp feature is a crest's flank, whose ray measures the
                # crest's width, class 3's and 8's matter, not a wall's)
                if scene.min_wall is not None and reg["wall_min"] is not None and not reg["at_pin"] and B.b.wrap:
                    lim = float(scene.min_wall) - 2 * float(scene.mesh_deflection or 0.0)
                    if reg["wall_min"] < lim:
                        cl = (7, "WARN", "resin under the cord's bearing thinner than min_wall",
                              reg["wall_min"], lim, "scene.min_wall less 2 scene.mesh_deflection", reg["wall_at"],
                              "thicken the wall under the cord (move the cut that thins it, or the cord's groove "
                              "out of the wall)", {})
                        k = (7, "WARN")
                        if k not in worst or cl[3] < worst[k][3]:
                            worst[k] = cl
            for (cl_, sev), (cls, sev, what, num, thr, src, at, prop, det) in sorted(worst.items()):
                add(cls, sev, f"{name}/{c.name}/c{cls}", what, num, thr, src, c.name, name, world(B.b, at), prop, det)
    # -- class 7 under the guides --------------------------------------------
    # Every guide is a surface a cord may bear on (from rung G.2 the solver
    # contacts it), so the resin behind it is measured too - over the
    # patch's interior only, min_wall in from its every boundary
    # (guides.interior): a guide ends where a cut meets it, and a ray into
    # the resin from beside that convex corner leaves through the cut's own
    # face within microns (a bore's ray beside its rim fillet, a face's
    # beside a slot) - the corner's, not a wall's; a wall thinner than
    # min_wall that far in is the part's.  One finding per guide name (its
    # thinnest), as the cords' are one per region.
    if scene.min_wall is not None:
        from .guides import compile_guide, interior, sample
        from .proximity import MeshQuery
        lim = float(scene.min_wall) - 2 * float(scene.mesh_deflection or 0.0)
        for b in meshed:
            if not b.guides:
                continue
            tm = trimesh.load(scene.mesh_path(b), force="mesh")
            mq = MeshQuery.from_trimesh(tm, name=b.name)
            worst = {}
            for g in b.guides:
                if g["kind"] in ("aperture", "rim"):
                    continue          # an opening, a curve: no resin behind them to measure
                gi = interior(g, float(scene.min_wall))
                if gi is None:
                    continue
                try:
                    P, N = sample(compile_guide(gi), max(spacing, 1e-4))
                except ValueError:
                    continue
                ok = np.all(np.isfinite(N), axis=1)
                if not ok.any():
                    continue
                th_ = wall_under(mq, P[ok], N[ok])
                if np.isfinite(th_).any():
                    k = int(np.nanargmin(th_))
                    nm = g.get("name")
                    if th_[k] < lim and (nm not in worst or th_[k] < worst[nm][0]):
                        worst[nm] = (th_[k], g["kind"], P[ok][k])
            for nm, (w, kind, at) in sorted(worst.items(), key=lambda kv: str(kv[0])):
                add(7, "WARN", f"{b.name}/{nm}/c7", f"resin under guide {nm} ({kind}) thinner than min_wall",
                    w, lim, "scene.min_wall less 2 scene.mesh_deflection", None, b.name, world(b, at),
                    "thicken the wall behind this surface (move the cut or bore that thins it)", {})
    # -- class 5: long tight holes --------------------------------------------
    for c, x, s, rr, held in cab:
        r = float(c.diameter / 2)
        probe = 2 * r + 2 * margin
        for name, B in bodies.items():
            if B.mq is None:
                continue
            X = _inv_pose(B.b, x)
            h = _holes(B.mq, X, r, probe, spacing)
            for i0, i1, ln, clear, at in h:
                if ln > 2 * spacing and clear < margin:
                    add(5, "WARN", f"{name}/{c.name}/c5", f"a tight hole {ln * 1e3:.2f} mm long "
                        f"({int(max(0, math.floor(ln / spacing) - 1))} free particles): its nearest wall inside the "
                        "contact margin", clear, margin, "scene.solver.contact_margin", c.name, name, world(B.b, at),
                        "widen the hole to at least d + 2 contact_margin plus the cord's lie in it, so a cord in it "
                        "is clear of the walls' contact margin", {"length": ln})
    # -- class 8: bridges -------------------------------------------------------
    free_bodies = {b.name for b in scene.bodies if b.kind == "free"}
    for c, x, s, rr, held in cab:
        r = float(c.diameter / 2)
        sdw = sd_world[c.name]
        names = list(sdw)
        if len(names) < 2:
            continue
        near = np.array([sdw[k] - r <= margin for k in names])
        cnt = near.sum(axis=0)
        worst = {}
        for i0, i1 in _runs(cnt >= 2, gap=0):
            ks = [k for k in range(len(names)) if near[k, i0:i1 + 1].any()]
            pair = "+".join(sorted(names[k] for k in ks))
            room = min(float(np.min(sdw[names[k]][i0:i1 + 1] - r)) for k in ks) + \
                sorted(float(np.min(sdw[names[k]][i0:i1 + 1] - r)) for k in ks)[1]
            if pair not in worst or room < worst[pair][0]:
                worst[pair] = (room, i0, i1)
        for pair, (room, i0, i1) in worst.items():
            tier2 = any(p in free_bodies for p in pair.split("+"))
            add(8, "WARN" if tier2 else "NOTE", f"{pair}/{c.name}/c8",
                "a bridge: the cord inside the contact margin of two bodies" +
                (" (a free body: its play can pinch it)" if tier2 else ""), room, margin,
                "scene.solver.contact_margin (room = the two gaps)", c.name, pair, x[(i0 + i1) // 2].tolist(),
                "open the room between the two walls to at least the contact margin beside the cord", {})
    # -- class 8: drift ------------------------------------------------------
    for c, x, s, rr, held in cab:
        if not c.drawn:
            continue
        W = np.asarray(c.drawn["points"], float)
        allow = np.array([np.nan if a is None else float(a) for a in c.drawn["allow"]])
        d = _seg_dist(W, x)
        over = np.where(np.isfinite(allow), d - np.nan_to_num(allow), -np.inf)
        k = int(np.argmax(over))
        if over[k] > 2 * spacing:
            add(8, "REFUSE", f"route/{c.name}/c8", f"the laid cord leaves drawn waypoint {k} "
                f"(past its bend allowance {allow[k] * 1e3:.3f} mm): a taut cord does not lie on the route as drawn",
                over[k], 2 * spacing, "2 scene.solver.spacing (the exporter's lay rule)", c.name, None, W[k].tolist(),
                "redraw the route where the taut cord lies (or move the feature that should hold it there)",
                {"drift": float(d[k])})
    # -- class 6: statics and anchors -----------------------------------------
    findings += _statics(scene, cab, bodies, max(noises.values(), default=0.0))
    # -- class 8: the ripple of chords off an unwrapped body ---------------------
    findings += _ripple(scene, cab, bodies, sd_world, th)
    # acknowledgements
    for f in findings:
        if f.severity != "REFUSE":
            continue
        for a in scene.acknowledged:
            if fnmatch.fnmatch(f.region, a["region"]):
                f.acknowledged = a.get("reason", "acknowledged")
                break
    order = {s: i for i, s in enumerate(SEVERITIES)}
    findings.sort(key=lambda f: (order[f.severity], f.cls, f.region))
    rep = Report(findings, th, scene.path, time.time() - t_start,
                 {"cables": len(cab), "bodies": len(bodies)})
    return rep


def _worse(a, b):
    """Is classification a worse than b (same class and severity)?  The
    least wall (7) and the narrowest ridge (3), else the largest number."""
    if a[0] in (3, 7):
        return a[3] < b[3]
    return (a[3] or 0) > (b[3] or 0)


def _holes(mq, X, r, probe, spacing):
    """Stretches of cord X enclosed by the body (every one of HOLE_RAYS
    rays across the cord hits it within `probe`): [(i0, i1, length, the
    least clearance (hit less r), where)]."""
    sd = mq.query(X, probe)[0]
    cand = np.nonzero(sd < probe)[0]
    if len(cand) == 0:
        return []
    t = np.gradient(X, axis=0)
    t /= np.maximum(np.linalg.norm(t, axis=1), 1e-300)[:, None]
    a = np.where(np.abs(t[:, 2:3]) < 0.9, np.array([[0.0, 0.0, 1.0]]), np.array([[1.0, 0.0, 0.0]]))
    u = np.cross(t, a)
    u /= np.linalg.norm(u, axis=1)[:, None]
    v = np.cross(t, u)
    hit = np.zeros((len(cand), HOLE_RAYS), bool)
    dist = np.full((len(cand), HOLE_RAYS), np.inf)
    for k in range(HOLE_RAYS):
        a_ = 2 * math.pi * k / HOLE_RAYS
        dv = u[cand] * math.cos(a_) + v[cand] * math.sin(a_)
        P0 = X[cand]
        si, fi, tt = segment_hits_chunked(mq, P0, P0 + dv * probe)
        dd = np.full(len(cand), np.inf)
        if len(si):
            np.minimum.at(dd, si, tt * probe)
        hit[:, k] = np.isfinite(dd)
        dist[:, k] = dd
    enc = np.zeros(len(X), bool)
    enc[cand] = hit.all(axis=1)
    dmap = np.full((len(X), HOLE_RAYS), np.inf)
    dmap[cand] = dist
    out = []
    for i0, i1 in _runs(enc, gap=0):
        seg = X[i0:i1 + 1]
        ln = float(np.sum(np.linalg.norm(np.diff(seg, axis=0), axis=1)))
        dm = dmap[i0:i1 + 1]
        out.append((i0, i1, ln, float(dm.min() - r), np.mean(seg, axis=0)))
    return out


def _bearers(scene, c, x, s, r, bodies, LAY_TOUCH):
    """For each particle what holds it at t = 0 (the solver's laid-contact
    rule): ("pin", body) / ("fixed", None) / ("contact", body) - the
    nearest body within LAY_TOUCH of its surface - or None."""
    n = len(x)
    out = [None] * n
    best = np.full(n, np.inf)
    for name, B in bodies.items():
        if B.mq is None:
            continue
        sd = B.mq.query(_inv_pose(B.b, x), float(np.max(r)) + 4 * LAY_TOUCH)[0] - r
        for i in np.nonzero((sd < LAY_TOUCH) & (sd < best))[0]:
            out[i] = ("contact", name)
            best[i] = sd[i]
    for f in c.features:
        i = int(np.argmin(np.abs(s - f["s"])))
        if f["type"] == "pin":
            out[i] = ("pin", f["body"])
        elif f["type"] == "fixed":
            out[i] = ("fixed", None)
        elif f["type"] == "knot" and f.get("hole"):
            out[i] = ("contact", f["hole"]["body"])
    return out


def _run_tension(c, sv):
    """The declared pretension at arc position sv (scene.py: a number, or
    [[s_start, T], ...] piecewise constant)."""
    p = c.pretension
    if p is None:
        return None
    if isinstance(p, (int, float)):
        return float(p)
    T = None
    for s0, t in p:
        if sv >= s0 - 1e-12:
            T = float(t)
    return T


def _statics(scene, cab, bodies, noise):
    """Class 6: every moving body's balance along its joint under the
    declared run tensions (the scene's laid statics), every mid-cord pin's
    ratio against its capacity, and runs that push."""
    from .lay import LAY_TOUCH
    out = []
    g = np.asarray(scene.scenario.gravity, float)
    moving = [b for b in scene.bodies if b.kind in ("slide", "free")]
    F = {b.name: np.zeros(3) for b in moving}
    mag = {b.name: 0.0 for b in moving}
    for c, x, s, rr, held in cab:
        if c.pretension is None:
            continue
        hold = _bearers(scene, c, x, s, rr, bodies, LAY_TOUCH)
        n = len(x)
        u = np.diff(x, axis=0)
        u /= np.maximum(np.linalg.norm(u, axis=1), 1e-300)[:, None]
        mids = sorted(int(np.argmin(np.abs(s - f["s"]))) for f in c.features if f.get("type") == "pin"
                      and 0 < int(np.argmin(np.abs(s - f["s"]))) < n - 1)
        cuts = [0] + mids + [n - 1]
        for a, b_ in zip(cuts[:-1], cuts[1:]):
            T = _run_tension(c, 0.5 * (s[a] + s[b_]))
            if T is None:
                continue
            if T <= 0:
                out.append(Finding(6, "REFUSE", f"run/{c.name}/c6", f"a run of the cord would push at rest "
                                   f"(s {s[a] * 1e3:.2f} - {s[b_] * 1e3:.2f} mm)", T, 0.0,
                                   "the scene's declared pretension (statics)", c.name, None, x[(a + b_) // 2].tolist(),
                                   "the stack is not held as laid: something the cord should bear on is not where "
                                   "the route draws it"))
            for i in range(a, b_ + 1):
                h = hold[i]
                if h is None or h[1] not in F:
                    continue
                f = np.zeros(3)
                if i > a:
                    f -= u[i - 1]
                if i < b_:
                    f += u[i]
                F[h[1]] += T * f
                mag[h[1]] += abs(T) * float(np.linalg.norm(f))
        # mid-cord pins: the ratio of the runs either side, against the capacity
        for k, i in enumerate(mids):
            Ta, Tb = _run_tension(c, 0.5 * (s[cuts[k]] + s[i])), _run_tension(c, 0.5 * (s[i] + s[cuts[k + 2]]))
            fe = [f for f in c.features if f.get("type") == "pin" and int(np.argmin(np.abs(s - f["s"]))) == i]
            cap = fe[0].get("capacity") if fe else None
            if Ta is None or Tb is None or cap is None or min(Ta, Tb) <= 0:
                continue
            ratio = max(Ta, Tb) / min(Ta, Tb)
            if ratio > cap:
                body = fe[0]["body"]
                out.append(Finding(6, "WARN", f"{body}/{c.name}/c6", "an anchor's static ratio over its wraps' "
                                   "capacity (the solver pins it and pin_ratio reports it; a real anchor slips)",
                                   ratio, float(cap), "the pin's declared capacity e^(mu theta); the ratio from the "
                                   "scene's laid statics", c.name, body, x[i].tolist(),
                                   f"more wrap at the anchor: ln(ratio) / ln(capacity) = "
                                   f"{math.log(ratio) / math.log(cap):.2f} times the wrap angle it has, or a higher "
                                   "tension on its slack side at this extension", {"T_before": Ta, "T_after": Tb}))
    for b in moving:
        w = float(b.mass) * g
        for ld in scene.scenario.loads:
            if ld["body"] == b.name:
                fr = np.asarray(ld["force"][0][1:4], float)
                w = w + fr
        ax = np.asarray(b.axis if b.axis else [0, 0, 1], float)
        ax = ax / np.linalg.norm(ax)
        res = abs(float((F[b.name] + w) @ ax)) if b.kind == "slide" else float(np.linalg.norm(F[b.name] + w))
        tol = max(noise, 1e-12) * max(mag[b.name], float(np.linalg.norm(w)))
        if res > tol:
            out.append(Finding(6, "REFUSE", f"{b.name}/statics/c6", "the laid statics do not hold the body: its "
                               "balance along its joint under the declared tensions, gravity and the loads",
                               res, tol, "the lay's noise x the tension on the body", None, b.name,
                               list(map(float, b.position)),
                               "the cords as laid do not bear where the design needs them to hold this body (a "
                               "feature the route draws a cord over that it never touches)"))
    return out


def _ripple(scene, cab, bodies, sd_world, th):
    """Class 8: a cord taking off a body the solver does not wrap (Body.wrap
    false): its segment's chord cuts the crest corner the take-off turns
    over by spacing (1 - cos(theta / 2)), theta the take-off's fleet - its
    angle out of the plane normal to the body's axis - which over the free
    run to the next contact is EA err / run of tension: against the
    running tension the cable declares (Cable.running_tension).

    A drum on a helix guide (rung G.2, re-derived): the solver wraps
    nothing a helix guide covers (solver.guided_turns: the grooved barrel,
    crest and land included, is one rounded guide its cords meet particle
    by particle), so the take-off's segment is a chord there too, whatever
    Body.wrap says; and the corner it turns over is the guide's crest -
    the groove's wall meeting the land at Rc, as sharp as the part is cut
    (guides.py, `crest`) - so the chord's error over it is the same
    spacing (1 - cos(theta / 2)).  What the
    guide changes is the fleet the check reads: the laid cord's, on the
    exact helix rather than the facets."""
    out = []
    spacing = th["spacing"][0]
    for c, x, s, rr, held in cab:
        r = float(c.diameter / 2)
        tol = th["SEAT_TOUCH"][0] * r
        sdw = sd_world[c.name]
        for name, B in bodies.items():
            helix = any(g.get("kind") == "helix" for g in (B.b.guides or []))
            if (B.b.wrap and not helix) or B.mq is None or name not in sdw:
                continue
            on = sdw[name] <= r + tol
            if not on.any():
                continue
            ax = np.asarray(B.b.axis if B.b.axis else [0, 0, 1], float)
            ax = _rot(B.b, ax / np.linalg.norm(ax))
            other = np.full(len(x), False)
            for k, v in sdw.items():
                if k != name:
                    other |= v <= r + tol
            worst = None
            for i0, i1 in _runs(on, gap=1):
                for i, step in ((i1, 1), (i0, -1)):
                    j = i + step
                    if not 0 <= j < len(x):
                        continue
                    t = _unit(x[j] - x[i])
                    theta = math.asin(min(1.0, abs(float(t @ ax))))
                    k = j
                    while 0 <= k < len(x) and not other[k] and not on[k]:
                        k += step
                    if not 0 <= k < len(x) or on[k]:
                        continue
                    run = abs(float(s[k] - s[i]))
                    err = spacing * (1 - math.cos(theta / 2))
                    rip = err * float(c.EA) / max(run, 1e-12)
                    if worst is None or rip > worst[0]:
                        worst = (rip, theta, err, run, x[i])
            if worst is None:
                continue
            rip, theta, err, run, at = worst
            if c.running_tension is None:
                continue
            sev = "REFUSE" if rip >= c.running_tension else "NOTE"
            out.append(Finding(8, sev, f"{name}/{c.name}/c8", f"chord ripple off an unwrapped body at the "
                               f"{math.degrees(theta):.1f} deg fleet ({err * 1e6:.2f} um cut over {run * 1e3:.1f} mm)",
                               rip, float(c.running_tension), "the cable's running_tension (spacing (1 - cos(fleet/2)) "
                               "EA / free run)", c.name, name, at.tolist(),
                               "bring the fleet down (a longer free run off the drum or a shorter wound length) until "
                               "the ripple is under the running tension; or a drum the solver can wrap (crests at "
                               "least a particle spacing wide)",
                               {"fleet_deg": math.degrees(theta), "err": err, "run": run}))
    return out
