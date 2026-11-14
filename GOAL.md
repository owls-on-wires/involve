# Involve - GOAL: the viewer as a workbench, v1.2

**Status: done 2026-11-14** (the record's last entries: walk 5 accepted, version 1.2.0, tag `involve-v1.2.0`). Started 2026-11-13 by the owner (`/goal NEXT-GOAL.md`: the
list collected after v1.1 is now the goal). This document is the
authority for Involve. v1.1 is done (tag `involve-v1.1.0` = cb3b8bb1; its
GOAL.md, with every ruling and record, is in history at b17982bb); v1
is tag `involve-v1.0.0` = 1d634a59 (its GOAL.md at cb166a17). This batch
ends as tag `involve-v1.2.0` (version 1.2.0; the main session's
default, the owner may overrule).

## Why

v1.1 made the viewer general, audited and polished; its closing
walk-throughs passed. What it left: panels that push the 3-D view
about and fold to strips of vertical text; the lines of a physics
viewer's minimum list that were judged not needed then (a ruler, loop,
two times side by side, image and table out, events placed in 3-D,
orthographic); some model and data gaps; and a long tail of small
faults. The owner's direction for this batch: the interface becomes a
docked, dense workbench modelled on VS Code, in which nothing but the
user's own view controls ever moves the 3-D view; and every deferred
item is closed.

## Boundary

**In this batch:** everything in "The work list" below, except what the
owner has excluded:
- macOS and Windows builds (owner, 2026-11-13: "don't worry about the
  builds for other operating systems yet").

**Not in this batch, unless the owner adds it:** live streaming of a
run in progress; capped section faces or a second section plane; the
design check's findings drawn in 3-D; the particle solver.

## Ground rules

v1's ten ground rules (GOAL.md at cb166a17) and v1.1's five hold. In
particular:

1. **No output byte moves.** The golden digests are unchanged by every
   rung. The one exception this batch names is M.4's serial joints: a
   scene format that grows a field, with every existing scene's run
   byte-identical; if any golden byte would move, the rung stops and
   asks.
2. **The protocol only grows.** The 150 frozen viewer responses hold;
   new data through a new parameter or endpoint, in `ui/PROTOCOL.md` in
   the same commit, bounded, refused by name and fuzzed.
3. **Nothing scene-specific** in the app or the binary.
4. **Logic out of the DOM**: pure modules with vitest tests; `main.ts`
   only wires.
5. **The e2e suite grows with each rung** and its screenshots are looked
   at by the verifier, in both themes and at 360 px.
6. **The view does not move unless the user moves it** (item 1, from
   M.1 on): every rung keeps M.1's no-shift test green and adds its own
   new panels and strips to it.
7. **Self-contained and offline**: no network fetch from the app; icons
   inline or vendored with their licence. (The binary's size budget test
   stood here until the owner removed it, 2026-11-13: the record.)

Process (unchanged from v1.1): each rung built by an Opus builder and
checked by an independent Opus verifier that re-runs the whole gate,
reads the code against the criteria and tries to break it; three
attempts; verifiers send the owner's ntfy. Scratch under
`out/next/<rung>/`.

## Ladder

| Rung | Delivers | Pass |
|---|---|---|
| **M.1** | The workbench shell (items 1, 1a): header, activity bar and full-height side column (Files, Bodies, View, Settings), the player right of them, the 3-D view never moved by the UI, triad top right, the run's card bottom right, VS Code's density, no vertical text; with it the layout faults of item 4 | Each criterion of *M.1* below **Passed 2026-11-13** (this record; gate times in `tests/runtimes.csv`), built 4ea3f197, its first verification failed on one fault (a mesh detail change framed the view again) fixed in a1aee91c (the record's "M.1 verified" entry), its second on that fix's own fault (a detail change during the opening mesh load left the run never framed on its meshes) fixed in c80721cc (the record's "M.1 verified again" entry), its third on one more path of the same class (the stroke's framing paid by a detail reload's end under the user's camera) closed as a class in 372a320c (the record's "framing as one rule" entry: `ui/src/framing.ts`, every framing routed through it): `ui/src/layout.ts` pure (one view at a time, the start view, the narrow trip, the column's width, the bar's keys; 12 vitest tests) and `ui/src/framing.ts` pure (14), 278 vitest tests in all; `e2e/shell.spec.ts` 13 tests (no shift at 1400 x 860, 1000 x 700 and 360 x 740 in both themes, the mesh detail changed with the View open on r4, a level picked during the opening mesh load on r4 and cascade, a level picked after the user's orbit with its meshes in after the whole stroke on r4 and mk2_cycle by three ways, no vertical text, the served folder's home fit, the activity bar's keys); every e2e that drove a panel moved to the column, 142 tests green (129 before); axe clean in both themes; the VS Code webview in the editor's dark theme; gate 1,934 s at 372a320c (1,612 s at c80721cc, 1,549 s at a1aee91c, 2,075 s at 4ea3f197), goldens and the 150 frozen responses unchanged |
| **M.2** | The view and camera (item 2 in part, item 4 in part): events placed in 3-D, orthographic, a ruler, the selected body marked in 3-D, picking and zoom faults | Each criterion of *M.2* below **Passed 2026-11-13** (the record's "M.2 built" entry; gate time in `tests/runtimes.csv`), built 9d3c5ccb: `ui/src/eventmark.ts` (12 vitest tests), `ruler.ts` (9), `grid.ts`, `viewmemory.ts`, and `keys.ts`, `pick.ts`, `camera.ts`, `settings.ts`, `framing.ts` grown (`view.test.ts`), 322 vitest tests in all; `e2e/view.spec.ts` 6 tests (every event of the shipped faults run marked where its `events.csv` row says; orthographic kept by Reset and the standard views; the ruler on the relay to under 1e-6 m and 1e-6 deg against `scene.json`; the chosen body boxed and Escape; the drum chosen from its turn; "+" 0.9 to 1e-9; the Up warning; markers at 4 px or more; round grid squares in mm, in and m; a reload keeping hidden bodies, the projection and the camera to 1e-9 m); the ruler joined the no-shift test; 148 e2e green (142 before); gate 1,964 s at 9d3c5ccb (its first, 2,861 s, failed two e2e on faults fixed before the commit), goldens and the 150 frozen responses unchanged |
| **M.3** | Playback, comparison and export (item 2's rest, item 4's rest): loop, two times side by side, image out, table out; the wording and number faults | Each criterion of *M.3* below **Passed 2026-11-13** (the record's "M.3 built", its gate, and "M.3 verified" entries; gate time in `tests/runtimes.csv`), built 3c275238 by a session interrupted before its gate; the gate run by the main session at 4cc463ea (three rulings on the way: every cited hash remapped after the history's rewrite, the instruction baselines moved with the toolchain, `tree.test.ts`'s bound made relative); verified at a76c99fb, pass with five lesser faults (three fixed in the next commit, two to M.4): `ui/src/compare.ts`, `export.ts`, `compose.ts` pure (`m3.test.ts` 20 tests), 345 vitest tests in all at the gate (350 with the wheel's five after it); `e2e/export.spec.ts` 9 tests (the loop, the ghost at the file's frame-0 poses, both values and the difference against the files, the PNG's size and pixels at 1x and 2x with and without the panels, the CSV read back number for number in N, mm, s and in lbf, in, ms, the capstan's front coil, the 404 page, the grouped tree); the no-shift test grown by the Export section, a picture, the loop and the pin; 157 e2e green (148 before); the VS Code webview in light and dark; involve-examples 88 passed; gate 3,589 s at 4cc463ea under load 11-40 (the verifier's 3,334 s at a76c99fb under 38-40), goldens and the 150 frozen responses unchanged. M.2, never verified before, verified in the same pass: every criterion holds, no new fault |
| **M.4a** | The data (item 3's rest, item 7): the counterweight's step, the unwrapped wrap and the via fillet drawn true, the event's cable in `/api/events`, F-1's absent quantities listed, the flaky timings, decimation time; `involve limits --json` | Each criterion of *M.4a* below **Passed 2026-11-13** (the record's "M.4a built" and "M.4a verified" entries; gate time in `tests/runtimes.csv`), built a4502c40 (seven commits, two by sub-builders), verified at b7aa97d2: pass with four lesser faults, each placed in M.4b (the floor's reach counting the positions' precision, the floor line's words, seven enforced constants missing from `limits`, 17-digit values in its text); `crates/tendon`'s floor acceptance with its calibration, `rope.ts`'s straight unwrapped wrap and stated lengths (`rope.spec.ts` 15 tests, every cord-frame within 0.1 %), `/api/events?cords=1`, the Absent list held by `absent.rs`, the vendored tiny_http's last-descriptor patch and `resources.rs` at 24 and 25 spare, the decimation's two cuts (-67 % of the drum's instructions, 138 responses byte-identical by the verifier's own digests), `crates/cli/src/limits.rs` with `docs/limits.md`, 207 keys, 7 tests; 356 vitest, 161 e2e; gate 1,732 s at a4502c40 under load 2-13 (the verifier's 2,318 s under 7-32), goldens and the 150 frozen responses unchanged |
| **M.4b** | The model (item 3): serial joints, the first solver change since v1, with its calibration and example | Each criterion of *M.4b* below **Passed 2026-11-13** (the record's "M.4b built" and "M.4b verified" entries; gate time in `tests/runtimes.csv`), built a06cde4f (twelve commits: M.4a's four lesser items first, then the format's `parent` with the CHAIN bound of 16, `involve_geom::chain` and the tendon mode's chain rows, the two-link calibration in `crates/tendon/tests/calibrations.rs`, the elbow example, `/api/run?chain=1` and the viewer's parent, the design check on a carried stop), verified at a4509f9f: pass with four lesser faults (to M.5's first item); the verifier's own Lagrangian integrations of two- and three-link pendulums, a bead on a carried slide and a spinning arm agree with the solver to first order in h, 816 of 816 existing scenes written byte for byte by the old and new writers, 297 reference scenes packed identically; 363 vitest, 164 e2e; gate 1,788 s at a06cde4f (the verifier's 2,041 s), goldens and the 150 frozen responses unchanged; the size baseline moved (the ruling, amended to a 2 % margin) |
| **M.5** | Examples and docs (item 5), and a fresh audit of the whole on the examples (N.5's coverage table repeated), its broken and blocking findings fixed | Each criterion of *M.5* below **Passed 2026-11-13** (the record's "M.5 built" and "M.5 verified" entries; gate time in `tests/runtimes.csv`), built dfa9437d (M.4b's four lesser items first; the capstan README against the viewer; Frame on the events' line and F, `eventframe.ts` pure; the four READMEs for the shell; the gallery keyed on the binary, 30 shots retaken; the kit reading `involve limits --json`, 13 tests; the audit by two Opus agents: N.5's table and every feature since, 3 broken and 13 lesser findings, the 3 broken and 2 lesser fixed with tests), verified at 5d966698: pass with five lesser faults (four fixed in the next commit, the opening framing's race with `/api/events` to M.6's list); 368 vitest, 167 e2e, the examples 111 tests; gate 2,026 s at dfa9437d (the verifier's 2,031 s), goldens and the 150 frozen responses unchanged |
| **M.6** | The closing walk-through (as v1.1's), version 1.2.0 | **Passed 2026-11-14**: five strangers' walks (the record's "M.6, walk 1" to "walk 5" entries), four fix rounds between them (every finding ruled on in the owner's place, 39 fixed with their tests, the rest accepted as designed or listed for the next goal), walk 5's report holding nothing the owner would not accept (one confusing sentence in the capstan README, fixed; the rest blemishes already ruled); version 1.2.0; tag `involve-v1.2.0`; the release built from the tag twice (Linux x86-64 and arm64, the examples) byte-identical and the golden test green on the asset (the record's last entry); fix round 4's gate 2,092 s at 741aad5a, 177 e2e, 403 vitest, 347 Rust tests, goldens and the 150 frozen responses unchanged |

Order: M.1 first (every later rung puts its controls in the new shell),
then M.2, M.3, M.4a, M.4b, M.5, M.6. M.4's model work does not depend on
M.1 and may be done first if M.1 stalls.

### M.1 - the workbench shell

Items 1 and 1a below, in full. Also from item 4: the Tab order (the
activity bar first, then the column, the 3-D view, the player); layout
at "Larger (130 %)" text and the extreme settings (nothing clipped
without its tooltip; the column resizable by a sash, as VS Code's); the
360 px plan (no vertical text; the column over the view; the Files
"more below" cue); the status line never over a title; the collapsed
strip gone; the tree's resize handle (the sash); the home view in a
served folder at 1000 x 700 (with panels as overlays, the home fit uses
the panels' places only when the user asks, item 1).

Pass:
- The no-shift e2e (item 1's test) over every panel, section, strip and
  drawer at 1400 x 860, 1000 x 700 and 360 x 740, both themes.
- No vertical text anywhere: an e2e reads every element's computed
  writing-mode and transform.
- Screenshots of the shell at three widths, both themes, compared with
  VS Code's regions as listed in 1a and judged by the verifier.
- Keyboard: the whole of N.2's and N.6's keyboard tasks still done by
  keys alone, the activity bar first in the Tab order; the axe pass in
  both themes with no serious finding.
- Every existing e2e that drives panels rewritten to the new places,
  none deleted, none loosened.
- The VS Code webview shows the shell in the editor's theme.

### M.2 - the view and the camera

From item 2: **an event placed in 3-D** (choosing an event marks its
place - the body, the cord's segment or the point it names - and the
mark stays while the event is chosen); **orthographic** (a toggle in the
View; the standard views and Reset keep it); **a ruler** (measure a
distance between two picked points and an angle between three, snapped
to body surfaces and cord points, in the length unit of the settings).
From item 4: the selected body marked in 3-D; Escape clears the
selection; a drum with cord on it can be picked (the body wins at its
own surface, as the markers do since round 4); "+" zooms by a fixed
fraction per press; Settings' Up on a scene whose gravity is not that
axis says so beside the choice; markers never drawn smaller than a
stated number of pixels; grid squares round numbers (1, 2, 5 x 10^n in
the length unit); hidden bodies and the camera kept across a reload
(U-7's deferral).

Pass: each with a pure module and vitest tests and an e2e that does the
task on a named example and reads the right number (the ruler against
the scene's geometry: a known distance between two bodies' frames to
1e-6 m; an event's mark on the body or segment `events.csv` names).

### M.3 - playback, comparison and export

From item 2: **loop** (a toggle in the player); **two times side by
side** (pin a frame: the pinned frame's bodies drawn as a ghost with
the current frame, and the read-out and the plot showing both values
and their difference); **image out** (the 3-D view saved as a PNG at
the window's size or a stated multiple, with or without the panels);
**table out** (the plotted quantity, or every body's read-out, over the
run as CSV, from the data the viewer has; the units of the settings
stated in the header row). From item 4: the clock's decimals, metres
in exponent form, the legend's low end, the plot's limit label, the
route_through_body row, the words ("tension (most along it)", "this
cable's most now", the legend's title), the dark ramp's top against the
stored swatch (measured, CIEDE2000), the 404 page with a link back,
near-alike mesh detail levels not offered, the info card's point count
(the drawn points, or the word "points" gone), the section's
default-axis note, the capstan coil hover (the pick prefers the coil
nearest the pointer's depth, stated), the tree's three rows per example
(grouped: a scene, its run and its unpacked folder shown as one item
with its parts).

Pass: each with its test; the CSV read back and compared with the run's
own files to their precision; the PNG's size and a pixel check of the
view inside it.

### M.4a - the data

Split from M.4 on 2026-11-13 (the record: "M.4 split"): item 3's rest
and item 7, each with a regression test; ground rule 1 holds.
- **The counterweight's step that does not converge** (N.0 finding 4):
  find the cause; fix it if no golden byte moves, else record and ask.
- **An unwrapped wrap** (theta < 0) drawn as the model means it (the
  cord leaving the wrap's node straight, no fold back), and **a via's
  fillet** drawn so its length equals the solver's (or the difference
  stated in the hover), each with N.3's length test extended.
- **`/api/events`**: a tendon event's cable in `where` (new field;
  frozen responses hold).
- **F-1's absent quantities**: listed by name in `ui/README.md`; none
  added to an output file.
- **The flaky timings** (`tree.test.ts`'s 50 ms, `resources.rs`'s
  descriptor read): made robust without loosening the bound (the least
  of several runs, or a measure that does not depend on host load).
  `tree.test.ts` was made relative during M.3's gate (the owner's
  ruling; its record) and M.3's verifier asks that its reference sort be
  timed as the least of three after a warm-up, as the build is;
  `resources.rs`'s descriptor test refused a connection once under load
  38 in that verification (`a_server_out_of_descriptors_waits_and_
  answers_when_they_are_free`, `resources.rs:144`, ConnectionRefused;
  8 of 8 alone): find why a loaded host refuses it and make the test
  hold without a wall-clock bound.
- **Decimation time** (13-56 s cold on the largest runs): profiled; cut
  where it can be without changing a decimated mesh's bytes (the frozen
  responses).
- **`involve limits`** (item 7, owner 2026-11-13): a command that prints
  the binary's constants, as text and with `--json` as one document, so
  an agent or a scene builder reads them instead of guessing: the scene
  format's bounds (every `Limit` of `crates/scene/src/validate.rs`:
  field, unit, low, high, inclusive or not, the rule's words), the
  format versions read and written (scene 1-3, the container's), the
  design check's thresholds (`crates/design`), the run's defaults and
  caps (`--max-frames` and the rest of `involve run --help`'s numbers,
  the solver's tolerances), the server's bounds (`crates/viewer/src/
  config.rs`: request and body sizes, frames a chunk, decimation
  budgets, timeouts, connection counts), the exit statuses, and the
  version block of `version --json`. Derived, never transcribed: each
  value is the constant the code enforces, through one table the code
  and the command share; a test holds every `Limit` of `validate.rs` and
  every bound of `config.rs` to a key in the JSON, and
  `docs/scene-format.md`'s bounds to the same numbers. The keys and
  units are documented in `docs/limits.md`, written as
  `docs/scene-format.md` is (a fast-tier test fails when it is stale);
  `involve --help` and the README list the command; a key, once
  printed, is never renamed or dropped (it is read by others). No
  output byte and no frozen response moves. M.5's examples: the kit
  reads it once (`kit/involve.py`) and refuses a scene whose numbers
  lie outside the bounds before `involve check` would.

### M.4b - the model: serial joints

Split from M.4 on 2026-11-13 (the record: "M.4 split"); the first
solver change since v1, so it has its own gate and verification.
- **Serial joints** (N.0 finding 3): a body jointed to a moving body.
  The scene format grows a parent field (absent = the world, so every
  existing scene means what it did); the tendon mode solves the chain;
  `docs/scene-format.md` regenerated (and `docs/limits.md`, M.4a's, if a
  bound is added); an analytic calibration (a two-link chain under
  gravity, its static angles and a drive's torque) and an
  `involve-examples` example built on it; the viewer draws the chain
  (a child's pose composed with its parent's) and the design check
  reads it. The golden runs byte-identical; if they cannot be, stop and
  ask.
- **M.4a's verifier's lesser items** (its report, 2026-11-13; done here
  first, since the solver and the limits table are this rung's files):
  the floor acceptance's reach counts the precision of every quantity the
  residual depends on, the body positions included (the calibration scene
  moved 900 m in x stops at a residual of 4.9e-7 N, ulp(900 m) x 2.4e8
  N/m, which the reach of the unknowns alone, 1.8e-12 N, refuses; a test
  on that scene), still only at the halving's floor so no golden byte
  moves; the summary.md line and `docs/outputs.md` say what the check
  proves ("accepted with the residual at float64's resolution, within 4
  times one double's reach of every quantity it depends on", not "no
  double nearer the root") and the CHANGELOG's claim is narrowed to it;
  `involve limits` gains the enforced constants it left out (`--max-wall`'s
  cap, `--max-memory`'s range, the start check's `MIN_COVERAGE` and
  `DENSE_MAX`, the scene JSON's `MAX_DEPTH`, the viewer's npy `HEADER_MAX`,
  the guides' `MAX_COUNT`; the source sweep in `limits.rs`'s test grown to
  their files, the keys file and `docs/limits.md` regenerated) and its
  text and `docs/limits.md` print a value as the JSON does (the shortest
  decimal that reads back, "1e-12", never 17 digits), the key column wide
  enough for every key. The record's Open: a stiff damped cord at the
  floor runs on slowly (8 halvings and 30 iterations a step) with nothing
  said until summary.md; whether to say so during the run is a choice for
  the owner.

### M.5 - examples, docs, and a fresh audit

Item 5: the capstan example's README; the shipped faults scene at its
home view (with M.2's events placed in 3-D the view can frame a chosen
event; the scene itself stays the golden run's); `summary.md`'s "deepest
inf mm" stays (golden) and the viewer's words for it stand. The READMEs
and the involve-examples gallery regenerated for the new shell.

Then a fresh audit: one agent repeats N.5's coverage table (v1.1's
GOAL.md at b17982bb, section N.5) on the result, a second checks it;
every finding of severity broken or blocks a task is fixed in this rung
with its test; lesser findings go to M.6's walk-through list.

First, M.4b's verifier's lesser items (its report, 2026-11-13; the
viewer, the model's refusals and the design check are small here):
the Bodies row's parent name cut off at 1400 px (`main.ts`'s
`component-kind` row width; an e2e reads it whole); a world body's
friction naming a chained body as the body it slides on is refused by
name (`model.rs`'s `chain_mu` checks the named body's chain too, as
the record's own reasoning requires; a test with the verifier's
`p8_fric_parent` scene); the design stroke's sub-steps take a chained
body's summed turn up its chain, not the largest single hinge's
(`design/src/stroke.rs:219-224`; a test at depth 5 with every link
turning the same way); the record's "a little slower" given its number
(42-46 % more Newton iterations on a fast large swing, within 1.3 % on
the calibrations and the example). The verifier's observations go to
the record's Open: a fixed parent takes Kane's rows rather than the
world's (consistent, first order, 30 % more numerical dissipation over
1 s); the elbow example driven to its singular poses stops on
slack-cord node rows (a class older than M.4b; the elbow cord's "down"
case not excluded as the chain's); an integer bound's refusal prints
"17.0"; the mu refusal's last words are clipped.

### M.6 - the closing walk-through

As v1.1's: a stranger with the binary, `involve-examples` and only the
READMEs opens each example, reads what its README claims, and uses every
part of the viewer once. Fix rounds until its report holds nothing the
owner would not accept (the main session rules in the owner's place, as
in v1.1, and records each). Then the version 1.2.0 (Cargo.toml,
CHANGELOG dated), the tag `involve-v1.2.0`, and the release built from
the tag twice (Linux only), compared to the byte, the golden test run on
the asset.

## The work list

The owner's list as written before the goal started (it was
`NEXT-GOAL.md`); each item is placed in a rung above.

### 1. The owner's item: panels are overlays; nothing but the user moves the view

The owner, 2026-11-13: the files, bodies, view and similar panels "need
to be redone in such a way that when they are expanded or collapsed,
they act as overlays, not shifting the underlying view (no UI element
changes should shift the view, only user view controls)."

What that means, stated so it can be tested:

- The 3-D view always fills the window. Its canvas is never resized,
  moved or refitted because a panel, strip or line of text appeared,
  grew, shrank or went away.
- The camera moves only by the user's view controls: orbit, pan, zoom
  (pointer, touch, keys), Reset view, the standard views, and opening a
  run (its first framing). Nothing else re-frames it.
- Every panel and strip sits over the view: Files, Bodies and cables,
  View (section, display, events), Settings, the info box, the read-out,
  the plot strip, the status line, the tooltip, the line under the
  track. Opening, closing, expanding or collapsing one changes nothing
  under it.
- This applies at every width. The narrow layout's drawers (N.6 part 1)
  and the desktop panels follow the same rule.

Known places that break it today (from the v1.1 record): the bottom bar
grows a line when an event is chosen at narrow widths (round 5); the
plot strip pushes the info box over the model at 360 px (round 1); the
info box resizes with its "Playing:" line (round 2); the section's
controls move a line when its description grows (round 4); the status
line wraps over the Bodies title (N.6 part 1); the collapsed Files strip
runs the window's height (round 1).

Two rulings it reopens:

- **U-2** (N.5's rulings) made the home view and the standard views fit
  the model into the part of the window no panel covers. Under the new
  rule the fit may still use the panels' places *when the user asks for
  it* (Reset, a standard view, a run opened); it must not re-fit when a
  panel later opens or closes.
- **The narrow layout** (N.6 part 1) folds panels to edge strips that
  open one at a time "over the view": check each one really is an
  overlay, and that the strips themselves do not change the canvas.

Test: an e2e that opens and closes every panel, strip and drawer at
1400 px and 360 px and holds the canvas's size and the camera's pose
unchanged to the pixel and the float, and the rendered frame unchanged
outside the panel's own rectangle.

#### 1a. The layout, redone like VS Code (owner, 2026-11-13)

**The model is VS Code's interface: emulate it generally, and
specifically where this list names a piece** (owner, 2026-11-13). When
a layout, spacing, control or behaviour question is not answered here,
the answer is what VS Code does. Concretely:

- its regions: activity bar, side bar, the editor area (here the 3-D
  view), the bottom panel (here the player), a title bar (here the
  header);
- its density: flat docked rectangles divided by 1-px borders, no gaps,
  no floating rounded cards; compact rows (about 22 px), small type
  (13 px), one icon size;
- its side bar: a view title in small capitals at the top, collapsible
  section headers inside a view (e.g. Bodies and Cables as two sections),
  tree rows with chevrons and indent guides, hover and selected row
  colours, actions on the title row (refresh, collapse all);
- its activity bar: outline icons, the active one marked by a bar on
  its left edge, tooltips with the name, badges where a count matters;
- its controls: flat inputs, dropdowns and checkboxes, a visible focus
  border, settings laid out as VS Code's settings editor lays a setting
  (title, description, control, reset);
- its themes: Dark and Light as VS Code's defaults read, the colour
  roles (background, side bar, border, focus, selection) defined once.

Emulate, do not copy: the binary stays self-contained and offline, so
icons are drawn inline (or a permissively licensed set vendored with its
licence noted); no VS Code name, logo or branding in the app. Inside the
VS Code webview the same layout follows the editor's theme colours.

The owner: "no vertical text, like 'files' and 'view', that's bad
practice." Today's collapsed panels are edge strips labelled with
vertical text; they go. In their place:

- **An activity bar**: a narrow column at the far left with one icon per
  view - **Files, Bodies, View, Settings** - each with its name as a
  tooltip and an accessible name. One is active at a time; clicking the
  active icon closes its column.
- **A side column** beside the bar, showing the active view: the file
  tree; the bodies and cables lists (with the read-out); the View
  panel's contents (section, display, mesh detail, edges, events);
  the settings. It opens over the 3-D view as an overlay (item 1): the
  canvas does not move when it opens, closes or changes view.
- **The bar and column run the full height** below the header, down to
  the window's bottom edge. The player (the transport: play, step,
  speed, the track, the clock, the plot strip) sits to the right of
  them along the bottom, under the 3-D view only - the way VS Code's
  terminal panel sits right of the side bar. When the column opens or
  closes, the player narrows or widens with it (it is a control strip,
  not the view); the 3-D view above it still does not move (item 1).
  This reading is the main session's; the owner may rule otherwise.
- **A header container** across the top holds "Involve" and the
  version (commit on hover, as now).
- **The axis triad** moves to the top right of the 3-D view.
- **The title card** goes to the bottom right: the run's card - its
  name, time and counts, today's info box at the bottom left (owner
  confirmed, 2026-11-13).
- **Density**: rectangular sections that butt against each other with
  no gaps or floating rounded cards between them - a docked interface,
  not panels floating over the scene; tighter rows throughout.

The fixed chrome (header, activity bar, the player along the bottom) never
changes size, so it may take its own space beside the canvas; only the
side column and transient pieces (tooltips, the read-out, the status
line) lie over it.

The narrow layout follows the same plan: the activity bar stays (or
becomes a bottom tab bar at phone width - to be designed), the column
opens over the view, no vertical text anywhere.

Tests to keep: keyboard reach (the activity bar in the Tab order first,
its icons operable by Enter and Space, arrows between them), the axe
pass in both themes, both themes captured, every e2e that drives the
panels today rewritten to the new places.

### 2. The physics viewer's minimum list: lines deferred

From N.5's rulings ("N.5 passed"), each judged not needed for v1.1:

- a ruler: measure a distance or an angle in the picture;
- loop playback (Play at the end restarts today);
- two times side by side (two tabs on `&frame=` today);
- image and table out (the browser's screenshot and the run's own files
  today);
- an event's place marked in the 3-D view, not only its time (also
  walks 3, 5, 6: the shipped faults' events mark nothing in 3-D);
- an orthographic camera.

Also from the rulings: hidden bodies and the camera are not kept across
a reload (U-7); the mesh decimation's own time, 13-56 s cold on the
largest runs (P-4).

### 3. The model and the data

- N.3: an unwrapped wrap (theta < 0) is the model's degenerate state,
  drawn straight, a fold back on itself.
- N.3: a via with a bend radius draws a fillet, so the drawn cord is
  shorter than the solver's length (tendon.npz's length is the
  corner's).
- N.0 finding 3: the tendon mode has no serial joints (a body jointed
  to a moving body).
- N.0 finding 4: the counterweight's step that does not converge.
- `/api/events`: a tendon event's cable is not in `where`.
- The capstan's 1.5-turn wraps: the coils overlap on screen and a hover
  reads a different coil's tension pixel to pixel (rounds 1 and 6).
- F-1: a quantity no output file holds is named "absent" in the
  read-out (see N.6 part 2's record for which).

### 4. The viewer: smaller faults left standing

From the walk-throughs' "left for the owner" lists (rounds 1-5, walk 6):

- A mistyped page path (`/nosuchpage`) shows the server's raw JSON 404,
  not a page with a link back to the viewer (walk 6).
- At 360 px the open Files panel scrolls with no "more below" cue; the
  other panels have one (walk 6).
- Tab order: Bodies, View, transport, the 3-D view, then Settings and
  Files, which sit first on screen (rounds 2, 3; round 3 moved part of
  it).
- Layout at "Larger (130 %)" text and the extreme settings: the mesh
  detail select, the speed menu, the axis menu and lbf legend labels
  clip or wrap (rounds 1, 3, 4, 5, walk 6).
- 360 px: an open panel leaves the view small with the triad on it;
  events only in the View panel (rounds 1, 2). Much of this falls under
  item 1.
- The section's default-axis note on the mast says its slides "do not
  share one axis" though its stages slide in parallel; there the default
  cut faces away from the home view (walk 6).
- Mesh detail levels that barely differ (the tackle's 0.8 %) are still
  offered (walk 6; round 1 ruled near-alike levels should read alike).
- The clock's decimals follow the frame step: "t = 0.0000 s / 4.4000 s"
  on the arm (walk 6).
- "+" zooms a long way per press with the 3-D view focused (walk 6).
- Settings > Up "+Y" on a Z-up scene gives a useless picture (walk 6).
- No 3-D highlight on the selected body, only its row; Escape does not
  clear a body's read-out; a drum with cord on it cannot be clicked (the
  cord takes the pick) (rounds 1, 3).
- A tap's tooltip on touch stays at the tap's point and can name the
  body that moves under it (N.6 part 2).
- The home view in a served folder at 1000 x 700 puts the capstan's
  weights under the info panel (round 4).
- Markers in the reference faults run are about 2 px at home, smaller
  than the cords (round 4).
- Grid squares are not round numbers (a tenth of the model) (round 5).
- Metres under a thousandth in exponent form ("-3.785e-4 m/s") (round 5).
- The tension scale's low end is the slack threshold, not 0 (rounds 3,
  4).
- The plot's "limit" label lies over a spiking trace (round 3).
- The route_through_body event row: first line cut, values break after
  "segment 0," (rounds 3, 5, walk 6).
- Dark theme: the top of the tension ramp is pale cream, close to the
  stored swatch (round 4; wants the owner's eye on a real screen).
- Words: "tension (most along it)", "this cable's most now", the
  legend's title wrapping (round 1).
- The served tree lists each involve-examples example three times
  (scene, run, unpacked scene) (rounds 2, 4, 5).
- The tree has no resize handle (N.2).
- The info panel counts the trajectory's points, not the drawn ones
  (N.3).

### 5. Examples and docs

- The capstan example's README says the extra turn on the post is not
  drawn; the viewer draws whole turns (walk 6).
- The shipped faults scene is specks at the home view (N.4's item 12,
  left as the smoke test's; its run is a golden run).
- "deepest inf mm" in `summary.md` (a golden output; the viewer words
  it, the file does not).

### 6. Release and machines

- macOS and Windows binaries: not wanted yet (owner, 2026-11-13: "don't
  worry about the builds for other operating systems yet"). CI's
  `release` job stays as written, unrun; no batch spends effort on it.
- Everything measured on SwiftShader: real-GPU frame rates, high-DPI
  crispness, real touch, Firefox and Safari, desktop VS Code and screen
  readers were not seen (N.5's "not covered").
- Flaky timings under host load: `tree.test.ts`'s 50 ms (twice),
  `resources.rs`'s descriptor read (once).

### 7. The owner's item (2026-11-13): the binary says its limits

The owner, 2026-11-13: add `involve limits --json`, "a small addition to
the Involve binary that prints its constants, so that agents and
scene-builders can read it." Placed in M.4 (the data), the examples'
use of it in M.5.

## Stop conditions

- **Done** when M.1-M.6 have passed, each with its record entry, the
  closing walk-through is accepted, and `involve-v1.2.0` is tagged on
  the commit that carries them.
- **Stop and ask** if a golden byte or a frozen response would have to
  move (M.4's serial joints included); if a rung needs a new output
  file; if the shell's design needs a choice VS Code does not answer and
  this document does not either.

## Risks

- **M.1 rewrites every panel.** Every e2e that clicks a panel moves; the
  risk is a test weakened while being moved. The verifier diffs each
  moved test's assertions.
- **Overlays versus the home fit.** With panels over the view, the
  model can sit under an open column; the fit uses the panels' places
  only when the user asks (item 1).
- **Serial joints** are the first solver change since v1. The golden
  runs are the guard; the calibration is the check that the chain is
  right.
- **Scope.** This is the largest batch since v1. If a rung's work is
  more than one builder can carry, it is split (M.2a, M.2b ...) and the
  record says why.

## Design record

Newest last.

### 2026-11-13 - started; the list made a goal

The owner set the goal (`/goal NEXT-GOAL.md`) after v1.1's tag. The
main session made the list into this document: the ladder M.1-M.6
places every item of the list; the defaults it took, each the owner's
to overrule: the version 1.2.0 and the tag `involve-v1.2.0`; M.4's
serial joints built as a growth of the scene format (a parent field,
absent = the world); the side column's opening narrows the player and
leaves the 3-D view still (1a); the smallest forms of the minimum-list
features as written under M.2 and M.3; the main session rules on the
walk-throughs' findings in the owner's place, as in v1.1. macOS and
Windows builds out (owner).

### 2026-11-13 - M.1 built: the workbench shell

**Built.** The page is a CSS grid in VS Code's regions (`style.css`):
the header (the name and version; the settings gear moved to the bar),
the activity bar the window's height (Files, Bodies, View, Settings;
outline icons inline in `index.html`, the active one marked by a 2-px
bar at its left, the View badged with the run's event count), one side
column the window's height showing the active view's pane, the 3-D
view, and the player in its own row right of the bar and the column.
The view spans the column's track and the rest, so nothing but the
window changes its canvas; the column lies over it (wide, the player
narrows beside it; under 1000 px it opens over the view above the
player). Panel logic is pure in `layout.ts` (`only`, `activeOf`,
`togglePanel`, `startView`, `startPanels`, `relayout`, `columnWidth`,
`activityKey`; 12 vitest tests, 264 in all); `main.ts` wires it (the
sash, the roving tabindex, the section heads' folding, Escape). The
viewer no longer refits when a panel changes: `setFree` only stores the
free part, a fit (Reset view, a standard view, a run opened, a window
resized while the camera is untouched) takes it (`viewer.ts`,
`fitFree`). The file tree lost its own fold and strip (`filetree.ts`:
chevrons, indent guides, "Collapse all" and refresh in the Files
title). Settings are laid out as VS Code's settings editor (a group's
heading, each setting's name, description and control, a bar at the
left of a changed one, the reset in the view's title).

**Measured.** `e2e/shell.spec.ts`, new, 9 tests: the no-shift test
(canvas rectangle, the camera's position, target and up to the float,
and the canvas's pixels to the pixel) over every view, each section
folded and opened, the sash, the read-out, the plot strip, the events'
line, the status line and a tooltip, at 1400 x 860, 1000 x 700 and
360 x 740 in both themes; no vertical text (every element's
writing-mode and transform, with a probe proving the reader finds a
turned one); the home view in a served folder at 1000 x 700 clear of
the column and the card and left there when the column closes; the
activity bar first in the Tab order with Enter, Space, the arrows and
Home/End. It failed on the app before the change ("1400 x 860 dark:
files opened: the camera", `out/next/M.1/first_fail.log`). The e2e
suite is 138 tests (129 before); the gate's figures are in the ladder
row.

**Decisions.** One view at a time (VS Code's side bar), so the old
tests' "three panels open at once" became "the one shown"; the wide
start shows the files when the server lists more than one item, else
the bodies, and the view last shown wide is remembered
(`involve.shell.view`), as is the sash's width (`involve.shell.width`).
The tooltip test (walk2 item 1) now proves a tip opaque over the
player's words: a tip, placed right of the pointer, cannot reach the
left column. Tests that compared page points with the free part or the
canvas's pixels now move between the canvas's frame and the page's,
since the canvas no longer starts at the page's corner (U-2, U-3, walk
item 4). The rope's close-up grows the window by the shell's bar,
title and player so its reference image is drawn on the same
1400 x 900 canvas, unchanged. Two tests pinned N.7's layout rather than
a behaviour: walk4 1b clicked (689, 557), M1's middle then, and now
clicks M1's middle as drawn (held to be on the canvas); walk4 1c's
"smaller window" is the first of a list of desktop sizes where its
geometric case holds (1200 x 580 now), `theCase` unchanged. F-5's
"triad inside the free part" became "inside the canvas and clear of
every panel": the free part is now where the model was framed, beside
which the corner triad sits. Under 480 px the player's lists take a
row of their own (at 360 px they were a letter wide). Muted words on a
selected row are lighter (axe: 4.4:1 on the selection blue).

**Open.** The vitest timing test "5,000 runs in under 50 ms"
(`tree.test.ts`, unchanged) and the reference tier's mesh decimations
(503 past their time bound) failed once each under a machine load of
36-58 on 20 cores from other sessions (the first gate, 4,392 s); both
passed in the next gates at a load near 10. The gates also found two
audit tests a serial file's earlier failure had kept from running (U-4,
U-10: each now shows the view it reads), and a race of the run's first
fit with its card (the card shown, the free part measured a frame
later, the model framed under it): `main.ts` now measures the free part
in the same task as that fit.

### 2026-11-13 - owner: timing limits may be adjusted for the contended host

The owner, 2026-11-13: the machine is shared ("another process
potentially using 6 cores full-blast") and "you can make whatever
changes you need to for test-timing criteria, adjusting test timing
limits, since we are on a contended machine."

So, from now on: a **wall-clock** limit in a test - a unit test's time
bound (`tree.test.ts`'s 5,000 runs in 50 ms), an e2e timeout, a test's
wait on the server's mesh decimation (the 503s `every_v_response` saw
under load 30-55 in M.1's gates: 15, then 3, of the 150, every one a
decimation that timed out, none a byte that moved), the load test's
budgets - may be raised, or made relative to a baseline measured in the
same run, so a contended host does not fail it. Each change is written
in the rung's record with its old and new value and the load it was
seen under. This covers time only: no correctness tolerance, digest,
frozen byte, length or geometry bound is loosened, and a performance
**measurement** the record reports (frame rates, first-chunk time) is
still measured and stated with the host's load beside it. The shipped
server's own defaults do not change for this; a test that needs a
longer wait sets it for itself.

### 2026-11-13 - M.1 verified: a mesh detail change framed the view again

**Found.** The verification of 4ea3f197 failed on one fault against
item 1: changing the mesh detail - the View's menu, the Settings'
default, or Settings' reset-all - framed the camera again into the
free part as it was then. With the View column open, the model jumped
sideways and changed size (reference r4 and mk2_cycle at 1400 x 860:
the projection's x offset 0.2293 to 0.0074, about 150 px, and the
distance +0.5% and +2.3%). Every mesh load ended in a refit and
`homeIfUntouched`, which measures the free part again. The fixtures in
`shell.spec.ts` offer one detail level, so the no-shift test never
changed it.

**Built.** `loadMeshes` takes `opening`. Only openRun's first load,
which is the run opened, frames the view when its meshes are in (and
the retry of a mesh from that load, as before). A reload for a detail
level keeps the camera exactly: no measure of the free part, no refit,
no home. One exception is the whole-stroke fit that a run's last chunk
owes while a reload is out (`fitOwed`), because that framing is the
run's and not the reload's. `shell.spec.ts` has a new test at
1400 x 860 dark and 360 x 740 light, on reference r4 (three levels,
under `samplesPresent()`). With the View column open and the camera as
the run framed it, the test sets each level from the View's menu and
back, sets the Settings' default, and runs reset-all. After each one,
canvas and camera hold to the float. Pixels are not compared, because
the meshes are new. The test failed on 4ea3f197's app with "1400 x 860
dark: the View's detail set to 1: the camera" and the verifier's
numbers (`out/next/M.1/detail_fail_before_fix.log`); it passes now
(2.6 and 2.5 min, decimations included). walk2 item 4 no longer skips
its last check when the last setting has no id; it fails on that.

**Measured.** Gate `out/next/M.1/gate4.sh` (log `gate4.log`), 1,549 s
gate, 1,558 s with involve-examples: fmt, both clippy runs, `cargo test
--all` and `--features reference` rc 0, with `every_v_response` and
`the_golden_runs_are_the_golden_digests` ok. vitest: 25 files, 264
tests. e2e: 140 passed (18.0 min). VS Code: relay.isim, relay.iscene,
mast.isim and dark-editor EXIT 0. involve-examples: build exit 0, 0
warnings, 88 passed and 1 skipped. No OOM kill during the gate (the
cgroup's count stayed at 22, from the verifier's run), and load was
2-3.

**Open.** Nothing for M.1. The retry path still frames again when a
mesh of the opening load comes late, because that is still the run's
first framing. It does so only while the camera is untouched.
(Not so: the second verification found the run never framed on its
meshes when a detail reload superseded the opening load, and the late
retry's re-framing went with the fix; the next entry.)

### 2026-11-13 - M.1 verified again: a detail change during the opening mesh load lost the run's framing

**Found.** The second verification (of a1aee91c and a9e80346) failed on a
fault that a1aee91c brought in. openRun's load set `fitOwed = false` and
framed only through `opening`. If a mesh detail level was picked (the
View's menu or the Settings' default) before the opening load's meshes
were in, the reload made that load dead (`live()` false), and the
reload's `fits()` (`opening || fitOwed`) was false. `viewer.refit` was
then never called, so the run stayed framed as `frameBounds` left it:
on bodies' centres and the first frame's cords only, with no meshes,
no whole stroke and no section samples. The verifier's probe held back
the opening's mesh requests by 8 s: on cascade the size was 0.0450
against 0.1066 on a clean open, and the model ran off the top of the
view; on r4, 0.0758 against 0.0796. mk2_cycle escaped only because its
stroke completed later and set `fitOwed`. It is easy to hit by hand:
picking a coarser level while full-detail meshes are slow to come is
exactly that gesture.

**Built.** The run's framing is now a debt rather than the opening
load's privilege, as the verifier proposed. `loadMeshes(..., opening)`
sets `fitOwed = true`, `fits()` is `fitOwed`, and it is cleared where
the fit is made, which is when a load's meshes are all in, failed ones
counted. A reload that supersedes an unfinished opening load therefore
makes the run's first framing, and a reload after that keeps the camera
exactly. A late mesh's retry (B-12) no longer re-frames once the
framing is made; a1aee91c's "Open" note said it did, and that line is now
marked as not so. `shell.spec.ts` has a new test, "a mesh detail change
while the run's first meshes load", at 1400 x 860 dark on r4 and
cascade. It routes `/api/mesh` and holds the opening load's requests
(those without `faces=`) until the View column is open, the frames are
all in, and the second offered level has been picked from the menu. It
then lets them go and waits for every mesh. The framing (`viewer.size`,
the root's scale and the centre), the canvas and the camera must equal,
to the float, a clean open at that level, which is the Settings'
default stored before the page loads, with that open's meshes held the
same way and the same column open. The test failed on a9e80346's app
with "cascade: the fit (size, scale, centre)", 0.0450 against 0.1066,
the verifier's numbers (`out/next/M.1/opening_before.log`, and again
with the test's final wait in `opening_before2.log`). It passes on the
fix in 1.0 min. The test's first form waited on `meshesPending > 0`
alone. openRun sets that before it fills the detail menu, while the
first chunk is awaited, so in the full suite it raced on cascade (one
chunk), found no menu and failed in 0.4 s; serial mode then skipped the
three shell tests after it (`out/next/M.1/g5/e2e.log`, the gate run
before this one). It now waits for the menu to be filled and for a mesh
of the opening load to be held, as its route counts them.

**Measured.** Gate `out/next/M.1/gate6.sh` (log `gate6.log`): 1,612 s
gate, 1,614 s with involve-examples. fmt, both clippy runs, `cargo test
--all` and `--features reference` returned rc 0, with `every_v_response`
and `the_golden_runs_are_the_golden_digests` ok. vitest: 25 files, 264
tests. e2e: 141 passed (19.0 min). VS Code: relay.isim, relay.iscene,
mast.isim and dark-editor EXIT 0. involve-examples: build exit 0, 0
warnings, 88 passed and 1 skipped. Looked at the new test's shots
(`out/e2e/shell/detail_opening_{r4,cascade}_{changed,clean}.png`):
the model whole in the free part beside the View column, alike in both.

**Open.** Nothing for M.1. One consequence is left: if a mesh of the
opening load fails and comes later on a retry, the run's fit box (the
world scale, centre and grid that Reset view frames) stays as it was
made without that mesh until the run is opened again. Following item 1,
the camera is not moved for the user. Whether Reset view should
measure again is a question for M.2's camera work.
(Not so: the third verification found the stroke's framing debt set
under a camera the user had already moved, and paid by a detail
reload's end; the next entry.)

### 2026-11-13 - M.1 verified a third time: framing as one rule

**Found.** The third verification (of c80721cc and 2adee914) failed on a
third path by which a mesh detail reload re-framed the view. The path
went through the line in openRun's `store.onChange` that c80721cc
added: `if (store.complete && !S.ready) fitOwed = true`. It set the
stroke's framing debt even after the user had moved the camera. A
detail reload sets `S.ready` false. If the run's last frame chunk came
in while the reload was out, the reload's end paid the debt, and
`viewer.refit` re-scaled the root and re-centred the world under the
user's own camera. The verifier's probe (`out/next/M.1/verify3/probe3`)
held the later frame chunks, orbited by a drag, picked level 1 with its
meshes held, then let the frames go and then the meshes. On mk2_cycle
the root's scale went from 242.66 to 90.04 and the model shrank to 37 %
on screen; on r4 it went from 1255.96 to 1255.60. By hand this is a
coarser level picked after any orbit while a long run is still
streaming.

**Built.** The main session ruled that the class be closed, not the
line patched. The framing rule is now one pure function,
`ui/src/framing.ts` `decide(debts, cause, now)`, with 14 vitest tests.
Its inputs are the two debts kept apart (the opening's, owed from the
run opened until a load's meshes are all in; the stroke's, owed from
the run's last chunk until the meshes are in), the cause (`opened`,
`strokeIn`, `meshesIn`, `asked`, `window`), whether the meshes are in,
and `viewer.cameraTouched`. It returns whether to refit, whether to
frame the camera, and the debts after. The rule:
- The user's framings (Reset view, a standard view, Settings' Up, a run
  opened) frame the camera. They pay what is owed first, by a refit,
  when the meshes are in.
- The app's own framing pays a debt only while the camera is untouched.
  Whether the camera was touched is asked when the debt is paid, not
  when it is made, because the user may orbit in between. A debt left
  owed under a touched camera waits for the user's next Reset view or
  standard view.
- A window resize frames an untouched camera and never refits.

Every place that framed or kept a framing debt now goes through
`main.ts`'s `framing(cause)`. These are the places found, each with what
it is now:
- `main.ts` openRun: the old `loadMeshes(run, gen, true)`, which set
  `fitOwed`, is now `framing("opened")` at the open's start. viewer.load
  then frames on the bodies (`frameBounds`, `fit`, `home`), the run
  opened.
- `main.ts` openRun's `store.onChange`: the old `fitOwed = true` when
  complete and not ready, and the refit and `homeIfUntouched` when
  complete, ready and untouched, are now `framing("strokeIn")`, once, at
  the last chunk.
- `main.ts` loadMeshes `done()`: the old `if (fits())` refit and
  `homeIfUntouched` is now `framing("meshesIn")`.
- `main.ts` loadMeshes `again()` (a late mesh's retry, B-12): the same
  old code, now `framing("meshesIn")`.
- `main.ts` the Reset view button, which called `viewer.home(true)`, and
  the along -X/-Y/-Z buttons, which called `viewer.standardView`, now
  call `framing("asked")` first.
- `main.ts` applySettings: `viewer.setUp` (`fit` and `home` on a new
  Up), with `framing("asked")` first when `viewer.upChanges`.
- `main.ts` the window's resize: `viewer.windowResized(framing("window"))`.
  The viewer's own `!touched` test there is replaced by the decision.
- `viewer.ts`'s remaining internal framings are `load` (opened),
  `setUp` (asked), `home`/`standardView` (asked) and `homeIfUntouched`.
  The last is reached only from main's `homeIfUntouched` after a
  decision to frame. The test hooks `focus` and `lookFrom` mark the
  camera touched and frame nothing.

`fitOwed` and loadMeshes' `opening` parameter are gone.

`shell.spec.ts` has a new test beside the two detail tests: "the
camera moved by the user, then a detail level whose meshes come after
the whole stroke: nothing re-frames the view". It runs on r4 and
mk2_cycle at 1400 x 860 dark, three ways: the View's menu, the Settings'
default, and the View's menu on a run opened a second time (by
`openRun(id, 0, "user")`, as the Files tree opens it, with its later
chunks held that time). Each way runs the verifier's sequence. The later
frame chunks (requests without `start=0`) are held. The test waits for
the run framed on its meshes and asserts that the stroke is still out.
It orbits by a real mouse drag, waits for the camera's damping to rest,
and opens the level's column. It then picks the second level with its
`faces=` meshes held and lets the frames go, then the meshes. The fit
(`viewer.size`, the root's scale, the centre, the world's position),
the canvas and the camera must hold to the float at the pick, with
the stroke in, and with the meshes in. On c80721cc's app it failed on all
six cases (`out/next/M.1/a4/before.log`, then all six under soft
assertions in `before_soft.log`): r4 1255.9605 to 1255.5989 by each
way, and mk2_cycle 242.6573 to 90.0367 with size 0.4121 to 1.1107 by
each way, the verifier's numbers. It passes on the fix in 5.4 min.

**Decisions.** A framing still owed under a touched camera is made by
the user's next Reset view or standard view. Before, a whole stroke
that came in after an orbit was never measured, and Reset view framed
the meshes at the opening's frames. Now Reset view refits over the
stroke first. This is the user asking, which item 1 allows. Settings' Up
counts as the user's framing, since the view is made again along the
new Up, as before.

**Measured.** The gate is `out/next/M.1/a4/gate.sh` (log `gate.log`):
1,934 s, 1,940 s with involve-examples, at load 8-10. fmt, both clippy
runs, `cargo test --all` and `--features reference` returned rc 0, with
`every_v_response` and `the_golden_runs_are_the_golden_digests` ok.
vitest: 26 files, 278 tests. e2e: 142 passed (24.4 min). VS Code:
relay.isim, relay.iscene, mast.isim and dark-editor EXIT 0.
involve-examples: build exit 0, 0 warnings, 88 passed and 1 skipped. I
looked at the new test's shots (`out/e2e/shell/detail_touched_*`): the
model at the size the run framed it, under the orbited camera, beside
the open column. I also looked at the shell at 1400, 1000 and 360 px in
both themes (`noshift_*`), which are unchanged in layout.

**Open.** For M.1, one consequence is left from the second verification.
If a mesh of the opening load fails and comes later on a retry, the
run's fit box stays as it was made without that mesh. The retry pays no
debt, since the opening's debt was paid when the load ended with its
failures counted. Reset view does not measure again for that mesh.
Whether it should is left to M.2's camera work. The rule's own coverage
is `framing.test.ts` together with the three detail e2e tests; a fourth
path, if one exists, would have to go around `framing()`, and the list
above is every call site found by searching for `refit`, `fit`, `home`,
`standardView`, `setUp`, `windowResized` and `homeIfUntouched`.

### 2026-11-13 - M.2 built: the view and the camera

**Built.** Each of the rung's items is a pure module with vitest tests,
drawn by `viewer.ts` and wired by `main.ts`:

- *An event placed in 3-D* (`ui/src/eventmark.ts`). What an event names
  is read from its `events.csv` row as the server sends it: the cord by
  the run's own cord names among `where`'s parts (a tendon run's events
  carry `cable: null` today; M.4 adds it), its `segment`, `node` or
  `particle` value, and the body. The body is boxed unless it is the
  node's own (a wrap come off its post: the arc says where). The tendon
  mode numbers a segment by its route's nodes, so the sleeve covers the
  drawn span whose `from` is that node (`markedSegments`); where a cord
  is drawn through its points, the polyline's segment from the node's
  last point (`nodePoints`: a wrap holds three points, every other node
  one). A node's arc (a wrap, a via's fillet, a drum's turns) is
  sleeved, and a node with nothing drawn round it, or a particle, is
  dotted at its point. The sleeve is a second tube over the segments
  (2.5 cord radii, at least 8 px across, see-through, over everything)
  laid again with the cords each frame; the box is a child of the body's
  object, so it follows the body. The mark stays while the event is
  chosen (`renderEventNote`'s rule: a step away lets it go), and the
  line under the track says in its title what is marked.
- *Orthographic* (`camera.ts`, `orthoHalfHeight`, `pixelAt`). An
  orthographic camera laid over the perspective one each frame, its half
  height the perspective picture's at the target, so the toggle moves
  nothing at the target and the controls, framing, standard views and
  Reset view work on the one camera as before (they keep the box ticked).
  The pick, the body ray, `toClient`, the markers' least size and the
  ruler use the camera drawn.
- *A ruler* (`ui/src/ruler.ts`): distance (two points) and angle (three,
  the corner second, by atan2 so it is exact near 0 and 180 deg). A
  point snaps to the nearest body frame or cord point within `SNAP_PX`
  (10) on screen, a frame first at equal distance, else to the body
  surface the ray hits; the tooltip names it before the click. A point
  on a body is kept in the body's frame and follows it as the frames
  play. The reading is in the settings' length unit beside the last
  point and in a new Measure section of the View column (distance,
  angle, clear).
- *The selected body marked in 3-D*: a box of the theme's selection
  colour round what is drawn of it, over everything. *Escape*
  (`keys.ts`, `escapeAction`): inside the column it closes the column as
  M.1's did; elsewhere a measure's points go first, then the ruler, then
  the chosen body, then the column.
- *A drum with cord on it* (`pick.ts`): the pick returns, for a turn
  wound on a drum, the drum's body, the pointer's distance from the turn
  as drawn and the turn's drawn radius in pixels. The drum's own surface
  off the turn is the drum's; on the turn the turn is the pick, its
  hover names its place and says "click: chooses Drum", and a click on
  either chooses the drum (`clickChooses`).
- *"+"*: `ZOOM_STEP` 0.8 to 0.9, a tenth of the distance a press.
- *Settings' Up* (`settings.ts`, `upWarning`): beside the menu, when
  the axis chosen is not gravity's either way ("This scene's gravity is
  along -Z, not along Y: ..."); nothing for a scene without gravity.
- *Markers never under 4 px* (`camera.ts`, `MIN_MARKER_PX`,
  `markerScale`): a marker's scale on screen is set each frame; the
  model's extent and framing take its true size (`ownMatrix`), so the
  framing does not change with the zoom.
- *Round grid squares* (`ui/src/grid.ts`): 1, 2 or 5 x 10^n of the
  settings' length unit (mm, m or in) nearest a tenth of the model on a
  log scale, an even count of squares so the centre lines cross under
  the model, about twice the model across, as before. A change of unit
  plans it again.
- *A reload keeps the view* (`ui/src/viewmemory.ts`, U-7's deferral):
  the bodies and cords hidden (by name), the orthographic box and a
  camera the user moved (in world metres), in the tab's sessionStorage,
  read back bounded and validated, and only when the navigation's type
  is `reload` for the same run. The camera is put back after the run's
  own framing, unless the user moved it meanwhile.

M.1's open item is closed here: a mesh that fails and comes later on a
retry, after its load was framed, is now a debt of its own
(`framing.ts`, `meshLate`). It is never paid by the app (a retry can
come minutes later, and item 1 lets nothing but the user re-frame); the
next Reset view or standard view refits with it. And a load's measures
that move nothing the camera sees (a drum widened to the run's
take-offs, the section's range over the stroke) are made at once under
a camera the user has moved (`Decision.measure`); before, they waited
with the re-scale (M.1's first verification suggested parting them).

**Found by the gate.** The first gate (`out/next/M.2/gate.log`) failed
two e2e tests. (1) walk4 item 2: the View column's new rows (the
orthographic box, the Measure section with its two-line prompt) took
37 px from the events list, so the faults run's six events no longer
fitted at 1400 x 860. The orthographic box now shares Reset view's row
and the ruler's prompt shows only while the ruler is out. (2) walk2
item 1 timed out: the rule written to keep the ruler's label out of
the pointer's way, `#hud > *:not(#rulerLabel)`, has an id's weight in
its `:not()`, so it outweighed `#dock { pointer-events: none }`, and
the dock's empty width took the pointer from the bottom 100 px of the
3-D view (no hover, no orbit there). The label is now kept out of the
way as the triad is (`!important`), and `view.spec.ts` test 2 checks
that the view's bottom reaches the canvas. walk2's search for a cord
whose tooltip lands on the player now asks the page's own pick (and
that the pointer reaches the canvas there): near a drum's turns the
drum's surface is the drum's by this rung's rule, and its tooltip is a
body's.

**Tests changed.** `features.spec.ts` F-5's grid square, which read "a
tenth of the model's largest extent" to 1e-12, now reads the round
length nearest that tenth, to 1e-9 mm (the rung's own requirement, and
stricter). `audit.spec.ts` U-4's "+" read "under 0.9 of the distance"
and now reads 0.9 to 1e-9. `shell.spec.ts`'s no-shift test puts the
ruler out, measures a distance, clears it and puts it away with canvas
and camera held (the picture's pixels held where nothing is drawn).
New: `e2e/view.spec.ts` (6 tests, see `ui/README.md`) and the vitest
files `eventmark`, `ruler`, `grid` and `view` (`view.test.ts`: Escape's
order, the zoom step, the Up warning, the drum pick, the markers' least
size, the orthographic picture, the view kept).

**Measured.** The gate is `out/next/M.2/gate.sh` (log `gate2.log`,
results under `g2/`): 1,964 s, 1,975 s with involve-examples, at load
4-5. fmt, both clippy runs, `cargo test --all` and `--features
reference` returned rc 0, with `every_v_response` and
`the_golden_runs_are_the_golden_digests` ok (no Rust changed). vitest:
30 files, 322 tests (278 before). e2e: 148 passed (24.9 min; 142
before, `view.spec.ts` the six new). VS Code: relay.isim, relay.iscene,
mast.isim and dark-editor EXIT 0. involve-examples: build exit 0, 0
warnings, 88 passed and 1 skipped. The ruler reads the relay's
Frame-Drum, Lift-Crank and Shuttle-Drum frames against `scene.json` to
under 1e-6 m and its Lift-Frame-Crank angle to under 1e-6 deg; one "+"
is 0.9 of the distance to 1e-9; the faults run's markers are 4 px or
more out to the far zoom bound; a reload puts the camera back to 1e-9
m. I looked at the shots in `out/e2e/view/` (each event's mark, the
ruler's three distances and the angle, the box round the lift, the drum
chosen from its turn, the Up warning, the markers far out, a reload) in
both themes, and at the View column at 1400 and 360 px
(`out/e2e/shell/noshift_*_controls`).

**Open.** An event's box round a small body is as small as the body:
the faults run's B at home is a box a few pixels across, in the mark's
colour (`out/e2e/view/event_0_joint_past_stop.png`). Zoom to cursor
under the orthographic camera uses OrbitControls' perspective step, so
the point under the pointer drifts by under 1% of the view per wheel
notch at the view's edge. A tendon run's events still name their cord
only through `where`'s parts (M.4 adds `cable`). M.1's two items left
for the owner (130% text in the column) are untouched.

### 2026-11-13 - M.3 built: playback, comparison and export

**Built.** Each item a pure module with vitest tests (`ui/src/m3.test.ts`
holds the rung's), drawn by `viewer.ts` and wired by `main.ts`:

- *Loop* (`playback.ts`, `endAction`): a toggle after the transport (L);
  at the last frame playback goes to frame 0 and plays on, off it pauses
  there as before. A run of one frame has nowhere to loop to.
- *Two times side by side* (`ui/src/compare.ts`): a pin toggle (P) pins
  the frame shown; pressed on another frame it moves the pin there, on
  its own frame it lets go. The pinned frame's bodies are drawn as a
  ghost (`viewer.ts`, `setGhost`): each visible body's mesh, marker and
  glyphs cloned onto the pinned frame's pose, sharing the GPU geometry,
  in the body's colour at 0.3 opacity writing no depth, cut by the
  section, made again at the next render when a mesh, a glyph or a
  body's visibility changes. Its place is a dashed accent mark on the
  track and across the plot's strip. The chosen body's read-out adds a
  block, "pinned frame 0, t = 0 s:", then travel or angle, speed, drive
  and each stop: "60.000 mm now, 0 mm pinned, difference +60.000 mm",
  the difference now minus pinned, signed, each value and the difference
  quieted against the read-out's own scales (the first screenshot read
  "-1.14e-21 mN now": the residue the read-out's lines already read 0).
  The plot gives a line under its value: "pinned frame 0: 4.62 N,
  difference 0 N".
- *Image out* (`ui/src/export.ts`, `viewer.ts` `snapshot`,
  `ui/src/compose.ts`): an Export action on the View's title shows an
  Export section (hidden by default, so the View's other sections keep
  their height: walk 4's item 2 holds the faults run's six events
  unscrolled at 1400 x 860). The picture is the view at its CSS size
  times 1, 2, 3 or 4, offered only where both sides fit the GPU's
  largest render buffer and viewport and the picture is under 8192 x
  6144 pixels (`imageScales`): the drawing buffer is set to that size at
  pixel ratio 1 for one render from the camera as it is (its view offset
  kept), copied to a 2-D canvas, and put back, a buffer the GPU did not
  give at that size refused by name rather than passed off. With
  panels, `compose.ts` draws what lies over the view (the triad, the
  ruler's reading, the dock: card, read-out, plot, event line) from the
  page's own layout - boxes, borders, the legend-style gradient
  (`gradientStops`), each text line where the browser laid it (word by
  word through a Range), each SVG as an image of itself with its
  computed styles written in. Not a general renderer; it is checked
  against the page's pixels by the e2e.
- *Table out* (`export.ts`): the plotted quantity or every body's
  read-out (the plot menu's quantities but the tensions) as CSV, a row a
  frame, from the frames loaded (a frame not yet loaded an empty cell,
  the section's note says how many are in). Header: `t (s)` or `t (ms)`
  (the clock's unit), `frame`, each column "name (unit)" in the settings'
  unit (forces N or lbf, a hinge's drive N m or lbf in, lengths mm, m or
  in, angles deg); values the files' converted and written in full
  (`String(x)`, the shortest decimal that reads back to the same double),
  not quieted; RFC 4180 quoting, CRLF lines.
- *Item 4*: the clock without the zeros a time ends in (`units.ts`
  `clockTime`: the arm's "t = 0.0000 s / 4.4000 s" reads "t = 0 s / 4.4
  s"), the dropped zeros' room put after the run's end in figure and
  punctuation spaces so "frame" does not move; a length between 1e-6 and
  1e-3 of its unit a plain decimal ("0.0003785 m/s", not "-3.785e-4");
  the legend's scale from 0 (`tension.ts`: ticks from 0, the slack colour
  to its threshold in the bar) to "peak 42.8 N", its title "Cable
  tension" on one line (the scale in its title attribute); the plot's
  limit label at the end and on the side of its line the trace leaves
  clear (`plot.ts`, `limitLabelPlace`: right above, right below, left
  above, left below, the first no segment of the trace crosses, a spike
  between two points counted); an event's row wrapping its first line
  rather than cutting it and its values short ones first
  (`events.ts`, `rowValues`, 24 characters: "segment 0, clearance 0.250
  mm," then "depth over 4 cord radii (deep inside the part)"); "tension,
  the largest along it" in the plot's menu and "the largest along this
  cable now" in the tooltip; mesh levels within a tenth of a finer one
  not offered and, asked for (the settings' default), drawing that one
  (`info.ts`, `ALIKE_FRACTION` 0.9); the card's "points drawn" counting
  the laid ropes' vertices (`viewer.pointsDrawn`); the section's default
  axis for parallel slides side by side the world axis they share
  (`section.ts`; crossed slides keep "do not share one axis"); a wrap's
  coils over each other picked front first (`pick.ts`, `chooseSegment`:
  among the segments the pointer is on as drawn, within the drawn radius
  and half a pixel, the nearest the eye; off them the nearest on screen
  as before) and the tooltip's "the front one of 3 under the pointer";
  a folder below a root holding one run and only scenes (an example's
  `.isim`, `.iscene`, `scene/`) one item opening the run with the scenes
  as its parts (`tree.ts`, `group`); an address the server does not have
  a page (`crates/viewer/src/app.rs`, `not_found`: HTML, the path
  escaped, `<a id="home" href="/">`, no-cache), `/api` and `/api/...`
  keeping the JSON 404. The dark ramp's top against the stored swatch
  measured (CIEDE2000, `theme.ts` `deltaE`): #ffffd4 29.21, and the
  other steps 23.14 to 34.64 (light: 23.83 the least), all past
  `MIN_DELTA_E` 20, so the palette stands and a test now holds every
  step of both ramps to it, not only the ends and the middle.
- M.2's verifier's lesser items: the ruler's reading kept in the view
  and off the tooltip (`placeTip` in the view's pixels); an angle whose
  corner is on an end says "angle undefined"; the mesh detail menu's
  title names the level chosen; the standard views' buttons on one line
  (cut with an ellipsis, not wrapped, at 130 % text).

**Tests changed.** `tree.test.ts`'s first tree reads "arm/ [isim]" with
"arm [iscene]" and "scene [scene]" under it (it read three items in a
plain folder; the count of items, 8, holds). `walk2.spec.ts` item 2
opens every folder by its chevron, since a grouped example's name opens
its run (its count, 12 rows with a meta, holds). `walk3.spec.ts`/
`walk3.test.ts` and `info.test.ts`: the tackle's levels offered are [0]
(its 0.8 % level is now "near-alike"); `audit.spec.ts` B-8 serves the
tackle with a display level of 10,000 faces so its detail menu still
offers two levels to fail a mesh at. `readout.test.ts`: fmtNumber(2e-5)
is "0.00002000". `tension.test.ts`: the ticks and the gradient from 0.
`plot.test.ts`, `walk3.test.ts`: the menu's words. `section.test.ts`:
parallel slides. `shell.spec.ts`'s no-shift test now shows and puts
away the Export section, makes a picture (the canvas at twice its size
and back, its pixels as they were), turns the loop on and off, and pins,
moves and lets go a frame (canvas and camera held). New:
`ui/src/m3.test.ts` (20 tests), `crates/viewer/tests/not_found.rs` (2),
`ui/e2e/export.spec.ts` (9).

**Measured.** On the counterweight fixture (541 frames): frame 0
pinned at the last frame, every ghost body at `trajectory.npz`'s frame-0
position to float32, 82,364 pixels changed, 169 of them within 6 px of
the car's frame-0 place; the read-out's travel now, pinned and the
difference against the files within the words' last place; the plot's
pinned tension within 0.5 %. The PNG at window size (1352 x 808) differs
from the canvas in 0 of 1,092,416 pixels; with panels 59,965 of the
card's 60,155 pixels differ (the card drawn in); at 2x, 4,159 of 4,200
sampled pixels match the view's (the rest on edges). The plot's CSV:
every one of the 541 tensions `trajectory.npz`'s float32 number for
number, each time the file's `t`; the read-out's CSV: each stop's force
`tendon.npz`'s number for number, each slide's travel within the float32
frames' bound, in N, mm and s, then lbf and in. The shipped capstan at
frame 25: 6 segments under the pointer at one place, the front one read,
the same coil a pixel either way. The shipped faults run's row at 100 %
and 130 %: its first line whole, "segment 0" sharing its line.
**Gate** (the main session, 2026-11-13, after the session that built
the rung was interrupted before running it; `out/next/M.3/gate.sh` and
`gate_b.sh`, logs beside them): part A 3,589 s at 4cc463ea under a load
of 11-40 from other sessions (another `cargo test` and a browser). fmt,
both clippy runs and doc rc 0; `cargo test --all --features reference`
rc 0 in 557 s, 299 Rust tests, `the_golden_runs_are_the_golden_digests`
and `every_v_response` ok (no golden byte, no frozen response moved);
the budgets failed twice on the instruction counts and pass after the
ruling below (251 s); vitest 345 tests, the tree timing test failed
under load and is made relative below; e2e 157 passed in 48.6 min (148
before: `export.spec.ts`'s nine new). Part B: involve-examples built
against the release binary in 28 s with 0 warnings and 27 screenshots,
88 tests passed and 1 skipped; the VS Code extension's unit tests on a
real server, its `.vsix`, and its webview e2e on relay.isim,
relay.iscene, mast.isim and a dark editor theme all EXIT 0 (12.5-13.5 s
from the double click to a drawn run; the viewer dark in the dark
editor). The webview runs failed first for two reasons the gate found
in the harness, not the extension: the editor's PATH held no `involve`
(the workspace is involve-examples' `out/`, not a built checkout; the
gate script now puts `target/release` on it), and, on nixpkgs'
code-server 4.91 (Code 1.91), a file double-clicked within seconds of
the start opened as a text document (the binary notice) because the
remote extension host had not yet registered the custom editor: every
dark-theme run and the first run of each batch. `code-server.ts` now
opens the file again when it sees that notice and says how often (three
of the four runs, once each), and its failure path takes the screenshot
and the editor area's words before stopping the editor (it stopped the
editor first and then crashed on a re-entrant `fail`, so M.3's first
failures left no picture). `vscode/README.md` records the race. Gate
time recorded as `M.3,3589,4cc463ea` in `tests/runtimes.csv`, part A's;
part B 82 s for the webview runs and 30 s for the examples.

**Open.** The picture with panels leaves out the read-out's close
button (an icon drawn by `<use>`, which an SVG image of itself cannot
reach) and draws no rounded corners. A table of an unfinished load has
empty cells for the frames not in (the section says how many). The
example's three files grouped only when they sit in a folder of their
own: at a root, as the e2e's own runs do, they are listed as before.

### 2026-11-13 - the history rewritten: every cited commit remapped

When this folder became a repository of its own (commit 339c3e95, the
workspace root files added), its history was rewritten: the same
commits, messages and dates, new hashes. Every hash this document, the
ladder and `tests/runtimes.csv` cited was dead (`git cat-file` found
none of them; the old workspace repository holds none either). The main
session remapped them by message: a gate-time row's hash is the commit
of the rung's build it ran on (the first ancestor of the row's recording
commit whose subject names the rung, read by hand for N.0 and the
walk-through rounds); the tags resolve themselves (`involve-v1.0.0` =
1d634a59, `involve-v1.1.0` = cb3b8bb1); v1's final GOAL.md is at
cb166a17 and v1.1's at b17982bb (each the parent of the commit that
replaced it). M.1's and M.2's rows were checked against the commits
that follow each other in the log (`4ea3f197` then its gate time, and
so on). The seconds are untouched.

### 2026-11-13 - ruling during M.3: the instruction baselines moved with the toolchain

M.3's gate was the first since V.6 to run the budgets (M.1's and M.2's
ran fmt, clippy, the two test tiers, vitest and the e2e; the budgets
are the scheduled full tier's in CI, which has never run). Two
instruction budgets failed: r4's stroke 7.716 G (+7.9 % on 7.150 G),
with the checks 7.881 G (+6.7 %); mk2's cycle 27.76 G (+4.5 %, under
the 5 %). The counts do not depend on load, so the main session built
the V.6 commit (262b91bb, the `r4_stroke_checked` baseline's) with the
toolchain in use today and counted it the same way
(`out/next/M.3/count.sh`): 7.7159 G, against the head's 7.7136 G. The
compiler is the cause: the baselines were measured with nixpkgs' rustc
1.93, and this machine's channel (25.05) now ships 1.86, so the pinned
1.93 comes through rustup (CLAUDE.md), whose build of the same release
emits about 7 % more instructions on this code. No Involve change moved
a count by more than 0.03 %, and the golden digests passed in the same
gate. Ruling (the main session in the owner's place, as the budgets file
requires a record for any baseline move): the three instruction
baselines are set to this gate's counts on 7a90a9ae, dated today;
`measured_v6` is kept beside them; the 5 % margin stands. The owner may
overrule; a return to a nixpkgs 1.93 would show as a count about 7 %
under the new baselines, inside the margin.

### 2026-11-13 - during M.3's gate: the tree test's bound made relative (the owner's ruling)

`tree.test.ts`'s "5,000 runs in under 50 ms" failed in M.3's gate at
107 ms (load 12.6 at the step's start, 40 by the e2e's end: another
session's `cargo test` and a browser beside this gate) and in three
re-runs at 113-131 ms under load 26-32; alone at a quieter moment it
read 21-35 ms. Under the owner's ruling (above: a wall-clock bound "may
be raised, or made relative to a baseline measured in the same run"),
the test now times the build as the least of three and holds it under
the greater of 50 ms and three times a reference measured in the same
run: the same 5,000 paths split and sorted, O(n log n) work of the
build's order, so a loaded host scales the bound with itself and a
quadratic build still fails by a wide margin. Old: one build under
50 ms. New: the least of three under max(50 ms, 3 x the reference).
Seen at load 19-29: the build 7.7-14.2 ms, the reference 20-42 ms, the
bound 65-96 ms. Process CPU time was tried first and rejected: vitest's
worker counts its compiler and collector threads, and read 62-123 ms of
CPU for 21-35 ms of wall time. This is M.4's "flaky timings" item for
`tree.test.ts`, done early; `resources.rs`'s descriptor read stays for
M.4.

### 2026-11-13 - owner: `involve limits --json` added to the goal

The owner asked for a command that prints the binary's constants so
agents and scene builders can read them. It is work-list item 7 and a
criterion of M.4 (the command, its JSON and text, its doc and tests;
derived from the constants the code enforces) with the examples' kit
reading it in M.5. Not a new output file (it prints to stdout), so no
stop condition; the golden digests and the frozen responses are
untouched by it.

### 2026-11-13 - owner, during M.3's verification: the wheel zoomed to the bound at a fractional pixel ratio

The owner: "the scroll seems extremely sensitive running in the involve
window" (the native VS Code's webview). Found: three r160's OrbitControls
reads a wheel event's delta against `100 * (window.devicePixelRatio | 0)`,
an integer; the owner's editor is at zoom level -0.5, whose webview has a
ratio of 0.91, so the divisor was 0, every event an infinite zoom, and
the camera jumped to its bound (U-8's) at one click. Measured in headless
Chromium (`out/next/M.3/wheel-probe.mjs`): one notch of 100 px at a ratio
of 1 took the distance x1.053 (0.95's inverse), at 0.9 x20 (the far
bound), and at 2 only x1.013: a notch was half a step on a high-density
screen too. Fix: OrbitControls r160 is vendored (`ui/src/vendor/
OrbitControls.js`, MIT, three's licence beside it, the original byte for
byte but one patch marked at its site) and the wheel's step comes from
`ui/src/wheel.ts`: a notch is 100 px (deltaMode 0), 3 lines (Firefox) or
one page, 0.95 a notch, the pixel ratio no part of it (5 vitest tests);
`e2e/view.spec.ts` test 7 turns a notch at ratios 0.9, 1 and 2 and reads
the same step from each (Chromium divides a dispatched wheel delta by the
ratio before the page sees it, 111 px at 0.9 and 50 at 2 from a 100, so
the probe's x20 and x1.013 were those deltas through the old divisor; the
test sends 100 x the ratio and checks the page saw 100 px). Landed after M.3's gate and verification began,
so it is covered by the next gate (the verifier's fix round) and not by
the one recorded above. Ground rule 7 holds (vendored with its licence);
no output byte or frozen response moves.

### 2026-11-13 - M.3 verified (and M.2, never verified before): pass, five lesser faults

The independent verifier (Opus; its brief `out/next/M.3/verify-brief.md`,
its report `out/next/M.3/verify1/report.md`, its gate logs and eight
probes beside it) re-ran the whole gate on a76c99fb under load 38-40
(part A 3,334 s: the full tier stopped once on `resources.rs`'s
descriptor test, fault 3, and passed whole with `--no-fail-fast`, 297
tests, goldens and the 150 responses ok; budgets, vitest 345, e2e 157
in 43.8 min, the examples, the four webview runs all rc 0), read every
M.3 criterion against its module, tests and e2e, and probed the app
(the ghost pinned at frame 0 and at the end, rebuilt on a hidden body,
a section and a detail change; the picture at 1x to the pixel and at 2x;
the CSV in every unit and a body name with a comma and a quote; the 404
page's escaping; the capstan's coils at 46 of 46 overlaps; the tree at a
root and in a folder). Ground rules 1-7 hold; no changed test was
loosened. It checked the budgets ruling by its own count (the V.6
commit and the head 0.03 % apart under today's compiler) and judged the
tree test's new bound acceptable under the owner's ruling. **Verdict:
M.3 passes; M.2 passes too** (each of its criteria read the same way;
its Open items stand). Five lesser faults, none blocking:

1. Picture sizes offered that Chromium's drawing buffer does not give
   (about 2^25 pixels, whatever the GPU's largest render size says: a
   2560 x 1600 window offered 3x and Save refused it by name, cleanly).
   Fixed in the next entry.
2. A one-frame run: Loop enabled and Pin drawing a ghost over the bodies,
   "1 rows" in the Export note, "1 frames" in the tree. Fixed in the
   next entry.
3. `resources.rs`'s descriptor test refused a connection once under load
   38 (passed 8 of 8 alone): not a wall-clock limit, so outside the
   timing ruling. To M.4's flaky-timings item, with the detail.
4. `tree.test.ts`'s reference sort is timed once, cold, while the build
   is the least of three: the bound rises more than it need under load
   (67 ms build, 49 ms reference, bound 147 ms in its gate). To M.4's
   item: the reference as the least of three after a warm-up.
5. Three e2e checks proved less than their names: the "with panels"
   picture never compared to the page, the item-4 tooltip check inside
   an `if`, and the ghost-position check "comparing the frame's X with
   itself". The first two fixed in the next entry. The third is kept as
   it is: it reads the ghost objects' drawn positions
   (`viewer.ghostDrawn`) against `trajectory.npz`'s frame-0 X read from
   the file by the test, two sources, and the pixel check beside it
   proves the place on screen.

Not covered by the verifier, and not by this batch: real GPUs (the
buffer cap may differ), high-DPI screens, Firefox, Safari, desktop VS
Code; an unfinished load's CSV caught in the app; the orthographic
zoom's drift. The wheel fix (7f0f0c1c) landed during the verification
and is covered by M.4's gate.

### 2026-11-13 - M.3's verifier's lesser items fixed

- `IMAGE_MAX_PIXELS` is 32 M (`ui/src/export.ts`), under Chromium's
  drawing-buffer budget of about 2^25 (the verifier's 8145 x 4072 for a
  request of 8192 x 4096), so a size offered is a size made; the refusal
  by name at Save stays as the guard for a GPU that gives less.
  `m3.test.ts` holds the cap under that measure and reads [1, 2] for a
  2560 x 1600 window.
- Loop and Pin are disabled on a run of fewer than two frames
  (`main.ts`); the Export note and the tree say "1 row" and "1 frame"
  (`tree.test.ts` reads the tree's; `export.spec.ts`'s tenth test makes a
  one-frame run from the relay's scene with a duration under one output
  step, as the verifier did, and reads the two buttons disabled, Play not,
  "1 row" and "1 frame"; 158 e2e tests with the wheel's).
- `export.spec.ts`: the picture with panels is compared to the page's own
  screenshot of the view's box, piece by piece (the card, the plot
  strip, the triad, the events' line: three quarters or more of a
  piece's pixels within 24 levels); the item-4 tooltip check asserts
  the tooltip is shown and holds the words.

### 2026-11-13 - M.4 split into M.4a (the data) and M.4b (the model)

The main session, under "Risks" ("if a rung's work is more than one
builder can carry, it is split"): M.4 held the first solver change
since v1 (serial joints: the scene format, the tendon model, a
calibration, an example, the viewer's drawing of a chain) beside seven
smaller items of data, drawing, timing and the owner's `involve limits`.
Each half gets a builder, a gate and a verification of its own, so a
golden byte moved by the solver's change is found by its own gate and
not among seven other diffs. M.4a first (its `limits` command and docs
are what M.4b's format growth extends), then M.4b. The wheel fix
(7f0f0c1c) and M.3's lesser fixes (46fe5c43) landed after M.3's
verification; M.4a's gate and verification cover them.

### 2026-11-13 - M.4a built: the data, and `involve limits`

**Built.** Seven items, each with its unit test, an integration or e2e
test that reads a number, and a line in `CHANGELOG.md`'s Unreleased.
Items 2 and 6 were built by two Opus builders in worktrees of their own
and cherry-picked; the rest by the main builder.

- *The counterweight's step* (N.0 finding 4; 16e59e90). Found: the car
  lands on its buffer on a slack cord while the counterweight falls back
  onto it over the frictionless sheave; the sheave node's row is `-P`
  with the car's segment taut and `ds / gam` with both slack, so its root
  lies within one double of `s` from that boundary. At h = 3.9e-7 s one
  double of `s` (5.55e-17 m at 0.3228 m) moves the damped cord's row by
  1.32e-8 N (stiffness `EA (1 + beta / h) / L0`, 2.38e8 N/m), over
  `NEWTON_TOL` (1e-8); Newton stood on the nearest double, 1.54e-8 N, for
  its 30 iterations, and every halving made the reach larger. Fix
  (`crates/tendon/src/solver.rs`, `floor_accept`; `linalg.rs`,
  `at_float_floor`; `consts::FLOOR_ULPS` = 4): only at the halving's
  floor (depth `HALVINGS`), a residual within four times
  `sum_k |J_ik| ulp(x_k)` on every row is accepted, and counted
  (`Counters::at_floor`). Accepted only where the run stopped before, so
  no step any finishing run commits is decided differently: the golden
  digests hold. summary.md gains a line, and the run's stdout a clause,
  only when a run had such a step (never on a golden run). Tests:
  `linalg::tests::a_residual_within_one_double_of_its_root_is_at_the_floor`;
  `tendon/tests/calibrations.rs`, `the_counterweight_pushed_at_0_7_s_runs_to_its_end`
  (the example's scene without meshes, the push at 0.7 s: reads at_floor
  1 of 17 halvings, the run to 2.7 s, the two top stops 0.770085 N each
  = (push - (Mc - Mw) g) / 2 within 1e-6, the cord at Mw g); with
  `FLOOR_ULPS` 0 it fails with N.0's message, at t = 0.751745 s.
- *An unwrapped wrap and a via's fillet* (6cfd1d8f, cherry-picked as
  08274a64). route.rs gives a wrap come off (dth < 0) the length
  `|A-in| + sf r dth + |out-B|`, always longer than the straight line
  from A to B (6.0033 against 6.0 on a unit circle with the neighbours 3
  away and 1.1 off centre), so no straight line has the model's length.
  The app draws the straight line, no fold (`rope.ts`, place "off"), and
  states the difference in the hover. A via is a sharp corner in the
  solver, so the fillet is kept and its cut, `2t - R beta`, stated ("the
  model's length here is the sharp corner's, 5.11 mm longer than
  drawn"). `rope.spec.ts`'s length test now holds drawn + stated to
  tendon.npz within 0.1 % on every cord-frame, the 13 it passed over on
  each faults variant included (the most stated on the unwrap cord
  0.2168 % of its length: a straight line alone would fail), checks
  that the wraps drawn straight are exactly those with theta < 0, and
  that nothing is stated elsewhere; the fillet variant joins the runs
  (41 frames, worst 0.0032 %, the most stated 6.14 %); a hover test
  reads the stated number against the trajectory (5.11 mm at frame 20,
  0.248 mm on the unwrap cord at frame 34). `rope.test.ts` 4 tests
  added.
- *`/api/events?cords=1`* (a95855f9): each event gains a last field,
  `cord`, the first part of `where` that is one of the scene's
  `tendons.cables`, or null; `cable` keeps its meaning (null for a tendon
  run). Read as `bends` is (422 naming it otherwise); without it, or with
  `cords=0`, the answer is byte for byte what it was (the 150 frozen
  responses hold). `ui/PROTOCOL.md` in the same commit; `STABILITY.md`'s
  events.csv row; fuzzed (`events_csv` with and without the cords, the
  same rows read or refused; `api` with the `cords` key: 438,181 and
  354,610 runs in 2 minutes each, no crash). The app asks for it and
  `eventmark.ts` takes `cord` before `where`'s parts. Tests:
  `events.rs`'s `a_tendon_events_cord_is_named`;
  `viewer/tests/events_cords.rs` (the faults smoke run: 5 of 6 events
  name a cord, each against events.csv's own `where`; `cords=0` and
  `cords=7` against the plain and the `cords=1` answers; -1, x, "" and 1.5
  refused naming `cords`); `eventmark.test.ts` 1 test.
- *F-1's absent quantities* (7b38de00): `ui/README.md`'s "Absent" item
  names them: a particle run's slide drive and stop forces (`drive`,
  `stop_force`: tendon.npz's, which a particle run does not write), and a
  tendon run's `motor_current` (NaN in every frame); and, held but not
  read, `motor_torque` and tendon.npz's `v`. None added to a file.
  `viewer/tests/absent.rs` holds the list to the files: the README names
  each; 5 smoke runs NaN in every frame; the V runs: capstan, cascade and
  r4 (particle) have neither field, faults and mk2_cycle (tendon) NaN in
  all 451 and 40,779 values.
- *The flaky timings* (e38b52ce). `resources.rs`'s refusal was not
  timing: the vendored tiny_http splits a connection into two halves,
  the second a `try_clone` it unwrapped, so a connection accepted with
  the process's last descriptor panicked the accept thread and the server
  ended (the hook, exit 70), refusing every later connection. Under load
  another descriptor held for a moment made the free count odd; at 23 or
  25 spare it failed every time. The split is now fallible
  (`vendor/tiny_http/src/util/refined_tcp_stream.rs`, `lib.rs`: the
  connection closed, the loop waits 50 ms as for a failed accept);
  `vendor/README.md` and `STABILITY.md` say so; the test runs at 24 and
  25 spare, so both parities are met every run, no wall-clock bound
  added; `http` fuzzed 2 minutes after the patch (141,274 runs, no
  crash). `tree.test.ts`: the reference sort warmed and timed as the
  least of three, as the build is, and the rows-and-filter check the
  same way under its unchanged 50 ms.
- *Decimation time* (f3464135, cherry-picked as 31620ffb). Callgrind on
  mk2's drum to 50,000 faces (218,762 in; 598.5 G instructions, 41 s at
  load 3-5) put about 79 % in `closest_on_triangle`, 3.73 G calls: 2.36 G
  from `collapse_tracked` reassigning 20.5 M tracked points against every
  face round the merged vertex (115 on average), 1.37 G from
  `within_bound`. Two cuts that change no decision: the bound check asks
  a point's own new face first (its answer is an "any"), and the
  reassignment (`group_candidates`, `nearest_face`) skips a face only
  when its guarded box (grown by 1e-12 of its largest coordinate, slack
  1e-9) proves it can neither beat nor tie the point's distance, keeping
  the old loop's least distance, first index rule. 196.9 G instructions
  (-67 %), 0.66 G closest points; 16.4-19.3 s against 36.0-47.0 s
  interleaved at load 9-19; the 33 V decimations from 502 s to 295 s,
  each with its FNV digest unchanged. Tests:
  `the_pruned_nearest_face_is_the_full_loops` (a 48-sliver fan with ties,
  a zero-area and a far triangle, every start: the same face, under half
  the closest points), `a_point_that_measures_nan_takes_the_first_face`;
  `viewer/tests/decimate_work.rs` (full tier: the drum decimated to
  `DISPLAY_FACES` by `decimate_counted`, its SHA-256 pinned, every
  decision count equal to the pre-cut run's, closest points <=
  659,174,748 against 3,730,481,768). No clock in either.
- *`involve limits [--json]`* (8c94d0f8; work-list item 7).
  `crates/cli/src/limits.rs`: one table (`TABLE`) of the code's own
  constants, each with its key, unit, words and `source`, plus
  `validate::LIMITS` itself (each bound with the fields
  `format::FIELDS` gives it), `validate::RULES`, the version block of
  `version --json` without its GPU probe, and the exit statuses. Text and
  JSON from the same table; `docs/limits.md` generated by
  `tools/gen_format_docs.sh` and held by `docs.rs`
  (`the_limits_reference_is_what_the_code_writes`); `involve --help`,
  `involve help limits` and the README list it. The design check's
  private thresholds were made public so the table can name them.
  `crates/involve/tests/limits.rs` (7): every `pub const ...: Limit` of
  validate.rs is a key with its bounds to the bit (45); every bound of
  config.rs a key of `server` with its value (20); every public numeric
  constant of consts.rs, the design check, runctl.rs and stl.rs a key
  (47, found by reading the sources, so a constant added without a key
  fails); every exit status; docs/scene-format.md's Bounds table the same
  numbers (45 rows); `involve run --help`'s numbers the table's; and
  `tests/limits_keys.txt` (207 keys) never losing one. Unit tests: keys
  unique, every source names a constant in its file, docs and text name
  every key.

**Found by the gate.** Nothing beyond what the items' own checks had found: every step rc 0 at the first run, no re-run needed. The full tier stopped nowhere; `resources.rs` passed at both parities in it.

**Tests changed.** None loosened. `rope.spec.ts`'s length test: stricter
(the 13 cord-frames a faults variant passed over are now held; new
checks on which wraps are drawn straight and that nothing is stated
elsewhere). `rope.test.ts`'s unwrap assertion expected the fold; it now
expects one straight span plus the stated amount: stricter.
`view.spec.ts` test 1 accepts an "off" place holding the marked segment
or node: as strict. `resources.rs`'s descriptor test runs at 24 and 25
spare instead of 24: stricter (the odd count failed every time before
the fix). `tree.test.ts`: the reference timed as the least of three
after a warm-up (the build's own bound, max(50 ms, 3 x reference),
unchanged), so the bound rises less under load: stricter; the rows and
filter check timed the same way under the same 50 ms: as strict, fewer
false failures. `help.rs`'s flag test covers `limits`. New:
`calibrations.rs` 1, `linalg.rs` 1, `events.rs` 1, `events_cords.rs` 2,
`absent.rs` 2, `limits.rs` 7, `limits` unit 2, `docs.rs` 1,
`decimate.rs` 2, `decimate_work.rs` 1, vitest 6 (356 in all).

**Measured.** Gate on a4502c40 (`out/next/M.4a/gate.sh` and `gate_b.sh`, logs and `steps*.csv` beside them), load 1.8-13 through part A (a quieter host than M.3's): part A 1,732 s. fmt, both clippy runs and doc rc 0; `cargo test --all --features reference` rc 0 in 368 s, 317 tests passed and 0 failed, `the_golden_runs_are_the_golden_digests` and `every_v_response` ok (no golden byte, no frozen response moved; `decimate_work` pinned the drum's bytes in the same tier); the budgets rc 0 in 89 s (the instruction counts, the binary's size, the first frame: within their budgets, no baseline moved); vitest 356 passed (350 before); e2e 161 passed in 21.1 min (158 after M.3's lesser fixes; `rope.spec.ts` 15, 13 before). Part B 59 s: involve-examples built against the release binary (9 examples, 0 warnings) and 88 passed, 1 skipped; the VS Code extension's unit tests (6), its `.vsix`, and the webview e2e on relay.isim, relay.iscene, mast.isim and a dark editor theme all rc 0 (10-12 s each). Fuzzing (2 minutes each, `tools/fuzz.sh`): `events_csv` 438,181 runs, `api` 354,610, `http` 141,274, no crash. The numbers each test read are under Built. Gate time recorded as `M.4a,1732,a4502c40` in `tests/runtimes.csv`.

**Open.** The unwrap cord's stated amount is under a millimetre, and
`fmtLength` rounds to a thousandth of a millimetre there, so a smaller
difference would read "0.000 mm longer than drawn" (wording). The corner
check still passes over cord-frames with a wrap come off (the length
check does not). Decimation: a sharper in-plane bound for fan slivers
would cut the remaining 61 G of reassignment closest points but needs an
error analysis under rounding; Vec growth in `neighbours`/`region` costs
about 8 %; no instruction budget was added for it (`decimate_work`
pins the work exactly; the builder's proposed baseline 196.9 G is
recorded here for the owner). `involve limits` prints the decimation's
slots and queue as this machine's (half its cores), the docs say "this
machine's". M.5's kit reading it is M.5's.

### 2026-11-13 - owner: M.4a's two rulings confirmed

The owner confirmed the two rulings the main session made in the
owner's place at M.4a's build ("those two rulings are fine, carry on"):
the counterweight fix's summary.md line ("steps accepted at float64's
floor"), written only for a run that hits the floor, is within ground
rule 1 (no existing output's bytes move; not a new output file); and
the decimation cut carries no instruction budget of its own, since
`crates/viewer/tests/decimate_work.rs` pins its work exactly.

### 2026-11-13 - M.4a verified: pass, four lesser faults

The independent verifier (Opus; brief `out/next/M.4a/verify-brief.md`,
report `out/next/M.4a/verify1/report.md` with its probes beside it)
re-ran the whole gate on b7aa97d2 (part A 2,318 s under load 7-32:
every step rc 0, the full tier 679 s with goldens and the 150 responses
ok, budgets, vitest 356, e2e 161 in 25.2 min; part B on 778bf510, the
owner's rulings only), the three fuzz targets (no crash), cargo deny
and audit (clean, with current versions: nixpkgs' cannot parse the
advisory database's CVSS 4.0 entries, CLAUDE.md), and read every M.4a
criterion against its code and tests. It confirmed the counterweight's
cause with an instrumented solver, swept 362 runs of the calibration
scene (push times, a 900 m offset, stiffer cords: every run that
finished ended at the analytic state within 1e-6, no accepted step
wrong), decimated the 23 V bodies at six budgets before and after the
cut (138 responses, every SHA-256 the same) and compared the pruning
with the full loop on 16.6 M random sliver cases (0 different), checked
five bounds against the binary's refusals one double past each, and
diffed every changed assertion (none loosened). **Verdict: M.4a
passes.** Four lesser faults, all placed in M.4b's first item (the
solver and the limits table are M.4b's files):

1. The floor acceptance covers the floor set by the unknowns' precision,
   not the positions': the calibration scene 900 m from the origin
   still stops (a residual at ulp(900 m) x the stiffness), and a push
   40 ms earlier stops a step after one floor acceptance; the CHANGELOG
   claimed more than that.
2. The floor line's words ("no double nearer the root") claim more than
   the check proves.
3. Seven enforced constants missing from `involve limits` (two flag caps,
   two start-check constants, the scene JSON's nesting depth, the npy
   header's size, the guides' sample count).
4. The text and `docs/limits.md` print some values with 17 digits; a key
   overflows the column.

Its answers to the two judgment calls: the summary line is within
ground rule 1 and placed as `docs/outputs.md` says; `decimate_work.rs`
guards the cut but not a constant-factor regression elsewhere in the
decimation (a callgrind budget on the decimate example at +5 % of
196.9 G would), which the owner's ruling leaves as it is. Its
observation, for the record's Open: a stiff damped cord within bounds
(EA 6e5 N, damping 0.05 s) now runs on at the floor about a thousand
times slower than the calibration scene, physically sound (energy
balance 9.5e-6 J), with nothing said until summary.md's count.

Not covered: real GPUs, Firefox, Safari, desktop VS Code; the
descriptor test near load 40; the tiny_http panic before the patch not
reproduced; no proof that no scene can fool the floor check (the
argument stands in its report, 2.1).


### 2026-11-13 - M.4b built: serial joints, and M.4a's four lesser items

**Built.** M.4a's verifier's four items first, then the chain. The
viewer item and the involve-examples example were built by two Opus
sub-builders on disjoint files (briefs `out/next/M.4b/viewer-brief.md`,
`example-brief.md`); the rest by the main builder.

- *The floor's reach counts the body positions* (8ffa407c; fault 1).
  `at_float_floor` takes each row's reach from what the step holds
  fixed (`Solver::fixed_reach`): a segment's straight part resolves to
  one double of its ends' world coordinates, its tension to `kk` times
  that, weighted into the momentum rows (`|G|`) and the node rows
  (`1 + e`); a slack segment within `FLOOR_ULPS` doubles of going taut
  has the taut one's reach, and a node with both segments slack the jump
  to the sliding law, `|ds| |1/gam - cd|`; a stop's gap row one double
  of each face's point over `gam`. Still only at the halving's floor. On
  the verifier's scene 900 m out Newton went round between the car's
  segment taut at 3.5e-6 N and slack at -1.5e-9 N (1.5e-14 m of `s`
  apart) against a tension reach of 5.4e-5 N. Test:
  `the_counterweight_900_m_out_runs_to_its_end` (the analytic state
  within 1e-6, as the scene at the origin). The verifier's sweep re-run
  on the new binary (`out/next/M.4b/floor/`): 160 of 161 pushes finish
  900 m out (159 before), as at the origin; the one that stops is the
  0.66 s push at both offsets (a residual 1e10 times its reach, a real
  failure); one stiff cord (EA 6e4, damping 0.05) that stopped now
  finishes after 218 floor steps at the analytic state within 4.4e-10.
- *The floor line's words* (2fa29220; fault 2): summary.md says "N
  steps at the smallest step size accepted with the residual at
  float64's resolution (within 4 times one double's reach of every
  quantity it depends on)"; `docs/outputs.md` and the CHANGELOG the
  same, the CHANGELOG naming the push that still stops; a unit test
  holds the line.
- *Seven constants in `involve limits`* (f5663bac; fault 3):
  `run.max_wall_most` (`runctl::MAX_WALL_MOST`, a literal before; its
  refusal and `run --help` now say it), `run.max_memory_least` and
  `max_memory_below`, a section `start` (`MIN_COVERAGE`, `DENSE_MAX`,
  `guides::MAX_COUNT`), `formats.scene_json_depth_most`,
  `server.npy_header_most`; the source sweep grown to their files (two
  arithmetic constants of `guides.rs` excepted by name), the keys file
  and `docs/limits.md` regenerated.
- *Values as the JSON prints them* (c34b045d; fault 4): the shortest
  decimal that reads back, the key column the longest key's width; a
  unit test holds every float of the table to its JSON form and each
  section's values to one column.
- *The scene format's `parent`* (e710f280). `bodies[].parent`: absent
  or null the world, written only when set (`normalize`'s
  `WRITTEN_WHEN_SET`), so a scene without it reads and writes the bytes
  it did; another body, not itself, its chain ending at the world,
  refused by name; its depth within `CHAIN` (16, a new bound in
  `validate::LIMITS`, `involve limits` and the docs). Every body's pose
  and axis stay given at the scene's pose in the world; the parent
  carries them. `tests/chain/two_link.json` seeds `scene_mutate` and the
  `scene_json` corpus.
- *The tendon mode solves the chain* (d72dba74, a06cde4f).
  `involve_geom::chain`: a body's pose is its parent's carrying motion
  of its own joint's pose, its joint's axis and pivot carried with it;
  a point's velocity per unit rate sums every coordinate up its chain; a
  body on the world goes through `Frame`'s own arithmetic. The route's
  Jacobians read it through a trait (`PointRates`). In the solver,
  gravity, loads and stops act through every coordinate that moves the
  point; a chained coordinate's momentum row is Kane's, the bodies'
  linear and angular momenta differenced over the step and projected on
  its columns at q1, its Jacobian the chain's mass matrix over h (the
  Jacobians' own change with q left out, as the cords' geometric
  stiffness is); its drive force, the kinetic energy and
  trajectory.npz's world poses (`Q` carried, `V`, `W` through the
  chain; `angle` and tendon.npz's `q` the joint's own) the chain's. A
  joint in a chain takes a drag but not a mu (refused by name: its
  reaction carries the bodies beyond it, which the normal force of the
  forces on the body alone does not hold). Where the maths is written
  down (the tendon and geom crates' docs) it is extended; RUST-GOAL.md
  is involve-py's, outside this repository, and was not edited.
- *The calibration* (`crates/tendon/tests/calibrations.rs`, beside the
  counterweight's; the brief's `crates/involve/tests/` has no
  calibrations file): a two-link arm on hinges. Its static angles under
  two cords at the tip against the closed form (`tan th = L1 fx / ((M1
  L1C + M2 L1) g - L1 fz)`, `tan ph = L2 fx / (M2 L2C g - L2 fz)`) after
  a push: 8.5e-9 and 5.7e-9 rad against 10 `NEWTON_TOL` over the
  forearm's weight's stiffness, 3.3e-7; the cords at their pretension
  within 1.5e-7 N; posed 0.05 rad off it moves. Both joints driven: the
  drives' torques the weights' moments through the chain within 1.1e-16
  N m. Its two swinging modes' periods against the linearised mass
  matrix: 1.7e-7 and 9.7e-7 relative against 1e-5 (the coupling term
  moves the fast mode from 8.17 to 12.78 rad/s). A refusal test for
  what a chain may not ask for.
- *The design check* (d72dba74, 5ecd61fa): the stroke poses the chain;
  a stop's gap rate runs through every coordinate that moves each face.
  `tests/design/stop/carried_past` (REFUSE) and `carried_seated` (none):
  a collar carried 2 um and 1 um down by its parent slide; a check that
  read it without its parent saw both clear.
- *The viewer* (3acd44f0, 0538be8b, the sub-builder). The frames carry
  world poses, so the 3-D view composes nothing. `/api/run?chain=1`
  adds each body's `parent` (protocol 1 grown as `cords=1` was;
  without it byte for byte; 422 naming it; fuzzed `api`, 382,823 runs);
  the summary's `com` for a body of a chain in a tendon run is the
  scene's, not frame 0's (a chain whose drives start moved drew a mesh
  154 mm off on `tests/chain/moved_start.json`); the Bodies row and the
  read-out say "hinge on Upper", a chained slide's travel is measured in
  its parent's frame. vitest 363 (356 before); `ui/e2e/chain.spec.ts` 3
  tests on the elbow fixture and `moved_start.json`: the forearm drawn
  at the file's X and Q, its frame within 1.6e-8 m of where the upper
  arm carries the elbow, the read-out's angle against `q` to float32,
  the section, the ghost and an event mark on chained bodies.
- *The example* (involve-examples 3b7a31c, the sub-builder):
  `examples/elbow.py`, a two-link tendon arm, each link lifted by a cord
  from a driven drum, the elbow's cord over the shoulder's pulley and
  the elbow's. Claims: the forearm's centre of mass where the chain puts
  it (1.7e-16 m), each cord's length change `-(r_s dq_s + r_e dq_e)`,
  the wraps, and at rest each joint's moments (thinnest margin 1.7x).
  `.external/involve-examples` had no repository; the sub-builder made
  one (a first commit of the tree as found, then its work).

**Found by the gate.** The size budget: the release binary is 6,306,056
bytes, +10.66 % on the baseline (5,698,496, 2026-11-11) against the 10 %
limit, 6,268,346: 37,710 bytes over. M.4a's lesser items left the binary
at 6,259,776 (8,570 under), the format change at 6,266,976. The
solver's first build was 6,345,872: `cable_geometry`, generic since this
rung, was inlined into its three callers (3 x 13 KB) and the tree's
order pulled in a sort; both cut (a06cde4f, -39.9 KB). What is left is
the chain's own code (`Tree::at`, `Tree::new`, Kane's rows, the
trajectory's composition, the larger `evaluate`, `system` and
`Model::new`: about 33 KB) and the viewer's `chain=1` and app (about 3
KB). Stopped there: the budget is the owner's (a baseline moves only
with a record), see Open. Also found on the way, before the gate: the
full tier's `fail_well` caps test expected `--max-wall`'s old refusal
words (20aa5217).

**Tests changed.** `fail_well.rs`: `--max-wall`'s refusal now names its
cap, and 2e9 is refused: stricter. `linalg.rs`'s floor test takes the
new argument: as strict, plus the positions' cases. No assertion
loosened. New: `calibrations.rs` 5 (900 m, three arm calibrations, the
chain refusals), `chain.rs` (geom) 4, `scene/tests/validate.rs` 1,
`output` 1, `limits` unit 1 grown, `viewer/tests/chain.rs` 3, design
fixtures 2, vitest 7, e2e 3, involve-examples 10.

**Measured.** Gate on a06cde4f (`out/next/M.4b/gate.sh`, `gate_b.sh`,
logs and `steps*.csv` beside them), load 2-6: part A 1,788 s. fmt, both
clippy runs and doc rc 0; `cargo test --all --features reference` rc 0
in 381 s, `the_golden_runs_are_the_golden_digests` and `every_v_response`
ok (no golden byte, no frozen response moved; the full tier also ran
green after the lesser items, 319 passed, after the format change, 320,
and after the solver change, 328); budgets rc 101: the instruction
counts and the first frame within their budgets, the size over (above);
vitest 363; e2e 164 passed in 21.8 min (161 before). Part B 70 s:
involve-examples (10 examples) built and 98 passed, 1 skipped; the VS
Code extension's unit tests, `.vsix` and the four webview e2e rc 0.
Fuzzing 2 minutes each (`tools/fuzz.sh`): `scene_json` 692,668 runs,
`scene_mutate` 15,720, `container` 196,571, no crash (the unminimised
corpus entries dropped). Gate time recorded as `M.4b,1788,a06cde4f` in
`tests/runtimes.csv`.

**Open.** For the owner: the binary's size budget (37.7 KB over 10 %):
move the size baseline, raise the margin, or ask for the chain's code
to be cut further (each KB now costs a feature). A joint in a chain has
no mu (slide friction or a thrust bearing on a chained joint, or one
carrying a child): its reaction would need the chain's inertia; refused
by name. A chained coordinate's Newton Jacobian leaves out the change of
the Jacobians and of the world inertia with q (the residual is exact, so
a step converges to the same root; measured by M.4b's verifier against
an exact-Jacobian build, within 1.3 % of its Newton iterations on the
calibrations, the three-link statics and the elbow example, and 42-46 %
more on a fast large swing: 2.83 against 2.00 a step on a 1.6 rad
two-link swing, 2.92 on a three-link swing, 2.29 on `two_link.json`;
the number given at M.5). The summary's `com` from frame 0 is still wrong for a body on
the world whose own drive starts away from 0 (an older fault; fixing it
moves frozen responses; PROTOCOL.md says so). A chained slide's read-out
is its travel from the scene pose (`q`) while a slide on the world reads
from frame 0. `involve-examples` now has a git repository the owner did
not ask for.

### 2026-11-13 - ruling during M.4b: the size baseline moved with serial joints

M.4b's gate failed one step: the release binary, 6,306,056 bytes at
a06cde4f, is 10.66 % over the size budget's v1.0 baseline (5,698,496 at
0d27566, margin 10 %, limit 6,268,346). M.4a had left 8.6 KB of room;
the builder cut 39.9 KB of its own (one `cable_geometry` instead of
three inlined copies, a sort the tree's ordering brought in) and
stopped rather than move a baseline, as the budgets file requires. What
remains is the chain itself: the format's parent field with its checks,
`involve_geom::chain`, the chain's rows and mass matrix in the solver,
the viewer's parent (about 33 KB), the first growth of the model since
v1 and the thing this rung delivers. Ruling (the main session in the
owner's place): the size baseline moves to this binary, dated today,
with v1.0's kept beside it as `measured_v1`; the margin stays 10 %,
since the budget guards growth nobody asked for, not a feature the goal
names. The owner may overrule (a smaller chain, or a wider margin).

### 2026-11-13 - M.4b verified: pass, four lesser faults; the size ruling amended

The independent verifier (Opus; brief `out/next/M.4b/verify-brief.md`,
report `out/next/M.4b/verify1/report.md`, probes beside it) re-ran the
whole gate on a4509f9f (part A 2,041 s under load 11-23, every step rc
0: the full tier 458 s with 331 tests, goldens and the 150 responses
ok, budgets, vitest 363, e2e 164 in 24 min; part B 82 s; four fuzz
targets, no crash; deny and audit clean) and checked the chain
independently: Lagrangian integrations (scipy DOP853) of two- and
three-link pendulums, a bead on a slide carried by a free hinge, a
bead and a pendulum on a driven spinning arm, a stop on a last link, a
tip mass carried by a pendulum, each agreeing with the solver to first
order in h (4.3e-3 rad at h = 1e-4, 4.3e-4 at 1e-5) or to the hand
equilibrium (a ledge force 1.22625 N to 3e-10); the calibration's
closed forms re-derived by virtual work and in world-angle coordinates
(the same modes); the old and new scene writers run on 826 scenes (816
byte-identical, the rest the new fixtures the old reader refuses) and
both binaries packing all 297 reference scenes identically; the
refusals (cycles of two and three, an absent parent, itself, depth 17,
a mu on a chained body) and the acceptances (depth 16, null, a drag);
`chain=1` against a live server; the design check's fixtures with and
without their parent. Each step a quasi-Newton step on the exact
residual: iterations within 1.3 % of an exact-Jacobian build on the
calibrations and the example, 42-46 % more on a fast large swing.
**Verdict: M.4b passes.** Four lesser faults, placed in M.5's first
item (above): the Bodies row's parent name cut off at 1400 px; a world
body's friction may name a chained body (accepted, should be refused);
the design stroke's sub-steps ignore a chain's summed turn; the
record's "a little slower" without its number. Observations to Open: a
fixed parent takes Kane's rows (first order, consistent); the elbow
driven to its singular poses stops on slack-cord node rows (older
class); "found 17.0"; a clipped refusal.

**The size ruling, amended.** The verifier measured the chain's cost
against the commit before it: 45,400 B (0.8 % of v1.0), with the other
562 KB over v1.0 the viewer's growth from v1.1 through M.4a; and judged
a 10 % margin on the moved baseline (630 KB of room, 14 times the
chain) looser than the guard is for. The main session agrees: the
baseline stays moved to M.4b's binary (each rung's growth was its own
feature, recorded; v1.0's size is kept beside it), and the margin is
2 % (126 KB) so the room above the baseline stays small; the budgets
file's comment now says where the 607 KB came from. The verifier asks
that the ruling be put to the owner rather than left standing by
default, and it is: the owner may keep v1.0's baseline with an 11.5 %
margin instead, or set the margin otherwise.

### 2026-11-13 - owner: the release binary's size budget removed

The owner, asked to confirm or overrule the size ruling: "There is a
release binary size budget? If there is, you can remove that." So the
budget is gone: `[size.involve]` from `tests/budgets.toml`, the test
`the_binary_within_its_size_budget` from `crates/involve/tests/budgets.rs`,
the clause from ground rule 7 and from CONTRIBUTING.md's budgets
paragraph. The two rulings that moved its baseline during M.4b stand in
the record as history; nothing else depended on them. The instruction
budgets and the first-frame budget stay as they were.


### 2026-11-13 - M.5 built: examples, docs, and a fresh audit

**Built.** M.4b's verifier's four lesser items first, each with its
test; then work-list item 5 and the examples' kit reading `involve
limits`; then the audit by two Opus agents and every broken finding
fixed. Brief `out/next/M.5/build-brief.md`.

- *The Bodies row's parent* (7f5f49e7; M.4b fault 1). The kind words
  ("slide on Arm") go whole to a second line under the name when they
  do not fit beside it (`#bodyList` styles); `chain.spec.ts` reads every
  row's name and kind words whole (no overflow, no ellipsis, inside the
  button) at 1400 and 360 px.
- *Friction against a chained body* (f95ce287; fault 2). `model.rs`
  refuses by name a world slide's joint entry whose `parent` is a body in
  a chain, a mu or a drag: the friction row read that body's own
  coordinate, its motion on its parent. Test
  `a_world_slides_friction_on_a_chained_body_is_refused` on the
  verifier's `p8_fric_parent` scene, both forms refused, the same entry
  against a world body run.
- *The stroke's sub-steps* (983d73a4; fault 3). `stroke::chain_turn`:
  the largest turn of any body in the world, a chained body's the sum of
  its chain's hinges' turns; a body on the world its own, so a scene
  without a chain is laid as before. Test at depth 5, every link turning
  0.9 of HINGE_SUBSTEP the same way: 5 sub-steps where the old rule gave
  1.
- *The chain's quasi-Newton cost given its number* (0b788ac7; fault 4):
  M.4b's record and `chain_inertia`'s comment now say "within 1.3 % of an
  exact Jacobian's iterations on the calibrations and the elbow example,
  42-46 % more on a fast large swing (2.83 against 2.00 a step)".
- *A chosen event framed* (1e2d3047; item 5's faults scene). "Frame" at
  the end of the events' line under the view, or F: the camera keeps the
  direction it looks from and is centred on the chosen event's mark (its
  box, sleeve or dot), the mark's sphere (never under 3 % of the model,
  `EVENT_FRAME_LEAST`) filling the part of the view no panel covers as
  the home view fills it with the model. Choosing an event still moves
  nothing; framing is a view control (ground rule 6). `eventframe.ts`
  pure (vitest 5), `viewer.frameSphere`; `view.spec.ts` test 8: each of
  the shipped faults run's six events chosen at home (camera unchanged
  to the float), framed by the button (the last by F): centred within
  0.55 px of the free part's centre, its radius on screen within 1 % of
  the home view's fill (476 px across against 25-48 px at home), every
  point of the mark inside, the direction kept to 1e-9; at 360 px the
  line no taller than its note needs. The scene and its golden run are
  untouched.
- *"deepest inf mm" stands* (no change): summary.md keeps the golden
  words; the viewer's are "depth over 4 cord radii (deep inside the
  part)" in the event's row, its title, the line under the view and the
  mark's title (`events.ts` `DEEP_WORDS`, held by `walk4.test.ts` and
  `walk4.spec.ts`, `export.spec.ts`), checked on the faults run here;
  README's "Next" names both.
- *The capstan's README* (involve-examples 24f3280). Seen in the viewer
  first (close-ups with the rack at opacity 0.25): A's and B's cords go
  over the top and once more round the post in the groove; C's over the
  top alone. The README says so and how to see it.
- *The READMEs and the gallery* (a5cd1770; involve-examples 605ccdc).
  `README.md`'s "Look at it" walks the shell as it is (header, activity
  bar, the column's views, the triad, the run's card, the player) where
  it described a "Files" strip and left and right panels; the faults
  bullet names Events and Frame. `ui/README.md`'s "info panel" (five
  places) is the run's card or the read-out, the Section's "panel" the
  View's Section; `vscode/README.md` and `examples/README.md` likewise.
  The gallery: `tools/shots.mjs` kept pictures keyed on the `.isim`
  alone, so a run unchanged since M.0 kept a shot of an older shell
  (counterweight and relay were two rungs old); it now keys on the
  binary too and serves every run in each picture, so the Files view
  lists all ten; `test_build.py` holds the key. 30 shots retaken and
  looked at (the workbench shell, light, the run's card bottom right).
- *The kit reads `involve limits --json`* (involve-examples b3993cd).
  `kit/involve.py`: `limits()` once a process; `outside_limits(doc)`
  holds every number of a scene to every `scene_bounds` entry by its
  `fields` (a direction or quaternion by its length, an inertia's
  diagonal and products, a table's columns, the friction row's mu, a
  chain's depth, a guide's every number; any other bound read as its
  numbers, so a new plain bound needs nothing there), naming the path as
  Involve's refusals do and the bound's own `expected` words; `pack`
  refuses before `involve pack` runs. `tests/test_limits.py` (13): ten
  bounds each one double past (MASS both ends, LENGTH, DIRECTION,
  INERTIA_OFF, TABLE_TIME, DRIVE_VALUE, MU, EA, DURATION's exclusive
  end) refused by the kit with the same path and words `involve check`
  refuses with (exit 65), and the bound itself passing both; a chain of
  17 against 16; the limits read once; every shaped bound a bound and
  field the binary prints.

**The audit.** Two Opus agents (brief `out/next/M.5/audit/brief.md`,
`check-brief.md`). The auditor (on a frozen copy of the binary at
a5cd1770, 53 min, load 5-25) repeated N.5's coverage table and added a
row for everything since (the shell, M.2's view and ruler, M.3's loop,
pin, ghost and export, the chain, Frame): every involve-examples run and
scene, the shipped five, the reference runs, unreadable files, an empty
root, a root of many runs; pointer alone, keyboard alone, touch; 360 x
740 to 2800 px, browser zoom to 200 %, both themes; the VS Code webview
(gate B's harness on its own extensions folder); reload and Back,
throttled 2 Mbit/s, a cold mesh cache, the server stopped and
restarted; a new user's first minutes. Report `out/next/M.5/audit/
report.md` (96 table rows, 339 screenshots, scripts and measurements
beside it). The checker re-ran 12 findings from the report alone (all
reproduced), changed no severity, found no row unexercised without a
reason (two thin: the pin's both values and difference, pictures at 2x
to 4x, which it then checked clean), and added one finding
(`check.md`). Every line of N.5's minimum list is there now; no feature
proposed.

Findings by severity: broken 3, blocks a task 0, lesser 13.
- A-1, broken: an event chosen before its frame is in was named, marked
  and offered to Frame at once, the mark laid on the frame still shown;
  Frame then framed a place 42.7 mm from the event's (57 px off centre
  once the frame came). Fixed (b4139d87): `eventframe.eventState`, the
  event kept while its frame is asked for, marked only once it is shown.
  Test: vitest 1, `view.spec.ts` test 9 (the faults scene at 50,000
  frames a second, its last event's chunk held: no line, no mark, no
  Frame and F inert until it comes; then framed 0.55 px off centre and
  staying); without the fix it fails.
- A-2, broken: a body at opacity 0 still took the pointer (hover and
  click chose the relay's unseen Frame plate over the lift). Fixed:
  `pickBodyHit` skips a body at opacity 0. C-1, broken (the checker's):
  the ruler snapped to that unseen surface (two clicks in empty space
  read 37.08 mm); the same fix (dfa9437d holds it). Test: `view.spec.ts`
  test 10 (the plate picked at 832 of 7,232 points at 1, at none at 0, 26
  of them the body behind, a click there choosing it; 40 ruler clicks
  where only the plate was: none on it; at 0.05 picked again).
- A-3, lesser but fixed (a leak, N.5's B-4 class): a body's or event's
  box drawn when a run was cleared kept its geometry, one a run opened.
  `clear()` frees them. `audit.spec.ts`'s B-4 test grown: ten cycles of
  two runs with a body and an event boxed, 14 geometries throughout (16
  to 43 without the fix).
- A-5, lesser but fixed (it broke M.1's "no serious axe finding"): the
  event marks were buttons inside the track's slider. They lie beside it
  now (`#trackBox`, the marks a group over the track, drawn as before);
  `polish.spec.ts`'s axe pass adds the faults run with an event chosen
  in both themes and widths (it opened only the relay, which has no
  marks), and fails without the move.
- The rest lesser, to M.6's walk-through list below.

**Found by the gate.** Nothing: every step rc 0 at the first run, no
re-run. Also found on the way: the gallery's stale shots (above).

**Tests changed.** None loosened. `chain.spec.ts` grown (rows whole);
`view.spec.ts` 3 tests added (8, 9, 10) and its root a fine-rate faults
run; `audit.spec.ts`'s B-4 grown; `polish.spec.ts`'s axe pass grown to a
run with events. New: `calibrations.rs` 1, `stroke.rs` 1, vitest 5
(`eventframe.test.ts`), involve-examples `test_limits.py` 13 and
`test_build.py`'s viewer key.

**Measured.** Gate (`out/next/M.5/gate.sh`, `gate_b.sh`, logs and
`steps*.csv` beside them) begun at b4139d87, the C-1 test's commit
(dfa9437d, an e2e file only) landing before its e2e step, so the gate
covers dfa9437d; load 4-21. Part A 2,026 s: fmt, both clippy runs and
doc rc 0; `cargo test --all --features reference` rc 0 in 442 s, 333
passed, `the_golden_runs_are_the_golden_digests` and `every_v_response`
ok (no golden byte and no frozen response moved); budgets rc 0 in 98 s
(instructions and first frame; the size budget is gone, the owner's
ruling above); vitest 368 (363 before); e2e 167 passed in 24.7 min (164
before). Part B 93 s: involve-examples (10) built and 111 passed, 1
skipped (98 before); the VS Code unit tests (6), `.vsix`, install and
the four webview e2e rc 0. Gate time recorded as `M.5,2026,dfa9437d` in
`tests/runtimes.csv`.

**Open.** The verifier's observations from M.4b: a fixed parent takes
Kane's rows rather than the world's (consistent, first order, about 30 %
more numerical dissipation over 1 s); the elbow driven to its singular
poses stops on slack-cord node rows (an older class; the elbow cord's
"down" case not excluded as the chain's); an integer bound's refusal
prints "found 17.0"; the chain mu refusal's last words read "is not in
this engine; its drag is" (clipped). A stiff damped cord at the floor
runs on slowly with nothing said until summary.md (M.4a's; the owner's
choice). The summary's `com` from frame 0 for a world body whose drive
starts away from 0 (fixing it moves frozen responses: left, pending the
owner). For the owner: A-7 below (the ruler by keys) is filed lesser
against N.5's keyboard bar; whether a keyboard way to place points is
wanted is a ruling.

**M.6's walk-through list** (the auditor's words shortened; each
reproduction is in `out/next/M.5/audit/report.md` under its number):
- A-4: between about 640 and 1040 px with the column shut (to 1320 px
  with one open) the clock is cut; the frame number only in its tooltip
  (`scripts/p_clock_sweep.mjs`).
- A-6: at 360 px with a column open, Tab stops on the 3-D view hidden
  under the column, its ring unseen, the arrows orbiting a view the user
  cannot see (`scripts/p_reload_more.mjs`).
- A-7: the ruler's points are placed only by pointer or touch; no key
  places one (s2). For the owner's ruling.
- A-8: an empty root opens on an empty Bodies view and says "press
  Refresh in the files panel", which is not shown (`:8932/`, s9).
- A-9: at 130 % text with the settings' extremes, at 360 px the plot's
  value line and the pinned line are cut with no tooltip; the clock, the
  plot and speed menus, a cable's peak words and tree rows' counts cut
  with tooltips; at 1400 px with a column open the clock, the plot and
  picture-size menus and the events' line (`s11_settings.mjs`).
- A-10: at 360 px a chosen body's read-out with a pinned frame and a
  plot leaves 121 px of the view's 588 (mk2), 234 px (faults).
- A-11: times written two ways on one screen: the clock drops trailing
  zeros ("t = 0.375 s"), the plot's line and the pinned header keep them
  ("t = 0.3750 s").
- A-12: performance on SwiftShader under load 16-20: on r4 every control
  but choosing a plot over 100 ms (a step 479 ms, opacity 1,058 ms),
  on mk2 18 of 29; on the elbow a body chosen 123 ms, the pin 117 ms,
  opacity 103 ms; a cold mesh cache 22-44 s for the large runs' meshes
  (`meas/s8_perf.json`).
- A-13: the chosen event's row is not marked in the Events list, and
  Escape does not let the event go (its mark stays until a step).
- A-14: words: the Section's axis menu says "Fore (hinge)" where the
  rest says "hinge on Upper"; while playing the run's card shows
  "Playing: 35.0 frames drawn a second, 1.4 ms of script each"; a PNG
  "with panels" carries the card's hint "Click a body ...".
- A-15: the speed menu reads "1/100 slow mo..." at every width; the plot
  menu is cut whenever the player is narrow.

### 2026-11-13 - M.5 verified: pass, five lesser faults; four fixed

The independent verifier (Opus; brief `out/next/M.5/verify-brief.md`,
report `out/next/M.5/verify1/report.md`, probes beside it) re-ran the
whole gate on 5d966698 (part A 2,031 s under load 11-21, every step rc
0, the full tier 480 s with 333 tests, goldens and the 150 responses
ok; part B 95 s; deny and audit clean), ran the design check with the
binaries before and after the stroke change on 320 scenes (every
output byte-identical), counted the capstan's wraps from what the
viewer draws (A and B 3.000 pi, C 1.000 pi, as the README now says),
probed Frame in every state (the column open and closed, 360 px,
orthographic, a pin, after an orbit: 0.45-0.55 px from the centre,
the direction kept; Reset after it equal to Reset before, to 0.0),
re-ran the audit's three broken findings on the binary before and
after their fixes, and checked thirteen bounds of its own against the
kit and `involve check` (the same words every time). **Verdict: M.5
passes.** Five lesser faults:

1. At opacity 0 the ruler still snapped to the body's frame point
   (C-1's fix covered the surface only). Fixed below.
2. Frame was offered for an event whose cord was hidden, and did
   nothing. Fixed below.
3. `ui/README.md` kept "info panel" (split over a line) and "under the
   track" for the events' line. Fixed below; the older e2e descriptions'
   panel names stand as the tests' names.
4. The repository's `CLAUDE.md` still named the removed size budget.
   Fixed below.
5. The gallery is not byte-reproducible for the faults run: the
   opening framing fits the free part as the dock is at that moment,
   and the events' line joins the dock when `/api/events` answers, so
   the same run opens on two views by network timing (framed height
   741 against 768 px; 3 of 30 shots differ). No rule broken; to M.6's
   walk-through list (reserve the line's height from the first
   framing, or wait for the events before the first fit).

### 2026-11-13 - M.5's verifier's lesser items fixed (1-4)

`rulerCandidates` offers a body's frame only at opacity above 0, as the
pick does, and `view.spec.ts` test 10 counts any snap to the unseen
plate; the Frame control is shown only when the mark has something
drawn to frame (`renderEventNote`, re-run when a cord's checkbox
changes) and test 8 hides the cord event's cord, reads no Frame and an
inert F, and shows it again; `ui/README.md`'s words; `CLAUDE.md`'s
ground rule 7 and its example decision rule. The binary rebuilt for
M.6's walk.

### 2026-11-13 - the release path on this machine, proved before the tag

M.6 ends with the release built from the tag twice and compared to the
byte. `tools/release.sh` built with nixpkgs' rustc and cargo through
`nix/static-x86_64.nix` and `nix/static-aarch64.nix`; this machine's
channel (25.05) ships 1.86, under the pinned 1.93 (CLAUDE.md), so both
shells now take rustup's pinned toolchain (the arm64 std added to it
once), with nixpkgs' linker, cross gcc, static glibc and qemu as before
(6bb63815). Two more faults of the script on NixOS: it called
`/usr/bin/ldd`, which does not exist here (glibc's ldd is on the PATH;
b007dcb7), and in the cross shell the ldd on the PATH is the target
glibc's, which cannot run on the host, so ldd is a witness for a binary
of the host's architecture only; for the cross binary `file`'s
"statically linked" and qemu's run of `involve version` are the check
(26c237c2). Then the release of HEAD (26c237c2) built twice into two
folders: `involve-1.1.0-x86_64-unknown-linux-gnu`,
`involve-1.1.0-aarch64-unknown-linux-gnu` and the examples' tarball
byte-identical between the runs (sha256 f66f69e2..., 4445efc3...,
16a28d63...; 50 and 54 s). The compiler is rustup's 1.93.1, so these
bytes differ from v1.1's release (nixpkgs' 1.93.0); the numbers do not
(the goldens hold on the same binary's arithmetic, and the x86-64-v3
FMA ruling stands).

### 2026-11-13 - M.6, walk 1: the stranger's report and the rulings

The stranger (Opus; brief `out/next/M.6/walk-brief.md`, report
`out/next/M.6/walk1/report.md`, shots, exports and its own scene beside
it) followed the quick start to the letter, opened all ten examples and
their scenes, read every README number in the viewer, used every part
of the viewer once (52 key presses for one whole task), wrote a scene
of its own against `involve limits --json`, and tried the extension.
Verdict: "Yes, I would use it." Nothing crashed, hung or errored.
Fourteen findings; the main session's rulings in the owner's place,
each the owner's to overrule:

1. A misspelled field in `tendons.cables[]` or a node (`slak`,
   `brake_load`, `tpye`) is accepted and changes the physics; a body's
   is refused. **Fix**: refused by name as a body's is, the docs saying
   so; the golden guard first (if a reference scene carries such a key,
   stop and ask).
2. The default step loses 16 % of a bounce's energy with no warning.
   **Docs now** (`docs/outputs.md` and the README: the step sets the
   integrator's damping, how to read the balance, halve the step to
   check); a WARN in summary.md **only if no golden run trips it** at
   the threshold chosen (a summary line moves golden bytes), else
   recorded as open.
3. `run scene.json` refused without `--out` for a loose scene, with the
   message saying what to do. **As designed** (a loose scene's outputs
   need a place; an `.iscene` has one beside it).
4. A design the check refuses runs by default, and the faults README
   says `--no-check` let it. **Fix the README** (both the examples' and
   the faults example's); a stdout line "design check not enforced"
   **only if no test or digest holds stdout**.
5. Framing the examples' route_through_body event boxes the whole Frame
   body; the contact point is not marked. **Fix if `events.csv` carries
   the point** (the mark a dot at it, Frame on it); else open, with the
   reason.
6. The extension's e2e takes `WORKSPACE` and `EXTENSIONS_DIR`, which
   its README does not name; the "no binary" page is a PATH dump.
   **Fix**: the README names them; the page gives the short instruction
   and the places searched go to the Output channel.
7. Words cut: the speed menu at every width ("1/100 slow mo...", A-15),
   the Export menu's words at 1400 px, "Counterweight" wrapping, 115 %
   text's "fra...", 360 px's plot line. **Fix the speed menu's words**
   and the frame counter; the Export menu cuts its words after the
   numbers by design (its title holds them whole: check); the rest stay
   lesser on the list.
8. "relay/relay" on the card when a folder is served. **Fix**: the file's
   name when the folder's is the same, the path in the title.
9. The CSV's times as raw doubles. **As designed** (a table for programs;
   the README says so).
10. Speed at frame 0 is the forward difference, -5.3 mm/s for a body at
    rest. **Fix if the file holds the velocity** (tendon.npz's `v`,
    listed as held and not read); else open.
11. A mistyped run address says "moved or deleted" and opens on View.
    **Fix**: "no run named ... here", opening on Files.
12. The developer's words in user-facing text: `involve limits`' `why`
    fields citing rungs, the top README citing GOAL.md, `ui/README.md`
    mixing use with rung and test vocabulary. **Fix the first two** in
    plain words; `ui/README.md` split under two headings, the use of
    the viewer first and "For the developer" after, moved not
    rewritten.
13. The version says 1.1.0; the dev build's GPU line is a sentence.
    **Expected**: the tag's step sets 1.2.0; the static release says the
    short line.
14. The elbow README's "flexes 49.9" against the plot's 51.0 (settles
    at 49.9). **Fix the README**: both numbers.

Then walk 2.


### 2026-11-14 - M.6, fix round 1

The builder (Opus; brief `out/next/M.6/fix1-brief.md`) did every item
walk 1's rulings mark Fix, each its own commit with its test, then the
gate (`out/next/M.6/gate.sh`, `gate_b.sh`, copied from M.5's). Each
finding:

1. **Fixed** (26ea9dab). The golden guard first: every scene under
   `reference/`, `tests/`, `examples/`, the crates' fixtures, `ui/e2e`,
   `vscode` and the examples' `out/` (350 tendon scenes, 33 containers
   opened) holds no key in `tendons` the format does not list; the one
   found was the Python oracle's `z_extra` in
   `crates/scene/tests/fixtures/scene_v2_tendons.json`, a fixture
   written to show the key kept. The section, its cables, their nodes,
   its joints and its settings now refuse such a key by name with the
   body's words (`read::unlisted`, shared with `normalize`), the lists
   derived from `format.rs`'s table, which `docs/scene-format.md` is
   written from (regenerated). Test: `fixtures.rs`
   `misspelled_tendon_fields_are_refused_by_name` (`slak`,
   `brake_load`, `tpye` beside `type`, `tpye` for `type`, a joint's,
   the settings', the section's). `scene_json` and `scene_mutate`
   fuzzed 120 s each, clean.
2. **Docs** (699de9ef): `docs/outputs.md`, *Reading the balance*, and
   the README: the implicit step damps, the loss shows as `balance`,
   read it against `in`, halve the step to check (walk 1's scene: 0.0137
   J of 0.0877 at 1e-4 s, 0.00706 J at 5e-5 s). **The WARN: open, not
   added.** The balance over the largest of `in`, `start`, kinetic plus
   elastic and the dissipated sum, from the reference set's 60 summary
   files with an energy line: T1/stop and its two step variants 1.000
   (a weight caught by a stop: balance = in, the stop's loss is in no
   column), L5/push_mu0 0.747, T1/faults 0.423, T1/step_drum_x2 0.210,
   T1/drum_p1.2mm and drum_p0mm 0.105, then L5's sweeps 0.05-0.07; walk
   1's bounce was 0.156. Every threshold under 1.0 trips a golden run's
   summary.md, so none can be added without moving golden bytes.
3. **As designed** (the ruling).
4. **Fixed.** `involve run` prints, before its own line, `design check
   not enforced: the scene does not set design_check (involve run
   --design, or check --design, runs it)`, or with `--no-check` `checks
   skipped (--no-check): ...` (6ecf6a19). The guard: no test or digest
   holds run's stdout whole (`outputs.rs` and `smoke.rs` look for the
   `-> path` part; the golden test prints stdout only on failure; the
   examples' `run.txt` and `run_line` are unchecked). Test: `design.rs`
   (both lines, and none when enforced). The README's quick start shows
   the two lines. In involve-examples (d388653) the faults example runs
   with no flag (its `RUN_FLAGS = ["--no-check"]` removed) and its
   README and the top README say why it runs.
5. **Open.** `events.csv`'s `route_through_body` row holds `segment`,
   `depth` and `clearance`, not the contact point (the design check's
   text has it; the run's monitor does not write it), so the mark cannot
   be put at the point from the run's files, and writing it would move
   the golden runs' `events.csv`.
6. **Fixed** (48cff657). `vscode/README.md` names `WORKSPACE`, `ISIM`,
   `EXTENSIONS_DIR` and the rest, with an example; the harness honours
   `XDG_DATA_HOME` and says what is missing instead of an ENOENT or a 30
   s timeout; with no binary the page gives one instruction
   (`noBinaryText`) and the places searched go to the output channel
   (`searchedText`). Test: `serve.test.ts` (120 places: a page under 300
   characters with no path in it, a channel of 121 lines).
7. **Fixed, the speed menu and the clock** (e0448e37). The speed's
   choices are short (`1x`, `1/10x` ... `every frame`), each one's full
   words its option's title, the menu's title and the Settings' choice;
   the clock does not shrink, capped at what the row leaves with the
   plot's menu at its 60 px floor. Test: `e2e/m6.spec.ts` test 7 (every
   choice measured in the menu's font: 86 px of room at Standard; the
   clock whole at 1400 px at 100, 115 and 130 % and at 1200 px to 115 %;
   the Export size's numbers whole in 159 px, its title "the picture's
   size: 1352 x 768 px (window size)"), `m6.test.ts`. At 1000 px with
   the column open the clock is still cut (its title whole), and
   "Counterweight" in the Bodies list and the 360 px plot line stay on
   the lesser list, as ruled.
8. **Fixed** (663f7c49). `runLabel` (`info.ts`): the folder said once
   when the file's name is its folder's, the whole path the card's
   tooltip, the tab "relay - Involve". Tests: `m6.test.ts`, `m6.spec.ts`
   test 8 (a served folder's run and scene).
9. **As designed** (the ruling).
10. **Fixed** (f819e70f). The guard: `tendon.npz` holds `v`, frames x
    `meta.dofs`, each joint's rate relative to its parent as `q` is
    (`docs/outputs.md`). `/api/turns?joints=1&rates=1` adds each dof's
    `rate` (`turns.rs` `Rates`, matched to the scene, bounded, refused
    by name; `ui/PROTOCOL.md`; `STABILITY.md`); without it the answer is
    byte for byte what it was and the 150 frozen responses hold. The
    app's `speedAt` takes the solver's rate at the first and last
    frames, the central difference inside, in the read-out, the plot and
    the CSV. Tests: `viewer/tests/turns.rs` `rates_are_the_files_v`,
    `m6.test.ts`, `m6.spec.ts` test 10 (the counterweight's car at frame
    0 reads 0 in the read-out and the CSV, -9.14 mm/s at frame 1);
    `npz` and `api` fuzzed 120 s each, clean.
11. **Fixed** (579bea55). A 404 says `There is no run named
    "relai/relay.isim" here: the address may be mistyped, or the file
    moved or deleted. Pick a run from the files.`, and an address that
    names no run (a 404, or a 400 bad run id) opens Files in a wide
    window; a narrow one keeps its column closed. Tests: `m6.test.ts`,
    `m6.spec.ts` test 11 (1400 and 360 px).
12. **Fixed** (01e400b9). The bounds' reasons say "the test scenes'"
    and what was found where they said "the golden set's" and "V.2
    found" (`docs/scene-format.md` regenerated); `limits.rs`
    `the_document_speaks_the_makers_words` holds every string of
    `involve limits --json` but its `source`s free of "golden", "GOAL"
    and a rung's name. The README's "rung V.8", "GOAL.md, V.8", "R.8's
    counts", "RUST-GOAL.md's tolerances" and "GOAL.md's design record"
    are plain words, and its budgets no longer name the size budget the
    owner removed. `ui/README.md` moved, not rewritten, under "Using the
    viewer" (seven subheadings) and "For the developer" (Build, Test):
    478 sentences before and after, compared by script; two sentences
    moved to the developer's part, the rest of the mixed paragraphs kept
    whole on the user's side where their words could not be parted.
13. **Expected** (the ruling: the tag's step).
14. **Fixed** in involve-examples (4e8f298): the elbow's README says
    "flexes to 51.0 on the upper arm at 1.15 s, swinging past, and
    settles at 49.9", both from the run.

**Found by the gate:** nothing. Every step rc 0 on the first run; no wall-clock failure to re-run.

**Tests changed:** `fixtures.rs` `small_scenes_written_as_python_writes_them`:
v2_tendons is now refused naming its `z_extra` and, with the key taken
out of the text, written as Python wrote the rest (the committed
fixture files unchanged); `features.spec.ts` F-1 holds the speed at the
run's first and last frames to tendon.npz's `v` to 1e-12 where it held
it to the one-sided difference (the inner frames unchanged). Added:
`fixtures.rs` 1 test, `design.rs` assertions, `limits.rs` 1,
`viewer/tests/turns.rs` 1, `serve.test.ts` 1, vitest `m6.test.ts` 9,
`e2e/m6.spec.ts` 4.

**Measured:** the gate at 699de9ef under load 11-18:
part A 2,086 s (fmt, both clippy runs and doc clean; the full tier 489 s,
336 tests, the golden digests and the 150 frozen responses unchanged;
the budgets 112 s; vitest 377 tests; the e2e suite 171 passed in 1,477
s, 167 before), part B 90 s (involve-examples built in 35 s, 111 passed
and 1 skipped; the extension's unit tests 7 pass, the .vsix, its e2e on
relay.isim, relay.iscene, mast.isim and a dark editor). Outside the
gate: `v_reference` alone 245 s after the rates change; the four fuzz
targets 120 s each, clean.

**Open:** finding 5 (the contact point is in no run file); finding 2's
WARN (every threshold trips a golden run; the balance cannot tell a
step's damping from a stop's catch); finding 7's rest (the clock at
1000 px with the column open, "Counterweight" wrapping, the 360 px
plot line); finding 13 at the tag. Then walk 2.

### 2026-11-14 - M.6, walk 2: the second stranger's report and the rulings

A second stranger (Opus; `out/next/M.6/walk2-brief.md`, report
`out/next/M.6/walk2/report.md`) walked the whole program again after
fix round 1 and tried walk 1's fourteen findings: nine gone (the
misspelled cord field refused by name, the design check's line and the
READMEs, the extension's variables and page, the doubled name, the
speed at frame 0, the mistyped address, the elbow README), three
changed (the step's loss documented, the cut words mostly fixed, the
developer's words gone from the help and `limits`), the rest as ruled
or the tag's. Verdict: "Yes, I would use it." Its own scene (a cord
with slack on an inclined slide with friction) gave the overload it
had estimated by hand (14.06 N against about 14.5 N). Twelve findings,
the rulings in the owner's place:

1. Framing the examples' route_through_body event fits the whole Frame
   body and the whole span, so the contact with the brace is never
   shown. **Fix in the viewer**: an event that names a segment is
   framed on the sleeved segment, not the body's box (the box stays
   drawn); the exact contact point stays open (the file has none).
2. In code-server 4.91 the first double-click opens the file as text;
   the README's status list says so. **Accepted**: the editor's race,
   documented, the harness reopens; not seen in the owner's VS Code.
3. A misspelled top-level key (`desgin_check`) is kept silently, by the
   documented rule. **Fix**: `check` and `run` print a note for an
   unknown top-level key within two edits of a known one ("unknown
   field desgin_check: did you mean design_check?"), no refusal, no
   output file changed.
4. The CSV's raw doubles and float32 residues. **As designed** (walk 1's
   ruling 9).
5. Words cut in the Export picture menu (by design: the numbers whole,
   the words in its title) and the plot menu at 130 % and 360 px
   (lesser, A-9 on the list). **Accepted**.
6. The plot's playhead and the clock write one time two ways. **Fix**:
   the playhead's time through the clock's own formatter.
7. "drive: 0 N now, 0 N pinned" under "drive: none". **Fix**: no drive
   comparison for a body nothing drives.
8. Developer vocabulary left: record citations in `ui/README.md`'s
   user section and `vscode/README.md`, `limits`' finding classes by
   number, the shipped `examples/README.md`'s re-pack commands citing
   `tests/smoke/` paths the tarball lacks. **Fix**: the citations
   stripped from the user-facing sections (the sentences kept), the
   classes named by their words, the re-pack commands on the tarball's
   own files.
9. The examples' "What the examples found" out of date against
   `docs/scene-format.md` (wound's unit, the inertia-less body). **Fix**
   (the examples' repository).
10. `run` without `--out`. **As designed** (walk 1's ruling 3).
11. The version. **The tag's step**.
12. "1 events". **Fix**: the plural.

Then walk 3.


### 2026-11-14 - M.6, fix round 2

The builder (Opus; brief `out/next/M.6/fix2-brief.md`) did every item
walk 2's rulings mark Fix, each its own commit with its test, then the
gate (`out/next/M.6/gate.sh`, `gate_b.sh`; round 1's logs moved to
`out/next/M.6/fix1-gate/`). Each finding:

1. **Fixed** (85f0afb0). A framing fits the sleeve alone when the mark
   draws one (the segment or the node's arc the event names), else the
   body's box and the dot as before (`eventframe.ts`,
   `eventFramePoints`; the viewer gives the mark's parts,
   `eventParts`); the box stays drawn. On the examples' faults run the
   route_through_body event's sphere is 141.7 mm in radius round lift's
   segment 0, against the Frame box's 314.7 mm half diagonal that was
   fitted before. Tests: `eventframe.test.ts` (1), e2e `m6.spec.ts`
   "walk 2, 1" on the examples' faults fixture (the points framed are
   the sleeve's; Frame zooms in; the sphere centred in the free part to
   2 px and filling it as the home view does to 1 %; the span 450.6 px
   across in a 741 px free part; the box still drawn). The exact contact
   point stays open: `events.csv` holds none.
2. **Accepted** (the ruling: the editor's race, documented in
   `vscode/README.md`'s status list; the harness reopens).
3. **Fixed** (886a5470). `involve check` and `involve run` print first,
   for each top-level key the format does not have within two edits of
   a field the document has (and closer than half its length), `note:
   <scene>: unknown field desgin_check: did you mean design_check? (a
   field the format does not have is kept and not read)`; on stdout,
   on stderr under `check --json`. No refusal; the scene runs as
   written (`involve_scene::format::near_misses`, the optimal string
   alignment distance, `NEAR_EDITS` 2). The guard: 1,052 scenes under
   `reference/`, `tests/`, `examples/`, the crates, `ui/e2e`, `vscode`
   and the examples' repository (33 containers opened) hold no such key
   (the one unknown top-level key is a fixture's `extra_top_level`), so
   no test or golden scene prints a note. The format's page and the
   README say it. Tests: `format.rs`
   `a_near_miss_at_the_top_is_named_with_its_field` (every committed
   scene clean), `design.rs`
   `a_near_miss_at_the_top_is_noted_and_changes_nothing` (`desgin_check`
   and `acknowleged`: check's status and its output past the notes the
   same, `--json`'s stdout still JSON, run's `events.csv`, `tendon.npz`
   and `trajectory.npz` the same bytes as the scene without them); the
   `scene_json` fuzz target runs `near_misses` on every input
   (d68504d9; 120 s, 390,843 runs, clean).
4. **As designed** (walk 1's ruling 9).
5. **Accepted** (the Export menu cut after its numbers by design; the
   plot menu at 130 % and 360 px lesser, A-9 on the list).
6. **Fixed** (14806b53). The plot's line writes its time, at the
   playhead and at the pointer, through the clock's own formatter
   (`units.ts`, `playheadTime`: `clockTime` unpadded). Test:
   `m6walk2.test.ts` (the tackle's 2.5 s, the arm's and the
   counterweight's 0 s, the walk's scene's 0 and 87 ms, each the clock's
   text).
7. **Fixed** (342c5c61). A read-out says whether its drive line reads a
   drive (`Readout.driven`), and `compareLines` leaves the drive out
   when neither frame's does; the drive's value and the CSV's columns
   are unchanged. Test: `m6walk2.test.ts` (2: the counterweight's car;
   a driven body and one whose drive reads other than 0 keep it).
8. **Fixed** (a081e031), the four places. `ui/README.md`'s "Using the
   viewer": the record's citations stripped (rungs, "round N", F-1 to
   F-5, "N.6 part 2's ruling", "ground rule 1", "the owner's rule",
   "U-2's fit", "item 1", "until M.4") with the source files and code
   names cited beside them, the sentences kept; two stale sentences put
   right on the way (the speed at a run's ends is `tendon.npz`'s `v`;
   Frame fits the place on the cord). `vscode/README.md`: "rung M.1",
   "rung N.7", "rung M.3's gate" in plain words. `involve limits`: the
   design findings named by their class's word (`plausible`,
   `wrap_angle`, `via_angle`, `capstan`, `bend_radius`); the mass
   bounds' "class 1" was wrong besides (a mass outside them is a
   `plausible` warning); `docs/limits.md` regenerated. The shipped
   `examples/README.md`: the re-pack commands on `tests/smoke/` moved to
   `CONTRIBUTING.md` ("The shipped examples", `docs.rs`'s message
   pointing there), and the README shows unpack and pack on the
   tarball's own files (the round trip byte-identical for capstan, stop
   and faults). Tests: `limits.rs` `the_document_speaks_the_makers_words`
   also refuses a class by its number; vitest `readme.test.ts` (4: the
   three READMEs' user-facing text holds no rung, rung name, "round N",
   F-N/U-N/A-N, ground rule or record citation; the examples' README no
   `tests/smoke` or `crates/` path).
9. **Fixed** in involve-examples (239d1f1). "What the examples found"
   says each bullet was found in 1.0.0 and the version that fixed it:
   `wound` an angle and the com/inertia rule on the format page and in
   `check` (1.1.0), the span's parity ray (1.1.0), serial joints (1.2.0),
   the counterweight pushed at 0.7 s running to its end (1.2.0, M.4a's
   floor acceptance); the examples keep what they were built with.
10. **As designed** (walk 1's ruling 3).
11. **The tag's step.**
12. **Fixed** (671a99a5). `involve run`'s last line counts in words:
    "1 event", "1 frame", "1 step" (`counted`); stdout only, no test or
    digest holds it, and summary.md's "event(s)" is an output file and
    not touched. Test: `design.rs` `the_run_line_counts_in_words`.

**Found by the gate:** nothing. Every step rc 0 on the first run; no
wall-clock failure to re-run.

**Tests changed:** none loosened. `view.spec.ts` test 8 unchanged in its
text: its `eventFrame().points`, which it holds inside the free part,
are now the points framed (on the shipped faults run's through/Wall
event the span, no longer the Wall's box with it); it passed before the
gate alone and in it. Added: `format.rs` 1, `design.rs` 2, `limits.rs`
assertions, vitest `eventframe.test.ts` 1, `m6walk2.test.ts` 3,
`readme.test.ts` 4, e2e `m6.spec.ts` 1.

**Measured:** the gate at a081e031 under load 11-25: part A 2,067 s
(fmt, both clippy runs and doc clean; the full tier 474 s, 339 tests,
the golden digests and the 150 frozen responses unchanged; the budgets
99 s; vitest 385 tests; the e2e suite 172 passed in 1,488 s, 171
before), part B 96 s (involve-examples built in 36 s, 111 passed and 1
skipped; the extension's unit tests 7 pass, the .vsix, its e2e on
relay.isim, relay.iscene, mast.isim and a dark editor). Outside the
gate: `scene_json` fuzzed 120 s, clean.

**Open:** finding 1's exact contact point (no run file holds it);
finding 2's code-server race (the editor's; documented); finding 5's
cut words (lesser, as ruled); round 1's open items (the step's WARN,
the clock at 1000 px with the column open, the 360 px plot line);
finding 11 at the tag. Then walk 3.

### 2026-11-14 - M.6, walk 3: the third stranger's report and the rulings

A third stranger (Opus; `out/next/M.6/walk3-brief.md`, report
`out/next/M.6/walk3/report.md`, 103 shots) walked the whole program
after fix round 2 and tried walk 2's twelve: three gone (the drive line
under "none", the examples' "What the examples found", the plural),
four changed (Frame closes in on the sleeved span, the near-miss note,
the plot line's time, the READMEs but the viewer's user part), the
rest as ruled or the tag's. Verdict: "Yes, I would use it." It also
tried `--jobs`, `--max-steps`, SIGINT mid-run, `--dry-run`, a typo in
`tendons.joints` (refused by name). Twelve findings, the rulings in the
owner's place:

1. A slide's `mu` without a `parent` is silently ignored: the stranger's
   scene ran frictionless (6.67 N against its hand figure of 3.88 N with
   mu 0.3), `tendon.npz`'s `friction` empty, and the format page never
   says `parent` is needed. **Fix, with the golden guard**: a joint with
   `mu` (or `drag`) and no `parent` is refused by name ("a slide's mu
   takes effect against the body it slides on: give the joint its
   parent") by `check` and `run`, if no reference, golden, shipped or
   example scene carries such a joint; else a note on stdout and a WARN
   in `check`. `docs/scene-format.md` says it either way. Friction
   against the world as a model extension goes to the next goal's list.
2. An invalid scene is listed in the tree as a normal scene, and opening
   it says "This run cannot be shown" with the absolute path, where the
   README says an unreadable item is greyed with the reason. **Fix**:
   the listing reads a scene as opening it would, the item greyed with
   the server's reason, "scene" not "run" in the words; the 150 frozen
   responses hold (every V item reads).
3. Two events at one time share one mark on the track and only the top
   one takes the click. **Fix**: a shared mark's title names each, and a
   click on it chooses the next of them in turn.
4. code-server's first open as text, mentioned only in the status list.
   **Fix the README**: the note moved into the install steps.
5. Times written three ways still: the pinned header "t = 0.000 s", the
   events "70.0 ms" against the clock's "70 ms", the track's aria value.
   **Fix**: all through the clock's formatter.
6. Cut words in the Export menu (by design), the plot menu at 130 % and
   360 px (lesser), and the "with panels" box a few pixels above its
   label. **Fix the box's alignment**; the rest as ruled.
7. The CSV's raw values. **As designed**.
8. The near-miss note, the run going on; `check_design` unnoted (two
   words swapped, not two edits). **As designed**: a note, not a stop;
   a swapped-words near miss added to the note's search if it is cheap.
9. `run` without `--out`. **As designed**.
10. The version. **The tag's step**.
11. The viewer README's user part dense and naming API paths and
    browser storage. **Accepted**: those are the viewer's documented
    features; the record's citations are gone.
12. `involve help run`'s progress-line words lack the Newton iterations
    it shows; two comboboxes both named "Playback speed". **Fix** both.

Then walk 4, the last if it holds nothing the owner would not accept.


### 2026-11-14 - M.6, fix round 3

The builder (Opus; brief `out/next/M.6/fix3-brief.md`) did every item
walk 3's rulings mark Fix, each its own commit with its test, then the
gate (`out/next/M.6/gate.sh`, `gate_b.sh`; round 2's logs moved to
`out/next/M.6/fix2-gate/`). Each finding:

1. **Fixed, the guard holding: refused by name** (3a102c9b). The guard
   was run first: 1,053 scenes under `reference/`, `tests/`,
   `examples/`, the crates, `ui/e2e`, `vscode` and the examples'
   repository (33 containers opened) hold 125 `tendons.joints[]` entries
   with a `mu` or `drag` key and no `parent`: 124 are mk2's driven drum
   (`mu` 0.08 with `radius`, a thrust bearing, and `drag`) and one a
   hinge, and each of those takes effect (a hinge's `mu` is its thrust
   bearing's; a hinge with a parent off a chain is refused already). The
   ruling's words ("mu (or drag) and no parent") read literally would
   have noted mk2's golden run for a friction that works, so the rule
   was cut to what the solver ignores, read from `involve_tendon`'s
   model: a **slide's** joint with `mu` > 0, no `parent`, no `drag` and
   friction on adds no friction row at all (with a `drag` the row is
   made and the `mu` read against the world; a `drag` alone always
   acts). No scene of the 1,053 holds such a joint, so it is refused:
   `tendons.joints[i](body).mu: expected a parent beside it: a slide's
   mu takes effect against the body it slides on, so give the joint its
   parent (with none, the mu is not used); found mu 0.3 on the slide
   "Block", with no parent`, by the scene's validation (`check`, `run`,
   `pack`, the viewer; exit 65, nothing written). `validate::RULES`, the
   format's `parent` and `mu` say it; `docs/scene-format.md` regenerated.
   Tests: `crates/scene/tests/validate.rs`
   `a_slides_mu_without_its_parent_is_refused` on the stranger's
   `mine/scene.json` (committed as `crates/scene/tests/fixtures/
   walk3_slide_mu.json`; its parent, a drag, mu 0, friction false and a
   hinge all pass), `design.rs`
   `a_slides_mu_without_its_parent_is_refused_by_check_and_run`.
   `scene_json` and `scene_mutate` fuzzed 120 s each: 370,233 and
   14,573 runs, clean. Friction against the world stays on the next
   goal's list.
2. **Fixed** (2e0cd4fb). The listing reads a scene alone (a folder's
   file or an `.iscene`'s) as opening it reads it, the reader and the
   input rules, and lists one it refuses with `error` "SceneError:
   <field>: expected ...; found ..." (no absolute path); the tree greys
   it with the reason on hover. A trajectory run's scene is read for its
   duration only, as before. The details cache (`index-rs.json`) is
   version 2, so an old cache is read afresh. The error page says "This
   scene cannot be shown" with a hint to correct the file for a scene of
   the listing (`info.ts`: `shownAs`, `errorTitle`, `errorHint`'s
   `what`); a mistyped address is still a run's. `ui/PROTOCOL.md` says
   it; every V item reads, so `every_v_response` holds the frozen
   listing. Tests: `crates/viewer/tests/listing.rs` (a folder's and an
   `.iscene`'s refused scene; opening answers 422 with the same words),
   vitest `m6walk3.test.ts` (2), e2e `m6.spec.ts` "walk 3, 2".
3. **Fixed** (10ab00bb). One track mark a time (`events.ts`,
   `markGroups`): its title names each of its events, its aria label the
   same on one line, a click choosing the next after the one shown
   (`nextOfMark`); a shared mark drawn wider. On the shipped faults run
   the marks hold [0 1] [2] [3 4] [5]. Tests: vitest (3), e2e "walk 3,
   3 and 5" (each of the 0 ms mark's two events in turn).
4. **Fixed** (6ddb072f). `vscode/README.md`'s "Build and install" says
   a file can first open as text in code-server and to open it again;
   the status list points there. Test: `readme.test.ts` (1).
5. **Fixed** (58b5f176). `main.ts`'s `fmtTime` writes through
   `playheadTime` (the clock's formatter, unpadded): the events' rows and
   line, the pinned heading and the track's aria value. Tests: vitest
   (5: 70 ms, 0 s, 1 s), e2e "walk 3, 3 and 5" (the rows 0, 0, 10, 50,
   50, 140 ms; clock and aria "10 ms"; "pinned frame 2, t = 10 ms").
6. **Fixed, the box** (01a00b9c): a check-row label inside a row is a
   centred flex box. e2e "walk 3, 6": the box's middle and its words'
   131.00 and 131.00 px at standard text, 167.88 and 167.88 px at 130 %.
   The cut words as ruled.
7. **As designed.**
8. **Added** (3e327025): `near_misses` also names a field whose words a
   key holds in another order (`check_design`, `Deflection-Mesh`), about
   fifteen lines. No top-level key of the scenes above is such a
   permutation. Test: `format.rs`'s near-miss test; `scene_json` fuzzed
   120 s after it, 313,894 runs, clean.
9. **As designed.**
10. **The tag's step.**
11. **Accepted.**
12. **Fixed** both. `involve help run` names the Newton iterations
    (a0b2d6d4; the line is `runctl::progress_line`, and
    `the_help_names_each_part_of_the_progress_line` holds the help's list
    to its parts). Settings' controls under "Controls open with" are
    named "<label> a run opens with" (90d74f3f, `settings.ts`
    `settingName`): the speed, and the cable width, mesh detail and
    edges, which collided with the View's too. Test: vitest (12).

**Found by the gate:** `cargo doc -D warnings` refused `near_misses`'
link to the private `same_words` (rc 101); the comment fixed in
167bcd71 and the doc step re-run alone there, rc 0. No other step
failed; no wall-clock failure.

**Tests changed:** `walk.spec.ts` (item 3, twice) and `walk5.spec.ts`
(item 5) found a track mark by an event's index (`nth(k)`), true while
marks and events were one to one; they find the mark holding event k
(`[data-events~=k]`), the assertions unchanged. None loosened. Added:
`validate.rs` 1, `design.rs` 1, `runctl.rs` 1, `listing.rs` 1, the
near-miss test's cases, vitest `m6walk3.test.ts` 9 and `readme.test.ts`
1, e2e `m6.spec.ts` 3.

**Measured:** the gate under load 12-22: part A 2,127 s (fmt, both
clippy runs clean; doc as above; the full tier 493 s, 343 tests, the
golden digests and the 150 frozen responses unchanged; the budgets
110 s; vitest 395 tests; the e2e suite 175 passed in 1,517 s, 172
before), part B 90 s (involve-examples built in 35 s, 111 passed and 1
skipped; the extension's unit tests, the .vsix, its e2e on relay.isim,
relay.iscene, mast.isim and a dark editor). The binary and app were
built at 6ddb072f; 167bcd71 changes a comment.

**Open:** friction against the world (the next goal's list); finding
6's cut words and finding 7's raw CSV values (as ruled); the earlier
rounds' open items (the step's WARN, the clock at 1000 px with the
column open, the 360 px plot line, walk 2's exact contact point and
code-server's race); finding 10 at the tag. Then walk 4.

### 2026-11-14 - ruling after fix round 3: walk 3's finding 1 narrowed to what the solver drops

The ruling said "a joint with `mu` (or `drag`) and no `parent`". The
builder's guard found 125 such joints in the reference scenes (mk2's
driven drum, 124 of them, and a hinge), each of which takes effect: a
hinge's `mu` is its thrust bearing, and `drag` acts against the world
whatever the parent. The tendon model drops only a slide joint with
`mu > 0`, no `parent` and no `drag` with friction on, and that is what
is refused by name (3a102c9b); no committed scene has one. The main
session accepts the narrowing as the ruling: the refusal covers exactly
the silent case, and the golden run keeps its bytes. A slide's `mu`
with a `drag` and no parent acts (the drag) and is not warned about.

### 2026-11-14 - M.6, walk 4: the fourth stranger's report and the rulings

A fourth stranger (Opus; `out/next/M.6/walk4-brief.md`, report
`out/next/M.6/walk4/report.md`) walked the whole program after fix
round 3 and tried walk 3's twelve: five gone, three changed, the rest
as ruled or the tag's. Verdict: "Yes, I would use it." Its own scene's
peaks with and without friction within 0.4 % of its hand figures.
Twelve findings, one above blemish; the rulings in the owner's place:

1. The slide-friction refusal is inconsistent: a slide's `mu` with no
   `parent` is refused, but with any `drag` (1e-9) the same joint is
   accepted and the `mu` applied in full against the world
   (`friction: ["Block|"]`), so the solver can do what the refusal says
   it cannot, and a maker whose rail is the world is told to invent a
   body. **Fix**: a slide's `mu` with no `parent` acts against the world
   whether or not the joint has a drag (the joint included in the model
   as it is with a drag), the refusal of fix round 3 removed, the docs
   saying the parent is the other material and where the reaction goes
   and that without one the world is both; the golden guard holds
   (no committed scene has the case; fix round 3's grep); a test on the
   stranger's scene reading the same peak with `parent: Anchor` and
   without (2.348 N). The next goal's "friction against the world" item
   is thereby done.
2. `involve view` says "opened in the browser (xdg-open)" when xdg-open
   hangs in a container. **Fix the words**: "asked xdg-open to open
   <address>", and the child not waited for.
3. The chosen event is not marked in the Events list (no highlight, no
   aria state). **Fix**: the row marked, `aria-current`.
4. The standard views look only along -X, -Y, -Z. **Accepted** (M.2's
   three; the opposite three to the next goal's list).
5. Small leaks: the section slider's aria value "2e-15" (**fix**: the
   clock-style formatting of the read-out), the section range lopsided
   by the model's extent (**accepted**), Export's "7 columns" against a
   CSV of 9 (**fix**: count every column), the README saying Enter
   toggles a checkbox (**fix**: Space).
6. Cut words in the menus. **As ruled** (Export by design, the plot menu
   lesser on the list).
7. The CSV's raw values. **As designed**.
8. code-server's first open as text, now in the install steps.
   **Accepted** (documented; the editor's race).
9. The near-miss note, the run going on. **As designed**.
10. `run` without `--out`. **As designed**.
11. The version. **The tag's step**.
12. The viewer README's user part naming the API and the files.
    **Accepted** (the viewer's documented features).

Then walk 5, expected to be the last.


### 2026-11-14 - M.6, fix round 4

The builder (Opus; brief `out/next/M.6/fix4-brief.md`) did every item
walk 4's rulings mark Fix, each its own commit with its test, then the
gate (`out/next/M.6/gate.sh`, `gate_b.sh`; round 3's logs moved to
`out/next/M.6/fix3-gate/`). Each finding:

1. **Fixed, the guard holding** (41f968a4). The tendon model no longer
   skips a slide's joint with no `parent` and no `drag`: it is included
   as it was with a drag, its `mu` (the joint's own; with no parent
   there is no second material for the table) acting against the world,
   the reaction going there. Fix round 3's refusal
   (`validate.rs` `slide_mu_parents`, its rule's words) is removed; the
   format's `parent` says "with none, the world is both" and `mu`
   "against its `parent`, or against the world with none";
   `docs/scene-format.md` regenerated. On the stranger's scene
   (`out/next/M.6/walk4/mine/noparent`, committed as
   `crates/scene/tests/fixtures/walk4_slide_mu.json` in place of walk 3's)
   every array of `tendon.npz` equals the run with `parent: "Anchor"`
   bit for bit, peak 2.348043 N; with `drag` 1e-9 2.348043 N; friction
   off 4.888 N. The guard: `the_golden_runs_are_the_golden_digests` and
   `every_v_response` pass unchanged (run alone before the commit, then
   in the full tier). `scene_json` and `scene_mutate` fuzzed 120 s each:
   328,874 and 14,109 runs, clean. Tests: `calibrations.rs`
   `a_slides_mu_with_no_parent_acts_against_the_world` (the same tension
   frames with and without the parent, the 2.348 N peak, the drag, the
   frictionless peak); fix round 3's `validate.rs` and `design.rs`
   refusal tests turned into the new behaviour's
   (`a_slides_mu_without_its_parent_is_taken`, `..._by_check_and_run`:
   exit 0, the summary's energy line the parented run's, slide
   0.00299224 J). The next goal's "friction against the world" is done.
2. **Fixed** (abe1c205; doc fix 741aad5a). `involve view` prints "asked
   xdg-open to open <address>" as soon as an opener starts and does not
   wait for it (it waited 5 s, then said "opened in the browser"). A
   thread reaps the child, so none is left a zombie; an opener that ends
   in failure says "involve view: xdg-open ended with exit status: 3;
   open <address>" on stderr. With no opener that starts, the address
   again with a note, as before. `involve help view` says it. A side
   effect: an opener that fails is no longer followed by `gio`, as only
   one that cannot start is. A hung opener still outlives `view`: it is
   not killed, since `xdg-open` may have become the user's browser. Test:
   `files.rs` `view_asks_the_opener_and_does_not_wait_for_it` (a
   stand-in `xdg-open` first on the PATH: one hangs, one exits 3).
3. **Fixed** (9145af26). The chosen event's row carries
   `aria-current="true"` and the selected rows' background while its
   line is under the track; a step away clears both
   (`events.ts` `currentRow`, `main.ts` `syncCurrentRow`). Tests: vitest
   `m6walk4.test.ts` (3), e2e `m6.spec.ts` "walk 4, 3" (a row chosen in
   the list; each of the 0 ms mark's two events from the track; none
   after End): the marked row rgb(4, 57, 94) against transparent.
4. **Accepted.**
5. **Fixed**, the three. The move slider's `aria-valuetext` is the
   offset's box's words with the unit (638a9379, `section.ts`
   `offsetValueText`): the e2e read value 2e-15 spoken "0.000 mm", Home
   "-16.56 mm", End "16.53 mm". Export's note counts the CSV's header
   (2abc6e3c, `export.ts` `tableHeader`, `tableSize`): relay's read-out
   "261 rows, 11 columns", the file 11 fields and 261 rows. The viewer
   README gives a checkbox Space, Enter leaving it as it is (e023fe8c).
   Tests: vitest `m6walk4.test.ts` (4), `readme.test.ts` (1); e2e "walk
   4, 5" (the downloaded CSV's header against the note; the slider at
   Home, End, a step and 0). The lopsided range is accepted.
6. **As ruled.**
7. **As designed.**
8. **Accepted.**
9. **As designed.**
10. **As designed.**
11. **The tag's step.**
12. **Accepted.**

**Found by the gate:** `cargo doc -D warnings` refused `view_cmd`'s doc
(a link to the private `open_browser`, and `<address>` read as an HTML
tag; rc 101); fixed in 741aad5a and the doc step re-run alone there,
rc 0. No other step failed; no wall-clock failure.

**Tests changed:** fix round 3's `a_slides_mu_without_its_parent_is_refused`
(`validate.rs`) and `..._refused_by_check_and_run` (`design.rs`) now
assert the joint is taken, as the ruling reverses the behaviour they
held; their fixture `walk3_slide_mu.json` is replaced by walk 4's
scene. None loosened. Added: `calibrations.rs` 1, `files.rs` 1, vitest
`m6walk4.test.ts` 7 and `readme.test.ts` 1, e2e `m6.spec.ts` 2.

**Measured:** the gate under load 12-25: part A 2,092 s (fmt, both
clippy runs clean; doc as above; the full tier 491 s, 347 tests, the
golden digests and the 150 frozen responses unchanged; the budgets
110 s; vitest 403 tests; the e2e suite 177 passed in 1,485 s), part B
91 s (involve-examples built in 34 s, 111 passed and 1 skipped; the
extension's unit tests, the .vsix, its e2e on relay.isim, relay.iscene,
mast.isim and a dark editor). The binary and app were built at
e023fe8c; 741aad5a changes a doc comment.

**Open:** finding 4 (the opposite three views, the next goal's list),
finding 5's lopsided range, finding 6's cut words and 7's raw CSV
values (as ruled); the earlier rounds' open items (the step's WARN, the
clock at 1000 px with the column open, the 360 px plot line, walk 2's
exact contact point and code-server's race); finding 11 at the tag.
Then walk 5.

### 2026-11-14 - M.6, walk 5: accepted; the batch's list for the next goal

A fifth stranger (Opus; `out/next/M.6/walk5-brief.md`, report
`out/next/M.6/walk5/report.md`) walked the whole program after fix
round 4 and tried walk 4's twelve: three gone (friction against the
world, the same run with or without a drag or a parent; the chosen
event's row; the label leaks), two changed, the rest as ruled or the
tag's. Verdict: "Yes, I would use it." Its own scene's friction force
exactly mu m g, its motion within 3 % of its hand figure. Nine findings,
one confusing (the capstan README's "B, only 6 % heavier": B's tail is
6 % lighter; reworded in the example's text, `involve-examples`
f8c7515, the README regenerated), eight blemishes. **The main session,
in the owner's place, accepts the report**: it holds nothing the owner
would not accept, and M.6's walk is done.

For the next goal, the blemishes left standing, each with its walk:
- the Export menu's words cut after its numbers (by design), the plot
  menu at 130 % text and 360 px (walks 1-5);
- the CSV's raw doubles and float32 residues (by design; walks 1-5);
- the standard views along -X, -Y, -Z only, no opposite three (walks
  4, 5);
- code-server 4.91 opening the file as text on the first double-click
  (documented; walks 2-5);
- the near-miss note for a misspelled top-level key, the run going on
  (walks 2-5);
- `run scene.json` needing `--out` for a loose scene, its message a
  fragment (walks 1-5);
- the viewer README's user part naming the API and the files (walks
  3-5);
- the plot menu's label without the parent ("Fore: angle", not "on
  Upper"; walk 5);
- the run's card at 130 % text over the triad; the Files count under
  the "more below" fade; a group's rows in two orders; `--dry-run`'s
  GB against the help's G; `view`'s shutdown line; a cord with no
  damping ringing from its start with no word of it (walk 5);
- the route_through_body event's contact point, which no run file
  holds (walks 1-5); the exact point needs a column;
- the energy balance's WARN, which needs the stops' dissipation
  recorded (fix round 1); the section range lopsided by the model's
  extent; the clock at 1000 px with the column open; the 360 px plot
  line; a fixed parent taking Kane's rows; the elbow at its singular
  poses; "found 17.0"; a world body's `com` from frame 0 (frozen
  responses); the ruler's points by keyboard (A-7).

### 2026-11-14 - v1.2 done: version 1.2.0, tag `involve-v1.2.0`

The version is 1.2.0 (`Cargo.toml`; the README's asset names and tag;
the CHANGELOG's heading dated today; the stamp comments). The fast
tier, vitest and the server's e2e run on the bump; the full gate ran
on fix round 4's code (741aad5a, 2,092 s), which the bump does not
change but by the version string the tests derive. The ladder's six
rows are passed and the status line says done. The tag
`involve-v1.2.0` is set on the commit that carries this entry; the
release built from it is the next entry.

### 2026-11-14 - the v1.2.0 release, built from the tag

`tools/release.sh involve-v1.2.0` run twice, into `out/v1.2/r1` and
`out/v1.2/r2` (scratch): the two `SHA256SUMS` are identical -

- x86-64 `7fbef2ecaf9b46c2a26f360cc6b930537984198063720bae3223d47c0832b306`
  (5,586,712 bytes; 1.1.0's was 5,303,592),
- arm64 `27438cd9bbd654cbb74fc6979d5609b1d9b1f427635537eeca8396db3e149dfb`
  (4,532,600),
- examples `eacfe7ed26c238df5ec2da87b6f5d1609fe398d526be06c0a57f370edd368b11`
  (54,028).

Built with rustup's pinned 1.93.1 through the static shells of
6bb63815 (the record "the release path on this machine"), 54 and 50 s.
`involve version` on the x86-64 asset: `involve 1.2.0`, commit
`23057d8df598` (the tag), `gpu: none (static build, no probe)`. The
asset through the golden test (`INVOLVE_GOLDEN_BIN`, `--features
reference`): `the_golden_runs_are_the_golden_digests ... ok` - every
run's numbers are 1.0.0's, through serial joints and the floor
acceptance. macOS and Windows remain CI's, unrun (no CI run yet), as
the owner ruled at the start. The tag is local and not pushed; the
goal's Done condition holds: M.1-M.6 passed with their record entries,
the closing walk-through accepted, `involve-v1.2.0` on the commit that
carries them.

