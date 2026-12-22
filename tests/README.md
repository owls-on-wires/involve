# tests/: the files the tests read

Every folder and file under `tests/`, the test that reads it and what
writes it (rung AN.3, 2.0.0: the repository's folders named for what they
are; the moves that made this tree are in the 2.0.0 section of
`CHANGELOG.md`).  `crates/involve/tests/files.rs`'s
`every_folder_under_tests_has_its_row` lists this folder, `tests/golden/`
and `tests/fixtures/` and fails on an entry with no row here, or a row
naming an entry that is not there.

The Rust tests live beside their crates (`crates/<crate>/tests/`), the
viewer's end-to-end suite in `ui/e2e/`, the fuzz targets in `fuzz/`; this
folder holds only what they read.  Nothing here is written by a run of the
test suite: each writer below is run by hand, and its output committed.

## The entries

| Entry | What it holds | Read by | Written by |
|---|---|---|---|
| `tests/cases/` | the ladder's cases: a capability's scenes with known answers, one folder each (`scene.json`, `flags`, the meshes it names) | `crates/involve/tests/ladders.rs` (each case run and held to its answer), `crates/scene/tests/fixtures.rs` (the kind lists), the design check's tests, the viewer's tests and the fuzz roots (a case packed as a run, `involve_fuzz::case_isim`), `tools/pack_examples.sh` (the release folder's `examples/`) | by hand, a case each as a capability enters (`CONTRIBUTING.md`, "Adding a capability"), rewritten as version 19 by `involve migrate` at rung AN.6; `winch_stall/make_meshes.py` its meshes (it reads the old layout and refuses to run until ported) |
| `tests/design/` | the design check's fixtures: for each class a scene that triggers it and one a step on the safe side, listed with the level each must give in its `fixtures.json` | `crates/involve/tests/design.rs` (`involve check --json` on each), `exit_codes.rs`, `fail_well.rs`, `guides.rs`, `outputs.rs`, `docs_model.rs`; `crates/viewer/tests/belts.rs`, `springs.rs`; `crates/scene/tests/looks.rs`, `schema.rs`, `shapes.rs`, `strict.rs`; `ui/e2e/belt.spec.ts` | `tests/design/make.py` and the class folders' own `make.py` scripts, run once by hand (`tests/design/README.md`); since rung AN.6 the files are their output as `involve migrate` rewrote it (version 19), and the scripts, which still write the old layout, refuse to run until they are ported |
| `tests/fixtures/` | a folder per reader, most of them read once (below) | | |
| `tests/fixtures/chain/` | the serial-chain scenes | `crates/viewer/tests/chain.rs`, the solver's `TWO_LINK` test, `ui/e2e/chain.spec.ts`, the fuzz seeds | by hand |
| `tests/fixtures/fit/` | the fit ladder's cases, a `params.json` a shape | `crates/involve/tests/fit_ladder.rs` (the mesh built by `involve_testkit::meshgen`) | by hand |
| `tests/fixtures/format/` | `every_field.json`, a scene holding every field of the format | `crates/scene/src/format.rs`'s tests (the format reference), `crates/scene/tests/` | by hand; the layout of versions 1 to 18 until rung AN.7 regenerates the format's table, the one scene the rung AN.6 rewrite left old |
| `tests/fixtures/npz_variants/` | trajectories written by other tools than Involve, for the viewer's tolerant reading | `crates/viewer/tests/npz_variants.rs` | `make.py` beside them, with NumPy (`README.md` there) |
| `tests/fixtures/scale/` | the scale ladder's measurements (`points.csv`, `at4gb.csv`) and its two counters (`counters/`) | `crates/involve/tests/scale.rs`, `fail_well.rs` (it compiles `counters/peakheap.c`) | `tools/profile.sh`'s measurements, copied by hand (`scale.rs`'s header) |
| `tests/golden/` | the golden runs' scenes and meshes, by set (below) | `crates/involve/tests/golden.rs` against `golden_digests.json` | copied from the reference set at rung C.3 (1.4.0), rewritten as version 19 by `involve migrate` at rung AN.6 (no output moved: none had a stay); a scene is never edited otherwise, a move of its outputs is `regen-golden`'s |
| `tests/golden/T1/` | the reference set's T1: level T's small runs (hangs, capstans, tackles, drums, stops, the work and fault runs, the step's effect) | `golden.rs`; `smoke/T1/` runs its five of them | as `tests/golden/` |
| `tests/golden/T2/` | the reference set's T2: r4, a three-section telescoping cascade from a real design (`r4_stroke`, `r4_broken`), its meshes in `T2/meshes/` | `golden.rs`, `guides.rs`; `smoke/T2/` runs both | as `tests/golden/` |
| `tests/golden/L5/` | the reference set's L5: level 5, mk2's six-section telescoping blade under its own motor (cycles, pushes, the lock, the friction sweep, three orientations), its meshes in `L5/meshes/` | `golden.rs`, `guides.rs`, `crates/geom/tests/kept_faces.rs`, the budgets (`budgets.toml`), `tools/load.sh` | as `tests/golden/` |
| `tests/golden/smoke/` | the smoke subset: eight runs' four output files each, frozen to the bit, under `T1/` and `T2/`; each run's scene is the golden run's of its name, except `T1/spring`'s, which is `docs/examples/10-spring/scene.json` (`involve_testkit::SMOKE_DOCS_SCENES`; `README.md` there) | `crates/involve/tests/smoke.rs` (bit for bit), `platform.rs` (by the tolerances, any platform's binary), `involve_testkit::smoke_tree` for the tests that want a whole run | `regen-golden` (`crates/golden`), with the digests |
| `tests/golden/budget_cord_chain/` | the cord-chain class's budget scene | `crates/involve/tests/scale.rs`, the budgets (`budgets.toml`) | by hand for that budget (`budgets.toml`); `involve_testkit::scalegen`'s chain at N = 16 is the same scene, and a test holds the two equal |
| `tests/budgets.toml` | the performance budgets and their baselines | `crates/involve/tests/budgets.rs`, `budgets_file.rs`, `scale.rs`, `limits.rs`, `invariants.rs`, `tools/bench.py` | by hand: a baseline moves as a decision recorded in its version's CHANGELOG section |
| `tests/golden_digests.json` | the binary's digest of each golden run's four outputs, and its step counts | `crates/involve/tests/golden.rs`, `crates/tendon/tests/reference.rs` | `regen-golden` (`crates/golden`) |
| `tests/limits_keys.txt` | every key `involve limits --json` has printed | `crates/involve/tests/limits.rs` | `tools/gen_format_docs.sh` appends; nothing is removed |
| `tests/reference_manifest.json` | the reference set's manifest: every file's size and sha256 and each set's provenance | `crates/involve/tests/reference_set.rs`, `outputs.rs`, `regen-golden`, `tools/check_reference.sh` | `tools/pack_reference.sh` and `regen-golden`'s bookkeeping line |

## T1, T2 and L5

The three names are the reference set's, from the Python ladder the
reference set was frozen from: T1 and T2 are level T's two tiers (rungs
T.1 and T.2, `crates/involve/tests/level_t.rs`), L5 is level 5
(`crates/involve/tests/level_5.rs`).  They name the same runs in each
place they appear:

| Place | T1 | T2 | L5 |
|---|---|---|---|
| `reference/<set>/` (git-ignored, fetched) | the 34 runs' scenes | `r4_stroke` and `r4_broken` with mk2's figures (`expected.json`) | the 22 runs' scenes with mk2's figures |
| `tests/golden/<set>/` | the 34 scenes | the 2 scenes and their meshes | the 22 scenes and their meshes |
| `tests/golden_digests.json`, `runs` | `T1/<run>` | `T2/<run>` | `L5/<run>` |
| `tests/golden/smoke/<set>/` | five of the 34's outputs, and `spring`'s (its scene `docs/examples/10-spring`'s) | both | none |
| `tests/reference_manifest.json`, `sets` | `T1/<run>` | `T2/<run>` | `L5/<run>` |

`reference/` keeps these names: renaming inside the fetched asset would
re-pack 2.7 GB for a cosmetic gain.
