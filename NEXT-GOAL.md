# Involve - the next list (after v1.1)

**Status: a list, not a goal.** Collected 2026-11-13 from the v1.1
batch's record (`GOAL.md`, tag `involve-v1.1.0`): everything deferred,
left open or "left for the owner" there, plus the owner's own item
below. Nothing here is ruled or scheduled; the owner says when a batch
starts and what goes in it. Each line names where it came from in
`GOAL.md`'s design record so its reason can be read there.

## 1. The owner's item: panels are overlays; nothing but the user moves the view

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

### 1a. The layout, redone like VS Code (owner, 2026-11-13)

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

## 2. The physics viewer's minimum list: lines deferred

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

## 3. The model and the data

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

## 4. The viewer: smaller faults left standing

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

## 5. Examples and docs

- The capstan example's README says the extra turn on the post is not
  drawn; the viewer draws whole turns (walk 6).
- The shipped faults scene is specks at the home view (N.4's item 12,
  left as the smoke test's; its run is a golden run).
- "deepest inf mm" in `summary.md` (a golden output; the viewer words
  it, the file does not).

## 6. Release and machines

- macOS and Windows binaries: not wanted yet (owner, 2026-11-13: "don't
  worry about the builds for other operating systems yet"). CI's
  `release` job stays as written, unrun; no batch spends effort on it.
- Everything measured on SwiftShader: real-GPU frame rates, high-DPI
  crispness, real touch, Firefox and Safari, desktop VS Code and screen
  readers were not seen (N.5's "not covered").
- Flaky timings under host load: `tree.test.ts`'s 50 ms (twice),
  `resources.rs`'s descriptor read (once).
