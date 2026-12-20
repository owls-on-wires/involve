# 19-arm: a two-link printed arm lifting a load, with friction at both pins

`scene.json` is a printed arm: an upper arm on a shoulder pin, a forearm on an elbow pin at
its end, and a load held at the forearm's tip. Two small gearmotors, one at each joint, ramp
their duty up from zero and lift the arm from hanging to where each motor's stall torque meets
the weights' moment it carries; there the pins' friction holds it still. Each pin is printed
(PLA) and has friction against its bore, a torque `mu` x `pin_radius` x the pin's load, read
from the joint's reaction (`model.md`, "Friction at a joint"), and each declares the load it
breaks at, which the design check holds the pin's load to (`model.md`, "The design check",
`pin_load`). This page derives the numbers its `claims.json` holds from the scene's own
numbers, and says why the run's frames read them to the tolerances the claims give.
`the_arms_pin_loads_friction_and_hold_are_derived_from_its_scene`
(`crates/involve/tests/docs_examples.rs`) computes each from the scene and holds this page and
`claims.json` to them.

Everything lies in the plane y = 0. Both hinges turn about -y, so a positive turn lifts a link
hanging down z toward +x. Gravity is along -z, across both axes: every force on the arm lies in
the plane, so each joint's reaction (`reaction_force`, `outputs.md`) is all across its axis,
and its size is its pin's radial load.

## The scene's numbers

- The upper arm: `Upper`, a `hinge` on the world about -y through the origin, 0.2 m long
  hanging down z, its mass m_u = 0.15 kg at its middle, 0.1 m below the shoulder.
- The forearm: `Fore`, a `hinge` whose `parent` is `Upper`, its pivot (the elbow) at the upper
  arm's end, 0.2 m below the shoulder; its mass m_f = 0.1 kg at its middle, c_f = 0.1 m beyond
  the elbow. Its angle is its own, relative to the upper arm.
- The load: `Load`, a `fixed` body whose `parent` is `Fore`: carried rigidly at the forearm's
  tip, L_l = 0.2 m beyond the elbow, its mass m_l = 0.2 kg.
- The motors: on the shoulder `stall_torque` 3 N m, `noload_speed` 20 rad/s, its duty 0 at
  t = 0 rising to u_u = 0.35 at 2 s and held; on the elbow 1 N m, 20 rad/s, its duty rising to
  u_f = 0.4 at 2 s and held.
- The pins: the shoulder's `radius` r_u = 0.002 m, the elbow's r_f = 0.0015 m, both PLA, each
  joint's `mu` 0.3 against its pin. The shoulder's pin breaks at 300 N, the elbow's at 150 N,
  each judged at a `safety_factor` of 3: limits of 100 N and 50 N.
- The `Frame`, the `Post` and the `stay`: a slack `stay` joined two fixed bodies and carried nothing:
  a scene needed a cord before 2.0.0, and `involve migrate` dropped this one's, with the bodies
  only it named.

## The pins' load at rest

At rest a joint's reaction holds up everything it carries: the shoulder's pin the upper arm,
the forearm and the load, (m_u + m_f + m_l) g = (0.15 + 0.1 + 0.2) x 9.81 = 4.4145 N, the
elbow's the forearm and the load, (m_f + m_l) g = 2.943 N, whatever the arm's pose: the weights
are vertical and the reaction is their sum. The first frame is the laid state, the arm hanging
still, and its reactions are the statics' (`model.md`, "Reactions"), so the claims read both
there to 0.000000001 N. At the end the arm is held still (below), its joints at rest, and the
claims read the same numbers there, to the same tolerance.

The design check sees this load (`pin_load`): with every body at rest, the reaction across each
joint is the weights it carries. Both are far under their pins' limits, so the check has no
finding. The motors prescribe no angle, so the check judges the arm at its scene pose alone, and
says so in a note.

## The pins' peak load

While the arm lifts, each pin carries more than the weights: the reaction is what moves the
bodies it carries, their masses times their centres' accelerations, less their weights, so
each pin's load is the weights plus the accelerations' share. The motors ramp their duty over
2 s and their lines damp the turn (a motor's torque falls by `stall_torque` / `noload_speed`
for each rad/s), so the lift is slow: the bodies' centres accelerate at a few hundredths of g,
and the peak sits within a tenth over the weights. The claims read each pin's peak over the run
as the band from its weights to a tenth over them, 4.4145 to 4.85595 N at the shoulder and
2.943 to 3.2373 N at the elbow. This is the share the design check leaves for what it does not
see: it warns past `design.pin_load_share` (0.5) of a pin's limit, so a pin it passes has twice
its static load in hand.

## The friction

While a joint turns, its friction torque is its bound against the motion: `mu` x its pin's
radius x its pin's radial load, the load read from the step before (`model.md`, "Friction at a
joint"). The claims read it at t = 0.5 s, where both joints turn up, as the ratio of the
joint's `friction` to its pin's load in the same frame: -0.3 x 0.002 = -0.0006 at the
shoulder, -0.3 x 0.0015 = -0.00045 at the elbow. The load the friction read is a step
(0.0001 s) older than the frame's. The load moves by under 2 N a second anywhere in the run
(its excess over the weights rises and falls over tenths of a second), so over one step by
under 0.0002 N, under a part in ten thousand of either pin's load: the ratio is off by under
a ten-thousandth of its size, 0.00000006 at the shoulder, and the claims read it within
0.0000001.

The friction reads its own pin's load, and moves it: a friction torque turns the bodies the
joint carries and so changes the reaction it reads. Its gain, `mu` x `pin_radius` x M d /
I_a (M the carried mass, d its centre's distance from the axis, I_a its inertia about the
axis, at the scene's pose), is 0.001731 at the shoulder and 0.002409 at the elbow, far under
`solver.pin_lag_gain` (0.5), so the step takes the scene.

## The hold

At 2 s the duties stop rising. The arm overshoots a little and comes back, the motors' lines
damping it, and comes to rest: each joint sticks where its motor's stall torque meets the
weights' moment it carries within its friction band. The elbow's motor holds the forearm and
the load alone, so the forearm's angle from hanging, the shoulder's and the elbow's together,
is where u_f x 1 N m meets their moment about the elbow,
(m_f c_f + m_l L_l) g sin(theta) = 0.4905 sin(theta) N m:
theta = asin(0.4 x 1 / (9.81 x (0.1 x 0.1 + 0.2 x 0.2))) = 0.953583 rad. The joint sticks
anywhere its friction holds the difference, mu r_f (m_f + m_l) g = 0.0013244 N m, so the
forearm rests within asin((0.4 + 0.0013244) / 0.4905) - 0.953583 = 0.0046806 rad of it (the
wider side), and the claim reads it within 0.0047 rad. The shoulder's stall torque, 1.05 N m,
holds the whole arm's moment the same way.

## A pin too weak

A pin printed lying down, its layers across the load, breaks at less than one printed
upright, by a few times. The variant gives the elbow's pin a `break_load` of 5 N, a figure
chosen to show the refusal rather than a printed pin's, at a `safety_factor` of 2:
its limit, 2.5 N, is under the 2.943 N it carries at rest, so the design check refuses the
scene (`pin_load`, REFUSE), and `involve run` refuses to start. Its adjustment is the
`break_load` that clears it: over 2.943 x 2 = 5.8860 N, and over 11.7720 N to clear the
warning too.
