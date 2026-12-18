# Involve

**Design verification for agents.**

![The Involve viewer on a telescoping mechanism: the parts list, the 3-D view with the cord wound on its drum, and the drum's reaction moment plotted over the run](.github/involve-demo.png)

Involve is a physics simulator that your agent can use to verify designs. It supports the following types of components:

- Rigid bodies
- Slides, hinges and lead screws
- Cables, pulleys and drums
- Springs
- Gears and belts
- Cams, latches and ratchets
- Contacts and friction
- Stops
- Motors

## Download

[![Linux x86-64](https://img.shields.io/badge/Linux-x86__64-2ea44f?style=for-the-badge&logo=linux&logoColor=white)](https://github.com/owls-on-wires/involve/releases/latest)
[![Linux arm64](https://img.shields.io/badge/Linux-arm64-2ea44f?style=for-the-badge&logo=linux&logoColor=white)](https://github.com/owls-on-wires/involve/releases/latest)
[![macOS](https://img.shields.io/badge/macOS-Apple_silicon-2ea44f?style=for-the-badge&logo=apple&logoColor=white)](https://github.com/owls-on-wires/involve/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-x86__64-2ea44f?style=for-the-badge&logoColor=white)](https://github.com/owls-on-wires/involve/releases/latest)

One static binary, nothing to install beside it. Each release also carries the documentation (`involve-<version>-docs.tar.gz`) and the examples with their runs (`involve-<version>-examples.tar.gz`).

**Linux** (x86-64; for arm64 use `aarch64-unknown-linux-gnu`)

```sh
curl -L -O https://github.com/owls-on-wires/involve/releases/latest/download/involve-1.26.0-x86_64-unknown-linux-gnu
curl -L -O https://github.com/owls-on-wires/involve/releases/latest/download/involve-1.26.0-docs.tar.gz
chmod +x involve-1.26.0-x86_64-unknown-linux-gnu && mv involve-1.26.0-x86_64-unknown-linux-gnu involve
tar -xzf involve-1.26.0-docs.tar.gz
./involve version
```

**macOS** (Apple silicon)

```sh
curl -L -O https://github.com/owls-on-wires/involve/releases/latest/download/involve-1.26.0-aarch64-apple-darwin
curl -L -O https://github.com/owls-on-wires/involve/releases/latest/download/involve-1.26.0-docs.tar.gz
chmod +x involve-1.26.0-aarch64-apple-darwin && mv involve-1.26.0-aarch64-apple-darwin involve
tar -xzf involve-1.26.0-docs.tar.gz
./involve version
```

**Windows** (PowerShell)

```powershell
curl.exe -L -O https://github.com/owls-on-wires/involve/releases/latest/download/involve-1.26.0-x86_64-pc-windows-msvc.exe
curl.exe -L -O https://github.com/owls-on-wires/involve/releases/latest/download/involve-1.26.0-docs.tar.gz
Move-Item involve-1.26.0-x86_64-pc-windows-msvc.exe involve.exe
tar -xzf involve-1.26.0-docs.tar.gz
.\involve.exe version
```

`SHA256SUMS` on the release page covers every file. The x86-64 binaries need a CPU from 2013 or later (AVX2 and FMA); on an older one the binary says so, and *Build from source* below gives the build for it. The macOS and Windows binaries are built on request, so a release may carry the two Linux binaries alone.

## The Flow

```mermaid
flowchart LR
    subgraph parts["1. Your parts"]
        direction TB
        a["drum.stl"]
        b["lever.stl"]
        c["pawl.stl"]
    end
    subgraph scene["2. A scene file"]
        s["each part on its joint,<br/>the cords strung between them,<br/>a motor, a spring, a stop<br/><br/>written by you, or by an agent"]
    end
    subgraph run["3. One command"]
        r["involve run scene.iscene"]
    end
    subgraph out["4. What the design does"]
        direction TB
        o1["3-D playback in your browser"]
        o2["cord tensions and events"]
        o3["plots and CSV"]
    end
    a --> s
    b --> s
    c --> s
    s --> r
    r --> o1
    r --> o2
    r --> o3
```

**Your parts** come out of any CAD program as STL files. Involve reads each part's mesh and can fit its guides (faces, bores, cylinders, edges, holes, helices) from the mesh itself, so nothing is measured off a screen and typed in.

**The scene file** is plain JSON: a list of bodies, each on its joint, and the cords, springs, gears, contacts, motors and stops between them. You can write it by hand with the tutorial, or hand the job to an agent. Involve prints its own schema and every bound a value is held to, and refuses a bad scene by naming the field, so an agent can assemble a scene from your parts and know when it got one right.

**The run** is one command. The result opens in your browser: the parts moving in 3-D, each cord coloured by its tension, every event on a timeline (a stop reached, a cord gone slack, a cord rubbing a wall, a motor that cannot hold the load), and any quantity plotted over the run or exported as CSV. Before the run, a design check judges the scene as a designer would: a cord too close to a part, a bend tighter than the cable allows, a drum wound past its capacity, a screw that locks itself.

## Quick start

The documentation's `docs/examples/` folder holds the scenes of the tutorial. The one used here is `3-capstan`: two cords, each over a fixed post between two weights. One post is rough enough to hold its cord and the other is too smooth. Run the commands from the folder that holds `docs/`.

Pack the scene and its meshes into one file:

```sh
./involve pack docs/examples/3-capstan -o capstan.iscene
```

Run it. This writes `capstan.isim`, one file holding the scene as it ran and everything the run produced:

```sh
./involve run capstan.iscene
```

Look at it. This opens your browser on the run. Press play: the cord on the rough post holds its weights still, and on the smooth post the heavier weight sinks as the cord slips round the post:

```sh
./involve view capstan.isim
```

Get a number out. This writes each cord segment's tension, frame by frame, as CSV:

```sh
./involve export capstan.isim --table tension -o capstan.csv
```

A run can also write its outputs loose into a folder, and any `.iscene` or `.isim` unpacks back to the files it holds:

```sh
./involve run docs/examples/3-capstan/scene.json --out capstan-run
./involve unpack capstan.isim -o capstan
```

From here, `docs/building-scenes.md` builds a scene step by step, `docs/viewer.md` is the viewer's manual, and `./involve help` lists every command. The full documentation starts at [docs/README.md](docs/README.md).

## Involve does not:

- model parts that bend, fluids or heat
- build geometry: the meshes come from your CAD program as STL
- run on a GPU
- phone home: the viewer serves your own files on your own machine, with no account, no network and no telemetry

## Build from source

With [rustup](https://rustup.rs) (the toolchain is pinned in `rust-toolchain.toml`) and Node.js for the web app:

```sh
tools/build-app.sh          # the web app, into ui/dist
cargo build --release       # target/release/involve, with the app compiled in
```

The release build targets x86-64-v3 (AVX2 and FMA). On an older x86-64 CPU, build for the v2 level instead:

```sh
RUSTFLAGS="-C target-cpu=x86-64-v2" cargo build --release
```

`cargo test --all` runs the fast tests in a minute or two. `CONTRIBUTING.md` has the rest: the full tier, the lints, the budgets, the fuzz targets and the rules every change keeps.

## Reporting a bug

A panic, a wrong answer or a run that stops where it should not is a bug. Open an issue with the command, its output and the scene (`involve pack` makes it one file). `CONTRIBUTING.md` says what a report needs.

## License

Involve is released under the Apache License 2.0 (`LICENSE`, `NOTICE`).

Created by Chandler Freeman <chandler@mnty.sh> (https://github.com/owls-on-wires).
