# Fuzzing Involve's readers

Every reader of a file or a request that Involve takes from someone else
is fuzzed, with libFuzzer through `cargo fuzz`, and refuses a bad input by
name rather than panicking.  This file is the register of those readers:
which target covers each, and what has no target.

A target fails on a panic, on an input that takes more than 10 s
(`-timeout=10`) and on a resident set over 2 GB (`-rss_limit_mb=2048`).  A
failure's input is saved under `fuzz/artifacts/<target>/`, minimised
(`cargo fuzz tmin`), fixed, and added as a regression test in the crate
it belongs to as well as here.

## The targets

Sixteen targets, one file each under `fuzz/fuzz_targets/`, their corpora
committed under `fuzz/corpus/<target>/`.

| Target | Reader | Input |
|---|---|---|
| `scene_json` | `Scene::parse`, `Scene::validate`, the writer read back | arbitrary text, seeded with every refusal the scene crate's tests pin and (since rung AN.4) scenes with no cord: the ladder's two `cordless_*` cases and a coupling case with its cables emptied (`refusals.rs`'s `a_cordless_scene_reads_and_is_in_the_corpus`); since rung AN.6 the format's version 19 too: each seed of versions 1 to 18 that `involve migrate` takes, migrated, beside the old seeds, which stay, since the readers of a run's scene still read the old versions through the legacy reader; since rung AN.9 a scene of each spring `form` and each of its refusals (`crates/scene/tests/forms.rs`'s `each_form_and_misuse_is_in_the_corpus`); since rung AN.10 a scene of each size from the scene (a coupling's `kind`, `z`, `point` and `length`, a slot's `length`, a contact's and a law's `size`, a damper's `length`) and each of its refusals (`crates/scene/tests/sizes.rs`'s `each_size_and_misuse_is_in_the_corpus`) |
| `scene_mutate` | the same, `Model::new`, the viewer's lay of the scene (`involve_viewer::lay`: cords, springs, couplings' pitch circles), and a few steps of a run | a valid scene (the smoke scenes, the chain fixture, ladder cases and scene-crate fixtures for every element kind: springs, twists, couplings, loops closed by pins, belts and toothed wraps, force laws; and since rung AN.4 the two scenes with no cord; a seed that does not read stops the target, naming it) with up to three edits (`arbitrary`): a value replaced by a special number (NaN, infinity, 1e308, the bounds' edges), another type or a name, or removed or repeated |
| `stl` | `read_stl` and `read_stl_valid` (the input rules), and the facet count the mesh cap sizes by | arbitrary bytes |
| `fit` | `involve guides`' fitter: `read_stl_valid`, then `involve_geom::fit` (regions, planes, cylinders, boundary loops, rectangles, sharp edges, profiles, fillets, tori, apertures, helical sweeps) and the body's shape (`body_shape`) | arbitrary bytes, seeded with the manual's post, a filleted block, a rounded ring, a grooved coil, a box and a cylinder |
| `guides` | `involve guides`' whole path: the STL, the fitter, each `guides[]` entry written, read back by `Scene::parse` and held to `Scene::validate`, judged by the start check's rule (`MeshJudge::verdict`, its sampling bounded), the offered shape read back in a body with no mesh, the `--json` document read back | a deflection byte, a kinds byte and arbitrary bytes |
| `viewer_mesh` | the viewer's STL reader, the weld, the decimation to a budget, IVM1 encode and decode | a budget byte and arbitrary bytes |
| `ivm1` | `meshes::decode`, which reads the mesh cache's files | arbitrary bytes |
| `container` | `Container::open`, its scene, every member, the trajectory of an `.isim` | an extension byte and arbitrary bytes |
| `container_parts` | the manifest (`involve.json`) and `check_member_name` | arbitrary bytes |
| `npz` | `Npz` (every member's header and array), `TrajectoryView`, each display field, frame chunks (the IVF1 encoder), and the same bytes read as a `tendon.npz`'s series (turns, joints, springs, force laws) | arbitrary bytes, seeded with trajectories of every coordinate kind |
| `events_csv` | `csv_rows`, `read_events` | arbitrary text |
| `api` | every endpoint through `App::handle`, with every query parameter the protocol has, over the smoke runs, packed ladder runs and scenes alone of every element kind, and `fuzz/scenes/every_display/` (a scene that gives every display field and a body's `shape`, and since rung AN.8 `draw` on every kind, `true` and `false`; `draw=1` reaches it through raw queries, seeded with every kind asked, `draw` alone, refused values and a packed run's stops and contacts; since rung AN.9 its spring a strut and its joint spring a leaf, and `form=1` through raw queries, seeded with every kind asked, the springs alone, `form` alone and refused values; since rung AN.10 each size from the scene (a coupling's `kind`, `z`, `point` and `length`, a slot's `length`, a contact's and a law's `size`, a damper's `length`), and `sizes=1` through raw queries, seeded with every kind asked, the couplings alone, the other kinds together, `sizes` alone and refused values; since rung AN.11 a load's `draw` and `color`, and `loads=1` through raw queries, seeded with every kind asked, the loads alone, with their display fields and draws, beside the stops and contacts, and refused values) | a method, a path and a query built from the run ids, the parameters and arbitrary values (`arbitrary`), or raw text; a reply must not be a 5xx |
| `http` | `involve serve`'s HTTP layer (`tiny_http`'s parser, the URL split, the headers it reads) over a socket | arbitrary bytes; an answer and a close within 5 s |
| `export_args` | `involve export`'s `parse_args` and `parse_frames` (a range is within the run or refused naming `--frames`) and `csv_number` (every finite double reads back to itself, a value not finite is an empty cell) | arbitrary text (the arguments NUL-separated); each 8 bytes as a double |
| `limits` | `/proc/self/limits`' reader, `involve_output::address::parse_limits`: the address-space limit `involve run` and `involve check` hold their reckoning to | arbitrary text |
| `migrate` | `involve migrate`'s migration, `involve_scene::migrate` (since rung AN.5): the scene read by its version's reader (the old reader, `involve_scene::legacy`, for 1 to 18), written in version 19's layout, the stays and their anchors dropped; its text must read, and migrating it again must give the same bytes and record no change | arbitrary text, seeded with a scene of each old version, 1 to 18, `every_field.json` and `17-latch` (a stay and its `Anchor`) (`crates/scene/tests/migrate.rs`'s `the_migrate_fuzz_corpus_holds_a_scene_of_each_old_version`) |

IVF1 has no decoder in Involve (the web app decodes it); its encoder is
reached through `npz`, `container` and `api`.  The `api` and `http`
targets serve the smoke subset's T1 runs and two containers packed from
them, and leave out r4's meshes: decimating its 2.7 MB drum takes
seconds, a per-request time bound and not a reader's fault.

Each fault the fuzzing found (an HTTP/2.0 request line hanging its
connection, a decimation budget below reach looping, a 1e35 coordinate
taking 10 s, a declared `Content-Length` aborting the server, a cord's
`EA` of 1e6 N halving every step to the floor in `scene_mutate`) has a
regression test in its crate.

## What is not fuzzed

- The command line, except `involve export`'s arguments.
- `summary.md`, which the viewer serves without parsing.
- The start checks' geometry: `scene_mutate` skips them, since their dense
  resampling of a guide moved off its mesh is a known out-of-memory with
  no cap yet.
- The solver past a few steps of a mutated scene.

## Running them

libFuzzer's instrumentation needs a nightly compiler.  The toolchain is
`nightly-2025-12-04` (rustc 1.93.0-nightly, the release the stable
toolchain pins, and the one CI's rustfmt already uses), with cargo-fuzz
0.13.1.  With Nix, both come from nixpkgs' rustup and cargo-fuzz:

```
nix-shell -p rustup cargo-fuzz --run 'rustup toolchain install nightly-2025-12-04 --profile minimal'
nix-shell -p rustup cargo-fuzz --run 'tools/fuzz.sh 600'          # every target, 10 minutes each
nix-shell -p rustup cargo-fuzz --run 'tools/fuzz.sh 60 npz stl'   # some, a minute each
```

The `http` target runs with a dictionary, `fuzz/http.dict` (`-dict=`;
`tools/fuzz.sh` passes it): the header names and values that steer
`tiny_http`'s body framing (`Content-Length`, `Transfer-Encoding`,
`Expect`, `Connection: upgrade`) and the viewer's routes, which the
fuzzer otherwise has to guess byte by byte (twenty minutes without it
never declared a large `Content-Length`; `vendor/README.md`).

`tools/fuzz.sh` runs the targets one at a time (memory: each is bounded at
2 GB) and writes each log to `out/fuzz/<target>.log`.  CI runs every
target 2 minutes on its weekly schedule (`.github/workflows/ci.yml`,
job `fuzz`).

One target by hand, and a crash reproduced:

```
cargo +nightly-2025-12-04 fuzz run npz fuzz/corpus/npz -- -timeout=10 -rss_limit_mb=2048
cargo +nightly-2025-12-04 fuzz run npz fuzz/artifacts/npz/crash-...
cargo +nightly-2025-12-04 fuzz tmin npz fuzz/artifacts/npz/crash-...
```

## The corpus

`fuzz/corpus/<target>/` is committed: seeded from the smoke subset (its
scenes, meshes, npz files, events, containers packed from its runs), the
scene crate's fixtures, IVM1 buffers the server wrote for the smoke
meshes and a few HTTP requests, then grown by the fuzzing.  Before a
corpus is committed, it is minimised:

```
nix-shell -p rustup cargo-fuzz --run 'tools/fuzz.sh --cmin'            # every target
nix-shell -p rustup cargo-fuzz --run 'tools/fuzz.sh --cmin npz stl'    # some
```

For each target the script:

1. counts the corpus's files and bytes;
2. lists the lines of Involve's own sources that `cargo fuzz coverage`
   covers over it.  These are the workspace's and `vendor/`'s lines; the
   registry crates and std are left out.  It needs the toolchain's
   `llvm-tools-preview` component: `rustup component add
   llvm-tools-preview --toolchain nightly-2025-12-04`;
3. copies the corpus to `out/fuzz/cmin/<target>/` and runs `cargo fuzz
   cmin <target> fuzz/corpus/<target>` (libFuzzer's `-merge=1`);
4. for `scene_json` only, writes back the seeds that the scene crate's
   tests name by their digest (`INVOLVE_WRITE_CORPUS=1 cargo test -p
   involve-scene --test looks --test refusals --test shapes --test strict
   corpus`);
5. lists the covered lines again.  For each line the minimised corpus no
   longer covers, it halves the set of inputs the merge dropped until it
   finds one that covers the line, and puts that input back;
6. if a line is still lost, puts the copy back and exits 1.

Why the top-up: libFuzzer keeps the inputs that hold the fuzzing build's
features, and these are not always the coverage build's lines.  A branch
the compiler folds into a select has no edge of its own.  At rung AN.3,
`scene_json`'s merge dropped the one input that reached a universal
joint's `axis` refusal (`crates/scene/src/model.rs`, since rung AN.5 `crates/scene/src/legacy/read.rs`).

Why the registry and std are left out: their lines change from one run to
the next of an unchanged corpus.  `HashMap`'s random seed sends
hashbrown's table down other paths, and one of its lines was covered in
one of two runs of the `container` corpus.

Neither the minimisation nor the coverage is fuzzing, so the per-input timeout is `CMIN_TIMEOUT`
(600 s), not the fuzzing's 10 s.  The `api` and `http` targets build the
runs they serve inside their first input, and under the coverage build
that takes longer than 10 s.  The table of every target is printed and
written to `out/fuzz/cmin.md`.  The 2.0.0 section of `CHANGELOG.md` has
the table from rung AN.3's minimisation.

`fuzz/target/`, `fuzz/artifacts/` and `fuzz/coverage/` are not committed.

## The crate

`fuzz/` is a crate of its own, outside the workspace (the root
`Cargo.toml` excludes it): libFuzzer's flags are nightly ones, and its two
dependencies, `libfuzzer-sys` 0.4.13 and `arbitrary` 1.5.0, are the
fuzzing's and never the binary's.  Its `Cargo.lock` is committed.  Its
lints are the workspace's, checked with the stable toolchain, and its
format is CI's nightly rustfmt's, the workspace's own check
(`cargo +nightly-2025-12-04 fmt --all --check`), given the crate's
manifest since the workspace excludes it:

```
cd fuzz && cargo clippy --all-targets -- -D warnings
cargo +nightly-2025-12-04 fmt --manifest-path fuzz/Cargo.toml --check
```

Both are run by hand before a commit that touches `fuzz/`: the gate's
`fmt` step formats the workspace, which excludes this crate.
