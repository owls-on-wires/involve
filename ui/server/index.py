"""Finding runs under the roots, lazily.

A run is a folder holding a trajectory.npz (and the scene it ran: the path
the trajectory's meta names, else the scene file beside it), or a scene
file alone - shown with its bodies at their initial poses and no frames.
A scene file is any *.json whose first bytes hold the "involve_scene"
version key (Scene.to_dict writes it first; the ladder's generators name
their scenes capstan.json, hang.json, ..., the exporter scene.json).

The walk itself only lists directories (mk2's output: ~400 folders, ~1,900
meshes - a few milliseconds); nothing is parsed until a listing asks, and
each run's details are cached on (path, size, mtime) in memory and in
ui-cache/index.json, so a restart re-reads only what changed.  Meshes are
never opened here (meshes.py, on demand)."""

import json
import os
import threading

try:
    # 3-4x the standard parser on the exporter's 0.6-3.5 MB scenes: a cold
    # listing of mk2's ~340 scenes in ~0.25 s rather than ~0.9 s
    import orjson as _fastjson
except ImportError:            # optional: the server runs without it, slower
    _fastjson = None

from .paths import Refused, real, safe_rel, under

TRAJECTORY = "trajectory.npz"
SCENE_KEY = b'"involve_scene"'
SCENE_PEEK = 256          # bytes: the version key is the first one Scene.to_dict writes
SKIP_DIRS = {"ui-cache", "__pycache__", "node_modules"}
SKIP_JSON = {"expected.json"}      # the exporter's answers beside its scene
INDEX_FILE = "index.json"
INDEX_VERSION = 1


def is_scene_file(path):
    try:
        with open(path, "rb") as f:
            return SCENE_KEY in f.read(SCENE_PEEK)
    except OSError:
        return False


def scene_files(folder, names):
    return sorted(os.path.join(folder, n) for n in names
                  if n.endswith(".json") and not n.startswith(".") and n not in SKIP_JSON
                  and is_scene_file(os.path.join(folder, n)))


def _sig(path):
    st = os.stat(path)
    return [st.st_size, st.st_mtime_ns]


class Run:
    """One entry of the index.  `id` is "<root number>/<path of its
    trajectory.npz or scene file under that root>" - stable across restarts
    while the roots are, and never a path the server joins blindly (the
    index is the only way from an id to a file)."""

    def __init__(self, rid, root, path, kind):
        self.id, self.root, self.path, self.kind = rid, root, path, kind
        self.folder = os.path.dirname(path)

    @property
    def rel(self):
        return os.path.relpath(self.path, self.root)

    @property
    def name(self):
        rel_folder = os.path.relpath(self.folder, self.root)
        base = os.path.basename(self.path)
        if self.kind == "scene" and base != "scene.json":
            return f"{rel_folder}:{base[:-5]}"
        return rel_folder


class Index:
    def __init__(self, roots, cache_dir=None):
        self.roots = [real(r) for r in roots]
        self.cache_dir = cache_dir
        self.runs = {}
        self._lock = threading.Lock()
        self._details = {}        # path -> {"sig", "d"}
        self._dirty = False
        self._load_cache()

    # -- the walk ------------------------------------------------------------
    def scan(self):
        runs = {}
        for i, root in enumerate(self.roots):
            if not os.path.isdir(root):
                continue
            for folder, dirs, files in os.walk(root):
                dirs[:] = sorted(d for d in dirs if not d.startswith(".") and d not in SKIP_DIRS)
                if TRAJECTORY in files:
                    p = os.path.join(folder, TRAJECTORY)
                    found = [(p, "trajectory")]
                else:
                    found = [(p, "scene") for p in scene_files(folder, files)]
                for p, kind in found:
                    rid = f"{i}/{os.path.relpath(p, root)}"
                    runs[rid] = Run(rid, root, p, kind)
        with self._lock:
            self.runs = runs
        return runs

    def get(self, rid):
        """The run with this id (a rescan first if it is not yet indexed: a
        run finished since the last walk), else KeyError.  Malformed ids,
        traversal included, are Refused before any lookup."""
        head, sep, rel = (rid or "").partition("/")
        if not sep or not head.isdigit():
            raise Refused(f"bad run id {rid!r}")
        safe_rel(rel)
        if rid not in self.runs:
            self.scan()
        return self.runs[rid]

    # -- details (cached) ----------------------------------------------------
    def details(self, run):
        sig = _sig(run.path)
        ev = os.path.join(run.folder, "events.csv")
        sig += _sig(ev) if os.path.exists(ev) else [0, 0]
        c = self._details.get(run.path)
        if c and c["sig"] == sig:
            return c["d"]
        d = self._trajectory_details(run) if run.kind == "trajectory" else self._scene_details(run.path)
        d["has_events"] = os.path.exists(ev)
        d["events"] = _count_rows(ev) if d["has_events"] else 0
        self._details[run.path] = {"sig": sig, "d": d}
        self._dirty = True
        return d

    def listing(self):
        self.scan()
        out = []
        for rid, r in sorted(self.runs.items()):
            try:
                d = self.details(r)
            except Exception as e:             # a broken file is listed, with why
                d = {"error": f"{type(e).__name__}: {e}"}
            out.append(dict(id=rid, name=r.name, kind=r.kind, root=r.root, path=r.rel, **d))
        self._save_cache()
        return out

    def _scene_details(self, path):
        # Light: counts and the scenario's duration from the JSON alone.
        # The scene endpoint loads it through involve.scene (validated).
        with open(path, "rb") as f:
            raw = f.read()
        d = _fastjson.loads(raw) if _fastjson else json.loads(raw)
        sc = d.get("scenario", {})
        return {"scene": path, "bodies": len(d.get("bodies", [])), "cables": len(d.get("cables", [])),
                "frames": 0, "duration": None, "scenario_duration": sc.get("duration")}

    def _trajectory_details(self, run):
        from .frames import read_head
        meta, t = read_head(run.path)
        scene = self.scene_of(run, meta)
        d = {"scene": scene, "bodies": len(meta.get("bodies", [])), "cables": len(meta.get("cables", [])),
             "frames": int(len(t)), "t0": float(t[0]) if len(t) else None,
             "t1": float(t[-1]) if len(t) else None,
             "duration": float(t[-1] - t[0]) if len(t) else 0.0,
             "output_rate": meta.get("output_rate")}
        if scene:
            d["scenario_duration"] = self._scene_details(scene)["scenario_duration"]
        return d

    def scene_of(self, run, meta=None):
        """The scene file a run shows: itself (scene-only), else the scene
        the trajectory's meta names (absolute, or relative to the run
        folder), else a scene file beside the trajectory with that name, else
        the only scene file beside it.  None if none of those exists under
        a root (a scene elsewhere is not read: its meshes could not be
        served)."""
        if run.kind == "scene":
            return run.path
        if meta is None:
            from .frames import read_head
            meta, _ = read_head(run.path)
        named = meta.get("scene") or ""
        cands = []
        if named:
            cands.append(named if os.path.isabs(named) else os.path.join(run.folder, named))
            cands.append(os.path.join(run.folder, os.path.basename(named)))
        beside = scene_files(run.folder, os.listdir(run.folder))
        if len(beside) == 1:
            cands.append(beside[0])
        for c in cands:
            if os.path.isfile(c) and under(c, self.roots) and is_scene_file(c):
                return c
        return None

    # -- the persistent cache ------------------------------------------------
    def _cache_path(self):
        return os.path.join(self.cache_dir, INDEX_FILE) if self.cache_dir else None

    def _load_cache(self):
        p = self._cache_path()
        if not p or not os.path.exists(p):
            return
        try:
            with open(p) as f:
                c = json.load(f)
            if c.get("version") == INDEX_VERSION:
                self._details = c["runs"]
        except (OSError, ValueError, KeyError):
            self._details = {}

    def _save_cache(self):
        p = self._cache_path()
        if not p or not self._dirty:
            return
        os.makedirs(self.cache_dir, exist_ok=True)
        tmp = f"{p}.{os.getpid()}.tmp"
        with open(tmp, "w") as f:
            json.dump({"version": INDEX_VERSION, "runs": self._details}, f)
        os.replace(tmp, p)
        self._dirty = False


def _count_rows(csv_path):
    with open(csv_path, "rb") as f:
        return max(0, sum(1 for line in f if line.strip()) - 1)    # less the header


