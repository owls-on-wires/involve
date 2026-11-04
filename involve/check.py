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


def write_refusal(events, out, title="Involve run", notes=()):
    """Write a refused run's events.csv and summary.md into the folder
    `out` (what involve.run and Solver(events_out=...) leave behind)."""
    import os

    from .monitors import write_events_csv, write_summary
    os.makedirs(out, exist_ok=True)
    write_events_csv(events, os.path.join(out, "events.csv"))
    write_summary(events, os.path.join(out, "summary.md"), title=title,
                  notes=list(notes) + ["REFUSED TO START: path_invalid at t = 0 (check.path_invalid)"])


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
