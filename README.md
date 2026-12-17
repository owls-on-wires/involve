# Involve

**A mechanism simulator for makers.**

Involve takes a mechanism described in a scene file, rigid bodies on slides, hinges and lead screws, cords routed over pulleys, through holes and onto drums, springs, gears, latches, cams and stops, with friction and motors, and runs it. It tells you what the design does: where the parts go, what each cord carries, when a part jams or a cord rubs through a wall, and whether a motor can hold the load. One static binary runs the scene, checks it, writes the results and shows them in your browser.

The viewer below is showing a run of a cord-driven telescoping mechanism of 96 bodies. The component list on the left lists every body with its joint, the drum's cord is drawn wound in red along its helix, and the plot along the bottom traces the drum's joint reaction moment over the run, with the events marked on the track.

![The Involve viewer on a telescoping mechanism: the component list, the 3-D view with the wound cord, and the reaction-moment plot](.github/involve-demo.png)

More formally, Involve is a rigid-body simulator with an implicit solver (backward Euler, a semi-smooth Newton step) whose cords, friction, stops and contacts enter the step as complementarity rows, so a cord goes slack, a stop catches and a contact sticks or slips inside one solve, with no penalty springs to tune.

- Reads a JSON scene file (bodies, joints, cords, springs, couplings, pins, contacts, laws, force laws, motors and stops) and the STL meshes it names, and checks every value against its documented bound before anything is built from it
- Runs the scene with a fixed implicit step, halving it where a step does not converge, and writes four files: the bodies' poses and the cords' tensions frame by frame, the solver's state, the events and a summary
- Judges a scene as a design before running it: a cord too close to a part, a bend tighter than the cable allows, a drum wound past its capacity, a self-locking screw, a spring beyond its travel
- Fits a part's guides (faces, cylinders, bores, edges, holes, helices) from its own STL, so nothing is read off a viewer and typed in
- Shows a run in the browser: the parts in 3-D, the cords coloured by tension, the events on a timeline, any quantity plotted and exported as CSV
- Packs a scene and its meshes into one `.iscene` file and a run into one `.isim`, both plain zip archives
- Is one statically linked binary with no runtime dependencies; the same scene gives the same bytes on every run
- Is held to known answers: each capability enters with ladder cases whose results are derived by hand before the solver is touched, and every number in the documentation comes from the code through a test

Full documentation: [docs/README.md](docs/README.md).

## Download

[![Linux x86-64](https://img.shields.io/badge/Linux-x86__64-2ea44f?style=for-the-badge&logo=linux&logoColor=white)](https://github.com/owls-on-wires/involve/releases/latest)
[![Linux arm64](https://img.shields.io/badge/Linux-arm64-2ea44f?style=for-the-badge&logo=linux&logoColor=white)](https://github.com/owls-on-wires/involve/releases/latest)
[![macOS](https://img.shields.io/badge/macOS-Apple_silicon-2ea44f?style=for-the-badge&logo=apple&logoColor=white)](https://github.com/owls-on-wires/involve/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-x86__64-2ea44f?style=for-the-badge&logoColor=white)](https://github.com/owls-on-wires/involve/releases/latest)

Each release carries the binary for each platform, the examples (`involve-<version>-examples.tar.gz`, eight small scenes and the ladder cases, each with its run beside it), the documentation (`involve-<version>-docs.tar.gz`, the folder `docs/`) and `SHA256SUMS` over all of them. The two Linux binaries are static and run on any distribution. The x86-64 binaries need a CPU with AVX2 and FMA (2013 or later); on an older one the binary says so and exits 69, and *Build from source* below gives the build for it.

**Linux** (x86-64; for arm64 use `aarch64-unknown-linux-gnu`)

```sh
curl -L -O https://github.com/owls-on-wires/involve/releases/latest/download/involve-1.26.0-x86_64-unknown-linux-gnu
curl -L -O https://github.com/owls-on-wires/involve/releases/latest/download/involve-1.26.0-docs.tar.gz
curl -L -O https://github.com/owls-on-wires/involve/releases/latest/download/SHA256SUMS
sha256sum --check --ignore-missing SHA256SUMS
chmod +x involve-1.26.0-x86_64-unknown-linux-gnu && mv involve-1.26.0-x86_64-unknown-linux-gnu involve
tar -xzf involve-1.26.0-docs.tar.gz
./involve version
```

**macOS** (Apple silicon)

```sh
curl -L -O https://github.com/owls-on-wires/involve/releases/latest/download/involve-1.26.0-aarch64-apple-darwin
curl -L -O https://github.com/owls-on-wires/involve/releases/latest/download/involve-1.26.0-docs.tar.gz
curl -L -O https://github.com/owls-on-wires/involve/releases/latest/download/SHA256SUMS
shasum -a 256 --check --ignore-missing SHA256SUMS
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

`involve version` prints the version, the commit it was built from, the target and the GPU line (`gpu: none (static build, no probe)`: the solver runs on the CPU). The macOS and Windows binaries are built on request, so a release may carry the two Linux binaries alone; the Linux ones are on every release.

## Quick start

The documentation's `docs/examples/` folder holds the scenes its tutorial builds, each a folder with a `scene.json` and the meshes it names. The steps below take `docs/examples/3-capstan/`: two cords, each over a fixed round post between two weights, one post rough enough to hold its cord and one too smooth. Run them from the folder that holds `docs/`.

Pack the scene and its meshes into one file. The pack reads the scene, checks it, prints the start checks and the design check's findings on stderr and writes `capstan.iscene`:

```sh
./involve pack docs/examples/3-capstan -o capstan.iscene
```

Run it. The run takes a fraction of a second and writes `capstan.isim` beside the scene, one file holding the scene as it ran and the run's four outputs:

```sh
./involve run capstan.iscene
```

Look at it. This serves the run on your computer's loopback address and opens your browser on it (it prints the address first; over SSH forward the port, or pass `--no-browser` and open the address yourself). Press play, or drag the track: the cord on the rough post holds its weights still, and on the smooth post the heavier weight sinks as the cord slips round the post. Click a body to read its joint, and the menu beside the speed plots any quantity over the run. `docs/viewer.md` is the viewer's manual.

```sh
./involve view capstan.isim
```

The examples archive of a release carries each scene's run beside it. A run opens in the viewer without running anything: `./involve view examples/capstan.isim`.

Get a number out of it. This writes one table of the run as CSV, a row a frame, here each cord segment's tension; `docs/outputs.md` says what every table holds:

```sh
./involve export capstan.isim --table tension -o capstan.csv
```

While you write a scene, its folder is its authoring form. `check` judges a scene without running it, `run --out DIR` writes the four output files loose into a new folder, and `unpack` writes every member of an `.iscene` or an `.isim` back out, byte for byte:

```sh
./involve check docs/examples/3-capstan/scene.json
./involve run docs/examples/3-capstan/scene.json --out capstan-run
./involve unpack capstan.isim -o capstan
```

`involve run` writes into `x.isim` beside an `x.iscene`, and for a loose scene into one `.isim` in the scene file's folder, named as `involve pack` names the scene (`wheel/scene.json` writes `wheel/wheel.isim`, so `./involve run wheel/scene.json # -> wheel/wheel.isim`), and a second run of a loose scene is refused, exit 74, and writes nothing until the file is moved or `--force` is given.

From here: `./involve help` lists the commands and `./involve help run` says what every flag does, with its default and why. `docs/building-scenes.md` builds scenes step by step, `docs/scene-format.md` is the format field by field, and `./involve limits` prints every bound a scene is held to.

## The commands

| Command | What it does |
|---|---|
| `run` | run a scene and write its outputs (an `.isim`, or a folder) |
| `check` | judge a scene without running it: the start checks, then the design check |
| `guides` | fit a mesh's faces, cylinders, bores and edges as `guides[]` entries |
| `view` | open a run or a scene in the browser (serves one file) |
| `serve` | serve every run and scene under folders to the browser |
| `pack` | pack a scene and its meshes into one `.iscene` (or a run into an `.isim`) |
| `unpack` | unpack an `.iscene` or `.isim` into a folder |
| `export` | write a table of a run as CSV |
| `version` | the version, commit, target and GPU line (`--json` for a document) |
| `limits` | the binary's constants: bounds, defaults, caps (`--json`) |
| `schema` | the scene format as a JSON Schema, for an editor or a validator |

Every reader refuses bad input by name, never panics: a scene value out of its range, an unknown field, a damaged mesh or archive is named with the file and the field, and the command exits 65. `involve --help` lists the exit statuses. A panic is a bug in Involve: the binary says so with its version and commit and exits 70.

## How it works

A scene is a set of rigid bodies, each on a joint (fixed, a slide, a hinge, a screw, a joint of several coordinates) that gives it its coordinates, with cords, springs, couplings, pins, contacts, stops and laws acting between them. A cord is a route through nodes on the bodies (a hole, a wrap round a cylinder, a drum, a runner); its segments are straight lines or arcs the bodies' poses lay out, its tension comes from its stretch, and a slack segment carries nothing.

Each step solves the bodies' coordinates at the end of the step implicitly: the equations of motion with every cord, spring and drive at the new pose, and a row for each thing that can switch, a stop that closes, a contact that sticks or slips, a cord that goes slack, a cam follower that lifts off. The rows are complementarity conditions, solved by a semi-smooth Newton iteration with a line search; a step that does not converge is halved until it does or the run stops naming the row that failed. Where the rigid step has no answer (a seated part held by friction on every side), a regularized friction fallback carries the step and says so in the summary. The step damps, as backward Euler does; the summary's energy balance says how much, and halving the step shows whether it mattered.

Monitors watch the run: a cord through a part, a cord over its strength, a joint past its stop, a spring beyond its travel, a drum unwound. Each becomes an event with its time and values. Before a run, the start checks lay the routes and refuse a route through a part or a guide off its mesh, and the design check judges the scene at rest and along its stroke as a designer would.

The solver is held to known answers rather than to another program: each capability entered with cases whose results are derived by hand (a static equilibrium, a closed-form period, an energy balance) and that run at the step and its halves to show the method's order, and every documented number is read from the code by a test. `docs/model.md` says what each part of a scene does when it runs, with the tests that prove each section.

## Build from source

With [rustup](https://rustup.rs) (the toolchain is pinned in `rust-toolchain.toml`) and Node.js for the web app:

```sh
tools/build-app.sh          # the web app: npm ci && npm run build in ui/, into ui/dist
cargo build --release       # target/release/involve, with the app compiled in
```

The release build targets x86-64-v3 (AVX2 and FMA). On an older x86-64 CPU build for the v2 level instead; it computes the same equations and, on a CPU with FMA, gives the same bytes:

```sh
RUSTFLAGS="-C target-cpu=x86-64-v2" cargo build --release
```

`cargo test --all` runs the fast tier in a minute or two with nothing but the repository. `CONTRIBUTING.md` has the full tier, the lints, the budgets, the fuzz targets and the rules every change keeps.

## Non-goals

Involve does not model parts as deformable bodies, fluids or heat; it does not build geometry (its meshes come from your CAD program as STL); it does not solve on a GPU; and its viewer serves your own files on your own machine with no account, no network fetch and no telemetry.

## Reporting a bug

A panic, a wrong answer or a run that stops where it should not is a bug. Open an issue with the command, its output and the scene (`involve pack` makes it one file); `CONTRIBUTING.md` says what a report needs.

## License

Involve is released under the Apache License 2.0 (`LICENSE`, `NOTICE`).

Created by Chandler Freeman <chandler@mnty.sh> (https://github.com/owls-on-wires).
