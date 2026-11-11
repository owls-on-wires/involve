# Involve v1 - GOAL

**This document is the authority for Involve from 2026-11-10 on.** It
replaces NEXT.md. What it does not settle, the design record at the end
settles, one dated entry per decision. `../involve-py/RUST-GOAL.md` and
`../involve-py/docs/INVOLVE-GOAL.md` are history: they say what Involve
computes and how the port was accepted, and nothing in them is changed any
more.

## Why

Involve is the Rust program in this folder: a mechanism simulator for
makers - rigid bodies on slides and hinges, cords with friction at vias,
wraps and drums, motors with no-backs - run against the claims a design
makes, with its checks, its four output files and its web viewer in one
static binary. Phase R (rungs R.0-R.8, 2026-11-10) made it reproduce the
Python engine's outputs to the bit on x86-64 and run 10-40x faster.

The owner's decision of 2026-11-10: **Involve stands alone.** The Python
engine in `../involve-py` is outmoded; it is a reference, nothing new is
written for it, and after rung V.0 nothing in this folder refers to it. The
goal of v1 is not new physics. It is a program that a stranger can download,
run on their own scene, open in their browser, and never see crash: solid,
very well tested, with its limits stated. Ladder test cases, the solver and
the viewer's features come after v1.

## Boundary

**In v1:**
- Everything phase R delivered: the tendon mode, the start checks, the five
  route and load monitors, `tendon.npz`, `trajectory.npz`, `events.csv`,
  `summary.md`, the viewer, `involve run / check / serve / version`.
- The mesh_deflection fix (rung V.F), so a scene passes its own checks.
- One file per scene (`.iscene`) and per run (`.isim`), and the viewer opened
  on such a file from VS Code (V.1).
- The web app's source inside this repository, built by one explicit step
  and bundled into the binary (V.0).
- An error policy with no reachable panic, atomic outputs, interruption,
  progress and caps (V.2-V.4); the viewer bounded and load-tested (V.5).
- Fuzzing of every reader; two test tiers; performance, size and startup
  budgets as regression tests; a stability document (V.3, V.6).
- Involve's own basic design check (V.7).
- The four platform binaries built and run on real machines; v1.0.0 (V.8,
  V.9).

**Not in v1 (named, not dropped):**
- New solver capability: contact (phase C), a better integrator, new joint
  or cord kinds, the particle solver (R.P: needs a dynamic build for the
  GPU). The physics of v1 is the physics of phase R, bit for bit.
- A port of the Python design check (`design.py`); V.7 is written fresh.
- Live streaming of a running simulation into the viewer; any viewer
  feature beyond robustness.
- The Python ladder itself. Its *assertions* come across (V.0); its
  framework does not.

## Ground rules

1. **The physics does not move.** Every rung of v1 produces, for every
   scene of the golden set, the same `tendon.npz`, `trajectory.npz` and
   `events.csv` bytes as before it, and the same `summary.md` once the
   machine-specific fields are masked. The only permitted change to a
   golden output is the one V.F makes (a refusal becomes a run), recorded
   in the design record with the new digests. A verifier that finds a
   byte moved fails the rung.
2. **No reference to `../involve-py` after V.0.** Not a path in code,
   tests, scripts, CI or docs; not a Python interpreter started by a Rust
   test; not a tool that reads what a Python tool wrote at test time. The
   data the Rust tests need is frozen under `reference/` (git-ignored,
   manifest committed) or committed as a smoke subset.
3. **Builder and verifier.** Each rung is built by one agent and verified
   by an independent one that re-runs every check itself, reads the code
   against the rung's criteria, and tries to break what was built with
   inputs the builder did not use. The verifier's spot checks are kept
   under `out/v1/<rung>/verify/` and named in the record. Three attempts
   per rung, then stop.
4. **Lints stay at their strictest.** `missing_docs = deny`,
   `unsafe_code = forbid`, `cargo clippy --all-targets -- -D warnings`
   and `cargo fmt --check` stay clean on every commit. V.2 adds
   `unwrap_used` / `expect_used`. An allow is written at the site with its
   reason, never at crate level.
5. **Crates.** The same table as phase R plus what a rung justifies in its
   record; pure Rust or vendored; no system library; Cargo.lock committed;
   `cargo deny` and `cargo audit` clean from V.6.
6. **Nothing scene-specific.** No mk2, r4 or body names in the program.
   The design check (V.7) is written against the scene format, never
   against a known scene's geometry.
7. **Every rung records.** The ladder row is updated with the date, the
   commit and the measured numbers; the design record gets a dated entry
   with what was built, what was measured, what was decided and what is
   open. `tests/runtimes.csv` gets the rung's gate wall time.
8. **Commits.** One or more per rung, the rung in the message; nothing
   under `target/`, `node_modules/`, `ui/dist/` or `reference/` is
   committed; the owner's untracked files are left alone.
9. **The owner decides** scope changes, format changes beyond what a rung
   names, and anything a verifier flags as a judgment call. The builder
   asks by returning done=false with the question, never by guessing.
10. **Heavy jobs one at a time** (the workspace has a 20 GiB memory limit
    and a shared host); nothing from the Python particle solver is ever
    run; `df -h` before a rung that writes much.

## The golden set

The frozen Python outputs that phase R accepted against, copied in V.0
into `reference/` here (git-ignored): the T1, T2, L5 and V sets, 648
files, and the oracle dumps the Rust tests read (scene, geom, mesh, check
and LU oracles). `tests/reference_manifest.json` (committed) lists every
file's size, sha256 and content digest; `tools/check_reference.sh` (or the
Rust equivalent) refuses a folder that does not match. A committed smoke
subset under `tests/smoke/` (T1 runs, kilobytes each: a hang, a capstan, a
drum, a stop, the faults scene, and r4_broken's refusal) gives CI a
bit-equality check without the folder.

From V.F on the golden set is Involve's own: a change to it is a design
decision with new digests in the record, never a side effect.

## Acceptance

- **Bit equality on x86-64 glibc**, as phase R defined it: npz members
  equal as arrays and as bytes; `events.csv` to the byte; `summary.md` with
  wall time, CPU, path and version masked. On arm64, macOS and Windows,
  RUST-GOAL.md's tolerances (q within 1e-6 relative / 1e-9 absolute,
  tensions within 1e-6 relative / `NEWTON_TOL` absolute, the same steps,
  halvings within one per step and 1 % per run).
- **The physics checks**: the assertions of `test_levelT.py` (30) and
  `test_level5.py` (42) as Rust integration tests over the binary's
  outputs, one for one, with the same tolerances; the viewer's seven e2e
  tests under `@playwright/test`.
- **No panic**: a fuzz corpus and a crash-class list, each class with the
  test that covers it (`STABILITY.md`, V.6).
- **Budgets** (V.6): the R.8 figures as callgrind instruction budgets; the
  binary's size; startup to first frame.

## Ladder

| Rung | Delivers | Pass |
|---|---|---|
| **V.F** | The mesh_deflection fix: `guides_on_mesh` judges a guide against the mesh the scene references, with a tolerance derived from that mesh's own tessellation (its chordal deflection from the guide's primitive, from facet size and dihedral angles), the scene's `mesh_deflection` a floor; a coverage rule (ruling of 2026-11-11 below) so a stop face or land may span a notch or hole in the part. `involve run` on mk2's scenes without `--no-check` | The derived deflection of the fine meshes is the declared 5e-7 (their raw facet sag, 2.3-2.9e-7, is recorded), of the coarse `t` meshes 8-9 µm; every L5 scene passes its start checks and runs without `--no-check` EXCEPT the two lock_shim variants, whose collar_top guides the exporter moves without moving the meshes (B 0.187 mm off: refused by construction, recorded, their runs keep `--no-check`); A's `top` guide passes with the coverage WARN naming its three 20° notches; a guide moved 0.1 mm off its mesh is refused on both a fine and a coarse mesh; `r4_broken` keeps its `route_through_body` refusal (its 37 boundary-sag guide events go, A's top stays as a WARN or a refusal as the rule says - recorded); the L5 arrays and events bit-identical to the golden set; the manifest's expected entries for the 20 passing runs updated with the record saying so **Passed 2026-11-11** (2e620bf): fine meshes D = 5e-7 (raw sag 2.3-2.9e-7), coarse `t` meshes 8.78 µm (mk2) and 8.95 µm (r4) largest, 3.5-8.9 µm per guide; 20 L5 runs start without `--no-check`, their four files R.8's release digests to the byte; the lock_shim pair refused (27 events each); A's top warned (6 arcs, 18.4 % mk2 / 14.6 % r4); a 0.1 mm move refused on fine and coarse, out and in; `r4_broken` passes its checks and keeps `route_through_body`; 2 refusals in the set (was 25) |
| **V.0** | Standalone (the folder stays inside the workspace repository for now - the owner ties it to its existing remote later; nothing in this rung depends on that): the web app's source at `ui/` with `ui/README.md`, `tools/build-app.sh` (`npm ci && npm run build`) and `build.rs` bundling `ui/dist`; `PROTOCOL.md` moved; `reference/` and the manifest; the smoke subset; the Python physics checks rewritten as Rust integration tests; the e2e tests under `@playwright/test` in `ui/`; LICENSE (Apache-2.0, the owner's choice of 2026-11-10); `rust-toolchain.toml`; CI on the four targets, a release with checksums on an `involve-v*` tag; CHANGELOG.md | `grep -r involve-py` over the repository finds nothing but history in CHANGELOG and this document; `cargo test --all` passes with `reference/` present and the smoke tier passes without it; the 72 physics assertions and the 22 e2e and server tests pass against the binary with the same numbers the Python tests asserted; CI green on all four targets (the first run of that workflow, so its failures are this rung's to fix); the golden digests unchanged **Passed 2026-11-11** (60003f5): `grep -r involve-py` finds CHANGELOG.md, this document and one README sentence; the full tier 558 s, every suite ok (level_t 30, level_5 42, v_reference 1 in 397 s, reference_set, smoke); the fast tier passes with `reference/` moved away; the reference set the manifest's (2120 files); ui/e2e 22 passed (7 page, 15 server); CI written and linted, not run (no remote yet: Risks, owner ruling 2026-11-10); golden unchanged |
| **V.1** | `.iscene` (zip: `involve.json` magic member with the format version, `scene.json`, `meshes/`) and `.isim` (zip: the `.iscene` members, the four output files); `involve pack` / `unpack`; `run`, `check`, `serve` accept both and folders; `involve run x.iscene` writes `x.isim` beside it; `involve view FILE` serves and opens the browser; the viewer's index lists files and folders; a VS Code extension under `vscode/` registering a custom editor for `*.isim` and `*.iscene` that starts `involve serve` on demand and embeds the viewer, the way `serenity.visualize` opens `*.glb` in this workspace (`.vscode/settings.json`, `workbench.editorAssociations`) | A packed scene unpacks to the same bytes; a run from a folder and from its `.iscene` give identical outputs; the viewer's responses for a run are identical whether served from the folder or the `.isim` (except the run id); the VS Code extension is best effort (owner, 2026-11-11: not needed for the goal) - whatever is built is committed under `vscode/` with its README saying what works and what does not, and neither its installation nor the owner's confirmation is a pass criterion; format versioning tested (a newer version refused by name); fuzzed in V.3 **Passed 2026-11-11** (811c238, workspace edc26df): a packed scene unpacks to the same bytes and packs again to the same file; the six smoke runs from their `.iscene` equal the folder runs byte for byte but where the scene's file is named (summary title and `scene:` line, the npz meta's `scene`); the viewer's responses for T1 stop, T1 faults, T2 r4_broken (fast tier) and V faults, V mk2_cycle (full tier) equal from the folder and the `.isim` but for the id; a version 2 manifest refused naming the file, the version and this involve's; the full tier 339 s, 180 tests, every suite ok; ui/e2e 23 passed; the extension opens an `.isim` and an `.iscene` from code-server's explorer and draws them (its e2e, 19 s); golden unchanged |
| **V.2** | The golden digests (ruling of 2026-11-11 below): `tests/golden_digests.json` with the binary's own sha256 of every output file of the 58 golden runs (summary.md with its times masked, the scene path out of the npz meta), and a full-tier test that runs all 58 and compares - the gate's "no byte moved" check from here on. Then the style guide and the error policy. Google's Rust style guide (google.github.io/styleguide/rustguide.html) adopted: `rustfmt.toml` with its options (`max_width = 100`, `imports_granularity = Module`, `format_macro_matchers`, `hex_literal_case = Lower`; a nightly rustfmt for the check if the stable one ignores them) and the tree reformatted in one commit; clippy's `pedantic` group denied with each allow at its site and its reason, plus `wildcard_imports` and the lints the guide names; the guide's judgment rules (`Rc`/`Arc`, `dyn`, `impl Into`, `#[must_use]`, `#[non_exhaustive]`, iterator chains) as a review checklist in `CONTRIBUTING.md`. No panic reachable from input or I/O; a panic hook naming the bug, the version and where to report, exit 70; `unwrap_used` / `expect_used` denied outside tests with each allow justified at its site; every error names the file, the field or the request; exit codes documented in `--help` and tested (0, 1 run stopped, 2 refused, 64 usage, 70 bug, 74 I/O) | The ~90 unwrap/expect sites classified in the record (proven-unreachable with its reason, or converted); a test per exit code; the hook tested by a deliberate panic behind a hidden flag; every message in a test; the golden digests unchanged. **Passed 2026-11-11** (ae3edd1 digests, fa03d4d nightly rustfmt, 00a7ef8 reformat, 9096374 lints, 0fd1260 exit codes and hook): golden 58 runs, 232 files, 0 moved; fmt and clippy (pedantic, both feature sets) clean; every unwrap/expect/panic/unreachable site classified below; exit_codes.rs one test per status (0, 1, 2, 64, 65, 70, 74) and the viewer boundary; the full tier 318 s, 189 tests, every suite ok. **Second pass** (the verifier found a non-UTF-8 argument aborting past the hook and `u0 = 1e308` overflowing a sample count): `args_os`, the count bounded and refused by name, stdout errors 74, a mesh folder 74; 192 tests, golden unchanged (record below). **Third pass** (the verifier forged a trajectory meta in an `.isim`: `cables[0].end` = 2^62 overflowed the frame record's size, and 2170205185142300184 with three bodies wrapped it to 0 in release, then divided by): the meta's ranges checked at open against the particle count the fields' headers hold, `record_bytes` checked, the GPU probe's boundary recognised by the hook (ruling below); ae9544d; 194 tests, golden unchanged (record below) |
| **V.3** | Inputs: NaN, inf, negative, zero and absurd values refused at load by field name; structure-aware fuzzing (`cargo fuzz` with libFuzzer, or `proptest` where nightly is unwanted) of every reader: scene JSON, STL, `.iscene`, `.isim`, npz, `events.csv`, IVF1, IVM1, HTTP requests; a corpus under `fuzz/corpus/` committed; a time-boxed fuzz job in CI | Each fuzz target runs 10 minutes locally with no crash, timeout or out-of-memory, and 2 minutes in CI; every crash found during the rung is a regression test; a table of refused values with the message each gives; the golden digests unchanged **Passed 2026-11-11** (281d46d): eleven cargo-fuzz targets (scene JSON, scene mutations, STL, viewer meshes, IVM1, containers, the manifest, npz with IVF1 chunks, events.csv, the API, HTTP) 10 minutes each, every one exit 0 with no crash, timeout or out-of-memory (49,197 to 109,679,826 runs); three faults found (an HTTP/2.0 request line hung its connection in tiny_http, vendored and patched; a decimation budget below reach looped for ever; a 1e35 coordinate took 10 s), each fixed with a regression test in its crate; second pass (6098e96, verifier's rejection): a declared `Content-Length: 99999999999` aborted `serve` in tiny_http's body drain, drained through a fixed buffer now, the request head bounded at 1 MiB, `http_body.rs`, `fuzz/http.dict`, `http` 10 minutes again exit 0 (1,437,984 runs, cov 7223), the full tier 208 ok in 345 s; the input rules (`validate::LIMITS`, 45 bounds) refuse by field name, every reference scene passes, the tables of refused values and messages below; corpus minimised and committed (9588 files, 22.4 MB); CI job `fuzz` 2 minutes a target on the schedule (unrun until the remote); the full tier 206 tests ok; golden unchanged |
| **V.4** | Runs that fail well: outputs written to a temporary name, fsynced and renamed; disk-full, read-only and unwritable `--out` reported with the path; Ctrl-C finishes the step, writes every file and a `summary.md` marked stopped, a second Ctrl-C kills; progress with ETA on a TTY, quiet otherwise; `--max-steps` and `--max-wall`; a memory estimate before the frame buffers are allocated, refused above a limit with the number; a non-empty `--out` refused unless `--force` | Tests under a filled tmpfs, a read-only target and a SIGINT at a fixed step; a killed run leaves no partial file (checked by name); the estimate within 20 % of the measured peak on L5's cycles3; the golden digests unchanged **Passed 2026-11-11** (e8ce3a4): a full disk is the outputs' byte budget failing as `ENOSPC` (the double, recorded) and, by the verifier's hand, the container's 64 MB `/dev/shm` filled to 14 sizes (28 runs, all as the double): 41 budgets on T1/stop, every failure 74 naming the `.part` with "No space left on device (os error 28)" and an empty folder, every success the whole run's bytes, and the `.isim` likewise; a read-only target (`/sys`, EROFS), a file, a path through a file: 74 with the path and the system's words; SIGINT at steps 523 and 500 and SIGTERM at 1234 (the pause hook): exit 1, the four files whole and the whole run's first 11 / 11 / 25 frames to the bit, summary.md `stopped: interrupted at t = ...`; a second SIGINT in the write: 130, only `trajectory.npz.part`; SIGKILL in the write: no final name, in a folder and for an `.isim`; cycles3 estimate 377.8 MB against a measured peak of 387.4 MB (-2.5 %; the peak was 441 MB before the writers gathered one array at a time); the full tier 352 s, 223 tests ok; golden unchanged (dev and release) |
| **V.5** | The viewer bounded: request size, path and query limits, per-request timeouts, at most N concurrent decimations with a queue and a 503 beyond it, the mesh cache's on-disk entries written atomically and verified by digest, graceful shutdown on SIGTERM, an error page from the app when a run is unreadable, tolerant reading of npz written by other tools (NumPy's own writer, older versions) | A load test (`tools/load.sh`: 20 clients, cold cache, the big-drum scene) with no error, no request over its timeout, memory bounded; the cache survives a kill mid-write; the V responses unchanged; the e2e tests pass **Passed 2026-11-11** (a8ace90): `tools/load.sh` 20 clients, cold cache, the L5 cycle (the 218,763-face drum): 760 answers, all 200, no 503, the slowest 37.2 s (the drum's decimation, within its 120 s wait and 300 s bound), every other within 0.040 s of its 30 s, peak RSS 429.5 MB; SIGKILL mid-write of a cache entry leaves only its `.part` and a restart serves the same bytes; a corrupt entry removed and recomputed; SIGTERM answers the request in flight and exits 0; the limits 414/431/400/408/503 tested; 13 npz variants served as the original, 2 refused by name; v_reference unchanged; e2e 24 passed (the error page added); the full tier 242 tests ok in 406 s; golden unchanged |
| **V.6** | Tests and measures: the fast tier (`cargo test`, under 30 s, no `reference/`) and the full tier (`cargo test --features reference` or an env flag); callgrind instruction budgets per scene with R.8's counts as the baseline (cycle 26.57 G, r4 7.15 G, +5 % fails); binary size and first-frame startup budgets; `cargo deny`, `cargo audit`, `cargo doc --no-deps -D warnings` in CI; `STABILITY.md`: each crash class (bad input, I/O failure, interruption, resource exhaustion, concurrency, platform) with the tests that cover it and what is not covered | CI runs both tiers (the full tier on a schedule with `reference/` fetched or cached); a budget regression fails CI; the stability document reviewed against the fuzz corpus and the crash classes **Passed 2026-11-11** (9831fb9): the tiers a cargo feature (`reference`, record below); the fast tier 22.9 s here with `reference/` present (244 tests, the reference ones SKIPPED; the same with it absent); the full tier 244 ok, 366.6 s with its compile; budgets (`--release --features budgets`): cycle to 2.6 s 26.63 G (+0.23 % on R.8's 26.57 G), r4 stroke 7.23 G (+1.12 % on 7.15 G), r4 with its checks 7.38 G (V.6's own baseline), binary 5,698,496 bytes (+10 % fails), startup to the first IVF1 chunk 0.041 s from spawn (0.2 s fails); a busy loop of +10.06 % on the cycle failed the test (+34.9 % r4) and was reverted; `cargo deny` and `cargo audit` clean (one unmaintained-crate advisory ignored with its reason: `paste`, compile-time only), `cargo doc --no-deps -D warnings` clean; CI: deny, audit, doc on every push, the full tier and the budgets weekly with `reference/` cached (written and linted, unrun: no remote); `STABILITY.md` with six classes, two uncovered cases given tests (descriptors, a port in use) and the gaps named; golden unchanged |
| **V.7** | Involve's own design check: `involve check` and the start of `run` judge the scene as a design - fast, seconds on mk2 - with findings REFUSE / WARN, a region, a reason and, where it can be named, the adjustment; `acknowledged` patterns accept a finding. Scope fixed in the design record before the code: at least cord clearance to every body at rest and along a prescribed stroke, bend radius at each guide against the cord's minimum, wrap and capstan angles within the model's range, drum capacity against the stroke, stops reachable, masses, inertias, stiffnesses and units plausible | Each class with a scene that triggers it and a scene that just does not; mk2's and r4's scenes pass (their findings, if any, recorded and judged by the owner); under 5 s on mk2's scenes; the check never changes a run's outputs; the golden digests unchanged **Passed 2026-11-11** (ca4fe33): `crates/design`, nine classes (record below); `check` table / `--json`, exit 2 on an enforced REFUSE; `run` enforced by `design_check: true` or `--design`, refused before the solve, never called otherwise; 28 fixtures under `tests/design/`, each class triggered and a step short of it; mk2's 20 L5 scenes 0 REFUSE (82 - 93 WARN), r4's `r4_stroke` 0 REFUSE (42 WARN), `r4_broken` refused as its run is (BD_0 through C); whole check 0.18 - 0.29 s on mk2's L5, the design check 0.15 - 0.25 s, mk2's fine design scenes 2.9 - 3.1 s; findings for the owner and the open question (enforce by default?) below; the full tier 255 ok, golden unchanged, budgets ok |
| **V.8** | Portability: the x86-64-v3 binary is the one shipped (owner, 2026-11-10); it refuses to start on a CPU without AVX2 and FMA, naming the requirement and the build-from-source route (`target-cpu=x86-64-v2` gives the same bits, slower - proven once); static builds state they have no GPU probe; arm64, macOS and Windows binaries run on real machines against the tolerances; a clean-machine run on each | The tolerance comparison passes on every platform run; the v2 build's bytes equal the v3 build's on x86-64; the record names each machine and its numbers **Passed 2026-11-11** (802538c code, this record): the v3 binary refuses a CPU without AVX2 and FMA by name (exit 69, the features it lacks, `RUSTFLAGS="-C target-cpu=x86-64-v2" cargo build --release`), shown under qemu-user as Westmere, Sandy Bridge, Ivy Bridge and Opteron G5 (dev and static release binaries; Haswell runs); the v2 build's outputs the v3 build's on all 58 golden runs (232 files, 0 moved), about 2x slower (cycle 2.96 -> 6.19 s CPU, r4 0.48 -> 0.75 s); static builds print `gpu: none (static build, no probe)`; Linux x86-64 (i7-12700K, native; static release binary): 58 golden runs 0 moved, the 38 reference runs 38 of 38 to the bit, a chroot holding the binary and T1/stop ran; Linux arm64 (the static binary under qemu-aarch64 10.2.1 here): 38 of 38 within the tolerances and 38 of 38 to the bit, 192 of the 232 golden files to the bit (40 in 15 L5 runs differ), a chroot with the binary and a static qemu ran; macOS arm64, Windows x86-64 and arm64 natively: CI's `release` job runs `tools/platform-check.sh` on each (written, actionlint clean, the script dry-run here on x86-64 and arm64, both targets type-checked with their tests) - **not yet executed** (no remote); the full tier 267 ok, golden unchanged |
| **V.9** | Publishable: README quickstart with example scenes shipped under `examples/`, `--help` for every command, the scene format reference generated from the format's own tables into `docs/`, `involve version --json`, CHANGELOG complete, the v1.0.0 tag and its release assets; and, by the owner's ruling of 2026-11-11 (design record), V.4's frame cap made a flag, `--max-frames N` (default the present 10^8), the refusal naming the flag | A stranger's run-through (an agent with only the README, a clean container and a release asset) from download to viewer with no step missing; the release's four binaries checksummed and the x86-64 one bit-equal to the local build **Passed 2026-11-11** (eafa12e, 0b98960, 14d86dd = tag `involve-v1.0.0`, this record): the help, `version --json`, `--max-frames`, `docs/` (the format generated and tested), `examples/` (five, 1-47 KB), README, CHANGELOG 1.0.0; `tools/release.sh` on the tag twice: the same bytes (x86-64 `1d0e3e69...`, arm64 `a5501bb3...`, examples `6f3395e0...`), the x86-64 one 0 moved on the 58 golden runs; the README's quick start followed literally in a chroot holding only the assets and static coreutils/tar/gzip/bash under `env -i`: every step ran and gave what the README says, the viewer screenshotted (capstan, faults); the agent stranger: the builder could not start one (no Agent tool), so the coordinating session ran it - a fresh agent with the README and the three assets and nothing else, `env -i`: every step worked as written, three literal mismatches fixed in the README (14d86dd), the tag moved there and the release built twice again to the byte (x86-64 `2563c8da...`, arm64 `5bc1332b...`, examples unchanged); macOS/Windows assets CI's (unrun); the full tier 280 ok in 394 s, the fast 26.3 s; golden unchanged |

## Budgets

From R.8, measured CPU on this machine (pinned, least of three, quiet host)
and callgrind instruction counts, which do not depend on load:

| Scene | CPU | Instructions |
|---|---|---|
| T.1 suite (34 runs) | 0.38 s | - |
| r4 stroke | 0.44 s | 7.15 G |
| mk2 cycle, 1 ms | 2.84 s | 26.57 G |
| mk2 three cycles | 9.17 s | - |
| 14-run sweep | 8.8 s wall | - |
| viewer first chunk, 4,500 frames | 0.053 s | - |

V.6 turns the instruction counts into regression tests at +5 %. A rung
that makes a run slower records why; one that makes it faster re-proves
bit equality. The deflate of the npz (15 % of a run) and the BVH build are
left as they are: changing either moves bytes.

## Stop conditions

- **Done** when V.9's tag exists, its release carries the two Linux
  binaries this machine builds and reproduces (x86-64 and arm64; the
  macOS and Windows ones are CI's, built on the first tag push once the
  owner ties the remote - the owner's amendment of 2026-11-11, design
  record), the stranger's run-through passed, `STABILITY.md` has no crash
  class without a test or a stated gap, and the golden digests are those
  V.F recorded.
- **Stop and ask** if a rung needs a format change beyond what its row
  names; if a physics byte moves anywhere but V.F; if a rung fails three
  attempts; if the VS Code extension cannot be made to open the
  file in this workspace (the mechanism, not the viewer, is then the
  question).

## Risks

- **The physics assertions' port (V.0) is the largest piece of work in
  v1** and the easiest to get subtly wrong: a tolerance mis-transcribed
  passes forever. The verifier reads each Rust assertion against its
  Python original and the numbers in the ladder record.
- **Fuzzing finds real bugs in the solver's readers**, and a fix may be
  tempted to move bytes. Rule 1 holds: a reader fix cannot change a valid
  file's parse.
- **The repository** stays inside the workspace's for now (owner,
  2026-11-10: a remote exists and is tied later). Until then CI cannot run,
  so V.0's and V.8's CI items are written and dry-run, not executed.
- **The VS Code hook** depends on this workspace's editor and its
  extension API; a custom editor needs an extension, which needs a build
  and an install step the owner has to do once.
- **The design check's scope** can grow without end; the record fixes it
  before code and anything else is a later rung.
- **Host load** makes wall-time budgets flaky; instruction counts are the
  regression measure, wall time is reported.

## Design record

One dated entry per rung, newest last: what was built, what was measured
(the numbers, the commands, the logs' paths), what was decided and why,
what is open and for whom. A ruling by the owner is its own entry, dated.

### Owner rulings, 2026-11-10 (before the ladder started)

- **License:** Apache-2.0.
- **x86-64:** the v3 binary is the one shipped; a v2 build is a
  from-source route, not an artefact. V.8 adds the start-up refusal.
- **Repository:** `involve/` stays inside the workspace repository for
  now; a remote already exists and the owner ties the folder to it later.
  V.0 does not split; CI is written, moved into `.github/` here, and runs
  once the remote is tied.
- **Style:** Google's Rust style guide is the style guide; V.2 enforces
  what rustfmt and clippy can and writes the rest down as a checklist.
  The old `max_width = 120` ("side by side with the Python") loses its
  reason with the Python.
- **Go:** the ladder runs from V.F with the owner's "continue".

### Owner ruling on V.F, 2026-11-11 (after two builder attempts stopped on the same questions)

The frozen L5 data made the row contradict itself: "every L5 scene passes"
and "a guide 0.1 mm off is refused" cannot both hold, because (1) A's
`top` guide is a full-turn annulus crossing three real 20° notches in the
part (the exporter splits `land_bottom` into arcs around its gaps, not
`top`), and (2) the two lock_shim scenes' collar_top guides are moved by
the exporter's shim while the meshes are not (B 0.187 mm off). Rulings:

1. **The two-sided rule stands** (attempt 1's patch,
   `out/v1/V.F/vf-attempt1.patch`): per guide, the derived deflection D is
   the chordal sag over the facets its samples hit, floored at the scene's
   declared `mesh_deflection` (so the fine meshes' D is 5e-7 as declared;
   the coarse `t` meshes' 8-9 µm); a sample is *on* the mesh when its
   nearest mesh point is within 2 D; the least *on* distance in a guide
   must be within twice the declared value (a tessellation's vertices lie
   on the true surface).
2. **Coverage.** A guide passes when at least three quarters of its
   samples are *on* and no sample lies inside the body by more than 2 D
   (material in front of the guide would collide first). The samples that
   find no surface within reach are a WARN naming the guide, the body and
   the uncovered extent (arcs in degrees for a round guide, a fraction
   otherwise). Reason: the start check's question is whether the scene's
   geometry sits on the mesh, not whether the part is continuous under it;
   a stop face or a land legitimately spans a notch, a hole or a chamfer,
   and whether a cord can catch there is the design check's question
   (V.7). Three 20° notches are 17 % uncovered and pass; a guide moved off
   its mesh has nothing *on* and is refused. The threshold is a choice,
   recorded here; a scene may not lower it.
3. **The lock_shim scenes stay refused.** A guide 0.187 mm off its mesh is
   exactly what the check exists to catch; the shim is the exporter's
   modelling shortcut (the fix is a shim body or mesh in
   `radiant-strike-mk2/src/scene.py`, an mk2 item for the owner). Their
   runs keep `--no-check`, and V.0's level-5 tests say so explicitly.
4. **D is derived per guide** from the facets near it, so a helix guide
   on r4's fine drum (facet sag 1.16e-5 on the grooves) is judged at the
   drum's own D; the number is recorded, and a drum guide that passes
   under it is a correct outcome.
5. The row above is amended accordingly; the ladder restarts V.F with
   three fresh attempts.

### V.F - the mesh_deflection fix, 2026-11-11 (attempt 1 of the restarted three)

**Built.** `crates/monitors/src/check.rs`: `guide_verdicts` (public, one
`GuideVerdict` per guide), `guides_on_mesh` (its refusals) and
`guides_on_mesh_warned` (refusals and warnings); `start_checks` returns
`Checked { refusal, warnings }` and the CLI prints each warning as
`WARN guide_uncovered: ...` on stderr. Started from attempt 1's patch
(`out/v1/V.F/vf-attempt1.patch`, ruling 1) and added the coverage rule
(ruling 2). No crate added; `involve` gains workspace crates as
dev-dependencies (`involve-scene` for the manifest, `involve-viewer`'s
npz reader for array comparison).

**The rule** (`guide_verdicts`' docs; frames: the body's own, signed
distance positive outside the part):
- *Derived deflection D* per guide (ruling 4): over the faces the samples
  are nearest to and their vertex neighbours, every facet pair across an
  edge that tessellates one of the guide's circles (implied radius
  `h / (2 sin(delta/2))` within 20 % of a circle of the guide, turn at most
  60°, for a circle about the guide's axis the normals' axial components
  equal within delta/4) gives the sag `r (1 - cos(delta/2))`; D is the
  largest, floored at the declared `mesh_deflection` d.
- *On*: a sample within 2 D of the mesh. A guide passes when its least
  sample distance is within 2 d (vertices lie on the true surface), at
  least `MIN_COVERAGE` = 3/4 of its samples are on, no sample is inside the
  part by more than 2 D, and no sample faces the wrong way (the facing test
  as before). The samples off the mesh outside the part are a
  `guide_uncovered` warning: guide, body, count and where (arcs in degrees
  from the guide's `ref` about its axis for a cylinder, torus, annulus or
  rim; the share of the patch for a helix or rectangle).
- *Sampling rule*: the guide's step for d (`sqrt(8 R d)`, the particle
  spacing at most). When nothing touches at that step and D > d, the guide
  is resampled at the step for `d^2 / (4 D)`: every sample is then within
  half a step of a vertex row, where a chord of sag D is within d of its
  circle, so a guide on its mesh has a sample within 2 d.
- *Warnings are not written into the run's files*: events.csv and
  summary.md are the physics' and stay the golden bytes (rule 1); they go
  to stderr of `run` and `check`. Open for V.4 / V.7: whether a run's
  summary should list them (a format change, the owner's).

**Measured** (scratch probe `out/v1/V.F/probe`, logs `l5.txt`,
`fine_all.txt`, `moved/probe.txt`; fine meshes found by their facet sag,
no name in code):
- *Fine meshes* (the design check's, `radiant-strike-mk2/output/involve/*`:
  design_mk2_f0, r4's G1_r4_f0.5_fairleads, r4_extend_f0_1_g,
  ABC3_tackle_None_g_laid): raw facet sag per body 2.33e-7 - 2.88e-7 (mk2's
  drum 4.79e-7), so D = 5.0e-7 = the declared value on every guide. r4's
  fine drum's helix facets: 1.159e-5 (G1 fairleads) and 2.69e-6 (extend),
  judged at their own D; every guide there passes (452 + 305 + 301 + 240
  guides, 0 refused). r4_extend_f0_1_g, which Python refused (6 drum
  grooves), passes with 6 warnings (1.2 - 2.5 % of each groove, the runouts).
  check_oracle.rs now asserts Involve refuses no guide Python's stricter
  rule passed.
- *Coarse `t` meshes* (the L5 and T2 scenes): D per guide 3.5e-6 - 8.87e-6,
  largest facet sag 8.78e-6 (mk2) and 8.95e-6 (r4). That explains R.5's
  refusals: their worst samples, 1.1 - 8.75 µm, are this sag against a
  1 µm tolerance. R.5's 0.58 mm (A's `top`, worst 5.789e-4 m) is not sag:
  it is the depth under the face where it spans the part's gaps - the
  coverage rule's case.
- *A's `top`* (full-turn annulus): 771 / 945 samples on (mk2, 18.4 %
  uncovered), 807 / 945 (r4, 14.6 %); the warning names six arcs: three
  notches (mk2 9.5-30.5°, 129.5-150.5°, 249.5-270.5°, 21° each; r4 13.4°
  each) and three 3.8° arcs centred on 0°, 120°, 240° (A's cord holes,
  `A_top_hole` in the exporter's roles). It passes with the warning.
- *L5*: 20 of 22 runs pass their start checks (0.02 - 0.03 s each, release)
  and run WITHOUT `--no-check` (`out/v1/V.F/l5_runs.py`, `l5_runs.txt`):
  "SUMMARY: 20 ran without --no-check, files equal to R.8's digests; 2
  refused as ruled; 6 with tendon.npz arrays = Python's to the bit
  ['push_mu0', 'stroke', 'sweep_mu0.07', 'sweep_mu0.08', 'sweep_mu0.09',
  'sweep_mu0.1']; 640 npz members checked; fail=0" - each run's
  tendon.npz, trajectory.npz and events.csv are the sha256 R.8's release
  binary wrote with `--no-check` (`involve-py/out/rust/R.8/digests-rel.json`,
  summary.md with its times masked too), so passing the checks moves no
  byte; against the Python reference the same 6 (+ stroke_lock_shim, now
  refused) are to the bit as R.6 recorded, the rest within R.6's tolerance.
- *The lock_shim pair* (ruling 3): refused, 27 `guide_off_mesh` events
  each (was 63): B's 9 collar_top guides 0.187 mm INSIDE B (samples_inside
  63 of 99 etc.), D's, E's and F's 6 each 0.048 / 0.072 / 0.077 mm off
  outside (a third of the samples on: the ring that stays on the bore
  wall). Their runs keep `--no-check`; `refusals_equal_the_reference`
  expects exactly these two.
- *r4_broken*: was 38 events (37 boundary-sag guides + A's `top`); now its
  start checks pass with A's `top` warned (14.6 %), the run starts without
  `--no-check`, and its events.csv is the reference's to the byte: the
  `route_through_body` (BD_0/C, segment 1, depth 0.35 mm) stays. Right:
  the 37 were the tessellation, A's top is the part's holes and notches,
  and the broken route is the run's to find. r4_stroke likewise passes.
- *A guide moved 0.1 mm off*: refused on both meshes, out and in. Coarse
  (L5/stroke, A's first land_bottom along its normal; Rust test
  `a_guide_moved_off_its_mesh_is_refused`): out 41/123 on, in 45/123 on
  with 78 inside - the land's inner ring stays on its bore wall, so it is
  the coverage rule that refuses. Fine (design_mk2_f0's A, scratch
  `moved/`): cylinder `outside` +0.1 mm 0/8272 on, -0.1 mm 7282 inside;
  land_bottom out 41/123 on, in 78 inside; unmoved both pass. Synthetic
  (`crates/monitors/tests/deflection.rs`, a cylinder of 421 / 75 sides,
  sag 2.51e-7 / 7.89e-6): derived facets 2.5077e-7 / 7.8947e-6, D 5e-7 /
  7.89e-6; every move refused on both; a face overhanging its part by
  0.1 R warns (15.4 %), by 0.5 R refuses (40 %).

**Bookkeeping** (data, as the row says; Python ran no engine):
`involve-py/tests/reference_manifest.json` (sha256 9bb7ee9f... ->
7bf6c5a0...): the 20 passing L5 runs lost `check/` (40 files, backed up in
`out/v1/V.F/old_check/`) and their `sets` entry says "passed (Involve rung
V.F ...)"; the lock_shim runs' `check/events.csv` (both
35b25c516646479eefc84e019ea970752eb9437460b7e13b845ee3acb0db1744, 6703 B)
and `check/summary.md` (push c7da77372cbba5ef29f5683c995a34976dd7f4dd7d76bbfe3ce9fc7ebd53678d,
stroke a6d0423e6208ad12db9017edfe7dc7724fe618552dca3889ecbe9483d80f8997)
are Involve's refusal; T2's two `sets` entries say they pass now, their
`check/` and V/runs/mk2_cycle's kept as the Python rule's history (the
row names L5's files only; V.0 decides when it moves the set); a
`bookkeeping` note in the manifest. Every run output (the npz files,
events.csv, summary.md) is unchanged. Golden check
(`out/v1/V.F/golden_check.py`, the freeze's content rule):
"608 files, 608 in the manifest, 608 equal, 0 problems". (Found: 26
summary.md files' raw sha256 differ from the manifest while their content
digests match - a later `--verify` rewrote them with other wall times; the
check compares content for summaries, as the freeze defines.)

**Tests**: `crates/monitors/tests/deflection.rs` (3, new);
`crates/involve/tests/outputs.rs`: `refusals_equal_the_reference`
rewritten (the 2 refusals), `start_checks_pass_where_the_manifest_says`
(60 runs: 58 pass, 25 with A's top warned), `checked_runs_are_the_unchecked_bytes`
(r4_broken, r4_stroke, push_mu0, stroke: with and without `--no-check`
the same bytes, arrays the reference's), `a_guide_moved_off_its_mesh_is_refused`;
`crates/monitors/tests/check_oracle.rs` (the subset property).

**Gate** (`out/v1/V.F/gate.txt`): `cargo fmt --all --check` clean,
`cargo clippy --all-targets -- -D warnings` clean, `cargo test --all` with
the reference set present, every suite "ok" (outputs 7 passed, deflection
3, check_oracle 1, v_reference 1 in 240 s, ...), 334 s wall - within the
20 min budget; the L5 sweep and golden check re-run on the final build
(`l5_runs_final.txt`, the summary and "608 equal, 0 problems" above).

**Open**: the warning's place in a run's files (above); the lock_shim fix
is mk2's exporter's (a shim body or mesh), for the owner.

### V.0 - standalone, 2026-11-11

**Built.** Commits c6d95ad (the web app's source `git mv`'d from
`involve-py/ui/app` to `ui/`, `PROTOCOL.md` with it), 757eef3 (involve-py's
bookkeeping: its serve.py and e2e test point at `involve/ui`), 60003f5
(everything else here), e22a07f (the workspace's
`.github/workflows/involve.yml` removed; the workflow is now
`.github/workflows/ci.yml` here).

- *The reference set*: `reference/` (git-ignored; 2120 files, 2.9 GB: T,
  L5, V, the oracle dumps), its manifest `tests/reference_manifest.json`
  (size and sha256 of every file, each set's provenance) committed;
  `tools/check_reference.sh` checks a folder against it,
  `tools/pack_reference.sh` packs it reproducibly (sorted tar, zstd) to
  `out/involve-reference-<12 hex>.tar.zst` with a `.sha256`. One helper,
  `crates/testkit` (`involve_testkit::reference(what)`): `INVOLVE_REFERENCE`
  moves it, a missing set skips with a message naming the test, and
  `INVOLVE_REQUIRE_REFERENCE=1` turns the skip into a failure (the gate
  sets it).
- *The fast tier*: `tests/smoke/` (six runs: four T cases, the T faults,
  `r4_broken` with its meshes) and `crates/involve/tests/smoke.rs`, which
  runs each and compares to the bit. 3.9 MB, of which r4's coarse meshes
  are 3.4 MB (the drum alone 2.7 MB): the one scene in the set that
  exercises a refusal over real meshes. Open: a smaller mesh fixture if
  the size matters to the owner.
- *The physics assertions*: `crates/involve/tests/level_t.rs` (30 tests)
  and `level_5.rs` (42), against the binary (`involve run`; a scene run
  once per test binary and shared, `common::run_once`). Each assertion
  keeps the tolerance and derivation of its Python original; decisions:
  (1) the two `lock_shim` scenes run with `--no-check` (ruling 3 of V.F),
  every other scene plain `involve run`; (2) `test_5_2_step` runs an edited
  copy of the scene (its step set, mesh paths absolute) with
  `--duration 0.4` where Python stepped the model directly; (3) the drum's
  path (`drum_path`) is ported and checked against the frozen one to
  1e-12 m before it is used; (4) the 5.D sweep's limit is bisected on
  `design.json`'s 201-point grid as the Python did, and the test also
  holds |mu_mech - the Python crossing| < 1e-5; (5) runtime bounds are on
  wall time, as the originals; (6) the capstan's acceleration is compared
  only on the x1.01 (slipping) cases - the frozen value on the holding
  cases is null, and the Python test asserted "no slide" there, which is
  kept. `level_t` 1.4 s, `level_5` 51-100 s.
- *The e2e tests*: `ui/e2e/` under `@playwright/test` 1.63.0
  (`npm run e2e`; `CHROMIUM_PATH`, `INVOLVE_BIN`): `app.spec.ts` (7: each
  sample run plays, events on the timeline, section/opacity/hover, plays
  while streaming, the frame rate recorded) and `server.spec.ts` (15). The
  tests read `trajectory.npz` with their own reader (`support.ts`), so the
  server's answers are compared to the file, not to the server's reading
  of it; Python's `view_equals_reader` became an all-frames comparison.
  Two assertions changed in the port, both recorded: the mesh's default
  level of detail is fetched at `new URL(url, server)` (the summary's url
  is absolute; appending it to the base gave `//api/mesh` and the app's
  page); the 422 test matches the Rust reader's message (`involve_scene`,
  `found 99`) where Python matched its own reader's ("scene version 99").
  Run: 22 passed (`out/v1/V.0/e2e.txt`, `e2e_server.txt`); r4 plays at
  1.8 frames a second in this container's software GL, 2.4 ms of script a
  frame (recorded, not asserted, as before); cold start to a listing
  0.02 s (bound 3 s).
- *v_reference*: the frozen `/api/runs` bytes name the freeze's root both
  in `"roots"` and in each run's `"root"`; the test now substitutes the
  quoted root wherever it appears (it had replaced only the first form).
- *build*: `build.rs` bundles `ui/dist` (`INVOLVE_APP_DIST` overrides); a
  debug build without it warns and serves a placeholder, a release build
  panics naming `tools/build-app.sh`. `tools/release.sh` finds the folder
  inside a larger repository with `git rev-parse --show-prefix`, so it
  works before and after the split.
- *Wording*: every doc comment and message that named involve-py's files
  names this repository's (the Python engine's modules as "the Python
  engine's `involve/...`", the phase R specification as CHANGELOG.md);
  user-facing: the start check's refusal now says to start with
  `--no-check`, the CLI's usage tail names README.md and GOAL.md.
- LICENSE (the apache.org text), NOTICE, `rust-toolchain.toml` (1.93 with
  rustfmt, clippy), `.gitignore` (target, ui/node_modules, ui/dist,
  reference, out), README.md rewritten for someone who has never seen the
  workspace, `ui/README.md`, CHANGELOG.md (0.2.0 = phase R; Unreleased =
  V.F, V.0).
- *CI*: `.github/workflows/ci.yml` - fmt, clippy and the fast tier on
  every push; the app's build and unit tests; on `involve-v*` tags the four
  targets (static glibc Linux x86-64 and arm64, macOS arm64, Windows
  x86-64 with the static CRT), each checked for its links and run, then a
  release with `SHA256SUMS` and the packed reference set; weekly, the full
  tier and the e2e suite against the reference set fetched from the latest
  release. `actionlint` (nixpkgs) passes. **It has not run**: the folder
  is still inside the workspace repository (owner, 2026-11-10), so the
  row's "CI green on all four targets" is open until the remote is tied;
  its first failures are then V.0's to fix.

**Side by side** (Rust from `out/v1/V.0/level_t.txt` / `level_5.txt`;
Python from involve-py's INVOLVE-GOAL.md, levels T and 5):

| # | quantity | Rust | Python |
|---|---|---|---|
| 1 | hang stretch (down / oblique), error | 3.924000018337e-4 m, 1.834e-12 / 1.858e-12 | 3.924000018e-4 m, 1.83e-12 - 1.86e-12 |
| 2 | capstan ratio at 1.01x (deg/mu): 120/0.1, 120/0.3, 180/0.1, 180/0.3 = 540/0.1, 540/0.3 | 1.23298679, 1.87445609, 1.36910777, 2.56633240, 16.90202417 | the same digits |
| 3 | capstan acceleration, least / most | 0.032593 / 0.048995 m/s^2 | 0.032593 ... 0.048995 |
| 4 | tackle mu 0.2: rate, W / T_drum, T_d / T_f | 2.0007455, 1.5334881, 1.8744561 | the same |
| 5 | drum payout, pitch 0 / 1.2 mm | 0.075287380 / 0.075325511 m (error -7.7e-7) | 0.075287380 / 0.075325512 (7.7e-7) |
| 6 | stop force | 2.490500000 N | 2.49050001 |
| 7 | work: in, node, slide, balance | 0.059482201 J, 0.012446068, 0.045993576, 5.10e-4 | 0.05948220, 0.01244607, 0.04599358, 5.1e-4 |
| 8 | 5.3 frictionless give | 16.4836 mm against 17.3840 (-5.2 %) | 16.4836 against 17.3840 (-5.2 %) |
| 9 | cruise torque, retraction, cruise peak cord | 0.09778 N m (-5.5 %), -0.00647 (-9.2 %), 7.077 N (-3.0 %) | 0.09778 (-5.5 %), -0.00647 (-9.2 %), 7.077 (-3.0 %) |
| 10 | slack at L.turns, motor peak | 14.3227 mm (+1.7923 over 12.5304), 0.13770 N m (the limit) | 14.32 (+1.79 over 12.53), at its 0.1377 limit |

The last-digit differences (5: 1e-9 m; 6: 1e-8 N; the drum torque
0.017657483 against the record's 0.017657485 N m) are under 1e-8 relative
and far inside each test's tolerance; the Python table was written at
level T's rung, before later solver changes, and the frozen outputs the
Rust run reproduces to the bit are the later engine's - not traced
further.

**Gate** (`out/v1/V.0/gate2.txt`, `gate2.log`): `cargo fmt --all --check`
clean; `cargo clippy --all-targets -- -D warnings` clean (three findings in
the new tests fixed: a type alias for the run cache, `&Path`, the
elimination's row update by iterator); `INVOLVE_REQUIRE_REFERENCE=1 cargo
test --all` every suite ok, none skipped, 558 s wall (gate 1, 601 s, had
failed only on v_reference's root substitution). The fast tier with
`reference/` moved away: every suite ok (`out/v1/V.0/fast.log`).
`tools/check_reference.sh`: 2120 files, every sha256 equal
(`golden.txt`). No golden digest moved.

**Open**: CI's first run (needs the remote; owner); the smoke tier's 3.4 MB
of meshes (owner, if it matters); the frame rate in software GL is
recorded, not judged.

### Owner ruling after V.0, 2026-11-11: the golden digests are the binary's own

V.0's verifier found that after the split the gate (manifest + smoke) and
level_5's tolerance checks would not catch a moved L5 byte: `reference/L5`
holds the Python engine's files, which the binary matches only within
tolerance on 15 of 22 runs, and the binary's own L5 baseline (R.8's
digests) had not been carried into `involve/`. Ruling: the golden set is
Involve's own from V.F on (this document's "golden set" section), so its
digests belong in the repository. V.2 commits `tests/golden_digests.json`
- the release binary's sha256 of every output file of the 58 golden runs
(T1 34, T2 2, L5 22), summary.md with its wall time and CPU masked and the
scene path out of the npz meta, each with the run's command and the binary's
commit - and a full-tier test that runs all 58 and compares. Every later
rung's gate includes it. The Python files under `reference/` stay what they
are: the tolerance reference and the oracle data.

### Owner ruling during V.1, 2026-11-11: the VS Code extension is best effort

The owner: "The vscode extension specifically doesn't need to be completed
for the goal to be met, don't spend too much effort on it now." V.1's row
is amended: the containers, the commands and the viewer's handling of them
are the rung; the extension is committed as far as it got, with a README
stating its state, and is neither installed nor confirmed for the pass.
Opening an `.isim` from the explorer stays a wish for after v1.

### V.1 - one file per scene and per run, 2026-11-11

**Built.** Commits 811c238 (everything under `involve/`), edc26df (the
workspace's `.vscode/settings.json`: `*.isim` and `*.iscene` mapped to
`involve.viewer`, the one change outside this folder).

- *The format* (`crates/container`, its module docs the specification):
  a zip; `involve.json` first (`{format: "iscene"|"isim", version: 1,
  name, involve, refused}`, unknown fields refused); `scene.json` with every
  body's mesh rewritten to `meshes/<file name>` (`-2`, `-3` on a name
  collision); an `.isim` adds trajectory.npz, tendon.npz, events.csv and
  summary.md, or a refusal's events.csv and summary.md. Opening checks, in
  order: the zip, each member name (no `..`, `.`, empty component, leading
  `/`, backslash, `:`, NUL), duplicates, the manifest first and readable, a
  version this involve reads (a newer one refused as `.isim format version
  2 is newer than this involve (0.2.0) reads (version 1)`), the extension
  matching the format, scene.json, every mesh it names present, the outputs
  present, nothing else - each message names the file and the member.
  Writing is deterministic: members in a fixed order, every member deflated
  at level 6 (the npz members too: they are stored, not compressed, inside;
  r4_broken's 3.6 MB is 1.2 MB packed), dated 1980-01-01, mode 0644. A
  member is read on demand, size-checked against its directory entry.
- *The name*: the file stem, or the folder's name for a `scene.json`; an
  `involve.json` beside a packed folder's scene supplies it (so a folder
  unpacked from a container packs back to the same bytes); `--name`
  overrides.
- *Running a container*: into a hidden folder `.<name>.isim.<pid>.run`
  beside the output, then packed and the folder removed, so a failed run
  leaves no half-written `.isim`. The outputs are the folder run's bytes
  but where the scene's file is named: summary.md's title and `- scene:`
  line, and trajectory.npz's meta `scene` - the path the run was given.
  Read as "identical outputs" for the pass, since the path is the input's
  own name; V.2's golden digests already take the scene path out of the
  meta and mask the summary.
- *What cannot be packed*: an `.isim` needs tendon.npz, so the particle
  runs in the reference set (V's capstan and cascade, r4) have no `.isim`;
  the containers test uses the tendon runs (T1 stop and faults, T2
  r4_broken, V faults and mk2_cycle).
- *The viewer*: a root may be a container file; a folder's containers are
  listed beside its loose runs, hidden files skipped. A container is shown
  as the folder it unpacks to (`arm.isim` as `arm`, scene `arm/scene.json`),
  its id the container's path (`0/arm.isim`). Containers are kept open in
  a 16-entry LRU; meshes are cached keyed on the container's real path,
  size, mtime, the member and the budget. `ui/PROTOCOL.md` says so.
- *`involve serve`* now refuses a root that does not exist (it listed
  nothing before) and a file root that is not a container.
- *`involve view FILE`*: serves the file (a container as its only root; a
  loose scene from its folder) on a free loopback port and opens the
  browser (`xdg-open`/`gio open`, `open`, `start`; `--no-browser` or
  `INVOLVE_NO_BROWSER` skips it), printing the URL first.
- *A bug found in the app, fixed*: a scene alone whose fixed body names no
  `com` gets `com: null` from `/api/run` (the protocol's answer since the
  Python server); the app spread it and threw, drawing nothing - for a loose
  scene as for an `.iscene`. The app now takes the body frame's origin. New
  ui/e2e test `a scene alone draws its bodies` (the capstan scene, its fixed
  body's com removed): fails (never ready) on the old app, passes now.
- *The VS Code extension* (`vscode/`, best effort per the ruling below):
  a read-only custom editor `involve.viewer`, priority default; one shared
  `involve serve --port 0 --root FILE` per file, refcounted; the webview
  frames the server through `asExternalUri` (code-server's `/proxy/PORT/`;
  the proxy template drops the query, so the extension appends `?run=`).
  `enableScripts` must be on even for a frame-only webview: the frame
  inherits the webview's sandbox, and the first try drew nothing.
  Installed here with `env -u LD_LIBRARY_PATH
  /usr/lib/code-server/bin/code-server --install-extension
  vscode/involve-viewer.vsix`. Its e2e (`npm run e2e`) starts a code-server
  of its own with a fresh profile, workspace trust off and only this
  extension, double-clicks the file in the explorer and waits for a drawn
  run: `.isim` and `.iscene` both pass, 19 s each. Dev dependencies pinned
  exactly; `npm audit` reports 3 moderate findings, all through
  `@vscode/vsce`'s `glob` (packaging only, not shipped).
- *A side effect, cleaned up*: the first e2e tries drove the owner's
  running code-server (port 8080) and then a second one that handed its
  folder to it (`VSCODE_IPC_HOOK_CLI` inherited from the terminal); the
  workspace's terminal extension opened tmux clients on the owner's tmux
  server, 10 in all, each killed by name afterwards (the owner's own
  sessions untouched; `out/v1/V.1/tmux-before.txt` is the list before).
  The e2e now strips `VSCODE_*` from its code-server's environment and
  loads no other extension; the last runs added no tmux session.
- *Numbers*: the full tier 339 s (V.0: 558 s; the machine was quieter), 180
  tests; new: container 3 unit + 4 format, cli 1 unit, involve files 5 and
  one smoke test, viewer containers 2; ui/e2e 23 (8 app, 15 server); the
  extension's unit tests 5.
- *Open*: desktop VS Code, macOS and Windows not tried (the extension's
  README lists what was); fuzzing the reader is V.3's.

### V.2 - the golden digests, the style guide, the error policy, 2026-11-11

**Built.** Commits ae3edd1 (the digests), fa03d4d (`nix/dev.nix`, CI's
nightly rustfmt), 00a7ef8 (the reformat alone), 9096374 (the lints and
every site they found), 0fd1260 (exit statuses, the hook, the request
boundary, `CONTRIBUTING.md`). Nothing outside `involve/`.

- *The golden digests* (`tests/golden_digests.json`,
  `crates/involve/tests/golden.rs`): the 58 runs of the manifest's T1 (34),
  T2 (2) and L5 (22) sets, each run from the reference set's root by its
  relative path (`L5/cycle/scene.json`), so the scene path in the npz meta
  and summary.md is a constant and an npz's digest is the raw file's
  sha256; summary.md with its wall time and the route checks' CPU masked;
  the two `lock_shim` refusals with `--no-check` (V.F ruling 3); runs
  side by side, `--jobs` at most 8. Written with the release binary at
  74727b58ee58 (19.6 s of runs); the dev build gives the same 232 digests
  (28 s); every events.csv equals R.8's digests. `INVOLVE_GOLDEN_WRITE=1`
  rewrites the file, `INVOLVE_GOLDEN_BIN` names the binary. The npz meta
  also carries `involve: 0.2.0`: V.9's version bump moves every npz digest
  (a recorded move then, for the owner).
- *Style*: `rustfmt.toml` = edition 2024, `max_width = 100`,
  `imports_granularity = "Module"`, `format_macro_matchers`,
  `hex_literal_case = "Lower"` (the old `max_width = 120` and
  `use_small_heuristics = "Max"` dropped). Stable rustfmt ignores the
  nightly options, so the check runs a nightly rustfmt: `nix/dev.nix`
  (`rustfmt.override { asNightly = true; }`, rustfmt 1.8.0) here, CI
  `nightly-2025-12-04` (rustc 1.93.0-nightly, the same rustfmt 1.8.0;
  actionlint clean, not yet run by CI). The tree reformatted in one commit,
  75 files, no other change.
- *Lints* (`Cargo.toml` `[workspace.lints.clippy]`): `pedantic` denied
  (priority -1), and `wildcard_imports`, `unwrap_used`, `expect_used`,
  `panic`, `unreachable`, `todo`, `unimplemented`,
  `allow_attributes_without_reason` denied. `clippy.toml` exempts tests
  from the unwrap/expect/panic/indexing lints, turns off
  `unreadable_literal` for fractions (the reference numbers are quoted as
  printed) and adds NumPy, SciPy, OpenBLAS, LAPACK, CPython, FastAPI,
  OpenAPI to `doc-valid-idents`. The first pass found 1988 findings (1725
  with `clippy.toml`); `cargo clippy --fix` took the mechanical ones
  (`must_use` 196, doc backticks, `map_or`, ...), the rest fixed by hand or
  given an `#[expect(lint, reason = "...")]` at the function or statement:
  202 expects in library code (the most: `many_single_char_names` 93 - the
  formulas' symbols -, `cast_possible_truncation` 64, `cast_sign_loss` 31,
  `too_many_lines` 30, `cast_precision_loss` 29, `float_cmp` 28 - exact
  comparisons the Python makes -, `cast_possible_wrap` 19), 134 in tests.
  Crate-level allows removed (tendon, scene, geom tests); the one kind
  left is each integration test crate's `unwrap_used` / `expect_used` /
  `panic` / `unreachable` (a test helper outside `#[test]` is not exempted
  by `clippy.toml`). 75 `# Errors` and the `# Panics` sections written.
- *Not denied, decided*: `indexing_slicing` (over 1000 sites, nearly all in
  the numerics where an index is the derivation's own; the readers - STL,
  npz, zip, JSON - are V.3's fuzz targets, which is where an out-of-range
  index from input would show); `exhaustive_enums` / `#[non_exhaustive]`
  (no public type crosses a crate published to others: `publish = false`,
  one binary). The naming audit (`as_` / `to_` / `into_`, `new` /
  `from_` / `load`, no `get_`) found nothing to rename; `wrong_self_convention`
  is pedantic-clean.
- *The unwrap / expect / panic / unreachable sites* (the row's "~90"; 93
  in library code before the rung), classified:

  | Where | Was | Now |
  |---|---|---|
  | monitors `check.rs` deep particle lookup | `unwrap` | `if let` |
  | monitors `check.rs` crossing `best` | `expect` | kept: `#[expect]`, the loop runs at least once over a non-empty list |
  | monitors `route.rs` `wrap` / `drum` on the wrong node kind | `panic!` | kept: `#[expect(clippy::panic)]`, `cable_geometry` builds each branch's kind |
  | monitors `route.rs` `_ =>` arm, output `tendon.rs` field arm | `unreachable!` | kept: `#[expect]`, the match is over a fixed list built above |
  | scene `guides.rs` `o.get("kind")` | `unwrap` | `unwrap_or(&Json::Null)`: an unknown kind |
  | scene `json.rs` `hex4` | `unwrap` | `map_err` to the parse error (input) |
  | scene `json.rs` `shortest_digits` | `unwrap` | `pop` / `push`, no unwrap |
  | scene `json.rs` `split_exp` / `parse_digits` | `expect` | kept: std's `{:e}` output always has the shape |
  | scene `stl.rs` `read_binary` | `try_into().unwrap()` | `chunks_exact` |
  | viewer `meshes.rs` `binary_count_of`, `read_stl_bytes`, `decode`, `faces_of` | `try_into().unwrap()` (input) | `u32_le` / `f32_le` and `chunks_exact` |
  | viewer `npz.rs` `to_f64` / `to_i64` / `to_str` | `try_into().unwrap()` (input) | `as_chunks` |
  | viewer `traj.rs` field specs, `to_i64` / `to_f64` | `unwrap` (input) | `TrajectoryError` naming the file and field |
  | tendon `traj.rs` last tension | `unwrap` | let-chain |
  | viewer `app.rs` `with_run` / mesh, "validated" | `expect` | let-else returning the 422 |
  | viewer `app.rs` `com_of` negating an int | `-i` overflows on `i64::MIN` | `-(*i as f64)` |
  | viewer `decimate.rs` plane position, heap pop | `unwrap` | let-else `continue`, `PeekMut::pop` |
  | viewer `hausdorff.rs` thread join | `unwrap` | `resume_unwind` (a worker's panic is the bug it was) |
  | viewer `index.rs` save cache, LRU eviction, cache parent | `unwrap` | `if let` / let-else |
  | viewer mutexes (cache, LRU, index) | `lock().unwrap()` | `sync::lock_or_reset`: a poisoned lock resets its cache (`Index::reset` re-walks) |
  | container `read()` | `lock().unwrap()` | reopens the zip on poison |
  | viewer `npz.rs` `array()` reserve | a size from input | capped (`RESERVE_MAX`, 64 MB): a forged size cannot allocate |
  | viewer `paths.rs`, container `member_for` | `unwrap` on a name search | a bounded range `2..=taken.len()+2` (the pigeonhole) |
  | `build.rs` (cli, viewer), testkit `reference` / `scratch` | `expect` | kept: build scripts and test support, `# Panics` documented |

- *Exit statuses* (`involve --help`, README "Exit statuses and bugs",
  `crates/involve/tests/exit_codes.rs`): 0 done; 1 the run stopped (the
  step failed; frames written); 2 refused; 64 usage; **65** an input read
  and not valid (`EX_DATAERR`: a scene's field, JSON, a container, a mesh
  the scene names missing, a scene with no `tendons` section); 70 a bug;
  74 a file not opened, read or written, an output folder not made or not
  empty for `unpack`, a port not bound, no thread pool. 65 is beyond the
  row's six: without it a bad scene would be 1 (a run that stopped) or 74
  (an I/O error), and a script must tell those apart from the scene's own
  fault (for the owner: keep 65, or fold it into 2). `involve run`'s
  setup errors split by kind: the model not built (`SceneError`,
  `NotPorted`) 65, the first step failing (`TendonError`, `LinAlgError`)
  1. `involve serve --root FILE` that is not a container is now 64 (an
  argument), a root not there 74. The exit-1 test turns
  `T1/drum_p1.2mm`'s drum the other way (-40 rad over 0.45 s): it winds the
  cord in and stops at t = 0.316 s, `the step does not converge`.
- *The hook* (`involve_cli::install_panic_hook`, installed first in
  `main`): on stderr only, "this is a bug in Involve, not a fault of the
  scene or the command line", version, commit, target, the command line,
  the panic message and `file:line:col`, and where to report; exit 70 from
  any thread (a run on a pool thread ends the process too). `main` no
  longer holds stdout and stderr locked for the whole command: with the
  lock held, a pool thread's hook would wait on stderr for ever. Tested by
  the hidden `involve version --panic-for-test`. **Where to report**: the
  workspace has no `repository` in Cargo.toml and no git remote, so the
  report points at README.md's "Reporting a bug"; once the owner sets
  `repository`, the hook names it (`CARGO_PKG_REPOSITORY`).
- *The request boundary*: the viewer's `respond` is one of the two
  `catch_unwind`s in Involve, the other the GPU probe's (third pass and
  the ruling below; the guide lets a panic end the process; a
  long-running server is the exception it allows, defense in depth). A
  thread-local tells the hook it is inside a request: it prints the report
  and returns, the request answers 500 naming the request, the server goes
  on. Tested with `INVOLVE_TEST_PANIC=1` and `/api/__panic_for_test`: 500,
  then `/api/runs` 200, then 500 again.
- *Messages*: every failure in `exit_codes.rs` asks that the message names
  its file (and, for a scene, the field: `scenario.duration: expected a
  number; found "long"`); the viewer's messages were already tested per
  request and parameter (R.7's frozen responses).
- *Found*: an STL that is not one (20 bytes of text) reads as an empty
  mesh, so the start checks refuse the guide on it (2) instead of an error
  naming the file (65) - the Python engine's behaviour, kept here for the
  goldens' sake; V.3's input validation is the place to refuse it.
- *Numbers*: the full tier 318 s (`INVOLVE_REQUIRE_REFERENCE=1`), 189
  tests, every suite ok (level_t 30, level_5 42, golden 1, exit_codes 8);
  `tools/check_reference.sh`: 2120 files, every sha256 equal.
- *Open*: CI's nightly rustfmt job unrun (needs the remote); the
  `repository` URL (owner); 65 (owner); V.9's version byte in the npz
  meta; `indexing_slicing` for the readers, with V.3.

### V.2, second pass - what the verifier found, 2026-11-11

The first pass was rejected: two panics reachable from input, one of
them past the hook.  Fixed, and the class each belongs to audited.

- *A non-UTF-8 argument* (`involve check $'\xff.json'`): `main` read
  `std::env::args()`, which panics on one; the hook read it again inside
  the panic and the process aborted (134, no report).  `main` now hands
  `std::env::args_os()` to `involve_cli::main_os`, which refuses an
  argument that is not UTF-8 by its place and its lossy text (64: paths,
  flags and scene files are UTF-8 throughout; a scene names its meshes in
  JSON).  The hook reads `args_os()` lossily and asks the viewer's
  thread-local with `try_with`: nothing in it can panic.  The other
  `env::var` reads: `INVOLVE_UI_PORT` not UTF-8 is now 64 (was the default
  port, silently); the rest are `var_os` or build scripts.
- *Integer overflow from a scene field* (`bodies[0].guides[0].u0 = 1e308`:
  `count()`'s `ceil(x) as i64 + 1` overflowed - a panic in the checked
  dev/test build, a silent wrap to `n0` samples in release).  The audit
  of every float-to-integer cast followed by arithmetic (231 `as` casts
  to an integer outside tests, read one by one) found three on input:
  `guides::count` (every guide's sampling), the route check's interval
  count in `route.rs` `through`, and `check::resample`'s particle count
  (`n + 1`).  `guides::count` now returns `None` above `MAX_COUNT` = 2^32
  (+inf included) and is bit-for-bit the old formula below it (x <= 0 or
  NaN gives `max(n0, 1)`, as the saturating cast did; unit-tested).
  `sample` refuses such a guide by name (65: "SCENE: bodies[0](A).guides[0](land):
  its extent at the step 3e-4 m asks for inf samples along one
  direction"); `resample` refuses a cable more than 2^32 spacings long
  (65, naming the cable and `solver.spacing`); `through`, which runs
  mid-run and has no error path, reckons an interval it cannot count
  as deeper than 4 radii (the value it gives a point with no face in
  reach) - only an infinite span or a 1e-300 m cord gets there.  2^32 is
  the integer bound, not a memory cap: a guide asking for 2^31 samples
  still runs out of memory (an allocation abort, 134), which is V.4's cap
  with the dense resampling finding of V.F.  The other casts: indices
  and counts of the model's own arrays, saturating casts with no
  arithmetic after them, or JSON integers range-checked first
  (`read.rs`'s `|x| < 9e15`).
- *The viewer's readers, the same class*: `npz::parse_npy` multiplied the
  header's shape out unchecked (a forged `(2^32, 2^32, 16)` overflowed);
  now `checked_mul` and "shape ... is too large".  A trajectory's meta
  cable ranges summed unchecked and could point past the fields their
  shape is checked against; now a saturating sum, and a range beyond the
  total refused naming the file and the cable.  Both inside the request
  boundary already (a 500, the server on), now an error by name instead.
- *Standard output not writable* (`involve check s.json > /dev/full` was
  0): `main_os` wraps stdout in a writer that keeps the first error; a 0
  becomes 74 with "standard output could not be written: ..." on stderr,
  a failed command keeps its own status.  A *closed* stdout (`>&-`) is
  still 0: Rust's stdout treats EBADF as a sink by design.
- *A mesh that is a folder*: was 65 with its path twice.  `StlError` and
  `CheckError` now carry a cause (`stl::Cause::{Data, Io}`): a mesh the
  system would not read is 74, bytes that are not a mesh 65; the path once
  (the error names its file; the label only when it has none).
- *Every start-check error names the scene file* (`involve check:
  SCENE: ...`), the `design_check: true` refusal included; a guide by its
  place in the file as the scene reader names a field
  (`bodies[0](A).guides[0](land)`).
- *Wildcard imports*: `rayon::prelude::*` replaced by the three traits by
  name; the five test crates' `use common::*` by the names each uses.
  None left (`grep '::\*;'` outside `use super::*` finds nothing).
- *Tests added*: exit_codes `exit_64_an_argument_that_is_not_utf8`
  (check, run, version with `a\xff.json`); in `exit_65` the u0 = 1e308
  scene (check and run: 65, the scene file, `bodies[0](A).guides[0](land)`) and
  the design check naming the scene file; in `exit_74` the mesh folder
  (74, path once) and stdout to `/dev/full` (version, --help, check: 74);
  `guides::tests` the count's formula and bound; `npz::tests` the forged
  shape.
- *Re-checked*: the verifier's sweep (`out/v1/V.2/verify/
  mutate_scenes.py`, with -1e308 and 1e-300 added to its values, over
  the four T1 smoke scenes): 14,982 check and run invocations, no 70,
  no signal, every 65 naming the scene file; the codes 0, 1, 2, 65 and
  74 (a `mesh` of "" is the scene's folder: 74); 51 runs past the 10 s
  timeout, all of them a body or node position of 1e308, an
  `output_rate` of 1e308 or a `tendons.settings.step` of -1, -1e308 or
  1e-300 - a run that does not end, V.4's progress and caps (a step that
  is not > 0 is also V.3's input validation).  The malformed-input script:
  every case 0, 2, 64, 65 or 74; none 70 or a signal (`--duration 1e300`
  runs until killed: V.4's progress and caps).
- *Not changed*: a binary or ASCII STL that is damaged still reads as an
  empty or partial mesh and the guide on it is refused (2), as the Python
  engine did; V.3's input validation.  `indexing_slicing` stays
  undenied (first pass's decision); the readers are V.3's fuzz targets.
- *Numbers*: the gate (`out/v1/V.2/gate2.sh`, `nix/dev.nix`): fmt,
  clippy (both feature sets) clean; `tools/check_reference.sh` 2120
  files, every sha256 equal; `INVOLVE_REQUIRE_REFERENCE=1 cargo test
  --all` 42 suites ok, 192 tests (189 + 3: exit_codes 9, guides 1, npz
  1), golden 1 passed - the 232 digests unchanged.  765 s wall including
  the compile, under the 15-minute budget but over the first pass's
  318 s: the machine's load average was 65 on 20 cores during it (golden
  62 s against 28 s, level_5 60 s against 27 s, v_reference 523 s
  against 218 s); v_reference alone afterwards 443 s with the load at
  23 - 38 and nothing else of ours running (a host neighbour's; the
  viewer's changes here are three constant-time checks on open).  For
  the owner if the budget matters: the gate's time is the host's load.

### V.2, third pass - what the verifier found, 2026-11-11

The second pass was rejected: a panic still reachable from a file passed
between people, and a second `catch_unwind` the record did not count.

- *A forged trajectory meta* (in an `.isim`, served by `involve view` or
  `serve`): the second pass bounded each cable range by `n`, but `n` was
  the (saturating) sum of those same ranges, so it bounded nothing a
  forger controls.  `cables[0].end = 2^62` overflowed `12 * m` in
  `frames::record_bytes` (a checked-build panic, caught at the request
  boundary as a 500 with the bug report); `2170205185142300184` with three
  bodies wrapped the record size to exactly 0 in the release build, and
  `MAX_CHUNK_BYTES / rec` divided by it.  Fixed three ways, each
  sufficient for its own path:
  - `TrajectoryView::open` sums the ranges with `checked_add` (refused by
    name on overflow), keeps the range-within-total check, and then reads
    the *headers* of the `x`, `tension` and `ctype` members (new
    `Npz::header`: the 10-12 byte prefix and the header, at most 1 MiB,
    never the data) and refuses a file whose particle dimension is not the
    meta's total: "FILE: field x is float64 (41, 2, 3): not the
    4611686018427387904 particles of the meta's cables" (422).  A member
    that is missing or whose header cannot be read is left to the field's
    own load, which refuses it by name as before.  So every range the
    frames slice is within a field the header sizes, and the load checks
    the data against that shape.
  - `record_bytes` returns `Option` (`checked_mul` / `checked_add`); the
    two callers (`/api/run`'s `record_bytes` and `chunk_frames`,
    `/api/frames`' chunk sizing) go through `app::sized`, which refuses
    `None` or 0 naming the trajectory (422), so no division by a wrapped
    size is possible.
  - The other meta-derived sizes, re-audited: `nb` is the length of a
    list in memory and every slice by it is of a field whose shape
    `(T, nb, ...)` the load checked; frame indices are bounded by `t`'s
    length, which every field's first dimension is checked against; the
    chunk's frame count by `MAX_CHUNK_BYTES / rec` and the trajectory's
    length; `points` in `/api/run` (`end - start` of the meta) is within
    the checked total.  `parse_npy` shares its header parser with
    `Npz::header` (no change to what it accepts).
  - Tested: `crates/viewer/tests/forged.rs` forges T1/stop's meta three
    ways (2^62; 2170205185142300184; the honest end + 1, one particle
    more than the fields hold), serves each from its folder and from its
    packed `.isim`, and asks `/api/run` and `/api/frames`: 422 naming the
    trajectory, every time.  Against the second pass's viewer the same
    test fails with the verifier's panic ("attempt to multiply with
    overflow", `frames.rs:39:27`).  `frames::tests` asserts the
    overflowing sizes are `None`.  By hand on the release build
    (`out/v1/V.2/rel3/`): both forged `.isim`s answer 422 under `serve`,
    `/api/runs` 200, no bug report on stderr.
- *The GPU probe's `catch_unwind`*: the owner's ruling above (it stays,
  a second boundary).  `gpu.rs` marks its probe thread in a thread-local
  (`gpu::in_probe`, read with `try_with` as `in_handler` is); the hook
  returns at once on that thread, printing nothing, and the panic unwinds
  to the probe's `catch_unwind`, which reports "none, CPU (the driver
  probe failed: ...)" and the command exits 0, as R.8 designed.  A hidden
  `INVOLVE_TEST_GPU_PANIC` makes the probe panic on purpose; `version.rs`
  `a_driver_that_panics_is_reported_as_none` runs it end to end (exit 0,
  the line, no bug report).  The record above, `CONTRIBUTING.md` and the
  comment at `server.rs`'s boundary now say two boundaries and name both.
- *Numbers*: the gate (`out/v1/V.2/gate3.sh`, `nix/dev.nix`, output
  `gate3.txt`): fmt 0, clippy 0 (default features) and 0
  (`--no-default-features`); `tools/check_reference.sh` "2120 files,
  every sha256 equal"; `INVOLVE_REQUIRE_REFERENCE=1 cargo test --all`
  43 suites ok, 194 tests (192 + forged 1 + version 1); golden 1 passed
  in 54.4 s - the 232 digests unchanged; v_reference 334.7 s;
  exit_codes 9.  Wall 560 s including the compile (load average 22-39).
  `tests/runtimes.csv`'s V.2 row is now `V.2,560,ae9544d`: the first
  pass's `318,0fd1260` was a gate the rung did not pass.

### Ruling during V.2, 2026-11-11: exit 65 stays

V.2 added exit 65 (`EX_DATAERR`) for an input that was read and is not
valid - bad JSON, a bad field, a damaged container, a mesh the scene names
that is missing - beyond the six statuses the row listed. It stays: 2 means
the scene is valid and a start check refused it on the geometry, 65 means
the input itself is wrong, and a script wants to tell them apart. The
list in `--help` and the README is the seven.

### Ruling during V.2, 2026-11-11: the GPU probe's `catch_unwind` stays

The second pass's verifier found a second `catch_unwind`, around the GPU
probe (`crates/cli/src/gpu.rs`): R.8 designed `involve version` so that a
driver that panics reports `none` with the message and the command
succeeds. The V.2 panic hook defeated it: it runs before the unwind, sees
no request in progress, and exits 70. Ruling: the probe's boundary is the
same kind as the viewer's request boundary - a wall around code Involve
does not own (a GPU driver there, a request's handling here), the
exception the style guide allows - and it stays. The hook recognises the
probe thread (as `in_handler` marks a request) and returns, so the probe's
`none` stands; a panic anywhere else still exits 70. The record and
`CONTRIBUTING.md` say two boundaries, and name both.

### V.3 - inputs refused by name, the readers fuzzed, 2026-11-11

**Built.** Commits 281d46d (the rules, the fixes, the fuzz crate and
its corpus) and this record. Nothing outside `involve/`.

- *Where the rules live*: `crates/scene/src/validate.rs`,
  `Scene::validate()`, run after `Scene::parse` and before anything is
  built; `Scene::load_valid(path)` is the two together, and every entry
  point that takes a scene from someone else calls it: the CLI's
  `load_scene` (`run`, `check`), `pack` (`scene_members_of_file`),
  `Container::scene()` (`.iscene` / `.isim` for every command) and the
  viewer's `App::load_scene`. The reader itself is unchanged: it stays
  the format's faithful reading (the frozen outputs depend on what it
  accepts and how), and the rules are one place a reader of the code can
  find every bound. Three passes, each stopping at the first refusal:
  every number in the document finite (a walk of the whole JSON, so a
  NaN in a field the model ignores is refused too); the structure (at
  least one body; unique body names, particle cable names and tendon
  cable names; one tendon joint entry a body; drives' and loads' bodies
  present; a particle cable of at least two points; no joint parent
  chain a cycle, the cycle printed: "the chain B -> A -> B"); then each
  quantity's range. The reader's own refusals (a tendon cable with fewer
  than two nodes, a node, stop or guide naming what is not there, EA not
  > 0, ...) are kept and come first. A message is the field's path as
  the reader names it, what is expected (the `Limit`'s words and bound),
  and what was found printed as Python's `repr` prints it.
- *The bounds* (`validate::LIMITS`, 45 of them, each with its reason in
  the source): wide enough that every scene of the reference set (the
  oracle's scene files and every run's `scene.json`: the test counts over
  900) and the smoke subset passes with orders of magnitude to spare
  (`every_reference_scene_passes_the_rules`), narrow enough that the
  overflows and runs-for-ever V.2's sweep found (a position or an output
  rate of 1e308, a step of 1e-300 or -1) are refused at load. A bound is
  not a physics check: the start checks still judge the geometry.

  | Limit | Quantity | Admits | Why |
  |---|---|---|---|
| `LENGTH` | a coordinate | >= -1e3, <= 1e3 m (each component) | a maker's mechanism is under a few metres (the golden set's largest coordinate is 2 m); 1 km keeps every squared distance and every count of samples along a length far from overflow (V.2 found a position of 1e308 running for ever) |
| `MASS` | a mass | >= 1e-6, <= 1e4 kg | 1 mg to 10 t (the golden set: 1.7 g to 1.7 kg); zero or negative has no inertia to step, and past these the joint's equations against a cord's stiffness are a units slip that halves the step without end |
| `DENSITY` | a density | >= 1.0, <= 1e5 kg/m^3 | air is 1.2 and osmium 22,590 (the golden set: 1000 to 7850); outside, the mass the mesh gives is the slip rule MASS refuses |
| `INERTIA` | an inertia's diagonal | >= 1e-15, <= 1e4 kg m^2 | a 1 mg body 30 micrometres across to a 10 t body 2 m across (the golden set's least is 3.4e-8); zero or negative is not a body's |
| `INERTIA_OFF` | an inertia's product | >= -1e4, <= 1e4 kg m^2 | no larger than the largest diagonal INERTIA allows |
| `DIRECTION` | a direction's length | >= 1e-6, <= 1e6  | it is made unit; zero has no direction, and a length past these loses its digits when squared |
| `QUATERNION` | a quaternion's length | >= 0.5, <= 2.0  | it is normalised, so it need not be exactly unit (four rounded digits are not), but zero is no rotation and a length far from 1 is a component dropped or doubled |
| `DIAMETER` | a cord's diameter | >= 1e-6, <= 0.1 m | a micrometre fibre to a 10 cm rope (the golden set: 0.36 to 1 mm) |
| `EA` | an axial stiffness EA | >= 1e-3, <= 1e9 N | a thread of rubber to a 70 mm steel bar (the golden set: 2000 to 10000 N); zero or negative is a cord that does not pull |
| `CORD_DENSITY` | a cord's density | >= 1.0, <= 1e5 kg/m^3 | as DENSITY (the golden set: 485 to 970) |
| `DAMPING` | a cord's damping | >= 0.0, <= 10.0 s | a time constant: the golden set's is 3 to 13 ms; negative damping adds energy |
| `TENSION` | a tension | >= 0.0, <= 1e7 N | a cord pulls, never pushes (the golden set's largest is 222 N); 10 MN is a crane's |
| `BREAK_LOAD` | a breaking load | > 0.0, <= 1e7 N | as TENSION, and zero would judge every tension an overload |
| `SAFETY_FACTOR` | a safety factor | > 0.0, <= 1e3  | the limit is the breaking load over it (the golden set: 1 to 3); zero divides by zero |
| `RADIUS` | a radius | >= 1e-6, <= 1e3 m | positive (a radius of zero has no wrap); 1 km as LENGTH (the golden set: 0.72 to 12.5 mm) |
| `TURNS` | whole turns | >= 0.0, <= 1e4  | a count; the golden set's most is 7, and the capstan's exp(mu theta) overflows near 1e4 turns at mu 0.01 |
| `WOUND` | a wound length | >= 0.0, <= 1e4 m | what is on the drum (the golden set's most is 81 m of turns); negative is not wound |
| `ANGLE` | an angle | >= -1e4, <= 1e4 rad | 1600 turns either way; past that a double's angle has lost its millimetres at a drum's radius |
| `MU` | a friction coefficient | >= 0.0, <= 100.0  | negative friction drives; the golden set's friction table holds 10 as 'does not slip', and 100 is past any exp(mu theta) a wrap can reach |
| `DRAG` | a drag | >= 0.0, <= 1e6 N or N m | a Coulomb drag opposes motion (the golden set: 0.01 to 1) |
| `STEP` | a step | >= 1e-7, <= 1.0 s | the golden set's are 50 us to 1 ms, and a step is halved where it fails; below 0.1 us a one-second run is ten million steps before any halving (V.2 found 1e-300 running for ever), and over 1 s no motion of a mechanism is resolved |
| `DURATION` | a duration | > 0.0, <= 3600.0 s | a stroke is seconds (the golden set's longest is 16.25 s); an hour at the default 1 ms step is 3.6 million steps, and every frame is kept in memory until the files are written |
| `OUTPUT_RATE` | an output rate | > 0.0, <= 1e6 frames/s | frames a second (the golden set: 100 to 200,000); zero has no frames |
| `NEWTON_TOL` | a Newton tolerance | > 0.0, <= 1e3 N or N m | a residual force (the golden set: 2.8e-7 to 6.7e-6); zero is never reached |
| `ITERATIONS` | an iteration count | >= 1.0, <= 1e6  | at least one (the golden set: 2 to 40) |
| `COUNT` | a count | >= 0.0, <= 1e9  | not negative (the golden set's most is 400) |
| `TIME` | a time | >= 0.0, <= 3600.0 s | as DURATION; not negative |
| `SPACING` | a spacing | >= 1e-7, <= 1.0 m | the golden set's are 90 um to 61 mm; the cord is resampled at it (V.2 bounds the count at 2^32, this keeps it near what memory holds) |
| `SMALL_LENGTH` | a distance | >= 0.0, <= 1.0 m | not negative; the golden set's are 1 um to 37 mm |
| `DEFLECTION` | a mesh deflection | >= 1e-9, <= 1e-2 m | an STL holds float32: at 0.1 m from its origin a coordinate's last digit is 7e-9 m, so a deflection under 1 nm cannot be what the mesh was made at; the guides' samples are spaced by it (the golden set: 0.5 to 1 um) |
| `MIN_WALL` | a wall thickness | > 0.0, <= 1.0 m | positive (the golden set: 0.5 mm) |
| `GRAVITY` | gravity | >= -1e3, <= 1e3 m/s^2 (each component) | 100 g either way (the golden set: 9.81) |
| `FORCE` | a force | >= -1e7, <= 1e7 N (each component) | as TENSION (the golden set's largest is 30 N) |
| `TABLE_TIME` | a table's time | >= -3600.0, <= 3600.0 s | as DURATION |
| `DRIVE_VALUE` | a drive's angle, position or speed | >= -1e4, <= 1e4 rad, m, rad/s or m/s | as ANGLE (the golden set's largest is 72 rad) |
| `DUTY` | a duty | >= -1.0, <= 1.0  | the share of the supply the motor is given, signed: -1 to 1 by definition |
| `TORQUE` | a torque | > 0.0, <= 1e6 N m | positive (the golden set: 0.13 to 0.29 N m) |
| `SPEED` | a no-load speed | > 0.0, <= 1e5 rad/s | positive; 1e5 rad/s is a million rpm (the golden set: 65 rad/s) |
| `CURRENT` | a current | >= 0.0, <= 1e4 A | not negative |
| `FRACTION` | a fraction | > 0.0, <= 1.0  | a share of the no-load speed (the golden set: 0.05) |
| `GUIDE` | a guide's number | >= -1e3, <= 1e3 m, rad or a direction's component | as LENGTH; an angle span past 1000 rad is 160 turns, and every guide is sampled along its extent (the golden set's largest is 8.3 rad) |
| `SLACK` | a slack | >= 0.0, <= 1e3 m | a length of cord laid loose; negative is a pretension, which has its own field |
| `BEARING` | a bearing radius | >= 0.0, <= 1e3 m | zero (no bearing, the default) or the bearing's radius |
| `DUTY_CAP` | a duty cap | >= 0.0, <= 1e3  | the reader requires >= 0; the golden set's caps go to 143 (a cap over 1 never binds) |
| `DAMPING_RATE` | a damping rate | >= 0.0, <= 1e6 1/s | not negative (the golden set: 0 to 1000) |

- *The table of refusals* (`crates/scene/tests/validate.rs`, the
  messages as `involve check` prints them after `FILE: `; T1/stop's
  smoke scene with one field changed):

  | Field = value | Message |
  |---|---|
  | `bodies[1].mass` = `NaN` | bodies[1](B).mass: expected a finite number (NaN, Infinity and numbers past 1.8e308 such as 1e999 are not quantities); found NaN (not a finite number) |
  | `bodies[1].mass` = `Infinity` | bodies[1](B).mass: expected a finite number (NaN, Infinity and numbers past 1.8e308 such as 1e999 are not quantities); found Infinity (not a finite number) |
  | `bodies[1].mass` = `-Infinity` | bodies[1](B).mass: expected a finite number (NaN, Infinity and numbers past 1.8e308 such as 1e999 are not quantities); found -Infinity (not a finite number) |
  | `bodies[1].mass` = `1e999` | bodies[1](B).mass: expected a finite number (NaN, Infinity and numbers past 1.8e308 such as 1e999 are not quantities); found Infinity (not a finite number) |
  | `bodies[1].position[2]` = `NaN` | bodies[1](B).position[2]: expected a finite number (NaN, Infinity and numbers past 1.8e308 such as 1e999 are not quantities); found NaN (not a finite number) |
  | `scenario.duration` = `Infinity` | scenario.duration: expected a finite number (NaN, Infinity and numbers past 1.8e308 such as 1e999 are not quantities); found Infinity (not a finite number) |
  | `tendons.cables[0].EA` = `NaN` | tendons.cables[0](tether).EA: expected EA > 0; found NaN |
  | `bodies[1].mass` = `0` | bodies[1](B).mass: expected a mass >= 1e-6 and <= 10000 kg; found 0.0 |
  | `bodies[1].mass` = `-1.0` | bodies[1](B).mass: expected a mass >= 1e-6 and <= 10000 kg; found -1.0 |
  | `bodies[1].inertia` = `[[-1e-6, 0, 0], [0, 1e-6, 0], [0, 0, 1e-6]]` | bodies[1](B).inertia[0][0]: expected an inertia's diagonal >= 1e-15 and <= 10000 kg m^2; found -1e-06 |
  | `bodies[1].inertia` = `[[0, 0, 0], [0, 0, 0], [0, 0, 0]]` | bodies[1](B).inertia[0][0]: expected an inertia's diagonal >= 1e-15 and <= 10000 kg m^2; found 0.0 |
  | `tendons.cables[0].diameter` = `1e-9` | tendons.cables[0](tether).diameter: expected a cord's diameter >= 1e-6 and <= 0.1 m; found 1e-09 |
  | `scenario.duration` = `0` | scenario.duration: expected a duration > 0 and <= 3600 s; found 0.0 |
  | `scenario.duration` = `-0.5` | scenario.duration: expected a duration > 0 and <= 3600 s; found -0.5 |
  | `scenario.output_rate` = `0` | scenario.output_rate: expected an output rate > 0 and <= 1e6 frames/s; found 0.0 |
  | `scenario.output_rate` = `-100` | scenario.output_rate: expected an output rate > 0 and <= 1e6 frames/s; found -100.0 |
  | `tendons.settings.step` = `0.0` | tendons.settings.step: expected a step >= 1e-7 and <= 1 s; found 0.0 |
  | `tendons.settings.step` = `-0.001` | tendons.settings.step: expected a step >= 1e-7 and <= 1 s; found -0.001 |
  | `tendons.cables[0].damping` = `-0.01` | tendons.cables[0](tether).damping: expected a cord's damping >= 0 and <= 10 s; found -0.01 |
  | `tendons.cables[0].slack` = `-0.01` | tendons.cables[0](tether).slack: expected a slack >= 0 and <= 1000 m; found -0.01 |
  | `tendons.joints` = `[{"body": "B", "mu": -0.1}]` | tendons.joints[0](B).mu: expected a friction coefficient >= 0 and <= 100; found -0.1 |
  | `mesh_deflection` = `1e-12` | mesh_deflection: expected a mesh deflection >= 1e-9 and <= 0.01 m; found 1e-12 |
  | `bodies[1].mass` = `1e30` | bodies[1](B).mass: expected a mass >= 1e-6 and <= 10000 kg; found 1e+30 |
  | `tendons.settings.step` = `1e-30` | tendons.settings.step: expected a step >= 1e-7 and <= 1 s; found 1e-30 |
  | `bodies[1].position[0]` = `1e308` | bodies[1](B).position[0]: expected a coordinate >= -1000 and <= 1000 m (each component); found 1e+308 |
  | `scenario.duration` = `1e300` | scenario.duration: expected a duration > 0 and <= 3600 s; found 1e+300 |
  | `scenario.output_rate` = `1e308` | scenario.output_rate: expected an output rate > 0 and <= 1e6 frames/s; found 1e+308 |
  | `tendons.cables[0].EA` = `1e300` | tendons.cables[0](tether).EA: expected an axial stiffness EA >= 1e-3 and <= 1e9 N; found 1e+300 |
  | `scenario.gravity[2]` = `-1e6` | scenario.gravity[2]: expected gravity >= -1000 and <= 1000 m/s^2 (each component); found -1000000.0 |
  | `bodies[1].quaternion` = `[0, 0, 0, 0]` | bodies[1](B).quaternion: expected a quaternion's length >= 0.5 and <= 2; found [0.0, 0.0, 0.0, 0.0] (length 0.0) |
  | `bodies[1].axis` = `[0, 0, 0]` | bodies[1](B).axis: expected a direction's length >= 1e-6 and <= 1e6; found [0.0, 0.0, 0.0] (length 0.0) |
  | `bodies[1].axis` = `[1e-300, 0, 0]` | bodies[1](B).axis: expected a direction's length >= 1e-6 and <= 1e6; found [1e-300, 0.0, 0.0] (length 0.0) |

  The structure (`the_structure_refused_by_name`, the same scene):

  | Case | Message |
  |---|---|
  | no bodies | bodies: expected at least one body (a scene with nothing in it has nothing to run); found no bodies |
  | a second body named B | bodies[3](B).name: expected a name no other body has (nodes, joints, drives and stops name bodies); found "B", the name of an earlier body |
  | a tendon cable of one node | tendons.cables[0](tether).nodes: expected a route of at least two nodes; found 1 node(s) |
  | a second cable named tether | tendons.cables[1](tether).name: expected a name no other tendon cable has (events and the viewer name cables); found "tether", the name of an earlier cable |
  | a joint's parent missing | tendons.joints[0](B).parent: expected the name of a body of the scene; found "Z" |
  | a joint its own parent | tendons.joints[0](B).parent: expected a parent chain that ends (a body cannot slide on itself, directly or round a cycle); found the chain B -> B |
  | a parent cycle | tendons.joints[0](B).parent: ... found the chain B -> A -> B |
  | two joints for B | tendons.joints[1](B).body: expected one joint entry for each body; found "B", a body an earlier joint already names |
  | a stop, a node, a load, a drive naming body Z | scenario.stops[0].body_a / tendons.cables[0](tether).nodes[0](Z).body / scenario.loads[0](Z).body / drives[0](Z).body: expected the name of a body of the scene; found "Z" |

  The meshes (`stl::tests::the_valid_reader_refuses_what_is_not_a_mesh`;
  `involve check` prints `SCENE: MESH: ` before each) and the viewer's
  files:

  | Input | Message |
  |---|---|
  | 20 bytes of text | not an STL: 20 bytes, too short for a binary STL's header, and no ASCII `solid` ... `endsolid` with a facet |
  | a binary header claiming 1e9 facets | not an STL: neither binary (its header claims 1000000000 facets, which is 84 + 50 x 1000000000 = 50000000084 bytes; the file has 684) nor ASCII (no `solid` ... `endsolid` with a facet) |
  | a binary STL of 0 facets | a binary STL with no facets (its header's count is 0) |
  | a NaN vertex, binary / ASCII | facet 0's vertex 0 has a coordinate that is not finite (NaN) / ASCII STL: solid 0's vertex 2 is not finite ([NaN, 1.0, 0.0]) |
  | a coordinate of 1e7 m | facet 0's vertex 0 has a coordinate of 1e7, past the 1e6 a mesh may reach |
  | more than 1e7 facets | a binary STL of N facets: more than the 10000000 a mesh may have |
  | (viewer) an npz member shorter than its header | truncated .npy data: its header's shape (1000000,) of <f8 asks for 8000000 bytes, the member holds 16 (422) |
  | (viewer) an `events.csv` time that is not a number | row 3: the time 'x' is not a finite number (could not convert string to float: 'x') (422, was a bare 500) |
  | (viewer) an `events.csv` without `time` / `kind` | row 2: no `time` field (KeyError: 'time'; the header is '...') (422) |
  | `--duration 1e300` / `0` | --duration needs a time in seconds: a duration > 0 and <= 3600 s (64) |

  IVM1 and IVF1 counts: IVM1's decoder (the mesh cache) already checked
  its counts against its length; the `ivm1` target found nothing. IVF1
  has no decoder in Involve; its sizes come from a trajectory's meta,
  which V.2's third pass bounds by the members' headers (`forged.rs`).
- *A mesh*: `stl::read_stl_valid` (and `load_stl_valid`) is the reader
  for a scene's meshes (`Scene::load_mesh`); `read_stl`, trimesh's
  faithful reading, stays for what reads it as the Python did. Refused:
  bytes that are neither a binary STL of the size its count gives nor an
  ASCII one with a facet, no facets, a coordinate not finite or past
  `MAX_COORDINATE` = 1e6 (a mesh in metres or millimetres is far inside;
  1e35 made the viewer's decimation take 10 s), more than `MAX_FACES` =
  1e7 facets (500 MB of binary STL; the largest of the reference set is
  r4's drum, 55k). V.2's "a damaged STL reads as an empty mesh and the
  guide on it is refused (2)" is now 65 naming the file. The viewer's
  own reader (`meshes::read_stl_bytes`) has the same rules.
- *`exit_codes.rs`, one expectation moved*: V.2's second pass tested
  `bodies[0].guides[0].u0 = 1e308` as 65 "bodies[0](A).guides[0](land)
  ... samples along one direction" (the sample count's bound). The input
  rules now refuse it first, at load, as
  "bodies[0](A).guides[0](land).u0: expected a guide's number >= -1000
  and <= 1000"; the test asks for that message. The count's bound is not
  removed or loosened and stays tested where it lives (`guides::tests`).
  New cases: a mesh of text (65, `not an STL: 20 bytes`, check and run),
  `"mass": NaN` (65 naming `bodies[1](B).mass`; it used to stop the run
  at t = 0 with "SVD did not converge"), a 1e-30 s step (65), and
  `--duration 1e300` and `0` (64; 1e300 ran until killed).

**Found by the fuzzing and the probing, each fixed and a regression test
in its crate:**

- *A request line of HTTP/2.0 or later hung its connection for ever*
  (the `http` target: its first minute ran 731 inputs, each such one
  waiting out the target's 5 s). `tiny_http` 0.12.0 answers it 505 by
  asking its writer sink for a writer while the request it just read
  holds that writer; the sequential writer waits for one that is never
  dropped. Ground rule 5 allows vendoring: `vendor/tiny_http/` is the
  crates.io release with a one-line patch in `src/client.rs`
  (`rq.into_writer()`), `[patch.crates-io]` in the root and fuzz
  `Cargo.toml`, the workspace excluding it, `vendor/README.md` saying
  what and why. `crates/viewer/tests/http_versions.rs`
  (`a_version_past_1_1_is_answered_505_and_closed`): fails unpatched
  (10 s timeout), passes patched. The http target then ran 1214 exec/s.
- *A mesh budget below what a mesh can reach never returned*
  (`/api/mesh?faces=1` on T1 stop's 12-face box, probing the `api`
  target's parameters): the decimation's bound grew to infinity and the
  same round repeated. `decimate_with` now stops when the bound is
  infinite and nothing collapsed since it last grew (the mesh stays over
  its budget; a finite bound is always tried first, so no budget a
  mesh can reach is decided differently: the frozen responses and the
  digests are unchanged). `decimate::tests::a_budget_below_what_a_mesh_can_reach_returns`.
- *A coordinate of 1e35 made one decimation take 10 s* (`viewer_mesh`,
  libFuzzer's timeout): the quadric errors overflow and every collapse
  is retried. Refused at read (`MAX_COORDINATE`, above);
  `meshes::tests::a_mesh_that_is_not_one_is_refused`.
- *Messages that named nothing*: a bad `events.csv` row was a bare
  "KeyError: 'time'" and a 500 from `/api/events` and `/api/summary`;
  now the row, the field, and a 422 naming the file
  (`events::tests::a_bad_row_is_refused_by_row`). A truncated npz member
  now says its header's shape and what the member holds (`npz::tests`).

**The fuzzing** (`fuzz/`, `fuzz/README.md`, `tools/fuzz.sh`):

- libFuzzer through cargo-fuzz 0.13.1 on `nightly-2025-12-04` (rustc
  1.93.0-nightly: the release the stable toolchain pins, and CI's rustfmt
  nightly). Here: `nix-shell -p rustup cargo-fuzz` (nixpkgs' rustup and
  cargo-fuzz; `~/.rustup` 1.9 GB). The `proptest` alternative the row
  allows was not needed.
- `fuzz/` is a crate outside the workspace (`exclude`), its lints the
  workspace's (clippy -D warnings and fmt clean on stable), `libfuzzer-sys`
  =0.4.13 and `arbitrary` =1.5.0 pinned, its `Cargo.lock` committed;
  neither reaches the binary's dependency tree.
- Eleven targets, every reader the row names: `scene_json` (parse,
  validate, the writer read back), `scene_mutate` (structure-aware: one
  of five smoke scenes with up to three `arbitrary` edits - a special
  number, another type, a body name, removed, repeated, emptied - then
  validate, `Model::new`, and a few steps when it starts), `stl` (both
  readers), `viewer_mesh` (read, weld, decimate to a budget, IVM1 encode
  and decode), `ivm1`, `container` (`.iscene` / `.isim`: open, scene,
  members, trajectory), `container_parts` (the manifest, member names),
  `npz` (every member, the trajectory view, display fields, IVF1 frame
  chunks), `events_csv`, `api` (every endpoint through `App::handle` over
  the T1 runs and two containers, a reply must not be 5xx), `http` (a
  live `serve` over a socket: an answer and a close within 5 s).
  A crash, a 10 s input (`-timeout=10`) or 2 GB resident
  (`-rss_limit_mb=2048`) fails a target.
- Not fuzzed, recorded: the start checks under `scene_mutate` (their
  dense resampling has no memory cap: V.F's finding, V.4's cap - a guide
  moved off its mesh is a known out-of-memory) and r4's 2.7 MB drum under
  `api` (one decimation takes seconds: V.5's per-request time).
- The corpus, `fuzz/corpus/<target>/`, seeded from the smoke subset, the
  scene crate's fixtures, IVM1 buffers the server wrote and a few HTTP
  requests, grown by the runs and minimised (`cargo fuzz cmin`): 9588
  files, 22.4 MB at 281d46d (the table under *Numbers*), then the
  second pass's `http` merge (+571 files, +0.6 MB).
- CI: job `fuzz` in `.github/workflows/ci.yml`, on the weekly schedule
  and by hand, after the app job: the nightly, cargo-fuzz 0.13.1,
  `tools/fuzz.sh 120`, the artifacts kept on failure (actionlint clean;
  unrun until the remote exists, as V.2's nightly rustfmt job).

**Second pass (the verifier's rejection, 2026-11-11; 6098e96).** A single HTTP
request killed `involve serve`: `GET /api/runs` with `Content-Length:
99999999999` and three body bytes was answered 200, then the process
aborted, "memory allocation of 99999999999 bytes failed", status 134
(POST the same after its 405). An allocation failure, not a panic: V.2's
hook never sees it. The `http` target fails on that input under ASan;
neither ten-minute run (builder's, verifier's) generated it.

- *Cause*: `tiny_http`'s `EqualReader::drop` drains a body the handler
  did not read (so the connection's next request starts in the right
  place) into `vec![0; remaining_to_read]`, the client's declared length,
  on each pass of its loop. The viewer reads no body. Fixed in the
  vendored copy (`src/util/equal_reader.rs`, "Involve's patch"): drained
  through a fixed 8 KiB buffer.
- *The same class, fixed with it*: the request line and headers were
  read for as long as the client sent them before a blank line, every
  byte held (`ClientConnection::read_next_line`). Bounded now at
  `HEAD_MAX_BYTES` = 1 MiB for the whole head (a browser's is a few
  kB); past it, 400 and the connection closed, as a malformed header
  already was. The verifier's V.3 probe of a 2 MB header, answered 200
  before, is now 400; a 0.5 MB header is still served.
- *Tests*: `crates/viewer/tests/http_body.rs` -
  `a_body_declared_huge_is_drained_not_allocated` (GET 200, POST 405,
  HEAD 200 with `Content-Length: 99999999999` and 3 bytes, a 100 kB body
  sent whole; after each, a new connection is served) and
  `a_head_past_a_mebibyte_is_refused_400` (a 2 MiB request line, 1.2 MB
  of headers, a 0.5 MB header served). Unpatched, the first aborts the
  test binary: "memory allocation of 99999999999 bytes failed", SIGABRT.
  The verifier's input is in the corpus (`fuzz/corpus/http/cl_input.bin`);
  the fuzz build runs it in 29 ms, exit 0.
- *A dictionary for `http`* (`fuzz/http.dict`, 38 entries, passed by
  `tools/fuzz.sh`): the header names and values that steer the body
  framing (`Content-Length` small, 1025, huge and u64::MAX;
  `Transfer-Encoding`; `Expect: 100-continue`; `Connection: close /
  upgrade`), the versions and the routes. Its ten minutes
  (`out/v1/V.3/fix2/fuzz_http.txt`, the old corpus read, new inputs to
  scratch): `#1437984 DONE cov: 7223 ft: 23635 corp: 1929/1558Kb exec/s:
  2392 rss: 577Mb`, "Done 1437984 runs in 601 second(s)", peak RSS 577
  MB, exit 0 - cov 7223 against 6857 / 6920 without the dictionary.
  Merged into the corpus (`-merge=1`): 571 new files, 303 new edges.
- *Left for V.5 (server limits)*: a client that declares a body and then
  neither sends it nor closes holds the worker that answered it in the
  drain (8 workers; with the fixed buffer it holds no memory). That was
  so before for any Content-Length over 1024; it is a time bound per
  connection, V.5's with tiny_http's thread a connection. Also from the
  verifier, not changed here: some npz refusals name the member and not
  the file ("t: dtype >f8 is not read here"; the viewer's 422 wraps them
  with the run), and `container::read_member` caps only its up-front
  reservation, so a zip member honestly declaring gigabytes (a deflate
  bomb) is read whole (V.4/V.5's resource bounds).
- *The gate again* (`out/v1/V.3/fix2/gate.sh`, `gate.txt`): fmt 0,
  clippy 0 and 0 (`--no-default-features`), the fuzz crate's fmt 0 and
  clippy 0; `check_reference.sh` "2120 files, every sha256 equal";
  `INVOLVE_REQUIRE_REFERENCE=1 cargo test --all --no-fail-fast` 46
  suites ok, 208 passed (206 + `http_body` 2), 0 failed; golden 1
  passed in 31.7 s (the 232 digests unchanged), level_5 42, level_t 30,
  v_reference 207.4 s. Wall 345 s. The verifier's `cl_abort.sh` on the
  new build: "HTTP/1.1 200 OK", "server alive".

**For later rungs**: tiny_http spends a thread a connection (an idle
open connection holds one; V.5's server limits); decimating 200 faces to
a budget of 1 takes 0.5 s, r4's drum seconds (V.5's per-request time);
the start checks' dense resampling memory (V.4); a valid scene of an
hour at 1 us output is still a long run (V.4's progress and caps).

**Numbers.**

- *The fuzzing, ten minutes a target* (`tools/fuzz.sh 600`, one at a
  time, `out/v1/V.3/fuzz600.txt`, the logs `out/fuzz/<target>.log`):
  every target exit 0, no crash, timeout or out-of-memory; libFuzzer's
  last lines:

  | Target | Final status line | Done |
  |---|---|---|
  | api | #1783379 DONE cov: 9110 ft: 21465 corp: 1038/83Kb exec/s: 2967 rss: 423Mb | Done 1783379 runs in 601 second(s) |
  | container | #607258 DONE cov: 4674 ft: 11896 corp: 848/6937Kb exec/s: 1010 rss: 520Mb | Done 607258 runs in 601 second(s) |
  | container_parts | #19604236 DONE cov: 1263 ft: 6016 corp: 1502/415Kb exec/s: 32619 rss: 580Mb | Done 19604236 runs in 601 second(s) |
  | events_csv | #2382903 DONE cov: 1040 ft: 6278 corp: 1471/550Kb exec/s: 3964 rss: 540Mb | Done 2382903 runs in 601 second(s) |
  | http | #2071942 DONE cov: 6857 ft: 20643 corp: 1539/768Kb exec/s: 3447 rss: 677Mb | Done 2071942 runs in 601 second(s) |
  | ivm1 | #109679826 DONE cov: 149 ft: 501 corp: 27/4357b exec/s: 182495 rss: 578Mb | Done 109679826 runs in 601 second(s) |
  | npz | #607793 DONE cov: 3051 ft: 13216 corp: 1223/9646Kb exec/s: 1011 rss: 457Mb | Done 607793 runs in 601 second(s) |
  | scene_json | #2363127 DONE cov: 3237 ft: 12188 corp: 1224/8063Kb exec/s: 3931 rss: 564Mb | Done 2363127 runs in 601 second(s) |
  | scene_mutate | #49197 DONE cov: 5170 ft: 15797 corp: 1194/60Kb exec/s: 81 rss: 671Mb | Done 49197 runs in 601 second(s) |
  | stl | #3607699 DONE cov: 535 ft: 2428 corp: 287/644Kb exec/s: 6002 rss: 478Mb | Done 3607699 runs in 601 second(s) |
  | viewer_mesh | #15666 DONE cov: 2409 ft: 13376 corp: 737/3595Kb exec/s: 25 rss: 712Mb | Done 15666 runs in 607 second(s) |

  `scene_mutate` (81/s: most inputs build a model and step it) and
  `viewer_mesh` (25/s: a decimation each) are the slow ones. The 60 s
  pass before it (`fuzz60.txt`) found the HTTP hang and the 1e35
  decimation (a slow unit saved by libFuzzer; it now reads in 0 ms).
- *The corpus minimised* (`cargo fuzz cmin`, `out/v1/V.3/cmin.txt`):

  | Target | Before | After |
  |---|---|---|
  | api | 1975 files, 134877 bytes | 877 files, 74459 bytes |
  | container | 1900 files, 12758408 bytes | 687 files, 4930291 bytes |
  | container_parts | 5711 files, 1639304 bytes | 1475 files, 334933 bytes |
  | events_csv | 5862 files, 1118296 bytes | 1430 files, 508535 bytes |
  | http | 2309 files, 820335 bytes | 1159 files, 574308 bytes |
  | ivm1 | 36 files, 6229 bytes | 27 files, 4417 bytes |
  | npz | 1973 files, 15184854 bytes | 916 files, 6807663 bytes |
  | scene_json | 3351 files, 12105968 bytes | 1157 files, 5932567 bytes |
  | scene_mutate | 1282 files, 62271 bytes | 1003 files, 47510 bytes |
  | stl | 1439 files, 2179124 bytes | 258 files, 405217 bytes |
  | viewer_mesh | 821 files, 3866319 bytes | 599 files, 2750138 bytes |

  In all 9588 files, 22.4 MB (most of it the seeds: containers, npz
  files and scenes of the smoke subset and the mutations libFuzzer kept
  of them).
- *The gate* (`out/v1/V.3/gate.sh`, `nix/dev.nix`, output `gate.txt`):
  fmt 0; clippy 0 (default features) and 0 (`--no-default-features`);
  the fuzz crate's fmt 0 and clippy 0 (stable); `tools/check_reference.sh`
  "2120 files, every sha256 equal"; `INVOLVE_REQUIRE_REFERENCE=1 cargo
  test --all --no-fail-fast` every suite ok, 206 tests passed, 0 failed
  (194 + validate 7, http_versions 1, the unit tests: stl 1, decimate 1,
  events 1, meshes 1, and exit_codes' new cases inside its 9); golden 1
  passed in 31.8 s - the 232 digests unchanged; v_reference 207.9 s;
  level_t 30, level_5 42. Wall 349 s including the compile.
- *Open*: CI's fuzz job unrun (needs the remote); the corpus is 22 MB in
  the workspace repository (owner: keep it there, or move it to the
  reference set's release asset and keep only the seeds).

### V.4 - runs that fail well, 2026-11-11

**Built.** Commits e8ce3a4 (code, tests, README, CHANGELOG) and this
record. Nothing outside `involve/`.

- *Atomic outputs* (`crates/atomic`, a new workspace crate with no
  dependencies: the run's writers in `involve-output` and the containers
  in `involve-container` both need it and neither depends on the other).
  A `Batch` writes each file to `NAME.part` (created, written, flushed,
  `sync_all`), then `commit` renames them in the order written - a run's
  summary.md last, the sign the rest are there - and fsyncs the folder
  (Unix: a folder opened for reading syncs; EINVAL taken as "needs none";
  Windows: nothing, std has no call and NTFS journals the rename). A batch
  dropped uncommitted removes its `.part` files (a failed write cleans up);
  a killed process cannot, and its `.part` files stay for the next run to
  name. `involve run` (the four files), a refusal's pair (`write_refusal`,
  also `involve check --out`), `.isim` and `involve pack`
  (`container::write`: `x.isim.part`, was `.x.isim.PID.tmp` without fsync)
  all write this way. `unpack` writes plain files into a new or empty
  folder, unchanged.
- *The npz writers one array at a time*: `NpzWriter` takes a member, and
  trajectory.npz / tendon.npz gather each array just before it is added
  (sized once) and drop it after, where before every array was gathered
  first. Same arrays, same order, each member deflated alone: the same
  bytes (the golden digests). The writing's peak beside the frames is now
  one array and its `.npy` bytes. A zip-writer guard: after the file's
  first error it takes and drops the rest, answering the positions a file
  would have, so zip 9.5 never sees the failure - an error mid-member left
  its bookkeeping behind its position (a debug assertion,
  `file_end >= self.stats.start`, panicked: found by the budget sweep at
  887 bytes, a 70 before the guard) and its `Drop` printed
  `ZipWriter::drop: failed to finalize archive` on stderr.
- *The output policy* (`runctl::claim`, before the start checks): a
  folder target must be new or empty; an `.isim` must not exist; anything
  else is 74 naming what is there (five names, "and N more") and what
  `--force` does. `--force` removes only Involve's: the four files' `.part`
  files (named on stderr, "removed X, left by a run that did not finish"),
  an `.isim`'s `x.isim.part` and its hidden run folders `.x.isim.*.run`;
  the four files themselves are replaced at the commit, and a refusal over
  a run removes the old npz files so the folder holds one result; never the
  folder, never another file (the test keeps a `notes.txt`). The target is
  made and probed (a `.part` created and removed) before the run, so a
  read-only folder is found in milliseconds, not after the run. 74, as
  `unpack`'s "not empty" already was.
- *Interruption* (the `ctrlc` crate 3.5.2, feature `termination`; its
  `nix` and `windows-sys` were already in the lock through wgpu, so it
  adds itself alone): installed by `involve run` only. The first SIGINT,
  SIGTERM or SIGHUP (Windows: Ctrl-C, Ctrl-Break, console close) sets a
  flag the step hook reads after every committed step
  (`Solver::advance_until`, `Prepared::run`): the step finishes, the run
  stops, every file is written, summary.md gets `stopped: interrupted at t
  = T s; the frames end at t = F s`, exit 1. A stop on the step that lands
  on an output frame keeps that frame; one on the run's last step is no
  stop. The second signal, at any time, ends the process from the
  handler's thread: 130 (128 + SIGINT), the file being written left as
  `.part`. Runs not yet started (several scenes) do not start ("not
  started: interrupted", 1). Why `ctrlc` and not std: the workspace
  forbids `unsafe`, and signal(2) / `SetConsoleCtrlHandler` are reachable
  only through it. The Windows half is not run here (V.8).
- *Progress* (`runctl::Progress`): one line on stderr, `\r`-rewritten at
  most four times a second, `t 1.234 / 16.251 s | 1234 steps | 3601
  Newton iterations | 1180 steps/s | ETA 12 s`, cleared before the
  result line; on when stderr is a terminal and `-q` is not given, or
  with `--progress`; `-q` with `--progress` is 64. Several runs draw none
  (their messages are buffered and printed at the end): recorded, not a
  goal.
- *Caps*: `--max-steps N` and `--max-wall SECONDS` (wall time since the
  command started, checked after each step) stop as an interrupt does,
  summary.md naming the cap (`stopped: --max-steps 523 reached at t =
  ...`). Before anything is built, a frame count `round(duration x
  rate) + 1` of 10^8 or more (or not finite) is refused, 2, naming the
  numbers and the fields (a hard limit: tens of GB). After the start
  checks, the route monitor and the model, the estimate
  (`involve_output::estimate`) is checked against `--max-memory` (default
  4 GiB, a fixed number so a scene is refused or run alike everywhere;
  `512M`, `16G`, `1.5GiB`, bytes): over it, 2, with the frame buffers,
  the frames, each frame's two sizes, the writing, the largest array and
  the limit. Exit 2 because the run is refused to start, as the start
  checks' is (the help says both); it writes nothing.
- *The estimate*: per frame, the trajectory frame's and the tendon arrays'
  `Vec` capacities (what was allocated: a frame built by pushing rounds
  up; the lengths alone under-read cycles3's frames by 22 %) each rounded
  as glibc's malloc rounds a block, plus the structs; times the frame
  count; plus the writing, twice the largest array (gathered, and its
  `.npy` bytes). `--dry-run` makes the start checks, the route monitor and
  the model as a run does, then prints the estimate and, on Linux, what
  the process holds then (`/proc/self/status` VmRSS) and their sum, "the
  run's peak is about"; it steps nothing and writes nothing, needs no
  `--out`, and exits 2 when the run would be refused.
- *The start checks' dense resampling* (V.F's open item 1): before the
  dense judge, `guides::sample_count` reckons the sampling's size without
  making it (exactly `sample`'s counts; an upper bound for a rim and a
  helix's crest); past `DENSE_MAX` = 2^22 samples the guide is judged at
  its first step, where it touches nowhere and is refused as before, and a
  `guide_not_resampled` warning names the count. V.F's verifier's guide
  (a cylinder r 9.1 mm, 0.197 m, 0.1 mm off A's coarse mesh in L5/cycle):
  20,634,192 samples reckoned (V.F measured that many), refused in 0.17 s
  at 46 MB, where it took 10.4 s and 2.71 GB (`out/v1/V.4/bigguide/`); on
  its mesh (r 9.0 mm) unchanged, 312,000 samples, 0.29 s. No reference
  scene reaches the cap (the full tier's start-check tests unchanged).
- *Hidden test hooks* (environment, as `INVOLVE_TEST_PANIC`):
  `INVOLVE_TEST_PAUSE_AT_STEP=N` (holds the run after step N until an
  interrupt; the announcement goes to the process's stderr, so a run
  among several is reachable), `INVOLVE_TEST_PAUSE_IN_WRITE=1` (holds the
  writing after its first file), `INVOLVE_TEST_DISK_BYTES=N` (the byte
  budget), `INVOLVE_TEST_REPORT_PEAK=1` (VmHWM after the run). Each pause
  gives up after two minutes.

**The acceptance, item by item** (`crates/involve/tests/fail_well.rs`,
11 tests; the last two full tier):

- *A filled tmpfs*: the builder found no way to mount one (`mount -t
  tmpfs` "permission denied", `unshare -rm` "Operation not permitted"),
  and tested the double below. The verifier then found the container's
  own 64 MB tmpfs at `/dev/shm`, filled it with `fallocate` to 14 free
  sizes from 0 to 20 MB and ran L5/push into a folder and into an
  `.isim` there (28 runs): every failure 74 naming a real `/dev/shm`
  `.part` with "No space left on device", no final name or `.part` left,
  every success byte-identical to a run on disk (correction added by the
  coordinator, 2026-11-11; an opt-in `/dev/shm` test is V.6's to add
  beside the double). The double
  (`a_full_disk_leaves_no_file_under_a_final_name`): the byte budget at
  41 points from 0 to 1.25 x the outputs' size on T1/stop - every failing
  budget exits 74 with exactly `involve run: <dir>/<file>.part: No space
  left on device (os error 28)` and leaves the folder empty, failures
  landing in both npz files; every passing one writes the four files, the
  three physics files the unlimited run's bytes. An `.isim` from an
  `.iscene` swept the same way: no `stop.isim` and no `.part` or run folder
  left on any failure, the container's own `stop.isim.part` among the
  failures, then a whole container. A scratch sweep at 37-byte steps up to
  12,000 (`out/v1/V.4`, by hand): 264 budgets, 0 bad, first success at
  9,768 bytes. The atomic crate's unit test drives the same double.
- *A read-only target*: `/sys` (read-only sysfs here; as root a folder's
  mode does not stop a write): `--out /sys/involve-v4-test` 74 "Read-only
  file system (os error 30)", and its `.isim` names `x.isim.part`. A 0555
  folder is tested where it binds (not as root: skipped here, said so). A
  file as the target: "File exists (os error 17)"; a path through a file:
  "Not a directory (os error 20)".
- *A SIGINT at a fixed step* (`an_interrupt_at_a_fixed_step_...`): the
  pause hook holds the run, the harness reads stderr and sends the signal
  with `kill`. Step 523 (between frames): exit 1, 11 frames to t = 0.05,
  `stopped: interrupted at t = 0.052300 s; the frames end at t = 0.050000
  s`; step 500 (on frame 10): 11 frames, both 0.050000; SIGTERM at 1234:
  25 frames. Each file read back whole; every npz member's rows are the
  uninterrupted run's first rows to the bit; events.csv equal. Several
  runs, `--jobs 1`: the stepping one stopped, the next "not started".
- *A killed run* (`a_second_signal_or_a_kill_in_the_write_...`): the
  write-pause after the first file; SIGKILL leaves `trajectory.npz.part`
  only, no final name (each checked); for an `.isim`, no `killed.isim`,
  its hidden run folder left and removed (named) by the next `--force`. A
  second SIGINT there: 130, the message, only the `.part`; the next run is
  refused naming it, `--force` removes it and runs.
- *The estimate on cycles3* (`the_estimate_is_within_a_fifth_...`, the
  dev build; release by hand, `out/v1/V.4/cycles3_dry.txt`,
  `cycles3_peak.txt`): frame buffers 193.7 MB (16,252 frames x (6.5 kB +
  5.4 kB)), writing 84.3 MB (x: 42.1 MB), the model and monitor 99.8 MB,
  estimated peak 377.8 MB; measured VmHWM 387,428,352 B (GNU time 378,348
  kB): -2.5 %. Before the rung the same run's peak was 430,944 kB (441 MB)
  with every array gathered at once.
- *Every message*: each new message is asserted in `fail_well.rs`
  (exact text where it has no measured number), but two: "no interrupt
  handler (...)" (only when the platform refuses the handler) and "the
  model's own memory is not measured on this platform" (not Linux).
- *Golden*: `golden` 1 passed in the full tier (dev build, 29.6 s) and
  with `INVOLVE_GOLDEN_BIN` the release binary (19.5 s): the 232 digests
  unchanged. cycles3's three physics files `cmp`-equal before and after.

**The gate** (`out/v1/V.4/gate.sh`, `gate.txt`, `nix/dev.nix`): fmt 0;
clippy 0 (default features) and 0 (`--no-default-features`); the fuzz
crate's fmt 0 and clippy 0 (its lock gains `involve-atomic`);
`tools/check_reference.sh` "2120 files, every sha256 equal";
`INVOLVE_REQUIRE_REFERENCE=1 cargo test --all --no-fail-fast` 50 suites,
223 passed, 0 failed (fail_well 11, level_5 42, level_t 30, golden 1,
v_reference 1 in 205.9 s); wall 352 s including the compile, within the
20-minute budget. `tools/bench.py` passes `--force` to its repeats.

**Open / for later rungs**:
- Where the start checks' warnings go (V.F's open item) is unchanged:
  stderr only; `guide_not_resampled` joins `guide_uncovered` there.
- V.5: the viewer's mesh cache entries can use `involve_atomic` for its
  "written atomically" item.
- V.6's callgrind budgets: the step hook adds an atomic load and two
  comparisons a step, the writers the same work in another order; the
  golden suite ran in 29.6 s (V.3: 31.8 s).
- `--max-memory`'s 4 GiB is printed as 4.3 GB (the sizes are shown in
  powers of 1000).
- The Windows console handler and Windows' rename-over semantics are
  V.8's to run.
- Owner: whether 10^8 frames should be raisable (today only
  `--max-memory` is), and whether 4 GiB is the right default.

### V.5 - the viewer bounded, 2026-11-11

**Built.** Commit a8ace90 (code, tests, fixtures, docs) and this record.
Nothing outside `involve/`.

**The bounds** (`crates/viewer/src/config.rs`, one place; `/api/status`
reports each; `ui/PROTOCOL.md`'s *Bounds*):

| What | Bound | Past it |
|---|---|---|
| request line | 16 KiB | 414 (tiny_http, no body) |
| a header line / header lines / head | 16 KiB / 100 / 64 KiB | 431 (tiny_http, no body) |
| URL (path + query) | 8 KiB | 414 with a detail |
| query parameters / a value / a run id | 16 / 4 KiB / 2 KiB | 400 with a detail |
| wait for the next request (keep-alive) | 30 s | closed, unanswered |
| a head from its first byte | 10 s | 408 |
| producing an answer (not a decimation) | 30 s | 503, `Retry-After: 1` |
| writing an answer | 60 s (16 MiB at 0.3 MB/s) | connection shut |
| draining an unread body | 1 MiB, 5 s | connection closed |
| connections open | 256 | 503, `Retry-After: 1`, closed |
| decimations at once | `--decimate-jobs N`, default cores/2 (10 here), 1-64 | queued |
| faces decimating together | 2 M (a larger mesh runs alone) | queued |
| requests waiting for a decimation | max(8, 2 N) (20 here) | 503, `Retry-After: 5` |
| a wait | 120 s | 503, `Retry-After: 30` |
| one decimation | 300 s | 503, nothing cached |
| a run's display fields (float32) | 512 MiB (about 2.3 M frames of the L5 cycle) | 422 naming the numbers |
| a container's trajectory member | 1 GiB | 422 |
| `summary.md`, `events.csv` | 64 MiB | 422 |
| an STL (file or member, its declared size) | 1 GiB | 500 naming it, before any read |
| the shutdown's grace | 10 s | exit 1, the requests named by count |

The numbers: a browser's head is a few KiB (cookies for a shared loopback
host can be several, hence 16 KiB lines); the API's longest URL is a mesh's,
a run id and a body name; the decimation of the L5 drum (218,763 faces) to
50,000 takes 35.5 s on this machine, so a decimation is the one answer
exempt from the 30 s and bounded on its own; the 300 s is eight drums.
`BYTES_PER_FACE` 460 is measured: three sequential drum decimations
peaked at 347 MB with the run loaded.

**Decisions.**

- *The HTTP layer's bounds go in the vendored tiny_http* (`vendor/README.md`
  lists each patch): the timeouts must hold while a request is being read,
  which is before the app sees it. A `Clock` per half of a connection,
  armed by whoever starts a phase (the connection's thread before the wait
  and at a request's first byte; the request before its answer and its
  drain); every socket call gets the time left as `SO_RCVTIMEO` /
  `SO_SNDTIMEO`. Considered: a reaper thread closing stale sockets - it
  needs the sockets in a shared table and races the threads using them.
- *An unread body is drained by the connection's own thread*: the first
  version drained it in the request's drop on the worker (as upstream),
  bounded to 5 s; the test with forty connections each declaring 100 kB
  and sending 10 bytes held all 38 workers (a plain request waited 1.05 s
  with a 1 s drain). The request now hands its body back with the notice
  that it is answered (`request::Unread`). A body of at most 1 KiB is still
  read with the head (tiny_http's rule), so declaring one and not sending
  it is 408 after the head's 10 s, on the connection's thread.
- *V.3's head bound is replaced*: `http_body.rs`'s 2 MiB request line is
  now 414 and the 1.2 MB of headers 431 (were 400), and its "0.5 MB
  header served" case is now 431: a header line of 0.5 MB is past the new
  16 KiB bound. A head just within every bound (three 15 KiB lines) is
  added and served. Stricter, and named by HTTP's own statuses.
- *One request in flight per connection*, HTTP as upstream did for HTTPS:
  a client cannot queue requests without bound by pipelining.
- *The decimation gate* (`meshes.rs`): a level is claimed by one request;
  the others wait in the queue and find it cached (single flight, which
  replaces the per-key lock map); slots are weighted by faces; a queue
  full or a wait past its bound is 503 with `Retry-After` (5 s, 30 s); a
  decimation is asked to stop every 1024 collapses (`decimate_until`) and
  past 300 s nothing is cached. A large mesh (over 1 M faces estimated from
  its size) takes a slot before it is read, so its read is bounded with
  its decimation.
- *Workers*: 8 + jobs + queue (38 here), so requests waiting for
  decimations never hold every worker: frames and runs are still answered
  at once (the load test's frames, max 0.040 s while 19 requests waited
  for the drum).
- *The answer's time* is checked between an answer's stages (`on_time`),
  never inside one: what was loaded stays (a trajectory opened, a field
  read), so the same request asked again goes on. No answer of the V
  set comes near it.
- *Bodies shared*: a reply's `Arc<Vec<u8>>` is the response's reader; a
  cached mesh level was copied per request before (`to_vec`).
- *The disk cache* (`meshes-rs/<fnv64>.ivc`): `IVC1`, the SHA-256 of the
  rest, the key's length and the key, the IVM1 bytes; written through
  `involve_atomic::Batch` (a `.part`, fsynced, renamed). A read that fails
  its digest, its magic or its IVM1 is deleted, said on stderr, counted in
  `/api/status` (`corrupt_removed`) and computed again; a key that differs
  (a hash collision) is not served. SHA-256 moved from the test kit into
  `involve-atomic` (the kit re-exports it); `[profile.dev.package]` opt-level
  3 for it, as for the kit before. The old `.ivm` entries are ignored, not
  removed.
- *Shutdown* (`serve_until_signalled`, the `ctrlc` crate as V.4): the first
  SIGINT/SIGTERM stops accepting (the listening socket closed), a request
  that arrives on an open connection is 503 `Retry-After: 1` and closed,
  the requests received are answered within the grace; exit 0, or 1 naming
  how many were still being answered; a second signal exits 130. `involve
  view` the same.
- *The app's error page* (`ui/index.html` `#runError`, `main.ts`
  `runError`): a run whose `/api/run` or first frames fail shows the run
  id, the server's own detail (its 422 names the file), what the status
  means and a retry, instead of a blank view; a warning in the console,
  not an error (a refused run is data). Chromium logs its own line for
  each refused fetch; the e2e test expects exactly those.
- *npz other tools wrote* (`tests/npz_variants/`, made once by hand with
  NumPy 2.4.0 under Python 3.11.14; no test runs Python): fifteen variants
  of the smoke T1 faults trajectory. Thirteen must be served exactly as the
  original (every answer: run, 9 frame requests, events, summary, three
  meshes): savez (zip64 forced), savez_compressed, zipfile without zip64,
  streamed (data descriptors, deflated; and stored with zip64), UTF-8
  name flag, Fortran order, `.npy` 2.0 and 3.0, 16-byte header padding,
  Python 2's `(41L,)`, members without `.npy`, an extra pickled member;
  two refused 422 naming the file (a pickled meta, a big-endian `X`).
  Found and fixed: Python 2's `L` in a shape was "bad shape"; the pickled
  meta's refusal named the member and not the file (V.3's open item: the
  trajectory reader's version and head errors now name the file).
- *The deflate bomb* (V.3's open item): `container::read_member` already
  reads at most the declared size + 1; the viewer now bounds the declared
  size before reading (trajectory 1 GiB, STL 1 GiB, text 64 MiB).

**Tests** (each a new file or new cases):
`crates/viewer/tests/http_limits.rs` (7: each head bound's status, idle
close and a slow head 408, eighty connections declaring bodies not sent
answered while a plain request takes < 0.9 s, a 64 MiB answer to a client
that never reads cut at the 1 s write bound, the connection cap's 503
and recovery, an answer past its time 503 then answered, `/api/status`);
`crates/involve/tests/serve_bounds.rs` (4, the binary: SIGTERM and SIGINT
with a request in flight - answered whole, new connections refused, a
request on a kept connection 503, exit 0; the grace of 0.3 s run out by a
20 s request, exit 1 in < 3 s; a second signal 130; SIGKILL in a cache
entry's write leaves only `<hash>.ivc.part`, a restart serves the same
bytes as a server without cache and writes the entry; a flipped byte
removed, said and recomputed; `--decimate-jobs` 0/65/x/-1 refused 64, 3
reported); `meshes.rs` unit tests (6: a full queue 503 with Retry-After 5,
a wait past 150 ms 503 with 30, the faces bound and a larger mesh alone,
eight requests one load sharing one buffer, a decimation past its time
not cached, a flipped / truncated / empty entry removed and recomputed
and another key's entry not served); `npz_variants.rs`; `http_body.rs`
(V.3's cases at their new statuses); e2e `an unreadable run shows the
error page`.

**The load test** (`tools/load.sh`, `crates/viewer/examples/load.rs`,
`out/v1/V.5/load.txt`): the release binary on a copy of
`reference/L5/cycle` and its meshes, a new cache folder; 20 clients at
once, each `/api/run`, the 10 frame chunks, and the 9 meshed bodies at the
display default, 20,000 and 5,000 faces (a 503 would be retried after its
`Retry-After`, and counted):

    load: frames             200 answers  statuses {200: 200}  median 0.013 s  max 0.040 s  193579 kB
    load: mesh faces         180 answers  statuses {200: 180}  median 0.017 s  max 35.895 s  24047 kB
    load: mesh=20000 faces   180 answers  statuses {200: 180}  median 0.022 s  max 36.701 s  13247 kB
    load: mesh=5000 faces    180 answers  statuses {200: 180}  median 0.019 s  max 37.213 s  7847 kB
    load: run                 20 answers  statuses {200: 20}  median 0.025 s  max 0.027 s  1566 kB
    load: 20 clients, 110.5 s wall
    load: ok
    load.sh: 110.5 s; server peak VmHWM: 429528 kB

760 answers, all 200, no 503, no error; the slowest 37.2 s, a drum
decimation the other 19 clients waited for (within the 120 s wait and
the 300 s bound); every other answer within 0.040 s against its 30 s;
peak resident 429.5 MB (the in-memory cache 2.3 MB at the end, 27
levels). At the drum the queue held 19 of its 20 places: a 21st client
asking at that moment gets 503 `Retry-After: 5`, by design.

**The e2e tests** (`out/v1/V.5/e2e.txt`): 24 passed (23 before and the
error page) in 3.5 min.

**The gate** (`out/v1/V.5/gate.sh`, `gate.txt`): fmt 0; clippy 0 and 0
(`--no-default-features`); the fuzz crate's fmt 0 and clippy 0 (its lock
gains the kit's `involve-atomic`); `tools/check_reference.sh` "2120 files,
every sha256 equal"; `INVOLVE_REQUIRE_REFERENCE=1 cargo test --all
--no-fail-fast` 53 suites, 242 passed, 0 failed (http_limits 7,
serve_bounds 4, http_body 2, npz_variants 1, the viewer's unit tests 26,
fail_well 11, level_5 42, level_t 30, golden 1 in 33.8 s, v_reference 1 in
234.8 s - the V responses unchanged); wall 406 s including the compile,
within the 20-minute budget; the release golden 1 passed in 20.4 s. The
golden digests unchanged.

**Open / for later rungs**:
- An unknown run id rescans the roots' index; the scan is not
  rate-limited (a client asking ids that do not exist makes the server
  walk its roots each time).
- The decimation itself is not faster (35.5 s for the drum): it would
  move the V responses' bytes. A 21st simultaneous client of a cold
  drum is refused 503 with `Retry-After`.
- v_reference took 234.8 s (V.4: 205.9 s); not investigated (its
  decimations dominate; the stop check is one comparison per 1024
  collapses).
- Old `.ivm` cache entries from before this rung are left on disk,
  ignored.
- tiny_http still spends a thread a connection (now at most 256).

### V.6 - tests and measures, 2026-11-11

**Built.** Commit 9831fb9 (the tiers, the budgets, deny/audit, the doc
links, STABILITY.md, CI, two new tests) and this record. Nothing outside
`involve/`.

- *The two tiers: a cargo feature, `reference`* (on `involve-testkit`,
  the one crate every reference-backed test goes through:
  `involve_testkit::reference(what)`). Off (plain `cargo test --all`),
  every such test prints SKIPPED and passes **whether `reference/` is
  there or not**, so the fast tier is the same seconds on this machine as
  on CI's; on, a missing set is a failure. Chosen over the environment
  flag the spec offered (`INVOLVE_REFERENCE=1`): `INVOLVE_REFERENCE`
  already names the set's folder (a path, used by
  `tools/check_reference.sh` and the tests), the tier shows in the command
  line Cargo and CI print, and a flag left set in a shell would make every
  `cargo test` the slow one silently. Cargo unifies a dev-dependency's
  features across the workspace, so `cargo test --all --features
  reference` reaches every crate's tests (checked: `rustc` is given
  `feature="reference"` for the test kit); one crate alone takes
  `--features involve-testkit/reference`. `INVOLVE_REQUIRE_REFERENCE` is
  gone: the feature is that rule. The smoke subset, the exit codes, the
  fail-well tests (but the two on L5), the viewer's HTTP bounds and the
  serve bounds stay in the fast tier.
- *The budgets* (`tests/budgets.toml`, `crates/involve/tests/budgets.rs`,
  the involve crate's `budgets` feature; `cargo test --release -p involve
  --features budgets --test budgets`). Each needs the release profile (a
  debug build fails naming the command), the reference set and valgrind;
  a missing one fails, never skips. The TOML is read by the test's own
  parser (sections, `key = number | "string"`, comments; anything else
  refused by line), so no crate is added.
  - *Instructions*: valgrind's callgrind, `Collected` of the one `involve
    run` process. R.8's counts were taken as R.8's bench ran the runs:
    `--no-check` (the Python-era checks refused both scenes then) and
    mk2's cycle **simulated to t = 2.6 s** (R.8's record: "mk2's cycle to
    2.6 s"). Re-measured on 0d27566's release binary: the cycle to 2.6 s
    26,630,420,085 (+0.2 % on 26.57 G), the whole 4.53 s cycle
    45,714,058,117 (45,914,231,981 with the checks), r4's stroke
    7,224,359,586 (+1.0 % on 7.15 G), 7,386,510,825 with the checks. So
    the budgets keep R.8's definition and R.8's numbers as baselines (the
    test writes a copy of L5/cycle's scene with `scenario.duration` 2.6
    beside a link to its meshes), and a third budget, r4's stroke with
    the start checks on, holds V.F's checks (baseline V.6's own, 0d27566).
    The three run side by side (a count does not depend on load): 76 s
    for the three budgets' tests.
  - *Size*: the release binary `cargo test --release` builds
    (`target/release/involve`, default features, the GPU probe in):
    5,698,496 bytes, the same file `cargo build --release` makes;
    +10 % fails (6,268,346).
  - *Startup*: `involve serve` started cold on a root holding the L5
    cycle's frozen run and a link to its meshes; the time from the
    process's spawn to the last byte of the first IVF1 chunk (GET
    /api/runs, /api/run, /api/frames with the server's chunk_frames: 491
    frames, 1,048,848 bytes), HTTP/1.0 so nothing is chunked; the least
    of three; 0.2 s fails. R.8's 0.053 s was from the first request with
    the server listening: this counts the start too (the stricter
    reading) and prints both. Measured: 0.040 - 0.045 s from spawn, 0.039
    - 0.043 s from the first request.
- *The deliberate regression* (`out/v1/V.6/regress.patch`, `regress.txt`,
  `regress.log`): a busy loop of 250,000 `black_box` iterations after
  each committed step in `Solver::step`, applied to the working tree,
  the budget test run, the file restored with `git checkout` (its diff
  empty after). The test failed, naming all three: mk2_cycle
  29,243,176,211 (+10.06 %, limit +5 %), r4_stroke 9,647,005,859
  (+34.92 %), r4_stroke_checked 9,810,083,409 (+32.81 %) - `test result:
  FAILED. 0 passed; 1 failed`. In the working tree rather than on a
  branch: the workspace repository holds the owner's uncommitted files,
  and switching branches there is not this rung's to do; the patch and
  the restore are the same steps.
- *cargo deny* (`deny.toml`, cargo-deny 0.19.0 from nixpkgs): licenses
  MIT, Apache-2.0, BSD-2/3-Clause, ISC, Zlib, Unicode-3.0 /
  Unicode-DFS-2016 (the owner's list; a listed license no dependency
  uses is not a finding: `unused-allowed-license = "allow"`); the graph
  with every feature on the four release targets; advisories with
  yanked versions denied; duplicates warned (hashbrown, syn: two
  versions each, through wgpu and the proc-macros); crates.io only.
  Result: "advisories ok, bans ok, licenses ok, sources ok". **One
  advisory is ignored with its reason**: RUSTSEC-2024-0436, `paste`
  1.0.15 unmaintained (archived by its author; no vulnerability, no
  successor version), a proc-macro run at compile time by `simba`
  (nalgebra 0.34's scalar traits); nothing of it is in the binary and no
  nalgebra / simba release drops it. The owner may prefer otherwise
  (the alternative is replacing nalgebra, a physics-adjacent change that
  rule 1 makes expensive).
- *cargo audit* (`.cargo/audit.toml`, cargo-audit 0.22.0): the same one
  exception; unmaintained, unsound and notice advisories and yanked
  crates fail (`deny = ["warnings"]`); 1458 advisories loaded, 170 crates
  scanned, exit 0.
- *cargo doc --no-deps --workspace with -D warnings*: fifteen errors on
  twelve lines, all fixed in the comments only: a link to a method that
  is not there (`Batch::create` -> `Batch::write_with`), an ambiguous
  `run` (function and module), public docs linking private items
  (`shortest_digits`, `STOP_EVERY`, `uncovered_extent`,
  `facet_deflection`: now plain code spans), and `[i]`, `[3]`, `[F]`,
  `<kinds>` read as links or HTML (now code spans or escaped).
- *CI* (`.github/workflows/ci.yml`, actionlint clean, still unrun: no
  remote): `checks` adds clippy with every feature and the doc check;
  a new `deny` job (cargo-deny-action v2 with `--all-features`, cargo
  audit 0.22.0 pinned) on every push, and the release builds need it; the
  scheduled `full` job caches `reference/` under the manifest's hash
  (fetched from the release asset on a miss), runs
  `--features reference` and then the budgets (valgrind from apt).
  The budgets' baselines are this machine's: a GitHub runner's glibc and
  CPU may count differently; a first run off by more than the margin is
  the owner's to re-baseline (recorded in the workflow).
- *STABILITY.md*: the six classes, each a table of cases with what
  Involve does, the tests and fuzz targets, and what is not covered.
  Writing it found two cases no test held, and they now have tests:
  file descriptors (`crates/involve/tests/resources.rs`: a run with 0-4
  descriptors spare above those it inherits runs; a server limited to
  24 spare with 64 connections held leaves the excess in the kernel's
  queue, answers or resets the one waiting once they are freed, answers a
  fresh request, and exits 0 on SIGTERM - 10 of 10 runs passed) and a
  port in use (`exit_codes.rs`, `exit_74_a_port_in_use`). The gaps it
  states plainly, among them: **a thread that cannot be created** ends
  the viewer through the panic hook (exit 70: `std::thread::spawn`
  panics and tiny_http spawns one a connection; untestable here as
  root); an allocation failure aborts (134) past the estimate's reach;
  `unpack` writes members in place, not through `.part`; two live
  servers on one cache folder can waste a decimation; Windows signals,
  rename and paths, macOS, and the pre-AVX2 refusal are V.8's.
- *Also*: fail_well.rs's module doc no longer says no tmpfs was
  possible (V.4's correction).

**Numbers** (`out/v1/V.6/gate.sh`, `gate2.txt`; the logs `gate-fast.log`,
`gate-full.log`, `gate-budgets.log`, `gate-deny.log`, `gate-audit.log`):
fmt 0; clippy 0 (default, `--all-features`, `--no-default-features`);
the fuzz crate's fmt and clippy 0; `cargo doc` 0; `tools/check_reference.sh`
"2120 files, every sha256 equal"; the fast tier (`cargo test --all`, built
first, then timed, `reference/` present) 54 suites, 244 passed, **22.9 s**
(22.8 s in an earlier gate run that failed only on the new test's
formatting; with `INVOLVE_REFERENCE=/nonexistent` 244 passed
too, `tiers-absent.txt`); the full tier (`--features reference`) 54 suites,
244 passed, 0 failed, 366.6 s with its compile (v_reference 226.6 s,
golden 28.9 s, level_5 25.9 s), golden, the reference set, the smoke runs
and every V response ok; the release golden 1 passed (21.0 s); the budgets
3 passed in 76.0 s (cycle 26,631,133,633, r4 7,230,050,107, r4 checked
7,384,854,233, size 5,698,496, startup 0.0407 s); `cargo deny` 0, `cargo
audit` 0. The gate's wall time 528.6 s, within the 20 minutes. The full
tier without the set fails by name ("no reference set at /nonexistent for
the golden digests ... never skips"). The golden digests unchanged.

**Open / for later rungs**:
- The `paste` advisory exception (above), the owner's to accept.
- A thread that cannot be created is a crash of the viewer (STABILITY.md,
  resource exhaustion): handling it means `thread::Builder::spawn` in the
  vendored tiny_http and refusing the connection - a V.8 or later item.
- CI's budgets have never run on a runner (no remote); their baselines
  may need the runner's own.
- The startup budget's 0.2 s is wall time on a shared host; the least of
  three has been 0.040 - 0.043 s here, so the margin is wide.

### Ruling during V.6, 2026-11-11: one advisory exception counts as clean

`cargo deny` and `cargo audit` ignore RUSTSEC-2024-0436 (`paste` 1.0.15,
unmaintained): a compile-time proc-macro that nalgebra 0.34 pulls in
through simba, with no successor version and no vulnerability. The
exception is written at both sites with its reason and it is the only one.
That is "clean" for V.6; the row's intent is that no advisory passes
unseen, not that nalgebra be replaced. Any further exception needs its own
ruling here.

### V.7 scope - the design check, fixed before the code, 2026-11-11

Written fresh against the scene format (rule 6), not a port of
`design.py`. A new crate, `crates/design` (`involve-design`), depending
on the scene, geom, tendon and monitors crates; no crate added to the
lock. The check builds the tendon model (`Model::new`) and lays the
routes with `involve_geom::route::cable_geometry` at poses it chooses -
it never steps the solver, and it shares no state with a run.

**When it runs, and what it changes** (the golden set decides this: its
56 checked runs must keep their bytes, and the budgets measure `involve
run` with its checks):
- `involve check` always runs it after the start checks and prints its
  findings as a table on stdout (`--json`: the findings as a JSON
  document instead); stderr keeps the start checks' lines as they are.
- `involve run` runs it only when it is *enforced*: the scene's
  `design_check: true` (the format's existing field, "the design check
  runs at load", refused by name until now), or `--design` on the
  command line. `--no-check` skips it with the start checks. Enforced, an
  unacknowledged REFUSE stops the run before the solve: exit 2, the
  refusal written as the start checks write theirs (`events.csv` with
  each finding an event whose kind is its class, `summary.md`), and the
  WARNs go to stderr and to `summary.md` (a "design check" note per
  finding). Not enforced, `run` does not run it at all, so a run's files
  and its instruction count are what they were. No golden scene sets
  `design_check`, so the golden digests cannot move by construction; the
  gate re-proves it anyway.
- `involve check`'s exit status says what `run` would do: 2 when the
  start checks refuse, or the design check finds an unacknowledged
  REFUSE and is enforced (`design_check: true` or `check --design`);
  otherwise 0, the table marking an unenforced REFUSE "(not enforced:
  the scene does not set design_check)".
- Open for the owner: whether the check should be enforced by default.
  That changes the meaning of an absent `design_check` (a format
  change) and would refuse mk2's or r4's golden runs if they carry a
  REFUSE - this rung reports their findings instead.

**A finding**: `{level: REFUSE | WARN, class, region, t, reason,
adjustment}` - `region` names where (`cable/segment j/body`,
`cable/node k`, `stop A.face|B.face`, `body B/mass`, ...), `t` the
stroke's time (0 at rest), `reason` the rule and the numbers,
`adjustment` the change that clears it when the rule can name one ("raise
the wrap radius to 0.72 mm", "move the span 0.05 mm further from B").
`acknowledged` patterns (the scene's existing list of `{region, reason}`)
are fnmatch patterns (`*`, `?`, `[...]`) on `class:region`; a finding a
pattern matches is NOTED (shown with the pattern's reason, never refuses,
never counted as a WARN). The patterns the Python check wrote
(`Drum/ACE_*/c8`) name its classes and match none of these.

**The stroke.** Rest is q = 0 with the routes laid as the run lays them.
The stroke is the scene's drives sampled without solving: `STROKE_POSES`
= 16 instants evenly over [0, duration], plus each angle table's
extreme times; each prescribed coordinate at its value then (`angle`:
the table, clamped; `velocity`: v t; a joint whose angle table hands it
to a motor keeps the table's last value); every other coordinate at 0
(a motor alone prescribes no angle: its joint is held, and the check
says so in its report). Between two poses the routes are re-laid in
sub-steps of at most pi/8 on any hinge so that every wrap and drum keeps
its branch (`commit_refs`), as the solver keeps it step to step. A scene
without a `tendons` section is judged on its bodies, stops, friction and
units only.

**The classes**, each rule, its thresholds and its reason:

1. `cord_clearance` - at rest and at every stroke pose, every straight
   span of every route against every body's mesh (the mesh in its body's
   frame, the span taken into it by the pose, as `route_through_body`
   does): the least distance from the cord's centre line to the part.
   The run at a span's own end on the body it starts or ends on (the
   hole, the wrap's pin, the knot: contact by design) is excepted, as
   `route_through_body` excepts it - here the run within the clearance
   band, not only inside the part. REFUSE below the cord's radius r (the
   cord touches or enters the part); WARN below r + `CORD_CLEARANCE` =
   0.1 mm (a printed part is within about 0.1 mm of its model, so a cord
   nearer than that may rub the real part, and the meshes' own facet
   sag, at most 9 µm in the reference set, is well inside it). Sampled
   by sphere tracing (the distance is 1-Lipschitz along the span), with
   a step of at most min(r, `CORD_CLEARANCE`) / 4 inside the band, so a
   dip below a threshold is missed by at most that step's half.
   Adjustment: the distance to gain, at the closest point (body frame).
   Not judged: a wrap's arc and a drum's winding (on their part by
   design; their radii are classes 2 and 4).
2. `bend_radius` - the cord's bend radius at each guide against its
   minimum: a wrap's radius, a drum's radius, and a via's where the scene
   says it - an `edge` guide (torus or fillet) of the via's body whose
   tube passes within a cord diameter of the via (radius
   `radius_minor` + r), or a `rim` there (a sharp exit: r). A via with
   neither, or a via's whole `turns`, has no radius in the scene and is
   not judged (counted in the report). The minimum is the cable's new
   optional field `min_bend_radius` (m, > 0, of the cord's centre line);
   absent, the default `2 x diameter` (a pin of three cord diameters, the
   bend at which braided synthetic cords are commonly rated to keep
   roughly two thirds of their strength). REFUSE below a declared
   minimum; WARN below the default (a default is a guess and does not
   refuse). Adjustment: the radius to raise it to.
3. `wrap_angle` - each wrap's arc at rest and along the stroke: REFUSE
   when the cord is off it (arc <= 0, or a neighbour on or inside its
   circle: `route_unwrap`'s condition); WARN when the arc is under
   `ANGLE_NEAR` = 5 deg (a small motion takes the cord off) or within 5
   deg of a whole turn (the spans nearly cross: the model has no
   self-contact).
4. `via_angle` - each via's bend: REFUSE within `FOLD_MARGIN` (1 deg) of
   pi, or a via with a `normal` reached from its wrong side (`route_fold`'s
   condition); WARN within 5 deg of pi (a hairpin whose bearing side
   flips with a small motion) or under 5 deg on a via without `turns` (it
   barely turns the cord, so a via meant to guide may not bear, while
   the model applies its friction as if it did).
5. `capstan` - each via's and wrap's capstan angle theta (its bend or arc
   plus 2 pi x turns) with its node's mu: WARN when mu theta > ln 10^4
   (a holding ratio past 10^4 to one is beyond what a friction
   coefficient is known to: 10 % on mu moves it by e^(0.1 mu theta)).
6. `drum_capacity` - each drum winding along the stroke: REFUSE when the
   stroke pays out past the anchor (the wound angle psi - anchor below
   0); REFUSE when the winding's axial band (from the anchor's z to the
   take-off's, widened by r) leaves the drum's grooved length - a
   coaxial `helix` guide's [z0, z1] on the drum's body, else the body
   mesh's extent along the axis; neither: not judged (counted); REFUSE
   when two windings on one drum body at radii within a cord diameter of
   each other have bands that overlap (the cords would wind over each
   other). Adjustment: the turns or length too many.
7. `stop` - each stop: REFUSE past at rest (gap < -`STOP_PAST`:
   `joint_past_stop` at t = 0); REFUSE when the stroke's prescribed
   motion alone (both bodies prescribed or fixed) drives it past
   (`STOP_PAST`); REFUSE when its faces do not overlap where they meet
   (face b's patches, every guide of that name, sampled and carried along
   the joint to the closing gap for a slide, none inside face a's
   patches: the model would stop a joint the parts do not); WARN when
   the gap cannot close (no coordinate moves it: both fixed, or every
   moving joint parallel to the faces) or, with both bodies prescribed or
   fixed, when the stroke never closes it. Adjustment: the move that
   seats it ("move B -0.4 mm along its axis").
8. `plausible` - WARN outside documented ranges (each range's reason in
   the code): a body's mass 1e-5 - 1e3 kg; with a mesh, its mass over
   the mesh's volume 50 - 25,000 kg/m^3 (foam to past tungsten); an
   inertia's principal moments positive and each at most the sum of the
   other two (1e-9 relative slack), its radius of gyration sqrt(Imax / m)
   at most the mesh's half-diagonal; a cord's EA over its section, E,
   1e6 - 4e11 Pa (rubber to steel), its `break_load` over its section
   1e6 - 6e9 Pa; every friction coefficient (the table's and the
   joints') 0 - 1.
9. `units` - WARN: a body's mesh larger than 10 m or smaller than 0.1 mm
   across (millimetres read as metres, or the reverse); a span longer
   than 10 m; a cord diameter outside 10 µm - 50 mm; a wrap's or drum's
   radius over 1 m; gravity's magnitude neither 0 nor within 5 % of
   9.81 m/s^2.

**Acceptance as this rung reads it**: fixtures under `tests/design/`,
for each class a scene that triggers it and one that just does not
(the same scene a step on the safe side of the threshold), run through
the binary (`check`, `check --json`, `run` enforced and not); mk2's
L5 scenes and r4's T2 scenes checked, their findings listed here for the
owner, no rule tuned to them; the time on each (under 5 s); the golden
digests unchanged and `involve run` without enforcement untouched (the
budgets re-run).

### Ruling during V.7, 2026-11-11: the frame cap is a parameter

The owner, asked about V.4's `MAX_FRAMES` (10^8, a constant with no way
round it): "that should be a configurable parameter if possible". It is:
V.9 adds `--max-frames N` beside `--max-steps`, `--max-wall` and
`--max-memory`, default the present 10^8, the refusal (exit 2, before
anything is built) naming the flag as the memory refusal names
`--max-memory`; `--help`, the README and `docs/` say what it bounds and
why the default is where it is (the frame buffers' index range and the
viewer's chunking, not memory, which `--max-memory` bounds). V.9's row
carries it so that the stranger's README and the format docs are written
once. The owner also said not to worry about CI yet: the unrun workflow
stays a note, not a blocker, through V.9.

### V.7 - Involve's own design check, 2026-11-11

**Built.** Commit 444fa7c (the scope above, before the code) and
ca4fe33 (the check, its fixtures and tests, this record). Nothing
outside `involve/`.

- *`crates/design` (`involve-design`)*: `design_check(&Scene) -> Report`.
  `stroke.rs` poses the scene as the scope says (rest, `STROKE_POSES` =
  16 evenly, each angle table's extreme times; hinge sub-steps of at most
  pi/8, each committing its branches; at most 20,000 between two poses,
  a note past that); `clearance.rs` (class 1), `routes.rs` (2-6),
  `stops.rs` (7), `bodies.rs` (8, 9), `fnmatch.rs` (the `acknowledged`
  patterns, Python's `fnmatchcase` rules, unit-tested). Findings merge by
  `(class, region)`, the worst kept (a REFUSE over a WARN, then the
  larger severity), so a span near a part at every pose is one row with
  its worst time. No crate added to the lock (the new one depends on the
  scene, geom, tendon and monitors crates only).
- *The command line*: `involve check [--design] [--json]`: the start
  checks' line, then the table on stdout (`--json`: the document on
  stdout, the start checks' line on stderr); exit 2 when the start checks
  refuse or an enforced REFUSE is found (`--design` or the scene's
  `design_check: true`). `involve run --design`; the scene's
  `design_check: true` no longer refused by name (phase R.D's message
  gone, `exit_codes.rs` updated: T1/stop with it set passes with its one
  WARN). Enforced: the check runs after the start checks (`--no-check`
  skips both); a REFUSE is exit 2 with `design REFUSE class:region ...`
  lines on stderr and the refusal in `--out` (`events.csv`, one event per
  finding, kind = class; `summary.md` ending `REFUSED TO START: <classes>
  at t = 0 (the design check)` - `write_refusal` takes who refused,
  `RefusedBy`, so the start checks' refusals keep their frozen words to
  the byte); WARNs and NOTED findings to stderr and a `design ...` note in
  `summary.md`. Not enforced, `run` never calls it.
- *New cable field* `min_bend_radius` (m, optional; validated with the
  radius bound, `validate.rs`).
- *Meshes*: the body classes read the raw mesh (its box, its volume by
  the divergence theorem); the BVH (`MeshQuery`) is built only for a
  scene with tendons. Before this split the fine particle meshes of mk2's
  design scenes spent ~12 s building hierarchies their scenes (no
  tendons section) never queried; now 2.9 - 3.1 s, 2.8 s of it reading
  the STL files.

**Amendments to the scope, each found while building:**

1. *Clearance is exact, not sphere-traced.* The span is compared with
   every facet near it (box-culled): the segment-triangle distance is
   convex along the span, so each facet's stretch within the threshold is
   one interval (the minimum, then two 48-step bisections); their union
   with the stretch inside (crossings by parity, `route_through_body`'s
   way) gives the runs. No step size to choose, nothing missed between
   samples; the cost on mk2's L5 scenes is 0.15 - 0.25 s for the whole
   check.
2. *Touching has a tolerance*: REFUSE when the centre line is nearer than
   r - tol, tol the scene's `mesh_deflection` (else 1 µm). A cord laid
   tangent to a wall (mk2's exporter lays 15 such spans at exactly 0.180
   mm from their tube walls) reads a rounding either side of r on a
   faceted mesh; it is a WARN (within r + 0.1 mm), not a touch.
3. *The end-run exception keeps a stretch inside that does not reach
   the node.* As first written, the near band at a span's own end on its
   own body was excepted whole, and it swallowed `r4_broken`'s BD_0
   segment 1 - a span between two vias on C that lies 0.35 mm inside C's
   wall (the run's `route_through_body`, depth 0.000349977). Now, as
   `route_through_body` does, only the stretch inside that reaches the
   node is the node's; another stretch inside is judged: REFUSE when its
   centre line goes deeper than the cord's radius (the run's own
   threshold, `ROUTE_CLEARANCE_RADII` = 1), WARN when shallower ("dips
   into the part its node is on ... bears on the part's edge"): mk2's
   cords leaving their drum grooves at the fleet angle dip 3 - 14 µm into
   the groove's ridge 0.29 - 0.37 mm from the take-off, which the run
   (correctly) does not call a route through the drum. `r4_broken` is
   refused by the design check as by its run.
4. *Drum pitch*: a winding of more than one turn whose |pitch| is under
   the cord's diameter is a REFUSE (its turns would stack on each
   other) - the overlap rule of class 6 applied to a winding with
   itself. T1's `drum_p0mm`, `tackle*`, `work`, `step_*` scenes (pitch 0,
   the physics tests' idealisation) carry it, not enforced.
5. *Findings carry their cable and body* (JSON `cable`, `body`) beside the
   region, for a viewer to colour later; the region stays the
   acknowledged pattern's target.

**Measured** (release binary, this machine):

| Scenes | `involve check` (whole) | design check alone | Findings |
|---|---|---|---|
| mk2 L5 (20 passing scenes, cycle, stroke, push, sweeps) | 0.18 - 0.29 s | 0.145 s (cycle), 0.245 s (stroke) | 0 REFUSE; 82 - 93 WARN |
| mk2 L5 lock_shim (2) | 0.02 - 0.03 s | - | the start checks refuse (V.F) |
| r4 T2 `r4_stroke` / `r4_broken` | 0.11 / 0.07 s | 0.070 s | 0 / 1 REFUSE; 42 / 40 WARN |
| V/runs r4 (particle, no tendons), mk2_cycle, cascade | 1.2 / 0.19 / 0.73 s | 0.24 s (r4) | 1 / 88 / 0 WARN |
| mk2 design scenes `design_mk2_f0` / `f1` (fine particle meshes) | 35.5 s / - (start checks refuse `f1`) | 3.1 / 2.9 s | 1 WARN |
| T1 (34 scenes) | 2 - 9 ms | | `faults` 4 REFUSE + 1 WARN; pitch-0 drums 1 REFUSE each; `stop` 1 WARN |

Every class's fixture pair (`tests/design/`, 28 scenes) gives its level
and its neighbour a step on the safe side gives none.

**mk2's and r4's findings, for the owner** (no rule tuned to them):

- `plausible`: the Drum's inertia (mk2 7.61e-7, 7.61e-7, 5.62e-5 kg m^2;
  r4 1.01e-7, 1.01e-7, 5.56e-5) is not a rigid body's: the axial moment
  is ~37x (mk2) and ~275x (r4) the sum of the other two, where a body's
  is at most their sum. The exporter's tensor looks like the axial moment
  of a disc with the transverse ones of something much smaller; the
  tendon mode only turns the drum about its axis, so the run is not
  affected, but the number is wrong.
- `via_angle` WARN: ACE node 7 bends its cord 0.00 deg and S node 4 0.26
  deg (mk2) / 1.07 deg (r4): vias that do not turn the cord, while the
  model applies their friction as if they bore.
- `cord_clearance` WARN: 81 - 86 spans (mk2) and 33 - 35 (r4) pass within
  r + 0.1 mm of a part - the nested sections' bores, 0.06 - 0.10 mm of
  gap, 15 of them laid tangent at exactly r along a wall; and the drum
  take-offs' 3 - 14 µm dips into the groove ridge (amendment 3).
- None of mk2's or r4's golden scenes carries a REFUSE: enforcing the
  check by default would refuse none of them, but would refuse T1's
  pitch-0 drum scenes and `faults` (the physics tests' idealisations and
  the fault scene, by design). Still open for the owner: enforce by
  default?
- The Python check's acknowledged patterns in the exported scenes
  (`Drum/ACE_*/c8` and the like) name its classes and match none of
  these, as the scope said.

**Gate**: fmt (nightly, `nix/dev.nix`) and clippy (both feature sets,
`-D warnings`) clean, `cargo doc --no-deps --workspace` with `-D
warnings` clean; the full tier (`cargo test --all --features reference`)
255 ok in 384 s with its compile, the golden test among them (58 runs,
no digest moved); `tools/check_reference.sh` 2120 files equal; the fast
tier 255 ok (the reference tests SKIPPED), 23 s warm; the budgets
(`--release --features budgets`, valgrind) 3 ok - the instruction counts
within budget (a run not enforced never calls the check), the binary
5,874,624 bytes (+3.1 % on 5,698,496; +10 % fails).

**Tests**: `crates/involve/tests/design.rs` (6: every fixture through
`check --json`, the counts against the findings, each of the nine classes
with a triggering and a non-triggering scene; the table; `check` exit 2
enforced by `--design` and by the scene, a WARN never refusing; an
acknowledged finding NOTED, enforced run passing and noting it; `run
--design` refused before the solve with the events and summary, and
`--no-check` skipping it; a run not enforced untouched, and a run
enforced with only a WARN writing `events.csv`, `tendon.npz` and
`trajectory.npz` byte-identical to the plain run); `involve-design` unit
tests (5: fnmatch, the merge, exact clearance distances and intervals on
a box, a crossing's inside length, the hinge sub-steps).
`tests/design/make.py` wrote the fixtures once (standard library; no test
runs Python).


### V.7, second pass, 2026-11-11: the gate's clippy, the refusal line

The verifier rejected the first pass: `cargo clippy --all-targets -- -D
warnings` failed on `crates/involve/tests/design.rs` (`clippy::float_cmp`,
`assert_eq!(int(&j, "warn"), 1.0)`), with clippy 0.1.93 under both the
prescribed shell and `nix/dev.nix`, default features and `--all-features`.
The first pass's claim that clippy was clean was wrong. Fixed without an
allow: the test's `int()` reads a count as the JSON integer it is
(`usize`, a non-integer panics naming the key), and every count compares
as an integer.

The verifier's minor finding, fixed too: a design refusal's summary.md
line "REFUSED TO START: ..." named every finding's class, WARNs included
(r4_broken read "cord_clearance, plausible, via_angle"). `refusal_notes`
(crates/output/src/events.rs) now names, for the design check, only the
classes of events whose `level` is REFUSE; the WARN events stay in
events.csv. The start checks' line is unchanged (every event refuses
there; the frozen format, to the byte). r4_broken with `--design` now
reads "REFUSED TO START: cord_clearance at t = 0 (the design check)". A
unit test in involve-output covers both refusers.

Gate: `cargo fmt --all --check` clean (stable and nightly `nix/dev.nix`);
`cargo clippy --all-targets -- -D warnings` and with `--all-features`
clean under both toolchains; the full tier 256 ok (57 "test result: ok"
lines; design 6, golden 1 in 30.6 s, level_5 42, v_reference 1 in
239.2 s, involve-output 4) in 387 s with its compile;
`tools/check_reference.sh` 2120 files equal; no digest moved.


### Ruling during V.7, 2026-11-11: the design check stays opt-in in 1.0.0

The builder asked whether the design check should be enforced by default.
It stays as built for v1.0.0: `involve run` runs it when the scene says
`design_check: true` or the command line says `--design`; `involve check`
always reports it. Reasons: the golden set was frozen without it, so a
default would change what a stranger's first run does with the shipped
examples; T1's zero-pitch drum scenes and the faults scenes are broken on
purpose and must keep running; and mk2's and r4's findings are still the
owner's to read (they are in the V.7 record, untuned). Enforcing by
default is a v2 question, to be decided with the findings' first review.


### V.8 - portability, 2026-11-11

**Built.** Commit 802538c (the code, the tests, CI, the docs) and this
record (with `tools/release.sh`'s relative `OUT` and `golden.rs`'s runner).

- *The CPU refusal* (`crates/cli/src/cpu.rs`, called first in `main`): the
  x86-64 binary asks the CPU (CPUID) for every feature it was compiled to
  use among those x86-64-v2 and v3 add (15: AVX2, FMA, AVX, BMI1/2, LZCNT,
  MOVBE, F16C, XSAVE+OSXSAVE, SSE3, SSSE3, SSE4.1/4.2, POPCNT,
  CMPXCHG16B) and refuses a CPU that lacks one: **exit 69** (sysexits'
  `EX_UNAVAILABLE`; new, in `--help`, README and the lib docs), stderr
  naming what it lacks, the level the binary is built for, and the route
  `RUSTFLAGS="-C target-cpu=x86-64-v2" cargo build --release` (`x86-64`
  when the CPU lacks a v2 feature too). A v2 build checks the v2 set and
  runs on an AVX-less CPU; a baseline build checks nothing; arm64 nothing.
- *Amendment to the row's wording: not `is_x86_feature_detected!`.* The
  std macro expands to `cfg!(target_feature = "avx2") || <detection>`, so
  in a build compiled for AVX2 it is the constant `true`: measured, a v3
  build answered AVX2 and FMA under qemu's Westmere and Sandy Bridge and
  then died of SIGILL (`out/v1/V.8/exp`). CPUID is `unsafe` in 1.93
  (R.8 tried it; so is `xgetbv`). **Crate added: `raw-cpuid` =11.6.0**
  (MIT, pure Rust, x86-64 only, its one dependency `bitflags` 2.13.2
  already in the lock), for `native_cpuid::cpuid_count`; `cargo deny`'s
  license list allows MIT.
- *The check must run on the CPU it judges.* Every function of the
  workspace is compiled for v3, and qemu caught the check itself using
  what it was checking for, twice: the first version (raw-cpuid's
  `FeatureInfo` structs, a `format!`ed message) died on Westmere at a
  `vmovdqu` (AVX) inside the check; the second (fifteen shifts and ors)
  on Sandy Bridge at `vpbroadcastd` (LLVM's SLP vectoriser, AVX2), then
  at `shrx` (BMI2) once written as a loop with a variable shift. Now the
  refused path holds only scalars: each feature one register tested
  against a constant and a branch, chained through `black_box`; the
  lacking mask as `COMPILED - (have & COMPILED)` (not `& !have`, BMI1's
  `andn`); the message as `&'static str` pieces written through std's
  precompiled `Stderr` and `process::exit` (no allocation, no
  formatting); `main`'s remainder in an `#[inline(never)]` function. The
  test hook `INVOLVE_TEST_CPU_LACKS` is read only after the CPU passed.
  Caveats in STABILITY.md: a CPU or hypervisor that lies in CPUID still
  gets SIGILL; OSXSAVE stands for the OS's AVX support.
- *Tests*: `crates/involve/tests/cpu.rs` (3): the hook refuses five
  commands with the exact message and 69; the message's words; and under
  `qemu-x86_64 -cpu` Westmere ("lacks AVX2, FMA, AVX, BMI1, BMI2, LZCNT,
  MOVBE, F16C, XSAVE"), SandyBridge (".. F16C"), IvyBridge (".. MOVBE")
  and Opteron_G5 ("AVX2, BMI1, BMI2, MOVBE": qemu's model has FMA and
  AVX), `version` and `run` each refused, 69, by name; Haswell runs
  `version` and T1/hang_down (events.csv the reference's). qemu from the
  PATH or `INVOLVE_QEMU_X86_64`; SKIPPED without it unless
  `INVOLVE_REQUIRE_QEMU` (the gate and CI's checks job set it; CI installs
  `qemu-user`). The static release binary refuses the same way (by hand,
  `out/v1/V.8/qemu/static-x86.txt`). `cpu.rs` units (4, both feature sets).
- *The v2 build, proven once* (`RUSTFLAGS="-C target-cpu=x86-64-v2" cargo
  build --release`, `target/x86-64-v2`): **all 58 golden runs, 232 files,
  0 moved** (`INVOLVE_GOLDEN_BIN`, 45.4 s of runs; `out/v1/V.8/v2-golden.txt`)
  and the smoke subset (r4's stroke included) 7 of 7 to the bit - more
  than the row's "smoke subset and r4". Slower, CPU time least of three
  pinned to one core, load ~8 on 20 threads (`out/v1/V.8/timing/`): r4
  stroke 0.48 s (v3) / 0.75 s (v2); mk2 cycle 2.96 s / 6.19 s; recorded
  in the README's build section.
- *Finding: on a CPU without FMA the v2 build is within the tolerances,
  not to the bit - and not because of Involve.* Under qemu's Westmere the
  v2 binary gave 5 of 7 smoke runs to the bit (T1/drum_p1.2mm and
  T2/r4_stroke differ in last bits), and 38 of 38 reference runs within
  the tolerances, 28 to the bit (worst 0.60 of the tolerance, L5/stroke's
  trajectory tension; `out/v1/V.8/v2-westmere-38.txt`). The cause is
  glibc: on this machine, `GLIBC_TUNABLES=glibc.cpu.hwcaps=-AVX2` or
  `=-FMA` reproduces the same two differences **with the v3 binary too**,
  whose own fused multiply-adds are inline `vfmadd`: glibc's maths
  functions (`sin`, `exp`, ...) have FMA variants it picks by CPU, and the
  non-FMA ones round some last bits differently. (`-AVX2_Usable`, the
  pre-2.33 tunable names, change nothing.) The LU's `mul_add` through
  libm's `fma` is exact, as the row says. So the refusal's message says
  "the same equations, slower; on this CPU some results may differ in
  their last bits (the C library's maths functions), within Involve's
  stated tolerances", and the README says so.
- *The static build's line*: `Probe::NotBuilt`, printed `gpu: none (static
  build, no probe)`; `tools/release.sh` and CI's static Linux step grep
  for the words. (The old `NO_PROBE` sentence is gone; only `version`
  printed it.)
- *The platform comparison* (`crates/involve/tests/platform.rs`): phase
  R's `compare_reference.py --files` rewritten in Rust so CI on each
  platform needs only the repository: q and tension 1e-6 relative / 1e-9
  m-rad / `NEWTON_TOL` N (imported), trajectory's t, X, Q, angle, x,
  tension likewise, its constant fields equal, every array's dtype and
  shape, the metas key for key (scene and version aside), the same frames
  and steps and halvings within 1 % (none where the reference has none),
  events.csv's rows equal with differing values numbers within the
  tolerance, summary.md masked (Newton count and energy reported when not
  to the bit). Any binary (`INVOLVE_PLATFORM_BIN`, through
  `INVOLVE_PLATFORM_RUNNER`): `the_smoke_runs_within_the_tolerances`
  (fast tier; **to the bit when the binary's target is
  x86_64-unknown-linux-gnu**) and `the_reference_runs_within_the_tolerances`
  (full tier: R.8's 38 runs, each started with its checks, as the
  manifest says they pass); `the_tolerances_judge_what_they_should` on
  known numbers. Shown to detect: the v2/Westmere smoke run failed its
  bit requirement on exactly the two runs that differ.
- *The smoke subset gains `T2/r4_stroke`* (scene, events, summary, two
  npz; 1.1 MB; the meshes shared): the row's "r4" in every platform's job
  had only r4_broken's 25 steps. The bit test passes on it (smoke.rs:
  seven runs).
- *`tools/platform-check.sh BINARY [RUNNER]`*: version (a Linux binary
  must be the static build), a clean run (an empty folder with the binary
  and T1/stop, `env -i` - Windows keeps SYSTEMROOT - then `--force` over
  its own four files, the same bytes: the rename over existing files on
  each platform), the smoke comparison (`PLATFORM_CHECK_FULL=1` adds the
  38). bash 3.2 safe (macOS); shellcheck clean.
- *CI* (`.github/workflows/ci.yml`, actionlint clean): the `release`
  job's matrix (x86-64 and arm64 Linux, macOS arm64, Windows x86-64, each
  on its own runner) runs `platform check` after its build, and runs on
  `workflow_dispatch` too (publishing stays tag-only); the checks job
  installs `qemu-user` and sets `INVOLVE_REQUIRE_QEMU`; `.gitattributes`
  keeps `tests/**` and `crates/*/tests/**` free of line-ending conversion
  (a Windows checkout's autocrlf would have changed events.csv).
- *Also*: `tools/release.sh` made `OUT` absolute (a relative one failed at
  the copy, found running it); `golden.rs` takes `INVOLVE_GOLDEN_RUNNER`
  (below); STABILITY.md's platform rows (the CPU, rename, signals, bit
  equality, and the V.6 verifier's backslash row: 65, not 74, and
  `--no-check` runs, checked by hand in `out/v1/V.8/bs/`); `.cargo/
  config.toml`'s comment; CHANGELOG.

**The machines and their numbers.**

| Machine | CPU | What ran | Result |
|---|---|---|---|
| This workspace, Linux x86-64, glibc 2.42, kernel 6.12 | Intel Core i7-12700K (20 threads; AVX2, FMA) | dev build: the gate; static release binary (`tools/release.sh` on 802538c, sha256 `d29f6d72...`): `platform-check.sh` with `PLATFORM_CHECK_FULL=1`, the golden test, a chroot | **to the bit**: 58 golden runs 232 files 0 moved (static, 25.3 s of runs); 38 of 38 reference runs to the bit; smoke 7 of 7; chroot (binary, scene, two meshes; `env -i`): version, run (events.csv the reference's), check |
| The same, as older x86-64 CPUs | qemu-x86_64 10.2.1 `-cpu` Westmere, SandyBridge, IvyBridge, Opteron_G5; Haswell | the v3 binaries; the v2 build | v3 refused by name, 69; on Haswell it runs; v2 on Westmere: 38 of 38 within the tolerances, 28 to the bit |
| Linux arm64, emulated | qemu-aarch64 10.2.1 (user mode) on the i7-12700K | static arm64 binary (`54a8a561...`): `platform-check.sh ... qemu-aarch64` full; the golden test through `INVOLVE_GOLDEN_RUNNER`; a chroot | **38 of 38 within the tolerances, 38 of 38 to the bit** (R.8 had judged them only by the tolerances); smoke 7 of 7 to the bit; golden 192 of 232 files to the bit, 40 differ (15 L5 runs: the cycles, cycles3, push, push_lock_shim, the friction sweep's 0.05/0.06/0.11-0.15; not judged further, the row asks the 38); chroot holding the binary, a static qemu-aarch64 (nixpkgs' pkgsStatic) and T1/stop: version and run, events.csv the reference's |
| Linux arm64, native | - | CI `release` job, `ubuntu-24.04-arm` | **not yet executed** (no remote; no machine provided) |
| macOS arm64 | - | CI `release` job, `macos-14`: build, `otool`, `platform-check.sh` | **not yet executed**; `cargo check --release --locked -p involve --tests --bins --target aarch64-apple-darwin` passes here (rustup's 1.93 std, `out/v1/V.8/cross-check.txt`) |
| Windows x86-64 | - | CI `release` job, `windows-2022`: build, `dumpbin`, `platform-check.sh` (git-bash) | **not yet executed**; `cargo check ... --target x86_64-pc-windows-msvc` passes (4 warnings in `fail_well.rs`, its Unix-only helpers unused there: minor, open) |

Why arm64 is to the bit on the 38: glibc's aarch64 libm is compiled with
fused multiply-adds, as the FMA variants x86-64 glibc picks on this CPU
are, and Rust never contracts on its own; where an L5 run's path is long
or near a least-norm step (R.6's chaotic-scene notes) a last bit
somewhere still diverges - the 40 golden files.

**Gate** (`out/v1/V.8/gate.sh`, `gate.txt`, `full.log`): fmt (nightly,
`nix/dev.nix`) 0; clippy `-D warnings` default, `--all-features`,
`--no-default-features` 0; `cargo doc --no-deps --workspace -D warnings`
0; `tools/check_reference.sh` 2120 files equal; the full tier
(`cargo test --all --features reference`, `INVOLVE_REQUIRE_QEMU=1`) 59
result lines, **267 passed, 0 failed**, 407 s with its compile (cpu 3,
platform 3 in 4.6 s, smoke 2, golden 1 in 34.0 s, level_5 42 in 32.3 s,
v_reference 1 in 240.1 s); gate wall 420 s. The fast tier 267 ok in
28.0 s (V.6's budget 30 s: r4's stroke in the smoke subset, run three
ways, and the qemu tests added ~4 s; watch it). actionlint and shellcheck
clean. The record's commit was gated again (`gate2.txt`: 267 passed, 0
failed, 436 s; its fmt step caught `golden.rs`'s new call unformatted,
fixed, then fmt and both clippies clean and golden, cpu and platform
re-run: `gate2-after-fmt.txt`, golden 58 runs 0 moved). **The golden
digests unchanged.**

**Open / for the owner**:
- macOS, Windows and native arm64 have never run: the first push of a
  tag or a `workflow_dispatch` runs them; their first failures are this
  rung's kind of work (the job's script has only been dry-run on Linux).
  Windows' console Ctrl-C is still not exercised anywhere (STABILITY.md).
- Exit 69 is a new status; whether the owner wants another number.
- The v2 route is within the tolerances, not to the bit, on a CPU that
  really lacks FMA (glibc, above). The ladder row's "the same bits" holds
  on this machine and is recorded as such.
- `fail_well.rs` warns on Windows (unused Unix-only helpers).

### Ruling during V.8, 2026-11-11: exit 69, and what "same bits" means for the v2 route

Two questions from V.8's builder, ruled so that nothing waits on them:

- **Exit 69** (`EX_UNAVAILABLE`) for a CPU that lacks what the binary was
  built for stays. It is sysexits' number for a service the host cannot
  provide, it is none of the seven already taken (0, 1, 2, 64, 65, 70,
  74), and it is reached before any input is read, so neither 64 nor 65
  fits. The list in `--help`, the README and the lib docs is the eight.
- **"Same bits" for the from-source v2 route** holds as the row meant it:
  the v2 build gives the golden set's bytes on this machine (58 runs, 0
  moved) and on any CPU with FMA. On a CPU without FMA the difference is
  glibc's, not Involve's: libm selects its non-FMA variants (shown with
  `GLIBC_TUNABLES=glibc.cpu.hwcaps=-FMA` on the v3 binary itself, which
  moves the same two smoke runs), and the results are within the
  tolerances (38 of 38 under qemu Westmere, 28 to the bit). The refusal
  message and the README say so. Involve does not ship its own libm to
  close this; that is a v2 question if anyone asks for it.

### V.9 - publishable, 2026-11-11

**Built.** Commits eafa12e (the code, tests, docs, examples, README,
CHANGELOG), 0b98960 (the README's run-through fixes; tagged
`involve-v1.0.0`, local, not pushed) and this record. Nothing outside
`involve/`.

- *Help* (`crates/cli/src/help.rs`): `involve help [COMMAND]`, and
  `--help`/`-h` anywhere on a command's line, print that command's text:
  what it does, every flag with what, its default and why, the exit
  statuses. A unit test scans each parser's body for the `"--flag"`
  literals it matches and holds them to the text both ways (one hidden
  flag, `--panic-for-test`, named as such); another keeps every line
  within 80 columns. Found by it: `involve serve --help` had answered
  "--help needs a value".
- *`involve version --json`*: `{"version", "commit", "target", "features":
  {"gpu_probe", "cpu": [...]}, "gpu": {"probe": "adapter"|"none"|"not
  built", ...}}`, the same facts as the four text lines.
- *`--max-frames N`* (the ruling during V.7): default 10^8 (V.4's
  constant), at most 2^32 - 1 (IVF1's frame index is a u32: the bound the
  format sets, not memory, which `--max-memory` bounds); 0, or more, is a
  usage error (64); a run past it is refused with exit 2 before anything
  is built: `0.2 s at 200 frames/s is 41 frames, more than --max-frames 40
  allows; lower scenario.duration (or --duration) or
  scenario.output_rate, or raise --max-frames (at most 4294967295)`.
  `fail_well.rs` `the_frame_cap_is_a_flag` (raised past a count, the
  memory limit then refuses by its numbers; lowered, the default's run is
  refused; at the count it runs).
- *The scene format reference* (`involve_scene::format`): `SECTIONS` and
  `FIELDS` (about 160 entries: path, type, need - required, a default,
  the reader's table's default, or required when -, meaning, bound),
  written by `reference()` with `validate.rs`'s `LIMITS` and `RULES` into
  `docs/scene-format.md` (`tools/gen_format_docs.sh`). Held by tests,
  mutation-checked: the reader records every key it reads from a
  fixture with every field (`tests/format/every_field.json`), and that
  set is the table's; the dataclass sections are the reader's tables;
  each bound is probed past both ends (and a field the table gives no
  bound is shown to take any value); each required field left out is
  refused; the file is what the code writes (`docs.rs`); the step's
  defaults are the solver's constants.
- *`docs/outputs.md`*: the four files, their arrays, meta and columns,
  the containers' members.
- *Examples*: `capstan`, `drum`, `faults`, `hang`, `stop` - the T1 smoke
  scenes, `involve pack`ed (1.2, 46.6, 2.2, 1.0, 1.6 KB). `docs.rs`
  packs each again with the binary (byte-equal), runs it from its folder
  and compares events.csv with the smoke run's. Shipped as
  `involve-1.0.0-examples.tar.gz` (`tools/pack_examples.sh`: sorted, dated
  1980, 0:0, `gzip -n`; `release.sh` and CI's publish step call it).
- *Version 1.0.0*, and the trajectory meta's `involve` with it. **The
  golden digests were written by 0.2.0 and are kept**: the golden test
  sets a hidden hook, `INVOLVE_TEST_WRITER_VERSION=0.2.0` (at most 32
  printable characters, else ignored), that only the meta's version string
  reads, so every other byte of the 232 files is still compared. The
  alternative, rewriting the digests for a version string, is the "V.9's
  version byte" the V.F record foresaw as a move for the owner; this way
  nothing moved and the stamp's own correctness is a smoke test
  (`smoke.rs` `stamp`: the meta names `CARGO_PKG_VERSION`). For the owner:
  if he would rather have the digests rewritten at 1.0.0 (a recorded
  move, V.F's kind), the hook goes.
- *The release*: `tools/release.sh involve-v1.0.0` twice, in two folders:
  the same SHA256SUMS and the same bytes - x86-64
  `1d0e3e6906a35bc6afcf18792b6914e46055564a729db996c3daba101d4b2de9`
  (5,082,408 bytes), arm64 `a5501bb38794191e33a2498613a59d9f984f10d600499793489bc957e0acc8ae`
  (4,139,368), examples
  `6f3395e0501f728feffcda234862510257b51fe5bbacac37de73722bddacb64a`
  (54,047); 113 s for both. The x86-64 asset through the golden test
  (`INVOLVE_GOLDEN_BIN`): 58 runs, 232 files, 0 moved. macOS and Windows
  are CI's (unrun, no remote; the owner's word: not a blocker).
- *The run-through.* The row asks for an agent with only the README.
  This builder has no Agent tool, and starting `claude -p` in a clean
  folder was refused by the session's permission classifier ("Create
  Unsafe Agents"), so no agent stranger ran. In its place, the README's
  quick start was followed literally: its commands taken from the README
  by a script, run in a chroot holding the three Linux assets (downloaded
  as a browser saves them, not executable), static coreutils, GNU tar,
  gzip and bash, nothing else, under `env -i` (`out/v1/V.9/stranger/`).
  Every step ran as written and printed what the README says: sha256sum
  3 OK; `version` the four lines (commit 0b989607942f, `gpu: none (static
  build, no probe)`); tar made `examples/`; `run examples/capstan.iscene`
  the README's line, exit 0, `capstan.isim` beside it; `view` printed the
  address and, with no browser in the chroot, said so; the page fetched
  and screenshotted from outside (headless Chromium): the post, the cord
  over it to M1 and M2, the panels and the tension scale as described; the
  faults run 6 events, its view listing them on the timeline; `check
  examples/stop.iscene` the start checks and the one WARN the examples'
  README names; `help`, `help run`, `run --help`; `unpack ... -o hang/`.
  Found on the first pass and fixed (0b98960): the docs the README names
  were plain paths a reader of the release could not reach (now links),
  the faults example's events listed one short of six, and no checksum
  command for macOS.
- *Numbers*: the full tier 280 tests ok, 394 s; the fast tier 26.3 s
  (under 30); budgets: cycle 26.63 G (+0.23 %), r4 7.22 G (+0.97 %), r4
  checked 7.39 G (+0.04 %), the binary 5,899,200 bytes (+3.52 %: the help
  and the format tables), startup 0.040 s; clippy (default, all, no
  default features) and `cargo doc -D warnings` clean; nightly rustfmt
  clean; `tools/check_reference.sh` 2120 files equal; golden unchanged.
- *The agent stranger, 2026-11-11 18:10-18:20 UTC, by the coordinating
  session* (the workflow's builders have no Agent tool, so the row's
  criterion was met from outside them). A fresh general-purpose agent was
  given one folder: the README and the three assets of `final1/` with
  their `SHA256SUMS`, told to follow the quick start literally under
  `env -i` with a home of its own, and told to read nothing else on the
  machine. Its verdict: yes, steps 1-5 worked end to end; every exit
  status as documented (0; 74 for the second run without `--force`; 74 for
  a port something else held; 0 after Ctrl-C with the two shutdown
  lines); every quoted output matched word for word (the four `version`
  lines with commit `0b989607942f`; the capstan line, `0.03 s` included;
  the faults line with 6 events, the six kinds in the unpacked
  `events.csv`; `check stop` the table with its one WARN; `help run` and
  `run --help` byte-identical); the viewer fetched with curl (`/` 200
  with the app, its two assets 200, `/api/status` 200 naming 1.0.0,
  `/api/runs` 200 with 51 frames, 3 bodies, 1 cable, 0.25 s); the 3-D
  picture itself unverifiable without a browser, as expected. Three
  literal mismatches, fixed in the README (14d86dd): the printed address
  line carries a `(roots: ...)` suffix the example did not show; a port
  something else holds exits 74 and the quick start did not say so (now
  it does, and it gives `curl .../api/runs` for the browserless case);
  `unpack hang.iscene` gives `scene.json` and the container's
  `involve.json` and no meshes, where the text promised "its meshes" (now
  it says what comes out and points at `stop.iscene` for meshes). Also
  added: the one WARN of `check stop` is meant. Noted, not changed: the
  no-browser line's `(os error 2)` detail, `INVOLVE_NO_BROWSER` only in
  `help`, `help` naming `docs/...` a release user has not got, 1980
  timestamps in the tarball. The run's own log is the agent's report,
  summarised here; its folder `out/v1/V.9/stranger-agent/` is scratch.
- *The release, again*: the tag `involve-v1.0.0` moved to 14d86dd (a
  README change; `git tag -f`, local, not pushed) and `tools/release.sh`
  run twice (`out/v1/V.9/final3`, `final4`): identical `SHA256SUMS` -
  x86-64 `2563c8da2d0a708c4547c22f947d3d5ca7d98f82642b6221d80ddfbe30341e1a`,
  arm64 `5bc1332b9498eaf8135062a3b8395dcb371e305fdab64e39f5b06b5938f0bf1d`,
  examples `6f3395e0...` as before (the README is not in the tarball).
  `version` on the x86-64 asset names `14d86ddcf6ab`. The gate on
  14d86dd (`out/v1/V.9/gate-14d86dd.txt`): fmt and clippy
  (`--all-features`) clean, `check_reference.sh` 2120 files equal, the
  full tier 280 ok in 396 s; the x86-64 asset through the golden test
  (`INVOLVE_GOLDEN_BIN`, `--features involve-testkit/reference`): 58
  runs, 232 files, 0 moved, 20.7 s of runs. The ladder is complete.
- *Open, for the owner*: CI (macOS, Windows, native arm64 assets) still
  unrun (the owner's word: not a concern yet); `ui/` and `vscode/`
  package versions left at 0.1.0 (their own numbering); `involve help`
  names `docs/...` files a release user reaches through the README's
  links, not on disk; the writer-version hook is ruled below.

### Ruling during V.9, 2026-11-11: the golden digests keep the 0.2.0 writer stamp

V.9 bumped the crate to 1.0.0, and the trajectory's npz meta carries the
writer's version, so every npz golden digest would move for a string that
is not physics. The builder kept the digests as they are and gave the
golden test a hidden hook (`INVOLVE_TEST_WRITER_VERSION`) that stamps the
runs 0.2.0 for the comparison; the shipped binary stamps 1.0.0. That
stays: the digests prove the arrays and events have not moved since R.8,
which is what rule 1 protects, and a re-seeded set would prove only that
1.0.0 equals itself. The smoke tests check the real 1.0.0 stamp. The
digests are re-seeded, with a ruling here, only when the arrays are meant
to change.

### Every rung has passed, 2026-11-11 19:00 UTC; Done, by the owner's amendment

V.9 verified (an independent Opus verifier, from outside the workflow:
the gate on HEAD, 60 suites, 280 ok, golden 0 moved, the fast tier 27.1 s;
`tools/release.sh involve-v1.0.0` a third time, byte-identical to
`final3`; its own stranger's run-through of the fixed README from the
assets alone, every quoted output word for word; every row item found).
Every rung V.F, V.0-V.9 has passed its verifier; the ladder ran 2026-11-10
19:30 to 2026-11-11 19:00 UTC, 32 agents, V.2 in three attempts, V.3 and
V.7 in two, the rest in one.

The stop condition **Done**, clause by clause. Met: the tag
`involve-v1.0.0` exists (14d86dd, local: the owner pushes); the stranger's
run-through passed (twice: the coordinating session's agent on
`0b98960`'s assets, the verifier's on the tag's); `STABILITY.md` names a
test or a stated gap for every crash class; the golden digests are those
V.F recorded (`tests/golden_digests.json` unchanged since 802538c, and
R.8's bytes before that). **Not met: "its CI release carries four
binaries."** The release here carries two (Linux x86-64 and arm64, built
and reproduced three times); the macOS arm64 and Windows x86-64 binaries
are CI's only, CI has never run because the repository has no remote, and
the owner's word of 2026-11-11 ("don't worry about CI yet") was about CI,
not an amendment of this condition. So the ladder's rungs have all
passed and the ladder is NOT yet Done. It becomes Done when the owner
either ties the remote and pushes the tag (CI builds the four and
publishes them with the checksums and the packed reference set; the
budgets re-baseline on the runner) or amends this clause to the two
binaries this machine can build. That choice is the owner's (rule 9).

Left for the owner, none a defect of the program (the verifier's
findings and the open items of V.5-V.9): `examples/README.md` mixes KB
and KiB and still says unpack gives "its meshes"; the README says stop's
STLs are "beside the scene" where they are in `meshes/`; the writer-stamp
hook `INVOLVE_TEST_WRITER_VERSION` is compiled into the shipped binary;
`pickled_meta.npz` carries an involve-py path as data; mk2 and r4 remain
in comments; `involve help` names `docs/` a release user has not got;
the first tag push runs CI (macOS, Windows, native arm64, the budgets'
re-baseline on the runner); the mk2 design-check findings (drum inertia,
near-zero vias, thin clearances) await the owner's reading; the fuzz
corpus (22 MB) sits in the workspace repository; the 45 validation bounds
and the vendored `tiny_http` patches are the builder's choices. These are
NEXT-GOAL.md's to take or leave.

### Owner's amendment, 2026-11-11 19:15 UTC: Done with the two Linux binaries

Asked how to close the ladder when the four-binary clause cannot be met
without a remote, the owner chose to amend the clause: Done means the
release carries the two Linux binaries built and reproduced here
(x86-64 `2563c8da...`, arm64 `5bc1332b...`, three builds of the tag
byte-identical), and the macOS arm64 and Windows x86-64 binaries are CI's
on the first tag push. With that amendment every clause of Done holds:
the tag `involve-v1.0.0` = 14d86dd; the two binaries; the stranger's
run-through passed twice; `STABILITY.md` complete; the golden digests
V.F's. **The v1 ladder is Done.** What CI adds when it first runs (the
other two binaries, the published reference set, the budgets' baseline on
the runner) is recorded as the first task of what follows.
