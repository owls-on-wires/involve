# Involve - NEXT-GOAL: the viewer after v1

**Status: a draft for the owner, written 2026-11-11.** `GOAL.md` stays the
authority until v1 is done (V.9's stranger's run-through is still open).
This document is the next batch of work and takes over when v1 closes.
`GOAL.md` put "the viewer's features" after v1; this is that work.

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

## Boundary

**In this batch:**
- A general section tool (N.1).
- A file tree for runs, scenes and containers (N.2).
- Cords drawn as the solver models them: smooth tubes, arcs on wraps and
  rounded vias, the winding on a drum laid turn by turn and moving with it
  (N.3).

**Not in this batch (named, not dropped):**
- Plots of `tendon.npz` (joint positions, drives, stop forces, energy),
  the design check's findings in the 3-D view, body picking and read-outs,
  events marked in the 3-D view. Each is a later batch.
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
suite itself.

## Ladder

| Rung | Delivers | Pass |
|---|---|---|
| **N.1** | The section tool, general (details below) | Each criterion of *N.1* below; e2e on the fixture and on r4; the blade grep clean; golden and `v_reference` unchanged |
| **N.2** | The file tree (details below) | Each criterion of *N.2* below; e2e over a root of nested folders, a container, a scene alone and an unreadable run; the VS Code extension's e2e still passes |
| **N.3** | Cords as rope (details below) | Each criterion of *N.3* below; the frame rate on the largest run within 10 % of today's (`out/e2e/e2e.json`); the first-chunk budget holds; golden and `v_reference` unchanged |

Order: N.1 first (the owner's), then N.2 and N.3 in either order; they do
not depend on each other.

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
4. **Rung names.** `N.1`-`N.3` here; say if they should continue the V
   ladder instead.
5. **Process.** Default: builder and verifier per rung as in v1, three
   attempts, the record kept at the end of this file.

## Stop conditions

- **Done** when N.1-N.3 have passed, each with its record entry, and the
  version that carries them is tagged.
- **Stop and ask** if a rung needs a new output file or a change to an
  existing one; if a frozen viewer response would have to change; if
  drawing a cord faithfully needs a quantity no file holds (the record
  names it); if the frame-rate criterion cannot be met with the true
  shape.

## Risks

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
