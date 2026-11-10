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

Rung **R.2**: `involve-geom` holds the tendon mode's geometry (poses
and point Jacobians, node frames, the wrap's tangent construction and
helical walk, the drum's helix and take-off, the cable's segments,
lengths and their Jacobians) and the exact mesh queries (`MeshQuery`
over a BVH, the route monitor's inside test, segment crossings). Each
answers bit for bit as the Python engine does. Rung R.1's `involve-scene`
reads scene files of versions 1 to 3, writes them back byte for byte as
the Python writer does, refuses a malformed scene naming the field, and
reads STL into trimesh's arrays. Rung R.0 built the workspace skeleton
and `involve version`. The other library crates are empty and say which
rung fills them. `involve run`, `check` and `serve` say which rung builds
them and exit 1. The Python engine runs everything until then.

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
crates/output       trajectory.npz, tendon.npz, events, summary (R.5)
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
