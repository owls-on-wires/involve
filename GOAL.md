# Involve - GOAL: the documentation, v1.3

**Status: started 2026-11-14 by the owner** (`/goal`: "Write a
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
| **D.1** | The folder's shape and its shipping: `docs/README.md` (the index: each page, what it is for, the order an agent reads them in), the pages renamed or placed as the index says, `tools/pack_docs.sh` and the release's `involve-<version>-docs.tar.gz` (`tools/release.sh`, the README's asset table, CHANGELOG), `involve help` naming the folder | Each criterion of *D.1* below |
| **D.2** | The CLI reference `docs/cli.md`: every command, argument, flag, default, cap, exit status and example, generated from the help texts and held to them by a test; the help texts completed where the page shows a gap | Each criterion of *D.2* below |
| **D.3** | The model's behaviours `docs/model.md`: what each element of a scene does when it runs, in the tendon mode: bodies and their joints, parents and chains, cords and each kind of node, friction, drives, loads, stops, the step and the floor, the start checks, the design check's classes, the events, the output quantities and their units; every number from the code | Each criterion of *D.3* below |
| **D.4** | Building scenes `docs/building-scenes.md` with `docs/examples/`: from the smallest scene to a chain with a drum and a design check, each a complete file that runs and a test that holds its claim; recipes for what a maker asks (a pulley, a capstan, a counterweight, a winch, a two-link arm) | Each criterion of *D.4* below |
| **D.5** | The trial: a stranger agent with the folder and the binary builds three mechanisms from a brief and checks their numbers; fix rounds on the docs until it is right the first time | Each criterion of *D.5* below |
| **D.6** | Shipped: version 1.2.1, CHANGELOG dated, the tag, the release built twice from the tag with the docs tarball, compared to the byte | As v1.2's M.6 end |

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
