"""Rung U.1: the server over the sample runs (ui/make_samples.py; under
/workspace/involve/out/ui-samples) and over a temporary root built here for
the refusals.

    cd /root/wt/involve-ui/involve && python3 -m pytest ui/tests
"""

import json
import os
import shutil
import socket
import subprocess
import sys
import time
import warnings

import numpy as np
import pytest

with warnings.catch_warnings():
    warnings.simplefilter("ignore")      # starlette's httpx deprecation note
    from fastapi.testclient import TestClient

from involve.scene import Scene
from involve.trajectory import Trajectory
from server import meshes as M
from server.app import create_app
from server.frames import TrajectoryView, decode_chunk
from server.paths import DEFAULT_ROOTS

from conftest import UI

SAMPLES = "/workspace/involve/out/ui-samples"
SAMPLE_NAMES = ("capstan", "cascade", "r4")
STARTUP_LIMIT = 3.0          # s: the rung's requirement, process start to a listing


def present_samples():
    return [n for n in SAMPLE_NAMES if os.path.exists(os.path.join(SAMPLES, n, "trajectory.npz"))]


def sample_id(name):
    # the samples sit under the first default root (/workspace/involve/out)
    return f"0/{os.path.relpath(os.path.join(SAMPLES, name, 'trajectory.npz'), DEFAULT_ROOTS[0])}"


@pytest.fixture(scope="module")
def client(tmp_path_factory):
    if not present_samples():
        pytest.skip("no sample runs: python3 ui/make_samples.py")
    app = create_app(DEFAULT_ROOTS, str(tmp_path_factory.mktemp("cache")))
    return TestClient(app)


def test_lists_sample_runs(client):
    runs = {r["id"]: r for r in client.get("/api/runs").json()["runs"]}
    for name in present_samples():
        r = runs[sample_id(name)]
        tr = Trajectory.load(os.path.join(SAMPLES, name, "trajectory.npz"))
        assert r["kind"] == "trajectory"
        assert r["frames"] == len(tr) > 1
        assert r["bodies"] == len(tr.meta["bodies"]) and r["cables"] == len(tr.meta["cables"])
        assert r["duration"] == pytest.approx(tr["t"][-1] - tr["t"][0])
        assert r["has_events"] and r["scene"].startswith("ui-samples/" + name + "/")


@pytest.mark.parametrize("name", SAMPLE_NAMES)
def test_scene_summary_matches_scene_file(client, name):
    if name not in present_samples():
        pytest.skip(f"sample {name} not made")
    s = client.get("/api/run", params={"run": sample_id(name)}).json()
    tr = Trajectory.load(os.path.join(SAMPLES, name, "trajectory.npz"))
    sc = Scene.load(os.path.join(SAMPLES, name, os.path.basename(s["scene"])))
    assert [b["name"] for b in s["bodies"]] == [b.name for b in sc.bodies]
    for b, sb in zip(s["bodies"], sc.bodies):
        assert b["kind"] == sb.kind and b["colour"] == s["kind_colours"][sb.kind]
        assert b["position"] == list(sb.position) and b["quaternion"] == list(sb.quaternion)
        assert b["mesh"]["faces"] == M.stl_face_count(sc.mesh_path(sb))
    # the com the summary derives puts frame 0's X back on the scene's pose
    from involve.solver import quat_rotate      # numpy only, no Warp kernels run
    X0 = tr["X"][0]
    for i, (b, sb) in enumerate(zip(s["bodies"], sc.bodies)):
        assert np.allclose(np.asarray(sb.position) + quat_rotate(np.asarray(sb.quaternion), np.asarray(b["com"])), X0[i],
                           atol=1e-6)
    assert [c["name"] for c in s["cables"]] == [c.name for c in sc.cables]
    for c, mc in zip(s["cables"], tr.meta["cables"]):
        assert (c["start"], c["end"], c["points"]) == (mc["start"], mc["end"], mc["end"] - mc["start"])
        assert c["diameter"] == next(x.diameter for x in sc.cables if x.name == c["name"])
    assert s["time"]["frames"] == len(tr)
    assert np.allclose(s["time"]["t"], tr["t"])
    assert s["tension"]["max"] == pytest.approx(float(tr["tension"].max()), rel=1e-6)


@pytest.mark.parametrize("name", SAMPLE_NAMES)
def test_frames_equal_trajectory(client, name):
    """A chunk from the middle of the run, decoded, is the trajectory's
    arrays to float32 - read by Involve's own reader, not the server's."""
    if name not in present_samples():
        pytest.skip(f"sample {name} not made")
    tr = Trajectory.load(os.path.join(SAMPLES, name, "trajectory.npz"))
    F = len(tr)
    start, count = F // 3, max(1, min(7, F // 3))
    r = client.get("/api/frames", params={"run": sample_id(name), "start": start, "count": count})
    assert r.status_code == 200
    head, recs = decode_chunk(r.content)
    assert (head["first"], head["count"]) == (start, count) and len(recs) == count
    f32 = lambda a: np.asarray(a, np.float32)     # noqa: E731
    X, Q, A, x, T, C = tr["X"], tr["Q"], tr["angle"], tr["x"], tr["tension"], tr["ctype"]
    for k, rec in enumerate(recs):
        i = start + k
        assert rec.frame == i and rec.t == f32(tr["t"][i])
        assert np.array_equal(rec.X, f32(X[i])) and np.array_equal(rec.Q, f32(Q[i]))
        assert np.array_equal(rec.angle, f32(A[i]))
        for c, mc in zip(rec.cables, tr.meta["cables"]):
            s0, e0 = mc["start"], mc["end"]
            assert np.array_equal(c.points, f32(x[i, s0:e0]))
            assert np.array_equal(c.tension, f32(T[i, s0:e0 - 1]))
            assert np.array_equal(c.state, C[i, s0:e0].astype(np.uint8))


def test_frames_chunked_cover_the_run(client):
    """Chunks of the summary's suggested size, fetched one after another,
    give every frame once, in order - a client streams a run this way."""
    name = present_samples()[0]
    s = client.get("/api/run", params={"run": sample_id(name)}).json()
    n, step, seen = s["time"]["frames"], s["frames"]["chunk_frames"], []
    step = min(step, max(1, n // 3))     # force several chunks on a small run
    for start in range(0, n, step):
        _, recs = decode_chunk(client.get("/api/frames", params={"run": sample_id(name), "start": start,
                                                                  "count": step}).content)
        seen += [r.frame for r in recs]
    assert seen == list(range(n))
    assert client.get("/api/frames", params={"run": sample_id(name), "start": n}).status_code == 416


def test_view_equals_involve_reader():
    """The server's lazy reader (frames.TrajectoryView) holds the same
    arrays as involve.trajectory.Trajectory.load, to float32."""
    name = present_samples()[0] if present_samples() else pytest.skip("no samples")
    p = os.path.join(SAMPLES, name, "trajectory.npz")
    v, tr = TrajectoryView(p), Trajectory.load(p)
    for k in ("X", "Q", "angle", "x", "tension"):
        assert np.array_equal(v.field(k), tr[k].astype(np.float32))
    assert np.array_equal(v.field("ctype"), tr["ctype"].astype(np.uint8))
    assert np.array_equal(v.t, tr["t"])


def test_mesh_face_counts(client):
    name = present_samples()[-1]           # the largest made: r4's meshes are 0.3 M faces
    rid = sample_id(name)
    s = client.get("/api/run", params={"run": rid}).json()
    b = max(s["bodies"], key=lambda b: b["mesh"]["faces"])
    full = b["mesh"]["faces"]
    for budget in (0, full // 4):
        r = client.get("/api/mesh", params={"run": rid, "body": b["name"], "faces": budget})
        assert r.status_code == 200
        v, f = M.decode(r.content)
        stated = int(r.headers["X-Involve-Faces"])
        assert stated == len(f)
        assert f.max() < len(v) and np.isfinite(v).all()
        if budget == 0:
            assert stated == full
        else:
            assert 0.9 * budget <= stated <= budget
    # the default level of detail: the summary's display budget
    r = client.get(b["mesh"]["url"])
    want = min(full, b["mesh"]["display_faces"])
    assert 0.9 * want <= int(r.headers["X-Involve-Faces"]) <= want


# --------------------------------------------------------------------------
# refusals: a temporary root, a scene in it naming a mesh outside, a symlink
# --------------------------------------------------------------------------
@pytest.fixture(scope="module")
def jail(tmp_path_factory):
    base = tmp_path_factory.mktemp("jail")
    root, outside = base / "root", base / "outside"
    (root / "ok").mkdir(parents=True)
    outside.mkdir()
    cyl = os.path.join(SAMPLES, "capstan", "cylinder.stl")
    if not os.path.exists(cyl):
        pytest.skip("no capstan sample")
    shutil.copy(cyl, outside / "secret.stl")
    shutil.copy(cyl, root / "ok" / "body.stl")
    sc = Scene()
    sc.add_body(name="in", kind="fixed", mesh="body.stl")
    sc.add_body(name="out", kind="fixed", mesh="../../outside/secret.stl")
    sc.save(str(root / "ok" / "scene.json"))
    (outside / "x.json").write_text(json.dumps({"involve_scene": 2}))
    os.symlink(outside, root / "link")              # a folder under the root that leads out of it
    app = create_app([str(root)], str(base / "cache"))
    return TestClient(app), root


def test_refuses_traversal_and_outside_paths(jail):
    c, root = jail
    ids = [r["id"] for r in c.get("/api/runs").json()["runs"]]
    assert ids == ["0/ok/scene.json"], ids        # nothing through the symlink
    assert c.get("/api/mesh", params={"run": "0/ok/scene.json", "body": "in", "faces": 0}).status_code == 200
    # a scene naming a mesh outside the roots: listed as such, never served
    s = c.get("/api/run", params={"run": "0/ok/scene.json"}).json()
    assert s["bodies"][1]["mesh"] == {"error": "outside the server's roots"}
    assert c.get("/api/mesh", params={"run": "0/ok/scene.json", "body": "out"}).status_code == 403
    for bad in ("0/../outside/x.json", "0/ok/../../outside/x.json", "0//etc/passwd", "/etc/passwd",
                "../x", "0/./ok/scene.json", "0/link/x.json", "x/ok/scene.json", "0/ok/scene.json\x00"):
        for ep in ("/api/run", "/api/frames", "/api/events", "/api/summary"):
            assert c.get(ep, params={"run": bad}).status_code in (400, 403, 404), (ep, bad)
    for bad in ("0/../outside/x.json", "0/ok/../../outside/x.json", "../x"):
        assert c.get("/api/run", params={"run": bad}).status_code == 400
    # a scene alone has no frames
    assert c.get("/api/frames", params={"run": "0/ok/scene.json"}).status_code == 404
    # and the static mount does not serve files from anywhere else
    assert c.get("/../outside/x.json").status_code in (400, 403, 404) or "involve_scene" not in c.get(
        "/../outside/x.json").text


def test_events_as_json(jail):
    """events.csv as monitors.write_events_csv writes it, read back with
    cable and body split out of `where` by the scene's names."""
    from involve.monitors import Event, write_events_csv
    c, root = jail
    ev = [Event(0.0125, "cable_slack", cable="cab", body=None, detail={"T": 0.5, "n": 3}),
          Event(0.25, "penetration", cable="cab", body="in", detail={"depth": 1.5e-6, "state": "slip"})]
    sc = Scene.load(str(root / "ok" / "scene.json"))
    sc.add_cable(name="cab", points=[[0, 0, 1], [0, 0, 2]], diameter=1e-3, EA=1e3)
    sc.save(str(root / "ok" / "scene.json"))
    write_events_csv(ev, str(root / "ok" / "events.csv"))
    try:
        got = c.get("/api/events", params={"run": "0/ok/scene.json"}).json()["events"]
    finally:
        os.remove(root / "ok" / "events.csv")
    assert [(e["t"], e["kind"], e["cable"], e["body"]) for e in got] == \
        [(0.0125, "cable_slack", "cab", None), (0.25, "penetration", "cab", "in")]
    assert got[0]["values"] == {"T": 0.5, "n": 3} and got[1]["values"] == {"depth": 1.5e-6, "state": "slip"}


def test_unreadable_scene_is_422(tmp_path):
    """A scene this reader refuses (a newer format: the main tree's tendon
    mode writes version 3) answers 422 with the reader's message, which the
    app shows - not a 500 (rung U.2 found one)."""
    root = tmp_path / "root"
    (root / "new").mkdir(parents=True)
    sc = Scene()
    sc.add_body(name="b", kind="fixed")
    p = sc.save(str(root / "new" / "scene.json"))
    with open(p) as f:
        d = json.load(f)
    d["involve_scene"] = 99
    with open(p, "w") as f:
        json.dump(d, f)
    c = TestClient(create_app([str(root)], str(tmp_path / "cache")), raise_server_exceptions=False)
    r = c.get("/api/run", params={"run": "0/new/scene.json"})
    assert r.status_code == 422, (r.status_code, r.text)
    assert "scene version 99" in r.json()["detail"]


def _free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def test_startup_cold_under_3s(tmp_path):
    """`python3 ui/serve.py` from a cold cache (an empty cache folder) over
    the default roots, to its first answered /api/runs."""
    import httpx
    port = _free_port()
    t0 = time.time()
    p = subprocess.Popen([sys.executable, os.path.join(UI, "serve.py"), "--port", str(port),
                          "--cache", str(tmp_path / "cache")], cwd=os.path.dirname(UI),
                         stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    try:
        n = None
        while time.time() - t0 < 30:
            try:
                r = httpx.get(f"http://127.0.0.1:{port}/api/runs", timeout=5)
                if r.status_code == 200:
                    n = len(r.json()["runs"])
                    break
            except httpx.TransportError:
                time.sleep(0.02)
        dt = time.time() - t0
        assert n is not None, p.stdout.read().decode() if p.poll() is not None else "no answer"
        print(f"\n  cold start to a listing of {n} runs: {dt:.2f} s")
        assert dt < STARTUP_LIMIT
        # bound to loopback only: the container's own address does not answer
        ip = _host_ip()
        if ip:
            with pytest.raises(httpx.TransportError):
                httpx.get(f"http://{ip}:{port}/api/runs", timeout=2)
    finally:
        p.terminate()
        p.wait(10)


def _host_ip():
    """A non-loopback address of this host, if it has one."""
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as s:
        try:
            s.connect(("10.255.255.255", 1))       # no packet is sent: picks the outgoing interface
            ip = s.getsockname()[0]
        except OSError:
            return None
    return None if ip.startswith("127.") else ip


def test_refuses_public_bind():
    r = subprocess.run([sys.executable, os.path.join(UI, "serve.py"), "--host", "0.0.0.0", "--port", "1"],
                       capture_output=True, text=True, timeout=30)
    assert r.returncode != 0 and "loopback" in r.stderr
