# 21-gimbal: a camera held level on a two-axis gimbal while the deck under it rolls and pitches

`scene.json` is a camera on a boat's deck, on an active two-axis gimbal. The deck rolls and
pitches by two angle tables, and the gimbal's two motors turn it back by two more, so that
the camera stays level. The deck and the gimbal are each a `universal`: two angles about two
axes through a point, square to each other (`model.md`, "Bodies and their joints"). This page
derives the numbers its `claims.json` holds from the scene's own numbers, and says why the
run's frames read them to the tolerances the claims give.
`the_gimbals_level_tilt_and_holding_torque_are_derived_from_its_scene`
(`crates/involve/tests/docs_examples.rs`) computes each from the scene and holds this page
and `claims.json` to them.

## The scene's numbers

- The deck: `Deck`, a `universal` on the world about its `point` at the origin, `axis_a`
  along x (its roll, a) and `axis_b` along y (its pitch, b). Its two `angle` tables, one on
  each coordinate (`"on": "a"`, `"on": "b"`), run through the same rows: a = 0, 0.2, -0.15,
  0.1, 0 rad and b = 0, 0.1, 0.12, -0.1, 0 rad at 0, 1, 2, 3 and 4 s, linear between rows.
- The gimbal: `Gimbal`, a `universal` whose `parent` is the deck, about its `point` h = 0.1 m
  over the deck's, its `axis_a` along y and its `axis_b` along x: the deck's two axes in the
  other order. Its tables are the deck's turned back, its a the negative of the deck's b and
  its b the negative of the deck's a, at the same rows. Its own centre of mass is on its
  point.
- The camera: `Camera`, `fixed` on the gimbal, m = 0.3 kg at d = 0.02 m forward (x) of the
  gimbal's point and e = 0.02 m over it, level at the scene's pose.
- The lead: `lead`, the camera's cable from the deck, laid with 0.05 m of slack. It is the
  camera's own cable, not a cord the scene needs, and it never comes taut.

## The camera level

A universal turns its body by `rot(axis_a, a) rot(axis_b, b)`: about `axis_a`, then about
`axis_b` as the first turn carried it (`model.md`, "Bodies and their joints"). The deck
turns by R_d = rot(x, a) rot(y, b). The gimbal's axes are carried by the deck ("Parents and
chains"), so the camera turns by R_d times the gimbal's own turn, rot(y, -b) rot(x, -a):

R_d rot(y, -b) rot(x, -a) = rot(x, a) rot(y, b) rot(y, -b) rot(x, -a) = I

at every time, because the four tables are read at the same time and run through the same
rows. The camera's tilt, the angle its z axis makes with the world's, is the rounding's at
every frame, and the claim holds the run's to 1e-12 rad. Nothing
the solver does enters: every coordinate of the run is a table's, and a body on a universal
is laid by its two angles alone.

## The deck's tilt

The deck's z axis is R_d z = (sin b, -sin a cos b, cos a cos b), so it tilts by
acos(cos a cos b). That grows with |a| and with |b|, both linear between rows, so it is
largest at a row: at 1 s, acos(cos 0.2 x cos 0.1) = 0.223307 rad. The test derives it at
every frame from the composed matrices.

## The gimbal's holding torque

The camera's weight hangs d = 0.02 m forward of the gimbal's point, a moment m g d about
the y axis. The gimbal's first axis is that y axis carried by the deck, R_d y = (0, cos a,
sin a), so its drive holds m g d cos a of it. Its second axis, along x, holds none: the
weight's moment has no x part while the camera is level.

The camera is level and does not turn, so every point of it moves as the gimbal's point
does. That point swings on the deck, h over the deck's point, and between rows the deck's
rates a' and b' are constant. Its turn rate is w = a' x + b' rot(x, a) y, the second axis
as the first turn carried it, and the two parts are square to each other, so
|w|^2 = a'^2 + b'^2. The point's acceleration is |w|^2 h toward the
deck's point, nearly straight down, and it lightens the camera's weight by that much. At 3.5 s,
a = 0.05 rad and a' = b' = -0.1 and 0.1 rad/s, so the drive on the gimbal's a is

-m d (g cos a - |w|^2 h) = -0.3 x 0.02 x (9.81 x cos 0.05 - 0.02 x 0.1) = -0.058774 N m.

The centripetal share, m d |w|^2 h, is 1.2e-5 N m of it: without it the claim would be
off by six times its tolerance. This
is the chain's inertia: the camera's mass counted on the deck's coordinates through the
gimbal's ("Parents and chains"). What the closed form leaves out is that acceleration's
level part, |w|^2 h times the point's reach off the vertical (under |a| + |b|), acting on
the camera's height e over the point: under 1.2e-6 N m, inside the tolerance. The step's
own error on a centripetal acceleration, the chord of the turn rather than its tangent, is
a share |w| h_step / 2 of it, under 1e-9 N m.

## The order the turns are undone in

The variant gives the gimbal the deck's axes in the deck's own order, x then y, and swaps its
two tables, so it turns by rot(x, -a) rot(y, -b). The camera then turns by the commutator

rot(x, a) rot(y, b) rot(x, -a) rot(y, -b),

which is not the identity: two turns about different axes do not undo in the order they were
made. To second order in the angles it is a turn of a b about z, a yaw. The camera's tilt is
of third order, largest at 1 s, 0.002224 rad: under a hundredth of the deck's tilt, but over a
billion times the level camera's. The test derives it at every frame from the composed
matrices.
