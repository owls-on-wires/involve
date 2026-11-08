"""The FastAPI application: create_app(roots, cache_dir, app_dist).

Endpoints (PROTOCOL.md has the formats):

    GET /api/runs                          every run under the roots
    GET /api/run?run=ID                    one run's scene summary and time axis
    GET /api/frames?run=ID&start=I&count=N a chunk of frames (binary, IVF1)
    GET /api/mesh?run=ID&body=NAME&faces=B a body's mesh (binary, IVM1)
    GET /api/events?run=ID                 events.csv as JSON
    GET /api/summary?run=ID                summary.md as text
    GET /                                  the web app (app/dist), if built

Why FastAPI + uvicorn rather than the standard library: the server's next
step (phase 2) is pushing a live run's frames over a WebSocket, which
http.server cannot do; uvicorn's thread pool also serves a mesh being
decimated and a chunk being encoded at once, so a slow first mesh does not
stall playback.  Both are small, pure-Python-installable packages.

Every handler that touches a file goes through the index (an id is a key,
never a path) or paths.check (a scene's mesh), and every file is opened
read-only: nothing is ever written under a root (the caches go to
cache_dir)."""

import ast
import collections
import os
import threading

import numpy as np
from fastapi import FastAPI, HTTPException, Query
from fastapi.responses import HTMLResponse, JSONResponse, PlainTextResponse, Response

from . import frames as F
from . import meshes as M
from .events import read_events
from .index import Index
from .paths import DEFAULT_CACHE, DEFAULT_ROOTS, Refused, check

# Body colours by kind: the one place they are set (the app reads them from
# the summary).  Fixed parts recede (grey), the moving kinds stand apart.
KIND_COLOURS = {"fixed": "#8a8f98", "free": "#e0a040", "slide": "#4f8fd8", "hinge": "#5cb85c",
                "driven": "#c060c0"}
# A chunk's size: ~1 MB of records - a few hundred frames of a ladder scene,
# tens of r4's - so the first chunk arrives in well under a second over a
# forwarded port and playback starts while the rest stream.  A request may
# ask for more, up to MAX_CHUNK_BYTES.
CHUNK_BYTES = 1 << 20
MAX_CHUNK_BYTES = 16 << 20
# The time axis is sent in full in the summary (the scrubber's ticks) up to
# this many frames; beyond, t0 / t1 / output rate describe it.
T_AXIS_MAX = 200_000
VIEWS_KEPT = 4             # trajectories held loaded (LRU)
SCENES_KEPT = 16           # scenes held loaded (LRU)
OCTET = "application/octet-stream"
SOLVER_PY = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))),
                         "involve", "solver.py")


def contact_states():
    """{code: name} of the solver's particle states (solver.C_FREE ... ), read
    from solver.py's source: importing it would start Warp."""
    with open(SOLVER_PY) as f:
        tree = ast.parse(f.read())
    for node in tree.body:
        if isinstance(node, ast.Assign) and isinstance(node.targets[0], ast.Tuple):
            names = [e.id for e in node.targets[0].elts if isinstance(e, ast.Name)]
            if names and all(n.startswith("C_") for n in names) and isinstance(node.value, ast.Tuple):
                vals = [ast.literal_eval(v) for v in node.value.elts]
                return {int(v): n[2:].lower() for n, v in zip(names, vals)}
    return {}


def quat_rotate_inv(q, v):
    """R(q)^T v, q = x y z w (involve.solver.quat_rotate's inverse)."""
    x, y, z, w = q
    u = np.array([-x, -y, -z])
    v = np.asarray(v, float)
    t = 2.0 * np.cross(u, v)
    return v + w * t + np.cross(u, t)


def create_app(roots=DEFAULT_ROOTS, cache_dir=DEFAULT_CACHE, app_dist=None):
    from involve.scene import Scene

    roots = [os.path.realpath(r) for r in roots]
    index = Index(roots, cache_dir)
    index.scan()
    states = contact_states()
    views = collections.OrderedDict()
    views_lock = threading.Lock()
    app = FastAPI(title="Involve UI server", docs_url="/api/docs", openapi_url="/api/openapi.json")
    app.state.index = index

    def run_of(rid):
        try:
            return index.get(rid)
        except Refused as e:
            raise HTTPException(400, str(e))
        except KeyError:
            raise HTTPException(404, f"no run {rid!r}")

    def view_of(run):
        if run.kind != "trajectory":
            raise HTTPException(404, f"{run.id}: a scene alone, no frames")
        st = os.stat(run.path)
        key = (run.path, st.st_size, st.st_mtime_ns)
        with views_lock:
            if key in views:
                views.move_to_end(key)
                return views[key]
        v = F.TrajectoryView(run.path)
        with views_lock:
            views[key] = v
            while len(views) > VIEWS_KEPT:
                views.popitem(last=False)
        return v

    scenes = collections.OrderedDict()

    def load_scene(p):
        """Scene.load, kept (LRU) on (path, size, mtime): an exporter's scene
        is up to 3.5 MB of JSON and ~0.35 s to load and validate, and every
        mesh request of a run needs it."""
        check(p, roots)
        st = os.stat(p)
        key = (p, st.st_size, st.st_mtime_ns)
        with views_lock:
            if key in scenes:
                scenes.move_to_end(key)
                return scenes[key]
        sc = Scene.load(p)
        with views_lock:
            scenes[key] = sc
            while len(scenes) > SCENES_KEPT:
                scenes.popitem(last=False)
        return sc

    def scene_of(run):
        p = index.scene_of(run)
        return None if p is None else load_scene(p)

    @app.exception_handler(Refused)
    def _refused(request, exc):
        return JSONResponse({"detail": str(exc)}, status_code=403)

    # A run whose files this reader refuses (a scene or trajectory format
    # newer than the worktree's involve, a corrupt file) is the run's
    # problem, not the server's: 422 with the reader's own message, which
    # the app shows, rather than a 500 and a traceback.
    from involve.scene import SceneError
    from involve.trajectory import TrajectoryError

    @app.exception_handler(SceneError)
    @app.exception_handler(TrajectoryError)
    def _unreadable(request, exc):
        return JSONResponse({"detail": str(exc)}, status_code=422)

    @app.get("/api/runs")
    def runs():
        out = index.listing()
        for r in out:
            if r.get("scene"):
                # every listed scene is under a root (index.scene_of): shown under its run's
                r["scene"] = os.path.relpath(r["scene"], r["root"])
        return {"roots": roots, "runs": out}

    @app.get("/api/run")
    def run_summary(run: str = Query(...)):
        r = run_of(run)
        sc = scene_of(r)
        if sc is None:
            raise HTTPException(404, f"{r.id}: its scene is not under the roots")
        v = view_of(r) if r.kind == "trajectory" else None
        names = [b.name for b in sc.bodies]
        if v is not None and v.meta.get("bodies") != names:
            raise HTTPException(409, f"{r.id}: trajectory bodies {v.meta.get('bodies')} are not the scene's {names}")
        X0 = v.field("X")[0].astype(float) if v is not None and len(v) else None
        bodies = []
        for i, b in enumerate(sc.bodies):
            mp = sc.mesh_path(b)
            mesh = None
            if mp and os.path.isfile(mp):
                try:
                    check(mp, roots)
                    mesh = {"url": f"/api/mesh?run={r.id}&body={b.name}", "faces": M.stl_face_count(mp),
                            "display_faces": M.DISPLAY_FACES}
                except Refused:
                    mesh = {"error": "outside the server's roots"}
            # The trajectory's X is the com; the mesh is in the body's frame.
            # The com in that frame, from frame 0 (X0 = position + R com,
            # the solver's own start): the app places the mesh at X - R(Q) com.
            if X0 is not None:
                com = quat_rotate_inv(b.quaternion, X0[i] - np.asarray(b.position, float)).tolist()
            else:
                com = b.com
            bodies.append({"index": i, "name": b.name, "kind": b.kind, "colour": KIND_COLOURS[b.kind],
                           "material": b.material, "position": b.position, "quaternion": b.quaternion,
                           "com": com, "axis": b.axis, "mesh": mesh})
        cables, tmax = [], 0.0
        if v is not None:
            tmax, per = v.tension_range()
        by_name = {c.name: c for c in sc.cables}
        # A tendon-mode scene (format v3) keeps its cords in tendons.cables,
        # not in sc.cables: take their diameter (and break load) from there,
        # or the viewer gets no diameter and cannot draw them true to size.
        tendon_by_name = {tc["name"]: tc for tc in ((sc.tendons or {}).get("cables") or [])}
        meta_cables = v.meta["cables"] if v is not None else [{"name": c.name} for c in sc.cables]
        for j, mc in enumerate(meta_cables):
            c = by_name.get(mc["name"])
            tc = tendon_by_name.get(mc["name"])
            cables.append({"index": j, "name": mc["name"],
                           "diameter": c.diameter if c else (tc.get("diameter") if tc else None),
                           "route": c.points if c else None,      # the polyline as laid (scene-only display)
                           "start": mc.get("start"), "end": mc.get("end"),
                           "points": (mc["end"] - mc["start"]) if "end" in mc else None,
                           "break_load": c.break_load if c else (tc.get("break_load") if tc else None),
                           "safety_factor": c.safety_factor if c else (tc.get("safety_factor") if tc else None),
                           "tension_max": per[j] if v is not None else None})
        t = v.t if v is not None else np.zeros(0)
        ppc = [c["points"] or 0 for c in cables]
        rec = F.record_bytes(len(bodies), ppc)
        out = {"id": r.id, "name": r.name, "kind": r.kind,
               "scene": os.path.relpath(sc.path, r.root),
               "bodies": bodies, "cables": cables, "states": states, "kind_colours": KIND_COLOURS,
               "gravity": sc.scenario.gravity,
               "time": {"frames": int(len(t)), "t0": float(t[0]) if len(t) else 0.0,
                        "t1": float(t[-1]) if len(t) else 0.0,
                        "output_rate": v.meta.get("output_rate") if v is not None else None,
                        "scenario_duration": sc.scenario.duration,
                        "t": t.tolist() if len(t) <= T_AXIS_MAX else None},
               "tension": {"max": tmax, "unit": "N"},
               "frames": {"url": f"/api/frames?run={r.id}", "record_bytes": rec,
                          "chunk_frames": max(1, CHUNK_BYTES // rec), "protocol": F.PROTOCOL},
               "events": {"url": f"/api/events?run={r.id}",
                          "present": os.path.exists(os.path.join(r.folder, "events.csv"))},
               "summary_md": os.path.exists(os.path.join(r.folder, "summary.md"))}
        return out

    @app.get("/api/frames")
    def frames(run: str = Query(...), start: int = Query(0, ge=0), count: int | None = Query(None, ge=1)):
        r = run_of(run)
        v = view_of(r)
        if start >= len(v):
            raise HTTPException(416, f"frame {start} of {len(v)}")
        rec = F.record_bytes(v.nb, [e - s for s, e in v.cables])
        limit = max(1, MAX_CHUNK_BYTES // rec)
        count = min(count or max(1, CHUNK_BYTES // rec), limit)
        buf = F.encode_chunk(v, start, count)
        return Response(buf, media_type=OCTET, headers={"X-Involve-Frames": f"{start}+{min(count, len(v) - start)}/{len(v)}"})

    @app.get("/api/mesh")
    def mesh(run: str = Query(...), body: str = Query(...), faces: int = Query(M.DISPLAY_FACES, ge=0)):
        r = run_of(run)
        sc = scene_of(r)
        if sc is None:
            raise HTTPException(404, f"{r.id}: no scene")
        try:
            b = sc.body(body)
        except Exception:
            raise HTTPException(404, f"no body {body!r}")
        mp = sc.mesh_path(b)
        if mp is None or not os.path.isfile(mp):
            raise HTTPException(404, f"body {body}: no mesh")
        buf, nf = M.mesh_bytes(mp, roots, cache_dir, faces)       # raises Refused outside the roots
        return Response(buf, media_type=OCTET, headers={"X-Involve-Faces": str(nf),
                                                        "Cache-Control": "max-age=3600"})

    @app.get("/api/events")
    def events(run: str = Query(...)):
        r = run_of(run)
        p = os.path.join(r.folder, "events.csv")
        if not os.path.exists(p):
            return {"events": []}
        sc = scene_of(r)
        return {"events": read_events(check(p, roots), [c.name for c in sc.cables] if sc else (),
                                      [b.name for b in sc.bodies] if sc else ())}

    @app.get("/api/summary", response_class=PlainTextResponse)
    def summary(run: str = Query(...)):
        r = run_of(run)
        p = os.path.join(r.folder, "summary.md")
        if not os.path.exists(p):
            raise HTTPException(404, "no summary.md")
        with open(check(p, roots)) as f:
            return f.read()

    # Phase 2, the live seam: @app.websocket("/api/live") would accept
    # ?run=ID, look up a growing FrameSource for it (a live run's frames,
    # appended by the runner as it writes them), send F.encode_chunk(source,
    # i, 1) for each frame i as it arrives, and close when the run ends -
    # the client feeds each message to the same decoder as a fetched chunk.

    if app_dist and os.path.isdir(app_dist):
        from fastapi.staticfiles import StaticFiles

        @app.middleware("http")
        async def _no_stale_app(request, call_next):
            # The page itself must never be cached: it names the hashed
            # bundle, so a cached page keeps a browser on an old build after a
            # rebuild (seen 2026-11-08: the cord-width fix did not reach the
            # owner's browser).  The hashed assets can be cached for good.
            response = await call_next(request)
            path = request.url.path
            if path == "/" or path.endswith(".html"):
                response.headers["Cache-Control"] = "no-cache"
            elif path.startswith("/assets/"):
                response.headers["Cache-Control"] = "public, max-age=31536000, immutable"
            return response

        app.mount("/", StaticFiles(directory=app_dist, html=True), name="app")
    else:
        @app.get("/", response_class=HTMLResponse)
        def placeholder():
            return ("<!doctype html><meta charset=utf-8><title>Involve UI</title>"
                    "<p>The web app is not built (ui/app/dist). The API is up: "
                    "<a href='/api/runs'>/api/runs</a>, <a href='/api/docs'>/api/docs</a>.</p>")

    return app
