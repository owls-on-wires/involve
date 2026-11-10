# Involve - next

Decided 2026-11-10. From here on Involve is the Rust program in this folder
and it stands alone: the Python engine in `../involve-py` is outmoded and is
only a reference (its frozen outputs are the regression set; nothing new is
written for it). The web UI's source moves in here and is compiled into the
binary. The goal before any new solver capability is a publishable v1:
solid, very well tested, crash-proof. Ladder test cases, the core solver
and the UI's features come after.

Process as before: a `V1-GOAL.md` with rungs and pass criteria, an Opus
builder and an independent Opus verifier per rung, commit per rung.

## First: the mesh_deflection bug, fixed on the Rust side

mk2's exporter writes the fine meshes' `mesh_deflection` (5e-7 m) into
scenes that reference the coarse `t` meshes, so `guides_on_mesh` refuses
every mk2 and r4 scene (up to 0.58 mm on A's top against a 1 µm tolerance)
and every mk2 run needs `--no-check`. Fix it in Rust: the check judges a
guide against the mesh the scene actually references, with the tolerance
taken from that mesh (its measured chordal deflection from the guide's
primitive), the scene's `mesh_deflection` a declared floor, not the truth.
The frozen L5 refusals then become runs; the golden set is updated to the
Rust outputs (the Python comparison stays available, its 22 refusals
recorded as the reference's known difference). All tests pass afterwards.

## v1: the ladder

- **V.0 Standalone.** `involve` as its own repository with its history
  kept; the web app's source (`../involve-py/ui/app`) moved to `ui/` here,
  with one build step (`npm ci && npm run build` → `ui/dist`, run by a
  documented command and by CI, never by cargo) and `build.rs` bundling the
  result; the Python server, `PROTOCOL.md` and the e2e tests moved or
  rewritten against the binary only; LICENSE chosen; `rust-toolchain.toml`
  pinned; CI green on all four targets with a release on every `involve-v*`
  tag; CHANGELOG started. After this rung nothing in `involve` references
  `../involve-py`: not a path, not a script, not a test.
  - The reference set (0.5 GB) copied into a git-ignored folder here
    (`reference/`), the manifest with its digests committed beside it and
    a check that the folder matches the manifest; a small smoke subset
    committed (T1's runs are KB-scale) so CI runs without the folder.
  - The oracle dumps the Rust tests read today (`scene_oracle`,
    `geom_oracle`, `check_oracle`, `lu_oracle`, all written by Python
    tools into `involve-py/out/rust/`) frozen the same way: copied into
    `reference/`, listed in the manifest, never regenerated.
  - The Python ladder's physics checks that run through `INVOLVE_BIN`
    today (`test_levelT.py`'s 30, `test_level5.py`'s 42 and the viewer's 7
    e2e tests) rewritten as Rust integration tests over the binary's own
    outputs, and `binary.py` / `compare_reference.py` retired. This is the
    largest part of the rung; the analytic assertions come across one for
    one, not loosened.

- **V.1 One file per scene and per run.** Two containers, both zip with a
  magic member and a version, so a file is one thing to select, send and
  open:
  - `name.iscene`: `scene.json` plus its meshes. `involve check`, `run` and
    `serve` take it; `involve pack` makes one from a scene folder.
  - `name.isim`: the run - the `.iscene` it came from, `trajectory.npz`,
    `tendon.npz`, `events.csv`, `summary.md`. `involve run name.iscene`
    writes `name.isim` next to it unless `--out` says otherwise.
  Folders of loose files stay readable; the viewer's index lists both.
  `involve view name.isim` serves it and opens the browser. In this
  workspace selecting an `.isim` or `.iscene` in VS Code opens Involve's
  viewer on it, the way a STEP file opens in Serenity: find out how that is
  wired here and do the same.

- **V.2 Error policy.** No panic reachable from any input or I/O; a panic
  hook that says this is a bug and how to report it, exit 70; clippy's
  `unwrap_used` and `expect_used` denied outside tests, with each allow
  justified in place (about 90 today, 49 in the viewer); every error names
  the file and field; exit codes documented and tested.

- **V.3 Inputs.** NaN, inf, negative and absurd values refused at load by
  name (today `"mass": NaN` dies at t = 0 as "SVD did not converge");
  structure-aware fuzzing of every reader - scene JSON, STL, `.iscene`,
  `.isim`, npz, `events.csv`, IVF1/IVM1, HTTP requests - with a time-boxed
  fuzz job in CI and the corpus committed.

- **V.4 Runs that fail well.** Outputs written atomically (temp, fsync,
  rename) so a crash, disk-full or Ctrl-C never leaves a half file;
  disk-full and an unwritable `--out` reported plainly; Ctrl-C finishes the
  step and writes a summary marked stopped, a second Ctrl-C kills; progress
  and ETA on a TTY; `--max-steps` and a wall-time cap (today `--duration
  1e9` runs silently forever); a memory estimate before frames are
  allocated; an output policy (refuse a non-empty target unless `--force`).

- **V.5 Viewer robustness.** Request limits and timeouts; bounded
  concurrent decimations (one level of a big mesh takes up to 47 s today,
  so ten cold tabs is a self-DoS); on-disk cache integrity under partial
  writes; graceful shutdown; a load test (N tabs, cold cache); tolerant
  reading of files other tools wrote; `index.html` served with the app's
  own error page when a run is unreadable.

- **V.6 Tests and measures.** A fast unit tier (`cargo test` under 30 s)
  separated from the reference gate (an explicit flag); the committed smoke
  subset checked for bit equality in CI; a callgrind instruction budget per
  scene as the performance regression test (wall time depends on the host;
  the R.8 figures are the budgets); binary-size and startup-time budgets;
  `cargo deny`, `cargo audit` and `cargo doc -D warnings` in CI; a
  `STABILITY.md` naming each crash class and the test that covers it.

- **V.7 The design check, Involve's own.** A basic scene and design check
  written for Involve in Rust, not a port of the Python `design.py`: fast
  (seconds, so it can run before every run by default), with findings as
  REFUSE / WARN, a region, a reason and, where it can say so, the
  adjustment that would clear it; `acknowledged` patterns accept a finding.
  Its scope is fixed in `V1-GOAL.md` before it is built; a starting list:
  guides on their meshes and routes valid (already), cord clearance to
  every body at rest and along a prescribed stroke, bend radius at each
  guide against the cord's minimum, wrap and capstan angles within the
  model's range, drum capacity against the stroke, stops reachable, masses
  and inertias plausible, units and magnitudes sane.

- **V.8 Portability.** The x86-64-v3 requirement decided: a v2 baseline
  build (same bits, about half the speed) or runtime dispatch of the hot
  kernels; static builds without the GPU probe stated; arm64, macOS and
  Windows run on real machines against the tolerances; the clean-machine
  run on each.

- **V.9 Publishable.** README quickstart with shipped example scenes, a
  `--help` worth reading, the scene format reference generated from the
  format's own tables, `involve version --json`, the CHANGELOG, v1.0.0.

## Alongside

- The open model findings recorded in RUST-GOAL.md (R.4: handover to a
  held motor, `duty_cap`'s Jacobian sign, a seated stop near its stuck
  bound, the unbooked no-back catch; R.2: helical-wrap Jacobian) are fixed
  in Rust when reached; no reference scene reaches them, so the golden set
  does not move.

## After v1

- Ladder test cases for new mechanisms; the core solver (phase C contact,
  a better integrator); the UI's features; the particle solver (R.P, which
  needs a dynamic build for the GPU).
