# The smoke subset

Seven of the golden runs and one spring run (rung E.5, 1.6.0), committed with their outputs so that a checkout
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
| `T1/spring` | a carriage pulled out by a cord against a preloaded return spring (`docs/examples/10-spring`'s scene in Involve's written form; added in rung E.5, 1.6.0, when the spring entered: not a golden run, since no golden scene has a spring, so the smoke subset is its one frozen run; `tendon.npz` carries `spring_force` and `spring_length`) |
| `T2/r4_stroke` | r4's whole stroke: a three-section telescoping cascade, its drum, wraps and stops over 486 frames (added in rung V.8, so that every platform's CI job holds a real r4 run to the tolerances: `crates/involve/tests/platform.rs`) |
| `T2/r4_broken` | r4's cascade with BD_0 routed through C's wall: `route_through_body` at t = 0 (its start checks pass since rung V.F, A's `top` warned; until V.F this was a start-check refusal) |

Each folder holds the scene and the meshes it names, and the four files
the binary wrote for it (`events.csv`, `summary.md`, `tendon.npz`,
`trajectory.npz`), run from this folder by its relative path
(`involve run T1/hang_down/scene.json`), so `summary.md`'s `- scene:` line
and the npz metadata name it that way.  They are written with the golden
digests by `regen-golden` (`tools/golden/`), never by hand: a move is a
named change with the tool's print in its batch's `CHANGELOG.md` section.  Until rung C.3 of
goal-v1.4.0 they were the Python engine's frozen outputs with one hand edit
to `summary.md`'s scene line.

The test runs `involve run` on each scene and asks for `events.csv` to the
byte, `summary.md` equal with the scene's path, the wall time and the
route checks' CPU masked, and every npz member equal as an array (dtype,
shape and bytes), the metadata's `scene` path and `involve` version
aside.  `crates/involve/tests/platform.rs` runs the same eight with any
binary (another platform's, `INVOLVE_PLATFORM_BIN`) and judges them by the
tolerances, to the bit on x86-64 Linux (rung V.8).  `T2/r4_stroke` adds
1.0 MB (its npz files; the meshes are shared).  `T2/meshes` is 3.4 MB (the
drum is 2.8 MB of it): r4's route checks need every body's mesh.
