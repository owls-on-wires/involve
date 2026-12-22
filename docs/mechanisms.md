# What Involve models

The mechanisms a maker prints, each written down as a test with the
answer it must give, and whether Involve runs it today. Each mechanism
is a ladder case: a small scene with a known answer derived from the
scene's own numbers, which Involve's test suite holds the run to. A
mechanism Involve cannot run yet is written in the fields its missing
capability would add; Involve refuses that scene by naming the field,
and the row says which capability it waits for. A row turns to "runs"
in the release that adds its capability.

The cases that run ship with each release in the release folder's
`examples/`, as `examples/cases/<case>.iscene`; `involve run` gives its run in seconds
(`examples.md` gives the flags each case runs with), and `involve view`
opens it. A case that waits is not shipped.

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
it), the belt, a joint of more than one axis (a ball, a cylindrical
joint, a universal or a part that is simply free, each run since
1.19.0), a force law (a magnet, an air damper and a bumper, each run
since 1.20.0), and a strike on a driven follower (a ratchet wheel
reaching a tooth's face while the pawl or pallet its drive is still
lowering is above the foot: the face must stop the wheel where it meets
the follower; a fault found in 1.20.0, written down as a mechanism that
waited until the fix held it, run since 1.21.0). Four more are fixes
of 1.21.1's, each a fault found in 1.21.0 and written down the same
way: a belt slipping on a turning pulley (the belt's own motion, not
the pulley's, moving it along its spans, so a belt held still keeps its
grip; run since 1.21.1), friction on a given coordinate (a joint turned
by an angle table or a velocity drive: its friction in the drive's
torque, in the joint's row and in the energy; run since 1.21.1), a
lossy mesh's catch (a gear taking up its backlash: the mesh's loss its
slip's work, not the catch's energy; run since 1.21.1) and a drag
inside a pin loop (friction at a pivot of a linkage closed by a pin,
the friction at the rate the linkage moves it; run since 1.21.1).
One is a fix of 1.23.1's, a fault a maker found in 1.23.0: a contact's
push in a joint's friction (a presser foot pressing a block across its
slide, or a ram's load on a lead screw's tip, in the bound of the
slide's or the thread's friction, as a bumper's push is; run since
1.23.1). Two are 1.24.0's, configurations with no rigid answer the step
can find, which stopped with "the step does not converge" (GitHub #21
and #19): a body held by the friction of two faces of a moving part and
a ratchet's wheel driven into a holding face past the jam angle.
Their cases run since 1.24.0 through the regularized step, whose friction
creeps by at most a stated bound (`model.md`, "The step"). The jam's
case holds on its scene, and each of its variants holds at the load and
friction it names, and the variants say nothing of a load or friction
they do not name (`model.md`, "Where the step cannot settle them
yet"). Two more are 1.24.0's, stops that had a rigid answer the step
asked of each row to a tolerance its own coordinates do not set (GitHub
#17 and #25): two gears at their bands' edges beside a heavy slide that
no gear touches, and an escapement's law held at gap 0 while a pin laid
open a fraction of a micrometre closes. Their cases run since 1.24.0,
each row's tolerance read in its own units (`model.md`, "The step"),
with no step halved. Three more are 1.24.0's, stops where a friction
held a rate the mechanism already fixed, so its stuck row repeated
another (GitHub #20, #15 and #22): a part pressed on a face with a drag
behind a gear, a blade's latch on a lever held on its stop, and a
linkage started from its dead point with a contact's friction on it
(which the regularized step first took). Their cases run rigid since
1.24.0, such a friction taking the slip at the rate the mechanism sets,
nothing at rest (`model.md`, "A row whose rate the other rows fix").
Two more are 1.24.0's, stops where contacts on one pair of parts held
one plane more ways than it has directions (GitHub #23 and #29): a box
on four coplanar pads riding a tray an angle table tilts, and a can
rolled from a shelf onto a plate laid flush with it. Their cases run
rigid since 1.24.0, such contacts one patch with one normal row and one
friction pair at the load's centre (`model.md`, "Coplanar contacts, one
patch"). Three cases beside them hold the patch's friction to each pad's
own: a box twisted on its four pads, held and then spun, a box on pads
of two frictions riding a tilting tray, and the same box with one pad's
face turned from the others'. One more is 1.24.0's, a stop where a part
pressed on a face was carried past the face's border (GitHub #18): a pin
riding up a ramp to its top. Its case runs since 1.24.0, the step split
where the pin's point reaches the border and the pin let go there
(`model.md`, "The gap and its normal"). One was a fault a maker found in
1.25.0 that 1.23.1 did not have (GitHub #33): a law closed under a
steady load (a wringer's top roller carried by its gear's law once the
two meet, its yoke pressed down by a bumper under a screw: the law stays
closed while the press holds it). Its case runs since 1.27.0, to the
exhibit's end: the top roller's stuck tangent on the cloth is kept
before the bottom's, so the gear carries the top roller's share
(`model.md`, "A law closed under a steady load"). Another was a fault of the same kind
(GitHub #32): a pawl re-catching a tooth (a seat recliner's pawl, lifted
by its release lever, riding the ratchet's tooth face and catching it
again: the law closes again where the face meets the pawl). Its case runs
since 1.27.0, at its step and at half of it. A law with friction is
scaled by the heavier of its two coordinates' masses, and a catch on a
face past the jam sticks where the slip would turn the law's push around
(`model.md`, "A catch past the jam"). One waits for a fix (GitHub #10,
found in 1.21.0): a lossy mesh under a drag at a reversal (a
self-locking worm turning a table that carries a weight and a bearing's
drag, the motor starting against the load the worm holds). The fix was
tried in 1.27.0 and not kept, and `model.md`'s "A self-locking mesh
driven past its hold" says what the run does and where it stops, with
the drag or without it. One more was a fault found in 1.21.0 (GitHub #29):
a handover between faces of bodies that move apart (a can rolled from a
shelf onto a vending machine's trap door, its plate laid flush with the
shelf and its hinge under the plate). Its case runs since 1.27.0: the
shelf carries the can until its band passes the shelf's border, and the
door from there (`model.md`, "A handover between faces").

A mechanism may wait for more than one capability, and its row then
names each, joined by "and". None does today: the snap-fit, which once
waited for the torsion spring and contact between patches, runs, its
printed beam a joint spring and its hook a contact.

A mechanism may also run today and still wait, when what its row asks
is an output Involve does not write yet. None does today: the two-link
arm ran, its cords holding it level, while it waited for the force each
hinge carries, which every run with a chain or a pin writes since 1.17.0
(`reaction_force` in `docs/outputs.md`).

A mechanism may also run today, and give the wrong answer: its row
waits for the fix, and the test suite holds that the run misses by the
number the row's case names, so the row turns to "runs" only with the
fix. The escapement whose pallet is still coming down when the wheel
strikes waited so, its wheel ending a half turn round where a quarter
turn is the answer, its pallet passed through, until 1.21.0's step held
the strike. So did three of 1.21.1's, each from an issue found in
1.21.0: the hinge turned against its drag, whose drive's torque left
the drag out; the gear taking up its backlash, whose mesh booked the
catch's energy where its slip's work is the answer; and the belt held
still while its motor's pulley slips under it, whose grip decayed where
it should hold. Each runs since 1.21.1's fix. So did a fourth that
waited without missing a number: the four-bar with friction at its
rocker, whose first step was singular and which stopped at the
rocker's first reversal, runs since 1.21.1. None waits so today: the
wringer's gear did, its law opening and closing hundreds of times where
it should close once and stay closed, until 1.27.0. A mechanism may also stop where it should run: its
row waits for the fix, and the test suite holds that the run stops on
the row its case names. The recliner's pawl waited so, its run stopping
on the ratchet's law row, until 1.27.0. The worm turntable waits so, its
run stopping on the worm's mesh loss row as the motor starts. Each case's own
numbers, the answer and what the run gives, are in its test.

## Where each capability is in the scene

Each capability that adds to what a scene can say is a list of its own
at the scene's top level, or a body's joint, in the format 2.0
(`scene-format.md`): no element lives under another's section, and none
needs a cord beside it. The capabilities after the force law are fixes
of how a mechanism runs and add no field.

| Capability | In the scene |
|---|---|
| the coupling | `couplings`, one entry a mesh between two joints, drawn as its `couplings[].kind`: `"gear"`, `"rack"`, `"worm"`, `"bevel"` or `"belt"` |
| the closed loop | `pins`, a pin joining two bodies, and `slots`, a pin riding a slot |
| the screw joint | a body whose `bodies[].kind` is `"screw"`, its lead its `bodies[].pitch` |
| the torsion spring | a joint spring: an entry of `springs` that names its body in `springs[].joint` |
| contact between patches | `contacts`, each between two patches of the bodies' `bodies[].guides` |
| a law between two coordinates | `laws`, each a table, its `laws[].profile` |
| joint reactions | no field: a run writes the force each joint carries, `reaction_force` (`outputs.md`) |
| the belt | a closed cord: an entry of `cords` whose `cords[].closed` is true, its nodes of `cords[].nodes[].type` `"wrap"` |
| a joint of more than one axis | a body whose `bodies[].kind` is `"ball"`, `"cylindrical"` or `"universal"`, or `"free"` |
| a force law | `forces`, each of `forces[].kind` `"magnet"`, `"damper"` or `"bumper"` |

## The catalogue

A row may link the section of `model.md` that states its law and names
its proofs, the ladder case among them: the magnet's, the damper's and
the bumper's rows link "Force laws", whose proofs end in the docs
example `examples/22-lid/`, a lid held shut by a magnet and closing
against a damper onto a pad.

| Mechanism | Capability | Case | State |
|---|---|---|---|
| a drawer that pops open on a spring, slides with friction and stops at its end | none | `drawer_slide` | runs |
| a motor winch that lifts a weight until it stalls at the top | none | `winch_stall` | runs |
| a lid on a hinge, held open by a counterweight on a cord through an eye | none | `counterweight_lid` | runs |
| a weight on a ramp held by a string | none | `static_incline` | runs |
| a block and tackle | none | `tackle`, `friction_tackle` | runs |
| a cord round a post that slips, or holds (a bollard, a capstan) | none | `capstan_slip`, `capstan_short_span`, `post_wrap`, `loaded_wrap` | runs |
| a lever held by a cord, lifting a weight | none | `hinge_lever` | runs |
| a spring-loaded plunger dropping onto its stop | none | `spring_stop` | runs |
| a spring dragging a part across a rough slide | none | `spring_slip` | runs |
| a twisted-string actuator | none | `twist_statics`, `twist_stroke`, `twist_actuator`, `twist_swing` | runs |
| a fabric sleeve twisted over its core | none | `sleeve_friction`, `sleeve_bunch`, `sleeve_strings` | runs |
| a two-stage telescoping hoist on one cord | none | `chain_catch`, `friction_handover`, `handover_corner` | runs |
| a pendulum slowed by its hinge's friction | none | `pendulum_drag` | runs |
| a hinge turned at a steady rate against its joint's drag: the torque its drive gives, the drag's | none | `drive_drag` | runs |
| a pad slid at a steady rate by its drive past a block pressed on it: the force its drive gives, the block's friction against the slide, and its work | none | `contact_driven_slip` | runs |
| a gripper's jaw striking a loose block and carrying it along with no load on the touch: one close and one open, none on the step's noise | none | `contact_touch_no_load` | runs |
| a gimbal | none | `gimbal_angles` | runs |
| a two-gear hoist | none | `coupling_hoist` | runs |
| a rack and pinion | none | `coupling_rack` | runs |
| a worm drive that will not back-drive | none | `coupling_worm` | runs |
| gears reversing through their backlash | none | `coupling_backlash` | runs |
| a self-locking worm turntable whose table carries a weight and a drag, its motor started against the load the worm holds | a lossy mesh under a drag at a reversal | `coupling_lossy_drag_reversal` | waits for a lossy mesh under a drag at a reversal |
| two gears on a swinging arm | none | `coupling_arm` | runs |
| a load that runs its gear backwards, slowed by the mesh's loss | none | `coupling_backdrive` | runs |
| a train of three gears: its speed and its torque | none | `coupling_train` | runs |
| two gears seated at their bands' edges beside a slide that no gear touches, one carried across its band by its own weight's moment | none | `coupling_idle_band` | runs |
| a lossy gear taking up its backlash to turn a heavy sash: the loss its mesh books, its slip's work after the teeth meet | none | `coupling_catch_loss` | runs |
| a four-bar linkage: a crank turning a rocker through a coupler | none | `fourbar` | runs |
| a four-bar with friction at its rocker's pivot, its crank on a steady drive | none | `fourbar_drag` | runs |
| a crank and slider (a piston) | none | `crank_slider` | runs |
| a parallelogram linkage whose top stays level | none | `parallelogram` | runs |
| a scissor lift raised by an actuator at its foot | none | `scissor_lift` | runs |
| a toggle clamp, its force growing as the links straighten | none | `toggle_clamp` | runs |
| a lead screw lifting a load, and the torque it takes | none | `screw_lift` | runs |
| a lead screw that holds its load with no torque, or slips, by its lead against its thread's friction | none | `screw_lock` | runs |
| a block on a rough slide pressed by a presser foot: it holds a pull under its friction with the foot's push, and slides past it | none | `slide_pressed` | runs |
| a disc held in a cup by the friction of both its faces while the cup's arm turns: the faces' friction, which the rigid step cannot settle, taken by the regularized step | none | `soft_cup` | runs |
| a ratchet's wheel driven into its pawl's holding face past the jam angle: the jam, which the rigid step cannot settle, taken by the regularized step, the wheel stopped at the face's top | none | `soft_jam` | runs |
| a lead screw loaded through a contact at its tip: it holds the load by its thread's friction, or back-drives, by its lead | none | `thread_pushed` | runs |
| a lead screw raising a heavy ram through a contact at its tip, the ram's push steady at its load and the thread's friction the square thread's | none | `screw_contact_heavy` | runs |
| a lid on a torsion spring, resting where the spring holds its weight | none | `torsion_lid` | runs |
| a living hinge: a printed flap bending on its thin web | none | `living_hinge` | runs |
| a lid released on its torsion spring, swinging to rest under its damper | none | `torsion_swing` | runs |
| a bob swinging on a spring at its hinge with no cord in the scene, at the spring's period | none | `cordless_spring_pendulum` | runs |
| an arm turned by its drive with nothing attached: no cord, no spring, no other element | none | `cordless_driven_arm` | runs |
| a lever's round tip pressing on a block, its friction holding the block against a pull | none | `contact_lever_hold` | runs |
| a dog clutch's catch: a light gear's dog, turned tens of radians by its motor, catches a heavy output held by its drag on the same axis and stalls on it, the dog's force the motor's stall torque over the lug's radius | none | `contact_dog_catch` | runs |
| a lever's round tip pressing on a block that slides under it, its friction dragging the block | none | `contact_lever_drag` | runs |
| a pin in a slot with play: the travel lost when the drive reverses | none | `contact_pin_slot` | runs |
| a shaft in its bearing: the torque to start it turning against the bearing's friction | none | `contact_journal` | runs |
| a latch hook catching a bar: it holds the bar's pull with no effort, and takes a torque to open | none | `contact_latch` | runs |
| a part pressed on a face with a drag behind a gear: the face holds it alone, the drag nothing, and the drag slips against the gear's turn while the face carries the part back | none | `contact_drag_held` | runs |
| a blade pressed by its spring on a lever's shelf, the lever held on its stop: the spring's push held by the stop and the shelf, the shelf's friction nothing | none | `contact_latch_trip` | runs |
| a sear holding a hammer's hook against its mainspring, run at a fine step: the hook's friction nothing and its push the same at every frame | none | `determined_rest_fine_step` | runs |
| a two-pad gripper holding a part against a growing pull, one pad at its friction bound and the other stuck with the rest: the first pad holds the pull alone up to its bound and the second takes the rest, with no singular step | none | `determined_pair_at_bound` | runs |
| a crank-rocker started from its dead point with a pad's friction on its rocker's arm: the pad nothing at the dead point and slipping at its bound as the rocker breaks away | none | `dead_point_rub` | runs |
| a wheel braked to rest with a drag on each part it turns (a bicycle's wheel, its bike and its odometer), then held against a hill: each drag slipping at its bound while it rolls, and at rest the brake's friction carrying the hill alone, each drag nothing | none | `coupling_brake_rest` | runs |
| a box on four coplanar pads riding a tray an angle table tilts: each pad's share of the load and of the friction at the load's centre, level and held tilted | none | `contact_coplanar_four` | runs |
| a can rolled from a shelf onto a plate laid flush with it: the shelf's load handed to the plate, shared half and half where the two overlap | none | `contact_coplanar_handover` | runs |
| a can rolled from a shelf onto a trap door laid flush with it and hinged under it: the shelf carrying the can until its band passes the shelf's border, the door from there | none | `contact_handover_hinged` | runs |
| a box on four pads twisted by a couple: held by the pads' friction under a small one, each pad's share of the twist, and spun by a larger, each pad sliding at its friction's full share | none | `contact_coplanar_twist` | runs |
| a box on four pads of two frictions riding a tray an angle table tilts: no pad carrying more friction than its own, the box held where the pads' frictions together hold it | none | `contact_coplanar_mixed_mu` | runs |
| the same box with one pad's face turned 45 degrees from the others': no pad carrying more friction than its own along its own face's directions | none | `contact_coplanar_frames` | runs |
| a pin pressed by its spring riding up a ramp to its top: the ramp's push while it climbs, and let go where its point passes the ramp's border, falling to its spring's rest | none | `contact_border_drop` | runs |
| a detent: a spring-loaded nose in a V notch, and the push that clicks it out | none | `contact_detent` | runs |
| a snap-fit: a printed hook flexing over a lip, the force to push it in and to pull it out | none | `contact_snap` | runs |
| a cam and follower: the lift its profile gives the follower as the cam turns | none | `cam_lift` | runs |
| the speed at which the follower jumps off its cam, against its return spring | none | `cam_liftoff` | runs |
| a ratchet and pawl holding a load from running back | none | `ratchet_hold` | runs |
| the pawl's clicks as the ratchet wheel turns forward, one a tooth | none | `ratchet_clicks` | runs |
| the same clicks counted with a tenth of the frames written: each found at the step, so none is missed between frames | none | `ratchet_clicks_tenth` | runs |
| the same clicks with friction at the pawl's tip: the pawl slides up each back against it, drops off the face and lands, one click a tooth | none | `ratchet_clicks_mu` | runs |
| an escapement-like catch: a pallet lifted off an escape wheel's tooth and let down again, letting the wound wheel go one tooth a lift | none | `escapement_catch` | runs |
| the same escapement with its pallet let down slowly: the wheel strikes the next tooth's face while the pallet is still coming down, and stops there, one tooth a lift | none | `escapement_strike` | runs |
| the same escapement run at a step finer than its face's line resolves the wheel's angle: carried into each tooth's foot as the pallet comes down, it holds there and the run goes to its end | none | `law_fine_step` | runs |
| an escapement's wheel held on its type bar's law at gap 0 while a pin of the bar's linkage, laid open a fraction of a micrometre, closes in the first step | none | `law_pin_lay` | runs |
| a seat recliner's pawl lifted by its release lever off the ratchet's tooth, riding the tooth's face and catching it again, the run going to its end | none | `law_pawl_recatch` | runs |
| a wringer's top roller carried by its gear's law once it meets the bottom roller, its yoke pressed down by a bumper under a screw: the law closes once and stays closed to the run's end | none | `law_gear_steady` | runs |
| a lock's plug held still by its bow spring against a pin's shoulder, the pin pressed on its cut by its spring with its law's friction stuck: the hold runs rigid to its end, no step regularized, the pin's law never open | none | `law_seated_drift` | runs |
| the same lock held still at half its step, where the step resolves less than the held gap's band: the pin pressed on its cut is never read open | none | `law_open_reach_halved` | runs |
| a wedge pushed under a pressed follower: the push it takes to lift the follower against the incline's friction, and to hold it as it comes back down | none | `law_wedge` | runs |
| the same wedge without friction: the push it takes, the same forward and back | none | `law_wedge_smooth` | runs |
| a wedge left to itself under a pressed follower: under the friction angle it holds, over it the follower drives it back | none | `law_wedge_lock` | runs |
| a belt over two pulleys: how much slower the large one turns | none | `belt_ratio` | runs |
| the torque at which a belt slips on its pulley | none | `belt_slip` | runs |
| a belt whose slack side a loaded idler holds: the torque at which it slips, set by the idler's pull | none | `belt_tensioner` | runs |
| a belt held still by a pulley fixed to the frame while a motor's pulley slips under it: the grip it keeps | none | `belt_hold_slip` | runs |
| a two-link arm held level: the force each of its hinges carries | none | `chain_reactions` | runs |
| a hinge whose friction grows with the load on its pin: the torque it takes to start it turning | none | `pin_friction` | runs |
| a pendulum hung on a pin of a fixed mount, slowed by the friction on its pin: how much its swing shrinks each period | none | `chain_pendulum` | runs |
| a lever on a pin held on a stay and a carriage on a slide: the force each joint carries to the ground, and the weights they carry together | none | `world_reactions` | runs |
| a conical pendulum: a weight on a ball joint swung round, and the cone it rides | none | `conical_pendulum` | runs |
| a loose part dropped on a cord: how far the cord stretches and how hard it pulls when it catches the part | none | `free_drop` | runs |
| a gimbal on one universal joint, turned by two angle tables: the platform's tilt is the two turns composed | none | `gimbal` | runs |
| a part dropped on a cord tied at its centre of mass, off its origin and turned: the catch, and the part not spinning | none | `dropped_part` | runs |
| a shaft that turns and slides in an inclined bearing, spun by an angle table on its turn and hung on a string: where it settles along the bearing, whatever its turn | none | `spun_shaft` | runs |
| a magnetic catch: the pull it takes to open the door it holds ([its proof](model.md#force-laws)) | none | `magnet_latch` | runs |
| a part falling against an air damper: the speed it settles at ([its proof](model.md#force-laws)) | none | `damper_terminal` | runs |
| a lid dropped onto a rubber bumper: where it settles, without a bounce ([its proof](model.md#force-laws)) | none | `bumper_settle` | runs |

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

## What the catalogue leaves out

Contact in the catalogue is between surfaces the scene declares: a
point, a pin, a round tip or a nose's rounded rim against a flat face,
or a pin in its bore, each a named patch of its part, the way a cord
meets the guides it is routed over. A mechanism
whose parts meet wherever their printed shapes happen to touch needs
collision between the meshes themselves, and the catalogue does not
write one as a case: a print-in-place chain or hinge whose links knock
together, parts tumbling in a tray, gear teeth meshing as printed rather
than through a ratio. That finding is recorded here, not built; the
catalogue's contact cases name their patches instead.
