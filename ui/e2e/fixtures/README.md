# e2e fixtures

Each fixture is a copy, never a link: Involve's tests never reach outside
this folder. The suite runs every scene itself (`involve run`) into a
temporary root, so each run is always this binary's. The `.iscene`
fixtures below were built outside this repository with the Involve of
their date and copied in; if one is rebuilt, copy it again and record its
new sha256 here. At rung AN.6 (2.0.0) each `.iscene`'s `scene.json`
member was migrated to `involve_scene` 19 with `involve migrate` (its
other members as they were, no cord or body dropped), since the input
commands refuse a scene of versions 1 to 18; the sha256 and size given
below are the migrated file's.

`relay.iscene` - the general-mechanism fixture (since 1.1.0): two slides
on different axes (a lift along z, a shuttle along x, both box-shaped),
one hinge (a weighted bell crank), a cord over a wrap of more than half a
turn (the hoist round the head sheave, 193.9 deg) onto a drum of several
turns (three at the lay, 4.33 at the end of the run), and two more cords
between them. 75 kB, meshes included. Built with Involve 1.0.0, migrated
to version 19 at rung AN.6 (2.0.0), sha256
`6a30b016263af1384a2208543ef2729b4dce65caa53f8377797d97682c80740c`
(74879 bytes).

`winch.iscene`, `capstan.iscene`, `tackle.iscene` - three more mechanisms
for the cords drawn as rope (`e2e/rope.spec.ts`): the winch's cord starts
on a drum (its first node), the tackle's two falls end on drums (their
last nodes) after wraps on moving blocks, and the capstan's cords take
whole turns round a wrap. Built 2026-11-11, migrated to version 19 at
rung AN.6 (2.0.0), sha256:

- `winch.iscene` `138f02fce6036c59195dd99810b419ee9e32d3ec8b8c5d8a8d4c3054b845d5dc` (18991 bytes)
- `capstan.iscene` `e3070723665051a75857db780876af3a6cec9fd0ec2a1cdd92f53f0588ff4f92` (40966 bytes)
- `tackle.iscene` `4f6cedcd50e48665c3186466fccb00e92306975667cc6030aa2a31a2f093e9e4` (136201 bytes)

`counterweight.iscene` - a mass and a counterweight on two slides over a
pulley, with stops at both ends of the car's travel (three stops: the
buffer under it, two at the top), for the read-out and plot
(`e2e/features.spec.ts`): a stop's force and a slide's travel against the
run's own `tendon.npz` and `trajectory.npz`. Built 2026-11-12, migrated
to version 19 at rung AN.6 (2.0.0), sha256
`1565ca9cd128a0f0a5e7edbb0d4a091d4523b23496d03fc16e45b1387f5788e2`
(40226 bytes).

`carriage.iscene`, `faults.iscene` - two more mechanisms, for the
walk-through (`e2e/walk.spec.ts`): the carriage's drum comes to rest at
the end of its run (its speed is the solver's residue there, which the
read-out must show as 0), and the faults example's events judge a cord's
tension against its overload limit and a span's depth against its
clearance (their values must read in units). The faults example is run
with `--no-check`, as its own build runs it (its design check refuses it
on purpose). Built 2026-11-12 with Involve 1.1.0, migrated to version 19
at rung AN.6 (2.0.0), sha256:

- `carriage.iscene` `914a5410d91ddb7d30cf321a46676b6c1a2b2f27fd038abff058da914073a261` (52487 bytes)
- `faults.iscene` `875dee7122596cfdbd981b099ed868764e197870ffe7371ef9498256dff6dc60` (25371 bytes)

`faults.iscene` is also run with no flag by `e2e/m6.spec.ts`: its
route_through_body event names the lift cord's segment 0 and the Frame
body, and Frame frames the span.

`elbow.iscene` - a two-link arm on serial joints, for the viewer's serial
chains (`e2e/chain.spec.ts`): Upper, a hinge on the world at the
shoulder, and Fore, a hinge whose `parent` is Upper (the elbow, 220 mm
out along it), each lifted by a cord from a driven drum. The forearm is
drawn at its frames' world poses, its frame carried by the upper arm,
and its read-out names Upper. Built 2026-11-13, migrated to version 19
at rung AN.6 (2.0.0), sha256
`749e0750ea0de1eabfa7e64c5e2ef77c7896add22360ace6d50860e0516bb6e2`
(123548 bytes).

`spring.json` - linear springs (1.6.0; `e2e/spring.spec.ts`): a weight on
a vertical slide hung from the world by a preloaded, damped spring with a
travel ("hang", the shape of the ladder's `tests/cases/spring_preload`),
held sideways to a fixed frame by a second spring given its rest length
("side"), and a cord between the two fixed bodies (a tendon section needs
one). Written here for the suite as an `involve_scene` 4 file (the
version a scene with a spring is written at); the suite runs it itself.
Migrated to `involve_scene` 19 at rung AN.6 (2.0.0) with `involve
migrate`, which drops the cord "frame" and the body "Top" as a stay;
both are put back by hand (a stay is still a valid cord), since
`spring.spec.ts` holds the cords drawn and their tension plotted when
the springs are refused.

`colour.json` - colours from the scene (1.7.0; `e2e/colour.spec.ts`,
`e2e/components.spec.ts`): `spring.json`'s mechanism with a second cord
("tie", from the frame to the weight) and some elements given a `color`
and some not, so each kind is seen both ways: the bodies "Top" (an
orange) and "Weight" (the dark theme's own selection blue, `#4daafc`, so
its selection box must move off it) and "Frame" none; the cord "frame"
the dark theme's own event amber (`#ffd23f`, so the event's sleeve and
dot on it must move off it) and "tie" none; the spring "hang" white (on
the dark theme its hover must turn darker) and "side" none. Written here
for the suite as an `involve_scene` 5 file (the version a scene that
gives a `color` is written at); the suite runs it itself. Migrated to
`involve_scene` 19 at rung AN.6 (2.0.0) with `involve migrate`, which
drops the cord "frame" and the body "Top" as a stay; both are put back
by hand (a stay is still a valid cord), since `colour.spec.ts` needs the
amber cord, two cords and an orange body.

`issue-0002-minimal.iscene` - issue 0002's minimal scene (1.7.0;
`e2e/spring.spec.ts`): a carriage on a slide pulled 0.2 m along by a hand
at 0.2 m/s through a 1 mm cord, against a 20 N/m spring ("return", rest
length 40 mm, travel to 300 mm) to a fixed frame, no meshes. It showed
the coil drawn at 8 % of its length at the lay with straight, slanted
legs at its ends, its pitch opening to the length over 8 turns. Copied
byte for byte from the issue's scene (then sha256
`5652ac599ac2a8c2b4f92c40dd2521438129e125e1c5eeddc51fd9f3042f4076`,
699 bytes, written by Involve 1.6.0 as `involve_scene` 4, so it gives
no size), and migrated to version 19 at rung AN.6 (2.0.0), now sha256
`eb09d245b5cb9f3ba34e9985beac0e9907101c6b2602746ff1e593b00ad42b4d`,
732 bytes. The suite runs it as it is: the coil at the viewer's size.
It also writes a sized copy itself: the same scene unpacked by `involve
unpack`, with the spring given `diameter`, `wire_diameter` and `turns`
(and `involve_scene` 5, the version a scene that gives a size is
written at). The coil drawn there is held to the scene's diameter.

`turning.json` - turning parts (1.23.0; `e2e/coupling.spec.ts`,
`e2e/pin.spec.ts`, `e2e/screw.spec.ts`, `e2e/shell.spec.ts` item 21):
every display field of a turning part given, on mechanisms copied from
the ladders and the examples and set apart so each is seen alone. A gear
pair (`tests/cases/coupling_train`'s first, Pinion to Wheel, a typed
`ratio` 0.5 with its pitch radii drawn beside it, 10 and 20 mm; 20 and
40 teeth, a 6 mm face width and a colour: a module of 1 mm both sides, so
the design check finds the pair consistent); a drum winding a cord over a
fixed sheave to a hanging weight (`docs/examples/5-drum`'s drum, its
barrel 20 mm long, the sheave 8 mm wide, each its own colour); a lead
screw (`docs/examples/16-lead-screw`'s platform, its thread 10 mm across
about its 4 mm mean radius, past the design check's twice-the-radius
WARN); the ladder's crank and slider (`tests/cases/crank_slider`) with
its pin 4 mm across; and a second crank and slider with the pin made a
slot (`support.ts slottedCrank`'s), 3 mm across. No meshes: the sheave
and the drum are the scene's glyphs. Written here for the suite as an
`involve_scene` 17 file (the version a scene that gives a display field
is written at; migrated to 19 at rung AN.6, 2.0.0, with `involve
migrate`); `involve check` passes it with no WARN, and the suite
runs it itself (`--no-check`: its moving bodies carry no mesh). It is
kept out of `tests/` because `crates/scene/tests/looks.rs` holds every
scene there to giving no display field (the guard that keeps an older
scene byte-identical through a read and a write).

## showing.json (1.23.0)

The remaining display fields, laid on three docs examples rather than
copied into new scenes, so the examples stay one file each (`support.ts
showingScene`, `showingServed`): each key an example under
`docs/examples/`, each entry's key the path of what it is laid on (`""`
the scene itself, `stops.0` its first stop), its value the
fields set there. `17-latch`: its stop's `depth` (3 mm, face a's block,
three times the rule's quarter of its 4 mm face) and `color`, its
contact's `color`; `20-belt`: its belt's `width` (10 mm over its 3 mm
diameter, so it is drawn as a band); `22-lid`: the damper's `size` and
`color`, the bumper's `size` alone and the magnet's `color` alone (each
the rule's where not given). Each scene stated as `involve_scene` 19
(17 before rung AN.6, 2.0.0, when the paths were the old layout's
`scenario.stops.0`, `scenario.contacts.0`, `tendons.cables.0` and
`tendons.forces.N`); `involve check` passes all three with no WARN. Read by `belt.spec.ts`, `forcelaw.spec.ts`,
`contact.spec.ts` and `shell.spec.ts`.

## shapes.json (1.23.0)

A mechanism drawn from shapes alone, no mesh file: a car (1.5 kg, a box
30 x 30 x 80 mm) and a counterweight (1.2 kg, a cylinder 8 mm in radius
and 80 mm long) on slides, hung on one cord over a fixed sheave (its wrap
20 mm in radius, the sheave drawn as a cylinder 19 mm in radius and 8 mm
long, turned onto the wrap's axis by its offset's quaternion) under a
fixed beam (a box placed 35 mm above it by its offset's position), each
body in its own `color`. The cord's pretension, 2 x 1.5 x 1.2 x 9.81 /
2.7 = 13.08 N, is what it carries while the car drops at 9.81 x 0.3 / 2.7
m/s^2, so the run is the counterweight example's
(`docs/examples/9-counterweight`) without its stops: a face guide needs a
mesh (`guides_on_mesh`), and a shape has none. Stated as `involve_scene`
17, the version a scene with a shape is written at (migrated to 19 at
rung AN.6, 2.0.0, with `involve migrate`); `involve check
--design` passes it with no WARN (no body gives an inertia for the shape
to be judged against), and the suite runs it itself. Kept out of
`docs/examples/` and `tests/` because `crates/scene/tests/looks.rs` and
`shapes.rs` hold every scene there to giving no display field and no
shape (the same guard). Read by `shape.spec.ts` and `shell.spec.ts`
(`support.ts shapesServed`).

`forms.json` - a spring of each drawn form (rung AN.9, 2.0.0's item 4),
written for this suite in version 19 and put in the written form by
`involve migrate` (as every committed scene is, `crates/scene/tests/
migrate.rs`): five bodies on a fixed frame, each
with a joint spring (a helical coil given its `length`, a spiral, a leaf, a
strut and a pure damper with no form), and three springs between two
points (a helical coil, a leaf and a strut). `e2e/spring.spec.ts` draws it
as a scene alone, and `crates/viewer/tests/forms.rs` answers
`/api/nodes?...&form=1` over it (the app's `src/fixtures/forms.json`).

`sizes.json` - an element of each size from the scene (rung AN.10, 2.0.0's
item 4), written for this suite in version 19 and put in the written form
by `involve migrate`. Its parts:

- a compound arbor: the motor's gear on the arbor's first gear, and the
  arbor's second gear, at its `z` 20 mm up the arbor, on the output's;
- a belt between two pulleys, a worm across its wheel, and two bevel gears
  whose axes meet (placed by a `point`);
- a rack `length` 150 mm long at its `z`;
- a coaxial typed ratio (a motion work's minute and hour wheels, at their
  pitch radii);
- a scotch yoke's slot `length` 80 mm;
- a cam's law, its mark `size` 8 mm;
- a damper of barrel `length` 30 mm;
- a pin in a bore, its contact's mark `size` 10 mm.

Its bodies carry no mesh or shape, so every symbol is drawn by default.
The contact's guides have no mesh either, so `involve check` refuses the
scene and nothing runs it: it is a scene alone. `e2e/coupling.spec.ts`
draws it, and `crates/viewer/tests/sizes.rs` answers
`/api/nodes?...&sizes=1` over it (the app's `src/fixtures/sizes.json`).

`loads.json`, `drum.stl` and `make_drum.py` - two loads and a modelled
drum (rung AN.11, 2.0.0's item 4), written for this suite in version 19
and put in the written form by `involve migrate`: a driven drum whose body
is a mesh (`drum.stl`, a solid of revolution `make_drum.py` writes: a core
between two flanges) and whose cord's `drum` node says `draw: true` and
its barrel's `length`, so its barrel is drawn over the mesh; a weight hung
from it; a load on the weight growing from 1 N to 2 N down over the first
second (2 N the run's largest load), pressing on the weight's top beside its cord, and a load of 1.5 N on the drum's rim
in its own `color`. `e2e/shell.spec.ts` item 28 draws it as a scene alone
(the drum's mesh copied beside it), and `crates/viewer/tests/loads.rs`
answers `/api/nodes?...&loads=1` over it (the app's `src/fixtures/loads.json`).
