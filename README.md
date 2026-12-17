# Involve

Involve is a mechanism simulator for makers. You describe a mechanism -
rigid bodies on slides and hinges, cords routed over pulleys, through holes
and onto drums, friction, motors, stops - as a scene file; Involve runs it
and tells you what the design does: where the parts go, what each cord
carries, when something jams, rubs through a part or comes off its route.
It is one executable with no runtime dependencies, and it carries its own
web viewer.

Involve began as a port of a Python research engine (`involve-py`),
accepted when its results matched that engine's within stated
tolerances; 1.3.0 changed its answers on purpose (six solver faults
fixed) and its own outputs replaced the Python engine's as the frozen
standard. Since 1.4.0 it is its own reference: its answers are held to closed forms and
derivations (`CONTRIBUTING.md`, "Adding a capability") and to its own
earlier output, and the Python engine is history.

## Quick start

You need the binary for your platform and the examples, both from the
release page (`involve-v1.26.0`):

| File | What |
|---|---|
| `involve-1.26.0-x86_64-unknown-linux-gnu` | Linux, x86-64 (static: any distribution) |
| `involve-1.26.0-aarch64-unknown-linux-gnu` | Linux, arm64 (static) |
| `involve-1.26.0-aarch64-apple-darwin` | macOS, Apple silicon |
| `involve-1.26.0-x86_64-pc-windows-msvc.exe` | Windows, x86-64 |
| `involve-1.26.0-examples.tar.gz` | eight small example scenes and the ladder cases, each with its run |
| `involve-1.26.0-docs.tar.gz` | the documentation, the folder `docs/` |
| `SHA256SUMS` | the checksums of all of the above |

The two Linux binaries are on every release; the macOS and Windows ones
are built when asked for (the owner runs CI's `targets=extra` on the
tag, which adds them and their checksums to the release), so a release
may carry the Linux two alone.

The steps below are for Linux x86-64; on another platform use its file's
name (on Windows, run `involve.exe` in PowerShell or a terminal: `tar`
ships with Windows 10 and later).

**1. Check the download and make it runnable.** In the folder you
downloaded the files into:

```
sha256sum --check --ignore-missing SHA256SUMS
chmod +x involve-1.26.0-x86_64-unknown-linux-gnu
mv involve-1.26.0-x86_64-unknown-linux-gnu involve
./involve version
```

`sha256sum` prints `OK` for each file you have (on macOS: `shasum -a 256
--check --ignore-missing SHA256SUMS`). `involve version` prints
four lines: `involve 1.26.0`, the commit it was built from, the target, and
`gpu: none (static build, no probe)` (the solver runs on the CPU). On an
x86-64 CPU older than about 2013 (no AVX2 and FMA) it says so instead and
exits 69: see *Build from source*.

**2. Unpack the documentation.**

```
tar -xzf involve-1.26.0-docs.tar.gz
```

This makes the folder `docs/`, the documentation (start with
`docs/README.md`). Its `docs/examples/` holds the scenes the tutorial
(`docs/building-scenes.md`) builds, each a folder holding a scene's
assets: its `scene.json` and the meshes it names. That folder is what you
collect for a mechanism of your own. The steps below take
`docs/examples/3-capstan/`: two cords, each over a fixed round post
between two weights, one post rough enough to hold its cord and one too
smooth. Run them from the folder that holds `docs/`.

**3. Pack it.**

```
./involve pack docs/examples/3-capstan -o capstan.iscene
```

`involve pack` reads the scene and every mesh it names (this one has
none), checks it and reports on stderr - the start checks (a route laid
through a part, a guide off its mesh), then the design check's findings
(below, *The design check*), the lines `involve check` prints - and
writes `capstan.iscene`, one file holding the scene and its meshes:

```
docs/examples/3-capstan/scene.json: the start checks pass (path_invalid, guides_on_mesh)
design check: 0 refuse, 0 warn, 0 noted (17 poses) - not enforced: the scene does not set design_check (involve run --design, or check --design, enforces it)
  note: stroke: rest and 16 poses over 0 - 0.3 s; drives: none (every joint held at rest)
capstan.iscene: .iscene of "3-capstan", 2 members (0 meshes), 771 bytes
```

A start-check event refuses the pack (exit 2, no file written); the
design check's findings refuse it only when the check is enforced
(`--design`, or the scene's `"design_check": true`). The `.iscene` is the
scene to keep, to send, and to report a fault with.

**4. Run it.**

```
./involve run capstan.iscene
```

The run takes a fraction of a second and prints two lines, the first
saying the design check was not asked for:

```
design check not enforced: the scene does not set design_check (involve run --design, or check --design, runs it)
31 frames, 0 events, 3000 steps (0 halved, 6000 Newton iterations, 0 least-norm directions), 0.06 s -> capstan.isim
```

It wrote `capstan.isim` beside the `.iscene` (exit status 0): one file
holding the scene as it ran and the run's four outputs (*What a run
does*, below). A second run is refused (exit 74, nothing written) until
that file is moved or `--force` is given.

**5. Look at it.**

```
./involve view capstan.isim
```

This serves that one file on your computer's loopback address and opens
your browser on it. It prints the address first, for example
`Involve UI: http://127.0.0.1:41537/?run=0%2Fcapstan.isim  (roots:
capstan.isim)`; if no browser opens (a server, a container, an
SSH session), it says so and you open that address yourself - with
`--no-browser` it does not try. Over SSH, forward the port first (`ssh -L
41537:127.0.0.1:41537 host`, with the port it printed, or choose one with
`--port 8790`; a port something else holds is refused by name, exit 74:
pick another). With no browser at all, `curl
http://127.0.0.1:41537/api/runs` (the port it printed) shows what is
being served: the run's name, bodies, cables, frames and events.

In the browser the page is laid out as a code editor is. A header
along the top names Involve and its version; down the left edge an
activity bar holds four icons (Files, Components, View, Settings), each
showing its view in a column beside the bar, one at a time (press the
shown one again to close the column). The 3-D view fills the rest: the
two posts at the top and each cord running over its post down to its two
weights (the bodies LoadA and TailA, LoadB and TailB, drawn as small
markers: this example has no meshes), each cord in one colour, its
largest tension that frame, the axes at the view's top right and the
run's card (its name, bodies, cables and peak tension) at its bottom
right. With one file served the column opens on Components: the bodies
(Rough and Smooth fixed, the four weights slides), the cords (`holds`,
peak 1.96 N; `slips`, peak 1.59 N) and the springs (none here). Files
shows the run, marked `isim`, with its 31 frames (served a folder,
`involve view DIR`, the page opens on Files, with every run, scene and
container in it as a tree). View holds the camera, a ruler, the section,
the display (with the tension scale) and the events (none here). Along
the bottom, right of the column, the player: press play (the speed menu
starts at 1/100x, a hundredth of real time) or drag the track through the
0.3 s. The cord on the rough post holds, its weights still; on the smooth
post the heavier weight sinks as the cord slips round the post, by 83 mm
in the 0.3 s: click LoadB to read it (its travel is along its slide's
axis, which points down: sinking reads as positive). Drag to
turn the view, right-drag to move it sideways (or, with the view
focused, Shift and an arrow key), scroll to zoom toward the place under
the pointer: point at a part and scroll to close in on it. Over a part,
a pan and the wheel take their depth from it: a drag keeps the point it
grabbed under the pointer, and the wheel closes on the part under the
pointer by its step, past the zoom's inner bound too, where the point the
view looks at is carried ahead; a middle-drag over a part still zooms
straight ahead, at the rate of the part's depth (over empty space they
go by the point the view looks at, as before). The view turns about the model's centre, wherever a pan has
moved it.
Double-click a part or a cord to turn the view about that point instead
(a ring marks it while the view turns); Reset view, or a double-click
on empty space, turns it about the model's centre again.
Settings, View, Mouse offers two sets of bindings, Involve's (the
default) and Fusion 360's:

- Involve: a drag orbits; with Shift, Ctrl or Cmd held a drag pans; a
  right-drag pans; with Shift, Ctrl or Cmd held a right-drag orbits; a
  middle-drag zooms straight ahead, toward the point the view looks at
  (not the pivot), whatever key is held; the wheel zooms toward the
  pointer; a double-click on a body or a cord fixes the point the view
  turns about there; a double-click on empty space, or Reset view,
  returns it to the model's centre.
- Fusion 360: a middle-drag pans; Shift and a middle-drag orbits (so
  does Ctrl or Cmd and a middle-drag); a left-drag does not move the
  view, with or without Shift, Ctrl or Cmd (a click chooses a body); nor
  does a right-drag; the wheel zooms toward the pointer; a double-click
  on a body or a cord fixes the point the view turns about there; a
  double-click on empty space, or Reset view, returns it to the model's
  centre.
- On a touch screen, in either: one finger orbits; two fingers pinch to
  zoom and move together to pan; a double tap fixes the point the view
  turns about, as a double-click does.

Click a body (or its name) to read its joint; the menu beside the speed
plots one quantity over the run. Press Ctrl-C in the terminal to stop the server.

**6. A number out of it.**

```
./involve export capstan.isim --table tension -o capstan.csv
```

`involve export` writes one table of a run as CSV, a row a frame, which
any spreadsheet opens: here each cord segment's tension, its columns
named `holds:0`, `holds:1`, `slips:0`, `slips:1` (a cord's segments in
order). `--columns` and `--frames` narrow it (`--table q --columns LoadB
--frames 30` is the sinking weight's travel at the last frame), `-o -`
writes to the terminal, and a table name the run does not have is
refused with the run's tables listed;
[`docs/outputs.md`](docs/outputs.md) says what each holds.

**7. The loose folder.** While you write a scene, its folder is its
authoring form: check it, run it and unpack a packed file back into one.

```
./involve check docs/examples/3-capstan/scene.json
./involve run docs/examples/3-capstan/scene.json --out capstan-run
./involve unpack capstan.isim -o capstan
```

`involve check` judges a scene without running it: the start checks,
then the design check's table. `involve run --out DIR` writes the four
files loose into a new folder, and beside them `DIR/3-capstan.isim`, the
same run in one file (`--no-pack` leaves it out).
`involve unpack` writes every member of an `.iscene` or an `.isim` into
a new folder, byte for byte: the `scene.json` to edit, its meshes, and
from an `.isim` the run's four files.
[`docs/scene-format.md`](docs/scene-format.md) is the scene format,
field by field; `docs/building-scenes.md` builds scenes step by step.

**8. Next.**

- The release's examples (below, *The examples*): small scenes, each
  with its run beside it, and the ladder cases.
- `./involve help` lists the commands; `./involve help run` (or `./involve
  run --help`) says what every flag does, its default and why.
- `./involve limits` (or `--json`) prints every bound a scene is held to
  and the binary's other constants, before you write a scene
  ([`docs/limits.md`](docs/limits.md) says what each is).

## The examples

`involve-1.26.0-examples.tar.gz` holds Involve's own example scenes, each
packed with its run beside it:

```
tar -xzf involve-1.26.0-examples.tar.gz
```

This makes a folder `examples/` with eight scenes (`capstan.iscene`,
`hang.iscene`, `drum.iscene`, `stop.iscene`, `faults.iscene`,
`twisted-string.iscene`, `sheath.iscene`, `shapes.iscene`), each with
its run beside it (`capstan.isim`, ...), a folder `examples/ladders/`
holding Involve's ladder cases (the mechanisms with known answers its
tests hold the solver to), each a scene with its run beside it, and a
README saying what each is. An `.iscene` is one file holding a scene and its meshes; an `.isim`
is one file holding a scene and its run. A run opens in the viewer
without running anything: `./involve view examples/capstan.isim` shows
the run shipped beside the scene. (From Involve 1.6.0.)

To run one again:

```
cd examples
../involve run capstan.iscene --force
cd ..
```

The examples ship with the run already there, so the run needs
`--force` to replace it (without it the run is refused, exit 74, and
writes nothing; `--out DIR` writes elsewhere instead). Run as here, from
inside `examples/`, what it writes is the run that shipped, the same
bytes but for its timing (summary.md's wall time and route-check CPU)
and, from another version of Involve, the version it names. A run
records the scene's path as it was given, so `./involve run
examples/capstan.iscene --force` from the folder above writes the same
frames and events but names the scene `examples/capstan.iscene` (in
summary.md and the npz metas) where the shipped run names
`capstan.iscene`.

- `./involve view examples/faults.isim` (its run ships beside it):
  a scene made to set off every monitor, so the View's Events section
  and the track have six events (a joint past its stop, a cord through a
  wall, a cord over its strength twice, a fold, an unwrap). Choosing one
  goes to its frame and marks its place in 3-D; at the home view those
  places are specks, so press "Frame" on the line under the view (or F)
  to bring the chosen one into view. The cord
  through the wall runs deep inside it: `summary.md` gives its depth
  as `deepest inf mm` and the viewer as "over 4 cord radii (deep inside
  the part)", more than the check measures
  ([`docs/outputs.md`](docs/outputs.md), `events.csv`).
- `./involve check examples/stop.iscene`: judges a scene without running
  it - the start checks, then the design check's table. Its one WARN
  (body B's density) is meant: the example carries it to show the table.
- `./involve unpack examples/hang.iscene -o hang/` gives the scene as a
  `scene.json` (and `involve.json`, the container's own small manifest,
  which `involve pack` writes again: leave it or delete it). `hang` has
  no meshes; unpack `stop.iscene` to see two small STL files under
  `meshes/`.

## What a run does

`involve run` reads the scene (a `scene.json` with its meshes beside it,
a folder holding one, an `.iscene` or an `.isim`) and checks it: a value
out of its range or a field it does not know is refused by name (exit 65;
*Input rules*). Then the start checks (a route laid through a part, a guide
face that is not on its part's mesh): a refusal is written with the events
that caused it, and the command exits 2; `--no-check` skips them. Then it
runs the scene and writes four files - into `x.isim` beside an `x.iscene`;
for a loose scene into one `.isim` in the scene file's folder, named as
`involve pack` names the scene (the file's name without `.json`, or its
folder's for a `scene.json`: `wheel/scene.json` writes `wheel/wheel.isim`);
or into `--out DIR` (or `--out y.isim`), which an `.isim` given as the scene
needs (into `DIR` the four files loose and `DIR/NAME.isim` beside them,
the same run in one file, unless `--no-pack`):

- `trajectory.npz` - every body's pose and every cord's points and
  tensions at each output frame (NumPy's npz, format version 1);
- `tendon.npz` - the solver's own state per frame: each degree of
  freedom's position, velocity and drive, each segment's tension, length
  and rest length, each node's wrap angle and slide, each stop's gap and
  force, the energy record, and in a run with a spring
  (`tendons.springs[]`) each spring's force and length;
- `events.csv` and `summary.md` - what the monitors saw (a route through a
  body, a cord unwrapping or folding, a cord over its strength, a joint
  past its stop, a spring beyond its travel), with times and values.

The step (`tendons.settings.step`, 1e-4 s unless the scene sets it) is
implicit, and it damps: a bounce or a swing loses some energy every step,
more the larger the step. `summary.md`'s energy line shows how much as
its `balance`, against `in`, what went in. A balance that is a sizeable
share of `in` is the step's damping (or a stop that caught a moving
body); halve the step and run again, and if the balance halves with it,
the smaller step is the truer run (`docs/outputs.md`, *Reading the
balance*).

`docs/outputs.md` describes each file. Each is written as `NAME.part`,
flushed to the disk and renamed when whole, so a crash, a kill or a full
disk never leaves half a file under its name. The output folder must be
new or empty (an `.isim` must not exist: a second run of a loose scene is
refused, exit 74, and writes nothing); `--force` replaces only the files
`involve run` writes there, and removes a `.part` a run that did not finish
left (it names each).

While a run steps, a terminal shows one line of progress (simulated time,
steps, Newton iterations, steps a second, the time left; `-q` hides it,
`--progress` draws it on any stderr). Ctrl-C (or SIGTERM) finishes the
step in progress, writes every file with `summary.md` marked `stopped:
interrupted at t = ...`, and exits 1; a second Ctrl-C stops at once (130),
leaving the file being written as `.part`. `--max-steps N` and
`--max-wall SECONDS` stop a run the same way, `summary.md` naming the cap.
A run keeps every frame in memory until it writes them: one of more frames
than `--max-frames` (default 10^8, at most 2^32 - 1: the viewer numbers
frames with 32 bits, and a count past 10^8 is nearly always a slip in the
duration or the output rate), or whose frames would take more than
`--max-memory` (default 4G), is refused before it starts with the numbers
and the flag that raises the cap; `--dry-run` prints the estimate and runs
nothing.

`involve run a.json b.json ... --out DIR --jobs N` runs several scenes side
by side. `involve check scene.json` runs the start checks and the design
check (below) and runs nothing.
`involve serve` lists every run and scene under its roots and shows them in
the browser: the bodies in 3-D, the cords coloured by tension, a timeline
with the events on it. It binds the loopback address only (it has no
authentication). Its requests, answers, connections and decimations are
bounded (`ui/PROTOCOL.md`, *Bounds*; `/api/status` shows them and the
load); `--decimate-jobs N` sets how many meshes are decimated at once
(default half the cores). Ctrl-C or SIGTERM stops it gracefully: the
requests received are answered (10 s at most), then exit 0; a second
signal stops it at once (130). A run the server cannot read is shown
as an error page in the app, with the server's reason. A folder linked
into a root (a symbolic link) is not listed: the server does not follow
links to folders, and reads only files that lie under a root once links
are resolved. Link the files themselves, or name the folder with another
`--root`.

## One file per scene, one per run

A scene and its meshes travel as one `.iscene`; a run as one `.isim` (the
scene it ran and its outputs, or the refusal and its events). Both are
plain zip archives - any unzip tool opens them - with a small
`involve.json` manifest first; the `involve-container` crate's docs
(`crates/container/src/lib.rs`) are the format's specification.

```
./involve pack scene.json -o arm.iscene --name arm  # a scene file, or a folder holding one, and its meshes; --name names the scene
./involve run arm.iscene                    # -> arm.isim beside it (or --out x.isim, or --out DIR: loose files and DIR/NAME.isim, NAME the packed scene's name, arm here)
./involve run wheel/scene.json              # -> wheel/wheel.isim: a loose scene's in its folder, named as pack names it
./involve view arm.isim                     # serves that one file and opens the browser on it
./involve export arm.isim -o arm.csv        # a table of the run as CSV (q, each joint's coordinate, unless --table)
./involve unpack arm.isim -o arm/           # every member back out, the same bytes
```

The outputs of a run from an `.iscene` are the loose run's outputs, byte
for byte, except where the scene's file is named (the summary's title and
`scene:` line, the trajectory's `scene` entry). `involve serve --root`
takes a container file as well as a folder, and lists the containers in a
folder beside the loose runs: a container appears as the folder it would
unpack to (`arm.isim` as `arm`, its scene as `arm/scene.json`).
`involve check` reads all three kinds of scene.

`vscode/` is a VS Code (and code-server) extension that opens `.isim` and
`.iscene` files in the viewer, through `involve serve` on that file
(`vscode/README.md`).

The x86-64 binaries need an x86-64-v3 CPU (AVX2 and FMA: Intel Haswell,
AMD Excavator, 2013 - 2015, or later). On an older one the binary says so
and stops (exit 69) with the command that builds Involve for it (below).

## Build from source

With [rustup](https://rustup.rs) (the toolchain is pinned in
`rust-toolchain.toml`) and Node.js for the web app:

```
tools/build-app.sh                       # npm ci && npm run build in ui/ -> ui/dist
cargo build --release                    # target/release/involve, the app compiled in
```

**On an x86-64 CPU without AVX2 and FMA** (older than Haswell or
Excavator), build for the x86-64-v2 level instead (Nehalem, 2008, and
later; `RUSTFLAGS` takes the place of `.cargo/config.toml`'s v3 flag):

```
RUSTFLAGS="-C target-cpu=x86-64-v2" cargo build --release
```

It computes the same equations: on a CPU with AVX2 and FMA its outputs
are the v3 binary's to the bit (all 58 golden runs, measured for 1.4.0),
each fused multiply-add of the geometry's small products a call into the
C library's `fma`, correctly rounded as the instruction is. It is a
little slower - measured on the development machine (CPU time, median of
three): r4's stroke 0.42 s either way, mk2's motor cycle 2.47 s (v2)
against 2.40 s (v3), about 3 % (until 1.4.0 the Newton step's LU was
OpenBLAS's fused kernels emulated, and v2 took twice as long). On a CPU
that really lacks AVX2 and FMA, glibc's maths functions (`sin`, `exp`,
...) take their non-FMA variants, which round some last bits differently:
two of the seven smoke runs there were then differ from the reference in
their last bits, within the tolerances every other platform is held to
(shown before 1.4.0 under qemu's Westmere model and with glibc's FMA
variants switched off).

A debug build without `ui/dist` builds anyway (with a cargo warning) and
serves a placeholder page; a release build refuses, naming
`tools/build-app.sh`. A distribution's cargo older than the pinned 1.93
cannot build it; without rustup on `PATH`, nixpkgs has rustup itself:
`nix-shell -p rustup --run 'cargo build --release'`; for the
format check, `nix-shell nix/dev.nix` (a rustfmt with the nightly options
`rustfmt.toml` uses: `CONTRIBUTING.md`, "Building and testing").

## Test

```
cargo +nightly-2025-12-04 fmt --all --check   # CI's nightly rustfmt (CONTRIBUTING.md)
cargo clippy --all-targets -- -D warnings
cargo test --all                         # the fast tier: a minute or two, no reference/ needed
cargo test --all --features reference    # the full tier: every test, reference/ required
cargo test --release -p involve --features budgets --test budgets   # the budgets (valgrind)
cd ui && npm test && npm run e2e         # the app's unit tests; the e2e suite (below)
```

The **fast tier** needs nothing but this repository: the unit tests, the
format fixtures, `tests/smoke/` (eight small runs and their outputs,
checked byte for byte, and judged by the tolerances as other platforms
are: `crates/involve/tests/platform.rs`), and the 58 golden runs
(`tests/golden/`, their scenes and meshes) against their digests
(`tests/golden_digests.json`, written by `regen-golden`: `tools/golden/`);
a test that needs the reference set prints SKIPPED, whether the set is
there or not. It also holds the published documents to the code
(`crates/involve/tests/docs.rs`): `docs/scene-format.md` is what
`tools/gen_format_docs.sh` writes from the scene crate's own tables, and
each example is its smoke scene packed by the binary and runs to the smoke
run's events; and every command's `--help` lists exactly the flags its
parser takes (`crates/cli/src/help.rs`). The **full tier** (`--features reference`, the test kit's
feature; a missing set is then a failure, never a skip) adds the
reference set (below):
the start checks' refusals, the viewer's 150 frozen responses, and the physics
assertions - `crates/involve/tests/level_t.rs` (30 tests: hangs, capstans,
tackles, drums, stops, the energy balance, the step's effect, and a
three-section telescoping cascade from a real design)
and `level_5.rs` (42 tests: a six-section telescoping lightsaber blade
driven by its own motor and firmware - the cascade, windings, statics,
timing, home, the lock under a tip push, three cycles without drift, a
friction sweep and three orientations), each assertion with the tolerance
and derivation it was first written with.

`ui/e2e/` is the end-to-end suite (`@playwright/test`): the binary's
`involve serve` over the reference set's viewer runs, every server answer
checked against the files themselves, and the app driven in headless
Chromium (`CHROMIUM_PATH` names the browser; `INVOLVE_BIN` the binary,
default `target/release/involve`).

**Fuzzing** (`fuzz/`, `fuzz/README.md`): eleven libFuzzer targets, one
per reader of a file or a request Involve takes from someone else (scene
JSON, a scene mutated field by field, STL, the viewer's meshes, IVM1,
`.iscene` / `.isim`, the manifest, npz with IVF1 frames, `events.csv`,
the viewer's API, its HTTP layer). `tools/fuzz.sh 600` runs each ten
minutes (a nightly toolchain and cargo-fuzz; the README says which);
CI runs each two minutes on its weekly schedule. The corpus,
`fuzz/corpus/<target>/`, is committed.

## Input rules

A scene is checked at load, before anything is built from it
(`involve_scene::validate`, every command that reads one: `run`,
`check`, `pack`, `serve`, `view`): every number finite (NaN, Infinity
and `1e999` refused), each quantity within a documented range (mass
1e-6 - 1e4 kg, inertia's diagonal 1e-15 - 1e4 kg m^2, a coordinate
within 1 km, a step 1e-7 - 1 s, a duration up to an hour, a cord's EA
1e-3 - 1e9 N, ...; the table `validate::LIMITS` holds each with its
reason), at least one body, names unique, every body a joint, load,
drive or node names present, no joint chain a cycle. `docs/scene-format.md`
lists every field with its type, its default, its bounds and what it is,
and every rule. Every reference
scene passes them. A mesh must be an STL with at least one facet, every
coordinate finite and within 1e6 of its origin and at most 1e7 facets.
A refusal exits 65 and names the file and the field:

```
$ involve check s.json
involve check: s.json: bodies[1](B).mass: expected a mass >= 1e-6 and <= 10000 kg; found -1.0; adjust: raise it to 1e-6 kg or more (the value with its sign flipped, 1, is inside)
```

The viewer refuses a damaged `events.csv` by row and an npz whose header
claims more than it holds by shape (422, naming the file).

## The reference set

`reference/` (git-ignored, about 2.85 GB) holds the oracle dumps the
tests read, the viewer's runs and frozen responses, and mk2's design
figures beside its scenes; its manifest,
`tests/reference_manifest.json`, is committed (every file's size and
sha256, the provenance of each set). `tools/check_reference.sh` checks a
folder against it; `INVOLVE_REFERENCE` points the tests at another place.
`tools/pack_reference.sh` packs it into one `.tar.zst` with the
manifest, named by the manifest's digest, with its `.sha256`; an archive
over GitHub's 2 GiB asset limit is split into numbered parts (`.part00`,
`.part01`, ...), which joined in order are the archive (the set as it
was at 1.5.0 packed to 550,878,841 bytes, one file). The asset reaches a
release by hand: CI has no copy of the set, so the owner runs
`tools/pack_reference.sh` and uploads every file it wrote to the release
whose manifest it packs; from then on CI's publish job attaches the
newest release's reference assets to each new release. CI's scheduled
job takes them from the newest release that has them
(`tools/fetch_reference.sh`, which fails saying so when none has), and
`tools/check_reference.sh --from` joins the parts, checks the archive's
sha256 and unpacks `reference/` before it checks the set against the
committed manifest. The full tier (`--features reference`) fails, rather
than skips, when the set is missing.

**Budgets** (`tests/budgets.toml`, `crates/involve/tests/budgets.rs`):
every budget is a count, none a wall time, and a count more than its
`fail_over` (5 %) over its baseline fails. `[instructions.*]` are
valgrind's callgrind counts of one `involve run` (r4's stroke with and
without the start checks, mk2's cycle to 2.6 s, a contact ladder case,
the cycle's mesh-heavy start, a cord chain) and of `involve guides` on
the reference set's largest mesh; `[heap.*]` and `[allocations.*]` are
DHAT's heap peak (bytes live at t-gmax) and blocks allocated over the
same commands; `[startup.*]` is `involve serve` started cold on the mk2
cycle's run, as two counts from the server's start to the first IVF1
frame chunk: callgrind's instructions and the bytes the server read (the
wall time it replaced is a row of `tests/runtimes.csv`, recorded and
never held). Each measured process runs staged: an empty environment,
from a folder of one length under `/tmp` holding a copy of the binary.
They need the release profile and valgrind (the scenes are the golden
ones); CI runs them with the full tier. The file holds two more kinds
that other tests read: `[steps.*]`, the invariant tester's solver steps
(`crates/involve/tests/invariants.rs`, the full tier), and `[scale.*]`,
the scale ladder's instructions and heap at each family's largest size
(`crates/involve/tests/scale.rs`, `--features budgets`). The file's
parser runs in the fast tier too (`crates/involve/tests/budgets_file.rs`):
a malformed line is refused by its number on every CI run, and that test
fails when this passage's kinds differ from the file's.

**Dependencies**: `cargo deny check` (`deny.toml`: licenses MIT,
Apache-2.0, BSD, ISC, Zlib, Unicode; RustSec advisories; duplicate
versions warned; crates.io only) and `cargo audit` (`.cargo/audit.toml`)
are clean, in CI on every push. `STABILITY.md` lists each way Involve
could crash, the tests and fuzz targets that cover it, and what is not
covered.

## Layout

```
crates/scene        the scene format (JSON versions 1-3), STL, guides
crates/geom         poses, cord geometry on wraps and drums, the mesh BVH and its queries
crates/tendon       the model and the implicit step (backward Euler, semi-smooth Newton)
crates/monitors     the start checks, the route and load monitors
crates/design       the design check: findings at rest and along the stroke
crates/output       tendon.npz, trajectory.npz, events.csv, summary.md
crates/viewer       the HTTP server, the frame and mesh protocols, decimation, the app
crates/container    the .iscene and .isim files: their format, pack and unpack
crates/cli          run, check, serve, view, pack, unpack, version
crates/involve      the `involve` binary and its integration tests
crates/testkit      where the reference set is, for every test
vscode/             the VS Code extension (TypeScript; vscode/README.md)
ui/                 the web app (TypeScript, Vite, three.js; ui/README.md, ui/PROTOCOL.md)
tests/smoke/        the fast tier's runs
tests/design/       the design check's fixtures, a pair for each class
tests/format/       a scene holding every field of the format (the format reference's test)
examples/           eight small scenes, one .iscene each with its run, .isim (examples/README.md;
                    tools/run_examples.sh writes the runs), and ladders/: each case of
                    tests/ladders/ packed as a scene with its run (the same script writes both)
docs/               the documentation, shipped as its own asset; docs/README.md is its index
STABILITY.md        each crash class, what covers it, what does not
CONTRIBUTING.md     building and testing, the ground rules, the review checklist, adding a capability
tests/budgets.toml  the performance budgets and their baselines
tests/runtimes.csv  each rung's gate wall time and the commit it ran at
tools/              build-app.sh, release.sh, release_notes.sh, pack_examples.sh, run_examples.sh, pack_docs.sh,
                    gen_format_docs.sh, pack_reference.sh, check_reference.sh, fetch_reference.sh, platform-check.sh,
                    bench.py
nix/                the static Linux release toolchains
CHANGELOG.md        what each version changed
```

## Releases

`tools/release.sh [TAG]` builds the static Linux binaries (x86-64, arm64)
from a tag in a clean tree, reproducibly (two runs on one tag give the same
bytes), packs the examples (`tools/pack_examples.sh`:
`involve-<version>-examples.tar.gz`, unpacking to `examples/`) and the
documentation (`tools/pack_docs.sh`: `involve-<version>-docs.tar.gz`,
unpacking to `docs/`) and writes `SHA256SUMS` over them all. CI (`.github/workflows/ci.yml`) builds all four
targets - Linux x86-64 and arm64, macOS arm64, Windows x86-64 - on an
`involve-v*` tag and publishes them with the examples, their checksums and
the packed reference set; the release's notes are the version's own
`CHANGELOG.md` section, cut by `tools/release_notes.sh VERSION`, which
refuses a missing, empty or too long one by name (GitHub's limit is
125,000 characters; the fast tier runs it on the workspace's version).

**Platforms**: `tools/platform-check.sh BINARY [RUNNER]` checks
one platform's binary where it runs - `involve version`, a clean run (the
binary alone with a smoke scene in an empty folder and an empty
environment, then `--force` over its own files), and the smoke subset
judged by the tolerances in `crates/involve/tests/platform.rs` (to the
bit on x86-64 Linux). CI runs it on each built target's own machine (the
two Linux targets on a tag; macOS and Windows when asked for, see the
quick start); here the arm64 binary runs under qemu
(`tools/platform-check.sh involve-aarch64 qemu-aarch64`).
`PLATFORM_CHECK_FULL=1` adds the 38 reference runs.

## `involve version`

```
$ involve version
involve 1.26.0
commit 0123456789ab
target x86_64-unknown-linux-gnu
gpu: none (static build, no probe)
```

The last line is a GPU probe (wgpu): the adapter, or `none, CPU (why)`. It
never fails the command; the solver runs on the CPU regardless. The static
Linux release binaries have no probe (a static executable cannot load a
Vulkan loader) and say so. `involve version --json` prints the same as a
JSON document - `version`, `commit`, `target`, `features` (`gpu_probe`:
whether the probe is built in; `cpu`: the CPU features the binary
requires, which it checks before anything else) and `gpu` (`probe`:
`adapter`, `none` or `not built`, with the adapter's `name`, `backend`,
`device_type` and `driver`, or the `reason`, and the text's `line`).

## `involve limits`

```
$ involve limits            # text: a section a block, a constant a line
$ involve limits --json     # the same as one JSON document
```

Every number the binary holds a scene or a run to, for a person, an agent
or a scene builder to read instead of guessing: each bound of the scene
format (`scene_bounds`: the field it holds, its unit, its least and largest
value, whether the least is allowed, why), the formats' versions read and
written, `involve run`'s defaults and caps, the solver's tolerances, the
design check's thresholds, the viewer's server bounds and the exit
statuses. Each value is the constant the code enforces, named in its
`source`. `docs/limits.md` says what every key is; a key, once printed, is
never renamed or dropped.

## `involve guides`

```
$ involve guides post.stl                    # guides[] on stdout, the rest on stderr
$ involve guides post.stl --kinds cylinder   # one kind (or several, comma-separated)
$ involve guides post.stl --json             # one document for a program
```

A body's guides (the analytic patches its cords wrap, its stops name, its
contacts pair) fitted from its own STL, in the body's frame and in metres,
so nothing is read off a viewer and typed in. The mesh's facets are split
into patches - a `face`, a `cylinder` or a `bore`, an `edge` (a fillet, a
torus, or a sharp edge with `radius_minor` 0), an `aperture` for a round
hole in a face, a `rim` where a bore leaves a face, and a `helix` for a
drum's groove tube - and each is judged by the start check's own rule,
`guides_on_mesh`, on the mesh it came from before it prints: one the rule
refuses is withheld and said so on stderr. stdout is a JSON array of
entries named `cylinder-1`, `face-2`, ..., ready to paste into a body's
`guides` and trim (each range comes from the facets present). stderr gives
the `mesh_deflection` to give the scene (inferred from the curved patches'
chordal sagitta, or `--deflection D`) and a line a patch with its facets
and its residual; where the whole mesh is one cylinder or one box, closed,
it also gives the body's `shape`. On the manual's post
(`docs/examples/8-mesh/post.stl`, 128 sides of radius 0.015 m):

```
mesh_deflection 4.517722160989757e-6 m (inferred: the largest curved patch's chordal sagitta)
cylinder-1: cylinder, 256 facets, residual 4.375e-10 m
face-2: face, 128 facets, residual 0.000e0 m
...
```

The inferred value is 0.015 (1 - cos(pi/128)), the post's own sagitta.
A guide that `involve check` finds off its mesh (`guide_off_mesh`) is
told the patch of its kind fitted nearest it ("the cylinder fitted there
has radius 0.015 about (0, 1, 0)"). Cones, spheres, freeform blends and a
groove's land are not fitted; stderr counts their facets. Exit statuses
as `involve check`'s: 0, 64 usage, 65 a mesh that is not valid, 74 a
file not read. `involve help guides` says every rule;
`docs/building-scenes.md`'s step 8 derives the post's guide with it.

## `involve schema`

```
$ involve schema > scene.schema.json
```

The scene format as a JSON Schema document, written from the same tables
as `docs/scene-format.md` (every field's type, default, requiredness and
the bounds `involve limits` prints); `docs/scene.schema.json` is its
output, and a test fails when the two differ. It refuses only what the
reader refuses, and every scene under `docs/examples/`, `examples/` and
the fixtures validates against it, so an editor completes and checks a
scene before a run (the VS Code extension under `vscode/` names it for
`scene.json` and `*.scene.json`). The rules between fields (a parent
chain, a pin's two points meeting) stay `involve check`'s.

## The design check

`involve check` judges the scene as a design, without solving it: the
routes are laid at rest and at 16 poses of the drives' stroke (plus each
angle table's extremes), and each finding is a level (`REFUSE` or
`WARN`), a class, a region (`cable/segment 2/Body`, `cable/node 1`,
`stop A.land|B.collar`, `body B/density`), the time, the reason with its
numbers and, where it can be named, the adjustment that clears it. The
classes:

| Class | What it judges |
|---|---|
| `cord_clearance` | each straight span against every part's mesh: REFUSE when the cord touches or enters a part (its centre line nearer than its radius), WARN within its radius + 0.1 mm |
| `bend_radius` | the radius each wrap, drum and via (where the scene gives its `edge` or `rim`) bends the cord round, against the cable's `min_bend_radius` (REFUSE below it) or 2 x its diameter when it declares none (WARN) |
| `wrap_angle` | a wrap's arc: REFUSE when the cord is off it, WARN under 5 deg or within 5 deg of a turn; since 1.22.0 WARN when the arc exceeds the turn the wrap's neighbours imply by more than `design.wrap_side_margin` (`involve limits`): the axis's sign sends the cord round the far side, crossing itself, and the fix is the sign |
| `via_angle` | a via's bend: REFUSE folded back (within 1 deg of 180, or reached from behind its `normal`), WARN within 5 deg of 180 or under 5 deg |
| `capstan` | mu x theta over ln 10^4 at a via or wrap (WARN) |
| `drum_capacity` | a drum paid out past its anchor, its winding off its grooved length, two windings over each other (REFUSE) |
| `stop` | past at rest, driven through, faces that do not meet where the gap closes (REFUSE); a gap that never closes (WARN); since 1.23.1, at the lay, a free body on two or more friction faces of a moving part, four or more coplanar contacts between two bodies and near-coplanar handover faces, where the step may not settle them (WARN; since 1.24.0 each says what the regularized fallback does there and names `strict`, and the coplanar and handover WARNs leave unwarned the sets the coplanar patch settles) |
| `spring` | a spring's length beyond its travel, `min_length` to `max_length`, at rest or along the stroke (REFUSE); since 1.20.0 the force laws too (`tendons.forces[]`: magnet, damper, bumper): a magnet that cannot hold at rest (WARN), a bumper laid compressed without `preload` (REFUSE), a damper no finding |
| `twist` | a twisted segment's stretch, its helix's length over its rest length, past its `max_stretch` at a pose (REFUSE, where it is stretched most); where it goes slack, a note |
| `coupling` | a rack whose slide is not across its pinion's hinge (REFUSE); a mesh of efficiency at or under one half driven from its `body_b` side alone, so self-locking (WARN) |
| `pin` | a pin or slot the drives leave open: its points apart by more than the gap a pin is drawn closed within at a pose of the stroke, an over-constrained table (REFUSE, at the first such pose) (1.23.1's WARN on a pin or slot laid open beside a law, which predicted a stop the step no longer makes, retired in 1.24.0) |
| `singular` | a closed loop at a dead point: its rows' least singular value under sqrt(eps_p / L), L the loop's span, at a pose (WARN, naming the loop's coordinate; a toggle at its straight pose) (1.23.1's WARN on a loop laid at a dead point with friction on it retired in 1.24.0: its dead point is settled rigidly) |
| `screw` | a screw whose thread self-locks (its lead angle at or under its friction angle) and that no drive of its own turns (WARN: a belt, a coupling or a law turning it is not counted); a driven one, a note with its raising efficiency |
| `law` | a law between two joints past at rest, or a face a drive pushes up at or past its jam angle (REFUSE); a follower that lifts off at the drive's rate, a spline that overshoots its rows, and since 1.23.1 a holding face past its jam angle with friction that a `body_a` no table or velocity prescribes (a load, a cord or a motor turning it) can reach with speed (WARN; since 1.24.0 it names `strict` and says the regularized fallback takes it) |
| `pin_load` | a joint's `pin` load at rest and along the stroke against `break_load` / `safety_factor` (REFUSE past it, WARN past `design.pin_load_share` of it) |
| `belt` | a closed cord's grip at rest against its motor's stall torque: REFUSE past the capstan limit, WARN past it over the cord's `safety_factor` |
| `free_body` | a free body of the tendon mode that nothing is on: no cord, spring, force law (since 1.23.1), stop, contact, pin or slot on it or on a body it carries (WARN; it says what it does not count and predicts no motion) |
| `plausible`, `units` | masses, densities, inertias, cords' stiffness and strength, friction, sizes and gravity outside documented ranges (WARN) |

`check` prints the table on stdout (`--json`: the findings as a JSON
document; the start checks' line goes to stderr then). The check is
*enforced* when the scene says `"design_check": true` or the command line
says `--design`: then a REFUSE refuses the start - `involve run` exits 2
before the solve, writing the findings into the output folder as the
start checks write theirs, and `involve check` exits 2 as well. A WARN
never refuses; an enforced run prints it and notes it in `summary.md`.
Not enforced, `involve run` does not run the check at all, and says so
on its first line (`design check not enforced: ...`; with `--no-check`,
`checks skipped (--no-check): ...`): a scene the check would refuse runs
unless the check is enforced. A top-level field the format does not have
is kept and not read, so a misspelled `"desgin_check": true` enforces
nothing; `check` and `run` print a note before anything else for such a
field within two edits of one the format has, or with its words in
another order (`check_design`), (`note: scene.json: unknown field
desgin_check: did you mean design_check? ...`) and go on as the scene is
written. A scene's
`acknowledged` entries (`{"region": pattern, "reason": ...}`) are shell
patterns on `class:region` (`cord_clearance:S_*/segment 0/Drum`): a
finding one matches is NOTED, shown with the reason, and never refuses.
`involve limits` prints each rule's thresholds (its `design` section),
with what each is.

## Exit statuses and bugs

`involve --help` lists the exit statuses: 0 done, 1 the run stopped (the
step failed, an interrupt, `--max-steps` or `--max-wall`; its frames up to
then written), 2 refused to start (the start checks, an enforced design
check's REFUSE, or more frames than `--max-frames` or `--max-memory`
allow), 64 the command line is wrong, 65 an input
was read and is not valid (a scene, a container, a mesh), 69 this CPU
cannot run this build (an x86-64 CPU without AVX2 and FMA: the message
names what it lacks and how to build for it), 70 a bug, 74 a
file could not be read or written (a full disk, a read-only folder, an
output folder that is not empty without `--force`, or a port not bound;
standard output that cannot be written turns a 0 into 74), 130 a second
interrupt stopped the run at once.
An argument that is not UTF-8 is a command-line error (64): paths and
flags are read as UTF-8. Every message names the file, the field or the
request.

### Reporting a bug

A panic is a bug in Involve, never a fault of the scene: the binary says
so on stderr with its version, commit, target, the command line and where
the panic was, and exits 70 (the viewer answers that request 500 and goes
on serving). Send that message to the maintainers with, if you can, the
scene (`involve pack` makes it one file).

## How this is developed

Involve is built in batches, each ending as one release. A batch is a
ladder of rungs, each with a line saying what passes; a new capability
starts with cases whose answers are derived by hand before the solver is
touched, and they fail first. Each rung is checked by someone who did not
build it, re-running the tests and re-deriving the numbers. Each
release's section of `CHANGELOG.md` says what changed and why, the
numbers, what moved and the known limits; its opening says where each
batch's full design record is (the older batches' are in the
repository's history). `CONTRIBUTING.md` holds the ground rules every
change keeps and the review checklist.

## License

Apache-2.0 (`LICENSE`, `NOTICE`).
