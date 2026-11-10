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

## Status

Rung **R.4**: `involve-tendon` holds the tendon mode's model and implicit
step: bodies on slides and hinges, gravity, loads, stops from face pairs,
slide friction, the cord law, the capstan at vias and wraps, drums,
`NODE_DRAG`, backward Euler with semi-smooth Newton, the predictor, the
line search, step halving, `GAP_HOLD`, the `SINGULAR_PIVOT` least-norm
step (R.3); the `angle` and `velocity` drives and the `motor` (its
torque-speed line, torque limit and duty table), the no-back (two-way and
one-way), `duty_cap`, an angle table handed to its motor, a joint's drag,
the hinge thrust bearing with `THRUST_LAG`, and the energy record (R.4).
`involve run scene.json --out DIR --no-check` runs a tendon scene and
writes `tendon.npz` (`involve-output`) and `summary.md`. T.1's 34
reference runs and T.2's r4 stroke match the Python engine's within
RUST-GOAL.md's tolerances (1e-6 relative; 1e-9 absolute on q, `NEWTON_TOL`
on tensions), with the same steps and halvings; the stroke takes 0.4 s
against Python's 26.5 s. A mass from a mesh's volume is refused by name.
The start checks, route monitors, `events.csv` and `trajectory.npz` are
R.5's, so `involve run` needs `--no-check` until then. Rung R.2's
`involve-geom` holds the geometry and the exact mesh queries, rung R.1's
`involve-scene` the scene format, rung R.0 the workspace and `involve
version`. `involve check` and `serve` say which rung builds them and exit 1.

The comparison with the Python reference, and the Python ladder's tests run
on the binary's outputs:

```
cargo build --release
cd ../involve-py && python3 tools/compare_reference.py --rung R.3 --no-check
cd ../involve-py && python3 tools/compare_reference.py --rung R.4 --no-check
cd ../involve-py && INVOLVE_BIN=../involve/target/release/involve python3 -m pytest tests/test_levelT.py
```

The last gives 28 passed: its two route-event tests are rung R.5's.

The oracle tests compare against Python's own answers:

```
cd ../involve-py && python3 tools/scene_oracle.py     # ~70 s, into out/rust/oracle
cd ../involve-py && python3 tools/geom_oracle.py      # ~3.5 min, into out/rust/geom-oracle
```

Where there is no Python reference (CI), `INVOLVE_NO_ORACLE=1` skips
them.

## Layout

```
Cargo.toml          the workspace (edition 2024, Rust 1.93)
crates/scene        scene JSON v1-3, STL, guides              (R.1)
crates/geom         poses, tendon geometry, mesh BVH, queries  (R.2)
crates/tendon       the model and the implicit step            (R.3, R.4)
crates/monitors     start checks, route and load monitors      (R.5)
crates/output       tendon.npz (R.3); trajectory.npz, events, summary (R.5)
crates/viewer       HTTP server, IVF1 / IVM1, decimation, app  (R.7)
crates/cli          run, check, serve, version; the GPU probe  (R.0 -)
crates/involve      the `involve` binary
nix/musl64.nix      the static Linux x86-64 toolchain on this workspace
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

Anywhere else, with [rustup](https://rustup.rs) and Rust 1.93 or later:

```
cargo build --release
```

The release binaries are static. On Linux x86-64:

```
nix-shell nix/musl64.nix --run 'cargo build --release --target x86_64-unknown-linux-musl'
file target/x86_64-unknown-linux-musl/release/involve     # static-pie linked
ldd  target/x86_64-unknown-linux-musl/release/involve     # statically linked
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
It never fails the command. A missing Vulkan loader, a missing driver or a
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
