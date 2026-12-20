# 18-cam: a motor's cam lifting a spring-returned follower, and a ratchet holding it

`scene.json` is a cam shaft: a small gearmotor turns a shaft that carries a cam under a
follower and, beside it, a ratchet wheel under a pawl. The cam lifts the follower against its
compression spring and its weight; the pawl rides the wheel's ramp and clicks off its tooth
once a turn. When the motor's duty falls to zero the follower pushes the cam back down its
rise, and the pawl's tooth stops it there (`building-scenes.md`, "A cam, whole"). Neither the
cam nor the wheel is drawn: each is its table, a law between the shaft's angle and the
follower's (or the pawl's) coordinate (`model.md`, "Laws between joints"). This page derives
the numbers its `claims.json` holds from the scene's own numbers, and says why the run's
frames read them to the tolerances the claims give.
`the_cams_lift_lift_off_speed_and_hold_are_derived_from_its_scene`
(`crates/involve/tests/docs_examples.rs`) computes each from the scene and holds this page and
`claims.json` to them.

## The scene's numbers

- The shaft: `Cam`, a `hinge` about -y through the origin, its inertia 2e-5 kg m^2 about its
  axis (the cam and the wheel together). Its angle is the cam's angle: the two tables read it.
- The cam: `lift`, a law from `Cam` to `Follower`, `sense` `">="` (the follower rests on the
  cam and may leave it), its `profile` 17 rows, one each sixteenth of a turn, of an
  eccentric's lift `e (1 - cos(theta))` with e = 0.005 m: 0 at 0, 0.005 m at a quarter turn,
  0.01 m at the nose, half a turn. `interp` `"spline"` reads it as the cubic spline through
  the rows, smooth to its second derivative, and `period` a turn (2 pi) repeats it. Its
  `point` is the follower's flat foot, for the drawing.
- The follower: `Follower`, a `slide` up z, its mass m = 0.1 kg, laid at lift 0.
- The return: `return`, a spring from the follower's foot to a point of the frame 40 mm above
  it, k = 20 N/m, laid at preload -0.2 N (compressed: it pushes the follower down). At lift y
  it pushes 0.2 + 20 y N, and the weight adds m g: the return is
  F(y) = 0.2 + 20 y + m g (N), and at the nose F_n = F(2 e) = 1.381 N.
- The ratchet: `hold`, a law from `Cam` to `Pawl`, `">="`, linear, `period` a turn: one tooth,
  a ramp rising s0 = 0.03 rad of the pawl's angle a radian of the shaft's, from its foot at
  pi/4 round to its crest 0.01 rad before the next foot, then the face back down to the foot
  in that 0.01 rad, a slope of s1 = 18.8. The table starts at its foot, so the shaft's 0 lies
  on the ramp, where the ramp reaches 0: the pawl is laid touching it.
- The pawl: `Pawl`, a `hinge` about -y, its mass m_p = 0.01 kg with its centre c = 0.02 m out
  along it, so a positive turn lifts it and its weight presses it onto the wheel.
- The motor: on the shaft, `stall_torque` T_s = 0.05 N m, `noload_speed` w0 = 40 rad/s. Its
  duty is 1 to 0.6 s, then 0.12 (a plateau) to 1.4 s, then falls linearly to 0 at 3.4 s.
- The `Bracket` and the `stay`: a slack `stay` joined two fixed bodies and carried nothing: a
  scene needed a cord before 2.0.0, and `involve migrate` dropped this one's, with the bodies
  only it named.

## The lift

A closed law holds the follower on its table: its `q` is the table's f at the shaft's angle,
to the solver's tolerance. At a row the spline is the row, so where the shaft has turned a
quarter turn the follower is at 0.005 m, at the nose 0.01 m, at three quarters 0.005 m. The
claims read the follower's `q` at the time the shaft's `q` crosses each angle on its first
turn, linear between the two frames either side: the frames are dt = 0.0005 s apart and the
shaft turns under w* (below), so the read is within (w* dt)^2 max|f''| / 8 = 4.3e-7 m of the
row, under the claims' 0.000001 m.

## The lift-off speed

On the cam the follower's acceleration is f'' w^2 + f' a (w the shaft's rate, a its
acceleration), and the law pushes it up with what that takes beyond the return:
law_force = F(y) + m (f'' w^2 + f' a). At the nose f' = 0, so the shaft's own acceleration
drops out whatever the motor does, and the push is F_n - m |f''| w^2. It reaches zero, and the
follower leaves the cam, at

w* = sqrt(F_n / (m |f''(pi)|)) = 52.2186 rad/s.

f'' is the spline's, not the eccentric's: the spline through the rows has its second
derivative at the nose f''(pi) = -0.005064569 m/rad^2, not -e. It is linear between rows, so
its extremes are at rows; a scan of every piece finds the least rate over the turn at the
nose, w* above, where the return is largest but the curvature is largest too.

The claim reads it back from the run at the second nose (the shaft's `q` crossing 3 pi): the
shaft's rate w and the law's force there give w* = w / sqrt(1 - law_force / F_n). The read
errs where the frames straddle the nose: the spline's third derivative turns there, by
0.001963 m/rad^3, so the law's force is a V across the nose, and its linear read between two
frames is high by at most a quarter of that turn times m w^2 over the frames' angle w dt. That
puts w* off by at most w*^2 |df'''| dt / (8 |f''(pi)|) = 0.066 rad/s; the claim holds it
within 0.1 rad/s, and the run reads it 0.04 rad/s high.

The shaft never reaches w*: the motor's line gives T_s (1 - w / w0) at full duty, and on the
fall the follower pushes the shaft forward with at most T_max = 0.006424 N m (its return times
the slope, at most past the quarter turn), so the shaft turns at most
w0 (1 + T_max / T_s) = 45.1 rad/s, with T_s = 0.05 N m and w0 = 40 rad/s. The run's fastest
is 44.7 rad/s, and the follower never leaves its cam: no `law_open` on it.

## The hold

At the plateau's duty the motor stalls at u2 T_s = 0.006 N m. That is over what the follower
pushes back with at the pawl's face and under its greatest push on the rise, so the shaft
crawls up the rise past the face (the pawl clicks off its tooth once more) and stops short of
the rise's steepest. As the duty falls, the motor's torque falls with it, the follower pushes
the shaft back down the rise, and the pawl's face stops it at the foot of the tooth, pi/4,
whichever turn it is on.

There the shaft is at rest with the duty at zero, and its balance alone gives what the pawl
holds: the follower's push turned through the cam's slope. At pi/4 (a row)
f(pi/4) = 0.001464466 m, the spline's slope f'(pi/4) = 0.003535059 m/rad, the return
F(f(pi/4)) = 1.210289 N, and the pawl's `law_reaction` is T = 0.004278444 N m. The pawl, seated
at the tooth's foot, the ramp and the face both touching it, presses with its weight's moment
at its angle there, m_p g c cos(q_p) = 0.00193537 N m, its `law_force`. The face is steep
enough to keep it down: the shaft's torque would lift the pawl over it only past
s1 W = 0.0364 N m.

The claim on `law_reaction` holds it within `newton_tol`, the settings' default
(`involve_geom::consts::NEWTON_TOL`), 1e-8 N m. The reaction is read off the cam's own
balance, and that row is solved to `newton_tol` in its own units, N m. Since 1.24.0 (AI.6)
each row's tolerance has been scaled by that row's own coordinate mass. Before that, the law
row read the follower's mass, 0.1 kg. That left its last iterate far inside the tolerance, so
a 1e-9 bound held by that margin and not by the solve. Measured since then, the error is
2.67e-9 N m, inside the row's own tolerance.

## What the run shows besides

- `law_open` and `law_close` on the pawl once a turn: it leaves the crest and lands on the ramp
  beyond the face (its click), each `law_close` naming the tooth it landed past. Four while
  the duty is full and one on the crawl past the face.
- `law_gap` of the follower 0 throughout; `law_force` of the follower its push, least at the
  noses.
- The shaft's `q` still from when the pawl catches it, about 2 s, to the end.
