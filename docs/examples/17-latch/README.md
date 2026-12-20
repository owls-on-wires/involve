# 17-latch: a spring-loaded hook holding a lid its spring pushes open, released by a motor

`scene.json` is a box's catch: a lid on a hinge is pushed open by its torsion spring, and a
steel hook, held shut on its seat by a spring of its own, catches the lid's front edge under
its tooth. The latch holds the lid with the motor at rest; a small gearmotor on the hook's
pivot then ramps its torque up from zero, turns the hook off the lid's edge, and the lid
swings open to where its spring holds it (`building-scenes.md`, "A latch, whole"). This page
derives the numbers its `claims.json` holds from the scene's own numbers, and says why the
run's frames read them to the tolerances the claims give.
`the_latchs_hold_release_and_open_lid_are_derived_from_its_scene`
(`crates/involve/tests/docs_examples.rs`) computes each from the scene and holds this page and
`claims.json` to them.

Everything lies in the plane y = 0. Both hinges turn about -y, so a positive turn lifts the
lid's free end and opens the hook; the moment of a force (F_x, F_z) at (r_x, r_z) from a
hinge, in that sense, is r_x F_z - r_z F_x.

## The scene's numbers

- The lid: `Lid`, a `hinge` about -y through (-0.1, 0, 0), a 100 mm aluminium plate whose top
  is at the hinge's height. Its mass m = 0.0486 kg, its centre of mass d = 0.05 m out along it
  and e = 0.0015 m below the hinge's line (half its 3 mm thickness). Its `nose`, the `point`
  of a `face` guide on its top at its front edge, is L = 0.1 m from the hinge.
- The lid's spring: `lid_spring`, a joint spring on the lid's hinge, `stiffness`
  k = 0.5 N m/rad, `damping` 0.02 N m s/rad, its `rest` theta_rest = 1.5 rad: at the closed
  pose it pushes the lid open with k theta_rest = 0.75 N m. That is the load the latch holds.
- The hook: `Hook`, a `hinge` about -y through its pivot at (0.002, 0, 0.01), steel: its mass
  m_h = 0.0056 kg, its centre of mass x_h = 0.00016 m beside the pivot (toward the seat) and
  below it. Its `tooth`, a `face` guide facing down, lies on the lid's nose: the pivot is
  a = 0.01 m above the tooth and b = 0.002 m beside the nose, on the side away from the lid.
  The tooth reaches 2 mm over the lid's edge.
- The hook's spring: `hook_spring`, `stiffness` k_h = 0.08 N m/rad with its `rest` at
  theta_h = -0.1 rad, past the seat: it presses the hook's `back` onto the frame's `seat`
  (a stop) with a preload.
- The contact: `catch`, the lid's nose (`body_a`, a point) on the hook's tooth (`body_b`, a
  face), mu = 0.2 between them (`model.md`, "Contacts").
- The motor: on the hook, `stall_torque` T_s = 0.1 N m, `noload_speed` 20 rad/s; its duty
  rises from 0 at the start to 0.8 at 0.8 s and stays there, so at stall its torque rises at
  0.1 N m/s.
- The `Anchor` and the `stay`: a slack `stay` joined two fixed bodies, well below the parts, and
  carried nothing: a scene needed a cord before 2.0.0, and `involve migrate` dropped this one's,
  with the bodies only it named. The meshes are boxes from `make_meshes.py`, which prints the
  boxes' masses, centres and inertias; the scene carries them rounded, and every number below is
  derived from the scene's.

## The hold

The tooth faces down onto the nose: the contact pushes the lid down and the hook up with its
normal force N. Its friction lies along the tooth, along x, through the lid's hinge (the nose
is at the hinge's height), so it has no moment on the lid, and the lid's balance about its
hinge alone gives N: the spring's moment k theta_rest less the weight's m g d, over the nose's
arm,

N = (k theta_rest - m g d) / L = 7.261617 N.

On the hook the stuck friction and the seat share what holds it, and how they share it is not
determined (a hook seated on its stop and stuck at its tooth: `model.md`, "Contacts"); N is.
The run reads it within its Newton tolerance, and the lid does not move: its `q` holds within
the solve's resolution until the release.

The hook holds without effort because the nose's push closes it: N acts at the nose, b to the
lid's side of the pivot, a moment -N b, toward the seat. A latch whose pivot sat on the lid's
side of the nose would be opened by the load it holds.

## The release

Opening the hook turns the tooth about the pivot: at the nose it moves along +x by a a radian
(it slides off the lid's edge) and down by b a radian (it pushes the lid down a little). So
the motor must overcome, at the instant the hook leaves its seat:

- the tooth's friction, sliding along the nose: mu N a = 0.0145232 N m;
- the nose's closing moment: N b = 0.0145232 N m (the two are equal here only because
  mu a = b);
- the hook spring's preload at the seat: k_h (0 - theta_h) = 0.008 N m;
- the hook's weight, its centre beside the pivot: m_h g x_h = 8.790e-6 N m.

The release torque is their sum, N (mu a + b) + k_h (0 - theta_h) + m_h g x_h
= 0.0370553 N m. The motor is at stall while the hook is held, so its torque is T_s = 0.1 N m
times its duty, rising at 0.1 N m/s, and it reaches the release torque at 0.370553 s. The seat's
`stop_force` falls along the ramp and reaches zero there; the hook's `q` then rises from zero.
The claim reads the motor's `motor_torque` at the time the hook's `q` passes 1 microradian,
linear between the two frames either side of it: the hook leaves its seat inside one frame,
so the read is within the ramp's torque over one frame, 0.1 N m/s times 0.001 s, 0.0001 N m
over one output frame.

The hook then opens as fast as the ramp lets it, its spring and the friction against it, the
tooth sliding along the nose, and the nose's normal force rises a little as the tooth presses
the lid down. The tooth clears the nose once it has turned 0.2 rad (its 2 mm lip over a), for
which the motor needs about 0.0531 N m, under the 0.08 N m of the duty's plateau. In the run
the contact opens at 0.728 s (`contact_open`), later than the static torque says because the
motor's torque falls with its speed.

## The open lid

Let go, the lid swings up and comes to rest where its spring's moment holds its weight's,
k (theta_rest - theta) = m g (d cos(theta) + e sin(theta)), at
theta = 1.494962 rad (85.65 degrees), its spring still pushing with 0.0025 N m. Its inertia
about the hinge is I_l = 1.6215e-4 kg m^2, and the spring's damping is just over critical: the
swing does not overshoot, and its slower root, -32.2 /s, leaves less than 1e-9 rad of it by the
end, 0.7 s after the duty's plateau begins.

## What the run shows besides

- `contact_close` at the first frame after the start (a contact closed from the start has zero
  force at frame 0, `model.md`, "The events") and `contact_open` when the tooth clears the
  nose.
- `contact_friction`: the stuck friction while the latch holds, mu N along the tooth when it
  slides; booked in the energy record's `slide` as the force times its slip (`model.md`, "The
  energy balance").
- The hook ends near q = 0.9 rad, where its spring's moment meets the plateau's torque.
- The energy record: the balance holds to the step at every frame but one. The nose is a
  point, so it leaves the tooth's border within one step and its 7.75 N falls to zero in that
  step; the frame after the release holds that step's balance alone, not yet first order, and
  the energy walk (`crates/involve/tests/ladders.rs`) names it as a finding, `LATCH_LET_GO`,
  with its measured ratio. Every frame before it and after it is held to the bound.
