# What Involve models

The mechanisms a maker prints, each written down as a test with the
answer it must give, and whether Involve runs it today. Each mechanism
is a ladder case: a small scene with a known answer derived from the
scene's own numbers, which Involve's test suite holds the run to. A
mechanism Involve cannot run yet is written in the fields its missing
capability would add; Involve refuses that scene by naming the field,
and the row says which capability it waits for. A row turns to "runs"
in the release that adds its capability.

The cases that run ship with each release in the examples asset, as
`examples/ladders/<case>.iscene` beside its run, `<case>.isim`; open one
with `involve view`. A case that waits has no run to ship.

The table and the test suite cannot disagree: a test reads the suite's
list of waiting cases and the cases themselves and fails when a row's
state, its capability or its case differs from them, when a case is
missing from this page, or when the page names a case that does not
exist.

## The capabilities

A capability is one of: none (Involve runs it today), the coupling (one
joint driving another through gears, a rack or a worm), the closed loop
(linkages whose bodies close a loop), the screw joint, the torsion
spring, contact between patches (declared surfaces pressing, sliding
and catching), a law between two coordinates (a cam's profile, a
ratchet), joint reactions (the force a joint carries, and friction from
it), the belt, a joint of more than one axis, and a force law (a magnet,
an air damper).

## The catalogue

| Mechanism | Capability | Case | State |
|---|---|---|---|
| a drawer that pops open on a spring, slides with friction and stops at its end | none | `drawer_slide` | runs |
| a motor winch that lifts a weight until it stalls at the top | none | `winch_stall` | runs |
| a lid on a hinge, held open by a counterweight on a cord through an eye | none | `counterweight_lid` | runs |
| a weight on a ramp held by a string | none | `static_incline` | runs |
| a block and tackle | none | `tackle`, `friction_tackle` | runs |
| a cord round a post that slips, or holds (a bollard, a capstan) | none | `capstan_slip`, `post_wrap`, `loaded_wrap` | runs |
| a lever held by a cord, lifting a weight | none | `hinge_lever` | runs |
| a spring-loaded plunger dropping onto its stop | none | `spring_stop` | runs |
| a spring dragging a part across a rough slide | none | `spring_slip` | runs |
| a twisted-string actuator | none | `twist_statics`, `twist_stroke`, `twist_actuator`, `twist_swing` | runs |
| a fabric sleeve twisted over its core | none | `sleeve_friction`, `sleeve_bunch`, `sleeve_strings` | runs |
| a two-stage telescoping hoist on one cord | none | `chain_catch`, `friction_handover`, `handover_corner` | runs |
| a pendulum slowed by its hinge's friction | none | `pendulum_drag` | runs |
| a gimbal | none | `gimbal_angles` | runs |
| a two-gear hoist | the coupling | `gear_hoist` | waits for the coupling |
| a rack and pinion | the coupling | `rack_pinion` | waits for the coupling |
| a worm drive that will not back-drive | the coupling | `worm_hold` | waits for the coupling |
| gears reversing through their backlash | the coupling | `backlash_reversal` | waits for the coupling |
| a four-bar linkage: a crank turning a rocker through a coupler | the closed loop | `fourbar` | waits for the closed loop |
| a crank and slider (a piston) | the closed loop | `crank_slider` | waits for the closed loop |
| a parallelogram linkage whose top stays level | the closed loop | `parallelogram` | waits for the closed loop |
| a scissor lift raised by an actuator at its foot | the closed loop | `scissor_lift` | waits for the closed loop |
| a toggle clamp, its force growing as the links straighten | the closed loop | `toggle_clamp` | waits for the closed loop |
| a lead screw lifting a load, and the torque it takes | the screw joint | `lead_screw_lift` | waits for the screw joint |
| a lead screw that holds its load with no torque, or slips, by its lead against its thread's friction | the screw joint | `lead_screw_selflock` | waits for the screw joint |
| a lid on a torsion spring, resting where the spring holds its weight | the torsion spring | `torsion_lid` | waits for the torsion spring |
| a living hinge: a printed flap bending on its thin web | the torsion spring | `living_hinge` | waits for the torsion spring |

## The ladder's other cases

The cases that hold a part of the model rather than a mechanism of
their own.

| Case | What it holds | State |
|---|---|---|
| `damped_hang` | a weight on a slide hung on a damped cord, ringing: its decay and its period | runs |
| `damped_catch` | a weight on a rough ramp caught by a damped cord over a rough eye: each friction's work booked | runs |
| `spring_preload` | a weight hung on a damped spring laid off its rest: where it settles | runs |
| `spring_ring` | a weight on a damped spring from a wall, released stretched: its ringing and decay | runs |
| `spring_cord` | a cord and a damped spring in series, a weight ringing on both | runs |
