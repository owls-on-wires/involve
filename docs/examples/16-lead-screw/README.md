# 16-lead-screw: a motor lifting a platform on a lead screw that holds it, and a lid on a torsion spring

`scene.json` is a small lift: a gearmotor turns a lead screw that carries a platform up, then
the duty drops to zero and the screw holds the platform where it stopped, by its thread's
friction alone. Beside it a lid on a hinge is held open by a torsion spring against its own
weight (`building-scenes.md`, "A lead screw, whole"). This page derives the numbers its
`claims.json` holds from the scene's own numbers, and says why the run's frames read them to
the tolerances the claims give. `the_lead_screws_lift_hold_and_lid_are_derived_from_its_scene`
(`crates/involve/tests/docs_examples.rs`) computes each from the scene and holds this page and
`claims.json` to them.

## The scene's numbers

- The screw: `Platform`, a `screw` body with its axis up, `pitch` p = 0.002 m a turn and a
  right `hand`, so it rises as it turns positively about its axis. Its coordinate q is its
  travel; it turns 2 pi q / p as it travels (`model.md`, "Bodies and their joints"). The
  platform and the screw are one body: m = 1 kg, its inertia about the axis I = 1e-5 kg m^2.
- The thread: its `tendons.joints[]` entry, mu = 0.2 on the thread's mean `radius`
  r = 0.004 m (an 8 mm pitch diameter), a square thread (no `flank_angle`). Its lead angle
  lambda = atan(p / (2 pi r)) = 0.0794101 rad (4.550 degrees), its friction angle
  phi = atan(mu) = 0.1973956 rad (11.310 degrees).
- The motor: `stall_torque` T_s = 0.1 N m, `noload_speed` w0 = 20 rad/s, its line
  T = T_s (u - w / w0) on the screw's rate of turn w (a screw counts as a hinge for the
  motor, `model.md`, "Drives"). Its duty u is 1 to 2 s, falls to 0 by 2.01 s and stays there.
- The lid: `Lid`, a `hinge` about -y through its pivot, so a positive q lifts its free end;
  m_l = 0.1 kg, its centre of mass d = 0.08 m out along it. Its joint spring `lid_spring`
  has `stiffness` k = 0.2 N m/rad, `damping` 0.02 N m s/rad and its `rest` at
  theta_rest = 1.2 rad: unloaded, it would hold the lid there.
- The `Bracket` and the `stay`: a slack `stay` joined two fixed bodies and carried nothing: a
  scene needed a cord before 2.0.0, and `involve migrate` dropped this one's, with the bodies
  only it named.

## The lift

The weight is W = m g = 9.81 N. Raising it at a steady speed takes the torque
W r tan(lambda + phi) = 0.0111480 N m (Shigley's square thread), of which W p / (2 pi) =
0.00312262 N m lifts the load and the rest is the thread's friction: the raising efficiency
tan(lambda) / tan(lambda + phi) is 0.280105. The motor's line gives the screw's rate of turn
where its torque meets that: w = w0 (1 - tau / T_s) = 17.77039 rad/s, and the platform rises
at v = p w / (2 pi) = 0.00565649 m/s.

From rest, the speed approaches v as the motor's slope, carried through the thread, pulls it
in. On the travel the screw's generalised mass is M = m + I (2 pi / p)^2 = 99.696 kg (the
turn's inertia is nearly all of it), the motor's slope is b = (T_s / w0) / (r tan(lambda))^2 =
49348.0 N s/m, and the thread's normal force carries a share of the acceleration
(`model.md`, "Friction at a joint"), so the speed obeys M' v' = (1 - mu tan(lambda)) b (v - v*)
with M' = M + mu cot(lambda) (m - I / r^2) = 100.639 kg: it closes at
kappa = b (1 - mu tan(lambda)) / M' = 482.545 /s, a time constant 1 / kappa = 0.0020723 s.

The run's step is backward Euler: from rest its speed after n steps is v (1 - rho^n), rho =
1 / (1 + h kappa), and its travel h times their sum, v (t - h rho (1 - rho^n) / (1 - rho)).
Since h rho / (1 - rho) = 1 / kappa exactly, once rho^n has died away the platform is at
v (t - 1 / kappa), the continuous lag to the digit, and it reaches H = 0.01 m at
H / v + 1 / kappa = 1.769953 s. Past the start the travel is a straight line in t, so the
claim's crossing, read linearly between two frames, is that time; and its speed read from
1 s to 2 s is v, the start's transient by then (1 + h kappa)^-n, under 1e-200.

## The hold

At 2 s the duty falls to zero. The motor's line, with no duty, brakes the screw (T = -T_s w /
w0), the thread's friction with it, and the platform stops within a few hundredths of a
second. Then nothing turns it. Lowering a load takes a torque W r tan(phi - lambda) =
0.00465135 N m held against the motion, which is positive because lambda is under phi: the
screw self-locks (Shigley's pi mu d_m >= p). The thread sticks, its friction carrying the
weight's moment through the thread, W p / (2 pi) = 0.00312262 N m, and the platform does not
move: its `q` at the end is its `q` at 2.5 s. The `screw_torque` column is the thread's
friction torque, and at rest it reads that moment. The design check notes the screw as
self-locking with its motor (`involve check --json`'s `notes`); without a motor it would WARN.

A self-locking thread whose screw has too little inertia about its axis is refused (its
Painleve case, `model.md`, "Friction at a joint"); here rho = I / (m r^2) = 0.625 is well
over tan(lambda) tan(phi - lambda) = 0.00943, so the slip the thread would take is unique.

## The coarser lead

With an 8 mm lead (`pitch` 0.008 m, the variant) the lead angle is atan(p / (2 pi r)) =
0.3081691 rad (17.657 degrees), over phi: the screw back-drives. When the duty drops the
weight runs the platform back down and turns the motor, whose line brakes it; it settles
where the motor's braking torque T_s w / w0 meets the torque the weight drives the screw with,
W r tan(lambda - phi) = 0.00436462 N m: at w = w0 W r tan(lambda - phi) / T_s, falling at
p w / (2 pi) = 0.00111144 m/s. Its speed closes at b (1 + mu tan(lambda)) / M'' = 473.194 /s,
with M'' = M - mu cot(lambda) (m - I / r^2), the thread's share of the acceleration now the
other way, so from 3 s on the fall is steady.

## The lid

The lid rests where its spring's moment holds its weight's:
k (theta_rest - theta) = m_l g d cos(theta). Solved for theta (Newton's method, from the
spring's rest), theta = 0.982114 rad (56.27 degrees), where the spring's moment
k (theta - theta_rest) = -0.0435773 N m; it was laid flat (q = 0) at k (0 - theta_rest) =
-0.24 N m, so the lid rises from the scene's pose and settles under its damper. It does not
swing: its damper holds it just past critical (the ratio c / (2 sqrt(K I_l)) a hair over 1, K
the spring's k less the slope of its weight's moment at theta, I_l = 0.00074 kg m^2 its inertia
about the hinge), so it creeps in at the slower root a - sqrt(a^2 - K / I_l), a = c / (2 I_l),
and by 4 s it is below the claim's tolerance by many orders.
