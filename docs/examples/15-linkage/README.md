# 15-linkage: a crank-rocker four-bar, a motor on its crank and a load on its rocker

`scene.json` is a four-bar linkage lying flat: a crank turned by a small gearmotor, a coupler
from the crank's tip, and a rocker on its own pivot, the coupler's far end pinned to the rocker's
tip (`building-scenes.md`, "A linkage, whole"). This page derives the two numbers its
`claims.json` holds from the scene's own numbers, the rocker's sweep and the pin's peak
reaction, and says why the run's frames read them to the tolerances the claims give.

## The scene's numbers

- The frame: the crank's pivot O2 at the origin and the rocker's pivot O4 on the x axis,
  d = 0.1 m apart.
- The crank: a = 0.03 m, from O2 to the coupler's hinge A (the `Coupler`'s `position`, the crank
  its `parent`).
- The coupler: b = 0.09 m, from A to the pin B (the pin's `point_a`, in the coupler's frame).
- The rocker: c = 0.06 m, from O4 to B (the pin's `point_b`, in the rocker's frame).
- Every hinge turns about z, the way gravity points, so the linkage lies flat on a table: its
  weight is held by the hinges, and does no work as it turns. The pin's `axis` is z too: it holds
  B on the coupler and B on the rocker together in the plane, the two rows of a planar pin
  (`model.md`, "Closed loops").
- The scene draws the linkage closed, the crank along +x: B is where a circle of b about A meets
  a circle of c about O4, the point the pin's two entries name, to the double's digits. The
  reader refuses a pin whose points do not meet (the variant below).
- The links: the crank 0.01 kg, the coupler 0.02 kg and the rocker 0.015 kg, each with its
  centre of mass halfway along it and its `inertia` about z.
- The motor: `stall_torque` T_s = 10 N m, `noload_speed` w_0 = 3 rad/s, its line
  T = T_s (1 - w / w_0): a gearmotor of a few tens of turns a minute.
- The load: a constant 5 N on the rocker at B, along -x, back towards the crank.
- The `Bracket` and the `stay`: a slack `stay` joined two fixed bodies and carried nothing: a
  scene needed a cord before 2.0.0, and `involve migrate` dropped this one's, with the bodies
  only it named (`building-scenes.md`, "A linkage, whole").

## A crank-rocker

The crank turns all the way round only when the linkage is a crank-rocker, Grashof's condition
with the crank the shortest link: the shortest and the longest together no longer than the other
two. Here s + l = 0.03 + 0.1 = 0.13 m and p + q = 0.09 + 0.06 = 0.15 m, so the crank turns, and
the rocker swings back and forth between two extremes. A linkage that failed it would bring the
crank to a dead point, where the run's `loop_singular` event and the design check's `singular`
finding say so (`model.md`, "Closed loops").

## The rocker's sweep

The rocker is at an extreme where the crank and the coupler lie in one line: the pin is then
b + a = 0.12 m from O2 (the crank pointing at it) or b - a = 0.06 m (the crank folded back under
the coupler). The triangle O2 O4 B with its three sides known gives the rocker's angle from the
frame's line by the law of cosines, arccos((d^2 + c^2 - r^2) / (2 d c)) for r the pin's distance
from O2:

- r = b + a: 1.6375125 rad (93.823 degrees);
- r = b - a: 0.5856855 rad (33.557 degrees).

The rocker sweeps the difference, 1.0518269 rad, 60.265 degrees. The run's `angle` of the
rocker, from its least to its greatest over the run, is that sweep: the crank turns more than
twice in the 5 s, so both extremes are passed. The frames, at 1000 a second, fall at most half a
frame's turn of the crank either side of an extreme, where the rocker's angle is flat and curves
away by half its second derivative times that turn squared: 1.3e-06 rad, the two extremes
together, against the claim's 0.00001.

## The pin's reaction

With light links turning slowly, the coupler carries only its two pin forces, so the pin's force
lies along the coupler, and the rocker's moment about O4 balances the load's: the force is the
load's moment over the rocker's length times the sine of the angle between coupler and rocker,
the transmission angle. That angle is furthest from square with the crank along the frame's line
pointing at the rocker's pivot (A then d - a = 0.07 m from O4): 50.98 degrees, against
118.78 degrees with the crank pointing away from it (A then d + a = 0.13 m from O4). So the
force peaks near there, where the rocker also stands nearly square to the load: 6.4303 N at
1.491 degrees of the crank's turn from the lay, the quasi-static peak.

The links are not weightless, and the crank does not turn at a constant speed: the motor's line
gives the speed at each pose from the torque the linkage asks of it there, from 2.9485 to
3.0422 rad/s, and each link's inertia adds to the moments, the rocker's I_O4 alpha_r about its
pivot and the coupler's I_c alpha_c and m_c a_G about A, every acceleration the pose's
derivatives in the crank's angle times its speed squared, and their first times its rate of
change. With those, the two moment balances, about O4 for the rocker and about A for the coupler,
give the pin's force at each pose, and its peak over a turn is 6.426528 N at 1.422 degrees: the
claim's 6.4265 N. The links' inertia takes 0.0037 N off the quasi-static peak, 37 times the
claim's tolerance: a quasi-static reading would fail it.

The frames sample that peak: half a frame's turn either side, the force's curvature there
leaves 5.7e-06 N, and the number as written is rounded by 2.8e-05 N, both together under half
the claim's 0.0001 N.

The motor starts the crank from rest at the lay. Its line is steep, T_s / w_0 = 3.3 N m s, and
the linkage's inertia at the crank (its kinetic energy at a unit speed of the crank, twice over)
is at most 2.98e-05 kg m^2 over a turn, so the speed comes onto the line with a time constant
tau = I / (T_s / w_0) = 8.9e-06 s, a small share of the 8.2 ms the crank takes to reach the
peak's pose the first time: every pass through the peak, the first included, is at the speed the
line gives.

## The variant: a pin drawn open

With the rocker's pivot 1 mm further along x, the pin's two points are 1 mm apart where the scene
draws them, past the 1e-06 m a pin is drawn closed within (`scene_bounds.PIN_GAP.high` in
`involve limits`). The reader refuses the scene by the pin's name and its gap, and moves no body
to close it: the maker draws the linkage closed, as they would assemble it.
