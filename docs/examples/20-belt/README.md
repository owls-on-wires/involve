# 20-belt: a turntable driven through a round belt, a sprung tensioner on its slack side, loaded until it slips

`scene.json` is a slow display turntable: a small gearmotor's pulley drives the turntable's
hub through a round belt, and a spring-loaded idler on a slide holds the belt's slack side.
The motor runs the turntable at a steady speed; then a load on the turntable rises until the
belt slips on the motor's pulley. The belt is a closed cord (`closed: true`), its route
the three pulleys, each a `wrap` on a hinged body (`model.md`, "Cords" and "Friction at a
node"). This page derives the numbers its `claims.json` holds from the scene's own numbers,
and says why the run's frames read them to the tolerances the claims give.
`the_belts_ratio_and_slip_torque_are_derived_from_its_scene`
(`crates/involve/tests/docs_examples.rs`) computes each from the scene and holds this page and
`claims.json` to them.

Everything lies in the plane z = 0, every axis along +z. Gravity is along -z, along every
axis: no weight turns a pulley or moves the slide.

## The scene's numbers

- The motor's pulley: `Motor`, a `hinge` at the origin, its wrap's radius r1 = 0.008 m.
- The turntable: `Table`, a `hinge` C = 0.06 m along x, its hub's wrap r2 = 0.032 m, its
  inertia about its axis I = 1e-3 kg m^2.
- The tensioner: `Carriage`, a `slide` along +y at (0.042, 0.1), carrying `Idler`, a `hinge`
  whose wrap's radius is ri = 0.05 m. Its centre lies midway between the motor pulley's far
  side (x = -r1) and the turntable's (x = C + r2), and its radius is half that width: both
  its spans run along the slide, at any travel. The spring `tensioner` pulls the carriage
  out along +y, laid at a `preload` of 10 N, its `stiffness` k = 200 N/m.
- The belt: `belt`, closed over Motor, Table and Idler in that order, `EA` 200 N (a 3 mm
  polyurethane round belt), `damping` 0.04 s, laid at a `pretension` of T0 = 5 N: half the
  spring's preload, so the carriage is in balance at the lay. Its `material`, `belt`, has mu
  = 0.4 against PLA, every pulley's.
- The motor: `stall_torque` S = 0.03 N m, `noload_speed` w0 = 1 rad/s, its duty ramped to
  u = -0.35 by 0.05 s. It turns the motor's pulley so that the span from the motor to the
  turntable (segment 0) is the tight side, and the idler's two (segments 1 and 2) the slack.
- The load: a force on `Table` at 0.05 m from its axis, along +y, against the drive, 0 until
  0.5 s and rising at 3 N/s from there.

## The speed ratio

Each pulley's wrap angle comes from the line of centres: the tight span leaves the two
pulleys at beta = asin((r2 - r1) / C) off square, so the motor's pulley is wrapped over
theta1 = pi / 2 - beta = 1.159279 rad and the turntable's over pi / 2 + beta (the idler's half
a turn, pi).

A node of a belt that holds is a point of its pulley (`model.md`, "Cords", the closed
cord): with every node held and the spans' tensions steady, the belt's spans keep their
lengths, so the turntable turns r1 / r2 = 0.008 / 0.032 = 0.25 as fast as the motor, in
the same sense. With nothing on the turntable but its inertia, the motor settles where its
torque line gives nothing, u w0 = -0.35 rad/s. The start rings as the belt takes up the
turntable's inertia and dies away at the belt's damping; by 0.5 s, where the claims read it,
it is under a ten-millionth of the ratio, inside the claim's millionth. The model has no
creep (`model.md`, "Cords"): the ratio is r1 / r2 exactly whatever the tensions, once they
are steady.

## The slack side

The carriage's balance along the slide holds the idler's two spans at the spring's pull over
two: both run along the slide, so each pulls the carriage back with its whole tension, and
the idler, free on its hinge, carries the same tension round it. So the slack side stays at
half the spring's force while the load raises the tight side; the claim reads it at 1.1 s, in
the load's rise, to a ten-thousandth (the belt's damping adds its share of the tension's rate
there, about a hundred-thousandth).

## The slip

The belt slips where its grip, mu theta, is the smaller: on the motor's pulley (mu theta1 =
0.4637 against the turntable's 0.7929). It holds while its tight side is at most e = e^(mu
theta1) = 1.58996 times its slack side (`model.md`, "Friction at a node"), and sliding, it
is that: the claim reads the ratio at the last frame, the belt slipping, to a
hundred-thousandth.

The torque it carries at the turntable when it slips is r2 times the tension difference
there, dT. With the tensioner on the slack side, the slack side holds at T0 and the tight side
rises to e T0; but the belt stretches as the tight side rises, the carriage moves out to take
up its length, and the spring relaxes a little. The closed path's length balances that
(`docs/model.md`, "The design check", the belt's grip): with L_t the tight side's rest length,
L the belt's whole and kappa = EA c^2 / k (c = 2, the belt's length per metre of the
carriage's travel),

dT = T0 (e - 1) / (1 + (e - 1) L_t / (L + kappa)).

The lay gives L_t = 0.089117 m (the tight span, sqrt(C^2 - (r2 - r1)^2), and half of each
pulley's wrap, over 1 + T0 / EA) and L = 0.472955 m (the spans, 0.1 m each along the slide, and
every wrap whole, over the same), and kappa = 4 m, so dT = 2.915553 N: r2 dT = 0.093298 N m
at the turntable, r1 dT = 0.023324427 N m at the motor's pulley, the grip `involve check`
prints. The claim reads the belt's difference at the turntable where the motor's node first
slides (`slide[belt:0]` first below -1e-9 m), to 0.1 %.

The load's own torque at that moment is more by what spins the turntable up: past the
motor's stall the load drives the motor backward along its torque line, which speeds the
turntable at alpha = (r1 / r2)^2 (w0 / S) dQ/dt, with dQ/dt = 3 x 0.05 = 0.15 N m/s the
load's rise. So I alpha = 0.0003125 N m and the load's torque at the slip is 0.093610 N m. The
claim reads it from the ramp at the slip's time, to one frame of the ramp, 0.00015 N m; the
turntable has turned under 0.002 rad by then (0.0016 rad in the run), so its arm, 0.05 m times
the cosine of that turn, is 0.05 m to two millionths of it.

## The design check

The check judges the belt at rest (`model.md`, "The design check"): the motor's stall
torque times its duty's largest |u| against the grip at its pulley, r1 dT. At u = -0.35 the
motor drives up to 0.0105 N m, under the grip, and the check passes. The variant runs the
motor at full duty: 0.03 N m, past 0.023324427 N m, and the check refuses it, its adjustment
the tension at rest times 0.03 / 0.023324427 = 1.2862.
