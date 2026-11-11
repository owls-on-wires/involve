# The Involve viewer app

The web app `involve serve` shows: the bodies of a run in 3-D, the cords
coloured by tension, a play / scrub timeline over the frames with the
run's events on it, section cuts and per-body opacity, a tooltip with a
cord's tension under the pointer. View only: runs are made by `involve run`.

The file panel (rung N.2, `src/tree.ts` builds the tree, `src/filetree.ts`
draws it) is a tree of what the server serves, at the left edge: its
roots at the top (each named by its folder, with as many parent folders
as tell two of the same name apart), then the folders on disk, then the
items - a run (a loose run is its folder, one item), a scene alone, a
container (`.isim`, `.iscene`) - each with a kind mark (`run`, `scene`,
`isim`, `iscene`) and, for a run, its frames and duration. A folder that
holds nothing openable is not shown (the tree is made from `/api/runs`,
not from the disk). An unreadable item is greyed, the server's reason on
hover, and opens onto the error page. A click opens an item; the open
one is highlighted and its folders opened, also from a `?run=` address;
folders open and shut (a click on the name of a plain folder, or its
arrow), and which are open is remembered in the browser (`localStorage`;
roots start open, folders shut); the filter narrows the tree to the
items whose path or id holds every word typed, and their folders
(Escape clears it); "refresh" asks for the list again (the server walks
its roots for every `/api/runs`) and keeps the open run as it is. From
the keyboard: Tab reaches the tree (one row takes the focus), Up and
Down move, Right opens a folder or steps in, Left shuts it or steps
out, Home and End, Enter or Space opens an item; those keys stay in the
tree, so the timeline's arrows and Space work wherever else the focus
is but a field. The panel collapses to a strip with its button; it
starts as one when the server has a single item (the VS Code editor,
`involve view FILE`) or the window is under 900 px wide. The bodies and
cables list sits beside it, after the strip when it is shut.

A body with no mesh is drawn from its scene (rung N.4, `src/glyphs.ts`):
a wrap or drum on it as a see-through cylinder with a dashed outline at
the node's radius (a drum spans the cord wound on it, and its anchor's
line is solid, so it is seen to turn), a cord's end as a knot, a hole
as a ring, a moving body as a marker at its centre of mass - each sized
to its mechanism (the bodies its cords join), not to the whole scene.
A scene alone draws its cords as laid; a run whose cords never carry
load says so in the legend instead of showing a scale.

The section (rung N.1, `src/section.ts`) cuts the bodies by a plane
placed by a reference the user picks in the panel: world X, Y or Z; any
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
exact offset; "flip" keeps the other half; "cut cords" cuts the cords as
well (by default only the bodies are cut: the cords inside them are what
a cut is for). The panel names the plane by what defines it and gives
the default's reason: the slides' axis when every sliding body shares one
(a telescoping part opens cut lengthwise, as before), else world up. The
settings stay through a change of frame or mesh detail; opening another
run takes its own default axis.

TypeScript, Vite and three.js (0.160.0), no framework. The server's API
and the binary frame and mesh formats (`IVF1`, `IVM1`) are in
`PROTOCOL.md`.

## Build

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

## Test

```
npm test                     # vitest: the decoders, playback, the tension colours, the glyphs, the section, the file tree
npm run e2e                  # @playwright/test: e2e/, against the binary's server
```

The e2e suite needs the reference set's viewer runs (`../reference/V/runs`),
a release binary built after `tools/build-app.sh` (`INVOLVE_BIN` names
another), and Chromium (`CHROMIUM_PATH`; Playwright's own browser download
is not used: install with `PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1`).
`e2e/server.spec.ts` checks every server answer against the files
themselves (its own npz reader, the scene JSON, the STL);
`e2e/app.spec.ts` drives the page: each sample run plays, events on the
timeline, sections and hover, playback while still streaming, and the
frame rate (written with screenshots to `../out/e2e/`).
`e2e/examples.spec.ts` opens the five shipped examples (`../examples/`,
run by the suite into `.isim` files in a temporary root), each as a
scene alone and as a run, and holds each to what it should show: the
scene's cords listed and drawn, something drawn at every wrap and drum,
the legend's words for a run with no load; screenshots, with close-ups
of the drum and of the faults example's set-ups, in
`../out/e2e/examples/`. It needs no reference set.
`e2e/section.spec.ts` holds the section tool to where it says it cuts,
on the general-mechanism fixture (`e2e/fixtures/relay.iscene`, from
`involve-examples`; its README says where it came from) and on r4: each
reference's plane checked against the scene, and on the pixels with the
camera in the plane (the plane seen edge-on is a line: material on both
sides uncut, none beyond it cut); a plane carried by the hinged crank
staying on it through the run; the fixture with its slides made fixed
(no slide offered, a world default); the "move" slider's ends each
cutting something; the settings kept through a change of frame and of
detail; r4's default cut the same plane and the same picture as the
first cut's. Screenshots in `../out/e2e/section/`.
`e2e/tree.spec.ts` holds the file tree to GOAL.md's N.2 over a root the
suite builds from `../examples/` with the binary (no reference set):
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
