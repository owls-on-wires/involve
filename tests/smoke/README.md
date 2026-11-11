# The smoke subset

Seven runs of the reference set (GOAL.md, "The golden set"), committed so
that a checkout without `reference/` (CI's every push, a stranger's clone)
still checks the binary's outputs for bit equality
(`crates/involve/tests/smoke.rs`, the fast tier):

| Run | What it exercises |
|---|---|
| `T1/hang_down` | a mass on a cord: the static stretch |
| `T1/capstan_180_mu0.3_x1.01` | a cord slipping round a fixed post at e^(mu theta) |
| `T1/drum_p1.2mm` | a drum paying out a helix of pitch 1.2 mm |
| `T1/stop` | a slide falling onto its face pair, the start checks on its meshes |
| `T1/faults` | every route and load monitor firing on the fault built for it |
| `T2/r4_stroke` | r4's whole stroke: a three-section telescoping cascade, its drum, wraps and stops over 486 frames (added in rung V.8, so that every platform's CI job holds a real r4 run to the tolerances: `crates/involve/tests/platform.rs`) |
| `T2/r4_broken` | r4's cascade with BD_0 routed through C's wall: `route_through_body` at t = 0 (its start checks pass since rung V.F, A's `top` warned; until V.F this was a start-check refusal) |

Each folder is the reference run as frozen: the scene and the meshes it
names, and the four output files the reference engine wrote
(`events.csv`, `summary.md`, `tendon.npz`, `trajectory.npz`).  One edit:
`summary.md`'s `- scene:` line names the run inside the reference set
instead of the absolute path it was frozen at (the test masks that line).

The test runs `involve run` on each scene and asks for `events.csv` to the
byte, `summary.md` equal with the scene's path, the wall time and the
route checks' CPU masked, and every npz member equal as an array (dtype,
shape and bytes), the metadata's `scene` path and `involve` version
aside.  `crates/involve/tests/platform.rs` runs the same seven with any
binary (another platform's, `INVOLVE_PLATFORM_BIN`) and judges them by
RUST-GOAL.md's tolerances, to the bit on x86-64 Linux (rung V.8).
`T2/r4_stroke` adds 1.0 MB (its npz files; the meshes are shared).
`T2/meshes` is 3.4 MB (the drum is 2.8 MB of it): r4's route
checks need every body's mesh.
