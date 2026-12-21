# Involve UI server: protocol v1

<!-- Copied by tools/gen_format_docs.sh (crates/involve/tests/docs.rs) from ui/PROTOCOL.md, word for word. Do not edit: edit ui/PROTOCOL.md and run the script; a test compares this file with its source. -->

HTTP on loopback (default `127.0.0.1:8790`), JSON for descriptions, two small
binary formats for the bulk data (frames, meshes). All binary is
little-endian and 4-byte aligned; floats are IEEE float32 (display precision:
the trajectory itself is float64, and stays the reference).

A **run id** is `<root number>/<path under that root>` of the run's
`trajectory.npz`, or of its scene JSON when the run is a scene alone
(e.g. `0/ui-samples/capstan/trajectory.npz`). Ids are keys into the server's
index, never paths it opens: an id with `..`, `.`, an empty component, a
leading `/`, a backslash or a NUL is refused with 400; an unknown id is 404;
a file a scene names outside every root (a mesh at `../../x.stl`) is 403;
a run whose scene or trajectory this server's reader refuses (a newer format
version, a corrupt file) is 422 with the reader's message as `detail`.

**Bounds** (`/api/status` reports each, the binary's
`involve_viewer::config` defines them).  A request line past 16 KiB is
414; a header line past 16 KiB, more than 100 header lines or more than 64
KiB of head 431 (these three without a body: the server has not read the
request).  A URL (path and query) past 8 KiB is 414, more than 16 query
parameters, a value past 4 KiB or a run id past 2 KiB 400, each with a
`detail`.  A connection waiting 30 s for its next request is closed; a
head not in within 10 s of its first byte is 408; an answer not produced
within 30 s is 503 with `Retry-After: 1` (what was loaded stays loaded:
asking again goes on), except a mesh's decimation, bounded on its own: at
most `jobs` at once (`involve serve --decimate-jobs N`, default half the
cores), a queue of `queue` requests waiting at most 120 s, one
decimation at most 300 s; a full queue is 503 with `Retry-After: 5`, a
wait past its bound 503 with `Retry-After: 30`, a decimation past its
time 503 (nothing cached: ask for fewer faces, or 0).  An answer must be
written within 60 s; a body is never read: one of at most 1 MiB is
drained within 5 s, a larger one closes the connection.  At most 256
connections (503, `Retry-After: 1`, past it).  A run whose display
frames (float32) would take more than 512 MiB is 422 naming its numbers,
as is a `summary.md` or `events.csv` past 64 MiB or a container's
trajectory past 1 GiB.  While the server shuts down (SIGTERM, SIGINT) a
new connection is refused and a request on an open one is 503 with
`Retry-After: 1`.

A root is a folder or one container file (`.isim`, `.iscene`; the
`involve-container` crate specifies them). A container is listed as the
folder it unpacks to: its `name` is its path under the root without the
extension, its `scene` that name with `/scene.json`; its id is
`<root number>/<path of the container file>` (for a root that is a
container, the file's name: `0/arm.isim`). Every endpoint answers for a
container's members as for the loose files: a mesh is read from
`meshes/` inside the file, and cached keyed on the container's real path,
size, mtime, the member's name and the budget. Hidden files are not
listed.

## Endpoints

| Request | Answer |
|---|---|
| `GET /api/runs` | `{roots, runs: [{id, name, kind: "trajectory" \| "scene", root, path, scene, frames, t0, t1, duration, output_rate, scenario_duration, bodies, cables, has_events, events}]}` - a broken file is listed with `error`, and so is a scene alone (a folder's or an `.iscene`'s) that `/api/run` would refuse, its `error` the refusal (`SceneError: <field>: expected ...; found ...`); the roots are walked again for every request, so asking again is a refresh |
| `GET /api/run?run=ID[&chain=1][&looks=1][&display=1]` | the scene summary (below). `chain=1` (an addition within protocol 1) adds a last field to each body, `parent`: the body its joint is on (the scene's `bodies[].parent`, a serial joint), or null for the world. `chain` is read as `bends` is (a whole number, above 0 meaning 1; 422 naming it otherwise); without it, or with `chain=0`, the answer is byte for byte what it was. Bounded as the plain answer is (the scene's bodies, at most the scene format's). `looks=1` (since 1.7.0, an addition within protocol 1) adds a last field to each body and each cable, `color`: the scene's own colour (`bodies[].color`, `cords[].color`, `"#rrggbb"`), or null where it gives none (a particle cable's format has none); after `parent` when both are asked. It is not `colour`, the kind's palette colour, which stays as it was. `looks` is read as `bends` is (422 naming it otherwise); without it, or with `looks=0`, the answer is byte for byte what it was. Bounded as the plain answer is (one value more an item). Since 1.19.0 (an addition within protocol 1, no parameter) a body of more than one coordinate (`kind` `ball`, `cylindrical`, `universal`, or `free`) carries a last field `joint`, after `parent` and `color` when they are asked: its kind, its coordinates' names and the scene's point and axes (below); `kind_colours` lists `ball`, `cylindrical` and `universal` each only in a scene with one; every other body and summary is byte for byte what it was. Bounded as the plain answer is (at most 6 names and 12 numbers more a body). `display=1` (since 1.23.0, an addition within protocol 1) adds a last field to each cable, `width` (after `looks`' `color` when both are asked): a cord's display width (`cords[].width`, so a flat belt reads as one), or null where the scene gives none and for a particle cable; since 1.23.0 it adds a last field to each body too, `shape` (after `joint` when it has one): the box or cylinder the scene gives it to draw where it has no mesh (`bodies[].shape`), as the scene file gives it (a scene Involve wrote: its written form), or null. `display` is read as `looks` is (`-1`, `x`, `1.5` and empty 422 naming `display`); without it, or with `display=0`, the answer is byte for byte what it was. Bounded as the plain answer is (one value more a cable; at most 1 name and 10 numbers more a body, the shape's whole form: a box's 3 sides and its offset's 3 and 4) |
| `GET /api/frames?run=ID&start=I&count=N` | a frame chunk (`IVF1`, below), frames I .. I+N-1, clamped to the run; N defaults to the summary's `chunk_frames` and is capped at 16 MB of records; 416 if I is past the end; 404 for a scene alone |
| `GET /api/mesh?run=ID&body=NAME&faces=B` | the body's mesh (`IVM1`, below) at no more than B faces (default `display_faces`, 50 000; `0` = as written), header `X-Involve-Faces` |
| `GET /api/events?run=ID[&cords=1]` | `{events: [{t, kind, cable, body, where, values: {k: v}}]}` from events.csv. `cords=1` (an addition within protocol 1) adds a last field to each event, `cord`: the cord its `where` names (the first of `where`'s parts that is one of the scene's `cords`), or null. A run's cords are the scene's `cords`, not the top-level `cables` of the retired particle solver's scenes, so its events' `cable` is null and the cord was left in `where` for the app to find; `cable` keeps that meaning. `cords` is read as `bends` is (a whole number, above 0 meaning 1; 422 naming it otherwise); without it, or with `cords=0`, the answer is byte for byte what it was. Bounded as the plain answer is (events.csv at most 64 MiB) |
| `GET /api/summary?run=ID` | summary.md, text |
| `GET /api/nodes?run=ID&bends=1[&springs=1][&looks=1][&twists=1][&couplings=1][&pins=1][&screws=1][&joint_springs=1][&contacts=1][&laws=1][&forces=1][&stops=1][&display=1][&draw=1][&form=1][&sizes=1][&loads=1]` | the scene's cords with their nodes, each in its body's frame (below) - an addition within protocol 1; `bends=1` adds each via's `bend_radius` (without it, or with `bends=0`, the answer is 1.1.0's byte for byte). `springs=1` (an addition within protocol 1) adds a last field, `springs`: the scene's linear springs (`springs`) with their ends, stiffness, damping, travel and rest length at the lay (below). `springs` is read as `bends` is (a whole number, above 0 meaning 1; 422 naming it otherwise); without it, or with `springs=0`, the answer is byte for byte what it was. Bounded as the turns are: the springs' answer holds at most 1,048,576 values (each number, name and null of it), and a scene whose springs would take more (the format sets no count of springs, and a loose scene file's size is not bounded) is 422 naming `springs`, its count of springs, the values and the cap; asked without `springs` it answers as before. `looks=1` with `springs=1` (since 1.7.0, an addition within protocol 1) adds to each spring, after `max_length`, the scene's `diameter`, `wire_diameter`, `turns` and `color` (each null where the scene leaves it out), counted in the same cap; `looks` is read as `bends` is (422 naming it otherwise); without it, with `looks=0`, or without `springs` (there is then no spring to add them to), the answer is byte for byte what it was. `twists=1` (since 1.9.0, an addition within protocol 1) adds a last field, `twists` (after `springs` when both are asked): the scene's twisted segments with their cords, bodies, surface, laid turns, `max_stretch`, rest length at the lay and their cord's colour (below); read as `bends` is (422 naming `twists` otherwise); bounded as the springs are, at most 1,048,576 values, a scene past it 422 naming `twists`, its count of twisted segments, the values and the cap; without it, or with `twists=0`, the answer is byte for byte what it was. Since 1.10.0 (an addition within protocol 1) a `runner` node answers as one, with its guide and its laid place, `twists` lists a sleeve's every twisted segment, and a runner and a twisted segment give their `bears_on`, each only in a scene that has them (below): every other scene's answer is byte for byte what it was. `couplings=1` (since 1.12.0, an addition within protocol 1) adds a last field, `couplings` (after `twists` when both are asked): the scene's couplings (`couplings`) with their bodies, joints, ratio as the run reads it, efficiency, backlash, pitch radii and each side's pitch geometry in its body's frame (below); read as `springs` is (422 naming `couplings` otherwise); bounded as the springs are, at most 1,048,576 values, a scene past it 422 naming `couplings`, its count of couplings, the values and the cap; a scene with none answers `couplings: []`; without it, or with `couplings=0`, the answer is byte for byte what it was. `pins=1` (since 1.13.0, an addition within protocol 1) adds, only in a scene with one, a last field `pins` (a scene with a pin) and a last field `slots` (a scene with a slot), after `couplings` when both are asked: each pin's and slot's name, bodies by name and index, points in their bodies' frames, axis and (a slot's) line (below); read as `springs` is (422 naming `pins` otherwise); bounded as the springs are, at most 1,048,576 values, a scene past it 422 naming `pins`, its counts of pins and slots, the values and the cap; a scene with neither, an answer without it, and one with `pins=0` are byte for byte what they were. `screws=1` (since 1.14.0, an addition within protocol 1) adds, only in a scene with a screw, a last field `screws` (after `pins` and `slots` when both are asked): each screw's body by name and index, its axis and a point of it in the body's frame, its pitch, hand and thread radius (below); `joint_springs=1` adds, only in a scene with a spring on a joint, a last field `joint_springs` (after `screws` when both are asked): each one's body, joint, axis, stiffness, damping, rest and travel and its coil's looks (below); each read as `springs` is (422 naming `screws` or `joint_springs` otherwise); each bounded as the springs are, at most 1,048,576 values, a scene past it 422 naming the parameter, its count of screws or joint springs, the values and the cap; a scene without one, an answer without the parameter, and one with it `=0` are byte for byte what they were. `contacts=1` (since 1.15.0, an addition within protocol 1) adds a last field `contacts` (after `joint_springs` when both are asked): each contact's name, its bodies by name and index, both guides as data (kind, shape and parameters in their bodies' frames) and its friction coefficient (below); read as `springs` is (422 naming `contacts` otherwise); bounded as the springs are, at most 1,048,576 values, a scene past it 422 naming `contacts`, its count of contacts, the values and the cap; a scene with none answers `contacts: []`; without it, or with `contacts=0`, the answer is byte for byte what it was. `laws=1` (since 1.16.0, an addition within protocol 1) adds a last field `laws` (after `contacts` when both are asked): each law's name, its bodies by name and index, `body_a`'s joint axis and a point of it in its frame, its sense, interp and period, the follower's point on `body_b`, its friction coefficient and its profile as drawn, a polyline in `body_a`'s frame (below); read as `springs` is (422 naming `laws` otherwise); bounded as the springs are, at most 1,048,576 values, the profiles' points reckoned from the tables before any is laid, a scene past it 422 naming `laws`, its count of laws, the values and the cap; a scene with none answers `laws: []`; without it, or with `laws=0`, the answer is byte for byte what it was. `forces=1` (since 1.20.0, an addition within protocol 1) adds a last field `forces` (after `laws` when both are asked): each force law's name, kind (`magnet`, `damper` or `bumper`), its two ends (bodies by name and index, points in their frames) and its kind's law parameters as the scene format names them (a magnet's `F0` and `g0`, or its `table`; a damper's `damping`; a bumper's `stiffness`, `damping` and `rest_length` at the lay, null where the model refuses the scene), and with `looks=1` its `color`, its kind's (below); read as `bends` is (`-1`, `x`, `1.5` and empty 422 naming `forces`); bounded as the springs are, at most 1,048,576 values, a scene past it 422 naming `forces`, its count of force laws, the values and the cap; a scene with none answers `forces: []`; without it, or with `forces=0`, the answer is byte for byte what it was. `stops=1` (since 1.23.0, an addition within protocol 1) adds a last field `stops` (after `forces` when both are asked): each stop's name as the run names it, its bodies by name and index and both face guides as data (`point`, `normal` and the face's extent, an annulus's `radius_in` and `radius_out`, a rectangle's `u` and spans, in their bodies' frames) (below); read as `springs` is (`-1`, `x`, `1.5` and empty 422 naming `stops`); bounded as the springs are, at most 1,048,576 values, a scene past it 422 naming `stops`, its count of stops, the values and the cap; a scene with none answers `stops: []`; without it, or with `stops=0`, the answer is byte for byte what it was. `display=1` (since 1.23.0, an addition within protocol 1) adds to each entry of each kind asked its display fields (the scene's own, each null where the scene gives none), after every other field of the entry: a `wrap` node's `width` and `color`, a `drum` node's `length` and `color`, a coupling's `face_width`, `teeth_a`, `teeth_b`, `drawn_radius_a`, `drawn_radius_b` and `color`, a pin's and a slot's `diameter`, a screw's `diameter`, a contact's `color`, a force law's `size` and `scene_color`, a stop's `depth` and `color` (below); read as `looks` is (`-1`, `x`, `1.5` and empty 422 naming `display`); each kind's fields counted in that kind's cap (1,048,576 values, a scene past it 422 naming the kind's parameter); without it, or with `display=0`, the answer is byte for byte what it was. `draw=1` (since 2.0.0, rung AN.8, 2.0.0's item 4, an addition within protocol 1) adds to each entry of each kind asked its scene `draw` (`true`, `false`, or null where the scene gives none), as the entry's last field, after its display fields: a cord's, a `wrap` or a `drum` node's (no other node takes it), a spring's, a joint spring's, a screw's (its `joints[]` entry's), a coupling's, a pin's, a slot's, a law's, a force law's, a stop's and a contact's; a twisted segment takes none (below); read as `display` is (`-1`, `x`, `1.5` and empty 422 naming `draw`); each counted in its kind's cap (1,048,576 values, a scene past it 422 naming `draw`, the list, its entries, the values and the cap); without it, or with `draw=0`, the answer is byte for byte what it was. `form=1` (since 2.0.0, rung AN.9, 2.0.0's item 4, an addition within protocol 1) adds to each spring and each joint spring (`springs=1`, `joint_springs=1`) its drawn form as its last four fields, after `draw` when both are asked: `form` (`"helical"`, `"spiral"`, `"leaf"` or `"strut"`), `length`, `width` and `rod` (m), each null where the scene gives none (below); no other entry takes them; read as `draw` is (`-1`, `x`, `1.5` and empty 422 naming `form`); counted in each list's cap (1,048,576 values, a scene past it 422 naming `form`, the list, its entries, the values and the cap); without it, or with `form=0`, the answer is byte for byte what it was. `sizes=1` (since 2.0.0, rung AN.10, 2.0.0's item 4, an addition within protocol 1) adds to each slot, contact, law, force law and coupling the sizes the scene gives it, as its last fields, after `draw` when both are asked: a slot's `length`, a contact's and a law's `size`, a force law's `length`, a coupling's `kind` (`"gear"`, `"rack"`, `"worm"`, `"bevel"` or `"belt"`), `length`, `z` and `point`, each null where the scene gives none (below); no other entry takes them; read as `form` is (`-1`, `x`, `1.5` and empty 422 naming `sizes`); counted in each list's cap (1,048,576 values, a scene past it 422 naming `sizes`, the list, its entries, the values and the cap); without it, or with `sizes=0`, the answer is byte for byte what it was. `loads=1` (since 2.0.0, rung AN.11, 2.0.0's item 4, an addition within protocol 1) adds a last field `loads` (after `stops` when both are asked): each load's name by its place (`load 1`, `load 2`, ...: the scene names none), its body by name and index, its point in the body's frame (the scene's, or the body's centre of mass, `at_com` saying which) and its force table as the scene gives it, with `display=1` its `color` and with `draw=1` its `draw` last (below); read as `stops` is (`-1`, `x`, `1.5` and empty 422 naming `loads`); bounded as the springs are, at most 1,048,576 values, a scene past it 422 naming `loads`, its count of loads, the values and the cap; a scene with none answers `loads: []`; without it, or with `loads=0`, the answer is byte for byte what it was |
| `GET /api/turns?run=ID&start=I&count=N[&joints=1][&springs=1][&twists=1][&runners=1][&couplings=1][&pins=1][&screws=1][&joint_springs=1][&contacts=1][&laws=1][&reactions=1][&coords=1][&forces=1]` | each tendon cord's wrap angles and drums' wound lengths for frames I .. I+N-1, read from the run's `tendon.npz` (below) - an addition within protocol 1; `count` defaults to, and is capped at, as many frames as fit in 1,048,576 values (clamped to the run; with `joints=1` the joints' values count too); 416 if I is past the end; 404 for a scene alone or a run with no `tendon.npz`; 422 naming the file if it is not a tendon.npz of this scene's cords. `joints=1` adds each moving body's drive and each stop's force over the same frames (below); `joints` is read as `bends` is, a whole number with any value above 0 meaning 1 (422 naming it if it is not a whole number 0 or more: `-1`, `x`, empty); 422 naming the file if the file's `dofs` and `stops` are not the scene's joints. Without it the answer is byte for byte what it was. `rates=1` with `joints=1` adds each moving body's `rate` (below), read as `joints` is and refused by name as it is; its values count toward the cap too; without it, or without `joints`, the answer is byte for byte what it was. `springs=1` (since 1.7.0) adds a last field, `springs`: each linear spring's force and length over the same frames, from the file's `spring_force` and `spring_length` (below), after `joints` when both are asked; read as `joints` is and refused by name as it is (422 naming `springs`); 422 naming the file if its `meta.springs` are not the scene's springs; its values (two a spring a frame) count toward the cap; without it, or with `springs=0`, the answer is byte for byte what it was. `twists=1` (since 1.9.0) adds a last field, `twists`: each twisted segment's twist angle and helix length over the same frames, from the file's `twist_angle` and `twist_length` (below), after `springs` when both are asked; read as `joints` is and refused by name as it is (422 naming `twists`); 422 naming the file if its `meta.twists` are not the scene's twisted segments; its values (two a twisted segment a frame) count toward the cap; without it, or with `twists=0`, the answer is byte for byte what it was. `runners=1` (since 1.10.0) adds a last field, `runners`: each runner's place along its guide, normal force and friction over the same frames, from the file's `runner_z`, `runner_normal` and `runner_friction` (below), after `twists` when both are asked; read as `joints` is and refused by name as it is (422 naming `runners`); 422 naming the file if its `meta.runners` are not the scene's runners; its values (three a runner a frame) count toward the cap, its three arrays within `VIEW_FIELDS_MAX` bytes; without it, or with `runners=0`, the answer is byte for byte what it was. `couplings=1` (since 1.12.0) adds a last field, `couplings`: each coupling's transmitted force or torque, its relative coordinate `d` and its loss over the same frames, from the file's `coupling_force`, `coupling_d` and `coupling_loss` (below), after `runners` when both are asked; read as `springs` is and refused by name as it is (422 naming `couplings`); 422 naming the file if its `meta.couplings` are not the scene's couplings; its values (three a coupling a frame) count toward the cap, its three arrays within `VIEW_FIELDS_MAX` bytes; a run with none answers `couplings: []`; without it, or with `couplings=0`, the answer is byte for byte what it was. `pins=1` (since 1.13.0) adds, only in a run with one, a last field `pins` (a run with a pin) and a last field `slots` (a run with a slot), after `couplings` when both are asked: each one's normals and its reaction's components along them over the same frames, from the file's `pin_reaction` and `slot_reaction` (below); read as `springs` is and refused by name as it is (422 naming `pins`); 422 naming the file if its `meta.pins` or `meta.slots` are not the scene's pins or slots, or an entry of them is not `{name, normals}` as its kind has them; its values (two a pin and one a slot a frame) count toward the cap, its two arrays within `VIEW_FIELDS_MAX` bytes; a run with neither, an answer without it, and one with `pins=0` are byte for byte what they were. `screws=1` (since 1.14.0) adds, only in a run with a screw, a last field `screws` (after the pins' when both are asked): each screw's turn and friction torque over the same frames, from the file's `screw_turn` and `screw_torque` (below); `joint_springs=1` adds, only in a run with a spring on a joint, a last field `joint_springs` (after `screws` when both are asked): each one's moment and its joint's coordinate over the same frames, from the file's `joint_spring_moment` and `joint_spring_q` (below); each read as `springs` is and refused by name as it is (422 naming `screws` or `joint_springs`); 422 naming the file if its `meta.screws` or `meta.joint_springs` are not the scene's; their values (two an item a frame) count toward the cap, each pair of arrays within `VIEW_FIELDS_MAX` bytes; a run without one, an answer without the parameter, and one with it `=0` are byte for byte what they were. `contacts=1` (since 1.15.0) adds a last field `contacts` (after `joint_springs` when both are asked): each contact's normal force, friction force (a world vector), gap and contact point (a world point) over the same frames, from the file's `contact_normal`, `contact_friction`, `contact_gap` and `contact_point` (below); read as `springs` is and refused by name as it is (422 naming `contacts`); 422 naming the file if its `meta.contacts` are not the scene's contacts; its values (eight a contact a frame) count toward the cap, its four arrays within `VIEW_FIELDS_MAX` bytes; a run with none answers `contacts: []`; without it, or with `contacts=0`, the answer is byte for byte what it was. `laws=1` (since 1.16.0) adds a last field `laws` (after `contacts` when both are asked): each law's force, gap and friction over the same frames, from the file's `law_force`, `law_gap` and `law_friction`, and its `body_a`'s coordinate wrapped into its table, from the file's `q` (below); read as `springs` is and refused by name as it is (422 naming `laws`); 422 naming the file if its `meta.laws` are not the scene's laws or its `meta.dofs` not the scene's moving bodies; its values (four a law a frame) count toward the cap, the arrays it reads within `VIEW_FIELDS_MAX` bytes together; a run with none answers `laws: []`; without it, or with `laws=0`, the answer is byte for byte what it was. `reactions=1` (since 1.17.0) adds a last field `reactions` (after `laws` when both are asked, so after `runners` and every field asked): each body's joint reaction, its force and its moment (each a world vector) over the same frames, from the file's `reaction_force` and `reaction_moment` (below); read as `springs` is and refused by name as it is (422 naming `reactions`); 422 naming the file if its `meta.reactions` are not the scene's bodies; its values (six a body a frame) count toward the cap, its two arrays within `VIEW_FIELDS_MAX` bytes together; a run that wrote none (neither a chain nor a pin, or a run before 1.17.0) answers `reactions: []`; without it, or with `reactions=0`, the answer is byte for byte what it was. `coords=1` (since 1.19.0) adds a last field `coords` (after `reactions` when both are asked, so after `runners` and every field asked): each body of more than one coordinate's `q` and `v` (an n-vector a frame) over the same frames, from the file's `q` and `v`, its columns named by `meta.coords` (below); read as `springs` is and refused by name as it is (422 naming `coords`); 422 naming the file if its `meta.coords` are not the scene's coordinates (`body:coordinate`, in order), its `meta.dofs` not each moving body once a coordinate, or the scene has a body of more than one coordinate and the file no `meta.coords`; its values (2 n a body of n a frame) count toward the cap, `q` and `v` within `VIEW_FIELDS_MAX` bytes together; a run with no such body answers `coords: []`; without it, or with `coords=0`, the answer is byte for byte what it was. Since 1.19.0 `joints=1` (with `rates=1`, and `laws=1`'s read of `meta.dofs`) accepts a body named n times in `meta.dofs` exactly when the file has `meta.coords`: each column is then a `joints.dofs` entry of its own, with its coordinate's name (`coord`, below). `forces=1` (since 1.20.0) adds a last field `forces` (after `coords` when both are asked, so after `runners` and every field asked): each force law's force and length over the same frames, from the file's `force_law_force` and `force_law_length` (below); read as `bends` is (`-1`, `x`, `1.5` and empty 422 naming `forces`); 422 naming the file if its `meta.forces` are not the scene's force laws by name and kind, in order, or an entry of them is not `{name, kind}`; its values (two a force law a frame) count toward the cap, its two arrays within `VIEW_FIELDS_MAX` bytes together; a run with none answers `forces: []`; without it, or with `forces=0`, the answer is byte for byte what it was |
| `GET /api/status` | the server's bounds and load (not cached): `{involve, commit, protocol, requests: {in_flight, answer_s}, mesh_cache: {entries, bytes, limit, disk, corrupt_removed}, decimation: {jobs, running, faces, faces_limit, waiting, queue, wait_s, timeout_s, refused}, limits: {...}}` - an addition within protocol 1; `involve` is the binary's version and `commit` the commit it was built from (`unknown` when the build had none), as `involve version` prints them: the app's title shows both |
| `GET /api/docs` | the generated OpenAPI page |
| `GET /` | the web app (`ui/dist`, compiled into the binary), or a placeholder if it is not built |
| any other path | 404. Under `/api` (`/api`, `/api/...`) the API's answer, `{"detail":"Not Found"}` as JSON, as always; anywhere else a page for a person, `text/html; charset=utf-8`, `cache-control: no-cache`, naming the path asked for (escaped) with a link back to the viewer at `/` (`<a id="home" href="/">`) - until then a mistyped address showed the API's raw JSON |

### The run list and the file tree (`/api/runs`)

The app's file tree is built from this answer alone, in the app
(`ui/src/tree.ts`): `roots` gives each root's path in the order the ids
number them; an entry's id says its root (`<root number>/...`) and its
`path` where it is under that root (for a root that is one container,
the container's file name). A path ending in `trajectory.npz` is a loose
run, shown as its folder; `scene.json` is shown as its folder too; any
other scene file, and every container, as an item in its folder. The
server walks its roots afresh on each `/api/runs` (`index.rs`,
`listing`: the walk lists directories; a run's details come from its
cache while its files are unchanged), so the tree's refresh is the same
request again: no parameter was added, and no answer changed.

In 1.2.0 the workbench shell moved the tree into the side
column's Files view and gave the view a "collapse all" and a refresh in
its title (the refresh is this same request); it asks for nothing new,
and no endpoint or answer changed.

The view and the camera of 1.2.0 changed no endpoint or
answer either: an event's place in 3-D is read from what `/api/events`,
`/api/nodes` and the frames already carry (the event's `where` and its
`segment`, `node` or `particle` value; the cords' nodes; the polyline's
points), the ruler from the bodies' poses and the cords' points, and
what a reload keeps lives in the browser's sessionStorage.

### The scene summary (`/api/run`)

```
{ id, name, kind, scene,                       # scene: its path under the root
  bodies: [{index, name, kind, colour, material,
            position, quaternion,              # the scene's initial pose of the body frame (x y z w)
            com,                               # the com in the body frame (from frame 0; see below)
            axis, mesh: {url, faces, display_faces} | {error} | null,
            parent?,                           # chain=1 only: the parent's name, or null
            color?,                            # looks=1 only: the scene's "#rrggbb", or null
            joint?,                            # a body of more than one coordinate only: below
            shape?}],                          # display=1 only: bodies[].shape as the scene gives it, or null
  cables: [{index, name, diameter, route,      # route: the polyline as laid (a scene alone; below), else null
            start, end, points,                # particle range in the trajectory, its count
            break_load, safety_factor, tension_max,
            closed?,                           # true on a closed cord (a belt) only (rung AB.6): below
            color?,                            # looks=1 only: cords[].color, or null
            width?}],                          # display=1 only: cords[].width, or null
  states: {"0": "free", "1": "fixed", ...},     # per-point contact state codes (solver.C_*)
  kind_colours: {fixed: "#...", ...},           # screw only in a scene with a screw body
  gravity,
  time: {frames, t0, t1, output_rate, scenario_duration, t: [...] | null},
  tension: {max, unit: "N"},                    # over the whole run, every cable
  frames: {url, record_bytes, chunk_frames, protocol},
  events: {url, present}, summary_md }
```

**The kinds' colours** (since 1.14.0). `kind_colours` maps each
body kind to the colour a body of it is drawn in, and each body's
`colour` is its kind's: `fixed`, `free`, `slide`, `hinge` and `driven`
always, in that order, and `screw` after them only in a scene with a
`kind: "screw"` body, so the summary of every scene without one is byte
for byte what it was (the five frozen responses holding the map among
them). Since 1.19.0 `ball`, `cylindrical` and `universal`
follow, in that order, each only in a scene with a body of its kind (a
`free` body is coloured as the retired particle solver's was). The app
reads the map as a record, not as a list of kinds.

**The joints of more than one coordinate** (since 1.19.0). In a
scene (an earlier format's run
is read migrated, `docs/migrating.md`) a body whose joint has more than
one coordinate carries a last field, `joint`:

```
joint: {kind,                  # "ball" | "cylindrical" | "universal" | "free": the body's kind
        coords: [name...],     # its coordinates in q's order: ["rx","ry","rz"]; ["turn","travel"];
                               #   ["a","b"]; ["x","y","z","rx","ry","rz"] (a run's meta.coords is
                               #   "body:" before each)
        point,                 # the scene's `point` (a ball's, a universal's centre), else null
        axis,                  # the scene's `axis` (a cylindrical's), else null
        axis_a, axis_b}        # the scene's (a universal's two axes), else null
```

The point and axes are the scene's values as written: world, at the
scene's pose, moving with the body's `parent` (`docs/model.md`, "Bodies
and their joints"); a free body has none (its coordinates are its centre
of mass's travel from the scene's pose and its turn about it). What the
app draws at the joint (a ball's socket at its point, a universal's
cross, a cylindrical's slide and hinge marks) it takes from here, and a
body's coordinates over a run from `/api/turns?coords=1` (below). An
old run's particle scene's `free` body was the retired particle solver's
and carries none, so no summary of a scene without such a body moves (the 150 frozen
responses hold).

**A scene alone's cords**. For a scene alone the cords are
the scene's `cords`, in their order (an old run's particle scene: its
top-level list, each `route` its `points`), each `route` the polyline a
run of it would hold at its first frame - an end's or via's point, a
wrap's in-tangent point, marker and out-tangent point, a drum's
take-off - from the solver's own route geometry at the coordinates a
run starts from (0, or a prescribed joint's value at t = 0). A scene the
solver's model refuses (a moving body with no mass, say) gets the polyline through its
nodes' points at the scene's poses instead (`/api/nodes` says which:
`exact`). Before 1.1.0 a scene alone (one with no run beside it) whose
cords the step's solver lays was summarised from the old format's
top-level particle list, which such a scene leaves empty: no cords, and
`/api/runs` counted 0 for it. This is the one correction to protocol 1's answers that 1.1.0
makes: only such a scene alone's
`/api/run` and its `/api/runs` entry changed; a run's cords are its
trajectory's, and no answer for a run moved (the 150 frozen responses
of `v_reference`, all runs, hold).

Placing a mesh. A frame's body position `X` is the body's **centre of mass**
(the solver's state), not the mesh frame's origin. A mesh vertex `v` (body
frame) is at `X + R(Q) (v - com)`. The summary's `com` is derived from frame 0
(`X0 = position + R(q0) com`), so it is the solver's own com however the
scene declared it. For a scene alone, place the mesh at `position`,
`quaternion`.

**Serial joints**. A body may name a `parent`, the body its
joint is on. A frame's `X` and `Q` are still each body's pose in the
world (the solver composes a child's with its parents'), so the app
places a chained body's mesh by the same rule and composes nothing; its
`angle` is the joint's own, relative to its parent. One correction to
the summary comes with it, as 1.1.0's came with the cords: frame 0 is the
pose at the coordinates a run starts from, so a body of a chain whose
parent (or itself) starts moved, a drive's table not 0 at t = 0, is not
at its scene `position` and `quaternion` there, and the com worked out
from frame 0 as above would be wrong (154 mm on
`tests/fixtures/chain/moved_start.json`'s carriage), and the mesh misplaced with
it. For a body of a chain (one that names a parent or is one) in a
run the summary's `com` is the solver's own: the scene's
`com`, or the origin when it gives none. No run of the 150 frozen
responses has a parent, so none of them moves
(`crates/viewer/tests/chain.rs` places each body of a moved chain on its
parent to 1e-9 m with it). A body on the world that carries nothing
keeps protocol 1's rule, and so its place is off in the same way when its
own drive starts away from 0; changing that would move frozen responses,
so it is left as it is.

### The cords' nodes (`/api/nodes`)

```
{ cables: [{name, diameter,                     # cords, in order (none: a particle scene)
            nodes: [{type, body, body_index,    # "end" | "via" | "wrap" | "drum" | "runner"; the body by name and index
                     point,                     # body frame, m
                     normal?,                   # end, via: the hole's axis, if the scene gives one
                     turns?,                    # via, wrap
                     teeth?,                    # wrap: true on a toothed wrap only (rung AB.6): below
                     axis?, e1?, radius?,       # wrap, drum: the unit axis and in-plane basis
                                                #   (the scene's ref projected off the axis, or the
                                                #   solver's perpendicular), the cord's centre radius
                     pitch?, anchor?, z?,       # drum: as the scene writes them
                     wound?,                    # drum: as written (an angle in rad)
                     psi?,                      # drum: the take-off's angle from the anchor at the lay (rad)
                     guide?, z?,                # runner: below
                     bears_on?}],               # runner, only in a scene that names a bears_on: below
            closed?}],                          # true on a closed cord (a belt) only (rung AB.6): below
  exact }                                       # false: the model refused the scene; psi and a runner's z are null
```

**A runner** (since 1.10.0; `docs/model.md`). A runner node is a
cord's inner node that is not fixed to a point of its body: it slides
along a `cylinder` guide of it, with Coulomb friction, its place along
the guide's axis one of the solver's unknowns. It answers `type:
"runner"`, its `body`, `body_index` and `point` (where the scene lays it,
in the body's frame) as every node, and then:

```
  guide: {name,                                 # the guide's name in bodies[].guides
          axis,                                 # its axis, unit (the scene's made unit, as the solver takes it)
          point,                                # a point of the axis (m, body frame): z is measured from it
          radius,                               # the cylinder's radius (m)
          z0, z1},                              # the track's ends along the axis from point (m)
  z,                                            # its place along the axis at the lay (m): the model's own,
                                                #   the node's point projected on the axis; null when exact is false
  bears_on?: [{cable, cable_index, node}]       # the other cords' nodes its pressure bears on (below)
```

The guide's numbers are the scene's (`bodies[].guides[]`), in the
runner's body's frame, placed as that body's mesh is. At a frame the
runner stands at `point + z axis` on the axis, its place from the run's
`/api/turns?runners=1`; its angle about the axis is not drawn from it (the
fibres are the twisted segments', below). A node of any other type
answers as before, and a scene with no runner answers byte for byte what
it did.

**`bears_on`**: a runner or a twisted segment whose pressure on
its core bears on another cord's `via` or `wrap` on the same body (the
scene's `bears_on`, `docs/model.md`) lists those nodes, each by its
cord's name, its cord's index in `cables` and the node's index in that
cord's route. The field is given on every runner node and every entry of
`twists` (an empty list where it names none) **only when the scene names
a `bears_on` anywhere**; in any other scene neither has the field, so its
answer is byte for byte what it was.

**A belt** (rung AB.6, 1.18.0; `docs/model.md`, "Cords"). A closed cord
(the scene's `closed: true`) has no `end`: its last node joins its first,
and every node is a `via` or a `wrap`. Its entry here ends with `closed:
true`, after its `nodes`, and a toothed wrap (the scene's `teeth: true`, a
timing belt's pulley, on which the cord does not slip) has `teeth: true`
after its `turns`. A cord or a wrap without has no key, so the answer of
every scene with no belt and no teeth is byte for byte what it was. The
scene summary's cable (`/api/run`) has the same `closed: true` after its
`tension_max` (before `looks=1`'s `color`); the app draws such a cord as it
draws the cable, its route closed and with no end marker. Nothing else
changes for a closed cord, because nothing else assumed an end:

- its polyline closes. A run's points (`IVF1`, the summary's `points`)
  are three a wrap and one a via, then the first point's place again, at
  every frame (`trajectory.npz`'s `meta.cables[].closed`, `docs/outputs.md`).
  `start` and `end` stay its particle range. A scene alone's `route` closes
  too, the sketch's included (`exact` false: the nodes' points, then the
  first again);
- its tensions are the cable's: `IVF1`'s `T` a segment of the polyline,
  the float32 of `tendon.npz`'s `tension` column of the cord's segment
  there. A wrap's in-tangent point starts a piece of the segment before
  the wrap, and its marker and out-tangent point pieces of its own (segment
  j runs from node j to node j + 1, the last back to node 0);
- its wraps' angles are `/api/turns`' `theta`, `tendon.npz`'s columns,
  number for number, as an open cord's are;
- its slip at a pulley is the `route_slip` event (`/api/events`, its
  `where` `cord/body`, its values `node`, `ratio`, `bound` and `slide`;
  with `cords=1` its `cord`).

A run's word is its trajectory's meta, read when the file is opened: a
cable's `closed` that is not `true` or `false` is refused (422, naming the
file, the cable's index and the value's type). `/api/run` refuses a run
whose meta and scene disagree on a cable (422, naming the file and the
cable): `closed` set on a cord the scene leaves open (or does not have), or
left off one it closes. Such a file would otherwise draw an open cord as a
loop, or a loop with a gap. Neither field takes a parameter. Each adds one
value per closed cord or toothed wrap, inside the bounds every answer
already keeps. The `api` fuzz target serves the ladder's packed
`belt_ratio`, `belt_slip` and `belt_tensioner` runs and their scenes alone,
and its corpus is seeded with requests to every endpoint over them.

With `bends=1` every via also has `bend_radius`: the radius of the
cord's centre line round the edge or rim guide the scene puts at it
(the guide's own radius plus half the cord, as the design check's
`via_radius` finds it), or null where the scene gives none: there the
model has a corner, and the app draws one.

With `springs=1` the answer has a last field:

```
  springs: [{name,                              # springs, in order
             body_a, body_a_index, point_a,     # the first end: its body by name and index, a point in its frame (m)
             body_b, body_b_index, point_b,     # the second: null and null for the world, the point then the world's
             stiffness, damping,                # k (N/m), c (N s/m; 0 when the scene gives none)
             rest_length,                       # L0 at the lay (m), or null (below)
             min_length, max_length,            # the travel as the scene gives it (m), each null if absent
             diameter?, wire_diameter?,         # looks=1 only: the coil's outer and the wire's
                                                #   diameters (m), as the scene gives them, else null
             turns?, color?}]                   # looks=1 only: the active coils and the "#rrggbb", else null
```

With `looks=1` too (since 1.7.0) each spring has its sizes and its
colour as the scene writes them (the optional fields; the solver
reads none of them, its stiffness is `k`), null for each the scene leaves
out: the app draws a coil at the scene's size where it is given, and at
its own where it is not, and says which.

A spring's force along the line between its two ends is `k (L - L0) + c
dL/dt`, positive stretched. `rest_length` is the solver's own at the lay
(the scene's `rest_length`, or the length at the lay less `preload / k`)
when the solver's model builds and lays the scene; when it does not
(`exact` false, or a lay it refuses) it is the scene's `rest_length` where
the scene gives one, and null for a preload, whose length at the lay only
the model knows. A spring's end is fixed to its body (or to the world), so
the app places it as it places a node (`Placing a mesh`, above) and draws
the spring between its two ends, re-laid at each frame; a scene with no
springs answers `springs: []`.

With `twists=1` (since 1.9.0) the answer has a last field, after
`springs` when both are asked:

```
  twists: [{name,                               # "cable:k": tendon.npz meta.twists' name for it
            cable, cable_index, segment,        # its cord by name and index in cords; the segment k
            body, body_index,                   # the first node's body: the twist's surface is in its frame
            body_b, body_b_index,               # the second node's body
            point, axis, radius,                # the surface (m; the axis not unit), as the scene writes them
            turns,                              # n0, the turns laid at the scene's pose (may be a fraction)
            max_stretch,                        # the design check's bound on length over rest length, or null
            rest_length,                        # L0 at the lay (m), or null (below)
            color,                              # the cord's "#rrggbb", or null
            bears_on?}]                         # only in a scene that names a bears_on (above)
```

A twisted segment is a cord's segment whose length is the helix between
its two nodes, P = sqrt(S^2 + (r theta)^2): S the reach between the
nodes' points along the axis, r the `radius`, theta the twist angle (2 pi
`turns` at the lay, then as the run's `/api/turns?twists=1` gives it;
`docs/model.md`). 1.9.0 twists only a cord of two `end` nodes, so
`segment` is 0 and the cord's nodes in `cables` are its two ends. Since 1.10.0 a sleeve, a route of twisted segments over runners,
lists each of its segments, `segment` k the one its node k starts (between
nodes k and k + 1, named `cable:k` as `tendon.npz` names it), cord by cord
and each in route order; its surface is its runners' guide, given as the
scene's twist on its `end` gives it. The surface (`point`, `axis`, `radius`) is a cylinder in the first
node's body's frame, placed as that body's mesh is; the app draws the
segment as a tube on it between the nodes, its fibres at the frame's
angle, coloured by its stretch, `length / rest_length`. `rest_length` is
the solver's own at the lay (the helix there, less the cord's
pretension's stretch or plus its slack) when the solver's model builds and
lays the scene; when it does not (`exact` false, or a lay it refuses) it
is null: a twisted segment's rest length always needs the lay. A twist
has no colour of its own: `color` is its cord's (`cords[].color`).
A scene with no twisted segment answers `twists: []`. Everything is the
scene's or the lay's, so a run and its scene alone give the same answer.

With `couplings=1` (since 1.12.0) the answer has a last field, after
`twists` when both are asked:

```
  couplings: [{name,                            # couplings, in order: tendon.npz meta.couplings' name for it
               body_a, body_a_index, joint_a,   # the driving body by name and index, its joint: "hinge" or "slide"
                                                #   (a driven body is a hinge; null for a body with none)
               body_b, body_b_index, joint_b,   # the driven body, likewise
               ratio,                           # q_b per q_a, signed, as the run reads it, or null (below)
               efficiency, backlash,            # as the scene gives them (1 and 0 where it leaves them out);
                                                #   the backlash in body_b's units (rad, or m on a slide)
               pitch_radius_a, pitch_radius_b,  # as the scene gives them (m), each null if absent
               pitch_a: {axis, point},          # body_a's pitch geometry in its own frame (below), or null
               pitch_b: {axis, point}}]         # body_b's, likewise
```

A coupling holds `q_b - ratio q_a = d`, `d` within `[-backlash / 2,
backlash / 2]` about its value at the scene's pose (`docs/outputs.md`,
`coupling_d`). `ratio` is the model's own when the solver's model builds the
scene: a typed `ratio` as written, two hinges' pitch radii as their
quotient with its sign from the axes and the centre distance (an
external mesh's negative), a rack's pinion radius as metres of rack a
radian with its sign from the pose (or its inverse, radians a metre,
for a rack written slide first, `pitch_radius_b` on a hinge `body_b`).
When the model refuses the scene
(`exact` false) a typed `ratio` is as written and one the pitch radii
give is null: its sign is the model's reading of the pose.

Each side's `axis` is its joint's unit axis and `point` a point in its
body's frame (m), placed as that body's mesh is: on a hinge the centre
of its pitch circle, on its axis in the mesh's plane (the plane across
the axis through the other body's position for a rack's pinion and for
`body_a` of two hinges; `body_b`'s own position for `body_b`); on a
rack's slide the point of its pitch line nearest the pinion's axis (the
slide's position lies on its pitch line); on a slide coupled to a slide
its own position. The app draws a hinge's pitch circle of
`pitch_radius_*` about `point` across `axis` where the scene gives the
radius (a coupling given by a typed `ratio` has none to draw), and a
rack's pitch line through `point` along `axis`, each turning or sliding
with its body. A scene with no coupling answers `couplings: []`.
Everything is the scene's or the model's, so a run and its scene alone
give the same answer.

With `pins=1` (since 1.13.0) the answer has, in a scene with a pin, a
last field `pins`, and in a scene with a slot a last field `slots` (after
`couplings` when both are asked; after `pins` when the scene has both):

```
  pins: [{name,                           # pins, in order: tendon.npz meta.pins' name for it
          body_a, body_a_index, point_a,  # the first body by name and index, the pin's point in its frame (m)
          body_b, body_b_index, point_b,  # the second body, likewise
          axis}]                          # the pin's axis in body_a's frame, made unit
  slots: [{name,                          # slots, in order: tendon.npz meta.slots' name for it
           body_a, body_a_index, point_a, # the body whose point rides in the slot, the point in its frame (m)
           body_b, body_b_index,          # the slotted body by name and index
           line_point, line_dir,          # the slot's line in body_b's frame: a point (m), its direction made unit
           axis}]                         # the axis the loop turns about, in body_b's frame, made unit
```

A pin holds `point_a` of `body_a` and `point_b` of `body_b` together in
the plane normal to its `axis` (`docs/scene-format.md`); a slot holds
`point_a` on its line, in the direction normal to both the line and
`axis`. The points are as the scene writes them, bit for bit; a
direction is the scene's made unit, as the model reads it (the scene's
reader refuses a zero one). A body's index is its place in the scene's
`bodies` (null for a name the scene does not have, which its reader
refuses). The app draws a pin as a short pin along its `axis` at
`point_a`, which turns with `body_a` (the two points meet at every pose,
to the solve's tolerance), and a slot as its line through `line_point`
along `line_dir` on `body_b`, each named under the pointer with its
reaction (the series below). A scene with neither answers what it did
without `pins=1`, byte for byte, as `tendon.npz` writes neither
`meta.pins` nor `meta.slots` for such a run (`docs/outputs.md`).
Everything is the scene's, so a run and its scene alone give the same
answer.

With `screws=1` (since 1.14.0) the answer has, in a scene with a
screw (a `kind: "screw"` body), a last field `screws`, and with
`joint_springs=1`, in a scene with a spring on a joint (a
`springs[]` entry naming `joint`), a last field `joint_springs`
(after `pins` and `slots` when asked; `joint_springs` after `screws`
when both are):

```
  screws: [{name, index,                  # the screw's body, by name and its place in bodies (the scene's
                                          #   body order: tendon.npz meta.screws' order)
            axis, point,                  # its axis made unit and a point of it, in the body's own frame
            pitch, hand,                  # m a turn (the travel a turn); "right" or "left"
            radius}]                      # its thread's mean radius (m), its joints[] entry's;
                                          #   null where no entry gives one
  joint_springs: [{name,                  # its scene name: tendon.npz meta.joint_springs', in order
                   body, body_index,      # the body whose joint it acts on, by name and index
                   joint,                 # that joint: "hinge" (a driven body's too), "slide" or "screw"
                   axis, point,           # the joint's axis made unit and a point of it, in the body's frame
                   stiffness, damping,    # N m/rad and N m s/rad on a hinge, N/m and N s/m on a slide or screw
                   rest,                  # its rest q0 (rad or m), as the model resolves it
                   travel,                # its max_deflection |q - q0| (rad or m), or null
                   diameter, wire_diameter, turns, color}]  # its coil's looks as the scene gives them, or null
```

A screw turns about its axis through its body's position as it travels
along it (`docs/model.md`, "Bodies and their joints"), so in its body's
frame the axis passes through the origin: `point` is `[0, 0, 0]`, given
so the app need not know it. The axis is the scene's world axis taken
into the body's frame at the scene's pose (`R0^T a`, `R0` the body's
`quaternion`) and made unit. The app draws a screw's pitch line as a
helix of `pitch` a turn about `axis` at `radius` (its own size where
`radius` is null) in the body's frame, so placing it by the body's pose
each frame turns it and carries it with the body; it names the screw
under the pointer with its turn and friction torque (the series below).
A joint spring's `rest` is the model's own `q0`: the scene's `rest`, or
`-preload / k` (0 on a pure damper); where the solver's model refuses the
scene it is worked out by the same rule from the scene's fields. The app
draws it as a coil about the joint's axis, coloured by its moment (the
series below). A scene without a screw or a joint spring answers what it
did without the parameter, byte for byte, as `tendon.npz` writes neither
`meta.screws` nor `meta.joint_springs` for such a run
(`docs/outputs.md`). Everything is the scene's or the model's, so a run
and its scene alone give the same answer.

With `contacts=1` (since 1.15.0) the answer has a last field
`contacts` (after `joint_springs` when both are asked):

```
  contacts: [{name,                       # contacts, in order: tendon.npz meta.contacts' order
              body_a, body_a_index,       # the body of the convex patch, by name and index (null: not the scene's)
              guide_a,                    # its guide as data (below), in body_a's own frame; null: not the scene's
              body_b, body_b_index,       # the body of the surface it meets
              guide_b,                    # its guide, in body_b's own frame
              mu,                         # the friction coefficient the run uses: its own, else the friction
                                          #   table's for the two bodies' materials, else 0
              mu_given}]                  # true where the scene gives the contact's own mu
  guide:     {name, kind, shape, point,   # the scene's guide name and kind ("face", "cylinder", "bore",
                                          #   "edge"); its shape (below); its point (m)
              ...the shape's parameters}  # directions as the solver takes them, the reader's defaults applied
    shape "rectangle" (a face):  normal, u, u0, u1, v0, v1          # point + x u + y (normal x u), m; u in the face's plane
    shape "annulus" (a face):    normal, ref, radius_in, radius_out, a0, a1  # radius_out 1e30: unbounded
    shape "cylinder" (a cylinder or a bore): axis, ref, radius, z0, z1, a0, a1
    shape "torus" (an edge):     axis, ref, radius_major, radius_minor, a0, a1, b0, b1
    shape "fillet" (an edge):    axis, ref, radius_minor, z0, z1, b0, b1
```

A contact is two guides on two bodies that touch (`docs/model.md`,
"Contacts"): `guide_a` the convex patch (a face's `point`, a cylinder, an
edge), `guide_b` the surface it meets (a face, or a bore). Each guide is
the scene's patch as the reader holds it: every field the shape has, its
defaults filled in (an angle range the whole turn, `a0` 0 and `a1` 2 pi),
each direction as the solver takes it, in its body's own frame as the
scene writes it: a `normal` or `axis` is the scene's made unit; a face's
`u` and a guide's `ref` (the direction its angles about the axis or
normal are measured from) are the scene's vector's part
off that normal or axis, made unit (the reader accepts one tilted off it,
and the solver uses that part alone), so `u`, `normal x u` and `normal`
are an orthonormal frame and a rectangle's corners lie on its face; where
the scene gives no `ref` it is the solver's default (`pose::perp` of the
axis: the x axis's part off it, or the y axis's where the axis's x
component is `REF_FALLBACK_X` or more in size), never null for a scene the reader accepts; and a
span's end (`a1`, `b1`) is at most a turn past its start, `a0 + min(a1 -
a0, 2 pi)`, as the solver clamps it (the reader accepts a wider one). A
guide is fixed to its body, so the app places it by the body's pose each
frame, as it places a node. Angles are in rad, lengths in m. A guide of
a kind no contact pairs (`helix`, `aperture`, `rim`; the scene reader
refuses it on a contact) answers its name, kind, shape and point alone.
The app outlines a pair's two patches from them when the contact is
hovered, and names it with its `mu`. A scene with no contact answers
`contacts: []`. Everything is the scene's, so a run and its scene alone
give the same answer.

With `laws=1` (since 1.16.0) the answer has a last field `laws`
(after `contacts` when both are asked):

```
  laws: [{name,                           # laws, in order: tendon.npz meta.laws' order
          body_a, body_a_index,           # the body whose coordinate the table reads (the cam, the wheel),
                                          #   by name and index (null: not the scene's)
          body_b, body_b_index,           # the body whose coordinate the law bounds (the follower, the pawl)
          axis, axis_point,               # body_a's joint axis (unit) and a point of it (its origin), in
                                          #   body_a's own frame: what the profile turns or slides along
          sense,                          # ">=" or "<=", as the scene writes it
          interp,                         # "linear" or "spline", the reader's default ("linear") applied
          period,                         # the table's period in q_a (rad or m), null for none
          point,                          # the follower's point on body_b, in its frame (m), null for none
          mu,                             # the friction coefficient the run uses at the point: its own, else
                                          #   the friction table's for the two bodies' materials; 0 without
                                          #   a point
          profile: [[m, m, m]...]}]       # the profile as drawn, a polyline in body_a's own frame; null
                                          #   where the solver's model refuses the scene
```

A law is a one-sided relation between two joint coordinates, `q_b >=
f(q_a)` or `q_b <= f(q_a)`, its table `f` read between its rows
(`docs/model.md`, "Laws between joints"). It has no shape of its own,
so the server lays its drawing: `profile` is the locus of the follower's
`point` (`body_b`'s origin where the scene gives none) in `body_a`'s
frame as `q_a` runs over the table's rows with `q_b = f(q_a)` (the
solver's own table, its spline where `interp` is `"spline"`), every
other coordinate where a run starts. For a cam under a radial follower
that is the cam's polar plot, the pitch curve; for a ratchet, its tooth
about the wheel's axis, the sawtooth one period long (a periodic table
is drawn over its period once: the app repeats it about `axis` by
`period` for a hinge `body_a`, along it for a slide). The polyline runs
through every row, each piece between two rows split into chords so
none turns a hinge coordinate (`body_a`'s, or `body_b`'s through the
table) by more than a degree (`LAW_DRAW_TURN`, pi / 180 rad), and a
spline's piece into at least `LAW_SPLINE_CHORDS` (8) chords, the last row
closing it; a slide on a slide with a linear table is its rows. The
profile is fixed to `body_a`, so the app places it by that body's pose
each frame and it turns with it; the follower's `point` is fixed to
`body_b` and placed by its pose, on the profile while the law is closed
and off it once the follower lifts. A scene with no law answers `laws:
[]`. Everything is the scene's or the model's, so a run and its scene
alone give the same answer.

With `forces=1` (since 1.20.0) the answer has a last field `forces`
(after `laws` when both are asked):

```
  forces: [{name,                         # forces, in order: tendon.npz meta.forces' order
            kind,                         # "magnet" | "damper" | "bumper"
            body_a, body_a_index, point_a, # the first end: its body by name and index, a point in its frame (m)
            body_b, body_b_index, point_b, # the second: null and null for the world, the point then the world's
            F0, g0, table,                # a magnet only: F0 (N) and g0 (m) of F0 (g0 / (g0 + g))^2 with
                                          #   table null, or F0 and g0 null and table its [[gap m, force N]...]
            damping,                      # a damper only: c (N s/m)
            stiffness, damping,           # a bumper only: k (N/m), c (N s/m; 0 when the scene gives none),
            rest_length,                  #   and its free length L0 at the lay (m), or null (below)
            color?}]                      # looks=1 only: the kind's "#rrggbb" (below)
```

A force law acts along the line between its two points, its force P a
law of that line's length L (a magnet's gap) and its rate, P > 0 a pull
(`docs/scene-format.md`'s `forces[]`, `docs/outputs.md`'s
`force_law_force`): a magnet's pull `F0 (g0 / (g0 + L))^2`
or its table read straight between rows and 0 past the last, a damper's
`c dL/dt`, a bumper's push `k (L - L0) + c dL/dt` while `L < L0`, held
at 0 where that would pull and 0 while open. Each entry carries its
kind's own fields only, under the scene format's names, in the order
above (a magnet's three, a damper's one, a bumper's three). A bumper's
`rest_length` is the solver's own at the lay (the scene's `rest_length`,
or the length at the lay plus `preload / k`) when the solver's model builds
and lays the scene, and null when it does not: the model's refusal of a
bumper is most often its being laid compressed, so the scene's number is
then no length at the lay. With `looks=1` each has its kind's colour
from the server's one table
(`FORCE_COLOURS`: a magnet `#d0453a`, a damper `#8a6fc8`, a bumper
`#a8643a`), as the bodies' kinds have theirs in `kind_colours`; without
`forces`, `looks` adds nothing here. The scene's own colour for a force
law (`forces[].color`) is `display=1`'s `scene_color`
(below), named apart so this `color` stays its kind's. The app draws a magnet as its two
faces, a damper as a dashpot and a bumper as a pad between the two points
placed by their bodies' poses each frame, and names each with its force
(`/api/turns?forces=1`). A scene with no force law answers `forces: []`.
Everything is the scene's or the model's lay, so a run and its scene
alone give the same answer.

### The stops (`/api/nodes?stops=1`, rung AH.1)

With `stops=1` (rung AH.1, 1.23.0) the answer has a last field `stops`
(after `forces` when both are asked):

```
  stops: [{name,                          # "A.fa|B.fb": tendon.npz meta.stops' name, and joints.stops' (its force)
           body_a, body_a_index,          # the first body by name and index (null: not the scene's)
           face_a,                        # its face guide as data, in body_a's own frame (below), or null
           body_b, body_b_index,          # the second body
           face_b}]                       # its face guide, in body_b's own frame, or null
  face: {name, kind: "face",
         shape: "annulus",  point, normal, ref, radius_in, radius_out, a0, a1
       | shape: "rectangle", point, normal, u, u0, u1, v0, v1}
```

A stop (`stops[]`) is two face guides on two bodies that may
meet: its force (`stop_force`) holds them apart and never pulls
(`docs/model.md`). Each face is the guide data a contact's guide is
(`contacts=1`, above): its `point`, its outward `normal` made unit, and
its extent, an annulus's `radius_in` and `radius_out` (m; `radius_out`
the reader's `HUGE`, 1e30, where the scene leaves the face unbounded)
over its span `a0` .. `a1` from `ref`, or a rectangle's `u` and spans
`u0` .. `u1` and `v0` .. `v1` (m). The face is the first face guide of
its name on its body, the one the solver takes; a body the scene does
not have answers a null index and a face it has no face guide of a null
face (the scene reader refuses both by name; the app draws such a face
not at all). The app draws each face as a block behind it, its front
the face at its extent (an unbounded annulus at a share of the scene,
`ui/src/stop.ts`), placed by its body's pose each frame, and names the
stop with its force from `/api/turns?joints=1`'s `joints.stops`, matched
by `name`. A scene with no stop answers `stops: []`. Everything is the
scene's, so a run and its scene alone give the same answer.

### The display fields (`display=1`, rung AH.4)

With `display=1` (rung AH.4, 1.23.0) each
entry of each kind the request asks gains its display fields, the
scene's drawing fields (`docs/scene-format.md`), after every
other field of the entry, each null where the scene gives none:

```
  cables[].nodes[]: type "wrap" ... teeth?,  width, color     # the sheave's width across its cord's plane (m), "#rrggbb"
                    type "drum" ... psi,     length, color    # the barrel's length along its axis (m), "#rrggbb"
  couplings[]: ... pitch_b, face_width,                       # the gears' face width along their axes (m)
               teeth_a, teeth_b,                              # each side's tooth count (a hinge's side; a worm's starts)
               drawn_radius_a, drawn_radius_b,                # each side's pitch radius as the scene gives it (m)
               color                                          # "#rrggbb"
  pins[]: ... axis, diameter                                  # the pin's diameter (m)
  slots[]: ... axis, diameter                                 # the slot's pin's diameter (m)
  screws[]: ... radius, diameter                              # the thread's diameter (m), its joints[] entry's
  contacts[]: ... mu_given, color                             # the mark's colour (its size stays its force's)
  forces[]: ... color?, size, scene_color                     # the glyph's size across its line (m), the scene's "#rrggbb"
  stops[]: ... face_b, depth, color                           # the block's depth behind its face (m), "#rrggbb"
```

### The draw switches (`draw=1`, rung AN.8)

With `draw=1` (rung AN.8, 2.0.0's item 4) each entry of each kind the
request asks gains its scene `draw` (`docs/scene-format.md`: every
drawable element's `true` or `false`), its last field, after its display
fields when both are asked; null where the scene gives none:

```
  cables[]: ... closed?, draw                     # the cord's spans
  cables[].nodes[]: type "wrap" ... color?, draw  # the sheave (a wrap) or the barrel (a drum); no other node
  springs[], joint_springs[]: ... draw            # the coil
  screws[]: ... diameter?, draw                   # the thread's pitch line, its joints[] entry's
  couplings[]: ... color?, draw                   # the pitch circles (both sides)
  pins[], slots[]: ... diameter?, draw            # the pin, the slot's line and its pin
  laws[]: ... draw                                # the profile and the follower's point
  forces[]: ... scene_color?, draw                # the glyph and its line
  stops[]: ... color?, draw                       # the blocks behind both faces
  contacts[]: ... color?, draw                    # the mark
```

What the app draws where the scene gives null is its default for the
kind (`docs/viewer.md`, "What the scene controls": a stop's block, a
sheave, a barrel, a law's profile and a coupling's pitch circles drawn
only on a body with no mesh or shape, every other symbol drawn), and the
View's symbols switches override both for the session; the server only
carries the scene's word. Each entry is matched to the scene's element by
its `name` (a screw's is its body's; a cord and a stop by their place).

### The springs' forms (`form=1`, rung AN.9)

With `form=1` (rung AN.9, 2.0.0's item 4) each spring and each joint
spring the request asks gains the real spring it is drawn as
(`docs/scene-format.md`, `springs[].form`), its last four fields, after
`draw` when both are asked, each null where the scene gives none:

```
  springs[], joint_springs[]: ... draw?, form, length, width, rod
    form    # "helical", "spiral" (a joint spring's), "leaf" or "strut"; null: a helical coil,
            #   or a damper (a barrel and a rod) on a joint spring of stiffness 0
    length  # m: a helical joint spring's coil along its axis, a leaf's blade from its
            #   joint's point, a strut's or a damper's barrel
    width   # m: a leaf's width
    rod     # m: a strut's or a damper's rod diameter
```

The coil's own sizes (`diameter`, `wire_diameter`, `turns`) are where
they were (`looks=1` on a spring, always on a joint spring), and a
leaf's thickness is its `wire_diameter`. Where a size is null the app
draws its rule's (`docs/viewer.md`, "What the scene controls"). Each
entry is matched to the scene's spring by its `name`.

### The sizes from the scene (`sizes=1`, rung AN.10)

With `sizes=1` (rung AN.10, 2.0.0's item 4) each slot, contact, law, force
law and coupling the request asks gains the sizes the scene gives it
(`docs/scene-format.md`), its last fields, after `draw` when both are
asked, each null where the scene gives none:

```
  slots[]: ... draw?, length          # m: the slot's drawn line
  contacts[]: ... draw?, size         # m: the mark's diameter at its largest force
  laws[]: ... draw?, size             # m: the follower point's mark's diameter
  forces[]: ... draw?, length         # m: a damper's barrel (null on a magnet or a bumper)
  couplings[]: ... draw?, kind, length, z, point
    kind    # "gear", "rack", "worm", "bevel" or "belt"; null: the app's rule (a rack on a
            #   hinge and a slide, a gear pair on parallel axes, circles on crossed ones)
    length  # m: a rack's line or a worm's cylinder
    z       # m: the gears' plane along the first hinge's axis from its body's origin
    point   # [x, y, z] m: a point of the gears' plane in body_a's frame
```

The pins, the springs, the screws and the stops take none. Where a size is
null the app draws its rule's (`docs/viewer.md`, "What the scene
controls"), and its read-out says "the rule's". Each entry is matched to
the scene's element by its `name`.

On `/api/run` (the scene summary, above) `display=1` adds each cable's
`width` and, since 1.23.0, each body's `shape`, its last field:

```
  bodies[]: ... joint?, shape     # {type: "box", size: [x, y, z]} or {type: "cylinder", radius, length},
                                  # with "offset": {position?, quaternion?} where the scene gives one, or null
```

The shape is the scene's `bodies[].shape` as the scene file gives it, its
keys, numbers and offset as typed there (a scene Involve wrote: its written
form; key order carries no meaning), each key one the reader accepts
(`docs/scene-format.md`): its sizes full lengths in metres, a cylinder's
axis the shape's own z, centred on the shape's origin, the offset its pose
in the body's frame (left out, the body's own). It is how a body without a
mesh is drawn; the run's mass and inertia are the scene's numbers, never
the shape's, and the design check WARNs where they are far apart
(`SHAPE_INERTIA_FACTOR`, `docs/model.md`).

A coupling's `drawn_radius_a` and `drawn_radius_b` are the pitch radii as
the scene gives them, the ones that derive its ratio or the ones drawn
beside a typed `ratio` (ruling Q2 (a): the ratio rules the solver, the
radii are drawn); its `pitch_radius_a` and `pitch_radius_b` stay what they
were, the radii the ratio is derived from, null beside a typed one. A force
law's scene colour is `scene_color`, named apart from the `color` that
`looks=1` gives it, its kind's palette colour, which stays. The springs'
and the joint springs' display fields are `looks=1`'s and `joint_springs=1`'s
already, and a node of another type (`end`, `via`, a
hole, a runner) gains none. A number is the scene's as its reader bounded
it (`DISPLAY_LENGTH`, `TEETH`), a colour its checked `#rrggbb`; the app
reads each as a hint it may drop, never draws half (`ui/src/api.ts`,
`decodeDisplay`): a field it cannot read is the rule's, and a field of a
newer release it does not know is ignored. The design check WARNs where a
solver field contradicts one (`docs/model.md`, "The design check"), and
nothing else reads them: a run's files are the same with them or without.

Everything is the scene's, or worked out from it as the solver works it
out; nothing comes from a run's files, so a run and its scene alone give
the same answer. The app draws from it what a body with no mesh would
otherwise leave out: a wrap or drum as a see-through cylinder at its
radius less half the cord (a drum over the cord wound on it at the lay,
widened to the take-offs a run's frames show), a cord's end as a knot, a
hole as a ring (`ui/src/glyphs.ts`). A node is fixed to its body, so it
is placed as the body's mesh is (below).

### The loads (`loads=1`, rung AN.11)

With `loads=1` (rung AN.11, 2.0.0's item 4) the answer has a last field
`loads` (after `stops` when both are asked), the scene's `loads[]` in its
order, what the app draws each load's arrow from:

```
  loads[]: name, body, body_index, point, at_com, force, color?, draw?
    name        # "load 1", "load 2", ...: by its place (the scene names no load)
    body        # the body loaded, by name
    body_index  # its index in the summary's bodies, null for a body the scene does not have
    point       # [x, y, z] m in the body's frame: the scene's, or the body's centre of mass
    at_com      # true where the scene leaves `point` out (the solver's point then)
    force       # [[t, fx, fy, fz], ...] (s, N, world) as the scene gives it
    color       # display=1: the scene's "#rrggbb", or null (the app's loads' colour)
    draw        # draw=1: the scene's true or false, or null (the app's default, drawn)
```

The table is the scene's as its reader bounded it (`TABLE_TIME`, `FORCE`),
read between rows as the solver reads it (linear, held at its ends); the
app scales each arrow against the largest |F| over every load's rows,
which is the largest over the run (`docs/viewer.md`). Nothing comes from a
run's files: a run and its scene alone give the same answer. A load is
matched to the scene's by its place, as a stop is.

### The cords' turns (`/api/turns`)

```
{ first, count, frames,                  # the frames answered, and the run's
  cables: [{name,                        # cords, in order
            wraps: [k...],               # the cord's wrap nodes' indices
            theta: [[rad...]...],        # a row a frame, a value a wrap: tendon.npz `theta`
            drums: [k...],               # the cord's drum nodes' indices
            wound: [[m...]...]}]}        # a row a frame, a value a drum: tendon.npz `wound`
```

The two things a trajectory's points cannot say: a point's angle on a
circle is known only modulo a turn, so a wrap's whole turns come from
its `theta` (the capstan angle) and a drum's from its `wound` length.
The values are the file's float64 columns, number for number; a value
that is not finite (the solver writes none) is null. The app asks for
each chunk's turns beside its frames (`ui/src/frames.ts`) and lays each
cord as the solver models it: arcs round its wraps, every turn
wound on its drums, fillets at the vias with a `bend_radius`, straight
spans between (`ui/src/rope.ts`). The app, not the server, lays the
curves because the tooltip's places (a span between two named nodes, a
wrap, a drum's turn) and a cable's one colour (its largest tension over
the segments not wound on a drum, which carry none in the model) need
the route's structure where the line is drawn; `/api/frames` and `IVF1` are
unchanged. A run with no `tendon.npz` (a particle run) is drawn through
its points as given.

### The joints' forces (`/api/turns?joints=1`)

```
{ ...the answer above...,
  joints: { dofs:  [{body,                 # tendon.npz meta.dofs: the scene's moving bodies, in order
                     driven,               # the scene drives it (a `drives` entry, or kind "driven")
                     drive: [N or N m...],     # a value a frame: tendon.npz `drive`
                     rate: [m/s or rad/s...]}], # with &rates=1 only: a value a frame, tendon.npz `v`
            stops: [{name,                 # tendon.npz meta.stops: "A.feature|B.feature"
                     body_a, body_b,       # the stop's two bodies
                     force: [N...]}] } }   # a value a frame: tendon.npz `stop_force`
```

What the frames cannot say about a joint: the force or torque its drive
applies (a prescribed joint's, or a motor's own where its joint runs
free) and the force each stop carries. The values are the file's
float64 columns, number for number; one that is not finite is null.
The file's `meta.dofs` must be the scene's non-fixed bodies in order and
its `meta.stops` the scene's stops, each named `A.fa|B.fb`, or the
answer is 422 naming the file; the arrays read are bounded as every
viewer read is (`VIEW_FIELDS_MAX` values a field) and the reader is
fuzzed (`fuzz/`, the `npz` and `api` targets). The app asks for the
joints with each chunk's turns (after a 422 to such a request it asks
for the turns again without them, and asks for no more joints that run:
a refusal of the joints costs the forces, never the cords' turns) and
shows them in a chosen body's
read-out and the plot (`ui/src/readout.ts`, `ui/src/plot.ts`); a joint's
coordinate and speed it takes from the frames, for any run, but for the
speed at the run's first and last frames, where the frames give only a
one-sided difference that lags half a frame: there it takes the joint's
`rate` (`&rates=1`; the frames alone read -5.3 mm/s at
frame 0 for a car released from rest). `rate` is tendon.npz's `v`
(relative to the parent for a body with one, as the coordinate is),
matched by `meta.dofs` as `drive` is, bounded and fuzzed as it is.

**A body of more than one coordinate** (since 1.19.0). Its run's
`tendon.npz` names the body in `meta.dofs` once a coordinate, its n
columns of `drive` and `v` adjacent, and writes `meta.coords`, one
`body:coordinate` a column (`docs/outputs.md`). `joints=1` accepts such a
`meta.dofs` exactly when `meta.coords` is there and is the scene's
coordinates in order (a file without it must name each moving body once,
as before; a `meta.coords` not the scene's is 422 naming the file). Each
column is then a `joints.dofs` entry of its own, its body repeated, with a
field `coord` after `body`, the coordinate's name (`rx`, `turn`, `a`,
`angle` ...), and `driven` true only on the column a drive names (its
`on`); `rates=1` adds its `rate` as for any column. On every other run no
entry has `coord`, and the answer is 1.1.0's byte for byte.

```
joints: { dofs: [{body, coord?, driven, drive, rate?}...], stops: [...] }
                                  # coord: on a run with meta.coords only
```

A particle
run has no `tendon.npz`: its drives' and stops' forces are in no file
the viewer reads, and the read-out says so.

### The springs' series (`/api/turns?springs=1`)

```
{ ...the answer above...,
  springs: [{name,                     # tendon.npz meta.springs: the scene's springs, in order
             force: [N...],            # a value a frame: tendon.npz `spring_force`, positive stretched
             length: [m...]}] }        # a value a frame: tendon.npz `spring_length`, between its ends
```

What the frames cannot say about a spring: its force (`k (L - L0) + c
dL/dt`, the solver's rest length and rate) and the length the solver
reckoned it at. The values are the file's float64 columns, number for
number; one that is not finite is null. A run with no spring writes
neither array nor `meta.springs` (`docs/outputs.md`), and its answer is
`springs: []`; otherwise the file's `meta.springs` must be the scene's
springs by name in order, or the answer is 422 naming the file. The
arrays are bounded as every viewer read is (`VIEW_FIELDS_MAX` bytes the
two) and the reader is fuzzed (`fuzz/`, the `npz` and `api` targets). It
follows the joints' path, so a spring can be a quantity of the plot and
the CSV export as a cord's tension is; the app's decoder of the answer is
`ui/src/api.ts` (`decodeSprings`).

### The twisted segments' series (`/api/turns?twists=1`)

```
{ ...the answer above...,
  twists: [{name,                      # tendon.npz meta.twists: "cable:0", the scene's twisted cords, in order
            angle: [rad...],           # a value a frame: tendon.npz `twist_angle`
            length: [m...]}] }         # a value a frame: tendon.npz `twist_length`, the helix's length
```

What the frames cannot say about a twisted segment: its twist angle (the
laid turns plus the first node's body's turn about the axis since the
lay, less the second node's body's; a body's pose gives its turn only
modulo a turn) and the helix length the solver reckoned its tension on.
The values are the file's float64 columns, number for number; one that
is not finite is null. A run with no twisted segment writes neither
array nor `meta.twists` (`docs/outputs.md`), and its answer is
`twists: []`; otherwise the file's `meta.twists` must be the scene's
twisted segments in order, each `cable:0`, or the answer is 422 naming
the file (a twist moved to another cord, taken off the scene, or given
to the scene of a run that had none). The arrays are bounded as every
viewer read is (`VIEW_FIELDS_MAX` bytes the two) and the reader is
fuzzed (`fuzz/`, the `npz` and `api` targets). Since 1.10.0 a sleeve's
every segment is a twisted segment, `cable:k` (`meta.twists`' own name),
each matched to the scene's in order as `cable:0` is.

### The runners' series (`/api/turns?runners=1`)

```
{ ...the answer above...,
  runners: [{name,                     # tendon.npz meta.runners: "cable:k:body:guide", the scene's runners,
                                       #   cord by cord, each in route order (k its node's index)
             z: [m...],                # a value a frame: tendon.npz `runner_z`, its place along the guide's axis
             normal: [N...],           # a value a frame: tendon.npz `runner_normal`, its pressure on the core
             friction: [N...]}] }      # a value a frame: tendon.npz `runner_friction`, along the axis
```

What the frames cannot say about a runner: its place along its guide (the
solver's unknown; no body's pose gives it), the normal force its two
half-segments put on the core (`N_k = T_{k-1} th_{k-1} + T_k th_k`,
`docs/model.md`) and the friction the core puts on it (positive towards
the axis's direction, at most `mu` times the normal force, that bound at
a track's end where the end carries the rest). The values are the file's
float64 columns, number for number; one that is not finite is null. A
run with no runner writes neither the arrays nor `meta.runners`
(`docs/outputs.md`), and its answer is `runners: []`; otherwise the
file's `meta.runners` must be the scene's runners in order, each
`cable:k:body:guide`, or the answer is 422 naming the file (a runner's
guide renamed, a runner moved or taken off the scene, or one given to
the scene of a run that had none). The arrays are bounded as every
viewer read is (`VIEW_FIELDS_MAX` bytes the three) and the reader is
fuzzed (`fuzz/`, the `api` target over the packed `sleeve_friction`
run).

### The couplings' series (`/api/turns?couplings=1`)

```
{ ...the answer above...,
  couplings: [{name,                   # tendon.npz meta.couplings: the scene's couplings, in order
               force: [N or N m...],   # a value a frame: tendon.npz `coupling_force`, the multiplier lam
               d: [rad or m...],       # a value a frame: tendon.npz `coupling_d`, q_b - ratio q_a less its lay
               loss: [J...]}] }        # a value a frame: tendon.npz `coupling_loss`, since t = 0
```

What the frames cannot say about a coupling: the force or torque its
mesh holds `body_b` by (the multiplier of its row, N on a slide `body_b`
and N m on a hinge, the reaction `-ratio` times it on `body_a`; 0 while
the teeth are apart inside the backlash), its relative coordinate `d`
against the band's centre at the lay (in the band, `[-backlash / 2,
backlash / 2]`, to the solve's tolerance: at an edge while the teeth
touch) and the energy its efficiency's loss has taken (`docs/outputs.md`
has each array's reading). The values are the file's float64 columns,
number for number; one that is not finite is null. A run with no
coupling writes neither the arrays nor `meta.couplings`
(`docs/outputs.md`), and its answer is `couplings: []`; otherwise the
file's `meta.couplings` must be the scene's couplings by name in order,
or the answer is 422 naming the file (a coupling renamed, added or taken
off the scene beside the run). The arrays are bounded as every viewer
read is (`VIEW_FIELDS_MAX` bytes the three) and the reader is fuzzed
(`fuzz/`, the `api` target's corpus seeded with both parameters and
their refusals).

### The pins' and slots' series (`/api/turns?pins=1`)

```
{ ...the answer above...,
  pins: [{name,                          # tendon.npz meta.pins: the scene's pins, in order
          normals: [[x, y, z], [x, y, z]], # meta.pins' normals: the two unit directions across the pin's axis,
                                         #   in the world at the scene's pose, fixed for the run
          reaction: [[N...], [N...]]}]   # a series a normal, a value a frame: tendon.npz `pin_reaction`'s
                                         #   two columns of this pin, side by side, in the normals' order
  slots: [{name,                         # tendon.npz meta.slots: the scene's slots, in order
           normals: [[x, y, z]],         # meta.slots' normal: across both the axis and the line, at the
                                         #   scene's pose (it turns with body_b after it)
           reaction: [[N...]]}] }        # one series, a value a frame: tendon.npz `slot_reaction`'s column
```

What the frames cannot say about a pin or a slot: the force it holds its
loop closed by, the multipliers of its rows. Each component is the force
the pin or slot puts on its `body_a` along the normal of the same index
(N), its negative on `body_b`; a pin's world force is the sum of its two
components along its two normals, a slot's its one component along its
normal turned with `body_b` (`docs/outputs.md` has each array's reading;
`pin_force` there is that sum, which this answer does not repeat). 0 at
frame 0: no step has solved it yet. The values are the file's float64
columns, number for number; one that is not finite is null. Each key is
in the answer only for a run with one of its kind: a run with no pin or
slot writes neither array nor `meta.pins` and `meta.slots`, and its
answer is what it was without `pins=1`. Otherwise the file's `meta.pins`
must be the scene's pins and its `meta.slots` the scene's slots, by name
in order, each entry an object with a string `name` and `normals` of
exactly two (a pin) or one (a slot) triples of finite numbers, or the
answer is 422 naming the file and what differs (a pin renamed, added or
taken off the scene beside the run; a forged entry). The arrays are
bounded as every viewer read is (`VIEW_FIELDS_MAX` bytes the two, checked
from their headers before any is read) and the reader is fuzzed
(`fuzz/`, the `api` target's corpus seeded with the parameter on both
endpoints and its refusals, over the ladder's loop scenes alone and its
packed `fourbar` run).

### The screws' and joint springs' series (`/api/turns?screws=1&joint_springs=1`)

```
{ ...the answer above...,
  screws: [{name,                        # tendon.npz meta.screws: each screw's body, the scene's body order
            turn: [rad...],              # tendon.npz `screw_turn`: its turn about its axis since the scene's
                                         #   pose, its travel q times 2 pi / pitch, negative for a left hand
            torque: [N m...]}],          # tendon.npz `screw_torque`: the friction torque about its axis
  joint_springs: [{name,                 # tendon.npz meta.joint_springs: the scene's joint springs, in order
                   moment: [N m or N...],  # tendon.npz `joint_spring_moment`: k (q - q0) + c dq/dt, positive
                                         #   wound past its rest toward +q (N m on a hinge, N on a slide or screw)
                   q: [rad or m...]}] }  # tendon.npz `joint_spring_q`: its joint's coordinate, the body's q
```

What the frames cannot say about a screw: its friction torque, the
thread's and a joint `drag`'s rows on its travel, which the solver
solves (`docs/outputs.md` has each array's reading), and about a joint
spring its damper's share of the moment. The turn is given beside it
so a screw is named with the solver's own numbers. The values are the
file's float64 columns, number for number; one that is not finite is
null. Each key is in the answer only for a run with one of its kind: a
run with no screw writes neither `screw_turn` nor `meta.screws`, one
with no joint spring neither `joint_spring_*` array nor
`meta.joint_springs`, and its answer is what it was without the
parameter. Otherwise the file's `meta.screws` must be the scene's
screws (its `kind: "screw"` bodies' names, in the scene's order) and its
`meta.joint_springs` the scene's joint springs, by name in order, or the
answer is 422 naming the file and what differs (a screw or a spring
renamed, added or taken off the scene beside the run). The arrays are
bounded as every viewer read is (`VIEW_FIELDS_MAX` bytes each pair,
checked from their headers before any is read), and the reader is
fuzzed (`fuzz/`, the `api` target's corpus seeded with both parameters
on both endpoints and their refusals, over the ladder's packed
`screw_lift` and `torsion_lid` runs).

### The contacts' series (`/api/turns?contacts=1`)

```
{ ...the answer above...,
  contacts: [{name,                      # tendon.npz meta.contacts: the scene's contacts, in order
              normal: [N...],            # tendon.npz `contact_normal`: the normal force, never negative,
                                         #   zero while the gap is open
              friction: [[N, N, N]...],  # tendon.npz `contact_friction`: the friction force on body_a, a world
                                         #   vector in the tangent plane
              gap: [m...],               # tendon.npz `contact_gap`: positive open, negative past
              point: [[m, m, m]...]}] }  # tendon.npz `contact_point`: the contact point found on the patches,
                                         #   in the world
```

What the frames cannot say about a contact: its forces, which are the
solver's (the one-sided row's and the two friction rows'), and the point
the step found on the two patches, which moves on a cylinder or an edge
as the bodies move (`docs/outputs.md` has each array's reading). `normal`
and `gap` are a value a frame; `friction` and `point` an `[x, y, z]` a
frame, the file's F x contacts x 3 arrays' last axis. The values are the
file's float64 numbers, number for number; one that is not finite is
null. The app draws a closed contact (its `normal` above zero) as a mark
at its `point`, its force as the mark's size or colour, names it under
the pointer with its normal and friction, and plots and exports each. A
run with no contact writes neither the arrays nor `meta.contacts`, and
its answer is `contacts: []`. Otherwise the file's `meta.contacts` must be
the scene's contacts by name in order, or the answer is 422 naming the
file and what differs (a contact renamed, added or taken off the scene
beside the run). The four arrays are bounded as every viewer read is
(`VIEW_FIELDS_MAX` bytes together, checked from their headers before any
is read), and the reader is fuzzed (`fuzz/`, the `api` target's corpus
seeded with the parameter on both endpoints and its refusals, over the
ladder's contact scenes alone and its packed `contact_latch` and
`contact_pin_slot` runs).

### The laws' series (`/api/turns?laws=1`)

```
{ ...the answer above...,
  laws: [{name,                          # tendon.npz meta.laws: the scene's laws, in order
          force: [N or N m...],          # tendon.npz `law_force`: the law's force on body_b's coordinate,
                                         #   0 while the follower is off its profile
          gap: [m or rad...],            # tendon.npz `law_gap`: positive open (lifted off), 0 riding
          friction: [N...],              # tendon.npz `law_friction`: the friction force at the point;
                                         #   0 a frame where the run writes none (every law frictionless)
          q_a: [rad or m...]}] }         # tendon.npz `q`'s column of body_a (by meta.dofs), wrapped into
                                         #   the table by its period: q - floor((q - q_0) / P) P
```

What the frames cannot say about a law: its force and friction, which
are the solver's multipliers, and its gap, which is the solver's own `s
(q_b - f(q_a))` (`docs/outputs.md` has each array's reading). Each is a
value a frame. `q_a` is `body_a`'s coordinate as the run writes it,
wrapped by the solver's own wrap (`Law::wrap`) where the table has a
period (the coordinate itself where it has none), so it is where on
the drawn profile the solver read the table at that frame: a ratchet
wheel turned past many teeth reads within its one drawn tooth. The
values are the file's float64 numbers, number for number (`q_a` the
file's `q` through the wrap); one that is not finite is null. The app
puts the follower's point on the drawn profile, names the law under
the pointer with its force and state (open where `gap` is above 0), and
plots and exports each. A run with no law writes neither the arrays nor
`meta.laws`, and its answer is `laws: []`; a run whose laws are all
frictionless writes no `law_friction`, and its `friction` is 0 a frame.
Otherwise the file's `meta.laws` must be the scene's laws by name in
order and its `meta.dofs` the scene's moving bodies, or the answer is 422
naming the file and what differs (a law renamed, added or taken off the
scene beside the run). The arrays it reads (`law_force`, `law_gap`,
`law_friction` where written, `q`) are bounded as every viewer read is
(`VIEW_FIELDS_MAX` bytes together, checked from their headers before any
is read), and the reader is fuzzed (`fuzz/`, the `api` target's corpus
seeded with the parameter on both endpoints and its refusals, over the
ladder's law scenes alone and its packed `cam_liftoff` and
`ratchet_clicks_mu` runs).

### The joints' reactions (`/api/turns?reactions=1`, rung AA.6)

```
{ ...the answer above...,
  reactions: [{name,                     # tendon.npz meta.reactions: the scene's bodies, every one, in order
               force: [[N, N, N]...],    # tendon.npz `reaction_force`: the force the body's parent (or the
                                         #   world) exerts on it through its joint, a world vector
               moment: [[N m, N m, N m]...]}] }
                                         # tendon.npz `reaction_moment`: the same joint's moment about its
                                         #   point (a hinge's pivot, a slide's or fixed body's origin), world
```

What the frames cannot say about a joint: what it carries. A reaction is
the solver's backward pass over each chain from its leaves inward: what
moves the body less every other force on it, plus what its children's
joints carry. Its acceleration is read from the step's change of momentum
(`docs/outputs.md` has each array's reading, frame 0's statics among
them). `force` and `moment` are an `[x, y, z]` a frame, the file's F x
bodies x 3 arrays' last axis. The values are the file's float64 numbers,
number for number; one that is not finite is null. The app plots and
exports each, and names a body's joint reaction on its hover. A run whose
scene has neither a chain (a body on another moving body) nor a pin
writes neither the arrays nor `meta.reactions`, and neither does a run
written before 1.17.0. Such a run's answer is `reactions: []`, whatever
its scene: this is the one series whose list, the scene's bodies, is
never empty, so a file without it is read as a run that computed none.
A file with `meta.reactions` must name the scene's bodies in order, or
the answer is 422 naming the file and what differs (a body added, taken
off or moved in the scene beside the run). The two arrays are bounded as
every viewer read is (`VIEW_FIELDS_MAX` bytes together, checked from
their headers before any is read). The reader is fuzzed (`fuzz/`): the
`api` target's corpus is seeded with the parameter, its refusals and a
value past i64, over the ladder's packed `chain_reactions` and
`pin_friction` runs.

### The coordinates (`/api/turns?coords=1`, rung AC.8)

```
{ ...the answer above...,
  coords: [{body,                       # a body of more than one coordinate, the scene's order
            kind,                       # "ball" | "cylindrical" | "universal" | "free"
            names: ["body:rx"...],      # its columns' tendon.npz meta.coords entries, in order
            q: [[q1...qn]...],          # an n-vector a frame: its columns of tendon.npz `q`
            v: [[v1...vn]...]}] }       # an n-vector a frame: its columns of tendon.npz `v`
```

What the frames cannot say about a joint of more than one coordinate:
its coordinates as the solver holds them. A hinge's angle the app reads
from the frames (`angle` stays a hinge's: ruling 5 (a) of goal-v1.19.0),
but a ball's `q` is the rotation vector of its own turn in its parent's
frame (`|q| <= pi`) and its `v` its angular velocity relative to its
parent in its parent's frame, not the rotation vector's rate; a
cylindrical's are its `turn` (rad) and `travel` (m), a universal's its
angles `a` and `b`, a free body's its centre of mass's travel from the
scene's pose (`x`, `y`, `z`, world) and its turn (`rx`, `ry`, `rz`) -
each column's reading is `docs/outputs.md`'s table. The values are the
file's float64 numbers, number for number; one that is not finite is
null. A body's n columns are found by `meta.dofs` naming it n times,
adjacent, and named by `meta.coords`. A run whose bodies have one
coordinate each writes no `meta.coords` (`docs/outputs.md`), and its
answer is `coords: []`; a file with `meta.coords` must hold the scene's
`body:coordinate` names in order and `meta.dofs` each moving body once a
coordinate, and a file without it beside a scene with a body of more than
one coordinate is 422 naming the file and the body (a run from before
1.19.0, or a scene edited beside its run). The two arrays are
bounded as every viewer read is (`VIEW_FIELDS_MAX` bytes together,
checked from their headers before any is read), and 2 n values a body a
frame count toward the turns' cap. The reader is fuzzed (`fuzz/`): the
`api` target's corpus is seeded with the parameter, its refusals and a
value past i64, and `joints=1` and `rates=1` on these runs, over the
ladder's packed `gimbal`, `conical_pendulum` and `dropped_part` runs; the
`npz` target's with their `tendon.npz` (`meta.coords`). Proved by
`crates/viewer/tests/coords.rs`.

### The force laws' series (`/api/turns?forces=1`)

```
{ ...the answer above...,
  forces: [{name,                      # tendon.npz meta.forces' names: the scene's forces, in order
            force: [N...],             # a value a frame: tendon.npz `force_law_force`, positive a pull
            length: [m...]}] }         # a value a frame: tendon.npz `force_law_length`, between its points
```

What the frames cannot say about a force law: its force (a damper's and a
bumper's need the rate over the step, a bumper's its free length at the
lay) and the length the solver reckoned it at, a magnet's gap. The values
are the file's float64 columns, number for number; one that is not finite
is null. A magnet's force is its pull, never negative; a damper's is
positive while it lengthens; a bumper's is 0 while open and its push,
negative, while closed (`docs/outputs.md`). A run with no force law
writes neither array nor `meta.forces`, and its answer is `forces: []`;
otherwise the file's `meta.forces`, a list of `{name, kind}`, must be the
scene's force laws by name and kind in order, or the answer is 422 naming
the file and the first entry that differs (a law renamed, or one of
another kind under the same name), the counts when they differ, or the
entry that is not `{name, kind}`. The two arrays are bounded as every
viewer read is (`VIEW_FIELDS_MAX` bytes together, checked from their
headers before any is read), and two values a force law a frame count
toward the turns' cap. The reader is fuzzed (`fuzz/`): the `api` target's
corpus is seeded with the parameter on both endpoints, its refusals and a
value past i64, over the ladder's force-law scenes alone and its packed
`magnet_latch`, `damper_terminal` and `bumper_settle` runs; the `npz`
target reads its bytes as the force laws' series against the
`bumper_settle` scene, its corpus seeded with that run's `tendon.npz`.
Proved by `crates/viewer/tests/forces.rs`.

## Frames: `IVF1`

```
chunk   := "IVF1"  u32 H  header[H]  u32 offsets[count + 1]  record*count
header  := UTF-8 JSON, space-padded to a multiple of 4:
           {"protocol": 1, "first": I, "count": N, "bodies": nb, "cables": nc}
offsets := byte offset of each record from the first record's start; the
           last entry is the total (record k is offsets[k] .. offsets[k+1])
record  := u32 frame  f32 t
           f32 X[nb][3]  f32 Q[nb][4] (x y z w)  f32 angle[nb]
           cable*nc                                   # in the summary's cable order
cable   := u32 m  f32 P[m][3]  f32 T[m-1]  u8 state[m]  pad to 4
```

A cable is a **polyline of m points with its m - 1 segment tensions**
(segment i joins points i and i+1, newtons) and a contact-state byte per
point (`states` names them; 0 where a source has none). The particle solver
writes the same m every frame (the cable's particle count); a source whose
polylines change length from frame to frame (the solver's routes,
`crates/tendon`: a route's points follow its wraps and drums) encodes the
same way - each record says its own m, which is why records are walked,
not indexed by a fixed stride, and why the offsets table is there for
random access.

`crates/viewer/src/frames.rs` holds the encoder (`encode_chunk`) and
`ui/src/decode.ts` the app's decoder; `decode.test.ts` builds chunks byte
for byte as the encoder does, `ui/e2e/server.spec.ts` decodes the
server's chunks with the app's decoder (`decode.ts`) and compares them to
the run's `trajectory.npz`, read by the suite's own npz reader, to
float32, and
`crates/viewer/tests/v_reference.rs` holds 150 responses byte for byte.

Streaming a finished run: fetch `chunk_frames` at a time from 0 (or from the
frame being looked at), and start playing when the first chunk is in.

### Live runs (phase 2, not built)

A live run will be pushed over `WS /api/live?run=ID`: every message is one
`IVF1` chunk (normally `count` 1, the next frame), byte for byte what
`/api/frames` returns for that frame, so the client feeds both to the same
decoder. The seam is `encode_chunk` (`crates/viewer/src/frames.rs`), which
today takes a finished run's trajectory; a live run would hand it the
frames as they come. No route is reserved for it yet in
`crates/viewer/src/app.rs`.

## Meshes: `IVM1`

```
mesh := "IVM1"  u32 nv  u32 nf  f32 vertices[nv][3]  u32 faces[nf][3]
```

Body frame, metres. Vertices welded from the STL; decimated (VTK quadric,
volume preserving) when the request's budget is under the STL's face count,
cached in the server's cache folder keyed on the STL's real path, size,
mtime and the budget.
