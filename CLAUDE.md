# Involve

Involve is a mechanism simulator for makers: rigid bodies on slides and
hinges, cords over pulleys and onto drums, friction, motors, stops, described
in a scene file; one static binary runs it, checks it, and carries its own web
viewer. This repository is the Rust program. `README.md` is the user's manual,
`GOAL.md` is the authority for the work in progress, `STABILITY.md` the
crash-class register, `CONTRIBUTING.md` the review checklist, `CHANGELOG.md`
the release history.

## Where things are

- `GOAL.md` - the live goal: v1.2, "the viewer as a workbench" (rungs
  M.1-M.6, started 2026-11-13, formerly `NEXT-GOAL.md`): a VS Code-like
  docked shell in which only the user's own view controls move the 3-D view,
  the deferred minimum-list features, serial joints, every deferred fault;
  ends as tag `involve-v1.2.0`. Its design record logs every build and
  verification with a date. v1.1 (the viewer batch N.0-N.7) is tag
  `involve-v1.1.0` = 23d08f7, 2026-11-13, its GOAL.md in history at
  f3267c7. v1 (solid, tested, crash-proof; ladder V.F, V.0-V.9) is tag
  `involve-v1.0.0` = 14d86dd, 2026-11-11, its GOAL.md with every ruling at
  844b5b3. Phase R (rungs R.0-R.8, `.external/involve-py/RUST-GOAL.md`)
  passed 2026-11-10: one binary, tendon mode, checks, the four output files,
  the viewer; bit-identical to Python on x86-64 glibc, 10-40x faster.
- `crates/` - one library crate per architectural part and one binary
  (`Cargo.toml` says why the split). `scene` reads and writes the scene
  format (v1-v3); `geom` is vectors, poses, tendon constructions and exact
  mesh queries; `tendon` the implicit solver, a pure numerical crate (its
  `openblas.rs` reproduces OpenBLAS's arithmetic to the bit, which is why
  `.cargo/config.toml` forces x86-64-v3); `monitors` the start checks and
  route and load monitors; `design` the pre-run design check; `output` the
  four run files (`trajectory.npz`, `tendon.npz`, `events.csv`,
  `summary.md`); `container` the one-file `.iscene` and `.isim` formats;
  `atomic` files written whole or not at all, and the SHA-256; `viewer` the
  HTTP server with the web app compiled in by its `build.rs`; `cli` the
  `run`, `check`, `serve`, `version` commands and the GPU probe; `involve`
  the binary; `testkit` test-only, where the reference set is.
- `ui/` - the web app, TypeScript on Vite. Logic lives in pure modules with
  vitest tests beside them; `main.ts` only wires (GOAL.md ground rule 4).
  `ui/PROTOCOL.md` is the frozen server API, which only grows. `ui/e2e/` is
  the Playwright suite, one spec per rung area, with screenshots the
  verifier looks at in both themes and at 360 px.
- `vscode/` - the VS Code extension, a read-only custom editor for `.isim`
  and `.iscene` that starts `involve serve` and shows the app in a webview.
- `tests/` - fixtures shared by the crates' tests: `golden_digests.json`
  (the byte-exact outputs no rung may move), `reference_manifest.json`,
  `budgets.toml` (performance budgets), `runtimes.csv`, the design-check and
  npz-variant fixtures, the `smoke/` subset.
- `reference/` - the reference set, 2.9 GB, git-ignored, fetched or copied
  in (`tools/check_reference.sh` verifies it against the manifest).
- `fuzz/` - eleven libFuzzer targets, one per reader of foreign bytes
  (`fuzz/README.md`); `tools/fuzz.sh` runs them. `vendor/tiny_http` is the
  HTTP server with the patches those fuzzers forced (`vendor/README.md`).
- `examples/` - the five small scenes the release ships. `docs/` - the
  scene format reference (written by `tools/gen_format_docs.sh`; a fast-tier
  test fails when it is stale) and the outputs.
- `tools/` - `release.sh TAG OUT` builds the static Linux binaries from a
  tag, reproducibly; `build-app.sh` builds the web app into `ui/dist`;
  `bench.py`, `pack_examples.sh`, `pack_reference.sh`, `platform-check.sh`,
  `load.sh`; `browse.py` is the headless-Chromium page fetcher from the
  workspace (below).
- `.github/workflows/ci.yml` - linted (actionlint) but never run: the repo
  is not yet tied to a remote.
- `.external/` - git-ignored, separate codebases kept alongside for reference.
  `involve-py/` is Involve in Python, the reference implementation
  (`INVOLVE-GOAL.md` its authority, Level 5 passed 2026-11-09; outmoded,
  nothing in this repo refers to it except that verifiers use
  `.external/involve-py/tools/notify.py`, the owner's ntfy tool).
  `involve-examples/` is nine mechanisms in Python + CadQuery (relay is also
  a copied e2e fixture in `ui/e2e/fixtures/`), each generated into a scene,
  checked, run and pictured in the viewer, its claim asserted in `tests/`;
  it uses Involve as a stranger would, through the documented format only,
  and Involve does not refer to it. `python3 build.py` (~30 s clean, ~2 s
  warm) writes everything under `out/`, then `python3 -m pytest tests`. Its
  default binary path `../involve/target/release/involve` does not resolve
  from `.external/`, so set `INVOLVE_BIN=../../target/release/involve`.
- `charts/` - Serenity viewers (`*.serenity.html`) for STEP/GLB files.
- The skateboard (`shuffle-mk2`) and lightsaber (`radiant-strike-mk2`)
  projects this workspace once held are separate repositories under
  `~/Projects/`, not in this tree. `shell.nix` still carries their tools
  (ffmpeg, xvfb-run, Mesa) and `requirements.txt` their Python packages.

## Building and testing

```
cargo build --release                      # target/release/involve
cargo test --all                           # the fast tier (every push in CI)
cargo test --all --features reference      # the full tier, needs reference/
cargo fmt --all --check                    # nightly rustfmt: nix-shell nix/dev.nix
cargo clippy --all-targets -- -D warnings  # pedantic, with the guide's lints denied
tools/build-app.sh                         # ui/dist, before a binary that serves it
cd ui && npm test && npm run e2e           # vitest, then the Playwright e2e suite
```

- `cargo` comes from `nix-shell -p cargo rustc clippy rustfmt`; the
  toolchain is pinned to 1.93 in `rust-toolchain.toml`. Needs an x86-64-v3
  CPU (AVX2, FMA); the binary says so and exits 69 on an older one.
- Lints deny `unwrap`, `expect`, `panic`, `todo`, missing docs and all
  unsafe code, with clippy's `pedantic` group on. Code that compiles can
  still fail the gate; run fmt and clippy before calling a change done.
- Full-tier tests and the e2e suite take minutes. Background them.

## Ground rules from GOAL.md

Every rung keeps these; a change that would break one stops and asks.

1. **No output byte moves.** The golden digests are unchanged by every rung.
   The one named exception is M.4's serial joints: a scene format that grows
   a field, with every existing scene's run byte-identical.
2. **The protocol only grows.** The 150 frozen viewer responses hold; new
   data comes through a new parameter or endpoint, written into
   `ui/PROTOCOL.md` in the same commit, bounded, refused by name and fuzzed.
3. **Nothing scene-specific** in the app or the binary.
4. **Logic out of the DOM**: pure modules with vitest tests; `main.ts` only
   wires.
5. **The e2e suite grows with each rung**, screenshots looked at in both
   themes and at 360 px.
6. **The view does not move unless the user moves it**: every rung keeps
   M.1's no-shift test green and adds its own panels and strips to it.
7. **Self-contained and offline**: no network fetch from the app; icons
   inline or vendored with their licence; the binary's size budget holds.

Every reader of a file or request that someone else made refuses by name,
never panics (`STABILITY.md`). A new reader gets a fuzz target and a line in
`STABILITY.md` in the same change.

## Environment

- Everything runs inside `nix-shell` (`shell.nix`); the VS Code terminal
  profile starts one, with `.venv` already activated.
- Install Python packages with `uv pip install <pkg>`. Plain `pip` is the
  system one and fails here.
- `shell.nix` exports `LD_LIBRARY_PATH` with nix libraries because CadQuery's
  OCP needs them. Consequence: a `/usr/bin` binary linked against the system
  glibc can die with `GLIBC_2.xx not found`. The fix is to add the nix build
  of that tool to `buildInputs`, never to unset the path. `curl`,
  `poppler-utils`, `ffmpeg`, `chromium` and `nodejs` are already there.
- GPU containers: `compose.yaml` (git-ignored, local to this machine) gives a
  container the NVIDIA card through CDI (Container Device Interface); the
  spec is at `/var/run/cdi/` because NixOS's
  `hardware.nvidia-container-toolkit.enable` writes it there. Request the
  card with a `deploy.resources.reservations.devices` block, driver `cdi`,
  device `nvidia.com/gpu=all`; no `runtime: nvidia` or `--gpus`. The
  release binaries are static and have no GPU probe; nothing in the test
  gate needs the card.
- `warp-lang` is pinned below 1.12 in `requirements.txt`: later wheels are
  built on CUDA 13 and refuse the 12.8 driver on this machine.

## Git

- Commits are the owner's: `owls <owls@mnty.sh>`. Never commit under another
  identity; check `git log --format=%an` before any push. No Claude
  co-author trailer.
- Commit whenever a coherent change lands and its gate is clean; no need to
  ask. Never push without the owner saying so in the current message.
  Commits are small and named after the change they apply (`involve: rung
  M.2 - the view and the camera`).
- `git check-ignore -q <path>` to confirm what the ignore rules cover. Files
  already tracked stay tracked until `git rm --cached`.

## Conventions

- **Derive, never transcribe.** A number in a message, a doc, a test or a
  filename is computed from the constant it comes from. Most bugs in this
  workspace were a literal that went stale. If a comment must quote a
  number, quote the expression beside it.
- **Guard the thing that erodes silently.** When a change can quietly
  degrade something (a budget, a bound, a byte of golden output), add a
  check that fails, not a comment.
- **A fact lives in one place.** Generated files (`docs/`, `ui/dist`, the
  outputs under `out/`) are never hand-edited; regenerate them with their
  command. Dependencies are pinned; versions that break each other on
  upgrade are recorded once and changed only as a named change.
- Comments explain *why*, often at length, and cite the rung that
  introduced the line. Match that; do not strip them.
- Large artifacts stay out of git: the reference set, `target/`, `out/`,
  `ui/dist`, the virtualenv. Check free disk space before a large download.

## Ways of working

- **Parallelize by default.** Run independent work at once: builds, test
  files, downloads, subagents on disjoint files. A measurement that needs
  the machine to itself says so.
- **Subagents and workflows are allowed**, on one condition: every agent
  runs on **Opus**, never Fable. Fable sessions hit subscription limits
  mid-batch. Pass `model: "opus"`.
- **Order is yours.** A task list's order is the default sequence, not a
  constraint. Reorder, batch or parallelize as dependencies allow, and say
  what you did.
- **Goal mode.** For a rung or a named target, work toward it: drop steps
  that became redundant (saying why) and add the ones the target requires,
  with done criteria up front.
- **Read prior art first.** Before designing a mechanism, read how existing
  systems solved the same problem and say what is borrowed and what is
  different.
- **Leave a handoff.** At the end of a session, GOAL.md's design record says
  what was built, what was learned and what comes next, so the next session
  needs nothing from the chat.

## Iterating efficiently

A change is checked by re-running what it touches, never the whole suite
unless the owner orders it.

- **Smallest case first.** Check that the code runs on the smallest input
  that exercises it (a smoke scene, one vitest file) before anything that
  takes minutes to set up. Full-size runs are for measurements.
- **One case first.** Work a single failing case alone, read its trace
  before changing code, then its family, then a full suite only for a rung's
  gate and only if code changed.
- **Reuse results.** Compare against recorded runs instead of re-measuring
  unchanged cases; name what a result compares against.
- **Time-box.** A case unsolved after three generic attempts gets its
  ceiling recorded in GOAL.md and the work moves on.
- **Targeted tests only.** Run the tests of the crate or module you changed.
  A commit needs the targeted tests green and fmt and clippy clean; the
  full gate runs at a rung's end.

## Measuring

- **Baseline before optimizing.** No performance work starts without a
  measured baseline (`tests/budgets.toml`, `tests/runtimes.csv`). An
  optimization lands with before and after numbers from the same
  configuration: "mk2's motor cycle 7.6 s to under the 5 s budget, same
  scene, same flags, FMA on" (the x86-64-v3 ruling in `.cargo/config.toml`).
- **Decision rule before an experiment.** Write down what result keeps the
  change and what reverts it before launching: "keep if the e2e suite stays
  green and the binary stays within its size budget; revert otherwise". Then run,
  compare, and do what the rule says.
- **Report the bottleneck with the headline.** A benchmark records the
  resources it used alongside its number, so the result says which resource
  was saturated.
- **No silent fallbacks.** If the code runs somewhere or somehow other than
  asked (a different CPU feature level, a disabled optimization), the run
  fails or records it. A benchmark that quietly ran in the wrong
  configuration is worse than no benchmark.
- **The host is contended** (owner, 2026-11-13): timing limits in tests may
  be adjusted for it, with the ruling recorded in GOAL.md.

## Telemetry

- **Instrument as you write.** A script with non-trivial code, and any code
  being debugged, writes timing (every phase and hot loop) and values (the
  quantities that explain behaviour: counts, bytes, cache hits, decisions).
  Leave the writes in; they are part of the code.
- **One sink, one switch.** Writes go through one small module to one JSONL
  file per process, one event per line (`t`, `name`, `kind`, `value`). An
  environment variable turns it on and names the file; off, the calls cost
  nothing.
- **Read it before guessing.** When debugging or profiling, run with
  telemetry on and read the file before forming a theory about where time
  or a wrong value comes from. For the binary, `cargo build --profile
  profiling` then callgrind (this machine allows no perf events).

## Long operations

**Never wait in the foreground for more than 15 seconds.** No blocking
`sleep`, polling loop or long command in the foreground.

- **Background anything over 30 seconds** (`run_in_background`): release
  builds, the full tier, the e2e suite, fuzzing, downloads.
- **Long processes run with fixed CPU and RAM.** Anything over about a
  minute that is not part of the test gate runs in a container from
  `compose.yaml` with an explicit `cpuset` and `mem_limit`, never loose on
  the host.
- **Stall detection.** About a minute after launching a long job, confirm it
  is progressing: log growing, process alive. Repeat every minute until
  confirmed, then wait for the completion notification. If it is not
  progressing, stop it, find the cause, and say so rather than waiting it
  out.
- Verifiers notify the owner through `.external/involve-py/tools/notify.py`.

## Writing

Applies to this file, GOAL.md, the README, docs, commit messages and
messages to the owner.

- Don't over-structure. Short bulleted lists or paragraphs; no nested
  hierarchies, no tables where a sentence works, no headers inside a section
  this size.
- Explain by example. A rule comes with one concrete instance of it, like
  the decision rule above, rather than a longer abstract description.
- No LLM speech patterns. Avoid the patterns the `undash` skill lists
  (`~/.claude/skills/undash/SKILL.md`): em-dash clause-punching, rhetorical
  triads, negative parallelism ("not just X, Y"), colon-summary cadence,
  tell-words such as genuine, robust, crucial and leverage, and
  `**Term** — explanation` bullet openers. This covers chat replies as well
  as files.
- No hedged verdicts. When asked whether something is correct, evaluate each
  statement directly: yes, no, or possibly, then the reason. No openers like
  "mostly right" or "that's close". To "is the cache keyed on the scene
  path?" the answer is "No. It is keyed on the data and the geometry code,
  so two paths to one scene share an entry."

## Gotchas already hit

- Renaming an output leaves the old file behind. Delete orphans after
  renames.
- Some vendor sites 403 the fetch tool; a plain `urllib` request with a
  browser User-Agent usually works. For JavaScript-rendered or
  session-gated pages, `python3 tools/browse.py <url>` drives a headless nix
  Chromium. `claude-in-chrome` has not worked here: it pairs with a browser
  on the same machine.
- The Linux release binaries link glibc statically, not musl: musl's libm
  differs in the last bits and the golden digests would move.
