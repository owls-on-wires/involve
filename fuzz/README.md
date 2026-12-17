# Fuzzing Involve's readers

Rung V.3 of 1.0.0: every reader of a file or a request that Involve
takes from someone else is fuzzed, with libFuzzer through `cargo fuzz`.  A
target fails on a panic, on an input that takes more than 10 s
(`-timeout=10`) and on a resident set over 2 GB (`-rss_limit_mb=2048`); a
failure's input is saved under `fuzz/artifacts/<target>/`, minimised
(`cargo fuzz tmin`), fixed, and added as a regression test **in the crate
it belongs to**, not only here.

## The targets

| Target | Reader | Input |
|---|---|---|
| `scene_json` | `Scene::parse`, `Scene::validate`, the writer read back | arbitrary text |
| `scene_mutate` | the same, `Model::new`, the viewer's lay of the scene (`involve_viewer::lay`: a scene alone's cords as laid, `/api/nodes`; rung N.4; its springs, rung E.3; its couplings' pitch circles, rung U.9) and a few steps of a run | a smoke scene, `tests/chain/two_link.json` (rung M.4b: a body's `parent`), or the ladder's `spring_preload` or `spring_cord` (rung E.3: springs), or the design fixture `spring/above_solid` (rung F.3: a spring's sizes, a body's, a cord's and a spring's `color`), or the scene crate's `twist_scene.json` (rung J.1: a twist), or the ladder's `coupling_train` (rung U.9: two couplings, by a ratio and by pitch radii, each lossy), or the ladder's `fourbar` or the scene crate's `loop_scene.json` (rung W.2: a loop closed by a pin; three pins and a slot, `PINS`' bound of loops, beside a fixed body; rung W.3: the model builds the loops' rows, so the four-bar steps, the linkage is refused at the start as a redundant pin with the pair named, and an edit tilting a hinge is a spatial loop), or the ladder's `belt_ratio`, `belt_slip` or `belt_tensioner` or the scene crate's `belt_scene.json` (rung AB.2: closed cords, a toothed wrap and an open cord's wrap given `teeth: false`; the reader takes each, the model refuses a closed cord and a toothed wrap by name, and an edit reaches each of the belt's refusals an edit can make; rung AB.4: the model takes both and the run steps them), or the ladder's `magnet_latch`, `damper_terminal` or `bumper_settle` or the scene crate's `forces_scene.json` (rung AD.2: force laws, two magnets, a damper and two bumpers; the reader takes each, the model refuses a force law by name, and an edit reaches each of the force laws' refusals an edit can make), with up to three edits (`arbitrary`): a value replaced by a special number (NaN, infinity, 1e308, the bounds' edges), another type, a name, or removed or repeated |
| `stl` | `read_stl` (trimesh's reading) and `read_stl_valid` (the input rules) | arbitrary bytes |
| `fit` | `involve guides`' fitter (rung AK.2, 1.25.0): `read_stl_valid`, then `involve_geom::fit` (the regions, the planes and cylinders, the boundary loops, the rectangles, the sharp edges' chains; since AK.3 the profile's decomposition, the fillets, the tori and the apertures); its corpus seeded with the manual's post (`docs/examples/8-mesh/post.stl`) and, since AK.3, the fit ladder's filleted block and a rounded ring at 16 by 4 segments (an extrusion's and a revolution's profile), and since AK.6 a grooved coil of one turn in 16 stations, its groove three chords of 0.6 rad (a helical sweep: the screw, its growth over strips whose own screw is off, the section's arc, the helix); since AK.7 the body's shape (`body_shape`) on every fit, its corpus seeded with a box of 12 facets and a 16-sided cylinder closed by two fans (a box and a cylinder recognised) | arbitrary bytes |
| `guides` | `involve guides`' whole path (rung AK.4, 1.25.0): `read_stl_valid`, `involve_geom::fit`, each patch's `guides[]` entry written, read back by `Scene::parse` and held to `Scene::validate` (since AK.4 attempt 2; the printed set read back as one scene validates), judged by `MeshJudge::verdict` (the start check's rule; a candidate's first sampling bounded at 2^16, the command's at 2^24, `fit.patch_samples_most`), an inferred deflection past the format's bound refused, the `--json` document read back; its corpus seeded with the `fit` corpus's three meshes, each behind the deflection byte 0, 1 and 2, and the post behind a kinds byte asking for faces alone, and (AK.4 attempt 2) a box 14 mm square from 999 to 1001 m, whose half past the format's bound on a guide's numbers is withheld, and (AK.6) the `fit` corpus's grooved coil behind the inferred deflection with every kind and with the helix alone; since AK.7 the offered shape read back in a body with no mesh and validated, the document's `shape` present exactly when one is offered, the corpus seeded with the `fit` corpus's box and cylinder behind the bytes (0, 0) | a deflection byte (inferred, 1e-6 or 1e-3 m), a kinds byte (a bit a kind of the format's seven, none meaning all) and arbitrary bytes |
| `viewer_mesh` | the viewer's STL reader, the weld, the decimation to a budget, IVM1 encode and decode | a budget byte and arbitrary bytes |
| `ivm1` | `meshes::decode`, which reads the mesh cache's files | arbitrary bytes |
| `container` | `Container::open`, its scene, every member, the trajectory of an `.isim` | an extension byte and arbitrary bytes |
| `container_parts` | the manifest (`involve.json`) and `check_member_name` | arbitrary bytes |
| `npz` | `Npz` (every member's header and array), `TrajectoryView`, each display field, frame chunks (the IVF1 encoder); the same bytes as a `tendon.npz`'s turns (`/api/turns`, rung N.3) and joints (`&joints=1`, rung N.6) against the faults smoke scene, and its springs' series (`&springs=1`, rung F.4) against the faults scene and the smoke spring run's; since rung AC.8 its corpus seeded with the `tendon.npz` of the ladder's `gimbal`, `conical_pendulum` and `dropped_part` runs cut to their first 3 frames (`meta.coords`, a `meta.dofs` repeating a body; the target's own readers are unchanged, the coordinates' reader `Coords` reached through `api`); since rung AD.6 the same bytes as the force laws' series (`&forces=1`, `Forces`) against the faults scene and the ladder's `bumper_settle`, its corpus seeded with the `tendon.npz` of the ladder's `magnet_latch`, `damper_terminal` and `bumper_settle` runs cut to their first 3 frames (`meta.forces`, a list of `{name, kind}`) | arbitrary bytes |
| `events_csv` | `csv_rows`, `read_events` | arbitrary text |
| `api` | every endpoint through `App::handle` (since rung E.3, `/api/nodes`' `springs` among the parameters; since rung F.4 `looks`, and the smoke spring run in its root for `/api/turns?springs=1`; since rung W.6 the ladder's loop scenes alone and its packed `fourbar` run in the shared root, its corpus seeded with `pins` on `/api/nodes` and `/api/turns`, its refusals (`-1`, `x`, empty, `1.5`) and a value past i64, read as 1 as every such flag is; since rung X.6 `screws` and `joint_springs` among the parameters, the ladder's screw and joint-spring scenes alone and its packed `screw_lift` and `torsion_lid` runs in the shared root, its corpus seeded with both on `/api/nodes` and `/api/turns`, their refusals and a value past i64, and `/api/run` on the screw's run for its `kind_colours`; since rung Y.7 the ladder's contact scenes alone and its packed `contact_latch` and `contact_pin_slot` runs in the shared root, its corpus seeded with `contacts` (a raw query: the parameter is not among the target's keys) on `/api/nodes` and `/api/turns`, alone, beside joints, springs, pins, screws and joint springs, a window, a scene alone, a run without one, its refusals and a value past i64; since rung Z.6 every ladder scene with a law alone and its packed `cam_liftoff` and `ratchet_clicks_mu` runs in the shared root, its corpus seeded with `laws` (a raw query, as `contacts`) on `/api/nodes` and `/api/turns`, alone, beside joints, springs, contacts and joint springs, `=7`, a window, a scene alone, a run without one, its refusals and a value past i64; since rung AA.6 the ladder's packed `chain_reactions` and `pin_friction` runs in the shared root, its corpus seeded with `reactions` (a raw query, as `laws`) on `/api/turns`, alone, beside runners and laws, beside joints and rates, `=7`, a window, a scene alone, a run without one, its refusals -1, x, empty, 1.5 and a value past i64; since rung AB.6 the ladder's belt scenes alone and its packed `belt_ratio`, `belt_slip` and `belt_tensioner` runs in the shared root (closed cords: `/api/run` reads each cable's `closed` from the trajectory's meta and checks it against the scene, `/api/nodes` says `closed` and `teeth`), its corpus seeded with 17 raw queries over them: `/api/run` plain, with `looks`, with `chain` and `looks`, and on a scene alone; `/api/nodes` plain, on a scene alone with `bends`, `springs` and `looks`, with `twists`, `couplings` and `pins`, and with `contacts` and `laws`; `/api/frames` a window, a start at the last frame with a count past u64, and a scene alone; `/api/turns` a window across the slip, with `joints`, `rates` and `springs`, and a scene alone; `/api/events` with `cords`; `/api/summary`; `/api/mesh` on a pulley with no mesh); since rung AC.8 the ladder's scenes alone with a body of more than one coordinate (`conical_pendulum`, `gimbal`, `dropped_part`, `free_drop`) and its packed `gimbal`, `conical_pendulum` and `dropped_part` runs in the shared root, its corpus seeded with 21 raw queries: `coords` (a raw query, as `reactions`) on `/api/turns` over each run, beside joints, rates and reactions, `=7`, a window, a start past the end, a run without one, a scene alone, its refusals -1, x, empty, 1.5 and a value past i64; `joints` with `rates`, and with `laws`, on a run whose `meta.dofs` repeats a body; `/api/run` on each run (a body's `joint`), with `chain` and `looks`, and on a scene alone; `/api/nodes` with `bends` on the ball's run); since rung AD.6 the ladder's force-law scenes alone and its packed `magnet_latch`, `damper_terminal` and `bumper_settle` runs in the shared root, its corpus seeded with 26 raw queries: `forces` (a raw query, as `coords`) on `/api/nodes` over a run, over each scene alone with and without `looks`, beside `springs`, `looks` and `laws`, on a run without one, `=7`, and its refusals -1, x, empty, 1.5 and a value past i64; and on `/api/turns` over each run, beside joints, rates, springs and coords, a window, a start past the end, `=7`, a run without one, a scene alone, and the same refusals; since rung AH.1 its corpus seeded with 16 raw queries of `stops` (a raw query, as `forces`) on `/api/nodes` over the packed `magnet_latch`, `contact_latch` and smoke `stop` runs, the `magnet_latch` scene alone (with `bends` and `springs` too), a run without one (`bumper_settle`), beside `forces` and `looks` and beside `contacts`, `laws` and `forces`, `=0`, `=7`, its refusals -1, x, empty, 1.5 and a value past i64, and on `/api/turns` beside `joints`, which reads no `stops`; since rung AH.4 its corpus seeded with 22 raw queries of `display` (a raw query, as `stops`): `/api/run` over three packed belt runs and a scene alone (with `chain` and `looks`), `=0`, `=7` and `-1`; `/api/nodes` over a belt's wraps and a living hinge's drum alone, beside `pins` on the packed `fourbar` and the `crank_slider` scene, `screws` and `joint_springs`, `contacts` and `stops`, `forces` with and without `looks`, `couplings` on a run without one, every parameter at once, `=7`, and its refusals -1, x, empty, 1.5 and a value past i64; and on `/api/turns`, which reads no `display`); since rung AH.8 a scene alone in the shared root that gives every display field and a body's `shape` (`fuzz/scenes/every_display/scene.json`, the scene crate's every-field scene as Involve writes it, held to it by `the_fuzz_roots_display_scene_is_every_field`), so `display=1` reaches each field's given branch, its corpus seeded with 12 raw queries over it: `/api/run` with `display` (each body's `shape`, each cord's `width`), beside `chain` and `looks`, `=0`; `/api/nodes` with `bends`, beside `couplings` and `pins`, `screws` and `joint_springs`, `contacts` and `stops`, `forces` and `looks`, every parameter at once, `=7` and `-1`; and `/api/turns` beside `joints` | a method, a path and a query built from the run ids, the parameters and arbitrary values (`arbitrary`), or raw text; a reply must not be a 5xx |
| `http` | `involve serve`'s HTTP layer (`tiny_http`'s parser, the URL split, the headers it reads) over a socket | arbitrary bytes; an answer and a close within 5 s |
| `export_args` | `involve export`'s `parse_args` and `parse_frames` (rung AG.4): a range read is within the run it is asked of or refused naming `--frames`; and `csv_number`, every finite double written reads back to itself, a value not finite an empty cell | arbitrary text (the arguments NUL-separated); each 8 bytes as a double |
| `limits` | `/proc/self/limits`' reader (rung AL.12, 1.26.0): `involve_output::address::parse_limits`, the address-space limit `involve run` and `involve check` hold their reckoning to; a number read is the `Max address space` row's first value whole, `unlimited` read as no limit, anything else not known; its corpus seeded with this host's table unlimited, at `ulimit -v 524288` and with the row's value missing | arbitrary text |

IVF1 has no decoder in Involve (the web app decodes it); its encoder is
reached through `npz`, `container` and `api`.  The `api` and `http`
targets serve the smoke subset's T1 runs and two containers packed from
them (the `api` target also the ladder's spring scenes alone, rung E.3), not r4's meshes: decimating its 2.7 MB drum takes seconds, a
per-request time bound that is rung V.5's, not a reader's fault.  The
start checks are not run by `scene_mutate`: their dense resampling has no
memory cap yet (V.F's finding, V.4's cap), and a guide moved off its mesh
would be an out-of-memory that is already known.

## Running them

libFuzzer's instrumentation needs a nightly compiler.  The toolchain is
`nightly-2025-12-04` (rustc 1.93.0-nightly, the release the stable
toolchain pins, and the one CI's rustfmt already uses), with cargo-fuzz
0.13.1.  On this workspace's machine both come from nixpkgs' rustup and
cargo-fuzz:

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
meshes and a few HTTP requests, then grown by the fuzzing and minimised
before each commit:

```
cargo +nightly-2025-12-04 fuzz cmin <target> fuzz/corpus/<target>
```

`fuzz/target/`, `fuzz/artifacts/` and `fuzz/coverage/` are not committed.

## The crate

`fuzz/` is a crate of its own, outside the workspace (the root
`Cargo.toml` excludes it): libFuzzer's flags are nightly ones, and its two
dependencies, `libfuzzer-sys` 0.4.13 and `arbitrary` 1.5.0, are the
fuzzing's, never the binary's.  Its `Cargo.lock` is committed.  Its lints
are the workspace's, checked with the stable toolchain, and its format is
CI's nightly rustfmt's, the workspace's own check
(`cargo +nightly-2025-12-04 fmt --all --check`), given the crate's
manifest since the workspace excludes it:

```
cd fuzz && cargo clippy --all-targets -- -D warnings
cargo +nightly-2025-12-04 fmt --manifest-path fuzz/Cargo.toml --check
```

Both are run by hand, before a commit that touches `fuzz/`: the gate's
`fmt` step formats the workspace, which excludes this crate, so nothing
runs them for you (rung AK.13b, AK.7's second verifier's note 5: the
crate had drifted from rustfmt's form).
