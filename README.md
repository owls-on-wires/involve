# Involve (Rust)

Involve is a mechanism simulator for makers: rigid bodies, cords and
friction, run against the claims a design makes. This folder is its port
to a single Rust executable: no runtime dependencies, the web viewer built
in, fast on the CPU.

**The authority is [`../involve-py/RUST-GOAL.md`](../involve-py/RUST-GOAL.md).**
It says what is ported (the tendon mode, its checks and outputs, the viewer,
the CLI), what is deferred (the particle solver, the design check), the
ground rules, and the ladder of rungs R.0 - R.8 with their pass criteria and
design record. `../involve-py/docs/INVOLVE-GOAL.md` stays the specification of
what Involve computes, and the Python engine in `../involve-py` is the
reference: on a disagreement the Rust is wrong until shown otherwise.

## Try it

One file, nothing else installed: no Python, no nix, no libraries.  The
release binaries (`tools/release.sh` here, or CI from a tag: one per
target, `involve-<version>-<target>`) are static on Linux, so any Linux
of the same architecture runs them:

```
mv involve-0.2.0-x86_64-unknown-linux-gnu involve && chmod +x involve
./involve version
./involve run scene.json --out run   # a scene and the meshes it names, beside it
./involve serve --root .              # then open http://127.0.0.1:8790/
```

A scene is what mk2's exporter writes (`../radiant-strike-mk2/src/scene.py`)
or any of the reference set's (`../involve-py/out/reference/L5/<run>/scene.json`
with `L5/meshes/`). The start checks run first (`path_invalid`,
`guides_on_mesh`): a refusal is written into `run/` and named, and a
warning (`WARN guide_uncovered`: a guide face spanning a notch or a hole of
its part) is printed and does not stop the run.  mk2's and r4's scenes pass
them since rung V.F; `--no-check` skips them.
`involve serve` lists every run and scene under its roots; the viewer is
compiled into the binary.  Rung R.8 did exactly this in an empty root
(chroot: the binary, mk2's motor-cycle scene and its meshes, nothing
else): the run took 2.8 s with the release binary (4.7 s with the
earlier musl build) and wrote the dynamically linked build's arrays
to the bit, and the server answered every endpoint, its first frame chunk
0.10 s after the first request.

The x86-64 binaries need an x86-64-v3 CPU (Haswell, 2013, or later: AVX2,
FMA); on an older one, build from source without that flag (`.cargo/config.toml`
says how and why): the same numbers, slower.

## Status

Rung **V.F** (GOAL.md, the v1 ladder): `guides_on_mesh` judges each guide
against the mesh its body references, with the deflection derived from that
mesh's own facets (the chordal sag `r (1 - cos(delta / 2))` of the facet
pairs that tessellate the guide's circles, floored at the scene's declared
`mesh_deflection`) and a coverage rule (at least 3/4 of the samples within
twice it, none inside the part beyond that; the rest a `guide_uncovered`
warning).  Every L5 reference scene now starts without `--no-check` but the
two lock_shim variants, whose exporter moves collar_top guides off their
meshes (refused, as ruled); passing the checks moves no output byte.

Rung **R.8**: speed and packaging.  The performance targets of RUST-GOAL.md
are met on this machine while the shared host is quiet (its design record
has the table under both loads and the profile);
every cut left every output file the same bytes.  `involve run a.json
b.json ... --out DIR [--jobs N]` runs several scenes side by side, one per
thread (the sweeps).  `tools/release.sh [TAG]` builds the static Linux
binaries (x86-64, arm64) from a tag reproducibly; macOS arm64 and Windows
x86-64 are CI's (`../.github/workflows/involve.yml`).  `tools/bench.py`
measures CPU time per reference scene and digests every output.

Rung **R.7**: the viewer. `involve serve [--port P] [--root DIR ...]
[--cache DIR]` is the Python server (`../involve-py/ui/serve.py`) in the
binary: the run index, `/api/runs`, `/api/run`, `/api/frames` (IVF1),
`/api/mesh` (IVM1), `/api/events`, `/api/summary`, and the TypeScript app
(`../involve-py/ui/app`, built by npm, compiled in). All 150 responses of
the frozen V reference are asked of it in `crates/viewer/tests/v_reference.rs`:
108 are the Python server's to the byte, and the other 42 are decimated
meshes, where the decimation is this crate's own quadric decimation in
place of VTK's: each is within the same face budget, and its Hausdorff
distance to the full mesh is no worse than VTK's (worst 0.986 of it, best
0.026; the table is in RUST-GOAL.md's design record).
`../involve-py/ui/tests/test_e2e.py` passes against the binary's server
(`INVOLVE_BIN`, 7 tests: the page opens, plays, sections and colours
each sample run, in headless Chromium).

Rung **R.6**: mk2 end to end. `involve run` runs every level 5 reference
scene (mk2's stroke and lock, the motor cycle at 1 and 0.5 ms, the tip
push, three cycles, the friction sweep and the blade orientations), and
`../involve-py/tests/test_level5.py` passes unchanged on the binary's
outputs (42 tests). The Newton step's dense algebra is the reference's
own arithmetic (`involve-tendon`'s `openblas`): SciPy's LU (OpenBLAS's
recursive `getrf` and `getrs` with their Haswell kernels) and NumPy's
products and dots, held to the bit by `tests/lu_oracle.rs`. With it, 19 of
the 22 level 5 runs match the reference, every T.1 run and r4's stroke are
the reference to the bit, and so are mk2's stroke, its push without
friction and four of the sweep's runs. The other three (`cycles3`,
`cycles3_h0.5ms`, `sweep_mu0.11`) leave the reference after a least-norm
step (`SINGULAR_PIVOT`), whose SVD is not LAPACK's to the bit. They are
judged as chaotic scenes under RUST-GOAL.md's rule, with the
demonstration recorded in its design record.

Rung **R.5**: `involve run scene.json --out DIR` runs the start checks
(`path_invalid`, `guides_on_mesh`; a refusal exits 2 with its events.csv
and summary.md), then the tendon run with its route and load monitors
(`route_through_body`, `route_unwrap`, `route_fold`, `cable_overload`,
`joint_past_stop`, `involve-monitors`), and writes trajectory.npz,
tendon.npz, events.csv and summary.md as the Python engine writes them
(`involve-output`); `involve check scene.json [--out DIR]` runs the start
checks alone. Every T.1 and T.2 reference run matches the Python
engine's four files (events.csv to the byte; trajectory.npz read by
Python's own `Trajectory.load`), and all 25 recorded start-check refusals
are reproduced to the byte. `involve-tendon` holds the tendon mode's
model and implicit step: bodies on slides and hinges, gravity, loads,
stops from face pairs, slide friction, the cord law, the capstan at vias
and wraps, drums, `NODE_DRAG`, backward Euler with semi-smooth Newton,
the predictor, the line search, step halving, `GAP_HOLD`, the
`SINGULAR_PIVOT` least-norm step (R.3); the `angle` and `velocity` drives
and the `motor`, the no-back, `duty_cap`, an angle table handed to its
motor, a joint's drag, the hinge thrust bearing and the energy record
(R.4). Rung R.2's `involve-geom` holds the geometry and the exact mesh
queries, rung R.1's `involve-scene` the scene format, rung R.0 the
workspace and `involve version`. The design check (`design_check`) is
refused by name.

The comparison with the Python reference, and the Python ladder's tests run
on the binary's outputs:

```
cargo build --release
cd ../involve-py && python3 tools/compare_reference.py --rung R.3 --no-check
cd ../involve-py && python3 tools/compare_reference.py --rung R.4 --no-check
cd ../involve-py && python3 tools/compare_reference.py --rung R.5
cd ../involve-py && python3 tools/compare_reference.py --set L5 --checks-only
cd ../involve-py && python3 tools/compare_reference.py --rung R.6
cd ../involve-py && INVOLVE_BIN=../involve/target/release/involve python3 -m pytest tests/test_levelT.py
cd ../involve-py && INVOLVE_BIN=../involve/target/release/involve python3 -m pytest tests/test_level5.py
cd ../involve-py && INVOLVE_BIN=../involve/target/release/involve python3 -m pytest ui/tests/test_e2e.py -s
```

`--rung R.6` gives 19 of 22 (the three chaotic runs are reported as they
are); the last two give 30 and 42 passed.

The oracle tests compare against Python's own answers:

```
cd ../involve-py && python3 tools/scene_oracle.py     # ~70 s, into out/rust/oracle
cd ../involve-py && python3 tools/geom_oracle.py      # ~3.5 min, into out/rust/geom-oracle
cd ../involve-py && python3 tools/check_oracle.py     # ~4.5 min, into out/rust/check-oracle
cd ../involve-py && python3 tools/lu_oracle.py        # seconds, into out/rust/lu-oracle
```

Where there is no Python reference (CI), `INVOLVE_NO_ORACLE=1` skips
them.

## Layout

```
Cargo.toml          the workspace (edition 2024, Rust 1.93)
crates/scene        scene JSON v1-3, STL, guides              (R.1)
crates/geom         poses, tendon geometry, mesh BVH, queries  (R.2)
crates/tendon       the model and the implicit step            (R.3, R.4, R.6)
crates/monitors     start checks, route and load monitors      (R.5)
crates/output       tendon.npz (R.3); trajectory.npz, events, summary (R.5)
crates/viewer       HTTP server, IVF1 / IVM1, decimation, app  (R.7)
crates/cli          run, check, serve, version; the GPU probe  (R.0 -)
crates/involve      the `involve` binary
nix/static-*.nix    the static Linux release toolchains (x86-64, arm64 cross)  (R.8)
nix/musl64.nix      R.0's musl toolchain (not the release build: musl's libm, R.8)
tools/build-app.sh  builds the web app (npm ci && npm run build)  (R.7)
tools/release.sh    the release binaries from a tag, reproducibly  (R.8)
tools/bench.py      CPU time per reference scene, the sweep, the viewer; output digests  (R.8)
tests/runtimes.csv  each rung's test wall time when it first passed
```

CI for the four release targets is `../.github/workflows/involve.yml`
(written, not yet run: this workspace has no runner).

## Build

On this workspace's machine there is no cargo on `PATH`; nixpkgs has one:

```
cd involve
nix-shell -p cargo rustc clippy rustfmt --run 'cargo build --release'
nix-shell -p cargo rustc clippy rustfmt --run 'cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test --all'
./target/release/involve version
```

The web viewer is compiled into the binary from
`../involve-py/ui/app/dist`, which npm builds (node is in `shell.nix`;
the bundle is never committed). Build it first, once and after the app
changes; without it the binary builds anyway, with a cargo warning, and
`involve serve` serves a placeholder page as the Python server does:

```
tools/build-app.sh                     # npm ci && npm run build in ../involve-py/ui/app
nix-shell -p cargo rustc clippy rustfmt --run 'cargo build --release'
./target/release/involve serve --root ../involve-py/out   # http://127.0.0.1:8790/
```

Anywhere else, with [rustup](https://rustup.rs) and Rust 1.93 or later:

```
cargo build --release
```

The release binaries are static on Linux (glibc linked in, `+crt-static`;
not musl, whose libm gives other last bits than the reference's), built
from a tag in a clean tree by one script:

```
tools/release.sh involve-v0.2.0        # -> ../involve-py/out/rust/release/<commit>/
```

It builds the web app, then `involve-0.2.0-x86_64-unknown-linux-gnu` and
`-aarch64-unknown-linux-gnu` (cross, `nix/static-*.nix`), checks each is
static and runs (arm64 under qemu), and writes SHA256SUMS.  Two runs on one
tag give the same bytes.  macOS arm64 and Windows x86-64 need Apple's and
Microsoft's linkers; CI builds them.

To profile (this container allows no perf events; valgrind's callgrind
works):

```
cargo build --profile profiling
nix-shell -p valgrind --run 'valgrind --tool=callgrind target/profiling/involve run scene.json --out /tmp/r --no-check'
python3 tools/bench.py --cpus 2 --repeat 3 --sweep --viewer   # the targets' figures
```

## `involve version`

```
$ involve version
involve 0.2.0
commit 73c266ff9ac2
target x86_64-unknown-linux-gnu
gpu: NVIDIA GeForce RTX 3090 Ti (Vulkan, DiscreteGpu, NVIDIA 570.195.03)
```

The last line is a GPU probe through `wgpu`: the adapter, or `none, CPU (why)`.
It never fails the command. The static Linux release binaries have no
probe (built without the `gpu` feature: a static executable cannot load a
Vulkan loader) and say so. A missing Vulkan loader, a missing driver or a
hung driver (after 10 s) all print `none, CPU`. Phase R runs on the CPU
regardless, because the tendon mode's systems are small. A statically linked
Linux binary cannot load the Vulkan loader at all, so it always reports
`none, CPU`. The glibc build finds the GPU where a loader and a driver are
installed.

## The reference

The Python outputs this port must reproduce are frozen by
`../involve-py/tools/freeze_reference.py` into `../involve-py/out/reference/`
(git-ignored, about 0.5 GB). Their sizes and digests, the Python commit and
the commands are in `../involve-py/tests/reference_manifest.json`.
