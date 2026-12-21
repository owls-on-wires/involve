# The Involve viewer app

The web app `involve serve` shows: the bodies of a run in 3-D, the cords
coloured by tension, a play / scrub timeline over the frames with the
run's events on it, section cuts and per-body opacity, a tooltip with a
cord's tension under the pointer. View only: runs are made by `involve run`.

## Using the viewer

### The window

**The workbench shell.** The window is laid out as VS Code lays its own: a
header across the top ("Involve" and the server's version); an activity
bar at the far left with one outline icon per view - Files, Components,
View, Settings - each named in its tooltip and to a screen reader, the
active one marked by a bar on its left edge, the View's badged with the
run's event count; one side column beside the bar, the window's full
height, showing the active view; the 3-D view filling the rest; and the
player (the transport, the speed, the plot's menu, the clock and the
track) along the bottom, right of the column, as VS Code's terminal
panel sits right of its side bar. One view is shown at a time; pressing
the active view's icon closes the column. **Nothing but the user's own
view controls moves the 3-D view**: the column lies
over the view, the canvas is the grid's and never a panel's, so a view
opened, switched, closed or resized by its sash, a section folded, the
plot strip, the events' line, the read-out, the status line, the
tooltip or a change of mesh detail changes neither the canvas's size
nor the camera (the canvas, the camera and the picture are held to
that through all of them, at 1400, 1000 and 360 px in both themes).
The camera moves only by orbit, pan and zoom (pointer,
touch, keys), Reset view, the standard views and a run's first framing;
those fit the model into the part of the view the column and the dock
leave as they are at that moment, and that fit is kept when
a panel later opens or closes. The header, the activity bar and the
player are fixed chrome: their sizes depend on the window's width and
the text size alone. Over the view: the axis triad at its top right, the
status line docked to its top edge right of the column, and docked to
its bottom the run's card (bottom right: the run's name, time, counts
and peak, and the read-out of the body, cable or spring selected), the plot strip and the
events' line. Each view is a pane: its title in small capitals with its
actions (Files: collapse all, refresh; Settings: reset all), then
sections that fold by their header rows (Components: Bodies, Cables
and Springs; Camera,
Section, Display and Events), rows of about 22 px in 13 px type, flat
controls, 1-px borders, no gaps. The column's width is set by the sash
on its right edge (double-click: the default; it keeps a floor and
leaves the player its room) and kept in the browser
(`involve.shell.width`), as is the view a wide window last showed
(`involve.shell.view`; a page's first view is otherwise the files when
the server lists more than one item, else the bodies). In a
window under 1000 px wide (a VS Code editor pane, a
phone, a browser zoomed in) the column starts closed and opens over the
view down to the player, which then runs the width right of the bar
(at 360 px the column takes the whole width beside the bar, and under
480 px the player's speed and plot lists take a row of their own); made wide
again, the view last shown wide comes back. No text is
written down the screen anywhere. The colour roles (background, side bar,
border, focus, selection, the activity bar's, the badge's) are VS
Code's default Dark and Light themes';
inside the VS Code editor the theme is the editor's (light or dark,
passed in the address). Icons are drawn inline: nothing
is fetched.

### Files

The file view is a tree of what the server serves: its
roots at the top (each named by its folder, with as many parent folders
as tell two of the same name apart), then the folders on disk, then the
items - a run (a loose run is its folder, one item), a scene alone, a
container (`.isim`, `.iscene`, the extension in lower case only, as
the server reads one) - each with a kind mark (`run`, `scene`,
`isim`, `iscene`) and, for a run, its frames and duration. A folder that
holds nothing openable is not shown (the tree is made from `/api/runs`,
not from the disk). An unreadable item is greyed, the server's reason on
hover, and opens onto the error page. A click opens an item; the open
one is highlighted and its folders opened, also from a `?run=` address;
folders open and shut (a click on the name of a plain folder, or its
arrow), and which are open is remembered in the browser (`localStorage`;
roots start open, folders shut); the filter narrows the tree to the
items whose path or id holds every word typed, and their folders
(Escape clears it); "Refresh" asks for the list again (the server walks
its roots for every `/api/runs`) and keeps the open run as it is. From
the keyboard: Tab reaches the tree (one row takes the focus), Up and
Down move, Right opens a folder or steps in, Left shuts it or steps
out, Home and End, Enter or Space opens an item; those keys stay in the
tree. Its rows are VS Code's: a chevron icon, an indent guide per level
(shown while the pointer or the focus is in the tree), the open item
highlighted; "Collapse all" shuts every folder (remembered). While the
tree scrolls on below its edge it says "more below". A folder linked into a root
(a symbolic link) is not listed: the server walks its roots without
following links to folders (its root confinement needs that: every
file it reads must lie under a root once links are resolved); link the runs' files, or name the folder with another
`--root`.

### The 3-D view

**The view and the camera.** An event chosen (its row, its
mark on the track) is placed in 3-D while it stays chosen: the cord's
segment it names sleeved (a see-through tube over the span from that
route node, wider than the cord, drawn over everything), a node's arc
(a wrap, a via's fillet, a drum's turns) sleeved or, where nothing is
drawn round it, its point dotted, a particle's point dotted, and the
body it names boxed - not a node's own body, the arc saying where, nor
the body of the node a segment ran out at (`route_run_out`: the segment
sleeved alone). The
cord is found by the run's own cord names in `events.csv`'s `where`
(a run's events name their cord in `where`), its segment or node
by the row's value; the line under the view says in its title what is
marked. "Frame" at that line's end (or F) frames the chosen event: the
camera keeps the direction it looks from and centres the mark in the
part of the view no panel covers, its sphere filling it as the home view
fills it with the model. The sphere is the box of the place on the cord
when the event names one (the sleeved segment or arc: a cord run into a
body is framed on its span, not on the whole body, whose box stays
drawn), else of the body's box and the dot, never under 3 % of the
model; the shipped faults run's events, specks at home, are each framed
by it. Choosing an event moves nothing; framing is a view control, as
Reset view is. The body chosen is boxed in the theme's selection colour, over
everything (a small part was lost under the lightened surface alone); a
cable or a spring chosen is sleeved in that colour, over everything and
see-through, along its drawn line or coil, as wide as the event's sleeve
(so it shows on the hairline at the home view), the cord's tension
colour reading through it.
The View's Camera section has an **orthographic** box: the picture
without perspective, the same size at the target as the perspective
one, so the toggle moves nothing; Reset view and the standard views keep
it, and every pick, tooltip and the triad use the camera drawn. The
**Measure** section is a ruler: "distance" takes two clicks in the
view, "angle" three (the corner second); each point snaps to the
nearest body frame or cord point within 10 px on screen (a frame before
a cord's point; a closed cord's points each once), else to the body surface under the pointer, and is
named in the tooltip before the click; a point on a body follows the
body as the frames play. The reading is in the settings' length unit
(degrees for an angle), beside the last point in the view and under the
buttons, its parts along X, Y and Z in its title; "clear" lets the
points go, a mode pressed again puts the ruler away; while it is out a
click picks a point and chooses nothing, and lets nothing go. Escape
lets go, innermost first: inside the column it closes the column, as
before; elsewhere a measure's points, then the ruler, then what is
selected (a body, a cable or a spring, its popup with it), then the
column. A turn wound on a drum is picked as the turn
(its hover names it, "click: chooses Drum") while the pointer is on
the turn as drawn, and as the drum's surface off it; a click on either
chooses the drum. "+" and "-" zoom by a
tenth of the distance a press. A marker (a body with no mesh)
is never drawn under 4 px in radius: its size on screen is held as
the camera moves away, while the model's extent and framing use its
true size. The grid's square is the round length (1, 2 or 5 x 10^n in
the settings' length unit: mm, m or in) nearest a tenth of the model,
said in the legend. Settings' Up warns beside its menu when the axis
chosen is not the open run's gravity's ("This scene's gravity is along
-Z, not along Y: ..."). A reload of the page (and only a reload, not a
new tab or a link: the navigation's type) keeps the bodies, cords and
springs hidden, each body's opacity, the orthographic box and a camera the user moved, in the tab's
sessionStorage (`involve.view`);
the frame comes from the address as before. A mesh that came on a
retry after its load was framed is measured with the next Reset view or
standard view, and a load's measures that
move nothing the camera sees (a drum widened to the run's take-offs,
the section's range over the stroke) are made at once under a camera
the user has moved.

**What a click takes.** A click (or a tap) in the view takes what is
drawn nearest under the pointer, a body, a cable or a spring, and the
tooltip names the same thing before the click. What you see is what
you pick: a body at any opacity above 0 is drawn, so it takes the
click however faint it is. Lowering a part's opacity is for seeing
inside it; hiding it (its box in Components, or Hide in its popup) is
for reaching what is inside. A body hidden or at opacity 0, and a cord
or a spring hidden, are passed through as if they were not there. A
cord is thin, so it is found within a few pixels of its line, but only
where it is drawn in front of the surface under the pointer or on it: a
cord that lies behind a drawn surface by more than its own thickness
(seen through a faded part, a fall behind a sheave's flange, a cord's
end buried in the body it is fixed to) is that surface's, until the
part in front is hidden. A turn wound on a drum is the drum's: the
hover names the turn where the pointer is on it, and a click there, or
on the drum's surface off it, chooses the drum. A click on what is
chosen lets it go, and so does a click on the background, where no
body, cord or spring is drawn under the pointer (the grid is
background), as Escape does. A drag (an orbit, a pan) is not a click
and leaves the selection as it was; so do the ruler's clicks, and a
double-click, which fixes the point the view turns about (below).

**The popup.** A body, a cable or a spring chosen brings up a small
panel beside it, over the view and the panels, moving nothing. Chosen
by the mouse in the view, it sits up and to the right of the pointer
(the tooltip below and to the right stays clear of it); chosen by a
tap, it is centred above the tap, so the finger does not cover it, or
below where there is no room above. Chosen from its row in Components,
or by "Frame" on an event that names it, it sits beside the top-right
corner of a body's box on screen, or, for a cable or a spring, the
point of its line nearest the top-right corner of the part of it in
sight. Where its side would leave the part of the view
no panel covers, it goes to the other side or slides along, clear of
the read-out card where it can be, and it is always inside the view. It
follows its point as the part moves and the view turns, and is hidden
while the point is off the view. It holds the part's name; for a body,
its opacity slider and its show / hide box; for a cable or a spring,
its show / hide box alone (a cord has a thickness, not an opacity):
the controls its row has, the same state, so moving one moves the
other and a reload keeps them. Its **Hide** button hides the part and
lets the selection go (a hidden part is not seen, so it is not chosen;
its row's box shows it again). A cord hidden by the popup's own box
keeps the popup where it was, so the box can be ticked again. The
popup goes when the selection goes, by any of the ways above, and
comes back with the next one. The first Tab after it appears moves the
focus into it; each control is named for its part ("Weight opacity",
"show hoist", "Hide Weight"), later Tabs go on through the page, and
Escape in it closes it and lets the selection go, the focus going back
to where it was.

### Playback and export

**Playback, comparison and export.** The player has two toggles after the
transport: **loop** (L), which takes playback from the last frame back to
the first and on, and **pin** (P), which pins the frame shown. A pinned
frame's bodies stay drawn as a ghost (each body's mesh, marker and
glyphs at the pinned frame's pose, in its own colour, see-through and
writing no depth, cut by the section) with the frame shown; its place is
a dashed mark on the track and across the plot's strip; the chosen
body's read-out adds the pinned frame's travel or angle, speed, drive
and stop forces beside the frame shown's, with the difference (now minus
pinned, signed), and the plot a line under its value: "pinned frame 0:
4.62 N, difference +2.10 N". The pin pressed on another frame moves the
pin there; pressed on its own frame it lets go. The View's title has an
**Export** action (the download icon) that shows the Export section:
**the picture** - the 3-D view as a PNG at the window's size or 2, 3 or 4
times it (a multiple offered only where the GPU can draw it and under
8192 x 6144 pixels), from the camera as it is, the frame shown, with or
without the panels over the view (the axes, the run's card and read-out,
the plot, the event's line, drawn from the page's layout), the canvas put
back as it was; and **the table** - the plotted quantity, or every
body's read-out (each moving body's travel or angle and speed, each
drive and each stop's force), over the run as CSV, a row a frame: the
time in the clock's unit, the frame, a column a quantity named with the
settings' unit ("Car: travel (mm)", "stop end: force (lbf)"), each value
the files' own converted to it and written in full (the shortest decimal
that reads back to the same double), a frame not loaded yet an empty
cell; RFC 4180's quoting and CRLF lines. The clock drops the zeros a time ends in ("t = 0.5 s / 4.4 s", held at its
width so "frame" does not move); lengths under a thousandth of the unit
are plain decimals, not exponent form; the legend's scale runs from 0
(slack up to its threshold) to "peak", its title one line; the plot's
limit label sits at the end and on the side of its line the trace leaves
clear; an event's row wraps its first line rather
than cutting it and puts its short values before its long ones; the plot reads "tension, the largest along it" and the
tooltip "the largest along this cable now"; a mesh level drawing within
a tenth of a finer one is not offered and, asked for, draws that one; the run's card counts the points drawn; the
section's default axis for parallel slides side by side is the world
axis they share; where a wrap's coils overlap on screen the pointer
reads the coil in front, and says "the front one of 3 under the
pointer"; a folder holding one run and the scenes it
was made from (an example's `.isim`, `.iscene` and unpacked `scene/`) is
one item that opens the run, the scenes its parts; a ruler's reading is
kept inside the view; an address the server does not have is a page
with a link back to the viewer.

### Keys, pointer and touch

**Keys and the camera.** In
a narrow column (a narrow window, or the sash at under 260 px) a body's
row is on two lines, its name whole above its opacity slider;
under 640 px the player puts the clock on a line of its own, at a height
that is still its own, so nothing scrolls sideways and the time is
always on screen. The home view fits the model into the largest part of
the view no panel covers (the camera's picture centred there), when the
user asks for it (above). Keys go to what has the
focus: a slider takes its arrows, Home, End and the page keys; a
checkbox Space (Enter leaves it as it is); a button Space and Enter; a
field or a menu every key;
anything else (the page, the timeline) gives Space to play and pause,
Left and Right to step a frame (Shift: 10), Home and End to the ends.
Tab runs as the page reads: the activity bar first (one stop, a
toolbar: the arrows move between its icons, Home and End to the ends,
Enter or Space shows a view or closes the column), the
view shown in the column, the 3-D view, the read-out's button, the
transport and the timeline's track, then the browser's own stop (its
address bar) before the first again. Escape closes the column from
anywhere on the page (the focus, if it was in the column, back to the
view's icon), unless a control takes it first (the filter clears its
words); outside the column it first lets go a measure, the
ruler and what is selected, with its popup (above). While a popup is
open the first Tab goes into it, and Escape there closes it and lets
the selection go (above). The timeline's track is a slider in
the Tab order (after the plot's menu): focused, it takes those keys and Up and Down as well, and Page
Up and Page Down go a tenth of the run; its aria value is
the frame.
A drag turns the view, a right-drag moves it sideways, and the wheel or
a pinch zooms toward the place under the pointer (OrbitControls'
`zoomToCursor`: point at a part and scroll to close in on it; a
middle-button drag zooms straight ahead, toward the point the view looks
at, as three r160 reads that drag's pointer wrongly); Settings' Mouse
chooses which button does what (below). A pan or a zoom toward the
pointer started over a body or a cord takes its depth from it, as the
pointer's read-out finds it (the grab; Blender's Auto Depth, the
grab-pan of Onshape and Fusion 360): a drag keeps the point it grabbed
under the pointer, however far behind the point the view looks at it
lies, and each step of the wheel or a pinch closes the distance to it
by the step, so a part far behind that point is reached. A middle-button
drag started over one still zooms straight ahead, but closes on that
part's depth at the drag's rate rather than on the point the view looks
at, so it does not crawl after a deep zoom either. Over empty
space, and in the orthographic view (where every depth moves alike),
they go by the point the view looks at, as before. A double-click (or a double tap)
on a body or a cord fixes the point the view turns about under the
pointer, on what is drawn in front there, as the pointer's read-out
names it (a body's surface; a cord at its depth), without moving the
view; every orbit after it, by the mouse, a finger or the arrow keys,
turns the view about that point, which stays where it is on the screen,
and a ring marks it while the view turns. A double-click on empty space,
or Reset view, puts it back at the model's centre, where a run opens with
it: a pan moves the point the view looks at, not the point it turns
about. The point is fixed in the world: a body that moves on as the
frames play leaves it behind, and a new run puts it back at the model's
centre. A drag between two clicks makes them two clicks, not a double
one. A click is a press that does not move: one that moves is a
drag, which turns or moves the view and neither chooses nor lets go.
A click on a part chooses it and brings up its popup up and to the
right of the pointer; a click on the background lets the selection
go. One click of the wheel is one step, 0.95
of the distance, on every screen: the wheel's delta is read as notches
by its mode (100 px, 3 lines or a page) in Involve's
copy of OrbitControls, since three r160 divided it by
the device pixel ratio as an integer and a window at a ratio under 1 (an
editor's webview zoomed out, a browser at 90 %) jumped to the zoom's
bound at one click. The 3-D view takes the focus by Tab (a
click on it takes the focus off any control, so the arrows step the
frame after a mouse orbit): there
the arrows orbit the camera, Shift and an arrow pans, + and - (or Page
Up and Page Down) zoom; Space, Home and End stay the timeline's. Every control shows a
focus ring; each show / hide box is named by its body or cord; the
events in the list are buttons. The zoom is bounded both ways by the
model's size (in to 1/200 of it, out to twenty home distances), the
wheel, a pinch, a middle-drag and the keys alike; at the inner bound
each of them carries the point the view looks at forward, so zooming in
never stops dead (until 1.7.0 only the keys did: the wheel sat still
there) and goes on through a surface at the bound's step. Every cord
and every spring's wire is drawn at its true diameter, at any distance
(until 1.7.0 a thin cord was widened to a least width on screen, so
it was drawn wider than it is). Where a tube would be under 2 px across on screen, a hairline
1.5 px wide runs along its centre line in its colour, so the colour
still reads at the home view and nothing claims a size. The hairline
is decided a segment at a time, at the segment's own depth, and goes
where the tube is wider. The View's cable width reads "drawn N× its
diameter", 1× by default. It widens the cables and the springs' wire
together, and whenever it is not 1× the card's Cables and Springs lines
and the tooltips say so. On a touch screen a tap on a cord or a body shows its tooltip
until the next tap in the view, and a press anywhere else (the
timeline, a panel) lets it go; the tap chooses the part, as a click
does, and its popup comes up centred above the tap point, or below it
where there is no room above; a tap on the background lets the
selection go; the controls are at
least 32 px tall. The tooltip is opaque: a panel's words never show
through it. The address (`?run=ID&frame=N`) is
written while playing too (at most once a second); a frame that is not
a whole number opens the nearest one, anything else frame 0; a run
opened from the tree adds a history entry, so Back and Forward move
between runs. A frame chunk or a mesh that failed because the server
was away or busy is asked for again, at 0.5 s and doubling to 8 s;
one the server refused is not. A scrub ahead of the frames loaded
shows a dashed playhead where it went and the clock names the frame.
The mesh detail menu names each level by the faces it draws for the
run, all bodies together (each body's mesh at no more than the level's
cap), which is what the run's card then counts drawn; it
offers only the levels that draw differently (on a
run whose meshes are all under the caps, the full level alone), and a
level the settings ask for that draws what a finer one does is shown as
that one. A
change of mesh detail counts the meshes in ("2 of 5 in") and keeps
those drawn until theirs arrive; one that does not come is marked in
the body list, and if none came the menu goes back to the level drawn.
It leaves the camera exactly where it was: the run's framing
is made once, when the run's first meshes are all in - or, if a level
was picked before they were, when that level's meshes are.

When the view is framed is one rule: the
camera is framed when the user asks (Reset view, a standard view,
Settings' Up, a run opened), and otherwise only for the run's own
framing - on its meshes, then over its whole stroke once the last frame
chunk is in - and only while the camera is as the app left it. Once
you have orbited, panned or zoomed, nothing that loads, completes or
reloads moves the model or the camera; a framing still owed then (the
whole stroke came in after your orbit) is made by your next Reset view
or standard view.

### What is shown

**What the page tells you:**

- A body's read-out: click a body (or tap it, or its name in the
  list, by mouse or Enter) and the read-out under the run's card reads,
  at the frame shown,
  its travel from frame 0 (a slide, mm) or angle (a hinge, deg), its
  speed (the neighbouring frames' difference; at the run's first and
  last frames the solver's own rate, `tendon.npz`'s `v`), its drive's force or
  torque and the force at each of its stops (from `tendon.npz`, through
  `/api/turns?joints=1`; a particle run says they are in no file the
  viewer reads; a run whose file the server refuses the joints of, a
  scene edited after its run, says they were not read, and its cords
  are still laid from their turns). The x button, the name again, a
  click on the body again or on the background, or Escape lets it go.
  What a click takes is the body drawn in front, at any opacity above
  0; hide it to reach a part inside (above).
- A cable's or a spring's read-out: since 1.7.0 a cable and a spring
  are selected as a body is - a click (or a tap) on it in the view or on
  its name in the Components view chooses it, and a second click, a
  click on the background, the x button or Escape lets it go; a turn
  wound on a drum still chooses the drum, and a cord behind a drawn
  surface is the surface's until that part is hidden. Each brings up
  its popup, as a body does (above). Its row is highlighted and the card reads it at the frame shown:
  a cord's tension, the most along it (the number its row's peak and the
  plot take; "slack" where the tension colours read it so), its overload
  limit and the share of it now, and its length (the laid rope's, with
  what the line does not draw, and the part wound on drums named); a
  spring's force (`tendon.npz`'s `spring_force`; where the run's series
  is not read, k (L - L0) from the length drawn, said so), its length
  and its k and rest length. A scene alone gives the lengths as laid
  and says a cord has no tension; a spring with a rest length gets
  k (L - L0) at the lay, said so, and one without says it has no force. The plot shows the cord's tension
  or the spring's force while it is chosen, unless a quantity was chosen
  from the menu (that is kept), and goes back to nothing when it is let
  go; so the CSV export's "the plotted quantity" is it, and the
  read-out table adds its columns after the bodies'. A pinned frame
  gives its values now, pinned and the difference. Whichever way it was
  chosen - in the view, on its row, or by "Frame" on an event that names
  it (a cord's event, a spring's `spring_travel`) - its section in the
  Components view is unfolded and the column scrolled the least distance
  that shows its row; the column is not opened for it (opened later, it
  shows the row), and neither the page nor the 3-D view moves. A
  double-click (or a double tap) fixes the pivot and selects nothing.
- Serial joints: a body whose joint is on another body (the
  scene's `parent`) is drawn from the frames as any body is, since the
  frames carry every body's pose in the world (PROTOCOL.md): the view
  composes nothing. The app asks `/api/run?chain=1` for each body's
  parent; the Components view and the read-out's title say "hinge on Upper",
  and the read-out's coordinate is the joint's own on its parent: a
  hinge's the frame's `angle`, as before, and a slide's its travel along
  its axis in its parent's frame from the scene pose ("travel on Arm",
  tendon.npz's `q`), where a slide on
  the world reads its travel from frame 0 along its world axis. The plot,
  the pinned frame's lines and the table take the same number.
- Absent: what the read-out cannot show because no file a run writes
  holds it (the viewer adds no field to an output file for itself). A
  particle run's drive on a slide, `drive`, and its stops' forces,
  `stop_force`: they are `tendon.npz`'s, which a particle run does not
  write, and its `trajectory.npz` has neither (the read-out says "in no
  file the viewer reads (a particle run)"). A run's motor
  current, `motor_current`, for a motor with no `current` line:
  `trajectory.npz` has the field but every value is NaN. Held in a file
  but not read by the viewer, so not absent: a motor's current where it
  declares its line (`trajectory.npz`'s `motor_current`; its
  `motor_current` and `motor_stall` events are in the Events list), a
  particle run's hinge torque (`trajectory.npz`'s `motor_torque`) and a
  run's own speeds between its first and last frames
  (`tendon.npz`'s `v`; the read-out's speed there is the frames'
  difference).
- A plot: the menu beside the speed plots one quantity over the
  run in a strip under the timeline (a cord's tension, the most along
  it; each spring's force, in the settings' force, and its length, in
  the settings' length; each coupling's torque or force, its d and its
  loss in J; each pin's reaction along each of its two normals and a
  slot's along its one, in the settings' force; each joint spring's
  moment (a force on a slide or a screw) and its joint's coordinate;
  each screw's turn, in turns, and its friction torque; each contact's
  normal force and friction (the size of its friction force), in the
  settings' force, and its gap, in the settings' length; each law's
  force on its follower (a moment where the follower turns on a hinge),
  its gap in the follower's coordinate and its friction, in the
  settings' force; each force law's force along its line (a pull
  positive, a bumper's push negative), in the settings' force, and its
  length (a magnet's gap), in the settings' length; each body's joint reaction, where the run wrote it
  (`tendon.npz`'s `reaction_force` and `reaction_moment`, 1.17.0), its
  force and its moment each at its size (the world vector's length:
  the vector turns with the bodies, so no one component says what the
  pin carries), in the settings' force and torque, a column each in the
  read-out table with every body's (a fixed body's too); a body's travel
  (a screw's too), angle or speed; each coordinate of a ball, a
  cylindrical joint, a universal or a free body and its rate, in degrees
  for a turn and the settings' length for a travel; a drive (on a body
  of several coordinates, a drive on each, named by its coordinate); a
  stop's force), its
  least and most at the side; the playhead is the timeline's, the
  pointer on the strip reads the value at its frame, and a press or a
  tap goes there.
- A value under a
  millionth of its quantity's size in the run reads 0 in the read-out
  and the plot (the size never less than the
  model's, the run's span or its largest force), so the solver's
  residue (a drum at rest, a stop let go) is not shown as "-1.14e-21
  mN". An event's values are named and in the settings' units in its
  row, and a click on the event or its mark writes it
  under the view (until the frame moves away), on a line held there
  while the run has events (its hint, "6 events: choose one ...", until
  one is chosen), so the bar does not grow; a depth the route
  monitor gives as `inf` reads "over 4 cord radii (deep inside the
  part)"; a flag (`inside=False`, as events.csv writes it)
  reads in words ("no neighbouring point inside the circle"; another
  flag "key: yes" or "no"), a segment run out as a sentence first
  ("cord slips's segment 1 ran out at node 1", then its span, length
  and rest), and an angle to a thousandth of a degree,
  trailing zeros dropped ("in 0 deg, out 90 deg"); the events list takes the View panel's free height
  (at least 160 px); a cord with a break
  load gives its overload limit (break load over safety factor) in its
  row, and its tension's plot draws that limit, dashed, across it; a
  spring's length plot draws its travel the same way (its `min_length`
  and `max_length`, where the scene gives them, what `spring_travel`
  judges), and its force plot none, as no rating judges it; a
  coupling's d plot draws its backlash's two edges the same way.
- A time is given as many decimals as the run's frame step
  needs, at most the standard 3 in ms or 4 in s ("250 ms", "0.54 s"),
  the settings' digits on
  top; a speed no larger than one float32 step of the frames' positions
  over their time apart reads 0 (the
  frames are float32, and a carriage at rest read "-0.0014901 mm/s");
  a press within 6 px of either end of the track or the plot's strip is
  that end's frame; a number whose
  rounding carries into another digit keeps its figures ("1000.0 mm/s",
  not "1000.00"); the Files, Settings, Components
  and View views say "more below" at the column's edge while they scroll on.
- A body under the pointer: lit (its edges in the theme's marked
  colour, lighter on black and darker on white, so the lit face does
  not swallow them), its name and kind in the tooltip
  (a body with no mesh, drawn from the scene, says so), and where the
  run wrote the joints' reactions (1.17.0: a run with a chained body or
  a pin) its joint's reaction at the frame shown, the size of the force
  its parent (or the world) exerts on it through its joint and of that
  force's moment about the joint's point ("its joint's reaction: force
  ..., moment ...", in the settings' force and its torque; a fixed
  body's is what holds it to the world), and its row in
  the list marked; a row hovered or focused lights its body; a cord
  under the pointer is named first where it is drawn in front of the
  body's surface or on it; where it lies behind that surface by more
  than its drawn radius (the cord's end buried in the body it is fixed
  to, or a cord seen through a faded part) the body is named, as a
  click would take it (the middle of a marker a cord's end sits in is the
  body's, to hover, to click and to tap, at any size it is drawn).
- Standard views: the buttons "along -X", "along -Y", "along -Z"
  look along each world axis at the home distance, the model fitted in
  the part of the window no panel covers (the view along gravity is
  tilted a milliradian off it, so the screen's up stays defined).
- Orientation: the world's X, Y and Z and gravity's direction (g)
  drawn at the view's lower right corner as the camera turns (an axis
  toward or away from the eye a dot or a ring), and the legend says the
  size of one grid square.

A body with no mesh is drawn from its scene:
a wrap or drum on it as a see-through cylinder with a dashed outline at
the node's radius (a drum spans the cord wound on it, and its anchor's
line is solid, so it is seen to turn), a cord's end as a knot, a hole
as a ring, a moving body as a marker at its centre of mass - each sized
to its mechanism (the bodies its cords join), not to the whole scene.
Where the scene says how a sheave or a drum is drawn, it is drawn so: a
wrap's `width` is its sheave's width along its axis (otherwise its
radius, and never under 4 cord diameters), a drum's `length` its
barrel's length about the middle of the cord wound on it (and the barrel
is then not widened to the run's take-offs: it is the scene's part), and
each one's `color` its colour (its body's otherwise). The pointer on the
body, and its read-out, then name them ("sheave of hoist: width 8.00 mm,
colour #4682b4, the scene's").
A body the scene gives a `shape` (1.23.0) is drawn as that solid where
it has no mesh to draw: a `box` of its three sides, or a `cylinder` of
its radius and of its length along its own z, in the body's frame,
placed and turned by its `offset`, in the body's colour. It is drawn as
a mesh is, not as the glyphs above: lit under the pointer, chosen by a
click anywhere on it, boxed when chosen, cut by the section, fitted by
the home view and Reset view, and shown, hidden and faded by its body's
row, with no marker, knot or see-through sheave drawn on it (the part
shows them). Its tooltip and its row say what it is ("Car: slide (no
mesh: drawn as its shape, a box 30.00 x 30.00 x 80.00 mm)"). A body
with a mesh is drawn as its mesh, and one whose shape this viewer does
not know (a later release's) as if it gave none. "Parts drawn: as the
rule sizes" keeps it, as it keeps a mesh: the shape is the part, not a
size the rule would choose.
A scene alone draws its cords as laid; a run whose cords never carry
load says so in the legend instead of showing a scale.

A linear spring (the scene's `springs`, 1.6.0) is drawn as a
coil between its two ends, in a magenta no cord is drawn in: each end
where its body's pose puts it (a world end fixed), the coil laid again
at every frame, so it is seen to stretch and close. The coil is drawn
with the scene's `diameter` (its outside), `wire_diameter` and `turns`
where the scene gives them (1.7.0). Its pitch is its length now over
its turns, and its end turns close onto the attachment points, the
radius tapering to the axis over the last half turn the way an
extension spring's hook does, with no straight leg. A size the scene
does not give is the viewer's: a diameter of 1 % of the scene's size
(the model's largest extent, the same for every spring and whatever
its length at the lay), a wire of an eighth of that, and 8 turns. The
pointer on its line names it: its stiffness and its length now, and its
force k (L - L0) where its rest length is known ("stretched" or
"compressed"), and when its length is past the travel the scene gives
it. It also names the coil's sizes, and whether they are the scene's or
the viewer's ("the viewer's size: the scene gives none"). A spring on a
hidden body is hidden with it. The side column, Components (1.7.0's
title for 1.6.0's "Bodies and cables"), lists the springs after the
cables, as it lists a cord: a count, and a row a spring with its show /
hide box, its name and stiffness, and in its title its ends, damping,
rest length and travel. The pointer (or the keyboard's focus) on a
spring's row draws its coil marked (its colour moved away from the
background, lighter on the dark theme and darker on the light, until it
is as far from an unmarked coil's as the palette holds two cord colours
apart), and the pointer
on a coil in the view marks its row. A spring hidden from its row is
neither drawn nor picked, is kept hidden by a reload as a cord is, and
the run's card counts the springs shown as it counts the cables
("Springs: 2 (1 of 2 shown)"; no line for a run without a spring). The server sends the springs with the
nodes (`/api/nodes?springs=1`); an older server refuses the parameter
and the app draws the cords without them (the Springs section then
says none).

A coupling (the scene's `couplings`, 1.12.0: two gears, a rack
and its pinion, a worm and its wheel) is drawn as its pitch circles: on
each hinge a circle about its axis, on a rack's slide its pitch line
along the slide, each placed by its body's pose at every frame, so the
circles turn and the line slides with their bodies, and the circles
meet where the teeth mesh. Each circle carries one spoke, from its
centre toward the other body at the lay, so its turning shows; a rack's
line is drawn 1 turn of its pinion long and carries 12 ticks. The lines
are 2 px wide at any zoom, in a brass no cord is drawn in, or in the
scene's `color` where it gives one. A circle's
radius is the scene's `pitch_radius_a` or `pitch_radius_b`, given to
derive the ratio or drawn beside a typed `ratio` (the ratio then rules
the motion, the radii only the drawing); a coupling
given by a typed `ratio` alone has none, and the viewer draws one: a rack's
pinion at the ratio itself (metres of rack a radian, exact), the other
gear of a pair from the one given by the ratio, a pair given neither by
splitting the distance between their centres at the lay by the ratio
(an external mesh meeting on the line of centres), and two gears on one
axis at 2 % of the scene's size. A worm's circles drawn so are a
drawing (a worm's ratio is its lead, not a quotient of radii). The
pointer on its lines names it: its bodies, its ratio and efficiency,
the torque it carries at the frame shown (a force, on a slide), its band
state (meshed, with no backlash; in its backlash, the teeth apart and
nothing carried; or at the upper or lower edge, the teeth touching), and
its radii and whose they are.

Where the scene says how its gears look, each hinge's side is drawn as a
gear. Its `teeth_a` or `teeth_b` draw a tooth outline round its pitch
circle: that many teeth of one module (twice the pitch radius over the
teeth), each reaching one module past the circle and 1.25 modules
inside it, the first gear's tooth on its spoke and the second's gap on
its own, so the pair is seen to mesh (a drawing of the count, not of the
tooth's form; on axes that cross, a worm and its wheel, the teeth are not
drawn and the pointer says so). Its `face_width` draws the circle, the
spoke and the teeth on both faces of the gear that far apart along its
axis, joined by 8 lines along it (a rack's line and ticks on both faces,
across its slide). The pointer on it, its read-out and its row's title
name what the scene gives ("drawn as gears, the scene's: teeth 20 on
Pinion and 40 on Wheel, face width 6.00 mm"). Components lists the couplings after the
springs, their peer: a count, and a row a coupling with its show / hide
box, its name and ratio, and in its title its bodies and joints,
efficiency and backlash; the pointer on a row marks its lines, and on
its lines its row. A coupling hidden from its row is neither drawn nor
picked, is kept hidden by a reload, and the run's card counts the
couplings shown ("Couplings: 2 (1 of 2 shown)"). A click on its lines,
or on its row's name, selects it as a spring is selected: its lines
drawn again over everything in the selection's colour, its read-out on
the card (what it carries, its d and band state, its loss since t = 0,
its ratio and efficiency), its popup with show and hide, and its force
or torque the plot's quantity. A `coupling_band` event (a reversal
crossing the backlash) selects its coupling at Frame, its dot drawn
where the teeth mesh at the frame shown. A side on a hidden body is
hidden with it. The lines are drawn over the bodies, as the marks are
(a pitch circle lies in its gear's own plane, inside the gear's mesh or
marker), and are picked in front of them.
The server sends the couplings with the nodes (`/api/nodes?couplings=1`)
and their series with the turns (`/api/turns?couplings=1`); an older
server refuses the parameter and the app draws the rest without them
(the Couplings section then says none).

A pin (the scene's `pins`, 1.13.0: the joint that closes a
loop of parts, a four-bar's coupler to its rocker, a crank and slider's
rod to its slider) is drawn as a short pin along its axis at the joined
point, laid from its first body's (`body_a`'s) pose at every frame, so
it turns and moves with that part; the second body's point meets it, as
the solver closes the loop. A slot (`slots`) is drawn as its
line on its slotted body (`body_b`), moving with it, and the point that
rides it as a pin on the other body, so the point is seen to slide along
the line. A pin is drawn at the scene's `diameter`, or 1 % of the
scene's size across where it gives none, and 3 of its
diameters long, never under 4 px in radius on screen, and a slot's line
50 % of the scene's size long, centred where the point rides it at the
lay, in a colour no cord, spring or coupling is drawn in. A slot whose
`diameter` the scene gives is drawn as its two walls that far apart
across its line, its riding pin at that diameter between them; the
pointer on it, its read-out and its row's title then name the diameter. The pointer on
a pin or a slot's line names it: what it joins and its axis, the
reaction it holds its loop closed with at the frame shown (its size on
the first body, the second taking its negative) and that force's
components along the pin's two normals (a slot's one, along its
normal). Components lists the pins and slots after the couplings, the
springs' peers: a count, and a row each, the pins first, with its
show / hide box, its name and kind, and in its title its bodies, points
and axis; the pointer on a row marks its pin, and on its pin its row. A
pin hidden from its row is neither drawn nor picked, is kept hidden by a
reload, and the run's card counts the pins shown ("Pins: 2 (1 of 2
shown)"). A click on its pin, or on its row's name, selects it as a
spring is selected: a see-through pin drawn about it over everything in
the selection's colour, its read-out on the card (the reaction's size
and components), its popup with show and hide, and the reaction's first
component the plot's quantity. A `loop_singular` event (a loop at a
singular pose, a toggle at its dead point) selects its first pin at
Frame, its dot drawn at the pin at the frame shown. A pin on a hidden
body is hidden with it. Pins are drawn over the bodies, as the marks
are (a pin lies inside the two parts it joins), and are picked in front
of them. The server sends the pins and slots with the nodes
(`/api/nodes?pins=1`) and their reactions with the turns
(`/api/turns?pins=1`); an older server refuses the parameter and the app
draws the rest without them (the Pins section then says none).

A screw (a body of `kind` `screw`, 1.14.0: a lead screw, a bolt as an
axis, a threaded lid) is drawn as its thread's pitch line: a helix of
its pitch a turn about its axis, at its thread's radius (the scene's
`joints[]` radius; without one, half a spring's coil diameter),
or at its crest, half the thread's `diameter`, where that entry gives
one (the pointer on it, its row's title and its read-out then name it),
in the body's own frame, so it turns with the body and travels with it
at every frame, with a spoke from the axis to the helix that is seen to
turn (the thread of a nut running along a fixed screw maps onto its own
line). The helix is drawn 10 % of the scene's size long, never fewer than
4 turns nor more than 100, at the screw's own pitch, over the bodies,
in a colour chosen against its body's, as a joint's mark is (below). A screw is its body's joint, not a part of its
own: its body's row in Components carries it (its title names the
pitch, hand and thread radius), its box shows and hides the pitch line
with the body, and a click on the line chooses the body. The pointer on
it names the screw: its pitch, hand and axis, and at the frame shown its
turn (rad, degrees and turns) and its friction torque. The body's
read-out reads a screw as a slide, its travel along its axis and its
speed, with its turn and friction torque beside; the plot and the CSV
export offer its turn and its torque, and its travel as a slide's.

A joint spring (a `springs[]` entry naming a `joint`, 1.14.0: a
torsion spring on a lid, a living hinge, a spring on a slide's travel)
is drawn as a coil about its joint's axis, centred on the joint, in its
body's frame (it turns with a hinge and travels with a slide), at the
scene's `diameter`, `wire_diameter` and `turns` or a spring's viewer
sizes, its turns 2 wires apart along the axis. It is coloured by its
moment: the cords' tension ramp at its moment's size over the largest
it carries in the run (the frames loaded so far until the run is all in);
alone, a scene has no moment and it is drawn in its scene colour or the
springs' magenta. The pointer on its coil names it: its joint, stiffness
and rest, and at the frame shown its moment (a force on a slide or a
screw) and its joint's coordinate, and how far that is from its rest.
Components lists the joint springs in Springs after the point springs, a
row each with its show / hide box, its name and stiffness, and in its
title its joint, damping, rest and travel; the pointer on a row marks
its coil and on its coil its row, a hidden one is neither drawn nor
picked and is kept hidden by a reload, and the run's card counts it with
the springs. A click on its coil or its row's name selects it: its coil
drawn again wider in the selection's colour, its read-out on the card
(its moment and q), its popup, and its moment the plot's quantity. A
`spring_travel` on it (its joint past its `max_deflection`) selects it at
Frame, its dot drawn at the coil at the frame shown. The server sends the
screws and the joint springs with the nodes (`/api/nodes?screws=1&
joint_springs=1`) and their series with the turns (`/api/turns?screws=1&
joint_springs=1`); an older server refuses the parameters and the app
draws the rest without them.

A joint of more than one coordinate (1.19.0: a ball socket, a shaft that
turns and slides, a gimbal) is drawn at its point as lines over the
bodies, each half carried by the part that holds it: a ball (`kind`
`ball`) as its socket, three circles about its point that turn with its
parent, with a spoke from the point toward the body's
centre of mass that turns with the body; a universal as its cross, an
arm along `axis_a` through its point that turns with its parent and an
arm along `axis_b` that turns with the body; a cylindrical joint as the
slide's rail along its axis through the body's position, with its
parent, and the hinge's ring about the axis with a spoke, which travels
along the rail and turns about it with the body. The mark's radius is
3 % of the scene's size (a joint has no size in the scene), the rail
2.5 times that each way. Its colour is chosen against its body's, in
each theme and for every kind alike (1.21.0): the body's colour stepped
toward white or black until the mark stands apart from the body however
the body is lit, and from the background (on the dark theme a lighter
shade of the body's colour, on the light one nearly black, or a fallback
colour such as violet where none of those shows). While its body is
hovered, and so drawn lighter, the mark takes another colour that stands
as far apart from the body as it is drawn hovered and from the mark's
own colour (on the light theme mostly violet). A free body (`kind` `free`: a
dropped part, a load swinging on two cords) is drawn as itself, with no
joint mark. A joint is its body's: its body's row in Components carries
it (its title says what the joint is and how it is drawn), its box shows
and hides the mark with the body, and a click on the mark chooses the
body. The pointer on the body or its mark lists what the joint is and
each coordinate at the frame shown, its rate and its drive (a ball's
`rx`, `ry`, `rz`, its turn's rotation vector; a cylindrical's `turn` and
`travel`; a universal's `a` and `b`; a free body's `x`, `y`, `z`, its
centre of mass's travel from the scene's pose, and `rx`, `ry`, `rz`), in
degrees for a turn and the settings' length for a travel, and the
body's read-out lists the same. The Section's reference offers a
cylindrical joint's axis and a universal's `axis_a`. The plot and the CSV
export offer each coordinate and its rate, the file's own numbers. The
server sends the joint with the run's summary and the coordinates with
the turns (`/api/turns?coords=1`); an older server sends neither and the
app draws the bodies without the marks.

A contact (the scene's `contacts`, 1.15.0: a latch's tooth on
its bar's nose, a pin in its slot, a detent's nose on its flank) is drawn
as a round mark at its contact point, the point the solver found on its
two patches at the frame (it moves on a cylinder or an edge as the parts
move), at every frame the contact is closed, its normal force above
zero; an open contact is not drawn, and a scene alone draws none (it has
no force). Its size and its colour are its normal force: at the largest
force the contact carries in the run (the frames loaded so far until the
run is all in) a disc 1 % of the scene's size in radius, its area in
proportion to the force, never under 25 % of that area (so a contact
just closed is seen) nor under 4 px in radius on screen, and its colour
the cords' tension ramp at the same share; since 1.23.0 a contact the
scene gives a `color` has its mark in that colour, its size still its
force's. The pointer on its mark names
it: its two patches (whose body and which guide, and its kind), its
friction coefficient and whose it is (its own, or the friction table's
for the two parts' materials), and at the frame shown whether it is
closed, its normal force, its friction and its gap; its two patches are
outlined while it is pointed at, each placed by its body's pose (a
face's rectangle, a cylinder's end arcs, an edge's rings). Components
lists the contacts after the pins, a count and a row each with its show
/ hide box, its name and friction coefficient, and in its title its
pair; the pointer on a row marks its mark and outlines its patches, and
on its mark its row. A contact hidden from its row, or one on a hidden
body, is neither drawn nor picked, is kept hidden by a reload, and the
run's card counts the contacts shown ("Contacts: 2 (1 of 2 shown)"). A
click on its mark, or on its row's name, selects it as a spring is
selected: a see-through disc about its mark in the selection's colour,
its patches outlined, its read-out on the card (its normal force and
whether it is closed, its friction and its gap), its popup with show and
hide, and its normal force the plot's quantity. With a frame pinned it is
compared as a stop is: its three values both ways and their difference,
and each of its two parts' read-out lists its normal force after the
stops' ("contact nose_on_tooth: ... now, ... pinned, difference ..."). A `contact_close`, `contact_open` or `contact_past` event selects it
at Frame, its dot drawn at its contact point at the frame shown (open or
closed); so does a `friction_regularized` event (1.24.0: the run's first
step solved with its friction regularized, where the rigid step had no
answer) whose softened row is the contact's friction, its row saying
"contact NAME's friction regularized: the step had no rigid answer, on
BODY", since 1.27.0 followed by the rigid step's worst row, its kind and
its element (the event's `rigid_row` and `rigid_element`), and its `v_t`
a rate in the settings' length; one whose row is a
law's friction selects the law, a coupling's loss the coupling, and a
joint's friction boxes its body. Contacts are drawn over the bodies, as the marks are (a contact
point lies on two parts' surfaces), and are picked in front of them. The
server sends the contacts with the nodes (`/api/nodes?contacts=1`) and
their series with the turns (`/api/turns?contacts=1`); an older server
refuses the parameter and the app draws the rest without them (the
Contacts section then says none).

A law (the scene's `laws`, 1.16.0: a cam lifting its follower,
a ratchet's wheel under its pawl, a detent wheel) has no shape of its
own: it is drawn as its profile, the curve its table makes on the part
that turns, the cam's polar plot or the ratchet's sawtooth (the server
lays it: the path the follower's point takes on the cam as the table
runs). It is fixed to that part (`body_a`), so it turns with the cam
or the wheel (and travels with a slide), and a table with a period has
its drawn tooth repeated round the axis until the wheel is closed
(along the axis, two periods either side, for a slide). The follower's
point (`point` on `body_b`, its origin where the scene gives none) is a
round mark 1 % of the scene's size in radius, never under 4 px on
screen, placed by the follower's pose: on the profile while the law is
closed, off it once the follower lifts or the pawl rides off a crest.
The profile's colour is the cords' tension ramp at its force over the
largest it carries in the run (a scene alone, with no force, draws it in
the couplings' colour); the follower's mark is in the same colour while
closed and in the slack colour while open. The pointer on the profile or
the mark names it: what it bounds ("Pawl >= f(Wheel)"), its table's
reading and period, its friction, and at the frame shown whether it is
closed or open, its force (a moment on a hinged follower), its gap, its
friction and where the cam reads its table. Components lists the laws
after the contacts, a count and a row each with its show / hide box, its
name and sense, and in its title what it bounds; the pointer on a row
marks its profile, and on the profile its row. A law hidden from its
row, or one on a hidden part, is neither drawn nor picked, is kept
hidden by a reload, and the card counts the laws shown ("Laws: 2 (1 of
2 shown)"). A click on it, or on its row's name, selects it as a contact
is selected: its profile drawn again wider in the selection's colour,
its read-out on the card (its force and whether it is closed, its gap
and its friction), its popup with show and hide, and its force the
plot's quantity; with a frame pinned its three values are compared both
ways. Each of its bodies' read-out lists it after their contacts, as a
stop, its force at the frame (in the follower's unit, and on the cam's
or the wheel's card said to be the force on the follower), compared both
ways with a frame pinned. A `law_open`, `law_close` (the pawl's click) or
`law_past` event selects it at Frame, its dot drawn at the follower's
point at the frame shown; its values say where the cam read its table
(`q_a`, in degrees, or the length unit for a slide) and how far past it
the follower went (`gap`, in the follower's unit). Laws are drawn over the bodies, as the marks are, and are picked
in front of them. The server sends the laws with the nodes
(`/api/nodes?laws=1`) and their series with the turns
(`/api/turns?laws=1`); an older server refuses the parameter and the
app draws the rest without them (the Laws section then says none).

A force law (the scene's `forces`, 1.20.0: a magnet that holds a
lid, a damper that slows it, a bumper that catches it) is a force along
the line between a point of one part and a point of another (or of the
world), and is drawn there, laid again at every frame by the two parts'
poses, as a spring's coil is. A magnet is drawn as its two faces at its
gap: a disc square to the line at each point, each with a back plate
behind it, away from the other face, so the gap between the faces is the
gap the magnet's pull is reckoned at. A damper is drawn as a dashpot: a
cylinder on the first part's point, half as long as the damper is where
the scene lays it, and a rod from the second part's point to a piston
inside it; the piston sits in the middle of the cylinder at the lay and
moves with the damper's length, stopping at the cylinder's bottom or
mouth, so the rod is seen to slide out as the parts move apart. A bumper
is drawn as a pad on the first part's point, its face at its free length
while the bumper is open and pressed to the second part's point (marked
by a small disc) while it is shorter, the pad then fattening to keep its
volume, up to twice its width. The glyphs are 0.5 % of the scene's size
in radius, in their kind's colour (a magnet red, a damper violet, a
bumper brown: the server's); since 1.23.0 a force law the scene gives a
`size` is drawn that wide across its line (a magnet's faces, a damper's
cylinder, a bumper's pad), and one it gives a `color` in that colour. The
pointer on a glyph names it: its law (a
magnet's holding force at its contact gap, or its table; a damper's
coefficient; a bumper's stiffness, damping and free length), its two
parts, and at the frame shown whether it pulls, lengthens or shortens,
or is closed or open, its force and its length (a magnet's gap), and the
size the scene gives ("drawn 8.00 mm across its line, the scene's").
Components lists the force laws after the laws, in a Force laws section,
a count and a row each with its show / hide box, its name and kind, and
in its title its law and parts; the pointer on a row marks its glyph,
and on the glyph its row. A force law hidden from its row, or one on a
hidden part, is neither drawn nor picked, is kept hidden by a reload,
and the card counts the force laws shown ("Force laws: 3 (2 of 3
shown)"). A click on it, or on its row's name, selects it as a spring
is selected: its glyph drawn again wider in the selection's colour, its
read-out on the card (its force and state and its length), its popup
with show and hide, and its force the plot's quantity; with a frame
pinned both values are compared both ways. A `magnet_release` (the
magnet's pull falling under half its holding force) or `bumper_strike`
event selects it at Frame, its dot drawn on the glyph at the frame shown
(in the magnet's gap, on the bumper's pad face); its forces and lengths
are in the settings' units. The server sends the force laws on a request
of their own (`/api/nodes?forces=1`) and their series with the turns
(`/api/turns?forces=1`); an older server refuses the parameter and the
app draws the rest without them (the Force laws section then says none).

A stop (the scene's `stops`, drawn from 1.23.0) is two faces on
two parts that may meet: its force holds them apart and never pulls. It
is drawn as a block behind each of its two faces, in that face's part's
frame and laid again at every frame by the part's pose, so a stop that
closes shows its two blocks meeting at their faces. A block's front is
its face at the face's extent (a rectangle's two spans; an annulus from
its inner to its outer radius over its span, at 2 % of the scene's size,
or twice its inner radius if that is larger, where the scene leaves it
unbounded), its depth a quarter of the face's least span (the first
face's block at the scene's `depth` where the stop gives one, since
1.23.0), and it is drawn as its edges, over the bodies. In a run it
is coloured on the cords' ramp by its force over the largest it carries
in the frames loaded; in a scene alone it is the route's grey; a stop the
scene gives a `color` is drawn in it, in a run and a scene alone. Its
edges are picked where they are drawn: over the background the pointer
finds one from a few pixels beside it, but inside a block or over a part
only on the edge itself, so a tap on a part seen through or between the
blocks chooses the part. The pointer on a block names the stop as the
run does (its two faces as `A.fa|B.fb`), its two parts and faces, and at
the frame shown whether it is closed or open and its force
(`stop_force`), and the depth the scene gives ("face a's block 3.00 mm
deep, the scene's"). Components lists the
stops after the force laws, in a Stops section, a count and a row each
with its show / hide box, its name and its two parts; the pointer on a
row marks its blocks, and on a block its row. A stop hidden from its
row is neither drawn nor picked, is kept hidden by a reload, and the
card counts the stops shown ("Stops: 3 (2 of 3 shown)"); a face on a
hidden part is not drawn, its other face's block still is. A click on a block, or on its row's name, selects it as a
contact is selected: its blocks drawn again wider in the selection's
colour, its read-out on the card (its force and state, and its two
faces), its popup with show and hide, and its force the plot's quantity;
with a frame pinned both values are compared both ways. A
`joint_past_stop` event (the two faces passed into each other by more
than the solver's tolerance) names its stop: it selects the stop at
Frame, its dot drawn at the first face's centre at the frame shown, and
no body boxed; an event naming a stop the run does not list boxes its
body, as before 1.23.0. The server sends the stops on a request of their
own (`/api/nodes?stops=1`) and their forces with the joints' series
(`/api/turns?joints=1`); an older server refuses the parameter and the
app draws the rest without them (the Stops section then says none).

**A belt is drawn as a cable is, closed** (1.18.0). A belt is a cord whose
route closes (the scene's `closed: true`): its last node joins its first,
so it has no end, and every node is a pulley (a `wrap`) or a `via`. It is
laid as any cord is, round each pulley on its arc and straight between,
with one more span, from its last node back to its first: the line has no
end knot, and its first and last points are the same point. Every node,
the first included, is drawn as a cable's inner node is. A pulley the
belt has come off (its `route_unwrap`) is passed over by a straight line,
and the pointer there states the model's longer length. A via with a
bend radius is rounded. A belt that has come off every pulley is drawn
through its points. A pulley the
scene marks `teeth: true` (a timing belt's, on which the belt does not
slip) is drawn with its teeth as solid ridges across its face
(`TOOTH_GENERATORS` of them in `ui/src/glyphs.ts`, a sign that it is
toothed, not its tooth count: the scene gives none), where a smooth
pulley's lines are dashed. A cord the scene gives a `width` (since
1.23.0, a belt's or any cord's) is drawn as a flat band that wide, its
`diameter` thick (a quarter of its width where it gives none), its width
across the plane its path lies in, along the pulleys' axes, so a flat
belt reads as one; its hover, row and card say so ("drawn as a band
10.00 mm wide, the scene's"). Everything
else is the cable's. The pointer names each piece of it as a cable's:
a pulley's arc by its pulley ("on wrap 0 (SmallSlip)"), a span by its two
nodes, the closing span too ("span between wrap 1 (LargeSlip) and wrap 0
(SmallSlip)"), with the tension the frame gives it, so the tight side
and the slack side each read their own. Components lists it under Cables
with its show / hide box, "belt" beside its peak, and in its title the
pulleys it runs over (the toothed ones named) and that it has no end.
Its tension is plotted and exported as a cable's, the largest along it,
the closing span's included. How far it has slid over a pulley (the
`slide` column of `tendon.npz`) is not plotted, as a cable's slide is
not; its `route_slip` event says when it starts to slip, and at Frame
draws the pulley's arc marked and a dot on the pulley where the belt
slides over it.

A twisted segment (a cord's segment with a `twist`, 1.9.0: a fabric
sleeve, a twisted string pair) is drawn as the fabric's tube: a tube of
the twist's `radius` round its `axis`, between the places of the
segment's two tie points along it, open at the first node (the ring the
fabric is bonded round) and closed by a flat end at the second (the
sleeve's closed end). Eight fibres run on its wall as helices at the
frame's twist: each turns by the twist angle from the first tie point to
the second, as the cord's own line does, so they are near circumferential
when the segment is stowed with many turns and straight when it is
untwisted, and their pitch is the reach over the turns. The tube is
coloured by its stretch, its helix length over its rest length, as a
cable is by its tension: slack (the helix no longer than the rest
length, so no tension) in the slack colour, loaded on the load ramp from
a stretch of 1 up to the scene's `max_stretch`, or up to 1.5 (the
viewer's) where the scene gives none, the ramp's last colour past it.
The fibres are white or black, whichever stands further from the tube as
it is lit. A scene alone, or "colour cables by:
scene", draws it in its cord's colour, the route's grey where it has
none. **Each segment's slack is drawn in its own span.** Where the
helix is shorter than the rest length, the slack length is drawn as
folds filling the segment from one of its nodes' places to the other's:
round ridges of the wall about the sleeve's radius long, as many as fit
the span, their height set so that the wall over them is longer than the
span by the slack. The span and the slack are the run's; **the folds'
shape is a drawing**, as a spring's coil is (the run says how much
fabric a segment has more than its path, not how it rucks). The pointer
on the tube names its cord, the segment's two bodies and its radius, its
stretch and its length and rest length (or its slack, drawn over its
span), its twist in turns and radians with the fibres' pitch, and its
colour; a click chooses its cord.

**A sleeve is drawn from the solve** (1.10.0). A sleeve is a cord whose
inner nodes are runners: each slides along a `cylinder` guide of its body
with friction, its place along the guide's axis solved a frame at a time.
The viewer lays each runner at that place (its laid angle about the axis
carried round by the twists of the segments before it, as the solver
turns it, so every runner is a point of the cord's own line) and draws
the sleeve as a tube in sections, one a segment, each from one node's
place to the next's with its fibres at its own twist and its own slack
as folds in its span, open into the next at a runner and closed only at
the cord's last node. So the bunch is drawn where the runners put it:
where runners lock close together, the segments between them are short
and their slack stands in tall folds. Each runner is drawn as a collar
round the tube, a band a little wider than it, in the fibres' colour.
The pointer on a collar names its cord, the runner's node, its body and
guide (the guide's radius and track), its place along the guide and how
far it has moved from where it was laid (and "at its track's end" when
it is there), its normal force on the core and the friction along the
axis with its share of the normal force; a click chooses its cord. In a
scene alone the runners are where the scene lays them. The server sends
a runner as a node with its guide (`/api/nodes`) and its place, normal
force and friction a frame (`/api/turns?runners=1`); a server that
refuses them leaves the sleeve's tubes undrawn (the cord's line still
drawn), not laid where the scene put them. A tube on a hidden body, or of a hidden cord, is hidden with
it. The server sends the twisted segments with the nodes
(`/api/nodes?twists=1`) and their twist and length a frame with the
turns (`/api/turns?twists=1`); an older server refuses the parameter,
and the app draws the cord's line alone.

**A twisted segment is carried by its cord.** It has no row or section of
its own in Components: its cord's row lists it (its detail says
"twisted", its title the segment's laid turns and radius), and that row's
box shows and hides the tube with the cord. It is selected as its cord is,
by a click on the tube, by the cord's row, or by Frame on its event: the
tube is then marked by a cage of lines round its wall (rings at both ends
and between, four lines along it) in the selection's colour, as a chosen
body is by a box, and the read-out gives its twist in turns and its helix
length after the cord's tension, the cord's one length being the
helix's. Its twist (in turns) and its twisted length are quantities of the
plot and columns of the CSV export, named by the cord ("sleeve: twist,
turns", "sleeve: twisted length, mm"); the length's strip draws the rest
length across it, under which the fabric is slack. Its slack is an event
of its own, `twist_slack`, one a spell: the Events list and the track say
it as a sentence ("cord sleeve's twisted segment 0 went slack: its helix
shorter than its rest length", then its length, rest and slack), and
choosing it marks the tube's cage in the event's colour and sleeves the
whole of the cord's helix (a sleeve's segment: that segment's helix,
between its runners). The legend adds the stretch scale under the
cables' tension: the ramp from a stretch of 1 to its top, and the slack
colour.

**A runner is carried by its cord** as its twisted segments are: its
cord's row counts its runners in its title (its detail says "sleeve"),
and that row's box shows and hides the whole cord, its line, its tubes
and its collars. Each runner's place along its guide, its friction and
its normal force are quantities of the plot and columns of the CSV
export, named by the cord and the node ("rough, runner 3: place along
its guide, mm", "rough, runner 3: friction, N", "rough, runner 3: normal
force, N"), and a sleeve's several segments are named by their segment
("rough, segment 2: twist, turns"); the cord's selection reads them out
with its tension. A runner at its track's end is an event, `runner_end`,
one a spell, said as a sentence ("cord rough's runner at node 3 reached
its track's end z1", then its place, friction and normal force); its dot
sits at the runner, where the solve has put it at the frame shown.

**Colours from the scene.** A scene may give a body, a cable or a
spring its own `color` ("#rrggbb"), and the viewer draws it as given,
on either theme, never lightened or darkened to suit the background. A
body without one is drawn in its kind's colour, a spring without one in
the magenta. Cables are coloured by their tension, a run's main
reading, unless the View's "colour cables by" (beside the edges box;
its default a run opens with is a setting) says "scene": each cable is
then drawn in its scene colour, the route's grey where it has none, and
the legend says so. A scene alone, with no tension to show, draws its
cables in their colours whatever the menu says. Each row of the
Components view has a swatch in the colour its element is drawn in (a
cable coloured by tension shows the scale's ramp), and the swatch's
title, the name's title and the pointer's tooltip in the view say the
colour and where it came from: "colour #rrggbb from the scene", "colour
#rrggbb by its kind", "coloured by its tension", the route's grey or the
viewer's magenta "(the scene gives it none)". The CSV export names an
element's scene colour after its name in a column's header ("Weight
(#rrggbb): travel (mm)"); an element the scene gives no colour is
written as before. The marks drawn over an element move instead
of its colour: a hovered or selected body's edges, the box round the
selected body or the event's body, a hovered spring, the sleeve over a
selected cable or spring, and the event's sleeve or dot on its cord keep
the theme's colour where it shows on the element and otherwise move the
least step toward white or black that does (the box keeps its blue or
the event's colour, lighter or darker). Each is measured on the colour
the element is drawn in, whatever gave it: a body's scene colour or its
kind's alike, a cord's scene colour, the route's grey or the colour its
tension gives it at the frame shown. There is one exception, a known
limit of 1.7.0: a spring that is selected and hovered at once (a spring
chosen by a click stays under the pointer) has its coil drawn in the
hover's colour, but its sleeve is still measured on the spring's own
colour, so it can be faint against the coil as drawn; moving the pointer
off the spring brings back the measured mark. A body's edges are measured at
every light of its surface, its boxes at the middle of that range; a
mark on a cord or a coil is measured on what is seen there, the tube at
every light, or, where the tube is too thin on screen, the hairline in
the colour as given (so the event's amber is never drawn on a cord the
scene colours amber). A sleeve is see-through, so it is measured as it
is seen: blended over the cord at its opacity, not as the mark alone.

**The Components panel's choices** (1.23.0). Every row of Components, of
every kind it lists (a body, a cable or belt, a spring or joint spring, a
coupling, a pin or slot, a contact, a law, a force law, a stop), has the
same three choices, and its controls are named by the element's name. Its
box shows and hides it, as since 1.7.0 (a part carried by another, a
twisted segment or runner by its cord, a screw's thread, a sheave or drum
and a joint's mark by its body, goes with that row). Its swatch is also a
colour control: a click opens the system's colour picker, and the element
is drawn in the colour picked, over every other rule (the scene's colour,
its kind's, a cable's or contact's or stop's colour by its force), until it
is given back. The parts a row carries take its colour too: a cord's
twisted segments in it (their runners and fibres in the fibres' shade of
it), a body's screw thread and joint marks drawn off it as they are off the
body's own, and its sheaves and drums where the scene gives them no colour
of their own. The swatch, the row's title and the tooltip in the view then
say "colour #rrggbb, chosen for this session (the scene is not changed)".
While any colour is chosen a reset at the head of Components gives every
row its own colour again. A colour is for the session only: it is kept in
the tab's memory with the hidden boxes (a reload keeps it, another tab or
another run does not), never written to the scene and never sent to the
server. Settings' "Parts drawn" says how the parts the scene may size are
drawn: "As the scene says" (the default) draws each at the sizes the scene
gives it (a gear's radii, teeth and face width, a sheave's width, a drum's
barrel, a pin's, slot's or thread's diameter, a stop's depth, a force
law's size, a belt's width, a spring's or joint spring's coil), and "As
the rule sizes" draws every one as a scene that gives none is drawn, so a
scene with these fields can be read without them; colours are not sizes
and stay. The switch draws the open run again where it is: the camera
does not move, and what was hidden or chosen stays so. It is kept in the
browser with the other settings, and never sent either.
Where no step of the theme's colour shows, the mark falls back to the
first of a fixed list that stands off the element as seen and off the
background: the theme's colour itself, its ink and paper (white then
black on the dark theme, black then white on the light), the theme's
event colour, then a pure red (#ff0000). A sleeve in it is opaque: it covers the cord
in that colour and stands off both the cord and the background (on a
black cable in the light theme the selection's blue, on a light
blue-grey one the red). The tests measure each mark over a grid of
4096 colours (16 levels a channel) and every colour of the tension's
scale, in both themes, fail if one is lost or a fallback does not stand
off both, and print how many colours took each fallback.

A cord is drawn as the solver models it: an arc round each wrap
(through its whole turns: the run's `theta`), every turn wound on each
drum (a helix of the drum's radius and pitch from its anchor, laid in
whole fractions of a turn so that it turns with the drum, its length the
run's `wound`), a fillet at a via the scene gives a bend radius (an
edge or rim guide), a corner at one it does not, straight spans between.
Curves are sampled to a chord error of a tenth of the cord's radius and
a length error of 0.02 %, with a cap of 60,000 points a frame across
all cords. A cable is drawn at one colour and one diameter along its
whole length: the colour of its largest segment tension that frame, on
the run's one scale, so a cord that loses most of its tension over a
string of wraps still reads as one cord; slack only when every segment
of it is slack; its turns wound on a drum in the same colour (the model
keeps no tension there), and the "stored" colour only for a cable
wholly wound. Its diameter is its own (times the cable width), never
a segment at a time. The pointer still reads each segment's own tension, with the
cable's largest beside it. Each cord is one
continuous tube (rings shared from segment to segment, mitred joints,
smooth shading, round ends), with the hairline along it wherever it is
under 2 px across on screen, so a thin cord stays visible from far
away. The tooltip names the
place: the span between two named nodes, "on wrap 1 (Frame)", "wound on
Drum, turn 3 of 7". Two places cannot be drawn at the solver's length,
and there the tooltip states the difference: a fillet,
since the solver's via is a sharp corner ("the model's length here is
the sharp corner's, 5.11 mm longer than drawn"), and a wrap the cord
has come off (the run's `route_unwrap`), drawn as one straight line from
the node before it to the node after it, since the solver counts the
wrap's arc as negative and its length there is longer than that line
("off wrap 1 (Post), straight between end 0 (Post) and end 2 (Swing)",
"... a negative arc on the wrap, is 0.248 mm longer than drawn"). The
line's length plus what is stated is the solver's. The server sends the
nodes' geometry once (`/api/nodes?bends=1`) and the turns beside each
chunk of frames (`/api/turns`); a particle run, or a run with no
`tendon.npz`, is drawn through its points as given.

The section cuts the bodies by a plane
placed by a reference the user picks in the View's Section: world X, Y or Z; any
body with a joint axis (a slide's direction, a hinge's or driven body's
axis), the plane then through that body's own axis line; or the view
direction, taken when it is chosen. The plane **contains** the axis
(turned about it; 0 deg contains the body's own frame x, so a part drawn
square in its frame is cut square at 0 and 90) or is **normal** to it. A
body's plane stays where the scene's start put it, or is **carried** by
the body (it follows the body's pose each frame); a world or view plane
goes through the centre of what is visible. "move" spans the visible
bodies' extent along the plane's normal over the run, less 2 % at each
end so that its whole travel cuts something, in mm, with a box for an
exact offset; "flip" keeps the other half; "cut cables" cuts the cords as
well (by default only the bodies are cut: the cords inside them are what
a cut is for). The section names the plane by what defines it and gives
the default's reason: the slides' axis when every sliding body shares one
(a telescoping part opens cut lengthwise, as before), else world up. The
settings stay through a change of frame or mesh detail; opening another
run takes its own default axis.

### What the scene controls

A scene made of real parts reads as the parts: a body is drawn as its
mesh, or its shape where it has no mesh, and the viewer draws a symbol
for what the scene has no part for, or beside a part. A symbol that would
draw a part the mesh already shows (a stop's block behind each face, a
wrap's sheave, a drum's barrel, a law's profile, a coupling's pitch
circles) is drawn by default only where its body has no mesh or shape,
so a scene of boxes and cords stays legible and a scene of meshes is not
drawn twice; every other symbol is drawn by default. A stop not drawn
still reports its force and is listed in the Stops section.

Every element in the table but a body and a drive may say `draw: true`
or `draw: false` in the scene (`docs/scene-format.md`), which overrides the default for that
element, all of its parts at once (a stop's two blocks, a coupling's two
sides, a law's profile and its point). The View's **Symbols** section,
folded until opened, has one switch for each kind the run has: "as the scene says" (the
scene's `draw` where it gives one, else the default), "all drawn" or
"none drawn". A switch holds for the page's session, across the runs
opened in it, and never changes the scene; the view does not move.

| What is drawn | Scene list | Default | Changed by | Switch | Sizes from the scene |
|---|---|---|---|---|---|
| a body's mesh or shape | `bodies[]` | drawn | none | none | `mesh`, `shape` |
| a drive (it moves its body) | `drives[]` | not drawn | none | none | none |
| a cord's spans | `cords[]` | drawn | `draw` | cords | `diameter`, `width` |
| a wrap node's sheave | `cords[].nodes[]` | drawn on a body with no mesh or shape | `draw` | sheaves and barrels | `radius`, `width` |
| a drum node's barrel | `cords[].nodes[]` | drawn on a body with no mesh or shape | `draw` | sheaves and barrels | `radius`, `length` |
| a spring's helical coil | `springs[]` | drawn | `draw`, `form` | springs | `diameter`, `wire_diameter`, `turns` |
| a spring's leaf | `springs[]` | drawn | `draw`, `form` | springs | `width`, `wire_diameter` |
| a spring's strut | `springs[]` | drawn | `draw`, `form` | springs | `diameter`, `rod`, `length` |
| a joint spring's helical coil | `springs[]` | drawn | `draw`, `form` | springs | `diameter`, `wire_diameter`, `turns`, `length` |
| a joint spring's spiral | `springs[]` | drawn | `draw`, `form` | springs | `diameter`, `wire_diameter`, `turns` |
| a joint spring's leaf | `springs[]` | drawn | `draw`, `form` | springs | `length`, `width`, `wire_diameter` |
| a joint spring's strut | `springs[]` | drawn | `draw`, `form` | springs | `diameter`, `rod`, `length` |
| a joint spring's damper (stiffness 0, no form) | `springs[]` | drawn | `draw`, `form` | springs | `diameter`, `rod`, `length` |
| a screw's thread | `joints[]` | drawn | `draw` | screws | `radius`, `diameter` |
| a gear pair's pitch circles | `couplings[]` | drawn on a body with no mesh or shape | `draw`, `kind` | couplings | `pitch_radius_a`, `pitch_radius_b`, `face_width`, `teeth_a`, `teeth_b`, `z`, `point` |
| a rack's line and its pinion's circle | `couplings[]` | drawn on a body with no mesh or shape | `draw`, `kind` | couplings | `pitch_radius_a`, `pitch_radius_b`, `face_width`, `teeth_a`, `teeth_b`, `length`, `z`, `point` |
| a worm's cylinder and its wheel's circle | `couplings[]` | drawn on a body with no mesh or shape | `draw`, `kind` | couplings | `pitch_radius_a`, `pitch_radius_b`, `length`, `z`, `point` |
| a bevel pair's pitch cones | `couplings[]` | drawn on a body with no mesh or shape | `draw`, `kind` | couplings | `pitch_radius_a`, `pitch_radius_b`, `z`, `point` |
| a belt's pulleys and its two spans | `couplings[]` | drawn on a body with no mesh or shape | `draw`, `kind` | couplings | `pitch_radius_a`, `pitch_radius_b`, `face_width`, `z`, `point` |
| a pin | `pins[]` | drawn | `draw` | pins and slots | `diameter` |
| a slot's line and pin | `slots[]` | drawn | `draw` | pins and slots | `diameter`, `length` |
| a law's profile | `laws[]` | drawn on a body with no mesh or shape | `draw` | laws | the rule's |
| a law's follower point | `laws[]` | drawn | `draw` | laws | `size` |
| a force law's glyph | `forces[]` | drawn | `draw` | force laws | `size`, `length` |
| a stop's blocks | `stops[]` | drawn on a body with no mesh or shape | `draw` | stops | `depth` |
| a contact's mark | `contacts[]` | drawn | `draw` | contacts | `size` |
| a load's arrow | `loads[]` | drawn | `draw` | loads | the rule's, its length the force's share of the largest load's |

A spring is drawn as the real spring, its `form`
(`docs/scene-format.md`, `springs[].form`): a helical coil (between a
spring's two ends, or about a joint spring's axis, centred on its point
and `length` long along it whatever its `turns`); a flat spiral in the
plane normal to a joint spring's axis, a clock spring, from its arbor (a
quarter of its outer radius) out to `diameter`; a leaf, a blade `width`
wide and `wire_diameter` thick, between a spring's ends or from a joint
spring's point for its `length`; or a strut, a barrel of `diameter` and
`length` and a thinner `rod`, the coil hidden. A joint spring of
stiffness 0 with no form is drawn as its damper, a barrel and a rod.
Each form reads only the sizes its row lists, and its tooltip names its
form and says which sizes are the scene's and which the rule's.

A coupling is drawn as its `kind` (`docs/scene-format.md`,
`couplings[].kind`): a gear pair's two pitch circles touching; a rack's
pitch line and its pinion's circle; a worm, `body_a`, as a cylinder of its
pitch radius along its own axis, across its wheel's pitch circle where the
two axes pass closest; a bevel pair as two pitch cones from the apex where
the axes meet, each pitch circle where the cone distance for the two radii
puts it; or a belt's two pulleys and the two spans tangent to both (crossed
where the ratio reverses the turn), the spans laid again at every frame.
Left out, the rule draws a rack on a hinge and a slide, a gear pair on
parallel axes and two pitch circles on crossed ones, and so does a kind the
joints' axes do not fit (a worm or a bevel on parallel axes), the tooltip
saying so. Its gears lie in the plane its `z` puts along its first hinge's
axis from that body's origin, or through its `point`, the other hinge's
gear in that plane (a compound arbor's second gear is drawn on its gear,
not over its first); left out, in the plane through `body_b`'s origin,
and a worm's two centres where its axes pass closest (the feet of their
common perpendicular).
Coaxial hinges with a typed ratio (a motion work the scene does not model)
are drawn as two concentric circles at the pitch radii the scene gives
beside the ratio, the parts' own.

A slot's line is drawn its `length`, a contact's mark its `size` across at
its largest force, a law's follower mark its `size` across, and a damper's
barrel its `length` along its line from `point_a`. The tooltip, and the
card of an element chosen, say each size an element is drawn at and
whether it is the scene's or the rule's.

Where the scene leaves a size out, the viewer's rule sizes the symbol
from the scene's own extent (a slot's line half the scene's size; a
contact's and a law's mark 2 % of it across; a damper's barrel half its
length at the lay; a rack's line one turn of its pinion; a worm 1.5 wheel
radii long, its pitch radius a quarter of its axis's distance from the
wheel's; a belt's two pulleys half their centre distance together; a
spring's form from its coil's diameter: a
leaf five diameters long and half one wide, a barrel three diameters long
on a joint or half the rest length between two points, a rod 0.4 of the
barrel). A body itself is shown and hidden from its row in
the Components view, not by `draw`; a drive moves its body and draws
nothing of its own (its force is the read-out's and the plot's).

A load is drawn as an arrow at its point (`docs/scene-format.md`,
`loads[]`: the scene's `point`, or its body's centre of mass), along its
force at the frame shown, its head on the point and its tail back along
the force, so a press's arrow comes from outside the part and touches it.
Every arrow of a run is drawn against one length: the run's largest load
is drawn 15 % of the scene's size, and every other arrow its force's share
of that. The run's largest load is the largest |F| any load reaches over
the run's span, from its first frame's time to its last (a scene alone:
from 0 to its `scenario.duration`); a force linear between rows and held
at the table's ends is largest at an end of the span or at a row inside
it, so those are read, and a row past the run's end, a force the run never
applies, is not. The head is a wire cone 20 % of that length deep (never
more than half the arrow).
The arrows are in the loads' colour, the corner's gravity arrow's (the
scene's other load), or the scene's `color`. Each load has a row in the
Components view's **Loads** section, after Stops: its name (`load 1`,
`load 2`, ... by its place: the scene names none) and its body, a box that
shows and hides its arrow, its swatch with the colour picker of every
row (a colour for the session), the pointer on the row marking the arrow
and the pointer on the arrow marking the row, its tooltip saying where it
is applied, its force there and its arrow's share. A load hidden from its
row is neither drawn nor picked, is kept hidden by a reload, and the run's
card counts the loads shown as it counts the stops ("Loads: 2 (1 of 2
shown)"; no line for a run without a load). A click on its arrow, or on
its row's name, selects it as a stop is selected: its arrow drawn again
wider in the selection's colour, its read-out on the card (its force at
the frame from the scene's table, its size and components, where it is
applied, its arrow's share), its popup with show and hide, and in a run
its force the plot's quantity and a column of the read-out's export, read
from the scene's table at each frame's time (the force is the scene's, an
input of the run, so no output file carries it). A scene alone draws and
reads out each load's force at time 0.

A wrap's sheave and a drum's barrel on a body with a mesh or a shape are
not drawn by default, the part showing them; a node that says `draw: true`
is drawn over its part at the node's `width` (a sheave) or `length` (a
barrel), so a modelled drum shows its winding.

### Settings and themes

**The title, themes, settings and motion.** "Involve" at the top
left with the server's version beside it (`/api/status`'s `involve`,
never a number in the app) and its commit on hover; the page's title is
the open run's name. Two themes, each with its own palette for the page
and the 3-D view (background, grid, edges, the tension ramp, the slack
and the stored colours): the dark one is the viewer's
colours as they were; the light one is chosen for white, its ramp
darker toward the peak. The gear at the foot of the activity bar
shows the settings, laid out as VS Code's settings editor lays a
setting (its title and a reset, what
it does, its menu; a bar at its left while it differs from its
default): theme (System follows the
system's choice; in the VS Code editor it is the editor's, passed in the
address as `&theme=light|dark`), typeface, text size, numbers in
even-width or monospaced figures, motion; the unit and digits of
lengths (mm, m, in), forces (N with mN under 1 N, N, lbf; a hinge's
torque in N m or lbf in) and times (s with ms for a run under a second,
s, ms); the speed, cable width, cable colours (by tension or the
scene's), parts drawn (as the scene says or as the rule sizes), mesh
detail and edges a run opens with;
the up axis (against gravity or a world axis), the grid, and the
mouse's bindings (Mouse: Involve's, the default, which are 1.4.1's, or
Fusion 360's; the touch screen's are the same in both). Mouse's words,
as the panel says them:

- Involve: a drag orbits; with Shift, Ctrl or Cmd held a drag pans; a
  right-drag pans; with Shift, Ctrl or Cmd held a right-drag orbits; a
  middle-drag zooms straight ahead, toward the point the view looks at
  (not the pivot), whatever key is held; the wheel zooms toward the
  pointer; a double-click on a body or a cord fixes the point the view
  turns about there; a double-click on empty space, or Reset view,
  returns it to the model's centre.
- Fusion 360: a middle-drag pans; Shift and a middle-drag orbits (so
  does Ctrl or Cmd and a middle-drag); a left-drag does not move the
  view, with or without Shift, Ctrl or Cmd (a click chooses a body); nor
  does a right-drag; the wheel zooms toward the pointer; a double-click
  on a body or a cord fixes the point the view turns about there; a
  double-click on empty space, or Reset view, returns it to the model's
  centre.
- On a touch screen, in either: one finger orbits; two fingers pinch to
  zoom and move together to pan; a double tap fixes the point the view
  turns about, as a double-click does.

A change of Mouse changes only what the buttons do: the view stays where
it is. Each setting has
its reset, and "Reset all" resets them together; they are kept in the
browser (`localStorage`, key `involve.settings`, only what differs
from the default) and read back on the next visit. Where the browser
refuses storage (a private window, a sandboxed frame) they hold for the
page's life and the view says so. As a view of the column beside the
3-D view the settings hold no focus: Tab goes on to the view and the player, and stops
on nothing hidden under another control. Motion: the
views and tree folders come in over a short transition, the camera
eases to a reset or a standard view (320 ms; the view is
decided at the click, so a step, a seek or a second click is never kept
waiting, and a drag or a key takes the camera at once), a mesh load
shows a progress bar under the status line. Under reduced motion (the
system's choice or the setting) none of it moves; the simulation is
never smoothed in either: a frame is shown as computed.

## For the developer

TypeScript, Vite and three.js (0.160.0), no framework. The server's API
and the binary frame and mesh formats (`IVF1`, `IVM1`) are in
`PROTOCOL.md`.

The tree scrolls to the open run by hand (`nearestScroll`), not by
`scrollIntoView`, which in Chromium would move the Tab starting point
there.

### Build

```
../tools/build-app.sh        # npm ci && npm run build -> dist/
```

`dist/` is compiled into the binary by `crates/viewer/build.rs` (a release
build refuses to run without it; `INVOLVE_APP_DIST` names another dist).
`npm ci` installs exactly what `package-lock.json` pins, so one commit gives
one bundle. Neither `dist/` nor `node_modules/` is committed.

While working on the app, `npm run dev` serves it with hot reload and
forwards `/api` to a running `involve serve` (port 8790, or
`INVOLVE_UI_PORT`).

### Test

```
npm test                     # vitest: the decoders, playback, the tension colours, the glyphs, the section, the file tree, the rope and its tube, the shell's views, the column's width and the activity bar's keys, keys, camera, address, clock, info words and retries, the read-out, the plot, the views and the triad, the walk-through's residue, detail counts and levels, event words, the plot's keys and the error hints, the pick between a cord and a body, the events list's height
npm run e2e                  # @playwright/test: e2e/, against the binary's server
```

The e2e suite needs the reference set's viewer runs (`../reference/V/runs`),
a release binary built after `tools/build-app.sh` (`INVOLVE_BIN` names
another), and Chromium (`CHROMIUM_PATH`: on a development machine a
local Chromium, with `PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1` set at install; on CI's full tier Playwright's own,
`npx playwright install --with-deps chromium`, its path from
`chromium.executablePath()`; see `playwright.config.ts`). Two bounds are
per host, chosen by `CI` and printed in the test's line: the pick's
median and r4's `SAME_PICTURE` (`e2e/support.ts` `hostBound`). The
viewer runs are a frozen set, served and never re-run: their
`faults/scene.json` keeps the fold cord's end driven straight through
its via, which this binary stops at t = 0.051 s with `route_run_out`
(the golden `T1/faults` scene had that end moved 30 mm aside in 1.3.0,
its six events unchanged), so a regeneration of the V runs would move
it the same way first.
`e2e/server.spec.ts` checks every server answer against the files
themselves (its own npz reader, the scene JSON, the STL);
`e2e/app.spec.ts` drives the page: each sample run plays, events on the
timeline, sections and hover, playback while still streaming, and the
frame rate (written with screenshots to `../out/e2e/`).
`e2e/examples.spec.ts` opens the five shipped examples (packed from their
sources under `docs/examples/` and `tests/cases/` by `e2e/support.ts`'s
`shippedScene` into the ignored `../out/e2e/shipped/`, and run by the
suite into `.isim` files in a temporary root), each as a
scene alone and as a run, and holds each to what it should show: the
scene's cords listed and drawn, something drawn at every wrap and drum,
the legend's words for a run with no load; screenshots, with close-ups
of the drum and of the faults example's set-ups, in
`../out/e2e/examples/`. It needs no reference set.
`e2e/section.spec.ts` holds the section tool to where it says it cuts,
on the general-mechanism fixture (`e2e/fixtures/relay.iscene`;
`e2e/fixtures/README.md` says where it came from) and on r4: each
reference's plane checked against the scene, and on the pixels with the
camera in the plane (the plane seen edge-on is a line: material on both
sides uncut, none beyond it cut); a plane carried by the hinged crank
staying on it through the run; the fixture with its slides made fixed
(no slide offered, a world default); the "move" slider's ends each
cutting something; the settings kept through a change of frame and of
detail; r4's default cut the same plane and the same picture as the
first cut's. Screenshots in `../out/e2e/section/`.
`e2e/tree.spec.ts` holds the file tree of 1.1.0 over a root the
suite builds from the shipped examples (`shippedScene`, above) with the
binary (no reference set):
folders three deep holding a loose run, a container run, a container
scene, a scene alone, an unreadable run, and a folder whose id needs
escaping. Each item opens (the unreadable one onto its error page, the
server's reason on its row's hover); the open one is marked with its
folders open, from a click and from a `?run=` address; a folder opened
by hand is open again after a reload; a run written into the root
appears after "refresh", the open run not reloaded; the filter narrows;
every row is reached and every folder opened with the keys alone, which
do not reach the timeline, and Space plays once the focus is out of the
tree; a server of one container, and a 700 px window, start with the
panel shut. Screenshots in `../out/e2e/tree/`.
`e2e/rope.spec.ts` holds the cords drawn as rope (1.1.0),
against the runs' own files (`trajectory.npz`, `tendon.npz`): every
frame, each cord's drawn length is the solver's (`length` summed plus
`wound`) within 0.1 % and its ends are the trajectory's (at a drum, the
take-off is the vertex where the stored turns meet the free cord);
every drawn point of a wrap or drum is on its circle within the chord
tolerance; a drum's anchor and the point a turn on keep their place in
the drum's frame; the turns drawn are `wound` over the helix's length a
turn; the line turns by at most 4 deg between segments (in the node's
plane at a tangent point, where the model has a fleet angle), and at a
via with no radius by the trajectory's own angle; a close-up of a wrap
and of a via against committed reference images
(`e2e/rope.spec.ts-snapshots/`); the tooltip on a span, a wrap and a
drum. The runs: the relay fixture, three scenes copied
in as fixtures (`e2e/fixtures/README.md`), the shipped examples drum and
capstan (run by the suite), the reference set's mk2 cycle (every one of
its 4,531 frames) and r4 (a particle run, drawn through its points).
Screenshots, the mk2 drum close up at no, half and full stroke, in
`../out/e2e/rope/`.
`e2e/audit.spec.ts` holds each finding of 1.1.0's UI audit that only the page can show to its fix,
one test named by its findings: an address's frame, keys on each kind
of control and on the 3-D view, the clock after playback, the grid
freed, the tooltip after a zoom, a typed offset bounded, a retry's
frame, a detail level that fails, the run card's counts, the status
line in the window, the address while playing, frames and meshes asked
again after the server was away, the narrow layout at 360 to 950 px,
the home view in the uncovered part, a cord's width on screen, the
camera's keys and the focus rings, a tap on a touch screen, Back and
Forward, the zoom's bounds, the menu's and the error page's words, an
empty root, a scrub ahead of the stream. The server's failures are
made by the browser's request routing. Screenshots in `../out/e2e/audit/`.
`e2e/features.spec.ts` holds the read-out, the plot, the selection, the
standard views and the triad to the run's files: every
read-out number against `trajectory.npz` (within the frames' float32)
and `tendon.npz` (`q`, `drive`, `stop_force`: number for number) on the
relay and counterweight fixtures and the reference set's mk2 cycle and
r4; each plotted series against the files, the playhead, the pointer's
value and a press's seek; hover, row marks, click, drag, keyboard and
tap selection, and the capstan example's mesh-less post picked by its
glyph; each standard view's direction and distance with the model's
box corners inside the uncovered view; the triad's arrows against the
projections of the world's axes and gravity, the grid's square; all of
it at 360 px by touch. Screenshots in `../out/e2e/features/`.
`e2e/walk.spec.ts` holds the closing walk-through's round 1 on the runs
it was seen on (the carriage, counterweight, tackle, winch, relay and
faults fixtures, the shipped stop and faults): no read-out line or plot
label in e-notation at the start and the end, every body and every
quantity; each mesh detail level's label equal to the faces the run's
card counts drawn; an event's values in units in its row and under the
track (at 360 px too), the cord's limit in its row and across its plot
at its height; the drum pointed at staying under the pointer as the
wheel closes in (a middle drag leaving the point the view looks at); the
section's and detail menus' words whole. Screenshots in
`../out/e2e/walk/`. `e2e/walk2.spec.ts` holds round 2 (the six
fixtures, each laid out as `<name>/<name>.isim`): a tooltip over the
View panel alike pixel for pixel with the panel's words there and
gone, both themes; every file tree name whole at 130 % text with
monospaced figures (the open files panel's width grows with the text
size, and a row's meta gives way before its name), each event value
whole on its line; the track reached by Tab after the plot's menu and
moved by its keys; Tab kept inside the settings both ways and Escape
closing them from the panel, from a control behind and with nothing
focused; at 360 px by touch, a tap's tooltip gone after a tap on the
timeline or a button. Screenshots in `../out/e2e/walk2/`.
`e2e/walk3.spec.ts` holds round 3 (counterweight, tackle and relay laid
out the same way): the plot's labels, value and menu in inches and
then lbf, each number the millimetres' or newtons' converted; the
detail menu's levels all different (relay one, tackle two), each level
asked for shown as the one the run's card counts, the settings' level
words whole at 100 and 130 %; the Tab order at 1400 and 360 px from a
run opened by its address (the settings first, then the files, Components,
View, the 3-D view, the timeline, the page's edge after the track);
`?run=nope%2Fx.isim`'s hint, and an unreadable run after a good one
leaving no detail, grid or plot of it. Screenshots in
`../out/e2e/walk3/`. `e2e/walk4.spec.ts` holds round 4 on the shipped
capstan and faults (run by the suite into its root) and the tackle
fixture: the middle of each of the capstan's markers, where a cord's
end is within the pick's reach, named and chosen as its body, also
where the marker is drawn small (a phone at 360 x 740, tapped; a
folder in a smaller window, the first of a few desktop sizes where
the case holds: 1200 x 580); the rope
away from them still the rope, a click on it choosing nothing; every
point of the tackle's falls drawn over a part still its cord; the
faults run's six events whole in the list at 1400 x 860 with neither
it nor the panel scrolling, the old 160 px and the panel scrolling at
1400 x 560 with the section open, and at 360 px; the infinite depth in
words in the row, its title, the mark and under the view. Screenshots
in `../out/e2e/walk4/`. `e2e/walk5.spec.ts` holds round 5 on the shipped
faults (run by the suite) and the winch, relay and counterweight
fixtures: no boolean written as a word and no "90.000 deg" in the faults run's rows,
titles, marks or the line under the view; at 360 x 740 every body's
name whole in the Components panel, its slider under it, both themes (the
names cut when the rows are put back on one line); the relay's frame
hovered at mid-run keeping the pixels its edges draw, both themes (with
its edges in the unmarked #666 on black they go); "0 ms" to "140 ms"
and "t = 1.55 s / 3.09 s"; the winch's carriage at rest reading "speed:
0 mm/s"; 2 px from the counterweight track's right end its last frame;
the faults run's bar and the View panel not moving as events are
chosen; the Settings panel's "more below" while it scrolls on and gone
at its end; at 360 px the open View panel clear of the title.
Screenshots in `../out/e2e/walk5/`.
`e2e/shell.spec.ts` holds the rule that nothing but
the user's view controls moves the 3-D view: at 1400 x 860, 1000 x 700
and 360 x 740, in both themes, every view opened, switched and closed,
every section folded and unfolded, the sash dragged and reset, the plot
strip, the status line, the events' line, the read-out and the tooltip
shown and gone, and after each the canvas's size, the camera's pose and
projection to the float and the picture to the pixel as they were (a
body chosen or hovered is marked in the picture: there the canvas and
the camera). The mesh detail changed with the View column open, from
the View's menu (each level and back), the Settings' default and
Settings' reset-all, on the reference sample r4 (three levels) at
1400 x 860 dark and 360 x 740 light: canvas and camera to the float
(the meshes are new, so not the pixels). A level picked while the
run's first meshes are held back (r4 and cascade at 1400 x 860): the
run framed - fit, canvas and camera to the float - as a clean open at
that level frames it. No text written down the
screen in any view at three
widths (each element's writing-mode, and the rotation of its transform
and its ancestors'; the check proved on a word turned each way). The
home view in a served folder at 1000 x 700 clear of the open column and
the run's card, kept when the column closes, fitted again into the
larger part by Reset view. The activity bar first in the Tab order, its
icons by Enter, Space and the arrows (round the ends, Home and End), one
view at a time, then the column, the 3-D view and the player, Escape
closing the column; the ruler put out, a distance measured,
cleared and put away in the same no-shift test; the Export
section shown and put away, a picture made (the canvas, drawn at twice
its size for it, back to the pixel), the loop on and off, and a frame
pinned, moved and let go; since 1.17.0 a run's joints' reactions (the
ladder's two-link chain: each link hovered, its tooltip naming its
joint's reaction, each body's reaction force and moment plotted, the
read-out table chosen). Screenshots in
`../out/e2e/shell/`.
`e2e/view.spec.ts` reads each of the view's tasks as a
number: every event of the shipped faults run chosen in turn, its mark
naming the cord, segment, node and body its `events.csv` row names and
drawn there (each sleeved segment's place the span from that node), gone
with a step; the orthographic box kept by Reset view and the three
standard views, a cord picked under it, an equal step near and far
equal on screen; the ruler on the relay as a scene alone reading the
distance between three pairs of body frames against `scene.json`'s
positions to 1e-6 m, in mm and in inches, an angle among three frames to
1e-6 deg, a surface point off every frame and cord, and Escape's order;
the lift chosen by a click and boxed, Escape letting it go before the
column; a turn on the relay's drum named in its tooltip and choosing the
drum; one "+" press 0.9 of the distance; the Up warning on the relay
and none on the faults run (no gravity); the faults run's markers at 4
px or more out to the far zoom bound; the grid's square round in mm, in
and m; a reload keeping a hidden body, the orthographic box and the
camera to 1e-9 m, a new visit not. Screenshots in `../out/e2e/view/`.
`e2e/export.spec.ts` holds the loop (round from the last
frame and on; off, stopped at the last); a pinned frame's ghost at
`trajectory.npz`'s frame-0 poses to float32, the picture changed where
the body was, the read-out's travel now, pinned and their difference
against the files within the words' last place, the plot's pinned
tension and difference against the files; the PNG saved at the window's
size and at 2x (its header's width and height), its pixels the canvas's
own to the pixel without panels, the card drawn in with them, 2x
sampled against the view; the CSV saved and read back, the plotted
tension `trajectory.npz`'s float32 number for number, each stop's force
`tendon.npz`'s number for number, each slide's travel to the float32
frames' bound, the header's units N, mm and s, then lbf and in; the
clock's zeros, the legend's one-line title and its 0 and "peak" ends,
the card's points drawn equal to the ropes', the tooltip's words, the
ruler's label inside the view with its point at the edge, the shipped
faults run's route_through_body row at 100 and 130 % text; the limit
label crossed by no segment of the trace; the capstan's front coil
read and said; the 404 page and its link back, the API's JSON 404
unchanged; the example folder grouped in the tree; since 1.17.0 each
body's joint reaction on the ladder's two-link chain, its force and
moment plotted and in the CSV equal to the size of `tendon.npz`'s
`reaction_force` and `reaction_moment` vectors number for number, in
the read-out table with every body's, and each link hovered at two
frames naming its joint's reaction in N and N m and in the automatic
unit, at 1400 x 900 and 360 x 740. Screenshots in
`../out/e2e/export/`.
`e2e/chain.spec.ts` holds serial joints on the elbow
fixture and `tests/fixtures/chain/moved_start.json`: the forearm drawn at its
frames' X and Q exactly, its frame (the ruler's snap point) within
1e-6 m of where the upper arm's pose carries the elbow and the scene's
220 mm from the upper arm's at every frame looked at; the Components view's
"hinge on Upper" and the read-out's "angle on Upper" against
`tendon.npz`'s `q` to float32; the moved chain's carriage, a slide on a
turning arm, its "travel on Arm" and its plot against `q` at every frame
(measured along its world axis from frame 0 it would read 12.0 mm at
frame 7, where `q` has moved 35 mm); a plane
carried by the forearm fixed in its frame and through the elbow's pivot;
the pinned frame's ghost at frame 0's X; the moved chain's overload mark
ending at Tip's tie as Tip's pose puts it. Screenshots in
`../out/e2e/chain/`, at 1400 and 360 px.

`e2e/spring.spec.ts` (since 1.6.0) holds the linear springs on
`e2e/fixtures/spring.json` (a weight hung from the world by a preloaded
spring and held to a frame by a second), as a scene alone and as its
run made by the suite: both springs listed and drawn, a world end where
the scene writes it, the pixels at each coil's middle lit, each named
under the pointer with its k and its force k (L - L0) (the preload's
500 mN at the lay), the hang's end at the weight's frame position at the
run's last frame, a tap naming it at 360 px, the camera and canvas the
same with the springs as without them, and a server that refuses
`springs` (422) leaving the cords drawn. Screenshots in
`../out/e2e/spring/`, both themes, at 1400 and 360 px.

`e2e/components.spec.ts` (since 1.7.0) holds the side column to the
server: for the spring fixture as a scene alone and as a run, and for
the faults example run, every kind of element the server reports (each
list of named elements in `/api/run` and `/api/nodes?springs=1`, never
typed) has its section in Components, its count and a row an element in
the server's order, so a kind the server grows fails it until the
column lists it (`components.test.ts` holds the same rule over the
column's builder, `components.ts`, on the server's own fixtures). Then,
at 1400 and 360 px, each spring's row pointed at marks its coil (the
pixels at its middle change) and its row, its box hides it (not drawn,
not picked) and shows it, and the pointer on each coil marks its row.
`e2e/shell.spec.ts`'s item 7 holds the view still through the Springs
section folded, a row pointed at, a spring hidden and shown, at three
sizes in both themes. Screenshots in `../out/e2e/components/`.

`theme.test.ts` holds every pair of the palette's cord colours at least
20 apart in CIEDE2000, and `e2e/polish.spec.ts` measures the pixels
drawn: a loaded and a slack cord and the background at least 10 apart,
the legend's swatches (stored among them) 20. Since 1.5.0 no run in the
suite draws the stored colour (a turn on a drum takes its cable's
colour, and no cable there is wholly wound), so it is held apart by its
swatch alone.
