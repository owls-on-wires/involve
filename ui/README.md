# Involve UI

A web viewer for Involve runs: the bodies in 3-D, the cables coloured by
tension, a play / scrub timeline over the frames. View only - runs are
started elsewhere (`python3 -m involve.run`).

- `server/` - the Python server (rung U.1): runs, scenes, meshes and frames
  over HTTP. FastAPI + uvicorn (a WebSocket for live runs is phase 2;
  `PROTOCOL.md` has every format).
- `app/` - the TypeScript web app (rung U.2: Vite + TypeScript + three.js
  0.160.0, no framework), built to `app/dist`, which the server serves at `/`.
- `make_samples.py` - small sample runs for the tests and for looking at.
- `tests/` - `python3 -m pytest ui/tests` from `/root/wt/involve-ui/involve`
  (the server's tests, and `test_e2e.py`: the app in headless Chromium).

## Start it

Once, to build the app (needs the network for `npm install`):

```
cd /root/wt/involve-ui/involve/ui/app && npm install && npm run build
```

Then one command:

```
cd /root/wt/involve-ui/involve
python3 ui/serve.py                 # http://127.0.0.1:8790/
python3 ui/serve.py --port 8800 --root /some/runs --root /other/runs
```

Open it through the workspace's port forwarding: forward port **8790** (VS
Code's *Ports* panel: *Forward a Port*, 8790; or the workspace's own port
forwarding) and open the forwarded address in a browser. The app uses
relative URLs only, so it works behind a forwarded path prefix too. It binds
loopback only (it has no authentication; `--host` accepts nothing else). Dependencies, once:
`uv pip install fastapi uvicorn orjson` (orjson is optional: a faster cold
listing). VTK (for decimation) is already in the environment.

Roots (default `/workspace/involve/out` and
`/workspace/radiant-strike-mk2/output/involve`) are searched for runs: a
folder with a `trajectory.npz` (its scene: the path the trajectory's meta
names, else the scene JSON beside it), or a scene JSON alone (shown at its
initial poses, no frames). Nothing is written under a root. The cache
(`--cache`, default `/root/wt/involve-ui/involve/out/ui-cache`, git-ignored)
holds decimated meshes and the listing's index; delete it at will.

## Sample runs

```
cd /root/wt/involve-ui/involve
python3 ui/make_samples.py                      # all three, CPU (INVOLVE_CPU=1)
python3 ui/make_samples.py --only capstan --force
python3 ui/make_samples.py --gpu                # only if nvidia-smi shows no other job
```

Into `/workspace/involve/out/ui-samples/` (git-ignored): `capstan` (rung
1.2's case, 0.7 s simulated, 351 frames: 25 s on the CPU), `cascade` (rung
4.1's A-B-C, one column, its whole 0.238 s stroke, 239 frames: 14 min on the
CPU), `r4` (the whole r4 collapsed, drum turning, 30 ms). Each folder is
self-contained: the scene it ran and its meshes (hard links to mk2's) beside
the trajectory.

`r4` was made on the GPU (rung U.2: `--only r4 --gpu`, 625 s, nothing
else on the GPU): 31 frames at 1 kHz, 7 bodies, 9 cables (4 594 particles),
3 events. On the CPU it had not finished after 29 min (rung U.1).

## The viewer (app/)

The look follows the workspace's Serenity STEP viewer
(`/workspace/charts/step_viewer.serenity.html`): black background, the same
lights, Phong materials with 30 deg edges, orbit controls, the body list top
left, the controls top right, the model's info bottom left. Bodies are
coloured by kind (the server's `kind_colours`: fixed grey, slide blue, driven
purple, free orange, hinge green).

- **Mouse**: left-drag orbits, right-drag pans, wheel zooms. Hover a cable for
  its name, the hovered segment's tension at the current frame (or "slack"),
  and the cable's largest tension at that frame.
- **Run** (top right): every run the server lists; runs with frames first,
  then scenes alone (shown at their initial poses, cables as laid). The text
  box filters by name. `?run=ID&frame=N` in the address opens a run at a
  frame, and is kept up to date (pause to share or reload a view).
- **Bodies** (top left): checkbox shows / hides a body; the slider sets its
  opacity (lower it to see the cords inside the sections). **Cables**: show /
  hide each, with its peak tension over the run.
- **Section**: off; *lengthwise* cuts the bodies with a plane containing the
  blade axis (the sliding sections' axis; the scene's up when nothing slides),
  *turn* rotates it about the axis, *move* shifts it across; *across* cuts
  normal to the axis, *move* runs it along. Only bodies are cut, never cables.
- **cable width**: draw cords thicker or thinner. A cord is drawn at its true
  diameter or at 0.3 % of the scene's size, whichever is larger, times this.
- **mesh detail**: faces per body (the server decimates): its display level
  (50 000), 40 % or 10 % of it - for a slow GPU or a software renderer.
- **edges**: the 30 deg feature edges (hidden on a see-through body).
- **Reset view**: the home camera, fitted to the whole run (every body over
  the whole stroke).
- **Legend**: cable tension on a fixed scale from slack to this run's peak
  (the server's `tension.max`), the same in every frame: deep red (light
  load) to pale yellow (the peak). Slack (at most 0.1 % of the peak) is cyan
  and drawn thinner, never the bottom of the ramp.
- **Events**: the run's `events.csv`, listed and marked on the timeline
  (yellow triangles); click either to jump to the first frame at or after it.
- **Timeline** (bottom): first frame (Home), one frame back (Left arrow;
  Shift: 10), play / pause (Space), one frame forward (Right arrow; Shift:
  10), last frame (End); the speed (real time, 1/10 ... 1/10000 slow motion,
  or every frame - one frame per screen refresh, none skipped); the time and
  frame number. Click or drag on the track to scrub. Grey bars on the track
  are the frames loaded so far: playback starts with the first chunk and
  waits at a frame not yet loaded; scrubbing ahead fetches that chunk next.
  The default speed is the one that makes the run last closest to 8 s.

Development: `npm run dev` (Vite on 127.0.0.1:5173, hot reload) forwards
`/api` to a server already running on 8790 (`INVOLVE_UI_PORT` to change).
Checks: `npm run typecheck`, `npm test` (vitest: the frame and mesh
decoders against bytes from the server's own encoders -
`src/fixtures/make_fixtures.py` - the tension colour scale, the playback
clock), `npm run e2e` (= `python3 -m pytest ui/tests/test_e2e.py -s`:
each sample run in headless Chromium, screenshots at the first, middle and
last frame into `ui/out/`, events, streaming, section / hover, and the frame
rate into `ui/out/e2e.json`).

Frame rate: in a browser with a GPU, r4 (7 bodies, 332 000 faces at the
server's level, 4 585 cable segments) is a few draw calls; the script's own
work per frame (posing bodies, laying and colouring every segment) measures
1-2 ms. In this container there is no GPU for the browser, so the e2e test
renders with SwiftShader on the CPU, which is triangle-bound: its fps there
says more about the machine's load than about the app (see the rung report).
