"""Checks made on a scene before it runs (rung P.2).

`path_invalid` (INVOLVE-GOAL.md, monitors: "at t = 0, a cable intersecting
a body, or a segment spanning a wall - routed through solid").  It reads the
scene only - no solver, no GPU (proximity.MeshQuery: exact closest points
in float64 on the CPU) - so a design's exporter can run it in its own unit
tests, and the runner (run.py) can refuse a scene before it starts.

What it checks is the route as the solver will start it: each cable
resampled at the scene's particle spacing (lay.resample, the solver's own),
each particle with the radius the solver gives it (the cord's, or a knot's
bead), each body's mesh at its initial pose.  Two ways a route is invalid:

- a particle closer to a body's surface than its radius by more than the
  scene's penetration target, or inside it: a cable (or a bead) laid
  intersecting a body.  The target is the solver's own resolution: a route
  laid touching a surface sits within the facets' and the resampling's sag
  of it (0.06 - 0.12 um on rung 2.4's drum), and the solver lands a
  pretensioned particle laid within LAY_TOUCH (1 um, the default target) of
  touching onto the surface (k_lay_contacts).  A particle deeper than that
  would be moved by the lay from where the scene put it - and a route that
  needs moving is the invalid route this reports, not something to repair.
- a segment between consecutive particles that crosses a body's surface:
  the cable's centre line passing through solid (a wall thinner than the
  particle spacing between two particles each clear of it - rung 1.3's
  plate with the cord routed beside its hole).  Every segment is tested
  (exact segment-triangle crossings), not only those longer than the
  thinnest wall, which the scene does not declare.

One event per (cable, body) found invalid, at t = 0: monitor
"path_invalid", the cable and the body, and a detail with the first
offending segment (index, its arc position s from the cable's first point,
the particle or crossing point there), how many segments cross, how many
particles are too deep and the deepest (m, from the radius).  An event is
data: the runner refuses to start on any (run.py), and so does the solver
(rung P.4: Solver.__init__ runs this check before it allocates anything and
raises PathInvalid, carrying the events, after writing them), and a test
reads them.
"""

import numpy as np

from .lay import cable_points, resample  # noqa: F401 (resample: imported from here by callers)
from .monitors import Event
from .proximity import scene_meshes


class PathInvalid(RuntimeError):
    """A scene whose routes are invalid at t = 0 (path_invalid found
    events): the run refuses to start (rung P.4, Solver.__init__).  The
    events are `.events`; the message names each cable, body and first
    offending segment."""

    def __init__(self, events):
        self.events = list(events)
        lines = [f"{e.cable} / {e.body}: segment {e.detail.get('segment')} (s {e.detail.get('s', float('nan')):.6g} m), "
                 f"{e.detail.get('segments_crossing', 0)} segments crossing, {e.detail.get('particles_deep', 0)} "
                 f"particles too deep" for e in self.events]
        super().__init__("path_invalid at t = 0, the run refuses to start: " + "; ".join(lines))


class GuideOffMesh(RuntimeError):
    """A scene whose guides do not lie on their bodies' meshes
    (guides_on_mesh found events): the run refuses to start, as for
    PathInvalid - the fast path never runs geometry nobody drew (rung
    G.1).  The events are `.events`."""

    def __init__(self, events):
        self.events = list(events)
        lines = [f"{e.body}: guide {e.detail.get('guide')} ({e.detail.get('name')}, {e.detail.get('kind')}) "
                 f"{e.detail.get('worst', float('nan')) * 1e6:.3f} um off at {e.detail.get('at')} "
                 f"(tolerance {e.detail.get('tolerance', float('nan')) * 1e6:.3f} um)" for e in self.events]
        super().__init__("guide_off_mesh at t = 0, the run refuses to start: " + "; ".join(lines))


class DesignUnrunnable(RuntimeError):
    """A design-check scene the design check refuses (design.py, severity
    REFUSE, no acknowledgement covers it): the run refuses to start, as
    for PathInvalid (rung G.1).  The events are `.events`."""

    def __init__(self, events):
        self.events = list(events)
        lines = [f"{e.detail.get('region')}: {e.detail.get('what')} ({e.detail.get('number')} against "
                 f"{e.detail.get('threshold')}, {e.detail.get('source')})" for e in self.events]
        super().__init__("design_unrunnable at load, the run refuses to start: " + "; ".join(lines))


def write_refusal(events, out, title="Involve run", notes=()):
    """Write a refused run's events.csv and summary.md into the folder
    `out` (what involve.run and Solver(events_out=...) leave behind)."""
    import os

    from .monitors import write_events_csv, write_summary
    os.makedirs(out, exist_ok=True)
    write_events_csv(events, os.path.join(out, "events.csv"))
    kinds = sorted({e.monitor for e in events})
    write_summary(events, os.path.join(out, "summary.md"), title=title,
                  notes=list(notes) + [f"REFUSED TO START: {', '.join(kinds)} at t = 0 (check.py / design.py)"])


def particles(scene, cable):
    """The particles the solver will lay `cable` as: (positions, arc
    positions s, radii) - resampled at scene.solver.spacing, a knot's bead
    radius on the particle nearest its s (Solver._build_cables)."""
    x, s = cable_points(cable, scene.solver.spacing)
    r = np.full(len(x), cable.diameter / 2)
    for f in cable.features:
        if f.get("type") == "knot":
            r[int(np.argmin(np.abs(s - f["s"])))] = f["diameter"] / 2
    return x, s, r


def path_invalid(scene, device="cpu", meshes=None):
    """The `path_invalid` events of `scene` at t = 0 (an empty list when
    every route is valid).  `meshes` ({body name: MeshQuery}, posed) may be
    passed to reuse them; by default they are loaded from the scene's
    files.  Only the CPU path exists (device "cpu")."""
    if device not in (None, "cpu"):
        raise ValueError(f"path_invalid runs on the CPU (device {device!r} asked)")
    tol = float(scene.solver.penetration_target)
    if meshes is None:
        meshes = scene_meshes(scene)
    events = []
    for c in scene.cables:
        x, s, r = particles(scene, c)
        reach = float(r.max())
        for name, mq in meshes.items():
            # Only what is near the mesh can touch it.
            lo, hi = mq.bbox
            span = float(np.linalg.norm(np.diff(x, axis=0), axis=1).max()) if len(x) > 1 else 0.0
            near = np.all((x >= lo - reach - span) & (x <= hi + reach + span), axis=1)
            if not near.any():
                continue
            # particles: signed distance against their radius (within reach;
            # a particle deeper inside than that has a segment crossing the
            # surface on its way in, unless the whole cable is inside - the
            # case `contains` is asked about once)
            sd = mq.query(x, reach + tol)[0]
            deep = sd < r - tol
            # segments: the centre line crossing the surface
            seg = np.nonzero(near[:-1] | near[1:])[0]
            si, fi, tt = mq.segment_hits(x[seg], x[seg + 1])
            cross = np.unique(seg[si]) if len(si) else np.zeros(0, np.int64)
            if not deep.any() and not len(cross) and near[0] and mq.contains(x[:1])[0]:
                deep[:] = True                       # the whole cable laid inside the body
                sd[:] = np.where(np.isfinite(sd), sd, -np.inf)
            if not deep.any() and not len(cross):
                continue
            # the first offending segment along the cable: one that crosses,
            # or one ending at a particle that is too deep
            cand = [int(cross[0])] if len(cross) else []
            if deep.any():
                cand.append(min(int(np.nonzero(deep)[0][0]), len(x) - 2))
            k = max(0, min(cand))
            detail = {"segment": k, "s": float(s[k]), "s_end": float(s[min(k + 1, len(s) - 1)]),
                      "segments_crossing": int(len(cross)), "particles_deep": int(deep.sum())}
            if deep.any():
                j = int(np.argmin(np.where(deep, sd - r, np.inf)))
                detail.update(deepest=float(r[j] - sd[j]), deepest_particle=j, deepest_s=float(s[j]),
                              inside=bool(sd[j] < 0.0))
            if len(cross):
                f0 = int(cross[0])
                h = int(np.argmin(np.where(seg[si] == f0, tt, np.inf)))
                p = x[f0] + tt[h] * (x[f0 + 1] - x[f0])
                detail.update(crossing_segment=f0, crossing_x=float(p[0]), crossing_y=float(p[1]),
                              crossing_z=float(p[2]))
            events.append(Event(t=0.0, monitor="path_invalid", cable=c.name, body=name, detail=detail))
    return events


# ---------------------------------------------------------------------------
# Guides on their meshes (rung G.1)
# ---------------------------------------------------------------------------
def guide_step(scene, G):
    """The sample spacing (m) for guide G (compiled): the chord whose sag
    on the guide's least radius of curvature is the scene's mesh
    deflection, sqrt(8 R delta) - the finest the mesh itself resolves the
    surface at - and never coarser than the particle spacing (a cord's
    resolution: a feature of the mesh narrower than that is not one a
    particle could tell from the guide)."""
    from .guides import curvature_radius
    R = curvature_radius(G)
    s = float(scene.solver.spacing)
    return min(s, (8.0 * R * float(scene.mesh_deflection)) ** 0.5) if np.isfinite(R) else s


def helix_along(scene, G):
    """A helix's sample spacing along its groove (m; None for any other
    guide): the chord whose sag on the helix's own radius is the mesh
    deflection, sqrt(8 R delta), never coarser than the particle spacing -
    the drum's mesh resolves its circumference no finer (its columns hold
    the deflection on the drum's radius), so sampling the groove's length
    at the cutter's curvature only multiplies the queries (mk2's drum: 7x,
    1.5 M samples)."""
    from .guides import HELIX
    if G["code"] != HELIX:
        return None
    return min(float(scene.solver.spacing), (8.0 * float(G["r"]) * float(scene.mesh_deflection)) ** 0.5)


def guides_on_mesh(scene, meshes=None):
    """The `guide_off_mesh` events of `scene` (an empty list when every
    guide lies on its body's mesh).  Each guide's patch is sampled
    (guides.sample at guide_step, a helix along its groove at helix_along) and every sample, posed with its body,
    queried against the body's mesh (proximity.MeshQuery, exact): the
    mesh must be within TWICE the scene's mesh_deflection of every
    sample - the mesh is within one deflection of the CAD, so a guide on
    the CAD is within one of the mesh; the second deflection is the room
    a guide's own arithmetic has, and a guide 0.1 mm off its part (or
    over a hole the part has there) fails it by a hundred times.  And
    where the patch has a normal it must face the part's free space: the
    sample moved out along the guide's normal by the tolerance must be
    outside the mesh (a `bore` written where the part has a post lies on
    the mesh and faces the wrong way).  (Moved out, not the mesh's own
    direction at the sample: on a patch's boundary at a concave corner the
    mesh's nearest face can be the wall that meets it, square to it.)

    One event per guide that fails, at t = 0: monitor "guide_off_mesh",
    the body, and a detail with the guide's index, name and kind, the
    worst sample's distance from the mesh and where it is (body frame,
    m), how many samples are off, how many face the wrong way, and the
    tolerance.  The solver and the runner refuse to start on any
    (GuideOffMesh).

    The check is made in the body's own frame (guides and mesh file are
    both written there), so it does not depend on the body's pose: the
    same part at another extension f, or the drum turned, is the same
    check.  A body's verdict is cached beside its mesh
    (`.guides-<mesh>-<hash>.json`) on everything it depends on - the
    mesh's bytes, its guides, the tolerance, the sample spacing and
    GUIDES_CHECK_VERSION - so a scene's second start, and the same parts
    exported at another f, skip the queries (a grooved drum's helices
    are ~0.5 M samples, minutes on the CPU).  `meshes`, when given, are
    posed with their bodies (world frame) and used as they are; nothing
    is cached then."""
    import hashlib
    import json
    import os
    from .guides import compile_guide, sample
    from .proximity import MeshQuery, rotate_rows
    if not any(b.guides for b in scene.bodies):
        return []
    tol = 2.0 * float(scene.mesh_deflection)
    events = []
    for b in scene.bodies:
        if not b.guides:
            continue
        ck = None
        if meshes is None:
            path = scene.mesh_path(b)
            h = hashlib.sha256()
            with open(path, "rb") as fh:
                h.update(fh.read())
            h.update(json.dumps([b.guides, tol, float(scene.solver.spacing), GUIDES_CHECK_VERSION],
                                sort_keys=True, default=float).encode())
            ck = os.path.join(os.path.dirname(path),
                              f".guides-{os.path.splitext(os.path.basename(path))[0]}-{h.hexdigest()[:16]}.json")
            if os.path.exists(ck):
                with open(ck) as fh:
                    events += [Event(t=0.0, monitor="guide_off_mesh", body=b.name, detail=d) for d in json.load(fh)]
                continue
            import trimesh
            mq = MeshQuery.from_trimesh(trimesh.load(path, force="mesh"), name=b.name)    # body frame
            pos, quat = np.zeros(3), (0.0, 0.0, 0.0, 1.0)
        else:
            mq = meshes[b.name]
            pos, quat = np.asarray(b.position, float), b.quaternion
        # long faces (MeshQuery's candidate radius over the particle
        # spacing): the candidates by points on the faces (_FacePoints) at
        # twice the faces' median width (their shortest edge), so a
        # sample's candidates are the few faces beside it
        sp = float(scene.solver.spacing)
        fp = None
        if mq.r_small > sp:
            T = mq.T
            short = np.min(np.stack([np.linalg.norm(T[:, 1] - T[:, 0], axis=1), np.linalg.norm(T[:, 2] - T[:, 1], axis=1),
                                     np.linalg.norm(T[:, 0] - T[:, 2], axis=1)]), axis=0)
            fp = _FacePoints(mq, 2.0 * float(np.median(short)))
        mine = []
        for i, g in enumerate(b.guides):
            G = compile_guide(g)
            X, N = sample(G, guide_step(scene, G), along=helix_along(scene, G))
            Xw = rotate_rows(quat, X) + pos
            sd = _sd_chunked(mq, Xw, 10 * tol, fp)
            off = np.where(np.isfinite(sd), np.abs(sd), np.inf)
            has_n = np.all(np.isfinite(N), axis=1) & (off <= tol)
            wrong = np.zeros(len(X), bool)
            if has_n.any():
                Nw = rotate_rows(quat, N[has_n])
                so = _sd_chunked(mq, Xw[has_n] + 2 * tol * Nw, 10 * tol, fp)
                wrong[has_n] = so < -tol           # (at a concave corner it stays on the wall: ~0)
            k = int(np.argmax(np.where(np.isfinite(off), off, 1e300)))
            if off[k] <= tol and not wrong.any():
                continue
            j = int(np.nonzero(wrong)[0][0]) if (off[k] <= tol and wrong.any()) else k
            mine.append({
                "guide": i, "name": g.get("name"), "kind": g.get("kind"),
                "worst": float(off[k]) if np.isfinite(off[k]) else float("inf"),
                "at": [round(float(v), 9) for v in X[j]], "samples": int(len(X)),
                "samples_off": int(np.sum(off > tol)), "facing_wrong": int(wrong.sum()), "tolerance": tol})
        if ck is not None:
            try:
                with open(ck, "w") as fh:
                    json.dump(mine, fh)
            except OSError:
                pass
        events += [Event(t=0.0, monitor="guide_off_mesh", body=b.name, detail=d) for d in mine]
    return events


# Samples queried at once (guides_on_mesh): MeshQuery's candidate lists
# grow with the points times the faces near each, and mk2's drum helices
# (355k samples each on a 1.1 M-face grooved mesh) took the process from
# 4 to 16 GB in five seconds and the kernel killed it (rung G.1).
# And a mesh of long faces (the ladder's: a cylinder's columns run its
# whole height, its ends are fans of slivers, a revolve's strips run a
# whole profile edge) gives MeshQuery's candidates thousands of faces a
# sample - a face's bounding sphere is as big as the part - so rung 1.2's
# 540 deg capstan (200k samples on 16k faces) took 9 GB in one chunk, and
# rung 1.1's 4096-gon (1.4 M samples) would take a quarter of an hour
# (rung G.2).  So guides_on_mesh finds its candidates by points spread
# over the faces instead (_FacePoints): every face sampled along its
# edges at a step, and inside too where its inradius exceeds that, so
# every point of a face is within `pad` of one of its points - a face
# within `reach` of a sample has a point within reach + pad of it.  The
# faces so found go to MeshQuery's exact query as its candidate pairs:
# the answer is MeshQuery's.  The chunk is also sized to QUERY_PAIRS
# candidate pairs.
QUERY_CHUNK = 20000
QUERY_PAIRS = 2_000_000


class _FacePoints:
    """Points on every face of a MeshQuery (its world frame) at spacing
    `step`, in a k-d tree: candidates(P, reach) - the (point, face) pairs
    of every face within reach of a point (and some more, within
    reach + pad)."""

    def __init__(self, mq, step):
        from scipy.spatial import cKDTree
        T = mq.T
        A, B, C = T[:, 0], T[:, 1], T[:, 2]
        pts, fid = [], []
        for P0, P1 in ((A, B), (B, C), (C, A)):
            L = np.linalg.norm(P1 - P0, axis=1)
            k = np.maximum(1, np.ceil(L / step).astype(np.int64))
            for kk in np.unique(k):
                f = np.nonzero(k == kk)[0]
                t = np.arange(kk) / kk
                pts.append((P0[f, None, :] + t[None, :, None] * (P1 - P0)[f, None, :]).reshape(-1, 3))
                fid.append(np.repeat(f, kk))
        # inside the faces whose inradius is over the step: a grid
        a = np.linalg.norm(B - C, axis=1)
        b = np.linalg.norm(C - A, axis=1)
        c = np.linalg.norm(A - B, axis=1)
        area = 0.5 * np.linalg.norm(np.cross(B - A, C - A), axis=1)
        rin = 2 * area / np.maximum(a + b + c, 1e-300)
        for f in np.nonzero(rin > step)[0]:
            n = int(np.ceil(max(a[f], b[f], c[f]) / step))
            u, v = np.meshgrid(np.arange(n + 1) / n, np.arange(n + 1) / n)
            m = (u + v) <= 1.0
            pts.append(A[f] + u[m][:, None] * (B[f] - A[f]) + v[m][:, None] * (C[f] - A[f]))
            fid.append(np.full(int(m.sum()), f))
        self.fid = np.concatenate(fid)
        self.tree = cKDTree(np.concatenate(pts))
        # every point of a face within pad of one of its points: along an
        # edge half a step; inside a face of inradius <= step, at most its
        # inradius from the boundary; inside a grid, a cell's diagonal
        small = rin[rin <= step]
        self.pad = float(max(float(small.max()) if len(small) else 0.0, step) + step)
        self.nf = len(T)

    def candidates(self, P, reach):
        lists = self.tree.query_ball_point(P, reach + self.pad)
        cnt = np.array([len(x) for x in lists], np.int64)
        if not cnt.sum():
            return np.zeros(0, np.int64), np.zeros(0, np.int64)
        pi = np.repeat(np.arange(len(P), dtype=np.int64), cnt)
        fi = self.fid[np.concatenate([np.asarray(x, np.int64) for x in lists if len(x)])]
        key = np.unique(pi * self.nf + fi)
        return key // self.nf, key % self.nf


def _sd_chunked(mq, X, reach, fp=None):
    """MeshQuery.query's signed distances of X, at most QUERY_CHUNK rows
    and about QUERY_PAIRS candidate pairs at a time; the candidates from
    `fp` (a _FacePoints of mq) when given."""
    if len(X) == 0:
        return np.zeros(0)
    out, i, chunk = [], 0, min(QUERY_CHUNK, 256)
    while i < len(X):
        Xc = X[i:i + chunk]
        pairs = (fp or mq).candidates(Xc, reach)
        out.append(mq.query(Xc, reach, pairs)[0])
        i += len(Xc)
        per = max(len(pairs[0]), 1) / len(Xc)
        chunk = int(max(1, min(QUERY_CHUNK, QUERY_PAIRS / per)))
    return np.concatenate(out)


# bumped whenever guides_on_mesh's judgement changes (its cache's key)
GUIDES_CHECK_VERSION = 4          # 3: the body frame, the pose out of the key; 4: a helix sampled along at its radius


def start_checks(scene, report=False):
    """The checks a scene must pass before a run starts, in order, each
    on the CPU: check.path_invalid (rung P.4), guides_on_mesh (rung G.1)
    and, on a design-check scene (Scene.design_check), the design check
    (design.design_check, rung G.1: its REFUSE findings no acknowledgement
    covers).  Returns (events, the exception class to raise them in) at
    the first that finds any, else ([], None); with `report`, a third
    item, the design check's Report (None when it did not run), whose
    warnings, notes and acknowledged refusals the caller writes with the
    run's events (design_events) and design.md beside summary.md."""
    rep = None

    def done(ev, exc):
        return (ev, exc, rep) if report else (ev, exc)
    ev = path_invalid(scene)
    if ev:
        return done(ev, PathInvalid)
    ev = guides_on_mesh(scene)
    if ev:
        return done(ev, GuideOffMesh)
    if scene.design_check:
        from .design import design_check
        rep = design_check(scene)
        ev = rep.refusals()
        if ev:
            return done(ev, DesignUnrunnable)
    return done([], None)


def design_events(rep):
    """The events a run that starts carries from its design check: every
    finding but the refusals that stopped nothing (none: a run with an
    unacknowledged refusal never starts) - the warnings, the notes and
    the acknowledged refusals, at t = 0."""
    return [] if rep is None else rep.events()
