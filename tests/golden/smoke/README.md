# The smoke subset

Seven of the golden runs and one spring run (since 1.6.0), committed with their outputs so that a checkout
can check the binary's outputs for bit equality, array by array, with
nothing else (`crates/involve/tests/smoke.rs`, the fast tier, CI's every
push; `fuzz/` seeds its corpus from these scenes):

| Run | What it exercises |
|---|---|
| `T1/hang_down` | a mass on a cord: the static stretch |
| `T1/capstan_180_mu0.3_x1.01` | a cord slipping round a fixed post at e^(mu theta) |
| `T1/drum_p1.2mm` | a drum paying out a helix of pitch 1.2 mm |
| `T1/stop` | a slide falling onto its face pair, the start checks on its meshes |
| `T1/faults` | every route and load monitor firing on the fault built for it |
| `T1/spring` | a carriage pulled out by a cord against a preloaded return spring (`docs/examples/10-spring`'s scene, read from there since 2.0.0; added in 1.6.0 with the spring, as a copy in Involve's written form. It is not a golden run, since no golden scene has a spring, so the smoke subset is its one frozen run; `tendon.npz` carries `spring_force` and `spring_length`) |
| `T2/r4_stroke` | r4's whole stroke: a three-section telescoping cascade, its drum, wraps and stops over 486 frames (added so that every platform's CI job holds a real r4 run to the tolerances: `crates/involve/tests/platform.rs`) |
| `T2/r4_broken` | r4's cascade with BD_0 routed through C's wall: `route_through_body` at t = 0 (its start checks pass since 1.0.0, A's `top` warned; before that it was a start-check refusal) |

Each folder holds the four files the binary wrote for its run
(`events.csv`, `summary.md`, `tendon.npz`, `trajectory.npz`).  Since
rung AN.1 (2.0.0) the run's scene is the golden run's of the same name
(`tests/golden/T1/hang_down/scene.json` and the meshes beside it, T2's
under `tests/golden/T2/meshes/`): the seven scene copies and the 3.4 MB
of meshes this folder held went.  `T1/spring`, which has no golden
twin, kept its copy here until rung AN.3 (2.0.0), when it went too: its
scene is `docs/examples/10-spring/scene.json`, the one hand-edited copy
(`involve_testkit::SMOKE_DOCS_SCENES`, the index of such runs).  Each run
is made from its scene's root by its relative path (`involve run
T1/hang_down/scene.json` in `tests/golden/`; for `T1/spring` the docs
example is staged at `T1/spring/scene.json` under a scratch root), so
`summary.md`'s `- scene:` line and the npz metadata name it as before.
A test that wants the run as a folder (scene, meshes and outputs
together, as the viewer serves one) takes `involve_testkit::smoke_tree`,
which links the two halves into a scratch folder.  They are written with
the golden digests by `regen-golden` (`crates/golden/`), never by hand: a
move is a named change with the tool's print in its version's
`CHANGELOG.md` section.

The test runs `involve run` on each scene and asks for `events.csv` to the
byte, `summary.md` equal with the scene's path, the wall time and the
route checks' CPU masked, and every npz member equal as an array (dtype,
shape and bytes), the metadata's `scene` path and `involve` version
aside.  `crates/involve/tests/platform.rs` runs the same eight with any
binary (another platform's, `INVOLVE_PLATFORM_BIN`) and judges them by the
tolerances, to the bit on x86-64 Linux.  `T2/r4_stroke` adds
1.0 MB (its npz files; the meshes are the golden set's).
