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
| **V.F** | The mesh_deflection fix: `guides_on_mesh` judges a guide against the mesh the scene references, with a tolerance derived from that mesh's own tessellation (its chordal deflection from the guide's primitive, from facet size and dihedral angles), the scene's `mesh_deflection` a floor; a coverage rule (ruling of 2026-11-11 below) so a stop face or land may span a notch or hole in the part. `involve run` on mk2's scenes without `--no-check` | The derived deflection of the fine meshes is the declared 5e-7 (their raw facet sag, 2.3-2.9e-7, is recorded), of the coarse `t` meshes 8-9 µm; every L5 scene passes its start checks and runs without `--no-check` EXCEPT the two lock_shim variants, whose collar_top guides the exporter moves without moving the meshes (B 0.187 mm off: refused by construction, recorded, their runs keep `--no-check`); A's `top` guide passes with the coverage WARN naming its three 20° notches; a guide moved 0.1 mm off its mesh is refused on both a fine and a coarse mesh; `r4_broken` keeps its `route_through_body` refusal (its 37 boundary-sag guide events go, A's top stays as a WARN or a refusal as the rule says - recorded); the L5 arrays and events bit-identical to the golden set; the manifest's expected entries for the 20 passing runs updated with the record saying so |
| **V.0** | Standalone (the folder stays inside the workspace repository for now - the owner ties it to its existing remote later; nothing in this rung depends on that): the web app's source at `ui/` with `ui/README.md`, `tools/build-app.sh` (`npm ci && npm run build`) and `build.rs` bundling `ui/dist`; `PROTOCOL.md` moved; `reference/` and the manifest; the smoke subset; the Python physics checks rewritten as Rust integration tests; the e2e tests under `@playwright/test` in `ui/`; LICENSE (Apache-2.0, the owner's choice of 2026-11-10); `rust-toolchain.toml`; CI on the four targets, a release with checksums on an `involve-v*` tag; CHANGELOG.md | `grep -r involve-py` over the repository finds nothing but history in CHANGELOG and this document; `cargo test --all` passes with `reference/` present and the smoke tier passes without it; the 72 physics assertions and the 7 e2e tests pass against the binary with the same numbers the Python tests asserted; CI green on all four targets (the first run of that workflow, so its failures are this rung's to fix); the golden digests unchanged |
| **V.1** | `.iscene` (zip: `involve.json` magic member with the format version, `scene.json`, `meshes/`) and `.isim` (zip: the `.iscene` members, the four output files); `involve pack` / `unpack`; `run`, `check`, `serve` accept both and folders; `involve run x.iscene` writes `x.isim` beside it; `involve view FILE` serves and opens the browser; the viewer's index lists files and folders; a VS Code extension under `vscode/` registering a custom editor for `*.isim` and `*.iscene` that starts `involve serve` on demand and embeds the viewer, the way `serenity.visualize` opens `*.glb` in this workspace (`.vscode/settings.json`, `workbench.editorAssociations`) | A packed scene unpacks to the same bytes; a run from a folder and from its `.iscene` give identical outputs; the viewer's responses for a run are identical whether served from the folder or the `.isim` (except the run id); the extension installed in this workspace opens an `.isim` from the explorer and the owner confirms it; format versioning tested (a newer version refused by name); fuzzed in V.3 |
| **V.2** | The style guide and the error policy. Google's Rust style guide (google.github.io/styleguide/rustguide.html) adopted: `rustfmt.toml` with its options (`max_width = 100`, `imports_granularity = Module`, `format_macro_matchers`, `hex_literal_case = Lower`; a nightly rustfmt for the check if the stable one ignores them) and the tree reformatted in one commit; clippy's `pedantic` group denied with each allow at its site and its reason, plus `wildcard_imports` and the lints the guide names; the guide's judgment rules (`Rc`/`Arc`, `dyn`, `impl Into`, `#[must_use]`, `#[non_exhaustive]`, iterator chains) as a review checklist in `CONTRIBUTING.md`. No panic reachable from input or I/O; a panic hook naming the bug, the version and where to report, exit 70; `unwrap_used` / `expect_used` denied outside tests with each allow justified at its site; every error names the file, the field or the request; exit codes documented in `--help` and tested (0, 1 run stopped, 2 refused, 64 usage, 70 bug, 74 I/O) | The ~90 unwrap/expect sites classified in the record (proven-unreachable with its reason, or converted); a test per exit code; the hook tested by a deliberate panic behind a hidden flag; every message in a test; the golden digests unchanged |
| **V.3** | Inputs: NaN, inf, negative, zero and absurd values refused at load by field name; structure-aware fuzzing (`cargo fuzz` with libFuzzer, or `proptest` where nightly is unwanted) of every reader: scene JSON, STL, `.iscene`, `.isim`, npz, `events.csv`, IVF1, IVM1, HTTP requests; a corpus under `fuzz/corpus/` committed; a time-boxed fuzz job in CI | Each fuzz target runs 10 minutes locally with no crash, timeout or out-of-memory, and 2 minutes in CI; every crash found during the rung is a regression test; a table of refused values with the message each gives; the golden digests unchanged |
| **V.4** | Runs that fail well: outputs written to a temporary name, fsynced and renamed; disk-full, read-only and unwritable `--out` reported with the path; Ctrl-C finishes the step, writes every file and a `summary.md` marked stopped, a second Ctrl-C kills; progress with ETA on a TTY, quiet otherwise; `--max-steps` and `--max-wall`; a memory estimate before the frame buffers are allocated, refused above a limit with the number; a non-empty `--out` refused unless `--force` | Tests under a filled tmpfs, a read-only target and a SIGINT at a fixed step; a killed run leaves no partial file (checked by name); the estimate within 20 % of the measured peak on L5's cycles3; the golden digests unchanged |
| **V.5** | The viewer bounded: request size, path and query limits, per-request timeouts, at most N concurrent decimations with a queue and a 503 beyond it, the mesh cache's on-disk entries written atomically and verified by digest, graceful shutdown on SIGTERM, an error page from the app when a run is unreadable, tolerant reading of npz written by other tools (NumPy's own writer, older versions) | A load test (`tools/load.sh`: 20 clients, cold cache, the big-drum scene) with no error, no request over its timeout, memory bounded; the cache survives a kill mid-write; the V responses unchanged; the e2e tests pass |
| **V.6** | Tests and measures: the fast tier (`cargo test`, under 30 s, no `reference/`) and the full tier (`cargo test --features reference` or an env flag); callgrind instruction budgets per scene with R.8's counts as the baseline (cycle 26.57 G, r4 7.15 G, +5 % fails); binary size and first-frame startup budgets; `cargo deny`, `cargo audit`, `cargo doc --no-deps -D warnings` in CI; `STABILITY.md`: each crash class (bad input, I/O failure, interruption, resource exhaustion, concurrency, platform) with the tests that cover it and what is not covered | CI runs both tiers (the full tier on a schedule with `reference/` fetched or cached); a budget regression fails CI; the stability document reviewed against the fuzz corpus and the crash classes |
| **V.7** | Involve's own design check: `involve check` and the start of `run` judge the scene as a design - fast, seconds on mk2 - with findings REFUSE / WARN, a region, a reason and, where it can be named, the adjustment; `acknowledged` patterns accept a finding. Scope fixed in the design record before the code: at least cord clearance to every body at rest and along a prescribed stroke, bend radius at each guide against the cord's minimum, wrap and capstan angles within the model's range, drum capacity against the stroke, stops reachable, masses, inertias, stiffnesses and units plausible | Each class with a scene that triggers it and a scene that just does not; mk2's and r4's scenes pass (their findings, if any, recorded and judged by the owner); under 5 s on mk2's scenes; the check never changes a run's outputs; the golden digests unchanged |
| **V.8** | Portability: the x86-64-v3 binary is the one shipped (owner, 2026-11-10); it refuses to start on a CPU without AVX2 and FMA, naming the requirement and the build-from-source route (`target-cpu=x86-64-v2` gives the same bits, slower - proven once); static builds state they have no GPU probe; arm64, macOS and Windows binaries run on real machines against the tolerances; a clean-machine run on each | The tolerance comparison passes on every platform run; the v2 build's bytes equal the v3 build's on x86-64; the record names each machine and its numbers |
| **V.9** | Publishable: README quickstart with example scenes shipped under `examples/`, `--help` for every command, the scene format reference generated from the format's own tables into `docs/`, `involve version --json`, CHANGELOG complete, the v1.0.0 tag and its release assets | A stranger's run-through (an agent with only the README, a clean container and a release asset) from download to viewer with no step missing; the release's four binaries checksummed and the x86-64 one bit-equal to the local build |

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

- **Done** when V.9's tag exists, its CI release carries four binaries,
  the stranger's run-through passed, `STABILITY.md` has no crash class
  without a test or a stated gap, and the golden digests are those V.F
  recorded.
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
