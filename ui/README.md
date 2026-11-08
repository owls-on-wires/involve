# Involve UI

A web viewer for Involve runs: the bodies in 3-D, the cables coloured by
tension, a play / scrub timeline over the frames. View only - runs are
started elsewhere (`python3 -m involve.run`).

- `server/` - the Python server (rung U.1): runs, scenes, meshes and frames
  over HTTP. FastAPI + uvicorn (a WebSocket for live runs is phase 2;
  `PROTOCOL.md` has every format).
- `app/` - the TypeScript web app (rung U.2), built to `app/dist`, which the
  server serves at `/`.
- `make_samples.py` - small sample runs for the tests and for looking at.
- `tests/` - `python3 -m pytest ui/tests` from `/root/wt/involve-ui/involve`.

## Start it

```
cd /root/wt/involve-ui/involve
python3 ui/serve.py                 # http://127.0.0.1:8790/
python3 ui/serve.py --port 8800 --root /some/runs --root /other/runs
```

Open it through the workspace's port forwarding. It binds loopback only (it
has no authentication; `--host` accepts nothing else). Dependencies, once:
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

`r4` is not on disk yet: on the CPU it had not finished 30 ms after 29 min
(rung U.1 stopped it), and the GPU was in use by the ladder's own workflow.
Make it with `--only r4 --gpu` once `nvidia-smi` and `pgrep -af pytest` show
nothing else running; the tests pick it up when it is there.
