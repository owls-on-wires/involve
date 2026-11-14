# Involve - GOAL: the documentation, v1.3

**Status: done 2026-11-14** (the record's last entries: D.5's trial clean, version 1.2.1, tag `involve-v1.2.1`, the release). Started 2026-11-14 by the owner (`/goal`: "Write a
comprehensive documentation folder that will be shipped along with the
binary. It should include a description for the cli interface, the
schemas, params, and default values and behaviors for everything. An
agent should be able to read these docs, and be able to build entire
scenes and simulations from them accurately."). This document is the
authority for Involve. v1.2 is done (tag `involve-v1.2.0` = 23057d8d;
its GOAL.md, with every ruling and record, is `GOAL-v1.2.md` at
fb781103 and in history); v1.1 is tag `involve-v1.1.0` = cb3b8bb1, v1
tag `involve-v1.0.0` = 1d634a59. This batch ends as tag
`involve-v1.2.1` (a docs release; the owner may drop the tag).

## Why

Involve's documentation is three pages (`docs/scene-format.md` and
`docs/limits.md`, generated from the code's tables; `docs/outputs.md`,
written), a long README, the viewer's README and each command's
`--help`. The schema is complete; what a scene *means* when it runs is
spread over the code's comments, the record and the examples: how a
joint moves and what carries it, what a cord does at each kind of node,
when a step halves and when the floor accepts it, what each check
refuses and each event names, what every flag defaults to. A person
learns it by reading `involve-examples`; an agent, by reading the
source. The owner's direction: one folder, shipped with the binary,
from which an agent builds whole scenes and runs them and is right.

## Boundary

**In this batch:** everything under "The work" below: the folder
`docs/`, its pages, its runnable examples, its tests, its place in the
release, and the trial that proves it.

**Not in this batch, unless the owner adds it:** changes to what the
program does (a behaviour the docs find wrong or unclear is recorded
and left, or fixed only when it is a refusal's wording or a help
text); the viewer's user guide beyond its README (`ui/README.md`'s
"Using the viewer" stands as the viewer's page); the Python reference;
macOS and Windows builds.

## Ground rules

v1's ten, v1.1's five and v1.2's seven hold (`GOAL-v1.2.md`). For this
batch:

1. **No output byte moves.** The golden digests and the 150 frozen
   viewer responses are unchanged by every rung. A docs rung changes no
   solver, format or protocol code.
2. **Derived, never transcribed.** Every number in the docs (a default,
   a bound, a cap, a threshold, an exit status, a column's name) comes
   from the code's own table through a generator or a test that fails
   when the two differ (`crates/involve/tests/docs.rs` is the pattern:
   the page is what the code writes, or the page's numbers are read
   back and compared). A behaviour stated in words is tied to the test
   or the example that shows it.
3. **Every example runs.** A scene the docs show is a file under
   `docs/examples/`, checked, run and read by a test in the fast tier,
   with the claim the docs make about it asserted from its outputs.
4. **The docs are the only source for the trial.** The trial agent
   (D.5) has the folder and the binary and nothing else; what it cannot
   do from them is a docs fault.
5. **Self-contained and offline**: no link a reader needs to follow
   outside the folder (the README and the viewer's README may be
   copied in or referred to by file); plain Markdown and JSON.
6. **The help is the CLI reference's source.** `involve help` and each
   command's help text are what `docs/cli.md` is generated from; a
   missing flag or default is fixed in the help, and the page follows.

Process (as v1.2's): each rung built by an Opus builder and checked by
an independent Opus verifier that re-runs the gate, reads the pages
against the code and tries to build from them; three attempts;
verifiers send the owner's ntfy. Scratch under `out/next/<rung>/`. The
gate is v1.2's (`out/next/M.6/gate.sh` and `gate_b.sh`, copied).

## Ladder

| Rung | Delivers | Pass |
|---|---|---|
| **D.1** | The folder's shape and its shipping: `docs/README.md` (the index: each page, what it is for, the order an agent reads them in), the pages renamed or placed as the index says, `tools/pack_docs.sh` and the release's `involve-<version>-docs.tar.gz` (`tools/release.sh`, the README's asset table, CHANGELOG), `involve help` naming the folder | Each criterion of *D.1* below **Passed 2026-11-14** (the record's "D.1 and D.2 built" and "D.1-D.4 verified in one pass" entries), built e0c38117: the index with its test, `viewer.md` and `protocol.md` by generators, `tools/pack_docs.sh` and the release's docs tarball, the help's last line; verified at b3d03daa (the generators re-run in a clean archive, the same bytes; the release from HEAD carrying the tarball, 40 entries, the folder byte for byte) |
| **D.2** | The CLI reference `docs/cli.md`: every command, argument, flag, default, cap, exit status and example, generated from the help texts and held to them by a test; the help texts completed where the page shows a gap | Each criterion of *D.2* below **Passed 2026-11-14** (the same entries), built db20eecc: `docs/cli.md` from the binary's help, the flag table's numbers from `limits`, the environment variables, the worked session; verified at b3d03daa (every help block equal to the binary's, every flag run, the session re-run, 15 variables against a grep, eight exit statuses triggered); lesser faults (bounds the help left out, two wrong exit words, the session's file) in the fix round |
| **D.3** | The model's behaviours `docs/model.md`: what each element of a scene does when it runs, in the tendon mode: bodies and their joints, parents and chains, cords and each kind of node, friction, drives, loads, stops, the step and the floor, the start checks, the design check's classes, the events, the output quantities and their units; every number from the code | Each criterion of *D.3* below **Passed 2026-11-14** (the record's "D.3 built" and the verification entry), built 400cd5bf: `docs/model.md`, 49 numbers keyed to `limits` and held by `docs_model.rs`, thirteen small-scene statements held, three literals named for `limits`; verified at b3d03daa (every number, every "Proved by" name, fifteen scenes of the verifier's own against the page); F1, a damped cord snapping taut stopping a run, undocumented, in the fix round before the trial |
| **D.4** | Building scenes `docs/building-scenes.md` with `docs/examples/`: from the smallest scene to a chain with a drum and a design check, each a complete file that runs and a test that holds its claim; recipes for what a maker asks (a pulley, a capstan, a counterweight, a winch, a two-link arm) | Each criterion of *D.4* below **Passed 2026-11-14** (the record's "D.4 built" and the verification entry), built a631c99e: `docs/building-scenes.md`, eight examples under `docs/examples/` with 31 claims held by `docs_examples.rs`, the recipes, four wordings fixed; verified at b3d03daa (every claim re-evaluated by the verifier's own script, six hand calculations redone, a lever on a drum built from the folder alone to eight digits, a pulley block and a winch from the recipes); lesser faults in the fix round |
| **D.5** | The trial: a stranger agent with the folder and the binary builds three mechanisms from a brief and checks their numbers; fix rounds on the docs until it is right the first time | **Passed 2026-11-14** (the record's "D.5, trial 1", "fix round 2" and "trial 2" entries): trial 1 built all three right with ten places left to guess, fixed in round 2 (the damping guidance re-scoped by 336 runs, a counterweight example, the stop faces, per-segment pretension, the capstan's inextensible limit, the no-cord refusal's words, the laid first frame, the remainder step, the zero-length segment); trial 2, a fresh stranger on the corrected brief, built all three right the first time with nothing left to guess but four sentences (a stop's touch, the laid frame in a peak, where a driven body's cords are laid, a stop mesh's plausibility), added after; both strangers' transcripts read nothing but their folder |
| **D.6** | Shipped: version 1.2.1, CHANGELOG dated, the tag, the release built twice from the tag with the docs tarball, compared to the byte | **Passed 2026-11-14**: version 1.2.1 (6fbf5a1b: `Cargo.toml`, the README's asset names, the CHANGELOG dated, the shipped examples packed by 1.2.1, `docs/cli.md` regenerated), its gate 2,035 s and 89 s with every step rc 0 (367 Rust tests, 403 vitest, 177 e2e, the examples, the webview runs; goldens and the 150 responses unchanged), the tag `involve-v1.2.1`, the release built from the tag twice byte-identical with the docs tarball among the assets, the golden test green on the x86-64 asset (the record's last entry) |

Order: D.1, D.2, D.3, D.4 (D.2 and D.3 may run as two builders on
disjoint files), D.5, D.6.

### D.1 - the folder's shape and its shipping

- `docs/README.md`: the index. For each page: its name, one sentence of
  what it holds, who reads it first (a maker, an agent building a
  scene, a developer), and the order an agent should read them in to
  build a scene (the format, the model, building scenes, the CLI, the
  outputs, the limits). The folder's rule: the generated pages are
  marked as such with their generator; the examples run.
- The existing pages placed: `scene-format.md`, `outputs.md`,
  `limits.md` stay; the viewer's "Using the viewer" copied in as
  `docs/viewer.md` by a generator from `ui/README.md`'s first part
  (held by a test), so the folder is whole on its own; `ui/PROTOCOL.md`
  copied in as `docs/protocol.md` the same way.
- `tools/pack_docs.sh OUT VERSION` packs `docs/` (pages and examples)
  as `involve-<version>-docs.tar.gz`; `tools/release.sh` calls it and
  `SHA256SUMS` covers it; the README's asset table and quick start
  name it; the CHANGELOG says so.
- `involve help` ends with a line naming the folder and the tarball.

Pass: the test that the tarball's listing is the folder's; the release
script run once from HEAD with the new asset; the index read by the
verifier against the folder.

### D.2 - the CLI reference

- `docs/cli.md`, generated: the top help, then each command's help as a
  section, then a table of every flag with its default and cap drawn
  from `involve limits --json` where the help names a number, then the
  exit statuses (`limits`' `exit_statuses` section) with the condition
  for each, then the environment variables the binary reads (grep the
  crates for `env::var`), then a worked session (check, run, view,
  pack, unpack, limits on a shipped example, with the real output).
- Generated by a hidden hook or a test (`INVOLVE_WRITE_DOCS=1`, as
  `scene-format.md`) that runs the binary's own help; the fast-tier test
  fails when the page is not what the binary writes.
- Where the help lacks a flag's default or a cap the limits table has,
  the help is completed (ground rule 6), the test holding every number
  in the help to the limits table (`crates/involve/tests/limits.rs`'s
  pattern).

Pass: the generator's test; a reader can run every command on the page
and get the output it shows (the verifier does).

### D.3 - the model's behaviours

`docs/model.md`, written, each section ending with where its statements
are proved (the test or example by name):

- units and frames (SI, the world frame, a body's frame, a parent's);
- bodies: `fixed`, `slide`, `hinge`, `driven`, `free` (what each
  coordinate is, its sign, its zero; mass, inertia, centre of mass);
  `parent` and chains (the child's pose composed with the parent's,
  what trajectory.npz holds, what `angle` and `q` hold);
- cords: `EA`, `damping`, `slack`, `break_load`, `safety_factor`, the
  tension law (taut, slack, the threshold), the overload event;
- nodes: each `kind` (a fixed point, a body point, a wrap with its
  radius and turns and `wound`, a via with its bend radius, a drum with
  its pitch and take-off, a hole), what each does to the cord's path
  and length and tension, what comes off and when (the route events);
- friction: `mu`, `drag`, `parent`, the world, the friction table and
  materials; the sliding law;
- drives: velocity, torque, a motor's current line, `duty_cap`, the
  no-back; what `drive` in the outputs is;
- loads and stops: the gap, the force, `joint_past_stop`;
- the step: `settings.step`, the halving (`HALVINGS`), Newton
  (`NEWTON_TOL`, the iterations), the floor acceptance (what it accepts
  and the summary line), what stops a run and how it says so;
- the start checks (each, what it refuses, `--no-check`), the design
  check (each class, its threshold from `limits`, REFUSE against WARN,
  `acknowledged`, `--design`);
- the events (each kind, its columns, what `where` names), the energy
  balance and what it can and cannot tell;
- the outputs' quantities by name and unit (`outputs.md` holds the
  files; this page holds the meaning).

Every number on the page is read from `involve limits --json` by a
test (`docs/model.md`'s numbers in a table the test parses, or the page
generated in part), so the page cannot go stale on a constant.

Pass: the verifier reads each section against the code and builds a
scene from it; the numbers test.

### D.4 - building scenes

- `docs/building-scenes.md`: a tutorial in steps, each step a complete
  `docs/examples/<n>-<name>/scene.json` (no meshes unless the step is
  about meshes; then a small STL beside it) with what it shows and the
  numbers to expect: 1 a weight on a cord (hang); 2 a slide on an
  incline with friction; 3 a cord over a post (a wrap, the capstan
  law); 4 a hinge with a drive and a stop; 5 a drum winding a cord; 6 a
  two-link chain; 7 a scene the design check refuses, and
  `acknowledged`; 8 a scene with a mesh and a guide. Then recipes: the
  mechanisms a maker asks for (a pulley block, a counterweight, a winch,
  a capstan, an arm), each pointing at the step that builds it and the
  example in `involve-examples` that does it in full.
- `crates/involve/tests/docs_examples.rs` (fast tier): every example
  checks (`involve check`, no REFUSE; WARN only where the page says),
  runs, and its claim holds from its outputs (the number the page
  states, with the tolerance the page states).
- The page says how to read a scene back (`unpack`, the outputs, the
  viewer) and how to go from a maker's sketch to the fields.

Pass: the examples' test; the verifier builds one of the recipes from
the page alone.

### D.5 - the trial

A stranger Opus agent with `docs/` (the folder as packed, in a scratch
copy), the release binary (static, from `tools/release.sh HEAD`) and a
brief naming three mechanisms with their numbers (a counterweight with
a buffer and stops, a capstan with a stated holding ratio, a two-link
arm with a drive holding it at an angle), builds each as a scene,
checks and runs it, reads its outputs, and reports the numbers it got
against the brief's and every place the docs left it guessing. Each
guess or wrong number is a docs fault: fixed (the page, the help, an
example), the gate run, and the trial repeated with a fresh agent until
all three mechanisms are right the first time. The record holds each
round's faults.

Pass: a round in which the stranger builds all three right with no
guess it had to make.

### D.6 - shipped

Version 1.2.1 (`Cargo.toml`, the shipped examples packed again, the
README's asset names, the CHANGELOG dated), the tag `involve-v1.2.1`,
the release built from the tag twice (Linux, with the docs tarball),
compared to the byte, the golden test on the asset. The owner may drop
the tag and ship the docs in the next release instead.

## The work

The owner's words are the directive; the ladder places them: the CLI
(D.2), the schemas (`scene-format.md`, `outputs.md`, `protocol.md`,
D.1), params and defaults (D.2, D.3, `limits.md`), behaviours (D.3),
building scenes (D.4), the proof an agent can (D.5), shipped (D.1,
D.6).

## Stop conditions

- **Done** when D.1-D.6 have passed, each with its record entry, the
  trial's last round is clean, and `involve-v1.2.1` is tagged (or the
  owner has dropped the tag and the docs tarball is built from HEAD).
- **Stop and ask** if a page cannot be true without a change to the
  program's behaviour beyond a wording; if a golden byte or a frozen
  response would move; if the trial's brief needs a mechanism the model
  cannot build.

## Risks

- **A page that is right today and wrong tomorrow.** The generators and
  the numbers tests are the guard; a page with no test is a page the
  next change breaks.
- **The trial agent's knowledge.** An Opus agent may know Involve from
  this session's history; the brief says it has only the folder, and
  the verifier reads its transcript for any source but the docs.
- **Size.** D.3 is the long page; if one builder cannot carry it, it is
  split by section (D.3a bodies and cords, D.3b the step and the
  checks) and the record says why.

## Design record

Newest last.

### 2026-11-14 - started; the owner's goal made a ladder

The owner set the goal in one sentence. The main session made this
document: the folder is `docs/` as it is, grown; the CLI page is
generated from the help, the model page written with its numbers
tested, the examples run in the fast tier, and a stranger agent proves
the whole from the folder alone. Defaults taken, each the owner's to
overrule: the viewer's user guide and the protocol copied into the
folder by generators rather than rewritten; a patch release 1.2.1 at
the end carrying the docs tarball; no behaviour change in this batch
beyond refusal wordings and help texts.

### 2026-11-14 - D.1 built: the folder's shape and its shipping

**Built.** Brief `out/next/D.1/build-brief.md`; commit e0c38117.

- *The index* `docs/README.md`: a table of the pages (each page's name,
  what it holds, who reads it first, what makes it), the order an agent
  reads them in to build a scene (format, model, building scenes, CLI,
  outputs, limits), and the folder's rules (generated pages say so and
  name their generator; every scene shown is under `examples/` and run
  by a test; the folder holds pages and examples only). `model.md`,
  `building-scenes.md` and `examples/` are rows marked "to come (rung
  D.3)" / "(rung D.4)", so the index is whole when they land. Test
  `the_index_names_every_page_of_the_folder`: every file of `docs/` is a
  row, every row is a file or marked to come, a row says "generated by"
  exactly when the page carries a generator's line, and the folder holds
  only `*.md` and `examples/`.
- *The viewer and the protocol copied in.* `docs/viewer.md` is
  `ui/README.md`'s "## Using the viewer" section (to the next level-2
  heading) under a title and a "Copied by" line; `docs/protocol.md` is
  `ui/PROTOCOL.md` with that line under its title. Written by
  `INVOLVE_WRITE_DOCS=1` tests in `crates/involve/tests/docs.rs`
  (`the_viewer_page_is_ui_readmes_using_the_viewer`,
  `the_protocol_page_is_ui_protocol_md`), run by
  `tools/gen_format_docs.sh`; the fast tier fails when either differs
  from its source. Choice taken (simplest reading): word for word, so
  the viewer page still says "PROTOCOL.md" where it means the copy (the
  header line says so) and the protocol page names GOAL.md twice, as
  history, not as a link a reader must follow.
- *The tarball.* `tools/pack_docs.sh OUT [VERSION]` packs `docs/` as
  `involve-<version>-docs.tar.gz` as `pack_examples.sh` packs the
  examples (sorted, 1980-01-01, 0:0, fixed modes, `gzip -n`);
  `tools/release.sh` calls it after the examples, so `SHA256SUMS`
  (`involve-<version>-*`) covers it; CI's publish job packs it too.
  Test `the_docs_tarball_holds_the_folder`: two packs are the same
  bytes, the members are in name order, and the files are the folder's.
  The README's asset table and quick start name it (`tar -xzf
  involve-1.2.0-docs.tar.gz`, start with `docs/README.md`), its Releases
  and Layout paragraphs too; CHANGELOG has an "Unreleased" heading with
  the line. The README names the asset with 1.2.0, as the rest of its
  table, since that is what `tools/release.sh` makes from HEAD until D.6
  sets 1.2.1.
- *`involve help` ends naming the folder and the tarball*: "The
  documentation is the folder docs/ (start with docs/README.md); the
  release ships it as involve-1.2.0-docs.tar.gz." The version is
  `env!("CARGO_PKG_VERSION")` through `concat!`, not typed. No test held
  the overview's last words; `help.rs` gains
  `the_overview_ends_naming_the_docs_folder_and_its_tarball`, and
  `docs/cli.md` (D.2) holds the whole text.

**Found by the gate, Tests changed, Measured.** One gate covers D.1 and
D.2: see "D.2 built" below.

**Open.** Nothing of D.1's.

### 2026-11-14 - D.2 built: the command line's page

**Built.** Commit db20eecc.

- `docs/cli.md`, generated by `the_cli_page_is_what_the_binary_writes`
  (docs.rs; `tools/gen_format_docs.sh`) from the binary itself: the top
  help, then each command's `involve help X` verbatim (checked equal to
  `involve X --help`), then a flag table, the exit statuses, the
  environment and a worked session. The flag table is parsed from the
  help texts (an option line starts `  -`, its description at column 20,
  a test failing if one does not): each flag, what it takes, its default
  in the help's own words (the "Default:" sentence; "required" or "off
  (a switch)" where the help states none), and for the six flags with
  numbers in `involve limits --json` the keys and their values read from
  the document (`run.duration_most`, `run.max_wall_most`, the three
  `run.max_memory_*`, the two `run.max_frames_*`,
  `server.port_default`, `server.decimate_jobs_most`). The exit statuses
  are `limits`' `exit_statuses`, each with its condition.
- *The environment.* Fifteen variables: the two for use
  (`INVOLVE_UI_PORT`, `INVOLVE_NO_BROWSER`), two read when building
  (`INVOLVE_GIT_COMMIT`, `INVOLVE_APP_DIST`) and eleven hidden test
  hooks, each with what it does. Test
  `every_environment_variable_read_is_on_the_cli_page`: every
  `"INVOLVE_..."` literal in the crates' sources and build scripts (the
  test kit aside, `env!` aside) is a row and every row is one, and every
  `env::var` / `env::var_os` call's argument is such a literal or one of
  six named others (cargo's four in the build scripts, `TEST_LACKS_VAR`,
  `test_hook`'s `name`).
- *The worked session* on `examples/capstan.iscene`, run by the
  generator in a scratch folder, stdout and stderr through one pipe as a
  terminal shows them: check, run, unpack, `ls`, `cat summary.md`, view's
  address line (`--no-browser`, the server killed after it), pack (and
  the result asserted to be the shipped file byte for byte), and
  `involve limits`' first block and `run:` section, the other sections
  named. Wall times, the port, the commit and the target are replaced by
  `<seconds>`, `<port>`, `<commit>`, `<target>`, which the page says.
  Checked by hand against the static release binary from HEAD: `check`'s
  output and the summary's energy line are the page's.
- *The help completed* (ground rule 6): `--max-memory` now gives its
  range, "at least 1 byte, under 9.2e18 bytes" (`run.max_memory_least`,
  `run.max_memory_below`). No other flag's default or cap that the
  table has was missing. `limits.rs`'s `run_helps_numbers_are_the_tables`
  became `every_helps_numbers_are_the_tables`: the overview's and every
  command's help, flattened; 13 phrases built from the table's values
  must appear (the five run phrases it had, plus the port default in the
  overview and in serve, `--max-memory`'s range, "past 10^8", "32 bits",
  `--decimate-jobs`' 64, the shutdown's 10 s, the tarball's version);
  then every remaining number must be an exit status written as one
  (the exit status paragraph, "(2)", "exit 1", "exits 2") or one of ten
  named words that are not bounds (`NOT_BOUNDS`: "512M, 16G", "3-D",
  "127.0.0.1", "503", "SHA-256", "x86-64: AVX2", "UTF-8" and the
  like). A number added to a help without its key fails.

**Found by the gate.** Nothing: every step rc 0 at the first run, no
re-run. Found on the way: clippy's pedantic lints on the new tests
(file extensions, single-match, function length), fixed before the
commits.

**Tests changed.** None loosened. `run_helps_numbers_are_the_tables`
grown into `every_helps_numbers_are_the_tables` (5 phrases to 13 and
the residual check). New: docs.rs 6 (viewer, protocol, index, tarball,
CLI page, environment), `help.rs` 1.

**Measured.** Gate (`out/next/D.1/gate.sh`, `gate_b.sh`, copied from
M.6's; logs and `steps*.csv` beside them) at db20eecc, load 9-19. Part
A 2,075 s: fmt, both clippy runs and doc rc 0; `cargo test --all
--features reference` rc 0 in 470 s, 354 passed,
`the_golden_runs_are_the_golden_digests` and `every_v_response` ok (no
golden byte and no frozen response moved); budgets rc 0 in 97 s; vitest
403; e2e 177 passed in 25.0 min. Part B 91 s: involve-examples built,
111 passed and 1 skipped; the VS Code unit tests, `.vsix`, install and
the four webview e2e rc 0. `tools/release.sh HEAD out/next/D.1/release`
rc 0 in 53 s: the two static Linux binaries (commit db20eecc810a),
`involve-1.2.0-examples.tar.gz` and `involve-1.2.0-docs.tar.gz` (50,136
bytes, the seven pages, unpacking to a folder the same as `docs/`), all
four in `SHA256SUMS`. Gate time recorded as `D.1,2075,db20eecc` in
`tests/runtimes.csv`.

**Open.** For D.3 and D.4: their rows in `docs/README.md` say "to
come"; when a page lands, its row's last column changes to "written" or
"generated by ..." (the index test fails until it does) and
`docs/examples/` is packed by `pack_docs.sh` as it is. For the owner:
`docs/cli.md` is the binary's help verbatim, so its words are the help's
(80-column text in code blocks); a reworded help changes the page with
it. The `view` step of the session shows the address line only: the
server's shutdown lines need a SIGINT, which the test (std only) cannot
send.

### 2026-11-14 - D.1 and D.2 built; the docs rungs verified as one pass after D.4

D.1 and D.2 are built (e0c38117, db20eecc; the record's entries above
this one, the gate 2,075 s at db20eecc with every step rc 0, the
release from HEAD carrying `involve-1.2.0-docs.tar.gz`). The main
session's decision on the process: the four docs rungs D.1-D.4 are
verified in one pass by one independent verifier after D.4, reading
the whole folder against the code and re-running the gate once, since
each rung is a page or two and the trial (D.5) is the proof that
matters; a fault the verifier finds in D.1 or D.2 is fixed before the
trial. The ladder rows are marked at that pass.


### 2026-11-14 - D.3 built: the model's behaviours

**Built.** Brief `out/next/D.3/build-brief.md`; commits e587d91b (three
constants) and 400cd5bf (the page, its test, the index's row).

- `docs/model.md`, written, in GOAL.md's order, each section ending with
  "Proved by:" and the tests or fixtures by name:
  - *Units and frames* (SI, the world, a body's frame, a parent's; q zero
    at the scene's pose): `hang_static_stretch`, `t_1_hang_*`,
    `a_body_on_the_world_keeps_its_poses_bits`.
  - *Bodies and their joints* (each kind's coordinate, sign and zero, a
    hinge about +y turning +x toward -z; the generalised mass; `com` and
    `inertia` left out are the origin and zero; the refusals and their
    words): `what_a_scene_may_not_ask_for_is_refused`,
    `exit_65_check_refuses_what_run_refuses`.
  - *Parents and chains* (the child carried, its coordinate relative, the
    chain's inertia, the world poses in trajectory.npz, `angle` and `q`
    the joint's own, what a chain refuses): the three two-link arm
    calibrations, `what_a_chain_may_not_ask_for_is_refused`,
    `a_child_is_carried_by_its_parent`.
  - *Cords* (segments, the lay at rest, at a pretension or with slack,
    the tension law and its threshold, damping, the overload):
    `hang_static_stretch`, `t_1_stop`, the faults run.
  - *Nodes* (end, via, wrap, drum, a hole; each one's path, length,
    `theta`; `s` and `slide` and their sign; what comes off; the capstan
    law at a node): the T.1 capstan, tackle and drum runs, `t_2_windings`,
    `t_1_route_events` and the new small-scene test.
  - *Friction at a joint* (only through a joint entry; a slide's Coulomb
    law and its normal force; `parent`, the table, the world; a hinge's
    drag and thrust bearing; zero on a given motion).
  - *Drives* (angle, velocity, motor and its line, the angle-to-motor
    hand-off, `duty_cap`, `noback`, the current fields unused, what
    `drive` and `motor_torque` hold).
  - *Loads*, *Stops* (the gap's sign, the force, the faces as a plane and
    a point, opposed normals, a stop past at the start flung open,
    `joint_past_stop`).
  - *The step* (the step and its shortening to the frames, Newton, the
    halving, the floor and its words, the least-norm direction, what stops
    a run and its words, the lines a run prints).
  - *The start checks* (`path_invalid` for particle cables only,
    `guides_on_mesh`'s four conditions, the two warnings, the refusal's
    words, `--no-check`), *the design check* (the stroke's poses, REFUSE
    against WARN, enforcement, `acknowledged`, each class's rule with its
    thresholds), *the events* (each kind, its `where` and its values),
    *the energy balance* (each account; what it tells and cannot),
    *the output quantities* (each array by name, unit and sign).
  - *Numbers*: 49 rows, each a key of `involve limits --json`
    (`solver.halvings`, `scene_bounds.CHAIN.high`, `exit_statuses.2`)
    with its value and unit; the prose writes each as `` `key` (value) ``.
- `crates/involve/tests/docs_model.rs` (fast tier, 5 tests): every row's
  value and unit is the binary's; every key of the document the prose
  names is a row and is written with the row's value beside it; every
  number in the prose (code spans and a unit's power aside) that equals
  a value of the document is a value of the table; each section has a
  "Proved by:" paragraph whose every name is a `fn` under `crates/` or a
  path of the repository; and `the_model_pages_statements_hold_on_small_scenes`
  runs thirteen small scenes for what no other test held (below). Mutated by
  hand (a row's value changed, a stray 3600 added) both number tests fail.
- *Three literals named for `involve limits`* (ground rule 2, as M.4a
  did), the same values, so no byte moves: `solver.route_depth_radii`
  (4, the route check's depth reach: a deeper point is `inf`;
  `ROUTE_DEPTH_RADII` in `consts.rs`, the route monitor's `4.0 * r`),
  `solver.stop_opposed` (-0.999, the model's refusal of a stop whose
  normals are not opposed; `STOP_OPPOSED`), `start.guide_tolerance_deflections`
  (2, `guides_on_mesh`'s tolerance in deflections; `TOLERANCE_DEFLECTIONS`
  in `check.rs`, its four `2.0 *`). `docs/limits.md` and
  `tests/limits_keys.txt` regenerated; the limits sweep holds them.
- `docs/README.md`'s row for `model.md`: "written; its numbers are read
  back from `involve limits --json` by a test".

**Checked by a run** (scratch `out/next/D.3/runs/`, `lab.py` and the
`c*.py` scripts): the hang's static stretch and tension (m g L / EA to
the digit); the capstan holding at mu 0.3 and sliding at 0.1 with the
ratio at e^(mu theta), the heavier side's cord running toward the first
node with `slide` > 0; a wrap's whole turn adding a circumference to its
length and a turn to `theta`, a via's adding the turn alone; a wrap's
axis reversed taking the cord round the other side, no event; a drum
paying out by hypot(r, pitch / 2 pi) a radian when turned positively,
either end of the route, winding in when turned negatively, its take-off
moving toward the anchor's `z`, and `wound` snapping to the tangent turn
nearest `anchor + wound`; the drive's sign holding a weight; a stop's
gap, its force (m g + load to the digit), a stop past at t = 0 flung
open in the first step with `joint_past_stop`, opposed normals refused;
slide friction against the world, through a parent and the table, stuck
under its bound, a drag, `friction: false`, and none from the table
without a joint entry; the motor's line, its torque limit, `duty_cap`,
`noback` both ways and one way, an angle table handed to the motor; a
two-link chain's relative `angle`, world `X` and the drives' moments;
each refusal's words (a hinge with nothing to move, `driven` without a
drive, `free`, a motor on a slide, `noback` without a motor, a hinge's
mu without a radius, slack and pretension together, a misspelled cord
field, a drive on a fixed body), the near-miss note; a step forced to
fail (`newton_max` 1): exit 1, eight halvings to h = 3.91e-7 s, the
ABORTED note; the step shortened to the frames; the refusal words of the
start checks and the design check.

**Found on the way** (the page states what the program does; nothing
changed, each for the owner):
1. `involve run --help` and `check --help` say the start checks refuse "a
   cord laid through a part"; that is `path_invalid`, which judges only
   particle cables. A tendon cord through a part starts and is reported
   as `route_through_body` (and by the design check, not enforced by
   default). A help text, so D.2's to reword if the owner wants.
2. A body whose mass would come from `density` and its mesh: `check`
   passes it (exit 0), `run` refuses it (65) with "NotPorted: ... not in
   this engine (no scene of the reference set uses it; phase R's rung
   R.4, CHANGELOG.md)", a refusal naming a rung.
3. "body B: driven without an angle drive": a velocity or motor drive
   also satisfies it; the words name only the angle.
4. A hinge's joint entry naming a `parent` when the hinge has no
   `bodies[].parent` is refused with "hinge friction on B: against the
   world (no parent)", the words the inverse of the case.
5. A slide's joint entry naming a hinge (not its chain parent) as
   `parent`: the friction reads the slide's own rate and its reaction
   reaches nothing; the table's material is all the hinge gives.
6. `drives[].current`, `stall_window` and `stall_fraction` are read and
   bounded, and `scene-format.md` speaks of the `motor_current` and
   `motor_stall` monitors, which the tendon mode does not have.
7. The solver's comment "ds > 0 is cord passing a node toward the end of
   the route" (`solver.rs`): a run shows `s` growing when cord runs
   toward the route's first node; the page says what the run shows.

**Found by the gate.** Nothing: every step rc 0 at the first run, no
re-run. Found on the way: clippy's `only_used_in_recursion` on the new
test and rustfmt's line breaks, fixed before the commits.

**Tests changed.** None loosened. New: `docs_model.rs`, 5 tests. The
limits sweep, unchanged, now finds the three new constants.

**Measured.** Gate (`out/next/D.3/gate.sh`, `gate_b.sh`, copied from
M.6's; logs and `steps*.csv` beside them) at 400cd5bf after the app and
the release binary were rebuilt, load 13-16. Part A 2,288 s: fmt, both
clippy runs and doc rc 0; `cargo test --all --features reference` rc 0
in 551 s, 357 passed, `the_golden_runs_are_the_golden_digests` and
`every_v_response` ok (no golden byte and no frozen response moved);
budgets rc 0 in 115 s; vitest 403; e2e 177 passed in 26.9 min. Part B
119 s: involve-examples built, 111 passed and 1 skipped; the VS Code unit
tests, `.vsix`, install and the four webview e2e rc 0. Gate time
recorded as `D.3,2288,400cd5bf` in `tests/runtimes.csv`.

**Open.** For D.4: `building-scenes.md` applies the page; the
small-scene test is where a statement a recipe leans on can be held. For
the owner: the seven items above.

### 2026-11-14 - D.4 built: building scenes

**Built.** Brief `out/next/D.4/build-brief.md`; commits 9d6fd51d,
e64f82e7, ad6d2b64, 69e96a7c (the four wordings), cc54acd3 (the page,
the examples, their test, the index), a631c99e (CHANGELOG, the pack
script's comment).

- *D.3's four oddities, words only, each with a test of the words.*
  (1) `involve help run` and `check` say the start checks judge a
  particle cable (`cables[]`) laid through a part, and a tendon cord
  through a part is not judged there but is the run's
  `route_through_body` event and the design check's `cord_clearance`
  finding; `docs/cli.md` regenerated, `outputs.md`'s `path_invalid` line
  the same (help.rs `the_start_checks_are_said_to_judge_particle_cables_only`).
  (2) A mass from density and mesh: "body B: a mass from its mesh and
  density is not in the tendon mode; give the body its mass (kg), and its
  com and inertia if it turns", no rung named (exit_codes.rs
  `a_mass_from_density_is_refused_saying_to_give_the_mass`, which also
  holds that `check` still passes it: making check refuse it is a change
  of behaviour, left). (3) "body B: driven without a drive (an angle
  table, a velocity or a motor)". (4) "hinge friction on B: its entry
  names the parent P, but the hinge is on the world (no
  bodies[].parent); a hinge's entry may name only its own
  bodies[].parent" ((3) and (4) in calibrations.rs
  `what_a_scene_may_not_ask_for_is_refused`). `docs/model.md` quotes the
  new words for (2), (3) and (4).
- *`docs/building-scenes.md`*, written: what every scene needs; checking
  and running a step and the notation the numbers are stated in
  (`tension[cord:0]@last`: an array of the outputs, its column by the
  name `meta` gives, a frame); eight steps in GOAL.md's order, each the
  sketch, the fields and why, the scene quoted whole from its file, the
  commands, and its numbers derived by hand with their tolerances:
  1. `1-hang`: 0.5 kg on a cord EA 2000 N, 0.4 m. Tension at rest m g =
     4.905 N (0.001); stretch m g L / EA = 0.000981 m (0.000001); the
     drop's overshoot from the damping ratio 0.2, 1.5266 x 0.000981 =
     0.001498 m (0.00005; the run 0.001478, the implicit step's own
     damping, said on the page).
  2. `2-incline`: 0.5 kg on a 30 degree slope, joint mu 0.2 against the
     world, a cord up the slope over a pulley placed tangent to it, 0.4
     kg hanging. a = g (m2 - m1 sin 30 - mu m1 cos 30) / (m1 + m2) =
     0.6910 m/s^2 (0.001, read between 0.4 and 0.8 s); T = 3.6476 N
     (0.001); friction -0.8496 N (0.0001).
  3. `3-capstan`: two posts, 0.2 kg over 0.1 kg. Rough (mu 0.3,
     e^(0.3 pi) = 2.566) holds: slide 0 (1e-9), tensions 1.962 and 0.981 N
     (0.0001). Smooth (mu 0.1) slips: ratio e^(0.1 pi) = 1.36911 (1e-5),
     theta pi, a = g (M - m e) / (M + m e) = 1.8370 m/s^2 (0.001).
  4. `4-lever`: a 0.5 kg lever on a hinge lifted by a motor (stall 1.5
     N m, duty -1) into a pad at 30 degrees, a 0.2 kg weight on a cord
     from its tip. Angle -0.523599 rad (1e-5); drive -1.5 N m (1e-6);
     tension 1.962 N; stop force (1.5 - 0.424785 - 0.339828) / 0.168205 =
     4.3720 N (0.001).
  5. `5-drum`: a drum r 0.01 m, pitch 0.002, two turns wound, turned -4
     pi by an angle table, 0.3 kg at a pretension of m g. Wound
     4 pi hypot(r, p / 2 pi) = 0.125727 m (1e-6); the weight's q -0.125727
     m (0.00005, the cord's lean); the take-off walks 0.004 m along the
     axis (1e-6); tension 2.943 N (0.001); the cord goes slack for a
     moment, least tension 0 (1e-6).
  6. `6-arm`: a two-link arm, the forearm's `parent` the upper arm, both
     `driven` by angle tables to -30 and +60 degrees, 0.2 kg hung from
     the tip. Forearm angle 1.047198 (relative, 1e-6); its centre of mass
     (0.36806, 0.0875) m in the world (1e-5); the drives -0.69028 and
     -2.34694 N m, the moments about elbow and shoulder (1e-4).
  7. `7-design-check`: a hand pulling a cord at 0.1 m/s over a sheave of
     radius 4 mm, the cord's `min_bend_radius` 6 mm, `design_check`
     true: REFUSE `bend_radius:lift/node 1`; with the `acknowledged`
     entry, NOTED, and the run: the weight rises 0.1 m (1e-4), tension
     4.905 N, the hand's drive (0.5 - 0.1) g = 3.924 N (0.001).
  8. `8-mesh`: step 3's slipping pair round a 30 mm steel bar with a
     mesh (`make_post.py`, 128 sides, 25,684 bytes) and a `cylinder`
     guide, `mesh_deflection` 5e-6, one more turn: theta 3 pi = 9.42478
     (1e-5), it holds (slide 0, 1.962 and 0.981 N), and `check --design`
     passes with no finding; the guide's radius made 0.016 is a
     `guide_off_mesh` refusal.
  Then the recipes (a pulley block, a counterweight, a winch, a capstan,
  an arm), each naming the steps and the `involve-examples` example that
  builds it in full (tackle, counterweight, winch, capstan, arm and
  elbow), as a separate project the reader is not given; reading a scene
  back (`unpack`, the outputs by file, the viewer); and the questions from
  a sketch to the fields.
- *A choice:* GOAL.md says no meshes unless the step is about meshes, and
  step 4 has two (680-byte boxes from `make_meshes.py`): a stop's faces
  are `face` guides, and a guide must lie on its body's mesh, so a stop
  cannot be built without them. The page says so.
- *`docs/examples/<n>-<name>/`*: `scene.json`, the meshes and the script
  that makes them (Python, standard library only; each run once to
  confirm it writes the committed bytes), and `claims.json`: the check's
  WARN and NOTED findings, the run's events, each claim (`says`, the
  page's words; `of`, the quantity; `expect` and `tol` as the page writes
  them) and the variants (a text replacement of the scene, the commands,
  the exit status, the output, and lines the page shows as a block).
- *`crates/involve/tests/docs_examples.rs`* (fast tier, 2 tests, about
  1 s): for each example, `check --json` with no REFUSE and its WARN and
  NOTED lists as claimed, `run` writes the four files with the claimed
  events, every claim holds within its tolerance, every variant gives its
  status and output; the page holds every claim's and variant's words
  (with the claim's expect and tol in them) and step 7's printed check
  output as one block; every `json` block on the page under a line
  naming its file is that file, and every example's scene is shown.
  Mutated by hand (a mass changed in a quoted scene; a tolerance
  tightened to 1e-5), it fails naming the file and the claim.
- *The index*: `building-scenes.md`'s and `examples/`'s rows say what
  makes them; `tools/pack_docs.sh` already packed the whole folder (the
  tarball test passes with the examples in it), its comment updated.

**`model.md`.** Every step's numbers were predicted from it as written;
nothing was wrong. Its changes are the quoted refusal words of oddities
2-4 and one more "Proved by" name.

**Found by the gate.** Nothing: every step rc 0 at the first run, no
re-run. Found on the way: clippy's `too_many_lines` and
`case_sensitive_file_extension_comparisons` on the new test, and an
acknowledged finding's `level` (it keeps REFUSE in `check --json`; its
`noted` field is what marks it), fixed before the commits.

**Tests changed.** None loosened. New: `docs_examples.rs` (2 tests),
help.rs `the_start_checks_are_said_to_judge_particle_cables_only`,
exit_codes.rs `a_mass_from_density_is_refused_saying_to_give_the_mass`;
`what_a_scene_may_not_ask_for_is_refused` gains the cases of oddities 3
and 4.

**Measured.** Gate (`out/next/D.4/gate.sh`, `gate_b.sh`, copied from
D.3's; logs and `steps*.csv` beside them) at a631c99e after the app and
the release binary were rebuilt, load 10-16. Part A 2,074 s: fmt, both
clippy runs and doc rc 0; `cargo test --all --features reference` rc 0
in 487 s, 361 passed, `the_golden_runs_are_the_golden_digests` and
`every_v_response` ok (no golden byte and no frozen response moved);
budgets rc 0 in 105 s; vitest 403; e2e 177 passed in 24.6 min. Part B
93 s: involve-examples built, its tests passed; the VS Code unit tests,
`.vsix`, install and the four webview e2e rc 0. The eight examples run
in about 1 s in the fast tier (debug build). Gate time recorded as
`D.4,2074,a631c99e` in `tests/runtimes.csv`.

**Open.** For the owner: `involve check` passes a body whose mass would
come from its density and mesh while `run` refuses it (a behaviour,
left); the refusal still begins with the error kind's name
"NotPorted:" (the words after it are the maker's); D.3's oddities 5-7
stand. For the verifier (the docs rungs' one pass): build a recipe from
the page alone. The ladder row is the verifier's.

### 2026-11-14 - D.1-D.4 verified in one pass: pass; one fault blocks the trial, fifteen lesser

The independent verifier (Opus; brief `out/next/D.4/verify-brief.md`,
report `out/next/D.4/verify1/report.md`, its scenes and evaluator
beside it) regenerated every generated page in a clean archive (the
same bytes), ran every command and flag of the CLI page against the
binary, checked all 49 numbers of the model page and every "Proved by"
name, ran fifteen small scenes of its own against the model page's
statements (the slide sign, the drum's snap, a via's turns, the damping
law, a stop flung open, the thrust bearing, the angle-to-motor
hand-off), re-evaluated all 31 claims of the eight examples with an
evaluator of its own and redid six hand calculations, and built from
the folder alone a lever lifted by a drum (eight digits against its
hand figure), a 2:1 pulley block and a winch from the recipes. The
release from HEAD carried the docs tarball (40 entries, the folder
byte for byte). **Verdict: D.1, D.2, D.3 and D.4 pass.** One fault
blocks the trial, fifteen are lesser; all placed in a fix round before
D.5:

- **F1 (blocks the trial):** a slack cord with `damping` that snaps
  taut over a via or wrap, catching falling weights, stops the run at
  the halving's floor ("the step does not converge at h = 3.91e-07 s"),
  at every mu and at a step of 1e-5; without `damping` the same scene
  runs. No page says so. **Ruling**: the docs say it, where cords and
  the step are described and in the tutorial's counterweight recipe,
  with the workaround (no `damping` on a cord that goes slack and
  catches a load; or a cord laid taut), and an example variant that
  shows the stop and the run; the solver's behaviour itself is recorded
  for the owner (a solver change is outside this batch).
- Lesser, each fixed: help texts naming bounds the code enforces
  (`--jobs`, `--max-steps`, `--max-frames` at least 1; `-q` with
  `--progress`; `--port` 0-65535; `--decimate-jobs`' row; `run` without
  `--out`), `unpack`'s and `view`'s wrong exit words (F2, F3), the
  worked session on a file the folder ships (F4: the session packs a
  docs example, or `docs/examples` gains the capstan), the exit-70 hook
  and bare `involve` on the CLI page (F6), the model page's sentences
  (F7 a drag on a world body sliding on a chained body is refused; F8
  the chained joint's `meta.friction` name; F9 the wrap's come-off
  judged with its `turns`; F10 the list values' precision), the number
  test holding unkeyed numbers too (F11), how to check a wrap's side
  (F12: `theta` at the first frame, the viewer), step 7's excerpt said
  to be one (F13), the sketch-to-fields list completed (F14: `wound`,
  `pitch`, `anchor`, `ref`, `quaternion`, the `friction` table,
  `design_check`, the pitch-under-diameter refusal), a node's `ref`
  default for an axis along x (F15), weak "Proved by" names replaced
  (F16).

The verifier handed back before its gate's budgets, vitest, e2e and
part B had reported (the full tier was green: 361 tests, goldens and
the 150 responses ok); the fix round's gate covers the folder whole.

### 2026-11-14 - D.1-D.4, fix round 1: the sixteen faults fixed

**Built.** Brief `out/next/D.4/fix1-brief.md`; commits 8920d449 (F1),
10bf459d (F2, F3, F5, F6), 79b29871 (F4), dafdbc09 (F7, F8, F10, F11,
F15, F16 and F12's model paragraph), 0ae88b6f (F9's test), d3c828c8
(F13), bb9f52f2 (F12), a2810a10 (F14), c18100da (CHANGELOG). No solver,
format or protocol code changed; the help texts and one description
string of the scene format's table (a node's `ref` default) did.

- **F1, a damped cord that snaps taut.** Characterised by runs (scratch
  `out/next/D.4/fix1/f1/`, `lab.py` and `a1.py`-`a10.py`). The rule the
  runs gave: a cord with `damping`, slack over a `via` or a `wrap`, stops
  the run ("the step does not converge at h = 3.91e-07 s", exit 1) at
  the moment one segment comes taut while another is still shorter than
  its rest length. What showed it: two weights dropped on a cord laid
  with `slack` over a via or wrap, 80 scenes at random (masses, heights,
  slack, mu, node kind): 79 stopped at the first catch with damping
  0.004 s, 79 with 1e-5 s, all 80 ran without damping; a weight dropped
  over a via to a fixed end, at every EA (2000, 6000), wrap radius (10,
  40 mm), mass, slack and height tried: all stopped at the first catch;
  a drum winding in a slack cord over a via onto a level block: stopped,
  fast or slow. Damping from 1e-6 to 0.004 s, mu 0 to 1, `step` 1e-5 and
  1e-6, `newton_max` 200 and `newton_tol` 1e-6 and 1e-4 change nothing;
  no run's summary had a step taken at the floor. What runs: the same
  without damping; a damped cord with no inner node, end to end (60
  random hangs, EA 200-20000, slack to 0.1 m) or drum to end (20): all
  caught and ran; two equal segments taking equal shares of the slack
  (weights at the same height: a height difference of 0.1 mm ran with
  0.01 m of slack, 1 mm stopped); a cord laid taut to a fixed end whose
  weight is thrown up by a load and caught again (32 of 32: the fixed
  segment stays at its rest length, so both come taut together); a cord
  laid taut that never goes slack. Why, as far as the code shows
  (`solver.rs`, the tension law): the node must balance a taut segment
  against a slack one; undamped, the cord runs over the node until the
  taut segment is at its rest length and carries nothing, but a damped
  segment that has just come taut carries `EA` x `damping` x its strain
  rate there, so no place of the node balances at any step. The
  calibration `the_counterweight_pushed_at_0_7_s_runs_to_its_end`, a
  damped cord over a wrap caught several times, runs (17 halvings, one
  step at the floor): there the car's segment sits at its rest length
  on the buffer, the case that runs. Written in `model.md` ("Cords": the
  rule, what stops, what runs, what to do; "The step": the case a maker
  meets, a shorter step no help), `building-scenes.md` (step 1 where
  `damping` is introduced, step 2's slack cord, the counterweight
  recipe, the sketch's cord question). Held by `2-incline`'s two
  variants (`"slack": 0.02` added: exit 1 with the words; damping taken
  out: runs to its end) and `docs_model.rs`'
  `a_damped_cord_coming_taut_one_segment_first_stops_the_run` (the stop
  at the default step and a tenth of it, its words from
  `solver.halvings`; the undamped, no-node, together and thrown cases
  run). The solver is left: for the owner.
- **F2, F3, F5, F6 (help).** `unpack`: 74 for a folder not empty;
  `view`: 65 only for an `.isim`/`.iscene` that is not a valid
  container, 74 a missing file, any other file served with its folder;
  `run`: `--jobs`, `--max-steps`, `--max-frames` one or more, `--jobs`
  with one scene refused (64), `-q` not with `--progress` (64), a
  scene.json, a folder or an `.isim` needs `--out` (64); `--port` 0 to
  65535 (0 a free port) in `view` and `serve`; the overview says
  `involve` alone prints it on stderr and exits 64. Each reproduced on
  the binary first. `cli.md`: a Bounds column held to each flag's help
  words (`FLAG_BOUNDS`), `--decimate-jobs`' default key shown by its rule
  (`MACHINE_KEYS`: half this machine's cores, so the page is the same
  everywhere), the hidden `involve version --panic-for-test` listed and
  run (exit 70), bare `involve` run (64, the overview on stderr).
  `limits.rs`' `NOT_BOUNDS` names the port range and port 0; no new
  limits key (the lower bounds are written as words, "one or more").
- **F4.** The session packs `docs/examples/3-capstan/scene.json` (in a
  scratch `docs/examples/3-capstan/`, as the folder that holds `docs/`)
  into `capstan.iscene`, then check, run, unpack, summary, view, pack
  again (held to the first pack byte for byte), limits; the overview's
  Try names the same three commands. Nothing is copied into `docs/`.
- **F7, F8.** A drag on a chained joint is taken along the joint's own
  coordinate and its `meta.friction` row is `body|` whether or not the
  entry names its parent (the run shows `Car|` for both); a world body
  sliding on a chained body is refused even with a drag alone. Test
  `a_chained_joints_drag_is_taken_and_a_slide_on_it_refused`.
- **F9.** A wrap comes off when its arc plus its whole turns goes below
  zero (`route.rs`: `dth` includes `turns`); `wrap_deg` includes them.
  Test `a_wrap_comes_off_with_its_turns_unwound` (a cord straightened
  past a post: `route_unwrap` with no turns, none with one).
- **F10.** A list value is written in full, each element the shortest
  decimal that reads back (`values_print_as_python`).
- **F11.** `docs_model.rs`' `every_number_equal_to_a_limit_is_keyed_or_named`:
  every number of the prose equal to a value of `involve limits --json`
  is beside its key, an exit status written as one, or in a phrase of
  `UNKEYED` (8 phrases); a phrase naming a key is held to the key's value
  ("within 4 times one double's" to `solver.floor_ulps`). Mutated by
  hand: a stray "8 halvings" and the floor's 4 made 5 each fail.
- **F12.** `model.md`'s wrap and step 2: nothing reports a wrong side;
  `theta` at the first frame is the drawn turn (step 2: 2.0944 rad,
  a claim), the far side larger (3.3414 against pi on a post, held by
  `a_wraps_side_and_a_nodes_ref_are_as_the_page_says`); step 2's variant
  with the axis reversed runs with no event and `check --design` finds
  nothing; the viewer draws it crossed.
- **F13.** Step 7 shows `involve check scene.json`'s whole output (7
  lines, the last on stderr) and says what each part is; a variant's
  commands now run in the copy's folder on `scene.json`, and a command
  marked `whole` is held to its output exactly.
- **F14.** "From a sketch to the fields" rewritten by part (the scene, a
  body, a node, a drum, the cord, friction, drives and loads, stops,
  guides by kind, the design check); test
  `the_sketch_to_fields_names_every_field_a_maker_must_set` walks
  `scene-format.md`'s required fields of the twelve sections a maker
  writes (47 fields) and 16 more that have no default or that F14 named,
  and the pitch-under-diameter `drum_capacity` refusal.
- **F15.** A node's `ref` left out is its body frame's x made
  perpendicular to the axis, its y for an axis within 25.8 degrees of x;
  a `ref` along the axis is refused (65, "a zero direction"). In
  `model.md`'s drum paragraph and `scene-format.md`'s row (its default
  "from the body's x", generated from `format.rs`). Held by the same
  test as F12.
- **F16.** Every "Proved by" re-read: `t_1_work` out of Bodies and
  Drives (examples 4, 5, 6, 7 instead), `t_1_stop` and
  `the_examples_are_the_smoke_scenes_packed_and_run` out of Cords
  (example 1, 2 and 5 and the F1 test instead); the examples' `claims.json`
  named where they prove a section. A test that skips without the
  reference set is written "(full tier)", and the page's intro says so;
  `every_section_names_the_tests_that_prove_it` holds the mark both ways
  (a let-else return first, or a file whose module docs say it is skipped
  in the fast tier) and that every section has a fast-tier proof. It
  found two more full-tier tests the verifier had not named
  (`a_guide_moved_off_its_mesh_is_refused`,
  `a_guide_far_off_a_coarse_mesh_is_not_resampled_past_the_cap`).

**Found by the gate.** Nothing: every step of both parts rc 0 at the first run, no re-run.
Found on the way: clippy's `too_many_lines` (the number test split in
two), `manual_contains` and `similar_names` on the new tests; a
module-doc phrase of `docs_model.rs` itself first matched as "skipped
in the fast tier" (the rule now reads `//!` lines only); fixed before
the commits.

**Tests changed.** None loosened. New: `docs_model.rs` 5
(`a_damped_cord_coming_taut_one_segment_first_stops_the_run`,
`every_number_equal_to_a_limit_is_keyed_or_named`,
`a_wraps_side_and_a_nodes_ref_are_as_the_page_says`,
`a_wrap_comes_off_with_its_turns_unwound`,
`a_chained_joints_drag_is_taken_and_a_slide_on_it_refused`),
`docs_examples.rs` 1
(`the_sketch_to_fields_names_every_field_a_maker_must_set`). Grown:
`every_section_names_the_tests_that_prove_it` (the full-tier mark, a
fast proof a section), `docs.rs`' CLI page generator (bounds, the hidden
hook, bare `involve`, the session), `limits.rs`' `NOT_BOUNDS` (10 to
15), the examples' claims (2-incline: a claim and three variants; 7: the
whole output), and a variant's commands run in their folder.

**Measured.** Gate (`out/next/D.4/fix1/gate.sh`, `gate_b.sh`, copied
from D.4's; logs and `steps*.csv` beside them) at c18100da after the app
and the release binary were rebuilt, both parts at once, load 8-21.
Part A 2,018 s: fmt, both clippy runs and doc rc 0; `cargo test --all
--features reference` rc 0 in 461 s, 367 passed,
`the_golden_runs_are_the_golden_digests` and `every_v_response` ok (no
golden byte and no frozen response moved); budgets rc 0 in 98 s; vitest
403; e2e 177 passed in 24.2 min. Part B 105 s: involve-examples built,
111 passed and 1 skipped; the VS Code unit tests, `.vsix`, install and
the four webview e2e rc 0. `tools/release.sh HEAD
out/next/D.4/fix1/release` rc 0 in 55 s: the two static Linux binaries
(commit c18100daf834), `involve-1.2.0-examples.tar.gz` and
`involve-1.2.0-docs.tar.gz` (94,340 bytes, 40 entries, unpacking to a
folder the same as `docs/`), `sha256sum -c SHA256SUMS` OK; the session's
pack and run repeated on the static binary from the unpacked tarball.
Gate time recorded as `D.4,2018,c18100da` in `tests/runtimes.csv`.

**Open.** For the owner: F1's behaviour itself (a solver change, outside
this batch); `involve check` passing a mass from density that `run`
refuses, and D.3's oddities 5-7, as before. For D.5: the trial's
counterweight with a buffer is the F1 case; the docs now say to leave
`damping` out of its cord.

### 2026-11-14 - D.5, trial 1: all three right; ten findings, the rulings

A stranger (Opus; `out/next/D.5/trial1/brief.md`, the folder from the
fix round's docs tarball and the static binary, report
`out/next/D.5/trial1/report.md`, its scenes under `work/`; its transcript
read nothing but the trial folder) built the three mechanisms. Every
number agreed with its hand calculation: the counterweight's tension
and stop forces to 1e-5 N and its landing time to 5e-5 s; the capstan's
holding ratio e^(0.9 pi) = 16.90202 to six digits, the hold case at
`slide` 0, the slip case's acceleration within 0.16 %; the arm's angles
to 1e-8 rad and both drives' torques to 1e-8 N m. It found the trial's
brief contradicting itself (a top stop 60 mm up is reached before an
80 mm drop; the brief is corrected to 100 mm for trial 2) and built
both readings. Its findings, each ruled in the owner's place:

A. The undamped counterweight stopped at t = 7.01 s with "h =
   2.74e-14 s", far under the smallest step: a remainder step at a
   frame boundary after 70,100 steps (the frame time drifted to
   6.99499999999302), with a stop seated. **A solver fault, for the
   owner** (the frame time should be an integer count of steps, not a
   sum); **the docs say** what such an h means and how to avoid it
   (a step that divides the frame interval by a small count, or a
   longer run at a larger step).
B. The docs' damping guidance is wrongly scoped: the stranger's damped
   counterweight ran and settled in 3 s, its undamped one rang for
   seconds; the fix round's 80-scene sweep was of cords laid slack
   catching free-falling weights. **Fix**: the statement narrowed to
   that case (a cord laid with `slack` or dropped on, catching a
   falling load, damped: stops), the advice reversed for a mechanism
   whose cord is laid at its working tension (`pretension`: keep
   damping), both as example variants.
C. Stops need meshes and face guides even where only a gap matters
   (documented); which face is `face_a` (the plane) is not ruled; a
   bracket over a cord must sit off the cord's line. **Fix**: the rule
   (face a on the fixed or larger part, face b the point on the moving
   one) and the placement note.
D. Per-segment `pretension` has no example; a cord laid at rest under a
   near-limit capstan slips in the drop transient. **Fix**: both said,
   with the capstan example's variant.
E. The capstan formula is the inextensible limit: the load's and the
   tail's accelerations differ by the strain factor (1 + e1)/(1 + e2),
   the formula between them. **Fix**: said in step 3 and the model
   page's wrap section.
F, G. "The post's radius" and "30 degrees" ambiguous. **The brief's**:
   corrected (the radius to the cord's centre; raised 30 degrees above
   level, the elbow folded 60 degrees down).
H. A mechanism with no cord cannot be written: the refusal names the
   field, not what to do. **Fix**: the model page and the tutorial say
   the tendon mode needs a cord and that a cord between two fixed bodies
   is harmless; the refusal's words say so too (a wording).
I. `drive` and the forces read 0 at the first frame. **Fix**: said in
   the outputs and model pages (the first frame is the laid state,
   unsolved).
J. A slipping tail reaching the post (a segment's length going to
   zero) stops the run with no event. **For the owner** as a behaviour;
   **the docs say** what it looks like.

Then fix round 2 (B-E, H, I, A's and J's docs), the brief corrected, and
trial 2 with a fresh stranger.

### 2026-11-14 - D.5, fix round 2: the trial's findings fixed in the docs

**Built.** Brief `out/next/D.5/fix2-brief.md`; commits 654ff154 (B),
d948357a (A), ba5980c5 (C), 0f1a195b (D), 81b63cd8 (E), f9ee6e4a (H),
f4063ce4 (I), 0fdd5580 (J), e21f2292 (CHANGELOG). No solver, format or
protocol code changed; two refusals' words did (H). Scratch
`out/next/D.5/fix2/` (`b/` the sweeps, `ex9/` the counterweight's,
`cap/` and `i/` the capstan's and the first frame's).

- **B, the damping guidance, re-scoped by runs.** The fix round's sweep
  re-run (`b/a1.py`-`a10.py`, the same scripts): the same counts, 79 of
  80 slack-laid pairs stopped damped (at `0.004` and `1e-5` s), 80 of
  80 ran undamped; 32 of 32 weights dropped on a slack cord over a via
  to a fixed end stopped; two free weights on one cord, the far one
  thrown up by 10 N, stopped damped at every lay (at rest, `pretension`
  1, 1.962, 4: 16 of 16), and ran when thrown by 6 N (barely slack) or
  with the other end fixed (32 of 32). The stranger's counterweights
  re-run: damped, both ran (the buffer case 27 halved steps) and settled
  to 1e-6 N in 3 s; undamped, still ringing 2.2 N (std) at 3 s. Why the
  buffer case runs: the seated car holds its side of the cord, which
  relaxes to its rest length and no shorter, so the catch is the
  fixed-end case. Two sweeps of counterweights landing on a buffer
  (`b/cw/b1.py`, the stranger's geometry, 216 runs; `ex9/s2.py`, sixty
  made at random, masses 0.5-3 kg, drop 20-120 mm, EA 1000-20000, seven
  lay and damping classes): laid at a `pretension`, 52 of 60 ran at
  damping 0.004 s, 46 at 0.01, 21 at 0.001; laid at rest 53, laid with
  slack 0.01 52 (both 0.004); undamped 60 of 60 at both lays. The
  stops were mostly where the catch's tug lifted the car off its buffer
  (both ends free), but not all: the first candidate for the example
  (drop 60 mm) stopped with the car seated and its side at its rest
  length, and its neighbours (drop 50 or 70 mm, EA, step, masses) ran.
  So the docs say a catch's outcome cannot be told from the scene, and
  give the counts by mechanism. Written in `model.md` "Cords" (the rule,
  three lists: stops nearly always, mostly runs, always runs; what to
  do: lay at the working tension and keep damping, take it out if a
  catch stops and give the ringing time or a larger step, a slack-laid
  cord catching a load takes none) and "The step"; `building-scenes.md`
  step 1, step 2's slack paragraph, the sketch's cord question and the
  counterweight recipe, which now has its own example,
  `docs/examples/9-counterweight` (1.5 kg car, 1.2 kg counterweight,
  50 mm drop, a buffer and a top stop beside the cord, the cord laid at
  13.08 N with damping 0.004 s): six claims (the drop at 0.3 s, landed
  at 0.31 s, the top stop's least gap 0.0344 m, 11.772 N and 2.943 N at
  rest, steady to 1e-5 N over the last half second) and variants
  (undamped: rings 0.256 N over its last half second; undamped at a
  1 ms step for 20 s: steady, 11.772 N). Held by `docs_examples.rs`,
  which grew for it: a variant may carry several replacements (or none),
  its own claims and events, read from its run's outputs, and a claim may
  read `max(A[N] from T)` over the frames from T on.
  `a_damped_cord_coming_taut_one_segment_first_stops_the_run` adds the
  thrown free pair, at rest and laid at 1.962 N: both stop.
- **A, an h far below the smallest step.** Reproduced: the stranger's
  undamped scene stops at t = 7.01 s, h = 2.74e-14 s (0.4 s wall), and
  so does the docs' counterweight with its bracket lowered to 40 mm
  (the counterweight against its top stop, the car hanging, undamped):
  70,100 steps at 1e-4 s, 70,200 at 5e-5 s (t = 3.51 s), t = 7.007 s at
  1000 frames a second; it ran 20 s at 1 ms, 30 s at 0.5 ms, 20 s at
  0.2 ms, 15 s at 50 frames a second, and damped (the same remainders
  converged; 150,002 steps). The run loop (`advance_until`) sums the
  steps; when the sum falls short of a frame's time by more than 1e-12
  of it, a step of that remainder (7.01e-12 s here) is taken and, failing,
  halved 8 times to 2.74e-14 s. Written in "The step"; the counterweight's
  variants hold the stop (exit 1, the words) and the 1 ms twin (20 s,
  14.715 N). The fault itself stays the owner's.
- **C.** "Stops", step 4 and the sketch: face a, the plane, on the fixed
  or larger part; face b, the point, on the moving one; a stop's part
  beside a cord's line, with face b's point on that side; the
  counterweight example builds it.
- **D.** Step 3's two cords are laid at their tensions with a list
  `pretension` ([1.962, 0.981] and [1.5946, 1.1647], the latter from the
  formula's a); variants with the rough post's load at 0.24 kg (0.94 of
  the limit): laid at its tensions, slide 0; laid at rest, 0.000116 m
  slid in the drop (0.24 kg: 1.16e-4 m, 0.25 kg: 4.07e-4 m measured).
  The CLI page's session (on this scene) regenerated: 769 bytes packed,
  6000 Newton iterations, its energy line.
- **E.** The formula is the inextensible limit; the load moves (1 + e1) /
  (1 + e2) times as fast as the tail. Solved with that factor, the load
  1.8371609 and the tail 1.8367663 m/s^2 against the run's 1.8371608 and
  1.8367662. Step 3's claim tightened from 0.001 to 0.00001 m/s^2 on the
  load (1.83716) with a new one on the tail (1.83677); "Friction at a
  node" says it.
- **H.** The refusals of a missing `tendons` section and of an empty
  `cables` list end "a mechanism with no cord may carry one between two
  fixed bodies" (`crates/scene/src/model.rs`, `tendons.rs`; the brief
  named `validate.rs`, where the words are not); the fixtures test holds
  the new words. No reference refusal or frozen response holds them
  (grep of `reference/`). "Cords", what every scene needs, the sketch.
- **I.** The first frame is the laid state: `drive`, `stop_force`,
  `friction`, `motor_torque` and the energy's flows 0, tensions the
  lay's (checked on examples 2, 4, 5, 6: a motor alone reads 0 there
  too). `outputs.md`, "Drives", "The output quantities", step 6 with a
  claim (`drive[Upper]@first` 0).
- **J.** The wrap section and step 3: a segment shrinking to zero
  length stops the run between frames, exit 1, no event. The capstan's
  variant with `--duration 8` stops at t = 0.551189 s with no event, its
  tail's segment 0.0117 m at the last frame. For the owner as before.

**Found by the gate.** Nothing: every step of both parts rc 0 at the first run, no re-run.
Found on the way: the model page's number tests caught counts equal to
limits values (60, 1000, the "over 2 to the" of a new phrase), written
in words or code spans; clippy's `manual_is_multiple_of` on the grown
test; fixed before the commits. Each ruling's commit was made from a
state whose docs tests passed (docs, docs_examples, docs_model; the
fixtures test at H).

**Tests changed.** None loosened; one tightened (step 3's load
acceleration, 0.001 to 0.00001 m/s^2). New claims: 3-capstan 1 and three
variants with claims, 6-arm 1, 9-counterweight 6 and four variants.
`docs_examples.rs`' variants and claim grammar grown (above);
`docs_model.rs`' damped-cord test grown by two cases; the fixtures
test's two refusal phrases to the new words.

**Measured.** Gate (`out/next/D.5/fix2/gate.sh`, `gate_b.sh`,
copied from the fix round's; logs and `steps*.csv` beside them) at
e21f2292 after the release binary was rebuilt, both parts at once, load
8-18. Part A 2,171 s: fmt, both clippy runs and doc rc 0; `cargo test
--all --features reference` rc 0 in 478 s, 367 passed,
`the_golden_runs_are_the_golden_digests` and `every_v_response` ok (no
golden byte and no frozen response moved); budgets rc 0 in 105 s; vitest
403; e2e 177 passed in 26.3 min. Part B 110 s: involve-examples built,
111 passed and 1 skipped; the VS Code unit tests, `.vsix`, install and
the four webview e2e rc 0. `tools/release.sh HEAD
out/next/D.5/fix2/release` rc 0: the two static Linux binaries (commit
e21f22920f27), `involve-1.2.0-examples.tar.gz` and
`involve-1.2.0-docs.tar.gz` (102,193 bytes, 48 entries, unpacking to a
folder the same as `docs/`), `sha256sum -c SHA256SUMS` OK; the
counterweight example and the capstan's 8 s run repeated on the static
binary from the unpacked tarball, and the no-cord refusal's words shown
by it. Gate time recorded as `D.5,2171,e21f2292` in
`tests/runtimes.csv`.

**Open.** For the owner: A's remainder step (the frame time should be
a count of steps, not a sum), J (a segment reaching zero length between
frames, no event), the damped catch itself (F1), and the earlier items
(`check` passing a mass from density; D.3's oddities 5-7). The damped
catch's outcome is documented as counts, not a rule: no scene property
found separates the counterweights that stop from those that run. For
trial 2: the brief's counterweight is the docs' example's mechanism with
other numbers (2.0/1.5 kg, 80 mm); a stranger that copies the example
and keeps damping should expect it to run, but a stop at a catch is
possible and the docs now say what to do.

### 2026-11-14 - D.5, trial 2: clean; the trial passed

A second stranger (Opus; the corrected brief, the folder from fix
round 2's docs tarball and its static binary, report
`out/next/D.5/trial2/report.md`, its scenes under `work/`; its
transcript read nothing outside the trial folder) built all three
mechanisms right the first time: the counterweight's tension and buffer
force to 1e-6 N, its landing time to 5e-5 s, the top stop's least gap
to 3e-5 m of its hand figure; the capstan's ratio to six digits, the
hold at `slide` 0, the slip's accelerations matching the docs'
corrected figures to 1e-6 (and 0.39 % off the brief's inextensible
formula, as the docs now say); the arm's angles to 1e-8 rad and its
torques to 1e-8 N m. The only refusal was its own probe of a scene with
no cord, and the words told it what to do. "Nothing else left me
guessing" but four notes, each a sentence: how to read the moment a
stop engages (not an event: `stop_gap` at a finer output rate), that a
peak over all frames includes the laid first frame, where a driven
body's cords are laid when its table starts away from the drawn pose
(the main session probed it: at the table's t-zero pose), and that a
small stop mesh standing in for a heavy part draws the design check's
density WARN. **Ruling**: D.5 passes; the four sentences are added by
the main session before D.6's gate, no further trial, since none
changed an outcome and each is a statement the pages' tests still
guard.

### 2026-11-14 - v1.3 done: version 1.2.1, tag `involve-v1.2.1`

The folder `docs/` is ten pages and nine runnable examples: the index,
the scene format and the limits (generated), the model's behaviours
(written, every number keyed to `involve limits --json`), building
scenes (written, every example run and its claims held in the fast
tier), the CLI (generated from the binary's help with a worked
session), the outputs, the viewer and the protocol (copied by
generators). It ships as `involve-<version>-docs.tar.gz` beside the
binaries, listed in `SHA256SUMS`, and `involve help` names it. Two
strangers built three mechanisms from it alone; the second was right
the first time with nothing to guess. The version is 1.2.1, the gate
is green on the bump, the ladder's six rows are passed and the status
line says done. The tag is set on the commit that carries this entry;
the release built from it is the next entry.

### 2026-11-14 - the v1.2.1 release, built from the tag

`tools/release.sh involve-v1.2.1` run twice, into `out/v1.2.1/r1` and
`r2` (scratch): the two `SHA256SUMS` are identical -

- x86-64 `10e332d128b4c1458233cb10cdfe87678159fcded65a6eff0965c7714a5f88c8`
  (5,592,280 bytes; 1.2.0's was 5,586,712),
- arm64 `353e4374f9789e437ff3714b46cada35c33413530f4c9fa0866b2d684efc0406`
  (4,532,600),
- docs `63e7d4af596f10f18d41396345de3c6786e3f3b5d6cdf63fa7083269ed42cf4b`
  (102,480; unpacked, `docs/` byte for byte),
- examples `b630140c0c65e121377f5d73d6329fdc62ae314a1ced3da978461f86d83a7afd`
  (54,022).

49 and 48 s. `involve version` on the x86-64 asset: `involve 1.2.1`,
commit `ab28c6954270` (the tag), `gpu: none (static build, no probe)`.
The asset through the golden test (`INVOLVE_GOLDEN_BIN`, `--features
reference`): `the_golden_runs_are_the_golden_digests ... ok`. The tag
is local and not pushed; v1.3's Done condition holds: D.1-D.6 passed
with their record entries, the trial's last round clean,
`involve-v1.2.1` on the commit that carries them.

For the owner, left standing by this batch (behaviours, not words):
the damped cord's catch that stops a run (F1); the remainder step at a
frame boundary after many frames (the frame time summed, not counted);
a segment shrinking to zero length stopping a run with no event;
`check` passing a mass from density that `run` refuses; D.3's
oddities 5-7 (a world slide's friction on a non-chain hinge, the unused
`drives[].current` fields, the solver's `ds` comment).

