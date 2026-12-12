# e2e fixtures

`relay.iscene` - the general-mechanism fixture (1.1.0's ground rules and
rung N.1): two slides on different axes (a lift along z, a shuttle along
x, both box-shaped), one hinge (a weighted bell crank), a cord over a wrap
of more than half a turn (the hoist round the head sheave, 193.9 deg) onto
a drum of several turns (three at the lay, 4.33 at the end of the run),
and two more cords between them. 75 kB, meshes included.

Where it came from: the `relay` example of `involve-examples`
(`/workspace/involve-examples/examples/relay.py`, commit 2ee41a4), built
with `python3 build.py relay` against Involve 1.0.0 and copied from
`out/relay/relay.iscene` (sha256
`3ca59c2813f957deefb57f5e6c8dde77be93e8327fda118a2923662b1ff8cf28`). It
is a copy, not a link: Involve's tests never reach outside this folder.
The suite runs it itself (`involve run`) into a temporary root, so the
run is always this binary's. If the example changes, copy it again and
say so here.

`winch.iscene`, `capstan.iscene`, `tackle.iscene` - three more
`involve-examples` mechanisms for rung N.3's cords drawn as rope
(`e2e/rope.spec.ts`): the winch's cord starts on a drum (its first
node), the tackle's two falls end on drums (their last nodes) after
wraps on moving blocks, and the capstan's cords take whole turns round
a wrap. Copied from `involve-examples` (commit 2ee41a4) `out/<name>/
<name>.iscene` as its `python3 build.py` last wrote them (2026-11-11),
sha256:

- `winch.iscene` `89dda251e26e137defd95b72b47ff12ace2d524d55b21ef15bdebe62c0387d17` (19 kB)
- `capstan.iscene` `c4935fc290293af96b21336cc3a22b01a524064e217a00b944cc76d8f993a8ec` (41 kB)
- `tackle.iscene` `00431188d14ef235368cce9213e61e28cdf615537fb0d3cead46d748f62bdb67` (136 kB)

Copies, not links, run by the suite itself as `relay.iscene` is. If an
example changes, copy it again and say so here.

`counterweight.iscene` - a mass and a counterweight on two slides over a
pulley, with stops at both ends of the car's travel (three stops: the
buffer under it, two at the top), for rung N.6's read-out and plot
(`e2e/features.spec.ts`): a stop's force and a slide's travel against the
run's own `tendon.npz` and `trajectory.npz`. Copied from
`involve-examples` (commit 2ee41a4) `out/counterweight/counterweight.iscene`
as its `python3 build.py` last wrote it (2026-11-12), sha256
`ed8fa275c2d69784733d8a4623dc0e07809603a51617154aaea3ba48362bae9e`
(40 kB). A copy, run by the suite itself as the others are.

`carriage.iscene`, `faults.iscene` - two more `involve-examples`
mechanisms, for the closing walk-through's round 1 (rung N.7, 1.1.0;
`e2e/walk.spec.ts`): the carriage's drum comes to rest at the end of its
run (its speed is the solver's residue there, which the read-out must
show as 0), and the faults example's events judge a cord's tension
against its overload limit and a span's depth against its clearance
(their values must read in units). The faults example is run with
`--no-check`, as its own build runs it (its design check refuses it on
purpose). Copied from `involve-examples` (commit 2ee41a4) `out/<name>/
<name>.iscene` as its `python3 build.py` last wrote them (2026-11-12,
Involve 1.1.0), sha256:

- `carriage.iscene` `7f78997702f75d906c36d87c0c520a9546e42255c3af094127e05eb4edf31ec2` (53 kB)
- `faults.iscene` `e9f1ed1799c56efec47ad2105d8d15b01475f8db0e5806bfc348cfb41ea6afd3` (25 kB)

Copies, run by the suite itself as the others are. `faults.iscene` is
also run with no flag by `e2e/m6.spec.ts` (M.6, the stranger's walk 2):
its route_through_body event names the lift cord's segment 0 and the
Frame body, and Frame frames the span.

`elbow.iscene` - a two-link arm on serial joints, for rung M.4b's
viewer item (`e2e/chain.spec.ts`): Upper, a hinge on the world at the
shoulder, and Fore, a hinge whose `parent` is Upper (the elbow, 220 mm
out along it), each lifted by a cord from a driven drum. The forearm is
drawn at its frames' world poses, its frame carried by the upper arm,
and its read-out names Upper. Copied from `involve-examples` (commit
3b7a31c) `out/elbow/elbow.iscene` as its `python3 build.py` wrote it
(2026-11-13), sha256
`b6fda127393f6ff450c4ac981577ebfaf9aa47fe24fc141d31db8ee95d57c972`
(124 kB). A copy, run by the suite itself as the others are.

`spring.json` - rung E.3's linear springs (1.6.0; `e2e/spring.spec.ts`):
a weight on a vertical slide hung from the world by a preloaded, damped
spring with a travel ("hang", the shape of the ladder's
`tests/ladders/spring_preload`), held sideways to a fixed frame by a
second spring given its rest length ("side"), and a cord between the two
fixed bodies (a tendon section needs one). Written here for the suite,
not copied from elsewhere, as an `involve_scene` 4 file (the version a
scene with a spring is written at); the suite runs it itself.

`colour.json` - rung F.9's colours from the scene (1.7.0;
`e2e/colour.spec.ts`, `e2e/components.spec.ts`): `spring.json`'s
mechanism with a second cord ("tie", from the frame to the weight) and
some elements given a `color` and some not, so each kind is seen both
ways: the bodies "Top" (an orange) and "Weight" (the dark theme's own
selection blue, `#4daafc`, so its selection box must move off it) and
"Frame" none; the cord "frame" the dark theme's own event amber
(`#ffd23f`, so the event's sleeve and dot on it must move off it) and
"tie" none; the spring
"hang" white (on the dark theme its hover must turn darker) and "side"
none. Written here for the suite as an `involve_scene` 5 file (the
version a scene that gives a `color` is written at); the suite runs it
itself.

`issue-0002-minimal.iscene` - issue 0002's minimal scene (rung F.7,
1.7.0; `e2e/spring.spec.ts`): a carriage on a slide pulled 0.2 m along by
a hand at 0.2 m/s through a 1 mm cord, against a 20 N/m spring ("return",
rest length 40 mm, travel to 300 mm) to a fixed frame, no meshes. It
showed the coil drawn at 8 % of its length at the lay with straight,
slanted legs at its ends, its pitch opening to the length over 8 turns.
Copied byte for byte from issue 0002's minimal scene, kept outside the
repository (sha256
`5652ac599ac2a8c2b4f92c40dd2521438129e125e1c5eeddc51fd9f3042f4076`,
699 bytes, written by Involve 1.6.0 as `involve_scene` 4, so it gives
no size). The suite runs it as it is: the coil at the viewer's size.
It also writes a sized copy itself: the same scene unpacked by `involve
unpack`, with the spring given `diameter`, `wire_diameter` and `turns`
(and `involve_scene` 5, the version a scene that gives a size is
written at). The coil drawn there is held to the scene's diameter.

`turning.json` - rung AH.5's turning parts (1.23.0; `e2e/coupling.spec.ts`,
`e2e/pin.spec.ts`, `e2e/screw.spec.ts`, `e2e/shell.spec.ts` item 21):
every display field of item 3 given, on mechanisms copied from the
ladders and the examples and set apart so each is seen alone. A gear
pair (`tests/ladders/coupling_train`'s first, Pinion to Wheel, a typed
`ratio` 0.5 with its pitch radii drawn beside it, 10 and 20 mm, the
owner's ruling Q2 (a); 20 and 40 teeth, a 6 mm face width and a colour:
a module of 1 mm both sides, so the design check finds the pair
consistent); a drum winding a cord over a fixed sheave to a hanging
weight (`docs/examples/5-drum`'s drum, its barrel 20 mm long, the sheave
8 mm wide, each its own colour); a lead screw
(`docs/examples/16-lead-screw`'s platform, its thread 10 mm across about
its 4 mm mean radius, past the design check's twice-the-radius WARN); the
ladder's crank and slider (`tests/ladders/crank_slider`) with its pin
4 mm across; and a second crank and slider with the pin made a slot
(`support.ts slottedCrank`'s), 3 mm across. No meshes: the sheave and
the drum are the scene's glyphs. Written here for the suite as an
`involve_scene` 17 file (the version a scene that gives a display field
is written at); `involve check` passes it with no WARN, and the suite
runs it itself (`--no-check`: its moving bodies carry no mesh). It is
kept out of `tests/` because `crates/scene/tests/looks.rs` holds every
scene there to giving no display field (ground rule 2's guard).

## showing.json (rung AH.6, 1.23.0)

The display fields of goal-v1.23.0's item 3 that AH.6 draws, laid on
three docs examples rather than copied into new scenes, so the examples
stay one file each (`support.ts showingScene`, `showingServed`): each key
an example under `docs/examples/`, each entry's key the path of what it
is laid on (`""` the scene itself, `scenario.stops.0` its first stop),
its value the fields set there. `17-latch`: its stop's `depth` (3 mm,
face a's block, three times the rule's quarter of its 4 mm face) and
`color`, its contact's `color`; `20-belt`: its belt's `width` (10 mm
over its 3 mm diameter, so it is drawn as a band); `22-lid`: the
damper's `size` and `color`, the bumper's `size` alone and the magnet's
`color` alone (each the rule's where not given). Each scene stated as
`involve_scene` 17, the version a scene that gives a display field is
written at; `involve check` passes all three with no WARN. Read by
`belt.spec.ts`, `forcelaw.spec.ts`, `contact.spec.ts` and `shell.spec.ts`.

## shapes.json (rung AH.9, 1.23.0)

A mechanism drawn from shapes alone, no mesh file (goal-v1.23.0's item
5): a car (1.5 kg, a box 30 x 30 x 80 mm) and a counterweight (1.2 kg, a
cylinder 8 mm in radius and 80 mm long) on slides, hung on one cord over
a fixed sheave (its wrap 20 mm in radius, the sheave drawn as a cylinder
19 mm in radius and 8 mm long, turned onto the wrap's axis by its
offset's quaternion) under a fixed beam (a box placed 35 mm above it by
its offset's position), each body in its own `color`. The cord's
pretension, 2 x 1.5 x 1.2 x 9.81 / 2.7 = 13.08 N, is what it carries
while the car drops at 9.81 x 0.3 / 2.7 m/s^2, so the run is the
counterweight example's (`docs/examples/9-counterweight`) without its
stops: a face guide needs a mesh (`guides_on_mesh`), a shape is not one.
Stated as `involve_scene` 17, the version a scene with a shape is
written at; `involve check --design` passes it with no WARN (no body
gives an inertia for the shape to be judged against), and the suite runs
it itself. Kept out of `docs/examples/` and `tests/` because
`crates/scene/tests/looks.rs` and `shapes.rs` hold every scene there to
giving no display field and no shape (ground rule 2's guard). Read by
`shape.spec.ts` and `shell.spec.ts` (`support.ts shapesServed`).
