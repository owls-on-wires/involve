# Involve in Rust — Goal

Port Involve to a single Rust executable: no runtime dependencies, the web
viewer built in, fast on the CPU, and GPU-accelerated where a GPU helps and
is present. This is phase **R** of `VISION.md`. The port is a translation,
not a redesign: the Python implementation is the reference, and the port is
accepted only when it reproduces it.

`INVOLVE-GOAL.md` stays the specification of what Involve computes. This
document specifies how the Rust version is built, what it must match, and
when it is done.

## Why

- **Distribution.** Today Involve needs a nix shell, a Python virtualenv,
  Warp, SciPy, trimesh, VTK and FastAPI. A maker, or an agent in a fresh
  sandbox, should download one file and run it.
- **Speed.** Tendon mode is a small, dense, implicit problem, but in Python
  a motor cycle of mk2 still costs 120–400 s of CPU, almost all of it
  interpreter overhead around small linear solves. Compiled, the same
  arithmetic should take seconds. The sweeps that matter, with 14 runs in
  rung 5.5 and Monte Carlo later, become interactive.
- **A foundation.** Phases C (body contact), M (mechanism library) and A
  (agent interface) in `VISION.md` are built on this core, not on the
  Python one.

## Boundary

**In scope (phase R):**

- The scene format, versions 1–3: reading all three, and writing version
  3 with the same rule as today. A scene with tendons is written as version
  3, and one without is written as version 2, bit for bit.
- **Tendon mode, complete:**
  - **Bodies and joints:** slides and hinges, stops from face pairs, slide
    friction, joint drag and the thrust bearing.
  - **Loads and drives:** gravity in any direction, external loads, and
    the angle, velocity and motor drives. The motor brings its
    torque–speed line, current limit, no-back (two-way and one-way) and
    `duty_cap`.
  - **Cords:** the end, via, wrap and drum nodes, segment cord mechanics
    (stretch, damping, unilateral), and capstan stick and slip.
  - **Solver:** backward Euler with semi-smooth Newton, a predictor, a
    line search, step halving, `GAP_HOLD` and the singular-pivot fallback.
  - **Accounting:** the energy record.
- **The start checks and monitors tendon mode uses:**
  - **Start checks:** `path_invalid` and `guides_on_mesh`.
  - **Route monitors:** `route_through_body`, `route_unwrap`, `route_fold`,
    `cable_overload` and `joint_past_stop`.
  - **Mesh queries:** an exact mesh query for these: closest point,
    inside or outside, and segment against mesh.
- **Outputs, in the formats the Python version writes:**
  - `trajectory.npz` (version 1);
  - `tendon.npz`;
  - `events.csv`;
  - `summary.md`.

  The existing Python tests, the viewer and mk2's tools then read the
  Rust outputs unchanged.
- **The viewer:** the TypeScript app embedded in the binary. The server's
  endpoints are reimplemented, with the same JSON and the same binary frame
  (`IVF1`) and mesh (`IVM1`) encodings:
  - `/api/runs`, `/api/run`, `/api/frames`, `/api/mesh`;
  - `/api/events`, `/api/summary`.

  Server-side mesh decimation (quadric edge collapse) is native.
- **The CLI:**
  - `involve run scene.json --out DIR [--duration S] [--no-check]`;
  - `involve check scene.json`;
  - `involve serve [--port P] [--root DIR ...]`;
  - `involve version`.

**Deferred to later phases (named, not dropped):**

- **The particle solver** (`solver.py`, about 7,000 lines on Warp) and its
  ladder, levels 0–4 and G. It is phase **R.P**: a `wgpu` compute port,
  taken up when a close-up question needs it. Until then the Python
  particle solver stays runnable and is the only one.
- **The design check** (`design.py`, `guides.py`, sharp features and wall
  thickness). It is phase **R.D**. Its cost is the lesson that it must be
  incremental and memory-bounded before it is ported: a cold mk2 check took
  8 hours or more and was killed by the memory limit.
- **Live streaming** to the viewer (WebSocket) and the controller hook. These
  belong to phases A and L in `VISION.md`.

**Out of scope:** any new physics. The port adds nothing that the Python
tendon mode does not compute. New capability starts after phase R passes,
on the Rust core.

## Ground rules

1. **Python is the reference.**
   - **Freezing:** before any Rust is written, the Python outputs of every
     reference scene are frozen into a reference set: the scene, the
     outputs and the Python commit that made them.
   - **On disagreement:** the Rust version is wrong until shown otherwise.
   - **A Python bug:** if the disagreement is a Python bug, it is fixed in
     Python first, the reference is regenerated, and the fix is recorded.
2. **No tolerance is loosened to pass.** Every tolerance in `test_levelT.py`
   and `test_level5.py` is kept. Rust's own comparison tolerances against
   the reference are below, each with its reason.
3. **The same named constants.** `STEP`, `NEWTON_TOL`, `HALVINGS`,
   `GAP_HOLD`, `SINGULAR_PIVOT`, `NODE_DRAG` and the others keep their
   names, values and stated reasons, in one module.
4. **Design-blind, as before.** No scene names, no mk2 knowledge, nothing
   tuned for one layout.
5. **Deterministic.** The same scene and the same binary give byte-identical
   outputs on one machine. The CPU path is single-threaded per run unless
   parallel and serial runs are shown bit-identical. Parallelism is across
   runs, as in the sweeps.
6. **No runtime dependencies.**
   - **What ships:** one statically linked executable per platform: Linux
     x86-64 and arm64, macOS arm64, Windows x86-64.
   - **Crates:** crates are allowed at build time. Each one is listed below
     with its reason, and anything that needs a system library at run time
     is refused.
7. **One rung at a time**, as in `INVOLVE-GOAL.md`: a builder and an
   independent verifier, with the reference set as the oracle.

## Architecture

```
involve (one binary)
├── scene      read/write scene JSON v1–3, STL, guides; validation with fixable messages
├── geom       vectors, poses, the tangent constructions, helices; mesh BVH and exact queries
├── tendon     the model and the implicit step (dense LU on small systems)
├── monitors   the start checks and the route/load monitors; events
├── output     trajectory.npz / tendon.npz (npy inside zip), events.csv, summary.md
├── viewer     HTTP server, run index, IVF1/IVM1 encoders, decimation, embedded app
└── cli        run, check, serve, version
```

**Crates.** The minimum, all pure Rust or vendored, none needing a system
library at run time:

| Need | Crate | Why |
|---|---|---|
| JSON | `serde`, `serde_json` | The scene format and all the APIs |
| Dense linear algebra | `faer` (or `nalgebra`) | The Newton step's LU, with partial pivoting; the pivot ratio is read for `SINGULAR_PIVOT` |
| npz | `zip` (deflate) and a small own `.npy` writer and reader | The Python and viewer readers stay unchanged |
| HTTP | `axum` on `tokio`, or `tiny_http` | The viewer's endpoints; a small surface |
| Embedded assets | `rust-embed` (or `include_dir`) | The built viewer is compiled in |
| Parallel runs | `rayon` | Sweeps: one run per thread |
| GPU, later | `wgpu` | Vulkan, Metal or DX12 at run time without a system SDK; used by R.P and phase C |

STL reading, the mesh BVH, quadric decimation and the CSV writer are written
in-tree. They are small, and owning them keeps the binary dependency-free.

**GPU in phase R.** Tendon mode does not need one: its systems have a few
dozen unknowns, and the CPU wins. The GPU arrives with R.P (particles) and
phase C (contact). `wgpu` is wired in during R only as far as a device probe
in `involve version`, which reports the adapter or "none, CPU", so the
fallback path is exercised from the start.

## The reference set

Frozen once, before the first Rust rung, by a Python script committed with
it. All reference scenes are generated, never hand-written, as the ladder
requires.

| Set | Scenes | What is frozen |
|---|---|---|
| **T.1** | The seven analytic calibrations of `scenes/levelT.py`: hang (three gravity directions), capstan (3 angles × 2 frictions, stick and slip), tackle (μ = 0 and 0.2), drum (pitch 0 and 1.2 mm), stop, work balance, route-event faults | The scene, trajectory, tendon outputs, events and the analytic expectation each test derives |
| **T.2** | r4's stroke from mk2's exporter | Ditto, plus `mechanics.py`'s numbers it is checked against |
| **L5** | mk2 as designed: 5.1 stroke and lock, 5.2 motor cycle at 1 and 0.5 ms, 5.3 push (design, `lock_shim`, frictionless), 5.4 three cycles, 5.5 sweep (μ 0.05–0.15) and the three blade orientations | Ditto. These are the large scenes: the end-to-end proof |
| **V** | The viewer's sample runs and the fault run | Every endpoint's response, byte for byte, from the Python server |

## Acceptance against the reference

Two levels, both required:

1. **The ladder's own tests pass on Rust outputs.**
   - **How:** `test_levelT.py` and `test_level5.py` run with Involve's
     runner switched to the binary (an `INVOLVE_BIN` setting) and pass
     unchanged.
   - **Why this level:** it is the property the Python version was
     accepted on.
2. **The trajectories match the reference.** For every reference scene:
   - **Body coordinates and tensions:** every q, and every segment tension,
     within 1e-6 relative or 1e-9 absolute (m, rad, N) at every output
     frame. Why: both solve the same equations to `NEWTON_TOL` 1e-8 N, so
     two correct implementations agree to well under 1e-6. A larger
     difference is a different equation, not roundoff.
   - **Events:** the same kinds, bodies and cables, at the same frame.
   - **Step outcome:** every step that the reference accepted without
     halving is accepted without halving. Halving counts may differ by at
     most one per step, since the singular-pivot fallback may tip either
     way on roundoff, and the total over a run may differ by at most 1 %.
   - **Writer round-trip:** each output file's arrays read back equal under
     the comparisons above, and their metadata JSON matches key for key,
     the version and path fields excepted.

Where a scene is chaotic, a measured quantity may diverge in time without
either version being wrong. The candidates are a landing's bounce and the
stall onset in 5.5's runs at 0.08 and above. Such a scene is then judged
on its ladder test (level 1) and its end state. The divergence is shown
to grow from roundoff: it appears in Python alone when a tolerance is
nudged by 1e-12. It is recorded, never assumed.

## Ladder

| Rung | Delivers | Pass |
|---|---|---|
| **R.0** | The reference set frozen. Workspace skeleton: crates, CI on the four targets, the static-link check. `involve version` with its GPU probe | The reference script reproduces itself, because Python is deterministic. Each target builds one file that runs on a clean machine (a container with no libraries) |
| **R.1** | `scene`: reads v1–3, writes v3 and v2 as Python does; validation with messages; STL; guides as data | Every scene in the repo loads. Written back, it is byte-identical to Python's writer. Malformed scenes give messages naming the field |
| **R.2** | `geom`: poses, the via angle, the wrap's 2-D tangent construction and helical walk, the drum's helix and take-off, segment lengths and their Jacobians; the mesh BVH and exact queries | Unit cases against Python's functions on random inputs, within 1e-12 relative. Jacobians against finite differences. Mesh queries equal `proximity.MeshQuery` on mk2's meshes |
| **R.3** | `tendon`: the model and the step, with prescribed drives only | The T.1 hang, capstan, tackle, drum and stop scenes match the reference. `test_levelT.py`'s analytic checks pass on the Rust outputs |
| **R.4** | The motor, no-back, `duty_cap`, joint drag and thrust bearing; the energy record | T.1's work-balance scene; T.2 (r4) matches the reference and `mechanics.py` within T.2's 1 % |
| **R.5** | `monitors` and `output`: the start checks, the five route and load monitors, events.csv, summary.md, trajectory.npz, tendon.npz | The route-event fault scene fires each event on its own fault and nothing else. Python's `Trajectory.load` and the viewer read every Rust output |
| **R.6** | mk2 end to end: level 5 on Rust | Every L5 reference scene matches. `test_level5.py` passes unchanged on Rust outputs, step-convergence tests included |
| **R.7** | `viewer`: the server endpoints, the encoders, decimation, the embedded app; `involve serve` | Every V endpoint matches the Python server. The viewer's end-to-end test (`ui/tests/test_e2e.py`) passes against the binary. A decimated mesh is within the Python face budget and its Hausdorff distance |
| **R.8** | Speed and packaging: profile, cut, measure; the release binaries | The performance targets below. The binaries build reproducibly from a tag. The README's "Try it" works with one download |

## Performance targets

Measured CPU time on this workspace's machine, against the Python figures
recorded in `tests/runtimes.csv` and the level 5 record:

| Scene | Python | Target |
|---|---|---|
| T.1 calibration suite | ~71 s | under 2 s |
| r4 stroke (T.2) | ~27 s | under 0.5 s |
| mk2 motor cycle, 1 ms (5.2) | ~120 s | under 5 s |
| mk2 three cycles (5.4) | ~396 s | under 15 s |
| mk2 friction sweep, 14 runs (5.5) | ~7 min wall on 8 processes | under 30 s wall |
| Viewer: first frame of a 4,500-frame run | ~1 s | under 0.2 s |

The time goes where it should: the dense LU and the tangent
constructions. If a target is missed, the profile is recorded. A target is
never met by changing a tolerance, the step or the output rate.

## Stop conditions

Phase R is done when:

1. **R.0–R.8 pass**, each with a builder and an independent verifier.
2. **Clean machine.** One binary per target runs `involve run` on mk2's
   level 5 scenes and `involve serve` on their outputs on a clean machine,
   with no Python, nix, Warp or VTK.
3. **The tests stay valid.** The Python ladder tests for tendon mode pass
   on the binary's outputs, so `INVOLVE-GOAL.md`'s phase T stays satisfied
   with Rust as the engine.
4. **Python stays usable.** The Python tendon mode is kept runnable. It is
   not deleted: it stays the reference for R.P and R.D, and for any later
   disagreement. A note in `INVOLVE-GOAL.md` names the binary as the
   default engine for tendon mode.

## Risks

- **Silent model drift.** The Python tendon mode carries rung-by-rung
  fixes, each with its reason: `GAP_HOLD`, `SINGULAR_PIVOT`, `THRUST_LAG`,
  the predictor, the extensible-cord capstan. A port that misses one
  passes the easy scenes and fails mk2.
  - **Defence:** the reference set includes the scenes that forced each
    fix.
  - **Port order:** the port reads the design record entry by entry, not
    just the code.
- **The npz boundary.** Writing NumPy's formats by hand invites dtype,
  byte-order and Fortran-order bugs.
  - **Defence:** R.5's round-trip test through Python's own reader, on
    every array.
- **The viewer server is wider than it looks:**
  - path safety under the roots;
  - the run index's caching;
  - the chunked frame encoding;
  - the face-budget decimation on CAD slivers, which defeated
    `fast_simplification`.

  **Defence:** R.7 checks byte equality of every endpoint's response, plus
  the slivered meshes in the V set.
- **Scope creep.** New physics before parity splits the reference.
  - **Defence:** nothing new until R.8 passes, as the boundary says.

## Staging after R

| Phase | Builds on | Note |
|---|---|---|
| **R.P** | `geom`, `output`, `wgpu` | The particle solver on the GPU, against levels 0–4 and G's references, frozen from Python the same way |
| **R.D** | `geom`, `monitors` | The design check, incremental and memory-bounded first: per-part caches, a streamed BVH, no cold re-lay of every cord |
| **C, M, A, E, L** | The Rust core | `VISION.md`'s roadmap. Each new capability gets its own calibration ladder in Rust from the start; there is no Python reference for new physics |

## Design record

*(empty: entries are added rung by rung, dated, with what was decided and
why, as in `INVOLVE-GOAL.md`)*
