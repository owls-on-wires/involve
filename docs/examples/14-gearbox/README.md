# 14-gearbox: a motor through a two-stage reduction to a drum lifting a load

`scene.json` is a small DC motor driving a drum through two spur stages, the drum lifting a load
on a vertical slide (`building-scenes.md`, "A gearbox, whole"). This page derives each number
its `claims.json` holds from the scene's own numbers, and says why the run's last frame is the
steady state to the tolerances the claims give.

## The scene's numbers

- The motor: `stall_torque` T_s = 0.02 N m, `noload_speed` w_0 = 1000 rad/s, its line
  T = T_s (1 - w / w_0) at full duty.
- Each stage: a pinion of `pitch_radius_a` 0.005 m on a gear of `pitch_radius_b` 0.02 m, meshing
  outside, so its ratio is -(0.005 / 0.02) = -0.25: the gear turns a quarter of the pinion's
  turn, the other way. The two stages make the reduction G = 1 / (0.25 x 0.25) = 16, motor turns
  to drum turns, the two reversals cancelling, so the drum turns the motor's way.
- Each stage's `efficiency` eta = 0.9, so the train's, driving forward, is eta_1 eta_2 = 0.81.
- The rope: a coupling from the drum to the load's slide at the drum's radius r_d = 0.01 m, an
  ideal mesh (efficiency 1): the load rises r_d a radian of the drum.
- The load: m = 1 kg under g = 9.81 m/s^2.

## Why the rope is a coupling, and the stay

A rope that does not stretch, wound on a drum of radius r_d, lifts its load r_d a radian, which
is what a rack on a pinion of that pitch radius does. A cord on a `drum` node would wind it with
its stretch, and a stiff cord rings at a frequency the step would carry into every reading; the
ladder's coupling cases hang their loads the same way (`coupling_hoist`, `coupling_train`). The
slack `stay` between the two fixed bodies carried nothing: a scene needed a cord before 2.0.0,
and `involve migrate` dropped this one's, with the bodies only it named (`building-scenes.md`,
"What every scene needs").

## The operating point

Driving forward, every mesh passes power from the motor to the load, and each stage's loss row
slips at its bound (`model.md`, "Couplings"), so every torque along the train is determinate.
At a steady speed nothing accelerates, and from the load back to the motor:

1. **The output torque.** The rope holds the load's weight, m g = 9.81 N, so the second stage
   turns the drum with m g r_d = 1 x 9.81 x 0.01 = 0.0981 N m. That is the second coupling's
   `coupling_force`, the torque it puts on its `body_b`, the drum.
2. **The motor's torque.** Each stage asks of its pinion the torque it passes times its ratio's
   size over its efficiency, so the motor gives T_m = m g r_d / (G eta_1 eta_2) =
   0.0981 / (16 x 0.81) = 0.00756944 N m (0.007569444... to the double's digits).
3. **The speed.** The motor runs where its line meets T_m: w_m = w_0 (1 - T_m / T_s) =
   1000 x (1 - 0.00756944 / 0.02) = 621.5278 rad/s. The drum turns w_m / G = 38.84549 rad/s and
   the load rises at v = r_d w_m / G = 0.01 x 621.5278 / 16 = 0.3884549 m/s.
4. **The loss.** The load receives m g v = 3.810742 W and the motor gives T_m w_m = 4.704620 W;
   the meshes take the difference, (1 / (eta_1 eta_2) - 1) m g v = 0.893878 W. Stage by stage
   the same: the second stage takes (1 / eta_2 - 1) of the power it passes, m g v, and the first
   (1 / eta_1 - 1) of what it passes, m g v / eta_2. The run books it in the energy record's
   `slide`, so the claim reads `slide`'s growth over the last tenth of a second, divided by it.
5. **The efficiency.** m g v / (T_m w_m) = eta_1 eta_2 = 0.81.

## Why the last frame is the steady state

The motor starts from rest. Its line is a torque that falls with speed, at a slope k = T_s / w_0
= 2e-05 N m s, and the train's inertia carried to the motor's shaft, with each stage's loss
dividing what lies beyond it while the motor accelerates the load, is

I = I_m + rho_1^2 (I_l + rho_2^2 (I_d + m r_d^2) / eta_2) / eta_1 = 1.037191e-06 kg m^2,

with I_m 2e-07, I_l 4e-06 and I_d 1.6e-05 kg m^2 the motor's, the layshaft's and the drum's
`inertia` about their axes. So the speed comes up to w_m as 1 - e^(-t / tau), tau = I / k =
0.05186 s. The step (`tendons.settings.step` left at its default, 0.0001 s) is backward Euler's,
whose own decay over N steps is (1 + h / tau)^-N: at 1 s, 10000 steps, what is left of the
start's distance from the operating point is a share of 4.3e-09 of it (2.7e-06 rad/s of the
motor's speed), and at 0.9 s, where the loss's window opens, 3.0e-08. Each claim's tolerance is
at least ten times what that share leaves of its number and above the rounding of the number as
it is written: the load's speed 0.3884549 m/s is off by 1.7e-09 m/s and rounded by 3.9e-08,
under its 1e-07.

## The held variant: a self-locking stage

With a motor of 0.001 N m stall torque and the second stage at an efficiency of 0.45:

- Driven back from the drum, a stage of efficiency eta passes 2 - 1 / eta of the power
  (`model.md`, "Couplings"). Both stages at 0.9 would bring 0.0981 x 0.888889^2 / 16 =
  0.00484444 N m back to the motor, more than its 0.001 N m stall: the load would run the
  motor backwards.
- At 0.45, 2 - 1 / 0.45 is below zero. The second stage's loss row sticks and holds the drum
  under any load, and the motor's 0.001 N m cannot lift it (lifting would need
  0.0981 / (16 x 0.9 x 0.45) = 0.0151389 N m). The load hangs where it was laid.

A held train of two lossy stages is statically indeterminate: any split of the holding between
the two stages within their bounds is admissible, and the step takes one (`model.md`,
"Couplings"). So the variant claims only the load's speed and place, totals, never a stage's
own `coupling_force`.
