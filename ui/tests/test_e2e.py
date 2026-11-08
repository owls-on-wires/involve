"""Rung U.2: the web app end to end, in headless Chromium.

    cd /root/wt/involve-ui/involve && python3 -m pytest ui/tests/test_e2e.py -s
    (or: cd ui/app && npm run e2e)

Builds the app if ui/app/dist is missing, starts the real server (serve.py,
a free loopback port) on the sample runs' root plus a temporary root, and
drives the page with Playwright (Chromium and Node from shell.nix:
CHROMIUM_PATH, PLAYWRIGHT_NODEJS_PATH; WebGL through SwiftShader).  For each
sample run: screenshots at the first, middle and last frame into ui/out/
(git-ignored), the bodies' poses or the cords' points differ between them,
the cable colours change, and the console stays clean.  Then: events on the
timeline jump to their frame; playback starts while later chunks are still
streaming (the download throttled); and a frame-rate measurement of the
largest run, written to ui/out/e2e.json.

The temporary root holds one fixture run: the capstan sample copied with an
events.csv written here (three events at a quarter, half and three quarters
of its duration) - the samples' own runs recorded none, and the timeline's
markers need some.  It is a test fixture, named so, never listed as a real run.
"""

import csv
import json
import os
import shutil
import socket
import subprocess
import sys
import time

import numpy as np
import pytest

from conftest import UI

SAMPLES = "/workspace/involve/out/ui-samples"
SAMPLE_ROOT = "/workspace/involve/out"
SAMPLE_NAMES = ("capstan", "cascade", "r4")
OUT = os.path.join(UI, "out")
APP = os.path.join(UI, "app")
VIEWPORT = {"width": 1400, "height": 900}
# SwiftShader: WebGL on the CPU, the same in a container with no GPU as on
# a laptop's browser (minus the speed).
CHROMIUM_ARGS = ["--no-sandbox", "--disable-dev-shm-usage", "--use-gl=angle", "--use-angle=swiftshader",
                 "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"]
LOAD_TIMEOUT_MS = 600_000      # r4's meshes are decimated on first request (cold cache: minutes)
FPS_SECONDS = 4.0              # the frame-rate measurement's window
# The download speed for the streaming check: slow enough that a run of
# several chunks takes seconds to arrive, so playback is seen to start first.
THROTTLE_BYTES_PER_S = 100_000

pw = pytest.importorskip("playwright.sync_api")


def present():
    return [n for n in SAMPLE_NAMES if os.path.exists(os.path.join(SAMPLES, n, "trajectory.npz"))]


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def make_fixture_root(tmp):
    """tmp/capstan-events-fixture: the capstan sample with three events."""
    src = os.path.join(SAMPLES, "capstan")
    dst = os.path.join(tmp, "capstan-events-fixture")
    shutil.copytree(src, dst)
    with np.load(os.path.join(dst, "trajectory.npz")) as z:
        t = np.asarray(z["t"])
    times = [float(t[0] + f * (t[-1] - t[0])) for f in (0.25, 0.5, 0.75)]
    with open(os.path.join(dst, "events.csv"), "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["time", "kind", "where", "value"])
        for k, s in enumerate(times):
            w.writerow([f"{s:.6g}", "test_fixture_event", "cable", f"n={k}"])
    return dst, times


@pytest.fixture(scope="module")
def server(tmp_path_factory):
    if not present():
        pytest.skip("no sample runs: python3 ui/make_samples.py")
    if not os.environ.get("CHROMIUM_PATH"):
        pytest.skip("CHROMIUM_PATH unset: run inside nix-shell")
    if not os.path.exists(os.path.join(APP, "dist", "index.html")):
        subprocess.run(["npm", "run", "build"], cwd=APP, check=True)
    tmp = str(tmp_path_factory.mktemp("root"))
    fixture, times = make_fixture_root(tmp)
    port = free_port()
    log = open(os.path.join(tmp, "server.log"), "w")
    proc = subprocess.Popen([sys.executable, os.path.join(UI, "serve.py"), "--port", str(port),
                             "--root", SAMPLE_ROOT, "--root", tmp], stdout=log, stderr=subprocess.STDOUT)
    url = f"http://127.0.0.1:{port}/"
    import urllib.request
    for _ in range(300):
        try:
            urllib.request.urlopen(url + "api/runs", timeout=2).read()
            break
        except Exception:
            if proc.poll() is not None:
                raise RuntimeError(open(log.name).read())
            time.sleep(0.2)
    os.makedirs(OUT, exist_ok=True)
    yield {"url": url, "fixture_id": "1/capstan-events-fixture/trajectory.npz", "event_times": times}
    proc.terminate()
    proc.wait(10)


@pytest.fixture(scope="module")
def browser():
    with pw.sync_playwright() as p:
        b = p.chromium.launch(executable_path=os.environ["CHROMIUM_PATH"], headless=True, args=CHROMIUM_ARGS)
        yield b
        b.close()


class Page:
    """A page with its console watched: every error and page error kept."""

    def __init__(self, browser, url):
        self.ctx = browser.new_context(viewport=VIEWPORT)
        self.page = self.ctx.new_page()
        self.errors = []
        self.page.on("console", lambda m: m.type == "error" and self.errors.append(m.text))
        self.page.on("pageerror", lambda e: self.errors.append(str(e)))
        self.url = url

    def open(self, run_id, frame=0):
        self.page.goto(f"{self.url}?run={run_id}&frame={frame}")
        self.page.wait_for_function(
            "() => { const s = window.__involve && window.__involve.state();"
            " return s && s.ready && s.complete; }", timeout=LOAD_TIMEOUT_MS)

    def state(self):
        return self.page.evaluate("() => window.__involve.state()")

    def digest(self):
        return self.page.evaluate("() => window.__involve.digest()")

    def seek(self, i):
        self.page.evaluate(f"() => window.__involve.seek({i})")
        self.page.wait_for_function(f"() => window.__involve.state().frame === {i}")
        self.page.wait_for_timeout(300)        # two animation frames and then some: drawn

    def close(self):
        self.ctx.close()


def sample_id(name):
    return f"0/ui-samples/{name}/trajectory.npz"


@pytest.mark.parametrize("name", SAMPLE_NAMES)
def test_sample_run_plays(server, browser, name):
    if name not in present():
        pytest.skip(f"sample {name} not made")
    p = Page(browser, server["url"])
    try:
        p.open(sample_id(name))
        n = p.state()["frames"]
        assert n > 2
        shots = {}
        for label, i in (("start", 0), ("middle", n // 2), ("end", n - 1)):
            p.seek(i)
            shots[label] = p.digest()
            p.page.screenshot(path=os.path.join(OUT, f"{name}_{label}_f{i}.png"))
        a, b, c = shots["start"], shots["middle"], shots["end"]
        assert a["segments"] > 0
        moved = lambda u, v: (np.abs(np.subtract(u["X"], v["X"])).max(initial=0) > 1e-6
                              or abs(u["pointSum"] - v["pointSum"]) > 1e-6)
        assert moved(a, b) and moved(b, c), "nothing moved between start, middle and end"
        recoloured = lambda u, v: np.abs(np.subtract(u["colourSum"], v["colourSum"])).max() > 1e-3
        assert recoloured(a, b) or recoloured(b, c), "the cable colours never changed"
        assert not p.errors, p.errors
    finally:
        p.close()


def test_events_on_the_timeline(server, browser):
    p = Page(browser, server["url"])
    try:
        p.open(server["fixture_id"])
        p.page.wait_for_function("() => window.__involve.state().events === 3")
        marks = p.page.locator("#eventMarks button")
        assert marks.count() == 3
        t = np.load(os.path.join(SAMPLES, "capstan", "trajectory.npz"))["t"]
        for k, s in enumerate(server["event_times"]):
            marks.nth(k).click()
            s = float(f"{s:.6g}")                       # as events.csv holds it
            tol = 0.5 * 10 ** (np.floor(np.log10(abs(s))) - 5)
            want = int(np.searchsorted(t.astype(np.float64), s - tol))     # the first frame at or after
            p.page.wait_for_function(f"() => window.__involve.state().frame === {want}")
        p.page.screenshot(path=os.path.join(OUT, "events_fixture.png"))
        # the arrow keys step one frame
        f0 = p.state()["frame"]
        p.page.locator("#view canvas").click(position={"x": 700, "y": 300})
        p.page.keyboard.press("ArrowRight")
        p.page.wait_for_function(f"() => window.__involve.state().frame === {f0 + 1}")
        p.page.keyboard.press("ArrowLeft")
        p.page.wait_for_function(f"() => window.__involve.state().frame === {f0}")
        assert not p.errors, p.errors
    finally:
        p.close()


def test_section_opacity_and_hover(server, browser):
    """The largest run at its middle frame: the bodies see-through and cut
    lengthwise along the blade axis (screenshot), then a cord hovered: the
    tooltip names it and gives its tension at this frame."""
    name = max(present(), key=lambda n: os.path.getsize(os.path.join(SAMPLES, n, "trajectory.npz")))
    p = Page(browser, server["url"])
    try:
        p.open(sample_id(name))
        n = p.state()["frames"]
        p.seek(n // 2)
        p.page.select_option("#clipMode", "lengthwise")
        nb = p.page.locator("#bodyList .component-opacity").count()
        for i in range(nb):
            p.page.locator("#bodyList .component-opacity").nth(i).fill("0.35")
        p.page.wait_for_timeout(500)
        p.page.screenshot(path=os.path.join(OUT, f"{name}_section_f{n // 2}.png"))
        # hover the middle point of the most loaded cable
        summary = json.load(__import__("urllib.request").request.urlopen(f"{server['url']}api/run?run={sample_id(name)}"))
        j = max(range(len(summary["cables"])), key=lambda k: summary["cables"][k]["tension_max"] or 0)
        m = summary["cables"][j]["points"]
        pt = p.page.evaluate(f"() => window.__involve.cablePoint({j}, {m // 2})")
        p.page.mouse.move(pt["x"], pt["y"])
        tip = p.page.locator("#tooltip")
        tip.wait_for(state="visible", timeout=5000)
        text = tip.inner_text()
        assert any(c["name"] in text for c in summary["cables"]), text
        assert " N" in text or "slack" in text, text
        p.page.screenshot(path=os.path.join(OUT, f"{name}_hover.png"))
        assert not p.errors, p.errors
    finally:
        p.close()


def test_plays_while_streaming(server, browser):
    """Throttled to THROTTLE_BYTES_PER_S: playback starts, and frames
    advance, while later chunks are still on their way."""
    import urllib.request

    def chunks(n):
        d = json.load(urllib.request.urlopen(f"{server['url']}api/run?run={sample_id(n)}"))
        return -(-d["time"]["frames"] // d["frames"]["chunk_frames"])
    name = max(present(), key=chunks)              # the run that streams in the most chunks
    assert chunks(name) >= 3, "no sample run spans three chunks"
    p = Page(browser, server["url"])
    try:
        cdp = p.ctx.new_cdp_session(p.page)
        cdp.send("Network.enable")
        cdp.send("Network.emulateNetworkConditions", {"offline": False, "latency": 20,
                                                      "downloadThroughput": THROTTLE_BYTES_PER_S,
                                                      "uploadThroughput": THROTTLE_BYTES_PER_S})
        p.page.goto(f"{server['url']}?run={sample_id(name)}&frame=0")
        p.page.wait_for_function("() => { const s = window.__involve && window.__involve.state();"
                                 " return s && s.run && s.loaded > 0; }", timeout=120_000)
        # every frame; watched from inside the page, each animation frame,
        # until playback has moved on a few frames
        s = p.page.evaluate("""() => new Promise((resolve) => {
            window.__involve.setSpeed(5); window.__involve.play();
            const tick = () => { const s = window.__involve.state();
              if (s.frame > 3) resolve(s); else requestAnimationFrame(tick); };
            requestAnimationFrame(tick); })""")
        assert s["loaded"] < s["frames"], f"all {s['frames']} frames were in before playback was seen: {s}"
        assert p.page.locator("#loaded div").count() >= 1
        p.page.screenshot(path=os.path.join(OUT, f"{name}_streaming.png"))
        assert not p.errors, p.errors
    finally:
        p.close()


def test_frame_rate(server, browser):
    """Playback at one frame per refresh over the largest sample run, at
    each mesh detail level: the drawn frames per second and the JavaScript
    time per frame, written to ui/out/e2e.json with the machine's load (a
    software renderer shares the CPU with whatever else is running)."""
    name = max(present(), key=lambda n: os.path.getsize(os.path.join(SAMPLES, n, "trajectory.npz")))
    p = Page(browser, server["url"])
    out = {"run": name, "loadavg_1min": os.getloadavg()[0], "cpus": os.cpu_count(),
           "renderer": None, "levels": []}
    try:
        p.open(sample_id(name))
        out["renderer"] = p.page.evaluate("""() => { const gl = document.querySelector('#view canvas').getContext('webgl2');
            const e = gl.getExtension('WEBGL_debug_renderer_info');
            return e ? gl.getParameter(e.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER); }""")
        levels = p.page.locator("#detail option").count()
        for level in range(levels):
            p.page.evaluate(f"() => window.__involve.setDetail({level})")
            p.page.wait_for_function("() => window.__involve.state().ready", timeout=LOAD_TIMEOUT_MS)
            out["levels"].append(measure(p, level))
            print(f"\nframe rate, {name}: {out['levels'][-1]}")
        with open(os.path.join(OUT, "e2e.json"), "w") as f:
            json.dump(out, f, indent=1)
        assert all(r["framesAdvanced"] > 0 for r in out["levels"])
        assert not p.errors, p.errors
    finally:
        p.close()


def measure(p, level):
    p.page.evaluate("() => { window.__involve.pause(); window.__involve.setSpeed(5); window.__involve.seek(0); }")
    p.page.wait_for_function("() => window.__involve.state().frame === 0")
    p.page.evaluate("() => window.__involve.play()")
    res = p.page.evaluate("""(secs) => new Promise((resolve) => {
            const t0 = performance.now(); const f0 = window.__involve.state().frame; let n = 0;
            const tick = () => { n++; const dt = performance.now() - t0;
              if (dt < secs * 1000) requestAnimationFrame(tick);
              else { const s = window.__involve.state();
                     resolve({ seconds: dt / 1000, rafs: n, framesAdvanced: s.frame - f0,
                               fps: (s.frame - f0) / (dt / 1000), jsMsPerFrame: s.renderMs, frames: s.frames }); } };
            requestAnimationFrame(tick); })""", FPS_SECONDS)
    res.update(level=level, detail=p.page.locator("#detail option").nth(level).inner_text(),
               cable_segments=p.digest()["segments"],
               info=" ".join(p.page.locator("#info").inner_text().split()))
    p.page.screenshot(path=os.path.join(OUT, f"playing_detail{level}.png"))
    return res
