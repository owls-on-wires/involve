# Involve - GOAL: the viewer batch, v1.1

**Status: done 2026-11-13, tag `involve-v1.1.0`** (design record, "done"). Started 2026-11-11 by the owner ("GOAL.md. Use dynamic
workflows with Opus where appropriate. This can be tagged as involve
v1.1"). This document is the authority for Involve. v1 is done (tag
`involve-v1.0.0`; its GOAL.md, with every ruling and record, is in
history at 844b5b3) and its ground rules carry over as stated below.
This batch is the viewer's features, a set of example mechanisms to build
them against, and a polish pass; it ends as tag `involve-v1.1.0`.

## Why

v1 made Involve a program that does not crash. Its viewer is still the one
built to look at one design, a telescoping lightsaber blade, and three
things show it:

1. **The section cut assumes a blade.** One axis, taken from the first
   sliding body, through the middle of the model, with sliders ranged for
   something long and round. On any other mechanism it cuts in a place
   nobody chose.
2. **Opening another run is a drop-down.** A `<select>` with a text filter
   over a flat list. With a folder of sweeps, containers and scenes it
   does not show where anything is.
3. **Cords do not look like cords.** A cord is drawn as straight cylinders
   between the points `trajectory.npz` holds. Those points are, for a wrap,
   its two tangent points and a marker; for a drum, the take-off point
   alone (`crates/tendon/src/traj.rs`, module doc). So a cord round a
   pulley is two chords with a corner, joints between cylinders show as
   hard edges, and a drum shows a single point travelling round it: the
   cord wound on the drum is never drawn, so nothing is seen to wind or
   unwind.

And one thing behind all three: **there is nothing else to look at.** The
only real designs Involve has run are the lightsaber's (mk2, r4); the
shipped `examples/` are test-sized (a hang, a capstan, a drum, a stop).
A viewer tuned on one design fits one design. A handful of clean, varied
mechanisms shows what Involve can do and gives the UI work something to
be judged on.

## Boundary

**In this batch:**
- `involve-examples`: mechanisms generated with Python and CadQuery, each
  a scene and its run (N.0). Outside this folder, a project of its own.
- The shipped `examples/` shown properly: what the viewer gets wrong on
  them found and fixed (N.4).
- A general section tool (N.1).
- A file tree for runs, scenes and containers (N.2).
- Cords drawn as the solver models them: smooth tubes, arcs on wraps and
  rounded vias, the winding on a drum laid turn by turn and moving with it
  (N.3).

- A UI audit on the new examples, its findings fixed, and the features it
  shows to be necessary built (N.5, N.6).
- Polish: looks, motion, settings, the Involve title and version (N.7).

At the end of this batch the viewer is a polished experience: nothing in
it broken, awkward or missing that a user of a physics simulator would
expect to find.

**Not in this batch (named, not dropped), unless the audit shows one to
be necessary and the owner agrees:**
- Plots of `tendon.npz` (joint positions, drives, stop forces, energy),
  the design check's findings in the 3-D view, body picking and read-outs,
  events marked in the 3-D view.
- Live streaming of a run in progress.
- Capped (filled) section faces; a second section plane.
- Any change to the solver, the scene format, or the four output files.

## Ground rules

`GOAL.md`'s ground rules hold, all ten. In particular for this batch:

1. **No output byte moves.** The golden digests are unchanged by every
   rung. What a cord looks like is worked out by the viewer (server or
   app) from files a run already writes; nothing is added to
   `trajectory.npz` or `tendon.npz`.
2. **The protocol only grows.** A request that protocol 1 answers today
   gets the same bytes after each rung (the 150 frozen responses of
   `v_reference` hold). New data comes through a new parameter or a new
   endpoint, written into `ui/PROTOCOL.md` in the same commit.
3. **Nothing scene-specific, in the app as well as the binary.** After
   N.1, `grep -ri blade ui/src ui/index.html` finds nothing. No body,
   cable or design name in code, labels or comments that steer behaviour.
4. **Logic out of the DOM.** New geometry and tree logic goes in pure
   modules with vitest tests, as `playback.ts` and `tension.ts` are;
   `main.ts` only wires them.
5. **The e2e suite grows with each rung**, with at least one fixture that
   is not a lightsaber (below), and its screenshots are looked at by the
   verifier, not only its assertions.

**A general-mechanism fixture.** N.1 adds one small scene to the e2e
fixtures and reuses it in N.3: two slides on different axes, one hinge, a
cord over a wrap of more than half a turn and onto a drum of several
turns, a box-shaped (not round) part. Kilobytes, committed, run by the
suite itself. It may be an `.iscene` that `involve-examples` generated,
copied in with a note of where it came from; Involve's tests never reach
outside this folder for it.

## Ladder

| Rung | Delivers | Pass |
|---|---|---|
| **N.0** | `../involve-examples`: mechanisms in Python and CadQuery, each generated into an `.iscene` and run into an `.isim` (details below) | Each criterion of *N.0* below; one command builds every example; each passes its own asserted claim; each opens in the viewer **Passed 2026-11-11** (0e04ad4, 9d3c0e9 CLAUDE.md, this record): eight examples (tackle, winch, capstan, counterweight, arm, mast, carriage, faults), `python3 build.py` from a clean `out/` exit 0, no warning, 29 s (a second build 1.6 s: meshes and runs cached); pytest 76 passed, 1 skipped (the faults example's checks, held by `test_faults.py`); every example but faults 0 refuse / 0 warn under the enforced design check; runs 85-1761 frames, 0.2-1.0 s, `.isim` 0.07-0.90 MB; 24 screenshots, no console error, each run plays; the radius guard catches a 20 um groove; four findings for Involve (design record), the program unchanged |
| **N.1** | The section tool, general (details below) | Each criterion of *N.1* below; e2e on the fixture and on r4; the blade grep clean; golden and `v_reference` unchanged **Passed 2026-11-11** (662a1e2, this record): `ui/src/section.ts` pure, 22 vitest tests (a 10:1 part's range across its axis is its width); fixture `e2e/fixtures/relay.iscene` (involve-examples 2ee41a4); `e2e/section.spec.ts` 7 tests: all 11 references on the fixture cut where they say, the crank-carried plane stays on the crank at frames 0/130/260, the hinge-only variant offers no slide; r4's default plane 0 m from today's and 0.0000 % of pixels differ, the slider's ends at +-14.17 mm still cut the part; blade grep clean; vitest 49, e2e 43 passed; golden and the 150 `v_reference` responses unchanged (no Rust touched); gate 787 s |
| **N.2** | The file tree (details below) | Each criterion of *N.2* below; e2e over a root of nested folders, a container, a scene alone and an unreadable run; the VS Code extension's e2e still passes **Passed 2026-11-11** (5373912, this record): `ui/src/tree.ts` pure, 15 vitest tests (5,000 runs built in about 8 ms); `ui/src/filetree.ts` draws it; `e2e/tree.spec.ts` 6 tests over a root built from `examples/` (folders three deep, a loose run, a container run and scene, a scene alone, an unreadable run, an id needing escaping): each opens or shows its error, reload keeps the folders and the run, a run written in appears on refresh with the open run not reloaded, the whole tree by keys alone, Space plays outside it, one item or a 700 px window starts as a strip; vitest 64, e2e 49 passed; the VS Code extension's unit tests and e2e (`.isim` and `.iscene`) pass unchanged; no Rust touched, golden and the 150 `v_reference` responses unchanged; gate 789 s |
| **N.3** | Cords as rope (details below) | Each criterion of *N.3* below; the frame rate on the largest run within 10 % of today's (`out/e2e/e2e.json`); the first-chunk budget holds; golden and `v_reference` unchanged **Passed 2026-11-12** (a125e39, this record): the app lays each tendon cord (`ui/src/rope.ts`) from `/api/nodes?bends=1` and the new `/api/turns` (tendon.npz, bounded, refused by name, fuzzed); one tube a cord (`ui/src/tube.ts`), stored turns in their own colour, hover names the place; `e2e/rope.spec.ts` 13 tests: drawn length = solver's within 0.1 % every frame of the mk2 cycle (worst 0.0164 %), the relay fixture (0.0131 %) and six more runs; wrap and drum points on their circles; the drum's anchor and a turn on fixed in its frame to 2e-6 m; turns = wound / (2 pi xs) at 0 / half / full stroke; no turn over 4.03 deg on the fixture, a via's the trajectory's; corner, fillet and wrap close-ups against committed images; r4's frame rate not lower (old and new alternated), first chunk 0.043 s, load test 980 answers all 200, 450 MB; golden and the 150 `v_reference` responses unchanged; gate 990 s |

| **N.4** | The five shipped examples render properly, as scenes and as runs (details below) | Each criterion of *N.4* below; an e2e test opens all ten (five `.iscene`, five `.isim`) and holds each to what it should show **Passed 2026-11-11** (1e44e1f, this record): a tendon scene alone lists and draws its cords as laid (equal to a run's first frame to 1e-12 m); `/api/nodes` added; mesh-less bodies drawn from the scene (wraps, drums, knots, rings, markers sized to their mechanism); the no-load legend; `e2e/examples.spec.ts` 12 tests (the ten, the drum paying out, faults close up); vitest 27, e2e 36 passed; golden and the 150 `v_reference` responses unchanged (none moved); gate 707 s; faults still small at the home view (owner, item 12) |

| **N.5** | The UI audit: everything in the viewer exercised on the new examples; a report of bugs, usability and performance faults, and the necessary features that are missing (details below) | The report exists with its coverage table complete, every finding reproducible from what it records; the owner has ruled on each proposed feature **Passed 2026-11-12** (this record): 115 screenshots, ten scripts and their measurements in `out/next/audit/`; every row of the coverage table exercised but a real GPU, other browsers and desktop VS Code (none on this machine); 12 bugs (1 broken, 1 blocks a task), 20 usability findings (3 block a task), 7 performance findings (all on software WebGL, named), 5 features proposed, 1 struck by the checker and refiled; the checker reproduced 11 of 12 sampled claims, every broken and blocking finding among them, and added B-11, B-12, U-19; each proposal ruled in the record |
| **N.6** | The audit acted on: every bug, usability and performance finding fixed or deferred by the owner; every approved feature built | Each finding closed with its test or its ruling; a second, independent pass over the coverage table finds nothing of severity "broken" or "blocks a task" **Passed 2026-11-12** (part 1 c242e0a, part 2 753ca78, a9f8bdf; the second pass, this record): every B, U, P and F row closed by its test or ruling (the tables of parts 1 and 2); a fresh agent repeated the coverage table on the binary at 9f7392d (nine examples as runs and scenes, the shipped five, the reference runs, three unreadable files, an empty root, 480 runs; keyboard, pointer, emulated touch, 360-2560 px, zoom 50-200 %, the VS Code webview, address, reload, Back, cold links, 2 Mbit/s, the server stopped mid-stream): B-1, B-2, U-1, U-4, U-6 and 14 others retried by their own steps, all closed; 0 broken, 0 blocks a task, 4 lesser findings for N.7; every minimum-list line there or ruled; on SwiftShader mk2 plays at 22.3 fps (20.3 before) and orbits at 22.9, r4 orbits at 8.3 (5.0), the examples at 60; ten open cycles: GPU geometries 13 throughout, JS heap 4.4 to 5.0 MB |
| **N.7** | Polish: aesthetics and motion, settings (light and dark, font, the common parameters), the "Involve" title with the version at the top left (details below) | Each criterion of *N.7* below; the closing walk-through (below) passes **Passed 2026-11-13**: the closing walk-through accepted, its sixth walk empty after five fix rounds (record, "done"); before that, **passed 2026-11-12 but for the closing walk-through** (72dafc1, this record; the walk-through's round 1: its six must-fix items fixed, the rest fixed or left for the owner with reasons, record "the closing walk-through, round 1"): the title's version equal to `involve version`'s in a test; light and dark designed (`ui/src/theme.ts`), every e2e screenshot taken in both; loaded, slack and stored cords and the background measured at least 19.2 apart (CIEDE2000) as drawn in either theme, the legend's swatches at least 23.8; seventeen settings each seen to change, kept through a reload, reset one by one and all at once, and the app working with storage refused; axe-core: no serious or critical finding, both themes, 1400 and 360 px, settings open; Tab reaches every control; the camera's ease lands exactly on the view and delays no action, nothing animates under reduced motion; the VS Code webview in the editor's theme, light and dark; version 1.1.0; golden and the 150 `v_reference` responses unchanged; gate 1109 s |

Order: N.5-N.7 come last and in that order, after N.0-N.4: the audit
looks at the viewer as those rungs leave it, on the examples N.0 made.
N.4 is a repair and can go at any time, the sooner the better (see
its note on V.9). Of the rest: N.0 first, since the other three are judged on what it makes;
then N.1; then N.2 and N.3 in either order (they do not depend on each
other). N.0 need not be finished before N.1 starts: two or three examples
are enough to begin, and the rest can follow.

### N.0 - involve-examples

A new project at `/workspace/involve-examples`, beside `involve/`, not
inside it. It uses Involve as a stranger would: the released binary
(`INVOLVE_BIN`, default `../involve/target/release/involve`) and the
documented scene format (`involve/docs/scene-format.md`), nothing
internal. Involve does not refer to it.

**What an example is.** One Python module that holds the mechanism's
dimensions, draws its parts with CadQuery, and writes the scene from the
same numbers: the bodies and their joints, the meshes (STL, metres), the
cord routes with their vias, wraps and drums placed on the geometry they
run over, the drive and the loads. The workspace's rule applies in full:
*derive, never transcribe*. A pulley's wrap radius in the scene is the
groove radius the CAD cut, plus half the cord, by expression; a route
point is computed from the part it touches, never typed in.

**What building does.** One command generates every example: the STEP
and STL of its parts, the `.iscene` (`involve pack`), `involve check`
with the design check enforced, `involve run` into an `.isim`, and a
short `README.md` beside it saying what the mechanism is, what the run
shows and what to look at in the viewer. Generated files go under `out/`
and are git-ignored; the sources are small.

**Shape of the project.** After `template/`'s where it fits: a small
shared package (the scene writer, the CadQuery-to-STL step, the common
parts such as a grooved pulley, a drum, a bracket), one module per
example, `build.py`, `tests/`, a `README.md` with the gallery. Importing
an example runs no build.

**The examples.** Chosen to cover what Involve models (slides, hinges,
cords over vias, wraps and drums, friction, motors, stops) and to look
different from each other and from a blade. The starting list; the
builder checks each against the scene format first and records any that
needs something the format lacks rather than forcing it:

| Example | Shows |
|---|---|
| Block and tackle (2:1 and 4:1) | Mechanical advantage: the tension in each fall, the load's travel against the pull |
| Winch | A motor-driven drum of several turns lifting a mass on a slide: winding on and off, pitch, drum capacity |
| Capstan hold | Friction round a post: a small tail load holding a large one, and slipping when turns are taken off |
| Counterweight | A mass and a counterweight over a pulley, with stops at both ends of travel |
| Tendon arm | A two-hinge arm pulled by antagonist cords from drums at the base: hinges, wraps that change angle through the stroke |
| Telescoping mast | A three-section box-section cascade: the blade's mechanism on a part that is not round and not a blade |
| Cable-driven carriage | A carriage on a slide pulled both ways by one drum: pay-out and take-up at once, pretension |
| A mechanism with faults | One of the above built wrong on purpose (a cord through a part, a drum too short): the check's refusal, the run's events |

Pass:
- One command from a clean checkout builds every example with exit 0 and
  no warning; a second build with nothing changed is quick (meshes
  cached, as mk2's are).
- Each example passes the start checks and the enforced design check
  with no REFUSE and every WARN either cleared or acknowledged in the
  scene with its reason. The faults example is the exception, and its
  test asserts the refusal and the events it is there to show.
- **Each example asserts its own claim** from the run's output, with the
  derivation beside the tolerance: the tackle's fall tension is the load
  over the number of falls; the capstan holds up to exp(mu theta) and no
  further; the winch's lift is the wound length; the mast's sections
  extend in their ratio. An example with no number to check is a
  picture, not an example.
- A guard, not a comment, where the scene and the CAD could drift: a
  test that the scene's guide faces lie on the generated meshes (Involve's
  own start check does this; the build fails on it), and one that every
  radius in the scene equals the expression it came from.
- Each `.isim` opens in the viewer with no error, plays, and a
  screenshot at start, middle and end is written for the gallery.
- No example takes more than a minute to run or produces an `.isim` over
  a few tens of MB; the README gives each one's numbers.
- The workspace `CLAUDE.md` gets its entry for the project.

### N.1 - the section tool

What is wrong today is in `ui/src/viewer.ts` (`findBladeAxis`,
`updateClip`) and `ui/index.html`. Each item is one of the eight
assumptions found on 2026-11-11.

| Today | After N.1 |
|---|---|
| Labels say "blade axis" | The plane is named by what defines it: "normal to *X*", "containing *Drum*'s axis" |
| The axis is the first slide's | The user picks the reference: world X, Y or Z; any body that has an axis (slide, hinge, driven); or the current view direction, taken when chosen |
| No slide: the axis is "up" | The same list without body entries; the default is a world axis, and says so |
| The plane stays where the initial pose put it | A choice: fixed in the world, or carried by the reference body (it follows that body's pose each frame) |
| The plane goes through the bounding box's centre | For a body reference, through that body's own axis line; for a world or view reference, through the centre of what is visible |
| Both sliders span half the model's largest extent | The "move" range is the extent of the visible bodies along the plane's normal, over the stroke (the frames `extentFrames` already samples), so the whole slider cuts something; the read-out is in mm, with a number box for an exact offset |
| The turn's zero is world x crossed with the axis | For a body reference, zero is that body's own frame x, so a prismatic part is cut square to a face at 0 and 90 |
| The kept half is fixed | A flip control |
| Cords are never cut | Still the default; an option cuts them too |

Two modes stay, under general names: the plane **contains** the reference
axis (turn about it, move across it) or is **normal** to it (move along
it). When every sliding body of a scene shares one axis, the default
reference is that axis, so r4 and mk2 open as they do today.

Pass:
- The plane's maths (reference, mode, turn, offset, flip, carried or
  fixed, range) is one pure module with unit tests: a known box cut at a
  known offset gives the known plane; the range of a 10:1 part across its
  axis is its width, not its length.
- On the fixture: choosing each reference cuts where it says (checked by
  the bodies' clipped pixel area or a depth probe, not by eye alone); a
  plane carried by the hinged body stays on it through the run; the
  hinge-only variant offers no slide and defaults to a world axis.
- On r4: the default cut equals today's at offset 0 (screenshot within
  tolerance), and the "move" slider's full travel stays inside the part.
- The section's settings survive a change of frame and of mesh detail.

Also in N.1, because they are cheap and in the same files: the stale
references in `ui/PROTOCOL.md` (`server/frames.py`, `server/app.py`,
`involve/tendon.py`) and `ui/src/playback.ts` (`timeline.ts`) corrected.

Left as they are, deliberately: times shown in ms for a run under a
second, and speeds down to 1/10000. They were tuned on r4 but are not
wrong for other mechanisms.

### N.2 - the file tree

The run drop-down and its filter are replaced by a tree of what the server
serves.

- **Structure.** Roots at the top, then folders as they are on disk, then
  the leaves: a run (frames), a scene alone, a container (`.isim`,
  `.iscene`) shown as one item with its kind. A loose run's folder is one
  item, not a folder holding `trajectory.npz`. Folders that hold nothing
  openable are not shown.
- **Each leaf shows** its name, a kind mark (run / scene / container), and
  for a run its frame count and duration; an unreadable one is shown
  greyed with the server's reason on hover and opens the error page.
- **Behaviour.** Click opens; the open item is highlighted and its
  ancestors expanded, including when the page is opened from a
  `?run=ID` address; folders collapse and expand, and which are open is
  remembered per browser; a filter box narrows the tree to matches and
  their ancestors; arrow keys and Enter work in the tree without stealing
  the timeline's keys elsewhere; a refresh control re-reads the server's
  list without reloading the page, keeping the open run.
- **Placement.** A panel on the left that can be collapsed to a strip; the
  bodies and cables list keeps its place. With a single item (the VS Code
  editor, `involve view FILE`) the tree starts collapsed.
- **Server.** The tree is built in the app from `/api/runs` (its `roots`,
  `root` and `path` are enough). If the list needs to be re-walked for
  refresh, that is a parameter on `/api/runs`, bounded like every other
  request and reported in `/api/status`.

Pass:
- The tree builder is a pure module with unit tests: nested folders, two
  roots with the same folder name, a root that is one container, an id
  with characters that need escaping, 5,000 runs built in under 50 ms.
- e2e: a root with folders three deep, a container, a scene alone and an
  unreadable run; each opens or shows its error; reload restores the
  expanded folders and the open run; a run written into the root while
  the page is open appears after refresh.
- Keyboard: the whole tree is reachable and operable without a pointer;
  Space still plays when focus is not in the tree or a field.
- The VS Code extension's e2e passes unchanged.

### N.3 - cords as rope

Two faults, one cause apart: the tube's joints, and the points it is
drawn through.

**The shape.** The drawn centre line of a cord becomes what the solver
models, not the handful of points the trajectory keeps:

- on a **wrap**, the arc (a helix where the cord crosses the wrap) from
  the in-tangent to the out-tangent, on the wrap's circle at the body's
  pose, through the wrap angle the run recorded;
- on a **drum**, every wound turn: the helix of the drum's radius and
  pitch from its anchor to the take-off, fixed to the drum so it turns
  with it, growing and shrinking with the wound angle the run recorded;
- at a **via** whose scene gives an `edge` or `rim` radius, a fillet of
  that radius; a via without one stays a corner (that is what the model
  says);
- straight spans stay straight.

Everything needed is already written: the node geometry in the scene, the
body poses in the trajectory, each node's wrap angle (`theta`) and each
drum's `wound` in `tendon.npz`. The viewer reads them and lays the drawn
line; curves are sampled to a chord error small against the cord's
radius, with a cap on points per frame. A run without `tendon.npz` (or
not in tendon mode) is drawn from its trajectory points as today, with
the joints fixed.

**The tube.** One continuous tube per cord: no gaps or overlaps at
joints, smooth shading along and around it, round ends. The 1-pixel line
that keeps a thin cord visible from far away stays.

**Tension on the new points.** A straight span keeps its segment's
tension. Across a wrap the colour runs from the incoming to the outgoing
span's tension. The wound turns on a drum carry no tension in the model
(see *For the owner*).

**Hover.** The tooltip names the place in the route's own terms (the
span between two named nodes, "on wrap *N*", "wound on *Drum*, turn 3 of
7"), not a drawn-segment index.

**Protocol.** The drawn line is selected by a parameter; without it
`/api/frames` answers as today, byte for byte. IVF1 already lets each
record say its own point count, so the format itself need not change. If
the builder finds the app is the better place to lay the curves (the
server sending node geometry once and the angles per frame), that is
allowed under the same rule; the record says which and why.

Pass:
- **Geometry, as tests against the files:** every drawn point on a wrap
  lies on its circle within the chord tolerance; the drawn line's length
  for each cord equals the solver's own (`length` summed, plus `wound`)
  within 0.1 %, every frame of mk2's cycle and the fixture; the drawn
  line's end points are the trajectory's.
- **The drum turns with its cord:** a material point of the winding
  (the anchor, and one a turn from it) keeps its position in the drum's
  frame through the run to float precision; the number of turns drawn
  equals `wound` over the helix's length a turn; over mk2's cycle the
  winding is seen to pay out and take up (screenshots at 0, half and
  full stroke, and the turn count at each asserted).
- **No corners where the model has none:** on the fixture's wrap, the
  angle between consecutive drawn segments is under a stated bound; at a
  via with no radius it is the via's own angle.
- **Joints:** a rendered close-up of a wrap and of a via shows no gap and
  no faceting step at the joints (compared against a committed reference
  image within tolerance).
- **Cost:** the frame rate on the largest run within 10 % of today's;
  the first-chunk budget (`tests/budgets.toml`) holds; a run of the load
  test's size stays inside the server's bounds.
- Hover gives the named place on a span, a wrap and a drum.
- Golden digests and `v_reference` unchanged.

### N.4 - the shipped examples in the viewer

The owner's doubt, 2026-11-11: "I'm not sure the iscene files currently
in the example folder actually render properly in the UI." Checked the
same day with the 1.0.0 binary (32b62ff): each `examples/*.iscene` run
into its `.isim`, all ten opened in headless Chromium, screenshots at the
first, middle and last frame under `out/next/examples-check/`
(git-ignored). The doubt is right. All ten open with no error and a clean
console, the frames load and faults' six events are on the timeline; but
what is drawn is poor, in four ways:

| # | What is seen | Where | Cause, as far as it was read |
|---|---|---|---|
| 1 | **A scene alone shows no cords**: the picker says "0 cables", the list says "none", nothing is drawn but the bodies | all five `.iscene` | The examples are tendon scenes: their cords are under `tendons.cables`, the top-level `cables` is empty. The index counts the top-level list (`crates/viewer/src/index.rs`, `list_len(.., "cables")`), and the summary has no route to give for them. To confirm in the rung |
| 2 | **Bodies are dots.** A body with no mesh is a marker sphere 1 % of the scene's size. The drum example shows no drum: a dot and a line. The capstan's post is a dot with the cord making a pointed roof over it | `capstan`, `hang`, `drum` have no mesh at all; `faults` 3 of 11 bodies, `stop` 2 of 3 | The scenes name no meshes (they are the smoke tests' scenes, kept to kilobytes). The viewer has nothing to draw, although the scene says where each wrap and drum is and how big |
| 3 | **A legend of nonsense** when no cord carries load: ticks "1.00e-9 mN ... 0.00000100 mN", "slack: at most 1.00e-9 mN" | `stop` (its tether is slack throughout) | The scale's floor (`MIN_SCALE_N`) is shown as if it were a measurement |
| 4 | **Faults is unreadable**: eleven bodies, mostly dots, scattered over a wide floor, three of four cords "peak 0 N" | `faults` | Five separate small set-ups in one scene, drawn with 2's dots; whether more than 2 and 3 is wrong here is to be judged once they are fixed |

Deliver:
- **1 fixed in the server**: a scene alone lists its tendon cords and
  draws their routes as laid (and, after N.3, through their wraps and
  round their drums at the lay). This changes answers protocol 1 gives
  today for such scenes; it is a correction, the one exception to ground
  rule 2, and the record lists every frozen response that moves.
- **2, in the viewer**: a wrap or drum on a body with no mesh is drawn
  from the node's own geometry (its axis, radius, and for a drum its
  wound length), in a style that says "from the scene, not a part" - so
  a cord never bends round nothing. Other mesh-less bodies keep a marker,
  sized to be seen and scaled to the mechanism rather than the floor.
- **2, in the examples**: whether the shipped five should also carry
  meshes is the owner's (item 8 below); N.0's examples all do.
- **3**: a run with no loaded cord says so in the legend, with no scale.
- **4**: looked at again after the above, with before and after
  screenshots in the record, and the owner's judgment asked if it is
  still hard to read.
- Anything else found on the way is listed in the record, fixed if it
  is a fault of this kind, deferred with a reason if not.

Pass:
- An e2e test opens all ten and asserts, for each: no error; the cord
  count shown equals the scene's; for a scene alone, drawn cord segments
  > 0 wherever the scene has a cord; every wrap and drum node has
  something drawn at it; the legend's text for `stop`.
- Before and after screenshots of all ten in the record, looked at by
  the verifier against `examples/README.md`'s column "what a run shows":
  each sentence there is something a person can see.
- `crates/involve/tests/docs.rs` still holds each example to its smoke
  scene (or, if the examples change, is changed with them and says why).
- Golden digests unchanged; the `v_reference` responses unchanged except
  those the record lists under fault 1.

**A note on V.9.** v1's last open item is a stranger going "from download
to viewer" with these same five files. They will see what the
screenshots show. Whether faults 1-3 are fixed before 1.0.0's
run-through or after is the owner's (item 9).

### N.5 - the UI audit

One agent, with the built binary, a browser and `involve-examples`' runs
and scenes, and no brief but this section. It changes nothing in the
program; it writes `out/next/audit/REPORT.md` with its screenshots and
measurements beside it. A second agent, independent, checks the report.

**Coverage: everything it can reach.** The report opens with a table of
every control, panel, key, pointer gesture, address-bar parameter and
state of the app, each marked as exercised, and on which examples. At
least:

- every example as a scene alone and as a run, and the shipped five;
  an unreadable file; an empty root; a root of many runs;
- every control at its ends and in between, and in combination (a
  section while playing, a hidden body under a section, detail changed
  mid-playback, a scrub ahead of the loaded frames);
- the keyboard alone, start to finish; the pointer alone; touch if the
  browser can emulate it;
- window sizes from a narrow editor pane to a wide screen; browser zoom;
  the VS Code webview;
- reload and the back button at each state; a link opened cold;
- a slow connection (throttled), a cold mesh cache, the server stopped
  and restarted under an open page;
- what a new user does first: opening the page with no instructions and
  trying to see what the mechanism does.

**Four kinds of finding**, each with what was done, what was seen, what
was expected, a screenshot or a number, and a severity (broken / blocks
a task / slows a task / cosmetic):

1. **Bugs**: it does something wrong.
2. **Usability**: it works and is hard to find, read, reach or
   understand; a label that needs the source to interpret; a result with
   no feedback; something that cannot be undone.
3. **Performance**: measured, not felt - time to first picture, frame
   rate while playing and while orbiting, the cost of each control, memory
   over a long session, on the largest example and the smallest - against
   stated thresholds (60 frames a second or the machine's best, 100 ms to
   answer a control, no growth in memory over ten open-and-close cycles).
4. **Necessary missing features.** The bar is stated here because it is
   the part most easily overdone: **only what is missing, never what
   could be better.** A feature is proposed when a user of a physics
   simulator would expect it and cannot do a basic task without it; each
   proposal names the task that fails, how it was tried on which example,
   and the smallest thing that would make it possible. "X would be nicer
   as Y" is a usability finding or nothing. The auditor is told to expect
   a short list.

   To keep the bar honest the report measures the viewer against **the
   minimum a physics simulation's viewer is expected to give**, and says
   for each line whether it is there, partly there or absent: see the
   state of any part at any time (position, angle, speed); see any force
   the run computed (cord tension, drive, stop); plot a quantity against
   time and read a value off it; find when and where an event happened
   and go there; measure a distance or an angle; control the camera
   (orbit, pan, zoom, standard views, fit, perspective or orthographic);
   pick a part or a cord in the picture and learn what it is; know the
   units, the axes and the direction of gravity; play, pause, step, loop
   and change speed; compare the same thing at two times; take the
   picture or the numbers out (an image, a table). Lines that are absent
   are the candidates; the auditor may add a line, with its reason, and
   may argue one is not needed for this program.

The owner rules on each proposal: build in N.6, defer, or refuse. The
items this document listed as "not in this batch" come in only this way.

Pass:
- The coverage table has no row unexercised without a reason.
- The second agent reproduces a sample of at least ten findings,
  including every "broken", from the report alone, and tries for a
  quarter of the first agent's time to find what it missed; what it
  finds is added.
- Every performance figure names the machine, the renderer (software
  WebGL here: say so, and what that means for the numbers) and the
  example.
- Every feature proposal is in the form above; one that reads as an
  improvement is struck by the verifier.

### N.6 - the audit acted on

Every finding gets one of: fixed, with a test that would have caught it
(e2e or unit); deferred, by the owner, with the reason; not a fault, by
the owner. Every approved feature is built to its stated smallest form,
with its test and its line in `ui/README.md`. Ground rules 1-5 hold; a
feature that needs data the viewer does not read yet (plots need
`tendon.npz`) adds to the protocol and is bounded and fuzzed like the
rest.

Pass:
- The report's table of findings has a closing column filled for every
  row.
- A fresh agent repeats the coverage table on the result: no finding of
  severity "broken" or "blocks a task", and every line of the minimum
  list is "there" or carries the owner's ruling.
- The performance thresholds are met on the largest example, or the
  record says by how much not and why.

### N.7 - polish

Last, on a viewer that already works.

- **The title.** "Involve" at the top left with the version beside it
  (the server's, from `/api/status`, never a number typed into the app),
  the commit on hover. It is the app's home: clicking it does nothing
  surprising.
- **Light and dark.** Both designed, not one inverted: the 3-D
  background, grid, edges, the tension ramp and the slack colour are
  chosen for each so that loads read as well on white as on black. The
  default follows the system; the choice is remembered.
- **Settings**, one panel, remembered per browser, each with a reset:
  theme; font (the interface's and its size; a monospaced face for
  numbers); units and precision for lengths, forces and times; the
  defaults the controls open with (playback speed, cord width, mesh
  detail, edges); up axis and the grid; reduced motion. The auditor's
  report may add to this list; nothing goes in that no one would change.
- **Looks.** One spacing scale, one type scale, one set of control
  styles; panels aligned to each other; icons instead of glyph
  characters on the transport buttons; numbers in tabular figures that do
  not jitter as they change; text that never clips without a tooltip;
  focus rings visible in both themes; contrast at WCAG AA.
- **Motion, where it helps.** Panels and tree folders open and close
  with a short transition; the camera eases to a view (reset, fit,
  standard views) instead of jumping; hover and press states on every
  control; a loading state that shows progress rather than a blank. Never
  on the simulation itself: a frame is shown as computed. All of it off
  under reduced motion.
- **Words.** Every label, tooltip, empty state and error read through
  once for one voice and no jargon from the source.

Pass:
- The title's version equals `involve version`'s, in a test.
- Every screen of the e2e suite captured in both themes; the tension
  legend and a loaded, a slack and a stored cord told apart in each
  (colour difference measured, not judged).
- Each setting changes what it says, survives a reload, and resets; the
  app works with storage unavailable.
- An automated accessibility pass (axe or the like) with no serious
  finding; keyboard reach unchanged from N.2.
- No transition delays an action: the thresholds of N.5 still hold, and
  with reduced motion nothing animates.
- The VS Code webview shows the same, in the editor's theme by default.

### The closing walk-through

The batch ends as v1 does, with a stranger. A fresh agent with the
binary, `involve-examples` and no document but the README opens each
example, follows what its README says the run shows, and uses every
part of the viewer once. It reports anything broken, confusing, slow or
ugly. The batch is done when that report is empty of anything the owner
does not accept.

## For the owner

Defaults are stated; each is yours to overrule before its rung starts.

1. **The colour of cord wound on a drum.** The model keeps no tension for
   it. Default: a neutral "stored" colour of its own, in the legend,
   distinct from slack (it is not slack, it is not loaded). Alternative:
   the take-off span's tension along every turn.
2. **Where the tree goes.** Default: a collapsible panel at the left
   edge, the bodies list beside or below it. Alternative: one left panel
   with two tabs (Files / Parts).
3. **Whether the section's settings go in the address bar** with the run
   and frame, so a shared link opens the same cut. Default: not in this
   batch.
4. **Rung names.** `N.0`-`N.7`.
5. **Process.** Builder and verifier per rung as in v1, three attempts,
   the record kept at the end of this file.

Items 1-5 were ruled on 2026-11-11: the defaults stand (record below).
Open:

6. **The example list** (N.0's table): add, drop or reorder before the
   rung starts. Default: the eight as listed, the first three built
   first.
7. **Whether Involve ships any of them.** Default: no; `involve/examples/`
   stays the five small scenes, and `involve-examples` is its own
   project. A later decision can copy some across.
8. **Meshes for the shipped five** (N.4). Default: leave the scenes as
   the smoke tests' and make the viewer draw wraps and drums from the
   scene; a stranger's own first scene will have no meshes either.
   Alternative: also give the examples small meshes.
9. **N.4 before or after v1's run-through.** Ruled 2026-11-11: after;
   all of this list is queued behind the current build.
10. **The audit's proposals** (N.5): yours to rule on, one by one, when
    the report exists.
11. **The settings list and the two themes** (N.7): the list above is a
    proposal; say what is missing or unwanted.
12. **The faults example at the home view** (N.4, fault 4). After N.4
    every body of it is drawn (its post, its hole, its knots, its masses)
    and each set-up reads close up (`out/next/N.4/after/
    faults.isim_closeup_*.png`), but at the home view its five set-ups,
    each 0.1-0.4 m, sit over 2.5 m and are each a few dozen pixels
    across. Default: leave it; the example is the smoke test's scene, its
    run is a golden run, and its point is the six events on the timeline,
    which read. Alternatives: a smaller faults scene for `examples/`
    only (the smoke scene and its golden run kept), or a "fit to the
    selected body" view control (an N.5 candidate).

## Stop conditions

- **Done** when N.0-N.7 have passed, each with its record entry, the
  closing walk-through's report is accepted, and the version that carries
  them is tagged.
- **Stop and ask** if a rung needs a new output file or a change to an
  existing one; if a frozen viewer response would have to change; if an
  example can only be built by changing Involve (it is recorded and left
  out, or the owner decides); if
  drawing a cord faithfully needs a quantity no file holds (the record
  names it); if the frame-rate criterion cannot be met with the true
  shape.

## Risks

- **An example finds a bug in Involve.** Likely, and welcome: these are
  the first mechanisms not derived from the lightsaber. The fix is
  Involve's, under `GOAL.md`'s rules (no golden byte moves), with the
  example's scene reduced to a regression test there.
- **Examples that only look right.** A scene can run cleanly and still
  not be the mechanism its CAD shows. The asserted claim and the
  guides-on-mesh guard are what stand against that.
- **The audit grows the batch without end.** Its feature bar ("missing,
  not better"), the owner's ruling on each proposal and the smallest-form
  rule are what hold it. If the approved list is more than the rest of
  the batch put together, it is split and the remainder becomes the next
  goal.
- **Auditing through a software renderer.** Headless Chromium here draws
  with SwiftShader: frame rates are far below a real GPU's, and some
  faults (driver-specific, high-DPI, touch) cannot be seen at all. The
  report says what it could not cover; the owner's own look on a real
  machine is the check for those.
- **Polish judged by an agent.** "Looks nice" is not a test. The measured
  criteria (contrast, alignment, both themes captured) carry what can be
  measured; the rest is the owner's eye on the screenshots.
- **N.3 reads a second file per run.** `tendon.npz` is not read by the
  viewer today; its reader must be bounded and refused by name like the
  others, and fuzzed if it is a new parser path.
- **Turn counting on drums and wraps past a full turn.** The tangent
  points alone are ambiguous by whole turns; the recorded angles are what
  resolve it. The length criterion above is the check that catches a
  turn lost or gained.
- **Point counts.** A drum with many turns sampled finely is thousands of
  points a frame. The chord tolerance and the cap decide the cost; the
  record gives the numbers on mk2.
- **Reference images** for the joint criterion depend on the software
  renderer; the tolerance has to be loose enough to be stable and tight
  enough to mean something. If it cannot be both, the criterion becomes a
  geometric one on the tube's mesh and the record says so.
- **The tree and the VS Code webview** share one app; a layout that suits
  a browser window may crowd a narrow editor pane.

## Design record

(One dated entry per decision and per rung, as in `GOAL.md`.)

### 2026-11-11 - why this batch

The owner asked for the next batch to start from the section cut's
lightsaber assumptions, and added the file tree and the cord rendering:
"they look kind of blockish, like cylinders with hard corners, and on the
lightsaber spool I just see a fixed point on the spool that moves, but I
want to see the rope itself wrapping and unwrapping." The cause of the
second was read from the code the same day: the trajectory holds a drum's
take-off point only and a wrap's two tangent points and marker, so the
viewer has never had the wound cord to draw.

### 2026-11-11 - owner rulings on the draft

The defaults of *For the owner* 1-5 stand: wound cord in a neutral
"stored" colour; the tree in its own collapsible panel on the left; the
section's settings not in the address bar in this batch; rungs named N;
builder and verifier per rung. Nothing is started: this file is a list
being added to.

Added the same day: `involve-examples` (N.0), "outside of involve ... use
Python with CadQuery to generate some scenes and corresponding
simulations for different mechanisms, just to demonstrate Involve's
capabilities, and give us clean examples to tune the UI from." Placed
first because the other rungs are judged on what it produces.

### 2026-11-11 - N.4 added: the shipped examples checked in the viewer

The owner doubted that `examples/*.iscene` render properly and asked for
a note to investigate and fix. Checked at once rather than only noted
(the method and the four faults are in *N.4*): no errors, but a scene
alone shows no cords, mesh-less bodies are dots so the drum and capstan
examples show no drum and no post, the legend prints its floor when
nothing is loaded, and faults is unreadable. Causes read from the code
for 1 and 3, not yet proven by a fix. Nothing was changed in the program.

### 2026-11-11 - N.5-N.7 added: the audit, its fixes, polish

The owner: nothing is to be done yet, "all work is being queued for
after the current build"; N.4 therefore waits with the rest (item 9).
At the end of the goal, a UI audit on the new examples, the agent to
"cover everything in the UI that it can, looking for bugs, usability and
performance issues, proposing some necessary missing features (it should
only propose things it believes are missing, not straight
improvements). It should have the minimum for what users would expect
out of a physics sim. Last, simple aesthetics (everything looks nice, ui
animations where appropriate), settings (light/dark mode, font, common
params), and adding an "Involve" title to the top left, with a version
number. At the end of the goal, the experience should be polished."

Written as three rungs so that finding, fixing and finishing are judged
apart: N.5 reports and changes nothing, the owner rules on its
proposals, N.6 builds, N.7 polishes what then works. The "minimum
expected of a physics sim" is spelled out in N.5 as a list the auditor
measures against, so that a proposal is an absent line of that list and
not a preference. The plots, picking and read-outs first listed as "not
in this batch" can come in through that door and no other.

### 2026-11-11 - started; how the owner's decisions are taken

The owner set this document as the goal and asked for it to be run
without pausing, tagged v1.1 at the end. So:

- The open items of *For the owner* take their stated defaults: the
  eight examples as listed (6), none shipped inside Involve (7), the
  shipped five keep their mesh-less scenes and the viewer draws wraps and
  drums from the scene (8), the settings list as proposed (11).
- **The audit's proposals (item 10) are ruled on by the main session**
  in the owner's place, by the bar N.5 states (missing, not better; the
  smallest form), each ruling written here with its reason so the owner
  can overrule any of them afterwards. Deferred proposals are listed for
  the next goal, not dropped.
- "Stop and ask" conditions still stop a rung; the main session decides
  what it can under this document and records it, and takes to the owner
  only what would change a file format or the physics.
- The version: `1.1.0` in `Cargo.toml` and the app when N.7 passes; the
  tag `involve-v1.1.0` after the closing walk-through. The golden digests
  keep their writer stamp through the test hook, as at 1.0.0.
- The record of v1's process holds: builder and verifier per rung, three
  attempts, scratch under `out/next/<rung>/`.

### 2026-11-11 - N.0 passed: involve-examples; four findings for Involve

`/workspace/involve-examples` (0e04ad4): eight mechanisms in Python and
CadQuery, each built into an `.iscene`, checked with the design check
enforced, run into an `.isim`, pictured in the viewer at start, middle
and end, and holding its claim in `tests/` with the tolerance's
derivation beside it. The table's list stands, with one reduction (3
below). Numbers: clean build 29 s, warm 1.6 s; pytest 76 passed, 1
skipped; runs 0.2-1.0 s, `.isim` 0.07-0.90 MB; 0 refuse and 0 warn on
the seven sound examples. Nothing under `involve/` changed but this
record, so the Involve gate was not rerun and no golden byte moved.

What building them found in Involve, for a later rung or the owner (none
changes a file format; the first two are documentation, fixed only in
the examples' own writer so far):

1. **A drum's `wound` is an angle, documented as a length.**
   `docs/scene-format.md` (from `crates/scene/src/format.rs`; the WOUND
   limit in `validate.rs`, `tendons.rs`'s field doc) says "number (m) ...
   the length wound on at t = 0"; the solver (`crates/geom/src/route.rs`)
   takes it as the angle in rad from the anchor to the take-off at the
   lay. Shown: `wound` 12.566 on a 6 mm winding gives `tendon.npz`
   `wound` 0.0754 m. The fix is the text, the limit's unit and its
   reason (which speaks of "81 m of turns"); error messages that quote
   the limit change with it, which is why it is not done inside N.0.
2. **`com` and `inertia` left out.** The page says a left-out `com` is
   the mesh's and a left-out `inertia` comes from the mesh and the mass;
   the tendon mode (`crates/tendon/src/model.rs`, as involve-py's) takes
   the origin and zero, so a driven drum with no `inertia` passes
   `involve check` and is refused by `involve run` (65, "moves on its
   joint with no mass (or inertia about the axis)"). Changing the
   behaviour would move golden bytes; the page should say what the
   tendon mode does, and `check` could refuse what `run` will. The
   examples write both from the CAD on every moving body.
3. **No serial joints in the tendon mode.** Each joint is to the world
   (tier 1), so N.0's two-hinge arm cannot be written; the tendon arm is
   one link on one hinge with antagonist cords, recorded in its module.
4. **A step that does not converge.** The counterweight with its push
   at 0.7 s stops: "the step does not converge at h = 3.91e-07 s",
   t = 0.751745 s, the car landing a second time on its buffer on a
   slack cord as the push ramps up. It runs with the push at 0.6, 0.65,
   0.8, 1.0, 1.2 s and with the step at 5e-5 s. The scenes are under
   `out/next/N.0/cw/` (not committed); the example pushes at 1.3 s and
   says why.

Choices made on the way: each example faces the viewer's default camera
(it looks from -y; the mast is drawn in its own frame and turned 90
degrees about z, parts and scene alike); the faults example is the winch
with a short drum, a brace and an under-rated cord, so that the
design check's refusal and the run's events are things a maker would
do; runs are cached on the packed scene's bytes and the binary's (a run
is deterministic; a rerun differs only in `summary.md`'s wall time), so
the screenshots, keyed on the `.isim`, are not retaken.

### 2026-11-11 - N.4 passed: the shipped examples drawn properly

Built (1e44e1f): the four faults of *N.4*, each fixed where it lived.

1. **A scene alone shows no cords: fixed in the server.** Confirmed as
   read: a tendon scene keeps its cords in `tendons.cables`, and both the
   summary of a scene alone and its `/api/runs` entry read the top-level
   `cables`, empty in such a scene. Now a scene whose `solver.mode` is
   "tendon" lists `tendons.cables` in order, each with its diameter and
   break load, and its `route` is the polyline a run of it holds at its
   first frame, from the tendon mode's own model and route geometry at
   the coordinates a run starts from (`crates/viewer/src/lay.rs`; the
   viewer crate now depends on `involve-tendon`, already in the binary).
   A scene the model refuses (a moving body with no mass: finding 2 of
   N.0 shows `check` passes such a scene) is sketched through its
   nodes' points rather than refused. `crates/viewer/tests/
   tendon_scenes.rs` holds the five shipped scenes and the five T1 smoke
   scenes alone to their runs' first frames, to 1e-12 m. **Frozen
   responses moved: none.** The 150 responses of `v_reference` are of
   five runs (capstan, cascade, faults, mk2_cycle, r4), no scene alone
   among them; a run's cords are its trajectory meta's and their `route`
   stays null. What changed in protocol 1's answers is a tendon scene
   alone's `/api/run` (its `cables`) and its `/api/runs` entry (its
   `cables` count), as *N.4* allowed; written into `ui/PROTOCOL.md`.
2. **Bodies are dots: fixed in the viewer**, by owner's default 8 (the
   shipped scenes keep no meshes). A new endpoint, `/api/nodes`, gives
   each tendon cord's nodes in their bodies' frames (the scene's fields,
   a wrap's or drum's basis as the solver takes it, a drum's take-off
   angle at the lay); `ui/src/glyphs.ts` (pure, 8 vitest tests) plans
   what a mesh-less body is drawn as: a wrap or drum as a see-through
   cylinder (opacity 0.28) with a dashed outline at the node's radius
   less half the cord - a drum spanning its winding at the lay, padded
   two cord diameters, widened to the take-offs the run's frames show,
   its anchor's line solid so it is seen to turn - a cord's end as a
   knot, a hole as a ring round its normal, a moving body as a marker at
   its centre of mass, a fixed body with nodes by its nodes alone (the
   dots at the origin of faults' Top, Post, Plate and Anchor were in the
   wrong place: their cords end metres away). Sizes: a marker 4 % of its
   mechanism's scale, the diagonal of the box round the nodes and moving
   bodies of the bodies its cords join (capstan 0.2 m, hang 0.4 m, a
   faults set-up 0.1-0.4 m), not 1 % of the whole scene's. The framing
   (refit) now holds these glyphs and, for a scene alone, its cords as
   laid; it held only meshes before, so a scene alone with one small
   mesh (stop) was fitted to that mesh and lost its tether.
3. **The legend's nonsense: fixed.** A run whose peak tension is at or
   under the scale's floor (`MIN_SCALE_N`, 1e-9 N) shows "No cord
   carries load in this run: every cord is slack throughout." with the
   slack swatch and no bar or ticks (`hasLoad` in `tension.ts`).
4. **Faults, looked at again.** Before: four grey dots at the origin
   (the fixed bodies), dots 25 mm across on a 2.5 m floor. After: each
   set-up drawn (the post's wrap, the plate's hole, every knot and
   mass), legible close up; at the home view still five small groups,
   each a few dozen pixels. The owner's judgment is asked (*For the
   owner*, item 12) rather than the example changed: its scene is the
   smoke test's and its run a golden run.

Also found and fixed: `window.__involve.state().complete` stayed false
for a scene alone (nothing to load), which hung N.0's gallery script;
it is true once a scene alone is open. Found and left: a wrap is still
drawn through its two tangent points and marker, so the cord makes
chords across the drawn wrap (the capstan's "roof" now sits inside the
post's circle), and a drum's wound turns are not drawn - both N.3's; a
tendon event's cable part stays in `where` (`/api/events` matches the
particle cables only, "ported as it is") - changing it would move
faults' frozen events response; the cord on a home-view screenshot of
`hang` is a dim 1-pixel line (the true-diameter tube is sub-pixel), as
before - N.5's to judge.

The e2e test (`ui/e2e/examples.spec.ts`, 12 tests, 25 s): each of the
ten opens with no error and a clean console; the cords listed, the
info panel's count and the picker's are the scene's (`involve unpack`'s
scene.json, not the server); a scene alone draws segments for every
cord; every wrap and drum node has its body's mesh or the glyph drawn
from it, at the node's radius less half the cord, with lit pixels at
the node on screen; stop's legend says no cord carries load and prints
no `e-9`. The runs are made by the suite with the binary. Two more: the
drum's take-off moves 2.4 mm along its axis over the run (two turns at
pitch 1.2 mm) and stays inside the drawn drum, pictured close up at the
start, middle and end; faults' five set-ups pictured close up.

**Screenshots**, before (the 1.0.0 viewer, binary at e32d0a1) and after,
1400 x 900, the same script (`out/next/N.4/shots.mjs`): each scene
alone at its lay and each run at its first, middle and last frame,
`out/next/N.4/before/` and `out/next/N.4/after/` (`<name>.iscene_f0.png`,
`<name>.isim_f<i>.png`), the close-ups in `after/` beside them. Against
`examples/README.md`'s "what a run shows": capstan - the post is drawn
and the cord's two sides carry different colours (2.54 N against about
1 N on the scale; the hover names each), but the heavier mass sinks
1.5 mm over the run (`tendon.npz` q), which the home view does not
show - zoomed in it does; hang - the mass
hangs on a loaded cord (its stretch, under a millimetre, is not seen at
this scale); drum - the drum is drawn and, close up, the take-off moves
along it as it pays out; stop - the slide rests on the stop, the slack
tether drawn in the slack colour and the legend saying so; faults - six
events on the timeline, each set-up drawn (close up). Each sentence is
something a person can see, with the zoom where the motion is small
(capstan's sinking and hang's stretch are under 2 mm in 0.2-0.4 m).

Numbers: the gate 707 s (fmt, clippy both feature sets, doc, the fast
tier, the full tier 61 test binaries 283 passed 0 failed with the golden
digests and `every_v_response`, the app, the release build, vitest 27,
e2e 36 passed in 3.8 min); frame rate on r4 unchanged in kind (5.9 /
7.4 / 7.5 frames a second at the three detail levels, SwiftShader);
`api` and `scene_mutate` fuzzed 90 s each with `/api/nodes` and the lay
added, no crash (362,278 and 6,671 runs).

### 2026-11-11 - N.1 passed: the section tool, general

Built (662a1e2): the blade clip replaced by a section tool that knows
nothing of any scene.

- **The fixture.** `involve-examples` gained `relay` (2ee41a4): a fixed
  frame; Lift, a box sliding along z; Shuttle, a box sliding along x; a
  weighted bell crank hinged about -y; a driven drum of three turns at
  the lay (4.33 at the end); the hoist wraps the head sheave 193.9 deg.
  261 frames, 0 events, 0 refuse / 0 warn, run 0.25 s, scene 75 kB with
  its meshes. Copied to `ui/e2e/fixtures/relay.iscene` with its origin
  and sha256 beside it; the suite runs it with the binary under test.
- **The model** (`ui/src/section.ts`, pure, 22 vitest tests). References:
  world X/Y/Z, every body with an axis (slide, hinge, driven), and the
  view direction taken when chosen. Modes: plane containing the axis,
  plane normal to it. Default: the slides' axis when every slide shares
  one line direction (r4, mk2), else world Z, the reason printed under
  the list ("world Z (up), as its slides do not share one axis", "... as
  the scene has no sliding body", "B's axis, shared by all 3 sliding
  bodies"). A body's plane goes through its own axis line; a world or
  view plane through the centre of the visible bodies. Turn's zero is the
  body frame's x (its y when x lies along the axis); for world or view,
  world x (world y when the axis is near x). The move range is the
  extent of the visible bodies along the normal over the whole run
  (sampled at most 4000 vertices a body over the stroke's frames), inset
  2 % so the ends still cut; read out in mm with a number box. Flip,
  carried by the body (only offered when the reference is a body), and
  cut cords (off by default: cords stay whole, as before).
- **r4 and the old blade.** The default on r4 is "plane containing B's
  axis" at move 0: its plane equals the 1.0.0 viewer's lengthwise cut
  ([0, -2.2e-16, 1, 0] both), and a screenshot of the 3-D region against
  the old binary's differs in 0 pixels (`out/next/N.1/before/`,
  `after/`). The slider's ends, +-14.17 mm, leave 221 and 2467 pixels of
  the part (102 and 2592 taken away). mk2 shares r4's coaxial slides and
  takes the same default; it is covered by the unit test of the rule,
  not by an e2e run (no mk2 run in the e2e set).

The e2e test (`ui/e2e/section.spec.ts`, 7 tests, about 1.9 min): each of
the 11 references on the fixture, looked at edge-on, removes the pixels
on its far side and the plane equals the one computed from the unpacked
scene; a plane carried by the crank stays on it at frames 0, 130 and
260 (to 1e-7 m: poses are float32); a variant with the slides made fixed
offers no slide and defaults to world Z saying so; both ends of the move
slider cut something and a typed -4.25 mm lands; the settings survive a
change of frame and of mesh detail; cords are cut only when asked; r4's
default is today's cut. Screenshots in `out/e2e/section/`.

Decisions: the view direction is captured when chosen, not followed
(a plane that turns with the camera cuts nothing steadily); the range
covers the whole run, not the current frame, so the slider does not
rescale while playing; cords whole by default since a cut cord reads as
a broken one.

Findings, not fixed (later rungs):

1. **`route_through_body` false positive.** `MeshQuery::inside`
   (`crates/geom/src/mesh.rs`) casts its parity ray only the box's
   diagonal plus 1 mm, while its doc says twice the diagonal plus a
   metre; from a point outside the box but beyond that reach the ray can
   end inside the mesh, odd parity, "inside". Seen building relay: drag
   through Drum, depth inf, at 0.66 s, with the span 20 mm clear. relay
   writes its drag cord shuttle - foot - lift to step round it. A
   checker fix moves no golden byte but may move frozen check output:
   for N.5/N.6.
2. **Event time tolerance.** `ui/src/playback.ts` assumes events.csv
   prints 6 significant digits; `crates/output/src/events.rs` writes
   time as `%.6f` (6 decimals), so the tolerance may be too tight for
   small times. For N.5's audit.

Numbers: the gate 787 s (fmt, clippy both feature sets, doc, the fast
tier, the full tier 61 test binaries 283 passed 0 failed with the golden
digests and `every_v_response`, the app, the release build, vitest 49
in 5 files, e2e 43 passed in 5.7 min).

### 2026-11-11 - N.2 passed: the file tree

Built (5373912): the run drop-down and its filter replaced by a file
panel at the left edge, the owner's default 2 (its own collapsible
panel, the bodies and cables list beside it, after the strip when it is
shut).

- **The model** (`ui/src/tree.ts`, pure, 15 vitest tests). Built in
  the app from `/api/runs` alone: `roots`, each entry's id (its root
  number) and `path`. Roots at the top, named by their folder, with as
  many parent folders as tell two of one name apart (`one/runs`,
  `two/runs`; the full path as the title); folders as on disk, only
  those on the way to an item; items: a loose run is its folder (the
  path ends in `trajectory.npz`), a folder whose scene is `scene.json`
  likewise, any other scene file by its stem, a container by its stem
  with its extension as the kind mark (`run`, `scene`, `isim`,
  `iscene`). A root that is one container is that one item. A folder
  may be an item and hold more (a sweep that is itself a run): a click
  on its name opens it, its arrow opens the folder. Sorted folders
  first, numbers in names as numbers (case2 before case10). The filter
  keeps the items whose path or id holds every word and their folders.
  Keys follow the WAI-ARIA tree: Up, Down, Home, End, Right opens or
  steps in, Left shuts or steps out, Enter or Space opens. Folder keys
  are the root's path and the path under it, not the root's number, so
  what is remembered open survives a server started with the roots in
  another order. 5,000 runs (three shapes, two roots) build in 7.7-8.4
  ms, against the criterion's 50.
- **The panel** (`ui/src/filetree.ts`): flat rows with `aria-level`,
  one with `tabindex` 0 (a roving focus: Tab enters the tree once and
  leaves it), names as text, never markup. The tree's keys stop in it
  (`stopPropagation`), and `main.ts`'s timeline handler also ignores a
  key whose target is in the tree or the filter; elsewhere Space plays
  and the arrows step, as before. Remembered in `localStorage` (refusal
  tolerated): folders opened or shut against the default (roots open,
  folders shut), at most 2,000; whether the panel was collapsed. It
  starts as a strip for a single item (the VS Code editor, `involve
  view FILE`) or a window under 900 px (`NARROW_PX`: open, it and the
  bodies list take 600 px). Opening a run, also from a `?run=` address,
  opens its folders and remembers them open; "refresh" asks
  `/api/runs` again and redraws the tree around the open run without
  loading it again (the e2e test checks that no `/api/run`, frames or
  mesh request follows). Enter or Space on the run already shown does
  nothing; on one showing its error page it retries.
- **The server: unchanged.** `/api/runs` already walks the roots for
  every request (`index.rs`, `listing`, which calls `scan`; the details
  come from its cache while a file is unchanged), so no parameter was
  needed; `ui/PROTOCOL.md` now says so, and how the tree reads the
  answer. No Rust was touched; golden and `v_reference` unchanged
  (the full tier ran).
- **Also fixed, seen in this rung's screenshots:** a run that fails to
  open left the previous run's bodies, cords and legend beside its error
  page; they are emptied now (`clearPanels`).

The e2e test (`ui/e2e/tree.spec.ts`, 6 tests, about 6 s): a root the
suite builds from `examples/` with the binary - `deep/er/still/hang/`
(a loose run, unpacked from an `.isim`), `deep/er/drum.isim`,
`deep/stop.iscene`, `scenes/capstan/` (a scene alone),
`broken/` (trajectory.npz not a zip), and `odd & #1 %20 'q'/` (a loose
run whose id needs escaping). Each opens from a click, the open one
alone marked and in the address; the unreadable one is greyed (opacity
under 1), its title holds the listing's `error`, and it opens onto the
error page (422) with Chromium's one line for the refused fetch as the
only console error. From a `?run=` address its folders are open; a
folder opened by hand is open after a reload, and the run's own folders
are opened again even when shut by hand; the odd id survives the
address and a reload. A run written into the root appears after
refresh, the open run on the same frame (7), not reloaded; the filter
narrows to it and its folders ("1 of 7 match"), Escape clears it. From
the keyboard: Tab reaches the tree, the focus on the open item; Home,
then Right and Down alone reach every row and open every folder, with
the timeline's frame and play state untouched; Enter opens an item;
Left steps out and shuts, Right opens; Space in the tree shuts a folder
and plays nothing; typed in the filter, a space is a character; with
the focus out, Right steps a frame and Space plays and pauses. A server
whose root is one container starts with the panel a strip (38 px, the
bodies list after it at 58 px), its one item selected; a 700 px window
starts as a strip too. `examples.spec.ts`'s check of the picker's cable
count now reads the tree's open item's hover text. Screenshots in
`out/e2e/tree/`, looked at: the tree reads as a file manager's, marks
and frame counts aligned on the right, the unreadable row grey, the
strip legible. The VS Code extension (unchanged): its unit tests 3
passed, 2 skipped (as before: they need `INVOLVE_BIN`, `INVOLVE_ISIM`),
and its e2e opens `relay.isim` and `relay.iscene` from code-server's
explorer to a drawn run in 6.3 s and 6.0 s with the panel a strip
(`out/next/N.2/vscode-relay-*.png`); it prints three 404 console lines
from the editor's page and its frames, which it does not fail on; they
are taken to be the editor's, not checked against the 1.0.0 app here
(the app's own suite asserts a clean console on the same requests).

Open, for N.5 and N.7: at 700 px with the panel opened by hand, the
bodies list and the controls overlap (the narrow layout predates N.2,
N.1 finding 4); the tree has no resize handle (280 px; long names are
cut with an ellipsis, the whole on hover).

Numbers: the gate 789 s (fmt, clippy both feature sets, the fast tier,
the full tier with the golden digests and `every_v_response` all ok,
the app, the release build, vitest 64 in 6 files, e2e 49 passed in 5.8
min); frame rate on r4 unchanged (5.9 / 7.4 / 7.5 frames a second at
the three detail levels, SwiftShader).

### 2026-11-12 - N.3 passed: cords as rope

Built (a125e39): a tendon cord is drawn as the solver models it, as
one continuous tube.

- **Where the curves are laid: the app** (the record's choice the
  rung allows). The server sends each cord's nodes once
  (`/api/nodes?bends=1`: N.4's answer plus each via's `bend_radius`)
  and, beside each chunk of frames, the run's turns (`/api/turns`: each
  wrap's `theta` and each drum's `wound` a frame, the float64 columns
  of `tendon.npz`); `ui/src/rope.ts` (pure) lays the line from them and
  the frame's poses and points. Why the app: the tooltip's places (a
  span between two named nodes, a wrap, a drum's turn) and the stored
  turns' own colour need the route's structure where the line is
  drawn; laid on the server they would need a second per-point record
  of what each point is. `/api/frames` and IVF1 are unchanged, byte
  for byte. `tendon.npz` is a new parser path (`crates/viewer/src/
  turns.rs`): its version, its node and drum columns checked against
  the scene's cords (else 422 naming the file), its arrays bounded by
  the view budget, a container's member by the container budget, the
  answer capped at 2^20 values, cached like the views; 404 for a scene
  alone or a run without it (a particle run: drawn through its points).
  Fuzzed: `npz` reads arbitrary bytes as a tendon.npz against the
  faults smoke scene, `api` asks `/api/turns` and `bends`,
  `scene_mutate` lays mutated scenes with bend radii (90 s each:
  99,157 / 316,045 / 9,476 runs, no crash).
- **The line** (`rope.ts`). A wrap: the helix of its radius from the
  in-tangent to the out-tangent at the body's pose, its whole turns
  picked by the run's theta (the capstan angle; a scene alone takes the
  lay's). A drum: the helix of its radius and pitch from the anchor to
  the take-off, its turn the one nearest `wound` / xs (xs = hypot(r,
  pitch / 2 pi)), laid in whole fractions of a turn from the anchor so
  that a material point is the same vertex in the drum's frame at every
  frame; a take-off within the chord tolerance past a whole step takes
  that step's vertex (a sliver chord between the helix and the
  trajectory's float32 point pointed anywhere: a 16 deg kink on the
  winch at one whole turn), and a drum wound less than the tolerance
  draws nothing. A via with a bend radius (an edge or rim guide, the
  design check's `via_radius`): an arc of it tangent to both spans,
  shrunk to fit half the shorter span; without one, a corner. The
  trajectory's own points are vertices of the line (the tangent points,
  a via, an end, a take-off). Sampling: a chord sags under a tenth of
  the cord's radius and is short of its arc by under 0.02 %
  (`LENGTH_ERROR`: a step of at most sqrt(24 x 2e-4) = 0.069 rad, 91
  chords a turn; the sag rule alone gave 0.28 % on the fixture's drum),
  12 to 720 chords a turn, every step widened together if a frame
  would pass 60,000 points. Tension: a span keeps its segment's; across
  a wrap or fillet it runs from the incoming span's to the outgoing
  one's; the turns on a drum are "stored", the owner's default 1: their
  own colour (#9b8f7e) and a legend entry, shown only for a run with
  drums. Point counts on mk2's cycle: 3,830 points at frame 0 (three
  string drums of 12.9 turns at 1,192 points each), 31,202 tube
  vertices.
- **The tube** (`ui/src/tube.ts`, pure): a ring of 8 a vertex in the
  plane bisecting its two segments, stretched by 1 / cos(bend / 2) (a
  mitre: the walls meet with no gap or overlap, at most 4x, so a cord
  folded back at a via ends blunt), rings shared between segments
  (smooth shading along), oriented by parallel transport (no twist), a
  second ring at a vertex where the colour or the radius changes,
  hemispherical ends; one mesh for all cords, the 1-pixel line kept.
  It replaces the instanced open cylinders, whose joints gapped and
  crossed and whose ends were holes.
- **Hover** names the place: "span between drum 0 (Drum) and wrap 1
  (Frame)", "on wrap 1 (Frame)", "round via 1 (Plate)", "wound on Drum,
  turn 3 of 4" (with "stored: the model keeps no tension on the cord
  wound on a drum"); the tension under the pointer is interpolated
  across a wrap.

The e2e test (`ui/e2e/rope.spec.ts`, 13 tests) reads the drawn line back
(`window.__involve.ropesAt`: any loaded frame laid as drawn) and holds it
to the run's own files, read by the suite's npz reader:

| run | frames | worst length error | largest turn |
|---|---|---|---|
| relay fixture (strict: whole turns) | 261 | 0.0131 % | 3.98 deg |
| winch (involve-examples) | 310 | 0.0150 % | 3.96 deg |
| capstan (involve-examples) | 85 | 0.0056 % | 3.94 deg |
| tackle (involve-examples) | 251 | 0.0102 % | 3.96 deg |
| examples/drum | 91 | 0.0099 % | 3.95 deg |
| examples/capstan | 51 | 0.0014 % | 3.91 deg |
| via corner variant | 41 | 0.0032 % | 3.96 deg |
| mk2 cycle | 4,531 | 0.0164 % | 3.97 deg |

- Length: drawn = `length` summed + `wound` within 0.1 % on every frame
  of each; ends on the trajectory's points to 1e-6 m (at a drum the
  cord's end is the anchor, and the trajectory's point there, the
  take-off, is the vertex where the stored turns meet the free cord: the
  reading of "the drawn line's end points are the trajectory's" taken
  here); every wrap and drum vertex on its circle, and no chord sagging
  inside it, within the chord tolerance, at the first, middle and last
  frame.
- The drum turns with its cord: the anchor and the vertex a turn on in
  the drum's frame (pose from trajectory.npz) agree to 2e-6 m across
  frames; turns drawn = wound / (2 pi xs) within 0.001 and the stored
  chords count it. mk2's cycle at frames 0, 2265, 4530: the string
  drums 12.896 / 1.488 / 12.895 turns, the ACE drums - / 11.407 /
  0.001 (at frame 0 wound under the tolerance: none drawn, asserted);
  screenshots `out/e2e/rope/mk2_cycle_drum_f*.png` show the winding
  pay out and take up.
- Corners: the bound is sqrt(24 x 2e-4) + 0.001 rad (4.03 deg), held to
  every vertex on the fixture. Elsewhere at a tangent point (a span
  meeting a wrap or drum) it is held in the node's plane: the model is
  tangent there only in-plane, and mk2's string drums leave at a fleet
  angle of 44.7 deg, a corner of the model itself. At a via with no
  radius the drawn turn is the trajectory's own angle within 2e-3 rad
  (162 vias on mk2, 3 on the variant). A cord come off its wrap (its
  theta below zero: the faults set-up's route_unwrap) carries a
  negative arc in the model's length, which no line draws; the app
  draws that wrap straight and the checks pass over those cord-frames
  (13 on the variant), printing the count.
- A fillet: the faults example's fold cord with its far end moved so
  it bends 63-146 deg at its via, and the same with an edge guide of 4
  mm at the via (built and run by the suite, `--no-check`: the plate
  has no mesh for the guide check). Its fillet: 30 chords on a circle
  of 4.2500 mm (the bend radius, 4 mm + half the cord), no turn over
  3.89 deg, and its length the model's corner less 2 R tan(beta / 2) -
  R beta (5.107 mm at frame 20): tendon.npz's length is the corner's,
  the guide notwithstanding, so the drawn cord is that much shorter
  than the solver's wherever a via has a radius. No reference or
  fixture scene has one.
- Joints: close-ups of the relay's wrap, the variant's corner and its
  fillet, the tube 4x, compared to committed images
  (`e2e/rope.spec.ts-snapshots/`, 240 px) with 0.3 % of pixels allowed
  over a tenth of the colour range: the same pixels run after run here;
  a tube 12 % thinner differs in 4 % and fails. The tube's geometry
  is also held by `tube.test.ts` (rings on the wall, the mitre on both
  cylinders, no twist, round ends).
- Hover on the relay's hoist: a span, the wrap, a stored turn, each in
  the hook and in the tooltip's text.
- r4 (particle): every cord drawn through its points as given.

Fixtures: `e2e/fixtures/winch.iscene`, `capstan.iscene`,
`tackle.iscene` copied from `involve-examples` (2ee41a4) with their
sha256 in the fixtures README.

Cost: the frame rate on r4, the old and the new binary alternated on
the same host (SwiftShader, load 4-10): at the three detail levels
before 5.65 / 5.71 / 5.33 / 4.98, 7.31 / 7.34 / 7.02 / 7.35, 7.47 /
7.50 / 7.49 / 7.50 frames a second; after 6.78 / 6.98 / 5.50, 7.48 /
5.67 / 7.49, 7.49 / 7.49 / 7.47: not slower. The script a frame grew
from about 1.1 ms to about 5 ms (r4's 4,585 segments built into the
tube each frame); the frame rate is the renderer's. The first-chunk
budget: 0.0427 s (limit 0.2); the app also asks the first chunk's
turns, in parallel, 0.016-0.026 s more (180,786 bytes), 0.065-0.074 s
both in series. The load test (`tools/load.sh`, now also asking each
chunk's `/api/turns`): 20 clients, 980 answers all 200, no 503, turns
median 0.022 s and at most 0.047 s, the meshes' decimation at most
42.1 s (within its 120 s wait), peak RSS 450 MB (V.5: 429.5 MB). The
binary 6,009,792 bytes (+49 kB; the size budget's limit 6,268,346).

Open: the drawn line where a wrap is unwrapped (theta < 0) is the
model's degenerate state drawn straight, a fold back on itself; a via's
fillet makes the drawn cord shorter than the solver's (above); the
viewer's info panel still counts the trajectory's points ("Cables: 9
(108 points)"), not the drawn ones; `tree.test.ts`'s 50 ms timing
failed once at 52 ms under load (N.2's test, passed on rerun).

Also fixed in the gate: the app asked `/api/nodes` beside `/api/run`,
so an unreadable run logged two refused requests (the app and tree
suites hold it to one); the nodes are asked once the summary has come,
as in N.4.

Numbers: the gate 990 s (fmt, clippy both feature sets, the fast tier
and the full tier, 289 tests in 62 binaries each, with the golden
digests and `every_v_response` ok, the app, the release build, vitest
85 in 8 files, e2e 62 passed in 8.5 min); r4's frame rate in the
gate's e2e 5.89 / 7.27 / 7.49 frames a second (load 6.1).

### 2026-11-12 - N.5 passed: the audit; every finding and proposal ruled

The auditor (one agent, the release binary at b55485b, headless
Chromium on SwiftShader) exercised the whole coverage table on the nine
`involve-examples`, the shipped five, the reference runs, three
unreadable files, an empty root and a root of 480 runs; the checker
reproduced 11 of 12 claims sampled from every "broken" and "blocks a
task" finding (the twelfth, a slider's focus ring, it could not judge
from the computed style) and added three findings. The report is
`out/next/audit/REPORT.md` (the agents' harness would not let them
write it; the main session wrote it out from their final messages,
unedited, the checker's section appended), with `shots/`, `meas/`,
`scripts/` and `check/` beside it. Counts: bugs B-1 to B-12,
usability U-1 to U-20, performance P-1 to P-7, features F-1 to F-5.

**The rulings**, by the main session in the owner's place (the
"started" entry above says why); the owner may overrule any of them.
The bar for a feature is N.5's: a basic task fails without it, built
in its smallest form.

Features:

| | Proposal | Ruling | Reason |
|---|---|---|---|
| F-1 | A chosen body's joint coordinate and speed at the current frame, its drive effort and its stop's force | **Build** | "How far did it move, what held it" is the first question of every example's claim, and nothing on screen answers it. Coordinate and speed from the frames already loaded; the forces through one bounded, fuzzed parameter on `tendon.npz`, as `/api/turns` is. If `tendon.npz` does not hold a stop's force, the read-out says what the file has and the record names what is absent: no solver output is added for it (ground rule 1) |
| F-2 | One strip under the timeline plotting one chosen quantity over the run, the playhead shared, a value read at the pointer | **Build** | A simulator's viewer that cannot show a quantity against time is below the minimum list; the examples' claims are all about a quantity over time. One strip, one quantity (a cord's tension, or F-1's coordinate, speed or force); no multi-plot, no axes editor, no export |
| F-3 | Hover a body in the picture: its name and kind, its list row marked; a click selects it for F-1 | **Build, as the fix for U-9 and U-20** | The checker struck it as a feature (the list's show/hide finds a part by trial) and refiled it as usability; N.6 fixes every usability finding, and this is the smallest fix. The reverse too: a list row hovered marks its body |
| F-4 | Three buttons: look along -X, -Y, -Z at the home distance | **Build** | On the minimum list (standard views); three buttons. Perspective stays; orthographic is deferred |
| F-5 | A corner axis triad with gravity's arrow; the grid's cell size in the legend | **Build** | The section menu and the events speak in world axes that nothing on screen shows |

Minimum-list lines left absent, by ruling: a ruler (F-1's coordinate
is what these mechanisms are judged on), a loop switch (Play at the
end restarts), two times side by side (two tabs on `&frame=`), an
image or a table out (the browser's screenshot; the run's own files),
the place of an event marked in the picture (this document's "not in
this batch"), orthographic. All deferred to the next goal, none
refused for good.

Findings: every one is fixed in N.6 with its test, except as ruled
here.

| Finding | Ruling |
|---|---|
| B-1 to B-12 | Fix, each with the test that would have caught it. B-12 (frames never asked for again after the server comes back) includes the mesh left "loading" |
| U-1, U-14 | Fix: below a stated width the panels fold to strips that open one at a time over the view; no sideways scroll at 360 px; the clock always on screen; the same in the VS Code pane |
| U-2 | Fix: the home view and the standard views fit the model into the part of the window no panel covers |
| U-3 | Fix: a cord is never drawn thinner than a stated number of pixels on screen, so its colour reads at the home view; the cable width control scales from there |
| U-4, U-5 | Fix: the canvas takes focus and its keys move the camera (documented in `ui/README.md`); event list items are buttons; focus rings on every control; every checkbox named by its body or cord |
| U-6 | Fix: a tap on a cord (or a body) shows what hover shows; controls at least 32 px tall under a coarse pointer |
| U-7, U-19 | Fix Back: opening a run adds a history entry, Back and Forward move between runs. Reload keeps the run and the frame as now; the section stays out of the address (owner, item 3); speed, cord width, detail and edges become N.7's remembered defaults; hidden bodies and the camera are not kept (deferred, an improvement) |
| U-8 | Fix: zoom bounded both ways from the model's size; the far plane follows |
| U-9, U-20 | Fixed by F-3. Bodies stay coloured by kind |
| U-10 | The clipped menu and the error page's empty headings in N.6; the rest of the wording in N.7's "Words", which reads every string once |
| U-11, P-4 | Fix the feedback: progress as "n of m meshes", the old meshes drawn until the new arrive. The decimation's own time (the server's, 13-56 s cold on the largest runs, within V.5's budget, cached by `--cache`) is deferred |
| U-12 | Fix: the empty state names the roots and says what to put there |
| U-13 | N.7 (light theme, reduced motion) |
| U-15 | Stands as it is (owner, item 12); F-3's hover now names the five groups |
| U-16 | Not a fault (recorded as working) |
| U-17, P-6 | Fix: the playhead shows where the request went while its frame loads |
| U-18 | The builder reads the server's policy on links: if deliberate (v1's root confinement), `ui/README.md` and the README say so and nothing else changes; if an accident, it is a bug and is fixed with its test |
| P-1, P-2 | The renderer's on software WebGL. N.6 cuts the script's share where it is the larger part (the tube rebuilt each frame: reuse buffers, rebuild only cords that moved) and records the rates before and after; "the machine's best" is the threshold here, and the owner's look on a real GPU is the check |
| P-3 | Fix opacity (three times a frame's cost: no material or program rebuilt on a slider move). The others are two software-rendered frames; recorded, with the small examples' 22-84 ms as the figure that counts |
| P-5 | B-4 |
| P-7 | Record: 127 ms over 480 runs under load on this machine; N.2's unit test holds the tree's own cost |

N.7's settings list gains nothing from the audit beyond the defaults
named under U-7.

### 2026-11-12 - N.6, part 1: every bug, usability and performance finding closed

Built (this commit; the N.6 row stays open: the features F-1, F-2,
F-4, F-5 and F-3's hover and select are part 2, the second coverage
pass part 3). Three earlier builder runs of this part were stopped
part-way, two of them in one tree at once; their uncommitted work was
read file by file, kept where right (the Rust of a-c, the pure modules
`address`, `camera`, `clock`, `info`, `layout`, `retry`), rewritten
where out of step (`keys.ts` against its own test) and wired here.

- **Pure modules, vitest** (126 tests in 15 files, from 85 in 8):
  `address.ts` (a frame from the address, the history's push or
  replace, the address's pace while playing), `keys.ts` (who takes a
  key: the focused control, the camera on the canvas, else the
  timeline), `layout.ts` (narrow under `NARROW_LAYOUT_PX` = 1000 px,
  the panels' open state, the tooltip's place), `camera.ts` (the
  largest free rectangle, the view offset, the home distance in it, the
  zoom's bounds, orbit, pan, dolly, a cord's least radius on screen),
  `clock.ts`, `info.ts` (the info panel's, status line's and menu's
  words), `retry.ts` (which failures are asked again, and when).
  `main.ts` only wires them; `viewer.ts` applies the camera's.
- **The e2e test** `ui/e2e/audit.spec.ts`, 23 tests, each named by its
  findings, the server's failures made by Playwright's request routing
  (nothing stopped). Screenshots in `out/e2e/audit/`, looked at: the
  narrow strips at 360, 420, 700 and 950 px, each panel open alone
  between them; the home view in the column between the panels at
  1400 px; the tooltip after a tap kept inside a phone's window (it ran
  off the right edge in the first run: fixed, `placeTip`, with its
  test); the dashed playhead of a scrub ahead; the focus ring on a
  slider.
- **Numbers.** U-3: cords at the relay's home view 5, 4 and 4 px
  across (were about 1). U-8: home distance 195 units, bounds 0.5 to
  3,907, far plane 10,000 (unchanged: the bound never passes it for a
  model fitted into 100 units). B-4: GPU geometries 13 after each of
  ten open cycles (were +2 a run). P-1: the tube's ring built without
  per-vertex arrays (`tube.ts`, the same floats): an r4-sized frame
  (83,600 vertices) 6.6-7.2 ms before, 2.2-3.0 ms after (node, load
  18-21); mk2's cycle playing with its meshes held back, old and new
  binary alternated: script 10.0 / 10.7 ms a frame before, 5.2 / 5.8
  after; 17.0 / 14.2 frames a second before, 23.4 / 15.2 after
  (SwiftShader, load 18). With meshes the frame is the renderer's (P-1's
  20.3 and 4.9 frames a second are SwiftShader's): "the machine's best"
  is the threshold here and the owner's look on a real GPU the check.
  "Rebuild only cords that moved" was not built: while playing every
  cord of these runs moves every frame, and a frame not changed is not
  laid again already.
- **Decisions.** The home view's offset (three.js `setViewOffset`,
  whole pixels, so the picture is translated, not resampled) belongs to
  the views the app frames; the tests' `focus` and `lookFrom` clear it,
  so their close-ups and edge-on pictures (and the committed reference
  images of N.3) are as before. The info panel is left out of the free
  rectangle (its text changes while playing; the view would move). The
  near plane stays 0.1 and the zoom's inner bound is 5x it (1/200 of the
  model), not the drafted 1/1000. The wheel keeps OrbitControls' zoom
  with its bounds; only the keys dolly the target forward at the inner
  bound. A chunk failure ends the first frame's wait only when it is
  that frame's chunk (it was any chunk's: a 503 on chunk 1 put up the
  error page while chunk 0 was fine; seen building B-12's test). The
  files panel's narrow start moved from 900 to 1000 px, one width for
  every panel. Mesh progress shows in the status line only while meshes
  are pending; an error (frames, a mesh failure) takes the line first.
  The 3-D view takes the focus by Tab only: a mouse press on it takes
  the focus off any control and gives it to none, so a click to orbit
  leaves the arrows stepping the frame as before (the first gate failed
  on app.spec's "events on the timeline", which clicks the view and
  steps; the camera's keys had followed the click).

Open items of earlier rungs, ruled by the main session in the owner's
place:

- (a) N.0's finding 1: `wound` documented as an angle in rad (the
  format's table, the WOUND limit's unit and reason, the field's doc;
  `docs/scene-format.md` regenerated); format and scenes unchanged; no
  golden byte or frozen response moved (the full tier ran).
- (b) N.0's finding 2: `involve check` builds the tendon model and
  refuses, with `involve run`'s words and status 65, what run would
  refuse before its first step (a scene with a `tendons` section only);
  the docs say the tendon mode takes a left-out `com` as the origin and
  `inertia` as zero. Test `exit_65_check_refuses_what_run_refuses`.
- (c) N.1's finding: `MeshQuery::inside` treats a point outside the
  mesh's box with no face in reach as outside (the ray was short of its
  doc from such a point). Test `crates/geom/tests/inside.rs`, the
  reduced case; it fails with the old code ([true, true, false]). No
  golden byte or frozen response moved.
- (d) N.1's event-time tolerance: `eventTolerance` takes the larger of
  half a unit in the 6th decimal (the Rust writer) and in the 6th
  significant digit (the reference runs' Python), the first only for a
  time with no more than 6 decimals. Test `playback.test.ts`, "lands an
  event below 0.1 s written with 6 decimals on its frame".
- (e) The tree's match count counts matching items only (`countMatches`,
  `tree.test.ts`); "turn 1 of 2" at a whole turn (`turnsDrawn`,
  `rope.test.ts`); section screenshots keep the minus sign; PROTOCOL.md
  names the decoder `server.spec.ts` uses; "both sliding bodies" for two
  (`section.test.ts`); a container's extension in lower case only, as
  the server reads one (`tree.test.ts`, `ui/README.md`).
- (f) N.0's findings 3 (no serial joints in the tendon mode) and 4 (the
  counterweight's step that does not converge), and the tendon event's
  cable in `/api/events`' `where`: deferred to the next goal.

| Finding | Closed by |
|---|---|
| B-1 | `address.test.ts` "frameParam and clampFrame"; e2e "B-1: a garbled or fractional frame in the address opens the run" |
| B-2 | `keys.test.ts` "keyOwner"; e2e "B-2, U-5: keys go to the focused control" |
| B-3 | `clock.test.ts`; e2e "B-3: after playback the clock says no frame is loading" |
| B-4 | e2e "B-4, P-5: framing a run again frees the old grid" |
| B-5 | e2e "B-5: the tooltip is picked again when the camera moves" |
| B-6 | `section.test.ts` "clampOffset (B-6)"; e2e "B-6: an offset typed ... is bounded" |
| B-7 | e2e "B-7: Try again opens a run at its own frame" |
| B-8 | `info.test.ts` "the mesh words"; e2e "B-8, U-11: a detail level that does not come" |
| B-9 | `info.test.ts` "the info panel's lines"; e2e "B-9: the info panel counts what is shown" |
| B-10 | e2e "B-10: the status line stays inside the window" (the audit's screenshot shows no clipping at 1400 px; the line is now bounded to the window at any width) |
| B-11 | `address.test.ts` "addressDue"; e2e "B-11: the address follows playback" |
| B-12 | `retry.test.ts`; e2e "B-12: frames and a mesh that failed while the server was away are asked for again" |
| U-1 | `layout.test.ts` (with "folds going narrow and, going wide, gives the files panel back as it was"); e2e "U-1, U-14: a narrow window folds the panels to strips" and "U-1: a trip through a narrow window gives the wide panels back" |
| U-2 | `camera.test.ts` "largestFree and viewOffset"; e2e "U-2: the home view fits the model into the part ... no panel covers" |
| U-3 | `camera.test.ts` "cordRadius"; e2e "U-3: at the home view a cord is at least three pixels wide" |
| U-4 | `keys.test.ts`, `camera.test.ts` "orbit and pan"; e2e "U-4: the 3-D view takes the focus ...", which reaches the canvas by Tab presses and asserts its tabIndex >= 0 (fails with tabIndex -1) |
| U-5 | with B-2 |
| U-6 | `layout.test.ts` "placeTip"; e2e "U-6: on a touch screen a tap on a cord ..." |
| U-7 | `address.test.ts` "historyAction"; e2e "U-7, U-19: Back and Forward ..."; speed, cord width, detail and edges are N.7's remembered defaults; hidden bodies and the camera deferred (ruling) |
| U-8 | `camera.test.ts` "zoomBounds and dolly"; e2e "U-8: the zoom is bounded both ways" |
| U-9 | by F-3: `features.spec.ts` "F-3: ..." (part 2's table) |
| U-10 | `info.test.ts` "detailLabel"; e2e "U-10: the detail menu's words fit; the error page leaves no empty lists"; the other words N.7's (ruling) |
| U-11 | with B-8 (progress "n of m in", the meshes drawn kept) |
| U-12 | `info.test.ts` "the empty root"; e2e "U-12: an empty root says which root and what to put there" |
| U-13 | N.7 (ruling) |
| U-14 | with U-1 (950 px, the VS Code pane's width, is narrow) |
| U-15 | stands (owner, item 12); F-3's hover will name the groups |
| U-16 | not a fault (ruling) |
| U-17 | `clock.test.ts`; e2e "U-17: a scrub ahead of the loaded frames shows where it went" |
| U-18 | deliberate: the server walks its roots without following links to folders (`crates/viewer/src/index.rs`, `walk`, as `os.walk`) and reads only files under a root once links are resolved (`paths.rs`); said in `ui/README.md` (files panel) and `README.md` (`involve serve`) |
| U-19 | with U-7 |
| U-20 | by F-3: `features.spec.ts` "F-3: ..." (part 2's table) |
| P-1 | the tube built about 2-3x faster (above); the rest the renderer's (ruling) |
| P-2 | the renderer's (ruling); orbiting lays no cord unless a pixel's size changes by 15 % (U-3) |
| P-3 | opacity rebuilds the shader only when a body turns see-through or opaque (`viewer.ts`, `setBodyOpacity`); e2e "B-2, U-5" counts the material's rebuilds over ten slider steps ([1, 0, 0, 0, 0, 0, 0, 1, 0, 1]; every step 1 with the old code) and the shader programs at 0.9 and 0.3; the others recorded (ruling) |
| P-4 | with U-11; the decimation's own time deferred (ruling) |
| P-5 | B-4 |
| P-6 | with U-17 |
| P-7 | recorded (ruling): 127 ms over 480 runs; `tree.test.ts`'s 50 ms test holds the tree's cost (it read 53.5 ms and, in the first gate, 150 ms with the host at load 18-21, as N.3 saw once; passed on rerun) |
| a | `docs/scene-format.md` regenerated; full tier |
| b | `exit_65_check_refuses_what_run_refuses` |
| c | `crates/geom/tests/inside.rs` |
| d | `playback.test.ts` "lands an event below 0.1 s ..." |
| e | `tree.test.ts`, `rope.test.ts`, `section.test.ts`, `section.spec.ts` names, PROTOCOL.md, `ui/README.md` |
| f | deferred to the next goal |

The verifier's first look sent part 1 back on three items, all fixed
in its second commit, each test seen to fail with its fix reverted
(the app and binary rebuilt): U-4's e2e focused the canvas from a
script (`page.focus` focuses a tabIndex -1 element, so the test passed
with the bug), now it Tabs to the canvas from the top of the page (with
tabIndex -1: "Received: INPUT") and asserts the tabIndex; P-3 had no
test of its own, now B-2's e2e counts the body material's `version`
across ten opacity steps made in one script task (a draw between steps
would count three's own two bumps a draw for a see-through two-sided
material, its back-then-front passes; found while writing the test);
U-18's sentence added to `README.md`'s `involve serve`. And two small:
`relayout`'s doc comment was orphaned above `placeTip`, and the files
panel's open state was lost on a trip through a narrow window (the
fold overwrote the only record of it): `relayout` now keeps the wide
state of the files panel (`filesWide`; a page started narrow takes the
files panel's wide start, `FileTree.openWhenWide`), with a vitest and
an e2e test.

Open: the status line, when it carries a long message at 1400 px, lies
over the bodies panel's title (it did before; now wrapped and bounded);
the 360 px window's info panel lies over the lower part of the model
when every panel is folded; `resources.rs`'s descriptor test failed once
in the fast tier under load 21 (a read after recovery, line 144) and
passed in the full tier the same hour - not this rung's code, noted.

### 2026-11-12 - N.6, part 2: the features F-1 to F-5

Built (this commit; the N.6 row stays open: the second coverage pass
and the report's closing column are part 3). Each feature in the
ruling's smallest form; the new logic in pure modules with vitest
(`readout.ts`, `plot.ts`, and additions to `camera.ts` and `info.ts`),
`main.ts` wiring them; nothing scene-specific in the app or binary.

- **The protocol grows by one parameter**: `/api/turns?joints=1`
  (`crates/viewer/src/turns.rs`, `Joints`; `app.rs`). It adds, over the
  same frames, each moving body's `drive` and each stop's
  `stop_force` from `tendon.npz`, with the file's `meta.dofs` (driven
  or not, from the scene) and `meta.stops` (each with its two bodies).
  Without the parameter the answer is byte for byte what it was (the
  150 frozen `v_reference` responses hold, the golden files do not
  move); the frame cap counts the joints' values with the turns'
  (mk2's cycle: 31 values a frame with joints). Refused by name (422):
  a `joints` that is not a whole number 0 or more (any value above 0
  means 1, as `bends` is read; first written here as "other than 0 or
  1", which was not the code's behaviour: corrected after the
  verifier, below), and a file whose `dofs` or `stops` are
  not the scene's joints in order (test: the stop run's file with its
  scene's stops removed). Bounded as every viewer read
  (`VIEW_FIELDS_MAX`), cached as the turns are. Fuzzed: the `npz`
  target also runs the joints reader and its JSON, the `api` target
  knows the key; 90 s each, 89,293 and 294,918 runs, no crash. Rust
  tests `joints_are_the_files_columns`, `joints_refused_by_name_and_bounded`,
  `mk2_cycle_joints_bounded` (reference tier).
- **F-1, the read-out** (`readout.ts`). A body chosen (a click or a tap
  on it, Enter or a click on its name, which is now a button with
  `aria-pressed`) shows in the info panel: a slide's travel from frame
  0 in mm (its centre of mass along its axis: the summary's `com` is
  worked out from frame 0, so X - position - R(q0) com along the axis
  is the travel without frame 0 loaded), a hinge's or a driven body's
  angle in degrees (the frame's `angle`); its speed by the neighbouring
  frames' difference (central inside, one-sided at an end or a gap);
  its drive (N, or N m for a hinge) and each of its stops' forces
  from `tendon.npz`. Coordinate and speed come from the frames, for
  any run, as ruled; the forces only from the file. A particle run (no
  `tendon.npz`) says "drive and stop forces: in no file the viewer
  reads (a particle run)" (first worded "in none of this run's
  files", untrue: corrected after the verifier, below). Measured against the files (e2e): every coordinate within
  the float32 frames' rounding of `trajectory.npz` and of `tendon.npz`
  `q`; every drive and stop force equal to the file's, number for
  number. The speed by difference against the solver's own `v`
  (printed, not asserted): worst 22.5 % of max(|v|, 1) inside the
  runs (the counterweight at frame 1, accelerating from rest), and at
  the ends, where the difference is one-sided, 530 % (frame 0 from
  rest: v = 0 against half a step's mean). The ruling asked for the
  frames' speed; the solver's `v` is in the same file and could be
  read beside the forces if the owner wants it (noted, not built).
- **F-2, the plot** (`plot.ts`). A menu beside the playback speed
  ("plot: nothing" by default) offers each cord's tension (the most
  along it each frame: a tendon cord's spans differ across a wrap, and
  one number a frame is the largest, as the list's "peak" is), each
  moving body's travel or angle and speed, each driven body's drive and
  each stop's force (the last two only where the run has the joints).
  One strip under the timeline, its least and most at the side, gaps
  where frames are not loaded yet; the playhead is the timeline's
  frame; the pointer on the strip reads the value at its frame ("at
  the pointer: t = .., frame N: value"; off it, "at the playhead"); a
  press or a drag goes to its frame. Measured: the counterweight's
  rope tension equals the float32 maximum over its segments in
  `trajectory.npz` at every frame; each of its three stops' forces and
  the relay drum's drive equal `tendon.npz`'s columns; mk2's collar
  stop over all 4,531 frames equals its column.
- **F-3, a body under the pointer** (the fix for U-9 and U-20). The
  pick (`viewer.ts`, `pickBody`) is a raycast on the visible bodies'
  meshes and glyphs (a body with no mesh is picked by what draws it),
  skipping the side a section cuts away; a cord under the pointer is
  named first, as before. The body is lit (an emissive tint, stronger
  when chosen), its tooltip says its name and kind ("(no mesh: drawn
  from the scene)" for a glyph-drawn body), its row is marked; a row
  hovered or focused lights its body. A click (moved under 10 px)
  chooses; a drag orbits and chooses nothing. Cost on the largest run,
  r4 with 332,170 faces drawn: median 2.0 ms a pick, worst 11.9 ms over
  40 points (the pick runs at most once a drawn frame).
- **F-4, the standard views**: "along -X", "along -Y", "along -Z"
  in the view controls, each the camera looking along that world axis
  at the home distance, fitted in the part of the window no panel
  covers. Decided: literally along the axis, so the camera sits on the
  axis's + side; the home view looks from the -Y side, so "along -Y"
  is the home side's opposite (noted). The view along gravity's axis
  (Z for a z-up scene) is tilted 1e-3 rad off it toward -Y (-X when Y
  is up) so the screen's up stays defined. Measured: direction within
  2e-3 of the axis, distance equal to the home distance to 1e-9, every
  corner of the model's box inside the free rectangle, wide and at 360
  px, by click and by Enter.
- **F-5, the triad and the grid**: the world's X, Y, Z (red, green,
  blue) and gravity (g, gold, dashed) drawn from the camera's rotation
  in an SVG at the free part's lower right corner (lower left is the
  info panel's), back to front; an axis nearly along the line of sight
  is a dot (toward) or a ring (away), its label beside it. The legend
  says "Grid: one square is N mm across" (a tenth of the model's
  largest extent; it changes from run to run). Measured: each arrow
  within 4 deg of the screen direction the camera projects that world
  axis (and gravity) to, at the home view and along -X and -Y.
- **Narrow, by touch**: at 360 px a tap chooses a body; while a body is
  chosen the info panel shows the read-out alone (the run's summary
  above it left out: together they hid most of the model in this
  part's screenshots); the plot strip fits and a tap on it seeks; no
  sideways scroll; the standard views fit what the open panel leaves.
- **Tests**: vitest 153 in 17 files (from 126 in 15: `readout.test.ts`
  13, `plot.test.ts` 8, more in `camera.test.ts` and `info.test.ts`);
  `e2e/features.spec.ts` 9 tests (the relay and counterweight fixtures,
  the latter copied in from `involve-examples` 2ee41a4 with its sha256
  in `e2e/fixtures/README.md`; the shipped capstan, whose post has no
  mesh; mk2's cycle and r4 from the reference set); the e2e suite 94.
  Screenshots in `out/e2e/features/`, looked at. The gate caught one
  test of part 1 out of step: `audit.spec.ts`'s U-4 reached an opacity
  slider by one Tab from the body's box, and the body's name is now a
  button between them; it Tabs past the name, checking its focus ring
  too.

| Feature | Closed by |
|---|---|
| F-1 | `readout.test.ts`; `turns.rs` tests above; e2e "F-1: a chosen body's travel or angle, speed, drive and stop forces are the run's files'", "F-1 on the reference runs" and (after the verifier) "F-1 on a scene edited after its run" |
| F-2 | `plot.test.ts`; e2e "F-2: the plotted quantity is the run's files' ..." and "F-2 on the reference run" |
| F-3 (U-9, U-20) | `info.test.ts` "bodyTip and gridText"; e2e "F-3: a body hovered is named and its row marked ..." and "F-3's pick on the largest run" |
| F-4 | `camera.test.ts` "standardOffset (F-4)"; e2e "F-4: along -X, -Y, -Z ..." |
| F-5 | `camera.test.ts` "triad (F-5)"; `info.test.ts` "bodyTip and gridText"; e2e "F-5: the corner axes follow the camera ..." |
| all, narrow | e2e "the features at 360 px by touch ..." |

What no file holds (F-1's ruling: the record names it): a particle
run's drive and stop forces. Its `trajectory.npz` has `motor_torque`
(a hinge motor's torque) but no slide drive's force and no stop
force; the viewer does not read `motor_torque` (one quantity for one
joint kind in one mode; left out to keep one source for the forces).
No solver output was added.

Open: (a tendon run with no cords, first listed here, cannot exist:
`involve run` refuses a tendon scene without "at least one cable", as
the verifier found); on a touch
screen the tooltip of a tap stays at the tap's point and is picked
again as the frames change, so it can name the body that moves under
it (as for cords since part 1); the speed's one-sided ends (above).

### 2026-11-12 - N.6, part 2: the verifier's four items

The verifier sent part 2 back on two required items and two small ones;
each is closed here, nothing else changed.

- **A joints refusal lost the cords' turns** (required; a regression
  of N.3). The app asked for each chunk's turns and joints in one
  request (`/api/turns?...&joints=1`), and the server answers a file
  whose `meta.dofs` or `meta.stops` are not the scene's joints (a scene
  edited after its run) with one 422 for the whole request, so the
  turns went with the joints and a pulley's wrap was drawn as two
  chords. Fixed in the app, the protocol as it was: on a 422 to a
  joints request the chunk's turns are asked again without `joints`,
  and every later chunk asks without it (`frames.ts`,
  `turnsAndJoints`; the rule in `retry.ts`, `turnsWithoutJoints`: a
  422 alone, vitest); the refusal is kept in the store's
  `jointsError` and the read-out says "drive and stop forces: not
  read (422 ...: meta.dofs and meta.stops are not the scene's joints
  ...)". The other way, the server answering the turns and the joints
  error apart, would have changed a `joints=1` answer's shape for one
  case; the app's second request costs one round trip once a run.
  Test: e2e "F-1 on a scene edited after its run" (the counterweight
  run unpacked into a folder, one stop taken out of its scene): the
  store holds no turns error and the joints refusal; at frames 0, the
  middle and the last every cord is laid from its turns with a wrap
  segment, its drawn points equal to the unedited run's, number for
  number; the car's read-out ends with that line, shown. The browser's
  own "status of 422" console lines are the only errors allowed there.
- **PROTOCOL.md said "422 if `joints` is not 0 or 1"** (required). The
  code reads `joints` as `bends`: any whole number above 0 means 1. The
  doc now says so (the simplest fix the verifier named; the behaviour
  matches `bends`, which shipped in N.3), and a new Rust test,
  `joints_above_zero_is_one`, pins it: `joints=2` and `joints=99999999999999999999` answer byte for
  byte as `joints=1` on every smoke run; `joints_refused_by_name_and_bounded`
  now also refuses an empty `joints` and checks the refusal names it.
- **The info panel stretched across the window** (small): a long line
  (the refusal above) made it 1,340 px wide at 1400 px. The wide `#info`
  now has `max-width: min(440px, 100vw - files width - 60px)` and wraps
  (the narrow layout keeps its own); the new e2e test asserts the panel
  at most 440 px wide with that line, and its screenshot
  (`out/e2e/features/F1_edited_scene_cw.png`) was looked at: five
  wrapped lines, clear of the model.
- **The particle run's words were untrue** (small): its
  `trajectory.npz` holds `motor_torque`, so "in none of this run's
  files" was wrong. It now says "in no file the viewer reads (a
  particle run)", PROTOCOL.md's wording; the words for every case are
  one pure function, `readout.ts` `forcesWhy`, with vitest (a tendon
  run whose joints have not come yet now says "not loaded yet" rather
  than the particle words it borrowed before). ui/README.md and the e2e
  string follow.


### 2026-11-12 - N.6 passed: the second pass

A fresh agent, who built none of it, repeated the first audit's coverage
table on the viewer at 9f7392d (binary built after the app, nothing
rebuilt), the new things included: the read-out, the plot strip, hover
and select of bodies, the standard views, the triad and grid, the narrow
layout, the keyboard camera, touch. Its own scripts, measurements and
120 screenshots are in `out/next/N.6/pass2-1/`; its section "Second
pass 1" is appended to `out/next/audit/REPORT.md`. It changed nothing in
the program.

- **The audit's broken and blocking findings**, each retried by its own
  steps: B-1 (`frame=abc` opens at 0, `12.7` at 13), B-2 (arrows on a
  slider, Space on a box or a button act on the control, the frame
  stays), U-1 (no sideways scroll and the clock on screen from 360 px,
  and at 200 % zoom), U-4 (the canvas reached by Tab; arrows orbit,
  Shift pans, + and Page Down zoom; event items are buttons; focus rings
  seen; boxes named), U-6 (a tap on a cord shows its tension, a tap on a
  body its read-out; controls 32 px tall): all closed. Fourteen others
  sampled (B-3 to B-9, B-11, B-12, U-3, U-7, U-8, U-12, U-17): all
  closed as recorded.
- **Nothing broken, nothing that blocks a task.** Every minimum-list
  line is there or carries the owner's ruling (event place in 3-D,
  ruler, orthographic, loop, two times, image or table out: deferred).
- **Performance** (i7-12700K, SwiftShader, load 1.3-7.5): mk2's cycle
  first frame 0.50 s, playing 22.3 fps with 2.6 ms of script, orbiting
  22.9 (the audit: 20.3 and 20.3); r4 orbiting 8.3 fps (5.0), its
  controls 85-509 ms, two software-rendered frames; arm, the largest
  example, 60 fps and every control 26-69 ms. Ten open-and-close
  cycles: GPU geometries 13 at each, DOM nodes and listeners flat, the
  JS heap 4.4 to 5.0 MB (below). "The machine's best" stands as the
  threshold on the large runs (part 1's ruling); the owner's look on a
  real GPU is the check.

Lesser findings, for N.7:

- `?run=` with an empty value opens nothing and says "Nothing to open
  under the server's roots" beside a tree of 36 items (slows a task; a
  click on a row opens the run).
- The JS heap grows about 60 kB an open cycle over ten (4.4 to 5.0 MB,
  as the audit's 4.2 to 4.8); GPU and DOM flat. Not traced.
- At 360 and 420 px the triad's box overlaps the info panel's by 20 and
  9 px (the arrows clear of the text; cosmetic).
- The VS Code e2e harness, starting its own code-server, opened `.isim`
  to a blank editor with no webview four times of four while `.iscene`
  passed; with a code-server started by hand with the same flags,
  profile and extension (`CODE_SERVER_URL`), both `.isim` runs passed
  in 6 s, the narrow layout in the pane. Same extension and binary, so
  the harness's start-up; to be looked at before N.7's gate leans on it.
- Seen again, already open: a tap's tooltip over the read-out's head at
  390 px; the status line over the bodies panel's title with a long
  message; the plot's max and min labels over the curve; a scene
  alone's read-out "speed: - (no neighbouring frame loaded)"; the
  standard views of a tall, thin model look small along -Z (as ruled).

Next: N.7 (polish), whose pass ends with the closing walk-through: a
stranger with the binary, `involve-examples` and the README alone.

### 2026-11-12 - N.7 passed but for the closing walk-through: polish; 1.1.0

What was built (`ui/`; one Rust change):

- **The title.** "Involve" and the server's version at the top left,
  the commit on hover; the gear beside it opens the settings. The
  version is `/api/status`'s `involve` and the commit its new `commit`
  (the binary's build stamp, `unknown` without one; `crates/viewer`
  `Config::commit`, set by `serve` and `view`): an addition within
  protocol 1 (`ui/PROTOCOL.md`). The page's title is the run's name.
  Clicking the name does nothing.
- **Light and dark** (`ui/src/theme.ts`, `PALETTES`). Dark is the
  viewer's colours as they were, so no dark screenshot changed for
  colour. Light: background #f4f5f7, grid and edges in greys, the ramp
  orange to deep plum (darker toward the peak, where dark's runs to
  pale yellow), slack a teal and stored a warm grey chosen against
  white. `theme.test.ts` holds CIEDE2000 (Sharma's test vectors) and
  each palette's cord colours at least 20 apart; the page's tokens
  (`style.css`, `:root[data-theme]`) carry both themes, focus rings
  included. The default is the system's (in VS Code, the editor's, by
  `&theme=` in the address); the choice is kept.
- **Settings** (`ui/src/settings.ts`, a list main.ts builds the panel
  from): theme; typeface, text size, numbers (even-width figures or
  monospaced); motion; the units and digits of lengths, forces and
  times (`ui/src/units.ts`: every number the viewer writes goes through
  it, and its defaults give the strings as they were, which
  `units.test.ts` checks against the old formatters); the speed, cable
  width, mesh detail and edges a run opens with; up (against gravity or
  a world axis) and the grid. Each has a reset; "Reset all". Kept in
  `localStorage` (`involve.settings`, only what differs from the
  default; anything garbled reads as the default); with storage refused
  they hold for the page and the panel says so. Nothing else was added:
  the audit's report asked for no more.
- **Looks.** An icon sprite (transport, folds, refresh, gear, reset,
  close) in place of glyph characters; spacing and type scales as
  tokens; panels on one inset with a shadow; tabular figures; hover and
  press states; the status line with a progress bar.
- **Motion** (`ui/src/motion.ts`). The camera eases (320 ms, ease-out,
  the direction slerped) to a reset or standard view; the end pose is
  decided at the click, so the view's state is final at once, and a
  drag, a key, a focus or a second view takes over without waiting.
  Panels and tree folders come in over 160 ms. All of it off under
  reduced motion (system or setting); a frame is never smoothed.
- **Words.** "cable" everywhere the page names a cord (the docs keep
  "cord", the model's word), the legend's and the empty states'
  sentences read through, the scene alone's read-out says why it has no
  travel or forces.
- **The second pass's lesser findings.** S-1: `?run=` empty is no run
  (`readAddress`, a test). S-2: the triad placed clear of the info panel
  (`placeCorner`, tests). The status line placed in the free part of the
  view, not over the bodies panel's title; the plot's labels inset off
  its curve; the plot menu's width bounded; a tap's tooltip kept off the
  info panel, above the panel when the place tapped is under it
  (`placeTip`, tests, and a check in `features.spec.ts` at 360 px that
  caught the case where the read-out opened over the tap). The heap's
  60 kB a cycle is not traced (below). S-4 did not reproduce: the VS
  Code harness passed every run from the start of this rung.

The pass, measured (`e2e/polish.spec.ts`, its numbers in
`out/e2e/polish/colour_differences.txt`):

- The title: `#brandVersion` is `involve version`'s first line, its
  hover the commit; at the top left within 20 px.
- Both themes: the suite runs dark (`playwright.config.ts`) and
  `support.ts`'s `shoot` takes every screenshot in both (162 pairs in
  `out/e2e/`, looked at at 360, 420, 900, 1400 and 2560 px). Drawn colours (bodies hidden, grid off, cable
  width 8, the camera brought to a segment, the background read with
  that cable hidden): dark loaded / slack 41.6, loaded / stored 19.6,
  slack / stored 25.7, against the background 31.9, 40.0, 22.8; light
  35.8, 19.2, 24.1 and 48.3, 47.6, 53.6 (the floor set at 10). The
  legend's swatches and bar ends 23.8 to 94.3 (floor 20).
- Settings: each of the seventeen chosen from its menu changes a value
  read off the page, all survive a reload, each reset by its own button
  and all by "Reset all"; with `localStorage` throwing the app opens,
  steps and changes theme, the note shows, nothing is kept.
- axe-core 4.10.3 (a dev dependency, injected): no serious or critical
  finding in either theme at 1400 and 360 px, a body selected, the
  settings open.
- Keyboard: Tab reaches every shown control at 1400 and 360 px, the new
  ones included; Escape closes the settings and gives the focus back.
- Motion: under full motion a standard view is eased and its pose final
  at the click, a step during the ease answers at once, the ease ends
  exactly on the pose; a fold applies within the click; under reduced
  motion no ease and `document.getAnimations()` is empty.
- VS Code: the extension passes the editor's theme kind; the harness
  checks the viewer's theme against the workbench's: light in
  `/workspace` (whose own settings fix its theme), dark with the
  editor in Dark Modern (`EDITOR_THEME`, on `involve-examples` alone).
  The webview's background is the editor's while the viewer loads.

**Version 1.1.0.** The workspace crates, both lockfiles, README's
release names, the comments that named 1.0.0 as the binary's. The
golden test still sets the trajectory's stamp to 0.2.0 by the hidden
hook: no golden digest moved. `involve pack` writes its version into a
container's manifest, so the five `examples/*.iscene` were packed again
(`examples/README.md`'s commands; `docs.rs` holds them byte for byte to
the binary's pack; only the manifest's `involve` changed). CHANGELOG:
the batch as 1.1.0, dated today; the tag is the owner's.

Not done, as notes: the JS heap's slow growth over open cycles (60 kB a
cycle, GPU and DOM flat) is not traced; an open VS Code viewer keeps
its theme when the editor's changes (reopening takes the new one: a
live switch would need a script in the webview's page, whose CSP now
allows none); the closing walk-through is the batch's last step and
the owner's to start.


### 2026-11-12 - the closing walk-through, round 1: what it found and what was done

A fresh agent with the binary at 48fd05a, `involve-examples` and the
READMEs alone walked every example and every part of the viewer
(`out/next/walk-1/`, 148 screenshots). Its six must-fix items, each
fixed and held by `e2e/walk.spec.ts` (5 tests, on the runs it was seen
on: the carriage, counterweight, tackle, winch, relay and faults
fixtures, the shipped stop and faults; `carriage.iscene` and
`faults.iscene` copied in from `involve-examples` 2ee41a4 with their
sha256 in `e2e/fixtures/README.md`) and `src/walk.test.ts` (20 vitest
tests):

1. **Float noise in e-notation** ("speed: -1.272e-13 deg/s",
   "stop Frame.buffer|Car.floor: -1.14e-21 mN", a plot's "2.086e-20
   mm"). `units.ts` `quiet(v, scale)`: a value no more than a millionth
   of its quantity's size in the run reads 0. The size
   (`plot.ts` `quantityScale`) is the larger of the quantity's own
   largest and what the run's sizes make of its dimension: a slide's
   travel the model's largest side (the framing box), a hinge's half a
   turn, a speed either over the run's span, a force the run's largest
   (`runForceScale`: the cords' peak, every stop, every slide's drive),
   a torque that force at the model's size; so a quantity that is
   residue all through (a drive nothing applies) reads 0 rather than
   being blown up into a curve. The read-out takes the run's sizes
   alone (no pass over the frames a render); the plot quiets the series
   it draws and labels (a residue series is drawn flat at 0) and the
   value at the pointer. Only the words and the drawing: the numbers the
   read-out and the plot hand the tests stay the files' own (the gate's
   first run found `features.spec.ts` holding them number for number,
   rightly, and the quieting was moved out of them).
   A millionth because the read-out and the plot give about five
   figures: a value a millionth of its quantity's size is below the
   fifth figure of anything else that quantity reads. Measured: 114
   read-out lines and 84 plots over the five runs at their first and
   last frames, every body and every quantity, none in e-notation; the
   counterweight's car at the end reads "stop Frame.buffer|Car.floor: 0
   N" (its claim), the carriage's drum "speed: 0 deg/s". The files and
   frames keep the values.
2. **Mesh detail labels.** A level caps each body's faces, so the menu
   said the cap ("5,000 faces") where the info panel counts all the
   bodies ("12,432 faces drawn"). Each level is now named by the faces
   it draws for the run (`info.ts` `facesAt`: each mesh's faces, as the
   summary lists them, at no more than the cap), the cap a body in its
   title; the settings' levels say "At most 40 % of it a body". Measured
   against the server's `X-Involve-Faces` on tackle, relay, arm and mast
   at all three levels: equal every time; the e2e test holds the label
   to the info panel's count at each level on tackle (12,536 / 12,536 /
   12,432) and relay (5,764 at all three: its meshes are all under the
   caps, and the menu now says so by reading alike).
3. **Event numbers hidden and raw.** `src/events.ts`: each value named
   and in the settings' units (forces `tension`, `limit`; lengths
   `depth`, `clearance`, `gap`, `wound` and the arc positions; angles
   the `_deg` keys; indices and names as they are; a key it does not
   know as the file gives it). The row shows them on a second line
   ("segment 0, tension 13.2 N, limit 11.1 N"; "segment 0, depth 0.505
   mm, clearance 0.500 mm"), the row's and the mark's title the whole
   line. A click (a tap, Enter) on an event or its mark goes to its
   frame and writes the event under the track, where it reads at 360 px
   with the View panel folded; it goes when the frame asked for moves
   away. The rating: a cord with a break load gives its overload limit
   (break load over safety factor, the `cable_overload` limit) in its
   row ("peak 20.9 N, limit 11.1 N"), and its tension's plot draws the
   limit dashed across the strip in the error colour with its label
   (the range widened to hold it; `plotRange(v, also)`, `yOfValue`). The
   test holds the line's height to the limit's in the plot's range.
4. **Zoom to a part; panning.** OrbitControls' `zoomToCursor`: the wheel
   and a pinch move the camera down the pointer's ray. Measured on the
   winch: the drum 157 px off the view's centre, twelve wheel steps
   close in to 29 % of the distance and the drum moves 3.4 px (a zoom to
   the centre would have carried it 380 px; the 3.4 is the pointer's
   rounding to a whole pixel, magnified). three r160 reads a
   middle-button drag's pointer as (x, x) (`handleMouseDownDolly`), so
   for that drag the zoom goes to the centre as before (the test: the
   orbit's centre does not move) and the wheel after it is the
   pointer's again. README and `ui/README.md` say: drag turns,
   right-drag pans (Shift and an arrow with the view focused), the
   wheel zooms toward the pointer.
5. **The section's mode menu cut its words.** "along an axis" and
   "across an axis" (each option's title says the plane in full; the
   panel's "The plane: containing ..." line is unchanged): widest 85 px
   in 144 px; the detail menu 102 in 144.
6. **The relay README's numbers** (`involve-examples`). Its SHOWS gave
   the rigid geometry's crank turn (49.4 degrees) where the run's is
   47.4 at the end: the hoist's and the drag cord's stretch keep the
   shuttle 0.33 mm short of the haul, and near the end of its turn a
   millimetre of the shuttle's travel turns the crank 4 degrees. An
   example may now give `shows(run)` (`build.py`'s `readme`), and the
   relay's quotes the lift (49.83 mm), the shuttle (49.67 mm) and the
   crank (47.4 degrees) at the run's last frame, says which plots read
   them, and says the head's 193.9-degree wrap is `tendon.npz`'s theta,
   drawn but not given as an angle in the viewer. `test_relay.py`
   holds the README's numbers to the run's. The winch's and the relay's
   "zoom to the drum" now say "point at the drum and scroll"; the
   winch's "the turns themselves are drawn from a later version" (stale
   since N.3) is gone.

Of the may-stand items, done as small and plainly right:

- The counterweight README's "the viewer shows the bodies meet": it now
  says to click the car or plot a stop's force.
- Involve's README, step 4 ("the heavy side sinks"): M1 sinks 1.5 mm in
  the 0.25 s (tendon.npz `q`, 1.526 mm), too little to see; it now says
  so, to click M1, and that its slide's axis points down, so sinking
  reads as positive.

Left for the owner, each with its reason:

- Shipped faults: the near-empty 3-D view at home and marks that
  overlap at t = 0 and 50 ms. N.4's item 12 ruled the faults scene left
  as the smoke test's (its run is a golden run); spreading overlapping
  marks is a feature, not a fix. "deepest inf mm" is `summary.md`'s
  own line: changing it moves golden bytes (ground rule 1).
- The capstan's 1.5-turn wraps: hover values jump between adjacent
  pixels (the coils overlap on screen; each value is a real coil's).
  The pick's order among overlapping tubes is a design choice; its
  README already says the extra turn is in the friction.
- No 3-D highlight on the selected body (only its row); Escape does not
  clear the selection; a drum with cord on it cannot be clicked (the
  cord takes the pick; the list works). Each is a new behaviour, not a
  fault in a ruled one.
- The settings popover over the Bodies panel (an overlay, cosmetic,
  recorded at N.7).
- At "Larger (130 %)" with monospaced figures, the tree's name, the
  speed menu and the legend's lbf labels clip or wrap (rows have
  tooltips; a layout pass at 130 % is not small). 8x cable width hiding
  the mechanism is the user's choice.
- At 360 px: an open panel leaves the 3-D view small, the triad over
  it; events only in the View panel (the chosen one now also under the
  track); the plot pushes the info box over the model; marks overlap.
  The narrow layout is N.6 part 1's ruling (panels one at a time over
  the view).
- Words: "tension (most along it)", "this cable's most now", the
  legend's title wrapping to "peak)"; the clock's "210.000 ms" at 5 ms
  frames (the standard digits are the strings the viewer always gave,
  which tests and the settings' "digits" rest on; the setting takes
  fewer).
- The collapsed Files strip running the window's height at desktop
  size (cosmetic).
- The clicked event row barely marked in the light theme (the chosen
  event is now written under the track).
- The plot strip and the track take no keyboard focus; values come from
  "at the playhead" (the timeline's keys step it). Not small.
- `involve version`'s gpu line of about 300 characters of wgpu reasons
  on a machine with no GPU (this machine's).

Measured at the gate (below): golden and the 150 `v_reference`
responses unchanged (no Rust changed); vitest 22 files, 210 tests passed (190 before); e2e 108 passed (103 before; `walk.spec.ts` adds 5);
`involve-examples` `python3 build.py` exit 0, no warning, pytest 88
passed, 1 skipped. Gate 1165 s: the gate script 780 s, whose reference
tier stopped at `resources.rs`'s descriptor test (the flake recorded at
N.6 part 1: "a server out of descriptors waits", failed under load, 1
passed 1 failed), so the whole reference tier was run again on its own
with `--no-fail-fast`, 385 s: every test result ok, 0 failed, the
golden digests and `every_v_response` ok. The gate's first run (1120
s) failed three `features.spec.ts` tests, which held the read-out's and
the plot's numbers to the files number for number while this rung had
quieted them; the quieting was moved into the words and the drawing
(above), and the second run passed. The version stays 1.1.0 (CHANGELOG's
1.1.0 section gains these fixes); the tag is the owner's.


### 2026-11-12 - the closing walk-through, round 2: what it found and what was done

A fresh agent with the binary at 69dbafb, `involve-examples` and the
READMEs alone walked every example and every part of the viewer again
(`out/next/walk-2/`, 106 screenshots). Its seven must-fix items, the
viewer's five held by `e2e/walk2.spec.ts` (5 tests, on the six
fixtures laid out as `involve-examples` lays them, `out/<name>/`; each
test seen to fail on the old code where it was tried, items 1 and 2)
and `keys.test.ts` / `layout.test.ts` (8 vitest tests):

1. **A tooltip showed a panel's words through it.** Its ground was the
   panels' see-through one (94 % in dark, 95 % in light); it is now
   opaque (`--panel-solid`). The test finds a cord whose tip lands over
   the View panel on tackle (the walk-through's fall), and the tip's
   pixels are alike with the panel's words there and hidden, in both
   themes (on the old style it failed at once in dark).
2. **At "Larger (130 %)" the tree cut the names to "a..", "re..."** while
   the meta beside them stayed whole. The open files panel's width is
   now 280 px times the text size (364 px at 130 %), and a row's meta
   gives way before its name (`flex-shrink` 1000 against the name's 1:
   the meta shrinks to nothing before the name loses a pixel; the row's
   title has both). The test: 20 rows (every folder opened), every name
   whole at 130 % with monospaced figures, every meta still shown (it
   failed on the old style). At 100 % nothing moves: 280 px as before.
3. **The track took no focus.** `#track` is a slider in the Tab order,
   the stop after the plot's menu (`role="slider"`, its aria value the
   frame, its value text "frame N of M, t = ..."; out of the order for a
   scene alone). Focused, it takes the timeline's keys and a slider's:
   Up and Down as Right and Left, Page Up and Page Down a tenth of the
   run (`keys.ts` `pageStep`: 176 frames on arm's 1,761, so any place is
   at most five presses and a few arrows away), Home and End. Elsewhere
   the keys are as they were (Up, Down and the page keys only on the
   track; the 3-D view keeps its own). A focus ring as the controls'.
4. **The settings let Tab out and kept Escape in.** A capture-phase
   handler while the panel is open: Escape closes it from anywhere (the
   focus given back to the gear only if it was in the panel or nowhere),
   and Tab and Shift-Tab go round inside it (`keys.ts` `wrapFocus`). The
   test: 60 Tabs and 60 Shift-Tabs never leave the panel; first to last
   and back; Escape from inside, from the Play button behind it, and with
   nothing focused.
5. **A tap's tooltip stayed after a tap on the timeline.** A press
   anywhere but the 3-D view now lets a tap's tip go (`layout.ts`
   `tapTipStays`; a capture-phase `pointerdown` on the document). The
   tap on a body still shows its name and kind (N.6's ruling and
   `features.spec.ts`'s check), clear of the read-out. The test at 360
   px by touch: the tip shown after the tap on Block4, gone after a tap
   on the timeline (the read-out stays) and after one on a button.
   `features.spec.ts`'s check that the tip lies clear of the read-out
   was at the test's end, after a tap on the plot, where the tip is now
   gone (so it would pass by the tip being hidden): it is now made also
   right after the body's tap, with the tip asserted shown.
6. **The counterweight's colour** (`involve-examples`). The scale's top
   is the run's peak, 42.8 N in four frames as the car lands, while the
   cord carries 4.6 N (the median frame; `trajectory.npz`). The README
   now says why the colour barely changes and to plot the cord's tension
   or point at it. The colour scale is unchanged (the legend's, ruled at
   N.3: "this run's peak").
7. **The winch's turns hidden by the flange** (`involve-examples`). The
   README says to turn the view (a drag, or "along -X") before closing
   in on the drum.

Of the may-stand items, done as small and plainly right:

- An event's value no longer splits from its unit at a line's end: each
  value is its own `nowrap` span, the row wrapping between them (the
  text is `eventValues`' to the character, which `walk.spec.ts` holds).
  `walk2.spec.ts` checks every value on one line at 130 % (not seen to
  fail on the old code at that width: the walk-through's split was at
  another).
- The arm's README no longer names "GOAL.md" ("One hinge, not two: ...").
- The carriage's "colours swap": as item 6, the swap is about 0.3 N of a
  3.26 N scale with both cords at their 3.0 N pretension; the README
  says it is slight and how to read it.

Left for the owner, each with its reason:

- The Tab order (Bodies, View, the transport, the 3-D view, then the
  settings and the files, which sit top left on screen). Reordering it
  changes every keyboard path and the narrow layout's; not small. The
  track now sits in it after the plot's menu.
- The tree's three rows per example and the build's `scene/` folder:
  the tree shows what is on disk (N.2), the folder is `involve-examples`'
  output. Opened folders stay open by design (remembered, N.2).
- At 360 px: an open side panel leaves the view small with the triad on
  it; the mobile Bodies names cut with room; "Click" on touch. The
  narrow layout is N.6 part 1's ruling; the words are N.7's pass.
- Number formatting (over-precise times, "-0.0016019 deg", the offset
  box's digits): the standard digits are the strings the viewer always
  gave, which tests and the settings' "digits" rest on (round 1's
  reason). The shipped faults' "depth inf", "inside False": an event's
  values as `events.csv` gives them where the key is not one the viewer
  knows (round 1, item 3); the run is a golden run.
- The info box's "Playing:" line resizing it: the frame-rate read-out
  the audit's performance findings asked for; a fixed slot is a layout
  change.
- No 3-D mark for a `route_through_body` event: events in the 3-D view
  are outside this batch (Boundary).
- The shipped faults' scattered strokes at the home view: N.4's item 12.
- Three alike mesh detail levels on small meshes: round 1 ruled the menu
  should say so by reading alike.
- The event list's "nothing matches the filter" at the bottom and the
  long tree's last row at the panel's edge: normal scrolling.
- `involve check`'s "the start checks pass (path_invalid,
  guides_on_mesh)": the CLI's v1 wording, which `involve-examples`'
  `test_build.py` pins word for word; not the viewer.
- The frame rate (9.8-22 fps): this machine's software WebGL.

**A test fixed, not loosened.** `polish.spec.ts`'s motion test read the
camera's own direction (`view()`) right after a standard view's click
to check that the view is decided at the click. The camera points at
the end pose only until the first eased frame is drawn (frameView aims
the controls at the end pose before putting the camera back at its
start), so the line raced the renderer. The first gate lost the race
(|x| 0.437 against 0.99), and so did 2 of 4 runs on its own; with HEAD's
UI 6 of 6 passed, with this rung's style without the files panel's new
width 6 of 6, with it 2 of 4. Not slower: on the relay run the ease
took 321-344 ms with and 322-337 ms without, playback 20.0 and 19.7-20.0
fps. The check now reads the pose the camera eases to (`camera().pose`,
the view's own) and holds its direction along X to 1e-9 (was 0.99, which
the N.7 verifier had called weak); 8 of 8 passed. The race itself is in
the test; the app's behaviour (the ease, its landing exactly on the
pose, a step during it at once) is held by the same test as before.

Measured at the gate (below): golden and the 150 `v_reference`
responses unchanged (no Rust changed); vitest 22 files, 218 tests (210
before); e2e 113 (108 before; `walk2.spec.ts` adds 5); `involve-examples`
`python3 build.py` exit 0, no warning, pytest 88 passed, 1 skipped. The
VS Code extension's e2e not run: neither `vscode/` nor the theme
handling changed. Gate 1118 s, every step clean (the reference tier run
with `--no-fail-fast`, as round 1 suggested; `resources.rs`'s flake did
not recur); the first run, 1136 s, was clean but for the motion test
above. The version stays 1.1.0 (CHANGELOG's 1.1.0 section gains these
fixes); the tag is the owner's.


### 2026-11-12 - the closing walk-through, round 3: what it found and what was done

A fresh agent with the binary at 26cbf10, `involve-examples` and the
READMEs alone walked every example and every part of the viewer a third
time (`out/next/walk-3/`, 268 screenshots). Its five must-fix items,
the viewer's four held by `e2e/walk3.spec.ts` (4 tests, on the
counterweight, tackle and relay fixtures laid out as `involve-examples`
lays them, and a file that is not a run) and `src/walk3.test.ts` (10
vitest tests); each failure was first seen on the old binary (in the
walk-through's screenshots, and items 1-4 again in a probe under
`out/next/W.3/probe/`):

1. **The plot kept its numbers when the unit changed.** The values the
   strip draws are in the units shown, and were cached under the run,
   the quantity and the frames loaded, not the units: after Lengths =
   in the labels read the millimetres ("max 60.000 in"). The key now
   holds every unit and digits setting (`plot.ts` `seriesKey`), and
   the menu is made again when its options' words change, not only
   their keys (`menuKey`: it kept ", mm" and ", N"). Measured on the
   counterweight at its last frame: "max 60.000 mm / min -80.000 mm",
   value 60.000 mm, become "max 2.3622 in / min -3.1496 in", value
   2.3622 in, menu "plot Car: travel, in"; the rope's "max 42.8 N"
   becomes "max 9.62 lbf", every option of the menu in the new units.
   The test holds each number to the old one over 25.4 (or 4.448).
2. **Detail levels that draw alike.** The menu now offers only the
   levels that draw fewer faces than the finer ones (`info.ts`
   `levelFaces`, `offeredLevels`): relay "5,764 faces (full)" alone,
   tackle "12,536 faces (full) / 12,432 faces"; a level the settings
   ask for that draws what a finer one does is shown as that one
   (`shownLevel`), and the request is as asked, so nothing the server
   sees changed. Round 1 had ruled that alike levels should read alike;
   the walk-through found a menu of three identical choices confusing,
   and dropping the duplicates is the smaller thing a user meets. The
   settings name the levels "Full (the server's level)", "At most 40 %
   of full", "At most 10 % of full" (`detailSettingLabel`; a first try,
   "Each body at most 40 % of full", was cut in its menu and is now
   held whole at 100 and 130 % text), the help saying the share is
   each body's and a mesh under the cap is drawn whole. Three tests
   moved with the menu, none loosened: `walk.spec.ts`'s item 2 reads
   the level shown rather than an option by index (each level asked for
   still equals the info panel's count: tackle 12,536 / 12,536 /
   12,432, relay 5,764 three times); `audit.spec.ts`'s B-8 runs on
   tackle (copied into its root), whose menu offers two levels (relay's
   offers one), refusing the coarsest after the full one is drawn, the
   menu back at "0"; `polish.spec.ts`'s detail setting reads the level
   asked (`state().detail`, added to the hook) with the menu's value,
   since on the counterweight's small meshes the menu shows "full"
   whatever is asked; `app.spec.ts`'s frame-rate pass measures the
   levels offered.
3. **The Tab order.** Two causes. The 3-D view's element was first in
   the page, so the view came before the settings and the files, which
   came after the timeline: it is now after the View panel
   (`index.html`; its place on screen is the style's, and nothing paints
   differently: the panels stack by their z-index). And the first Tab
   after a run opened went to the Bodies panel because the file tree
   scrolled to the open run with `scrollIntoView`, which in Chromium
   moves the page's sequential-focus starting point to that row (seen
   in a probe: after `scrollIntoView` on the speed menu the next Tab
   went to the plot menu). The tree now scrolls its box by hand
   (`tree.ts` `nearestScroll`, tested). The order now, from a run
   opened by its address, 1400 px: settings, files (fold, refresh,
   filter, the tree's one stop), Bodies, View, the 3-D view, the
   transport, speed, plot, track; 360 px the same with the panels as
   strips. The "invisible BODY stop" is the browser's own: past the
   last control the focus leaves the page (headless Chromium reports
   `document.body`; a browser's address bar takes it), which is what
   lets a keyboard user leave the page and is not the page's to remove
   (WCAG 2.1.2, no keyboard trap). It now falls where a page ends,
   between the track and the settings, and the test holds it there and
   the next Tab back on the settings.
4. **The 400 hint.** The hint was by status alone, and a 400 is either
   a run id the server will not look up ("bad run id ...") or a request
   past its bounds ("... at most N"); the hint (`info.ts` `errorHint`,
   out of main.ts) now reads the detail: "The address names no run the
   server can look up: a run id is a root's number, a slash and the
   file's path under that root (as the files panel opens them). Pick a
   run from the files." A bound keeps "larger than its limits", a 414
   too. (An id past the server's 2 KiB bound never reaches the app: the
   server refuses the page's own address, as PROTOCOL.md says.) No Rust
   changed: the frozen 400 bodies stay.
5. **Colour words in the examples' READMEs** (`involve-examples`). The
   arm's ("the warmer colour"), the mast's ("the warmest ... the
   coolest") and the counterweight's ("the dark end of the scale") now
   name a cord by its place on the legend's tension bar (the right end
   the peak, in both themes), and say the two themes' bars differ.

Of the may-stand items, done as small and plainly right:

- Under an unreadable run's error page the View panel kept the run
  before's mesh detail and grid note, and the plot menu was an empty
  narrow box: the detail menu reads "-" (disabled), the grid note is
  empty (it was written only while a run was open), the plot menu
  "plot: nothing" (disabled). Held in `walk3.spec.ts` test 4; the next
  run fills them again.
- At "Larger (130 %)" the Files panel (364 px since round 2) peeked out
  beside the 340 px settings: the settings' width and label column grow
  with the text size (442 px at 130 %); at 100 % nothing moves.

Left for the owner, each with its reason:

- The shipped faults' specks at the home view: N.4's item 12 (the run
  is a golden run). The events list's last row at its scroll edge and
  "through/..." cut: normal scrolling and the row's title has it.
- Other selects clipped at 130 % (the View panel's mesh detail menu,
  "12,536 faces (fu"): round 1's reason (a layout pass at 130 % is not
  small); the option's title has the words.
- "inside False" in a `route_unwrap` event: a key the viewer does not
  know, shown as `events.csv` gives it (round 1, item 3; round 2).
- The tension scale's left label is the slack threshold, not 0: the
  legend as ruled at N.3 and N.4 (the slack swatch says so beside it).
- The plot's "limit" label over a spiking trace; the counterweight's
  buffer plot dominated by its 567 N landing spike (its README says
  so): the strip's range is the values', as ruled in round 1.
- Escape does not clear a body's read-out: round 1's reason (a new
  behaviour; Escape already closes the settings and clears the filter).
- `involve version`'s gpu line here: a local build's probe text, not
  the release binary's static "no probe".
- SwiftShader frame rate: nothing reported.

Measured at the gate (below): golden and the 150 `v_reference`
responses unchanged (no Rust changed); vitest 23 files, 228 tests (218
before; `walk3.test.ts` adds 10); e2e 117 (113 before; `walk3.spec.ts` adds 4); `involve-examples`
`python3 build.py` exit 0, no warning (its READMEs regenerated with
the new words), pytest 88 passed, 1 skipped. The VS Code extension's
e2e not run: neither `vscode/` nor the theme handling changed. Gate
1179 s, every step clean (the reference tier with `--no-fail-fast`:
every result ok, `every_v_response` and the golden digests ok), first
time. The version stays 1.1.0 (CHANGELOG's 1.1.0 section gains
these fixes); the tag is the owner's.

### 2026-11-12 - the closing walk-through, round 4: what it found and what was done

A fresh agent with the binary at 96e61b5, `involve-examples` and the
READMEs alone walked every example and every part of the viewer a fourth
time (`out/next/walk-4/`, 115 screenshots). Its three must-fix items are
held by `e2e/walk4.spec.ts` (6 tests, on the shipped capstan and faults,
run by the suite into its root as the README's first run does, and the
tackle fixture) and `src/walk4.test.ts` (15 vitest tests); each failure
was seen on the old binary in the walk-through's screenshots (07, 94,
99), and the tests' own preconditions hold the case (a cord within the
pick's reach of each marker's centre; the old list's 160 px cap):

1. **The middle of a marker chose nothing.** A cord is picked within
   HOVER_PIXELS (8) of its drawn centre line and always won over the
   body under the pointer; a cord's end is fixed at its body's anchor,
   which on a body drawn as a marker is the marker's centre, so the
   middle of the shipped capstan's M1 was the rope's and a click there
   (a click on a cord does nothing) chose nothing. Now (`src/pick.ts`,
   `pickWinner`) the body wins where the cord's segment ends on that
   body (a span's "end" node fixed to it) and the cord there lies behind
   the body's surface under the pointer by more than the cord's drawn
   radius (`viewer.ts` gives the cord's depth, radius and ends with its
   hit, `pickBodyHit` the body's depth); anywhere else the cord is named
   first, as before. (The first form used the pick's reach, the radius
   and 8 px at that depth, and was rejected at verification: see the
   second attempt below.)
   Measured: the walk-through's own steps (`involve view
   examples/capstan.isim`, 1400 x 860) put M1's middle at (689.8, 557.5)
   against its (689, 557); hovering there names M1 and a click reads
   it, as at each marker of the capstan served in a folder; the rope
   above the markers and on its wrap is still the rope and a click on it
   chooses nothing; all 18 points of the tackle's falls drawn over a part
   at frame 100 still name their cord. Two wider rules were tried first
   and dropped, each on a test it broke (both runs of the gate are under
   `out/next/W.4/`): "the pointer takes what it sees" (any body in front
   of the cord by more than its radius) gave the tackle's falls, in
   their sheaves' grooves behind the flanges, to the sheaves; with 8 px
   of depth added it still gave `rope.spec.ts`'s close-up of the relay's
   wrap ("on wrap 1 (Frame)", N.3) to the frame, and `app.spec.ts`'s r4
   cords, seen through its parts at 35 % opacity, to the parts. A wrap, a
   via and a drum are on their body by design and a cord there is what
   the pointer is for; the rule is held to the cord's own buried end. A
   cord whose nearest
   segment has no end (a wrap, a via, a drum, a cord drawn through its
   points) wins without the ray being cast, so its hover costs what it
   did (the raycast is the pick's dear part on r4: `features.spec.ts`'s
   F-3 measure).

   *Second attempt.* The verifier rejected the first form: with the
   pick's reach (the cord's radius and HOVER_PIXELS at that depth) the
   body won only where the marker was drawn more than about 8 px in
   radius. It measured, at each marker's centre: the capstan alone at
   1400 x 860, 13 px, cord depth 158.75 less reach 2.64 beyond the
   body's 155.25 (the body); on a phone at 360 x 740, 8 px, 226.80 less
   4.33 short of 223.24 (the rope: a tap on M1's middle named "rope span
   between end 0 (M1) and wrap 1 (Post)" and read nothing, so the
   README's first run failed there); in a folder at 1000 x 700, 9 px,
   the rope. HOVER_PIXELS is a tolerance across the screen for finding
   a thin cord and has no meaning in depth; the cord's end is fixed
   inside its own body, so wherever the ray meets that body in front of
   the cord by more than the cord's own thickness the pointer is on the
   body. The test is now `cord.depth - cord.radius > body.depth`
   (`pick.ts`; `viewer.ts` returns `radius`, the drawn radius alone, in
   place of `reach`). `walk4.spec.ts` test 1c holds it as the verifier
   met it: the capstan served alone at 360 x 740 with touch (radius
   0.565, depths 226.80 against 223.24 and 223.08 against 219.53),
   each marker's centre tapped: the tooltip names M1 or M2 and the
   read-out opens; and the capstan in a served folder at 1200 x 700
   (185.80 against 182.27, radius 0.544; first reach 3.80), hovered and
   clicked. Its precondition `theCase()` asserts that each point is on
   the canvas, that the cord's end is hidden in the marker by more than
   its radius, and that the first form's reach would have given it to
   the cord, so the case cannot pass vacuously. `walk4.test.ts` adds
   the phone's numbers (the first reach: the cord; the radius: the
   body). Unchanged: `rope.spec.ts`'s hover names (the relay's wrap),
   `app.spec.ts`'s r4 hover, the tackle's 18 of 18. Two things seen
   while measuring, left for the owner: in a served folder at
   1000 x 700 (also 1024 x 768, 1100 x 700) the home view puts the
   capstan's weights under the info panel (the home view frames the free
   space beside the side panels, not above the info panel; the
   verifier's 1000 x 700 point was under that panel, so 1200 x 700 is
   the test's window); and in the reference faults run at its home view
   (1400 x 860) the markers are about 2 px, smaller than the cords drawn
   through them (marker radius about 0.3 display units, the cords'
   0.38), so their middles name the cord: the cord there is what is
   drawn on top, and zooming in or the body's name in the list reaches
   the body.
2. **The events list's last row cut.** The list was capped at 160 px
   whatever the View panel had free. It now takes the panel's free
   height (`layout.ts`, `eventListCap`: its height now plus the panel's
   limit less what its content needs, never under the old 160), measured
   by `main.ts` in the frame after the panel's body changes size (a
   ResizeObserver; set in the observer's own callback it would be a loop
   the browser reports) and on a resize. The faults run at 1400 x 860:
   the list 202 px for its six rows, cap 329, neither it nor the panel
   scrolling (607 of 607 px). Where the panel is full (1400 x 560 with
   the section's rows open) the list keeps 160 px and the panel scrolls,
   as before; at 360 px the open panel is full too (list 160 of 202 px,
   the panel 25 px over): the two scroll, as they did.
3. **"depth inf".** The route monitor measures a span's depth in a part
   from the nearest face within 4 cord radii of each point it samples
   inside (`crates/monitors/src/route.rs`); a point with no face that
   near is deeper than it measures and the file says `inf`. The viewer
   now reads it as "depth over 4 cord radii (deep inside the part)" in
   the row, its title, the mark and the line under the track (`events.ts`
   `DEEP_WORDS`; the keys depth, deepest and worst, the server's string
   `inf` or a number); any other key's infinity stays as the file gives
   it. summary.md's "deepest inf mm" is an output file and keeps its
   bytes; `docs/outputs.md` (events.csv and summary.md) and the README's
   faults bullet now say what it means. One test moved, none loosened:
   `walk.test.ts` held `depth inf` as shown as given; it now holds that
   for another key (`gap inf`) and a depth that is not a number (`depth
   nan`), the infinite depth's words being `walk4.test.ts`'s.

Of the may-stand items, done as small and plainly right:

- With Grid set to Hidden the legend no longer says "Grid: one square is
  ... across" (`info.ts` `gridText` takes whether the grid is drawn;
  held in `walk4.spec.ts` test 4 and `walk4.test.ts`).

Left for the owner, each with its reason:

- At 360 px body names cut ("Carriag...") beside the opacity slider's
  full width, and the plot's trace over the "limit" label: a layout pass
  at 360 px is not small (round 1's reason); each name's title carries it
  whole on hover, the strip's range is the values' (ruled in round 1).
- The section's controls move a line when its description grows while
  the offset slider is in use: holding a line for words that are not
  always there leaves a gap the rest of the time; a choice, not a fix.
- Text cut short (the axis menu's "the view direction (take", the mesh
  detail's "2,844 faces (ful" at Larger text, lbf scale labels wrapping
  at the most digits): round 1's and round 3's reason (a layout pass at
  130 % and at the extreme settings is not small); a menu opened shows
  its options whole.
- Dark theme: the top of the tension ramp is pale cream, near-peak cords
  close to the stored swatch: the palettes were designed and measured at
  N.7 (loaded, slack, stored and background at least 19.2 apart,
  CIEDE2000); a new ramp is the owner's eye on a real screen.
- The legend's low end is 0.1 % of the peak, not 0: the slack threshold,
  as ruled at N.3 and N.4 (the slack swatch says so beside it).
- The shipped faults scene's scattered set-ups at the home view: N.4's
  item 12 (its run is a golden run).
- A served folder of `involve-examples` lists each example three times
  (the scene, the run and the unpacked scene its build leaves in `out/`):
  the tree shows what is there; it is that project's layout.
- Travel signs follow each slide's axis (a sinking load + in the shipped
  capstan, - in the examples'): the read-out's coordinate is the joint's
  own, as ruled at N.6 (F-1), and the README says so ("sinking reads as
  positive").
- About 3 s to the first frame and modest frame rates: SwiftShader.

Measured at the gate (`out/next/W.4/`): golden and the 150 `v_reference`
responses unchanged (no Rust changed); vitest 24 files, 242 tests (228
before; `walk4.test.ts` adds 14); e2e 122 (117 before; `walk4.spec.ts`
adds 5); `involve-examples` `python3 build.py` exit 0, no warning,
pytest 88 passed, 1 skipped (it did not change). The VS Code
extension's e2e not run: neither `vscode/` nor the theme handling
changed. Three gate runs: the first (`gate1.log`) failed two e2e tests
with the first, wider pick rule (item 1's account); the second, every
step clean (e2e 122 passed, 1474 s); the third, after the raycast was
skipped for a cord with no end, clean in fmt, clippy, the fast tier,
the release build and e2e (122 passed) but, with the host's load at
28-35 from outside this container (nothing of the gate's running
between steps), one frozen response answered 503 (the server's
RESPONSE_TIME, the mk2 drum's mesh at 50,000 faces) and vitest's
5,000-run tree took 51.6 ms against its 50; both passed when run again
(`ref5.log`: every result ok, `every_v_response` and the golden digests
ok; `vitest5.log`: 242 passed; a run between them, `ref4.log`, had the
descriptor test's timing fail under the same load). The same load put
`features.spec.ts`'s F-3 pick on r4 at a median of 14.6 ms (its bound
16; 2.3 ms in the first run). Gate 2040 s (the third run, loaded). The
version stays 1.1.0 (CHANGELOG's 1.1.0 section gains these fixes); the
tag is the owner's.

The second attempt's gate (`out/next/W.4/r2/gate.log`, one run, every
step clean, the host's load 21-26 from outside): fmt rc 0; clippy rc 0
(default and all features); the fast tier and the full tier rc 0, every
"test result: ok", `every_v_response ... ok` and
`the_golden_runs_are_the_golden_digests ... ok` (no Rust changed);
app and release build rc 0; vitest "Tests 243 passed (243)", 24 files;
e2e "123 passed (15.3m)" (`walk4.spec.ts` adds 1c); `involve-examples`
`python3 build.py` exit 0, no warning, "88 passed, 1 skipped" (it did
not change). Gate 1764 s.

### 2026-11-12 - the closing walk-through, round 5: what it found and what was done

A fresh agent with the binary at 54d73ba, `involve-examples` and the
READMEs alone walked every example and every part of the viewer a fifth
time (`out/next/walk-5/`, `out/next/walk5-result.json`). Its three
must-fix items are held by `e2e/walk5.spec.ts` (6 tests, on the shipped
faults run, run by the suite into its root as the README's first run
does, and the winch, relay and counterweight fixtures) and
`src/walk5.test.ts` (18 vitest tests); each was reproduced first in
headless Chromium on the old binary against the shipped faults run and
the fixtures run into a scratch root (`out/next/W.5/probe/`), and each
test's precondition holds the case it fixes:

1. **"inside False" and "in 0 deg, out 90.000 deg".** events.csv writes
   a flag as the Python reference did (`inside=False`; an output file,
   its bytes unchanged) and the server sends the word as the string it
   is; the app showed it as given. The app's event wording now puts a
   flag in words (`events.ts`, `flagOf`, `FLAG_WORDS`): the route
   monitor's `inside` (a neighbouring point on or inside the wrap's
   circle, `route.rs`) reads "no neighbouring point inside the circle"
   or "a neighbouring point inside the circle", any other flag "key:
   yes" or "key: no". An event's angle (a key ending `_deg`) is given to
   a thousandth of a degree with trailing zeros dropped (`units.ts`,
   `fmtAngle`): "in 0 deg, out 90 deg", "wrap -0.194 deg". Row, title,
   mark and the line under the track all come through `eventValueWords`.
   Held: `walk5.spec.ts` test 1 (no `True`/`False` and no ".000 deg" in
   any row, title or mark; the unwrap's words in its row, title and the
   line), `walk5.test.ts` "an event's flag and angles in words". One
   vitest line moved, none loosened: `walk.test.ts` held `inside true`
   as given for a key it did not know; that key is now worded, so the
   line holds another unknown word (`side left`) as given.
2. **Body names cut at 360 px.** In the narrow layout a body's row is a
   grid of two lines: its box, colour and name on the first, the name
   over the row's width; the opacity slider and percentage under the
   name (`style.css`, `body.narrow #bodyList`). The winch at 360 x 740:
   "Frame fixed", "Carriage slide", "Drum driven" whole (166 of 166
   px each), the slider 60 px or more, under its name, inside the panel.
   Held: `walk5.spec.ts` test 2 in both themes; its precondition puts the
   rows back on one line and sees names cut.
3. **The hovered frame swallowed its edges (dark).** The mark adds an
   emissive colour to a body's lighting; three.js adds it in linear
   light, so the relay's frame drawn at 79/255 grey came to 101/255 under
   #404040 - the dark theme's edge colour #666666 (102). The sheaves
   and slot the frame's edges draw vanished (the walk-through's "pale
   cords" were the sheave's edge circle and the spans over it). A marked
   body (hovered or chosen) now draws its edges in the theme's
   `markedEdges` (#c4c4c4 on black, #1b1e22 on white; `theme.ts`,
   `viewer.ts` `paintMark`, which also keeps the mark through a mesh or
   glyph made again and a theme change). `markHoldsEdges` measures it:
   the marked edges at least as far (CIEDE2000) from the marked surface
   as the edges from the unmarked one, and at least 15. Held:
   `walk5.spec.ts` test 3 (the relay at frame 130, the frame shown
   alone, the pixels its edges add counted with the edges on less off:
   dark 532 unhovered, 1122 hovered; light 158, 1070; with the old #666
   on the hovered dark frame -266, gone) and `walk5.test.ts` "a marked
   body's edges" (the emissive's arithmetic against the measured 101,
   103, 107; the old palette failing; both themes and marks).

Of the may-stand items, fixed as real and cheap, each held in
`walk5.spec.ts` and `walk5.test.ts`:

- **Times.** A time has as many decimals as the run's frame step needs
  (`units.ts`, `timeDecimals`, `frameStep`), at most the standard 3 in
  ms or 4 in s, the settings' digits on top: the shipped faults "t = 0
  ms / 200 ms" and its events "0 ms" .. "140 ms", the winch "t = 1.55 s
  / 3.09 s", the relay in ms "1300 ms". Every frame and every event (the
  monitors fire at frames) is a whole number of steps from the start; a
  run whose frames are not evenly spaced, or a step finer than the
  standard, keeps the standard.
- **Speed at rest.** The frames' positions and angles are float32
  (`decode.ts`); the winch's carriage 0.48 m up steps by 2^-25 m, and
  over its neighbours' 0.02 s that is the -0.0014901 mm/s it read. A
  speed no larger than one float32 step of the frames' largest
  magnitude (along a slide's axis, its components summed) over their
  time apart reads 0 (`readout.ts`, `rateFloor`, `f32Ulp`, `axisSum`);
  the read-out's number stays the files'. The relay settling
  (-0.0119 mm/s at about 0.1 m, sixteen steps) still reads.
- **A number whose rounding carries** keeps its figures: 999.996 reads
  "1000.0" beside "1500.0", not "1000.00" (`units.ts`, `fmtNumber`).
- **The track's right end.** Within 6 px of either end of the track (or
  the plot's strip) a press is that end's frame (`plot.ts`,
  `END_SNAP_PX`, `frameAtX`, now the track's too): the counterweight's
  541 frames are 2.5 px apart, and 2 px from the right gave frame 539.
  A run whose frames are wider than 12 px is as before.
- **Settings gives no sign it scrolls.** The Settings, Bodies and View
  panels show "more below" (a fade and a chevron, sticky at the panel's
  edge, no height of its own) while there is more of them below
  (`layout.ts`, `moreBelow`, watched on scroll and resize): the
  walk-through's 656 of 684 px, and the full View panel and Settings at
  360 px.
- **At 360 px the View panel covered the title.** It opens under the
  title (`top: var(--top-left)`), as the left panels do.
- **The bar grew when an event was chosen.** The line under the track
  is held while the run has events, with a hint until one is chosen ("6
  events: choose one in the Events list or on the track to go to its
  frame"; `events.ts`, `eventHint`), one line cut with its title whole
  in the wide layout: the faults run's bar and the View panel do not
  move as events are chosen. In the narrow layout the event still wraps
  (it is the only place it reads whole there) and the bar grows with it.

Left for the owner, each with its reason:

- Grid squares are not round numbers: the grid is a tenth of the
  model's size (F-5, ruled at N.6) and the legend gives its size; round
  squares are a grid sized per run in other steps, not small.
- The shipped faults scene is tiny at the home view and choosing an
  event marks nothing in 3-D: N.4's item 12 (its run is a golden run),
  and events marked in the 3-D view are outside this batch (Boundary).
- The route_through_body row's first line is cut (its title has it
  whole) and its values break after "segment 0,": each value is kept
  whole on its line (round 2) and the depth's words are longer than
  what is left of that line.
- At 130 % text the mesh detail select is clipped: rounds 1, 3 and 4's
  reason (a layout pass at the extreme settings is not small); the menu
  opened shows its options whole.
- Metres in exponent form under a thousandth ("-3.785e-4 m/s"): five
  significant figures that small fit only so; mm is the standard unit.
- The relay's hoist tension sawtooth: the run's data, as the solver
  wrote it.
- The served tree lists each example as iscene, isim and scene: the
  tree shows what is there; it is that project's layout (round 4's
  reason).
- About 31 fps at "every frame": SwiftShader on this machine.

Measured at the gate (`out/next/W.5/`, the script `gate.sh`, its tail
`gate_tail.sh`, the VS Code part `vscode.sh`): golden and the 150
`v_reference` responses unchanged (no Rust changed). The first run
(`g1/gate.log`): fmt rc 0; clippy rc 0 (default and all features); the
fast tier and the full tier rc 0, every "test result: ok",
`every_v_response ... ok` and `the_golden_runs_are_the_golden_digests
... ok`; app and release build rc 0 (679 s). Its later steps were given
a relative folder they could not write to after a `cd` and wrote
nothing, so they ran again from the same tree (`g1/gate_tail.log`):
vitest "Tests 261 passed (261)", 25 files; e2e "1 failed, 128 passed
(15.8m)": `polish.spec.ts`'s "each setting changes what it says" set
Time digits one fewer on a run already in ms whose 5 ms frames now
need no decimals, so one fewer read the same. The check now sets one
more (`"1"`, its comment says why): the setting is still seen to change
the clock, survive a reload and reset; nothing loosened. The second run
of the tail (`g2/gate_tail.log`, nothing else changed): e2e "129 passed
(15.2m)" (`walk5.spec.ts` adds 6); the VS Code extension's unit tests
"pass 4, fail 0, skipped 2" and its e2e PASS on the relay's `.isim` and
`.iscene`, the mast's `.isim` and the relay in a dark editor (run since
`theme.ts`'s palette changed); `involve-examples` `python3 build.py`
exit 0, no warning, "88 passed, 1 skipped" (it did not change); vitest
there failed one timing, the 5,000-run tree in 50.3 ms against its 50
with the host's load at 15-32 from outside this container (`tree.ts`
not touched), and passed run again (`g2/vitest2.log`: 39.5 ms, "Tests
261 passed (261)"). Gate 1655 s (679 s of the first run's steps and 976
s of the tail's). The version stays 1.1.0 (CHANGELOG's 1.1.0 section
gains these fixes); the tag is the owner's.

### 2026-11-13 - done: the closing walk-through accepted; tag `involve-v1.1.0`

**Who.** The session that ran rounds 1-4 stopped after walk 5 (not
empty) with its workflow's rounds spent. The owner handed the rest to
the main session ("take over, fix them and tag it"), which ran round 5
(above) and walk 6 in one workflow, an Opus builder, an independent
Opus verifier and a fresh stranger.

**Walk 6: empty.** The stranger, with the READMEs only, read every
example's claim in the viewer (tackle 100.01 against 50.006 mm; capstan
A 0, B -12.8, C -251 mm and its tension ratios; the counterweight's
buffer 1.54 N and top stops 770 mN; the arm's 60.49 / -29.83 deg; the
carriage's 119.98 mm; the winch's 243 mm and its turns; the faults'
events; the shipped five), saw round 5's fixes in place, and used
every part of the viewer, all 17 settings, both themes, 360 and 1920
px, emulated touch, reduced motion, the keyboard alone, Back, reload
and bad addresses. Nothing must be fixed. Its full result is
`out/next/walk6-result.json` (scratch), screenshots `out/next/walk-6/`.

**Accepted, by the main session in the owner's place, as the owner
asked; left for the next goal** (walk 6's nits, none broken or
blocking):

1. A mistyped page path (`/nosuchpage`) shows the server's raw JSON 404,
   not a page with a link back to the viewer.
2. At 360 px the open Files panel scrolls with no "more below" cue (the
   other panels have one).
3. The section's default-axis note on the mast says its slides "do not
   share one axis" though its stages slide in parallel; on the mast the
   default cut faces away from the home view (Flip shows it).
4. The tackle's mesh-detail menu offers a level 0.8 % smaller than full.
5. The clock's decimals follow the frame step, so "t = 0.0000 s /
   4.4000 s" on the arm: correct, odd-looking trailing zeros.
6. The capstan example's README says the extra turn on the post is not
   drawn; the viewer draws whole turns. The README is wrong
   (involve-examples' wording).
7. Settings > Up "+Y" on a Z-up scene gives a useless picture (as
   asked).
8. A "+" press zooms a long way with the 3-D view focused.
9. Recorded in earlier rounds and still so: the shipped faults scene
   is small with no event marked in 3-D; an event row breaks after
   "segment 0,"; the mesh-detail select clipped at 130 % text; the
   tackle's and hoist's tension sawtooth (the run's data).

With the deferred lines of the minimum list (the "N.5 passed" entry:
a ruler, a loop switch, two times side by side, image and table out,
an event's place marked in 3-D, orthographic) and N.3's open items
(an unwrapped wrap drawn straight; a via's fillet shorter than the
solver's length), these are the next goal's candidates.

**The stop condition, clause by clause.** N.0-N.7 passed, each with
its record entry (the ladder above); the closing walk-through's report
accepted (here); the version that carries them, 1.1.0, tagged:
`involve-v1.1.0` on the commit that adds this entry (local, not
pushed, lightweight as `involve-v0.2.0` and `involve-v1.0.0` are).

**`involve-v1.0.0` stays at 14d86dd** (owner asked that it be checked).
That is where V.9 put it: the commit the v1 release was built from,
twice to the byte, whose binary names `14d86ddcf6ab` in `involve
version`. Between it and this batch's start (caa10c4) `involve/`
changed only in words: 76ebf62 (README and examples/README nits after
the tag), the GOAL.md rename and a runtimes.csv line; no source. Moving
the tag would change the release's commit stamp and void its recorded
checksums for no change in the program, so it stays.

**The release** (`tools/release.sh involve-v1.1.0`, run twice into
separate folders after tagging) is recorded in the entry that follows.

### 2026-11-13 - the v1.1.0 release, built from the tag

`tools/release.sh involve-v1.1.0` run twice, into `out/v1.1/r1` and
`out/v1.1/r2` (scratch): the two `SHA256SUMS` are identical -

- x86-64 `29abaf168882ee81c12fafa1b1581017ce86e932ce1650de45d998592031a571`
  (5,303,592 bytes; 1.0.0's was 5,082,408),
- arm64 `3e97e2418d78b43d0e9969ae559834174999643dbdcce0dabc6a344ae3e04710`
  (4,335,976),
- examples `229dc2e05df8406e9b62445b3bed10012589d26950f5485287c5ced5931cd1e9`
  (54,102).

`involve version` on the x86-64 asset: `involve 1.1.0`, commit
`23d08f771943` (the tag), `gpu: none (static build, no probe)`. The
asset through the golden test (`INVOLVE_GOLDEN_BIN`, `--features
reference`): `the_golden_runs_are_the_golden_digests ... ok` - every
run's numbers are 1.0.0's. macOS and Windows remain CI's, unrun (no
remote), as at 1.0.0. The tag is local and not pushed.
