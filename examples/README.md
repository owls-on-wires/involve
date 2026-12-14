# Examples

Eight small scenes, each one file (`.iscene`: the scene and its meshes),
and beside each its run (`.isim`: the scene and what the run wrote), so
the folder holds scenes and simulations. A run opens in the viewer without
running anything:

```
involve view examples/NAME.isim
```

Run a scene yourself from inside this folder:

```
cd examples
involve run NAME.iscene --force
```

It writes `NAME.isim` beside the scene, replacing the shipped run with the
same run: the same bytes but for its timing (summary.md's wall time and
route-check CPU) and, from another version of Involve, the version it
names. Without `--force` the run is refused, exit 74, since the file is
there; `--out DIR` writes elsewhere. A run records the scene's path as it
was given, so `involve run examples/NAME.iscene --force` from the folder
above writes the same frames and events but names the scene
`examples/NAME.iscene` (in summary.md and the npz metas) where the shipped
run names `NAME.iscene`.

The runs are Involve's own output, written by one command,
`tools/run_examples.sh` in Involve's repository (it runs `involve run
NAME.iscene` in this folder for each scene), never by hand. A test there
fails when a run is not what the binary writes from its scene, ignoring
only the fields that name the writing binary or time the run:
`involve.json`'s `"involve"`, summary.md's wall time and route-check CPU,
trajectory.npz's meta `"involve"`; so a run moves only in a named change
by that command.

| File | Size | What it is | What a run shows |
|---|---|---|---|
| `capstan.iscene` | 1.2 KB | a cord over a fixed round post (r 10 mm, mu 0.3, 180 deg) between two masses on slides, 0.26 kg and 0.1 kg: the heavier is 1.01 x e^(mu theta) times the lighter, just past what friction holds | the heavier side sinks and the cord slips round the post, its tension 2.54 N on one side and about 1 N on the other: 51 frames, no events |
| `hang.iscene` | 1.0 KB | a 0.2 kg mass on a slide, hanging on a cord from a fixed point | the cord stretching to carry it: 61 frames, no events |
| `drum.iscene` | 47.8 KB | a drum paying a cord out along a helix of pitch 1.2 mm | the cord leaving the drum along its pitch: 91 frames, no events |
| `stop.iscene` | 1.6 KB | a slide falling onto a stop (two face guides, two small meshes) | the slide comes to rest on the stop: 41 frames, no events; `involve check` passes its start checks, and the design check warns of one implausible density |
| `faults.iscene` | 2.2 KB | a scene built to make every monitor fire | 41 frames, 6 events (a joint past its stop, a cord through a wall, a cord over its strength twice, a fold, an unwrap), listed in `summary.md` and in the viewer, on its track and in the View's Events; "Frame" under the view (or F) brings the chosen one into view, since each is a speck at the home view |
| `twisted-string.iscene` | 0.7 KB | a twisted-string actuator: a small motor twisting a pair of strings that hold a 1 kg load on a slide below it, each string a cord with a `twist` (`docs/examples/11-twisted-string/`) | the motor spins up, the pair twists and shortens and lifts the load, and the motor slows and stalls where its torque holds the load: 401 frames, no events; the numbers, derived, are `docs/building-scenes.md`'s "A twisted string, whole" |
| `sheath.iscene` | 0.7 KB | a fabric sleeve's stroke: a ring untwisting the sleeve laid 10.8 turns while the tip it covers runs out, both by their tables (`docs/examples/12-sheath/`) | the sleeve's helix falls under its rest length mid-stroke, so it goes slack there and is drawn with folds at the ring, then comes taut and pulls as it stretches: 101 frames, 1 event (`twist_slack`); the window, derived, is `docs/building-scenes.md`'s "A twisted sleeve, whole" |
| `shapes.iscene` | 0.8 KB | a car and a counterweight on one cord over a fixed sheave under a beam, every body drawn from its `shape` (a box or a cylinder in its colour) and none from a mesh file (`docs/examples/23-shapes/`) | the car drops and the counterweight rises as Atwood's machine has them, each part drawn as its shape and carried by its body: 31 frames, no events; the numbers, derived, are `docs/building-scenes.md`'s "A mechanism from shapes alone" |

`involve unpack examples/NAME.iscene -o DIR` gives the scene as a
`scene.json` (with `involve.json`, the container's own manifest) and, for
a scene that has them (`stop`, `faults`), its meshes under `meshes/`: the
starting point for a scene of your own;
`docs/scene-format.md` is the format. `involve pack DIR -o NAME.iscene
--name NAME` makes the one file again; an example unpacked and packed
unchanged is the same bytes as the one shipped:

```
involve unpack examples/faults.iscene -o faults
involve pack faults -o faults.iscene --name faults
```

## The ladder cases

`ladders/` holds Involve's ladder cases, each as a scene, `CASE.iscene`,
with its run beside it, `CASE.isim`. A ladder case is a mechanism small
enough to solve by hand: in Involve's repository each is a folder
`tests/ladders/CASE/` holding its `scene.json` and the `involve run` flags
it runs with, and a test there (the ladder harness) runs it
and holds what the run gives to the answer derived from the scene's own
numbers. That is how a new capability enters Involve: its cases with known
answers first, failing, then the solver that makes them pass
(`CONTRIBUTING.md`, "Adding a capability"). A case that waits for a
capability Involve does not have yet has no run, so it ships no example
here; `docs/mechanisms.md` lists it and what it waits for.

```
involve view examples/ladders/CASE.isim
```

The scenes are the cases' own, packed by `involve pack` (pack lays
`scene.json` out its way; the fields and numbers are the case's), and the
runs are `involve run CASE.iscene` with the case's flags, run from inside
this folder:

```
cd examples/ladders
involve run CASE.iscene --force
```

`spring_stop`, `drawer_slide` and the three sleeve cases need `--no-check`
as well: the first two's stops' faces are on bodies without meshes, and
each sleeve's guide is on a core without one, which the start checks
refuse. `winch_stall` runs checked since 1.21.1: its stop's faces are on
two boxes beside the cord, and its drum's pitch is the cord's diameter, so
its turns lie side by side as the design check's `drum_capacity` asks; its
`make_meshes.py` derives the drum's radius from the helix's and hangs the
load plumb under the take-off at the stall, so the stall's tension is
1.21.0's. `tools/run_examples.sh` writes both the scenes and the runs, and the test that holds the runs above
holds these, ignoring the same fields.

A row says what the mechanism is and where its answer comes from: for a
case with a closed form, `Type::derive`, the function in `ladders.rs` that
computes the expected values from the scene at the step; for a case held
another way, its entry in that file's `CASES`, `Rigid` (the invariance
tier: the same run with the whole world moved and turned, undone, and the
same bytes run twice) or `Books` (the energy tier: every loss booked, and
the stored energy as the state gives it). No row quotes an expected value:
it is the derivation's, computed from the scene, and a copy here would go
stale.

| Case | What it is | Its answer | Scene | Run | Frames and events |
|---|---|---|---|---|---|
| `belt_hold_slip` | a belt laid round a motor's small pulley and a large one fixed to the frame, the motor at full duty from rest: the belt slips on the motor's pulley at once and stands still, held by the fixed pulley, while the pulley spins under it; its spans keep their rest lengths and their tensions at the capstan's ratio, the slack side holding the grip twice the pretension over one plus that ratio | `BeltHoldSlip::derive` | 0.8 KB | 280.5 KB | 2001 frames, 1 event |
| `belt_ratio` | a motor at its current limit turning a small pulley that drives a large one through a closed belt: the large pulley turns at the small one's rate times the ratio of their radii, and the belt's stretch rings between them as it starts, decaying at its damping's rate | `BeltRatio::derive` | 0.8 KB | 50.8 KB | 201 frames, no events |
| `belt_slip` | two belts of one make, each from a small pulley a motor drives to a large one held still, the motors' torques ramped to just under and just over the torque at which the belt slips on the small pulley: the one under holds, its spans' tensions apart by the torque over the radius; the one over slips, its spans' tensions at the capstan's ratio | `BeltSlip::derive` | 0.9 KB | 185.7 KB | 601 frames, 1 event |
| `belt_tensioner` | the same two belts each with its slack side round an idler on a loaded carriage, the motors run backwards just under and just over the slip torque: the idler holds the slack side's tension at half its load, and the slip torque is set by it | `BeltTensioner::derive` | 1.1 KB | 382.4 KB | 601 frames, 1 event |
| `bumper_settle` | a part on a slide down along gravity, dropped a millimetre onto a rubber bumper (a spring and a damper that push only while pressed) on the frame below: it strikes the bumper, and the bumper's damping, critical for the part's mass, settles it where the bumper's push carries its weight, without a bounce | `BumperSettle::derive` | 0.7 KB | 42.8 KB | 501 frames, 1 event |
| `cam_lift` | a cam turned at a steady rate through its rise, its table read as the spline through its rows, lifting a follower pressed down on it by its weight and a return spring: the follower's lift is the table's at every row, and the push between them follows the follower's weight, its spring and its acceleration | `CamLift::derive` | 1.0 KB | 21.8 KB | 81 frames, no events |
| `cam_liftoff` | two cams turned at steady rates just under and just over the speed at which the follower jumps, each lifting a follower pressed down on it by its weight and a return spring through the rise and back: the slower follower stays on its cam all the way round, the faster one leaves it just before the top of the rise and lands again on the way down | `CamLiftoff::derive` | 1.3 KB | 38.2 KB | 161 frames, 2 events |
| `capstan_slip` | a heavy load and a lighter tail hung either side of a fixed round post on one cord, the load past what the post's friction holds, so the cord slips round the post and the load falls at a steady acceleration | `CapstanSlip::derive` | 0.7 KB | 14.6 KB | 31 frames, no events |
| `chain_catch` | a motor's drum winding a slack line onto a stack of two stuck slides with drag, by a 2:1 purchase, a many-turn capstan and a telescoping chain: the line comes taut across the stuck slides, the motor stalls and the frictions hold the stack | `ChainCatch::derive` | 1.0 KB | 41.8 KB | 151 frames, no events |
| `chain_pendulum` | a pendulum hung on a pin of a fixed mount, released from a small angle, its pin's friction growing with the load the pin carries: each period its swing shrinks by the same amount, four times the pin's friction torque over its weight's moment at a unit angle | `ChainPendulum::derive` | 0.7 KB | 231.2 KB | 1501 frames, no events |
| `chain_reactions` | a two-link arm held level by two cords from a frame above, one at its elbow and one near its tip: each hinge carries the weight beyond it less what the cords hold, and the run writes the force each joint carries (`reaction_force`) | `ChainReactions::derive` | 0.7 KB | 22.7 KB | 51 frames, no events |
| `conical_pendulum` | a conical pendulum: a weight on a ball joint under a spindle turned at a steady rate, its joint's damping dragging it round until it rides a cone whose angle has cos = g / (w^2 L) | `ConicalPendulum::derive` | 0.8 KB | 92.3 KB | 301 frames, no events |
| `contact_coplanar_four` | GitHub #23's tote: a free box on four coplanar pads riding a tray its angle table holds level and then tilts by two rows of rising rate: the four pads one patch, each pad's normal its least-norm share of the load at the load's centre and its friction its share of the pair, level and held tilted, through the table's rate steps with no step halved | `ContactCoplanarFour::derive` | 1.0 KB | 64.0 KB | 251 frames, 4 events |
| `contact_coplanar_handover` | GitHub #29's can: a free solid cylinder rolled from rest down a fixed shelf onto a fixed plate laid flush with it, the two faces overlapping by 2 mm: the shelf's load handed to the plate, shared half and half over the overlap (one patch), the shelf held open past its end, the rolling's friction throughout | `ContactCoplanarHandover::derive` | 1.0 KB | 124.0 KB | 401 frames, 3 events |
| `contact_detent` | a spring-loaded plunger with a round nose (an edge) seated in a V notch on a carriage pulled along by a ramping load: the nose rides up one flank against the spring and the flank's friction until the carriage breaks free | `ContactDetent::derive` | 1.0 KB | 79.8 KB | 501 frames, 3 events |
| `contact_drag_held` | GitHub #20's head, a free hinge turned by a load, pressing its arm's point on a face held still and then turned away, a counter tied to it by a coupling with a drag on its bearing: while the face holds the head the face's push carries the load alone and the drag nothing, and while the turning face carries the head back the drag slips against the counter's turn at its bound | `ContactDragHeld::derive` | 1.1 KB | 90.6 KB | 501 frames, 2 events |
| `contact_journal` | a shaft turning about its own axis in the bore of a bushing pulled across it by a steady load, a motor on the shaft ramping its torque from zero: the journal's friction holds the shaft until the torque breaks it free | `ContactJournal::derive` | 0.9 KB | 140.6 KB | 1501 frames, 1 event |
| `contact_latch` | a latch hook on a hinge holding a bar's nose under a pull with no effort, its seat a stop, then opened by a motor ramping its torque: the hook turns once the torque passes the pull's moment and the nose's friction on the tooth | `ContactLatch::derive` | 1.0 KB | 75.9 KB | 501 frames, 1 event |
| `contact_latch_trip` | GitHub #15's tape dispenser at rest: a blade pressed by a preloaded spring on a lever's shelf, the lever held on a stop by its spring: the latch's push is the spring's preload and its friction nothing, the stop and the latch's push holding the lever and the blade | `ContactLatchTrip::derive` | 1.4 KB | 21.1 KB | 51 frames, 1 event |
| `contact_lever_drag` | a lever held by a motor at stall presses its round tip on the top of a block on a frictionless slide pulled by more than the tip's friction holds: the block slides from rest under the still tip at a steady acceleration | `ContactLeverDrag::derive` | 1.0 KB | 23.1 KB | 101 frames, 1 event |
| `contact_lever_hold` | a lever held by a motor at stall presses its round tip on the top of a block on a frictionless slide pulled by less than the tip's friction holds: the tip's friction holds the block where it is | `ContactLeverHold::derive` | 1.0 KB | 20.4 KB | 101 frames, 1 event |
| `contact_pin_slot` | a pin on a driven slide in the bore of a follower slide held by its drag, the bore wider than the pin: the driver pushes the follower forward by the pin on the slot's wall, then reverses and crosses the slot's play before the pin bears on the back wall and brings the follower back | `ContactPinSlot::derive` | 0.9 KB | 101.6 KB | 1501 frames, 3 events |
| `contact_snap` | two printed snap-fit hooks, each tip a slide on its beam's joint spring with a round nose, pushed over a lip's shallow insertion face and pulled back over its steep retention face by ramping loads: each nose rides up its face until the tip snaps over the lip's edge | `ContactSnap::derive` | 1.0 KB | 266.6 KB | 1001 frames, 4 events |
| `counterweight_lid` | a lid on a hinge, held open by a counterweight on a cord through two frictionless eyes on the frame, released closed: it swings open past its rest, back and forth, and its hinge's constant friction stops it in the band of angles where the cord's moment and the lid's weight differ by less than that friction; the weight then hangs still | `CounterweightLid::derive` | 0.7 KB | 179.6 KB | 1001 frames, no events |
| `coupling_arm` | two gears meshing on a swinging arm, the arm turned by its angle table: the gears, free on their hinges but joined by their teeth, turn on the arm as the arm's swing makes them, by the share their inertias and the ratio set | `CouplingArm::derive` | 0.9 KB | 56.9 KB | 221 frames, no events |
| `coupling_backdrive` | a load on a vertical slide falling from rest through a rack whose teeth lose power, turning a free pinion: the load lowers at a steady acceleration, the pinion's inertia seen through the share of the power the mesh lets back (2 - 1/efficiency) and the rest lost to the mesh | `CouplingBackdrive::derive` | 0.8 KB | 12.7 KB | 31 frames, no events |
| `coupling_backlash` | a driver turned out and back by its angle table, meshing with a driven gear through teeth with play: the driven follows at the ratio, coasts on its friction when the driver turns back, rests until the driver has crossed the play, then follows back (the one `coupling_band` event: the teeth meeting on the other flank) | `CouplingBacklash::derive` | 0.8 KB | 196.7 KB | 2401 frames, 1 event |
| `coupling_brake_rest` | GitHub #14's bicycle wheel at its scene's newton_tol 1e-12: a wheel coupled to a bike on a slide and to an odometer, each with a drag, rolled by a push and braked to rest by a shoe pressed on its tread, then held against a hill: while it rolls each drag slips at its bound, and at rest the brake's friction carries the hill through the coupling alone, the drags nothing | `CouplingBrakeRest::derive` | 1.3 KB | 101.1 KB | 501 frames, 1 event |
| `coupling_catch_loss` | a crank turned at a steady rate by its angle table, meshing through lossy teeth with play with a heavy sash on a hinge with friction: the crank crosses half the play, the teeth meet and carry the sash at the ratio, and the mesh's loss is its slip's work at the sash's friction from the catch on, the catch's own energy left in the balance, not booked as the mesh's | `CouplingCatchLoss::derive` | 0.8 KB | 151.8 KB | 1001 frames, no events |
| `coupling_hoist` | a pinion on a motor held at its torque limit, driving a gear through a lossy spur mesh, the gear's drum lifting a load on a rack: everything speeds up at a steady acceleration, the mesh's loss dividing the load's weight and inertia by its efficiency, booked as friction | `CouplingHoist::derive` | 0.9 KB | 16.9 KB | 51 frames, no events |
| `coupling_idle_band` | GitHub #17's gears: a motor's shaft spun up turns two loose gears through two lossy meshes with play, each gear's centre of mass off its axis, beside a slide its table holds still: the gears seat at their bands' edges, gravity's moment on one carries it across its band to the far edge, and each band holds its seated gear at the edge to its own row's resolution, every step at the clock's step, none halved (1.24.0: each row's tolerance in its own units) | `CouplingIdleBand::derive` | 1.2 KB | 127.5 KB | 401 frames, 4 events |
| `coupling_rack` | a pinion on a motor driving a level rack through its teeth: pinion and rack speed up together as one inertia towards the motor's no-load speed, the rack travelling the pitch radius for each radian | `CouplingRack::derive` | 0.8 KB | 11.8 KB | 21 frames, no events |
| `coupling_train` | a motor turning a train of three gears, the last one dragged by its bearing's friction, each mesh losing a share of the power it passes: the train speeds up towards the motor's speed against the drag, the output turning at the product of the ratios and carrying the product of the efficiencies | `CouplingTrain::derive` | 0.9 KB | 11.7 KB | 13 frames, no events |
| `coupling_worm` | a worm on a motor turning a wheel whose drum lifts a load through a rack, the worm's efficiency under one half; then the motor is switched off: the load lifts at the motor's speed against the weight, then stays where it is, the worm refusing to be turned back | `CouplingWorm::derive` | 0.9 KB | 22.5 KB | 121 frames, no events |
| `crank_slider` | a crank and slider (a piston): a crank turned two turns at a steady rate by its angle table carries a rod on its end, whose far end is pinned to a slider on a straight line through the crank's axis; the pin closes the loop, the slider's place is the crank's projection plus the rod's, and the pin's reaction along the line is what pushes the slider to and fro | `CrankSlider::derive` | 0.9 KB | 121.2 KB | 481 frames, no events |
| `damped_catch` | a weight on a rough inclined slide, released on a damped cord laid slack from an anchor over a rough via: the cord comes taut, catches the weight, slides through the via, and the weight rings and settles | `Books("damped_catch")` | 0.7 KB | 44.2 KB | 301 frames, no events |
| `damped_hang` | a weight on a slide, hung on one damped cord stretched past its weight and released from rest: it rings along the slide, the ringing decaying | `DampedHang::derive` | 0.6 KB | 14.6 KB | 61 frames, no events |
| `damper_terminal` | a part on a slide down along gravity, falling from rest against an air damper between it and the frame above: it speeds up until the damper's resistance carries its weight, and falls on at that speed | `DamperTerminal::derive` | 0.7 KB | 186.4 KB | 2501 frames, no events |
| `dead_point_rub` | GitHub #22's crank-rocker laid at its dead point, its crank's motor ramped in from rest, and on the rocker an arm whose pad rests by its weight on a fixed plate with friction: the pad's friction is nothing at the dead point and slips at its bound as the rocker breaks away, the arm's weight holding the pad on the plate, the step rigid through | `DeadPointRub::derive` | 1.1 KB | 311.3 KB | 501 frames, 2 events |
| `drawer_slide` | a drawer on a level slide with friction, pushed open by a spring laid compressed behind it and released at the closed end: it swings open on the spring, slowed by its friction, and arrives at its open stop with a speed the stop catches | `DrawerSlide::derive` | 0.8 KB | 34.0 KB | 301 frames, no events |
| `drive_drag` | an arm on an upright hinge turned at a steady rate by a velocity drive, the hinge with a constant friction torque: the drive supplies the drag at every frame, the joint's friction reads the drag against the turn, and the drag's work grows with the angle turned | `DriveDrag::derive` | 0.7 KB | 16.2 KB | 101 frames, no events |
| `dropped_part` | a loose part, its centre of mass off its origin and the part turned, dropped from rest on one cord tied at its centre of mass: it falls the cord's slack free and the cord catches it, stretching to where its stored energy is the part's fall, and the part does not spin, the cord pulling through its centre of mass | `DroppedPart::derive` | 0.7 KB | 131.4 KB | 1501 frames, no events |
| `escapement_catch` | an escape wheel wound backward by a motor at a constant duty into its tooth's face, held by a pallet seated at the foot, the pallet lifted past the tooth's crest by its angle table three times and let down again: each lift lets the wheel go one tooth, run on to the next foot and stop there against the next face, three teeth in all, the pallet holding the motor's torque at the end | `EscapementCatch::derive` | 1.0 KB | 58.4 KB | 901 frames, 18 events |
| `escapement_strike` | escapement_catch's wheel and pallet, the pallet let down slowly enough that the wheel reaches the next tooth's face while the pallet is still coming down: each lift lets the wheel go one tooth, struck on that face at the pallet's height and carried down it to the foot as the pallet comes down, three teeth in all, the wheel never slipping through a face the pallet is still coming down onto | `EscapementStrike::derive` | 1.0 KB | 70.4 KB | 901 frames, 12 events |
| `fourbar` | a four-bar linkage: a crank turned through a turn by its angle table drives a coupler on its end, whose far end is pinned to a rocker on the frame, so the rocker swings to and fro; the pin closes the loop, and the rocker's and the coupler's angles are Freudenstein's | `FourBar::derive` | 0.9 KB | 79.5 KB | 201 frames, no events |
| `fourbar_drag` | a four-bar linkage with its crank turned at a steady rate by a velocity drive and a constant friction torque at its rocker's pivot: the loop fixes every angle, so the rocker follows the drag-free linkage's path exactly, the pivot's friction reads the drag against the rocker's turn, and the drive and the pin carry it | `FourBarDrag::derive` | 0.8 KB | 109.8 KB | 251 frames, no events |
| `free_drop` | a loose part on a free joint dropped from rest on one cord tied at its centre of mass: it falls the slack free and the cord catches it, stretching to where its stored energy is the part's fall | `FreeDrop::derive` | 0.6 KB | 129.4 KB | 1501 frames, no events |
| `friction_handover` | two slides stacked with drag, linked by a chain over a capstan and pulled by a cord whose pull falls with the stroke: the chain goes slack, the slides coast and come to rest held by their drag, each joint's friction the load above it | `FrictionHandover::derive` | 1.0 KB | 922.5 KB | 2401 frames, no events |
| `friction_tackle` | the tackle below with its block on a tilted rough slide, so the slide's friction takes energy as well as the sheaves' and the cord's damping | `Books("friction_tackle")` | 0.8 KB | 112.6 KB | 301 frames, no events |
| `gimbal` | a gimbal on one universal joint: its platform turned about the vertical and about a level axis by two angle tables, one on each of the joint's coordinates, so its turn is the two turns composed, as the two hinges of `gimbal_angles` compose them | `Gimbal::derive` | 0.7 KB | 46.9 KB | 201 frames, no events |
| `gimbal_angles` | a gimbal: an outer body turned about the vertical by its angle table and an inner body on it turned about a level axis by its own, so the inner body's turn is the outer turn composed after the inner | `GimbalAngles::derive` | 0.8 KB | 57.8 KB | 201 frames, no events |
| `handover_corner` | the friction handover above with its capstan at 14 turns, run just past the handover: the elastic's pull and the slides' weight still exceed the lower slide's drag, so the line keeps lowering the stack, going slack (a chain segment coming to rest at its slack corner) and catching the stack again, the lower slide sliding at its drag throughout, and falling at g while the line is slack and the upper slide slides on it | `HandoverCorner::derive` | 1.0 KB | 710.9 KB | 1401 frames, no events |
| `hinge_lever` | a lever on a hinge, held up by a damped stay from the frame and carrying a weight on a slide by a second cord, both laid off their balance, so the lever turns and rings | `Rigid("hinge_lever")` | 0.7 KB | 75.8 KB | 301 frames, no events |
| `law_pin_lay` | GitHub #25's escapement, its pin side: a wheel pressed by its spring on its type bar's law at gap 0, a carriage on its rack, the type bar closed into its four-bar by a pin laid open by 5e-8 m: the first step closes the pin, the law holds the wheel at gap 0 the run through, its force the spring's moment, no law_open and no step halved (1.24.0: each row's tolerance in its own units) | `LawPinLay::derive` | 1.3 KB | 44.1 KB | 101 frames, no events |
| `law_wedge` | a wedge driven forward under a follower pressed down on it, held, then driven back, the incline with friction at the follower's foot: forward the push the wedge takes is the load times the tangent of the incline's angle plus the friction angle, coming back the tangent of their difference, so the friction adds to the push one way and holds back the follower the other | `LawWedge("law_wedge")::derive` | 0.8 KB | 22.2 KB | 251 frames, no events |
| `law_wedge_lock` | two wedges left free on their slides under followers pressed down on them, the inclines' friction at the followers' feet, one incline under the friction angle and one over it: the first holds where it is, its friction the share of the load along the incline, and the second is driven back by its follower at a steady acceleration | `LawWedgeLock::derive` | 0.8 KB | 17.8 KB | 51 frames, no events |
| `law_wedge_smooth` | a wedge driven forward under a follower pressed down on it, held, then driven back, the incline without friction: the push the wedge takes is the follower's load times the incline's slope, the same both ways | `LawWedge("law_wedge_smooth")::derive` | 0.8 KB | 19.7 KB | 251 frames, no events |
| `living_hinge` | a living hinge: a flap printed flat on a thin web, the web a torsion spring of the beam's stiffness E b t^3 / (12 L), bent by a weight hung on a cord from a drum on the flap: it settles at the deflection the drum's moment over that stiffness gives | `LivingHinge::derive` | 0.8 KB | 22.7 KB | 101 frames, no events |
| `loaded_wrap` | the wrap over a post below, with a force that varies in time pushing the load off its centre, across its slide as well as along it | `Rigid("loaded_wrap")` | 0.8 KB | 18.9 KB | 41 frames, no events |
| `magnet_latch` | a door on a slide held shut against its seat by a magnet on a plate behind it, pulled open by a load that rises steadily: it stays seated until the load passes the magnet's pull at the seat's gap, then lets go | `MagnetLatch::derive` | 0.8 KB | 73.6 KB | 2501 frames, 1 event |
| `parallelogram` | a parallelogram linkage: a crank and a rocker of one length on the frame, their ends joined by a coupler as long as the frame between them and pinned to the rocker; as the crank turns the coupler stays level, the rocker turning with the crank | `Parallelogram::derive` | 0.9 KB | 84.7 KB | 301 frames, no events |
| `pendulum_drag` | a pendulum on a hinge with a constant friction torque, released level: each swing ends a little lower than the last, the drag's work over the arc taken from its height | `PendulumDrag::derive` | 0.7 KB | 205.3 KB | 1701 frames, no events |
| `pin_friction` | an arm on a pin held level by a motor whose torque ramps up slowly: the pin carries the arm's weight, and its friction holds the arm until the torque passes the weight's moment and the pin's friction, when the arm breaks away upward | `PinFriction::derive` | 0.8 KB | 83.1 KB | 1001 frames, no events |
| `post_wrap` | a load on an oblique slide and a tail hung straight down, on one cord over a rough fixed post, slipping round it | `Rigid("post_wrap")` | 0.7 KB | 18.6 KB | 41 frames, no events |
| `ratchet_clicks` | a ratchet wheel turned forward through whole turns at a steady rate under a pawl pressed on its teeth by its weight and a spring: the pawl rides up each tooth's back, drops off its face and lands at the next foot, one click a tooth | `RatchetClicks("ratchet_clicks")::derive` | 0.9 KB | 588.4 KB | 4501 frames, 48 events |
| `ratchet_clicks_mu` | the ratchet above with friction at the pawl's tip (mu 0.2): the pawl slides up each back against it, still drops off every face and lands at the next foot, one click a tooth | `RatchetClicks("ratchet_clicks_mu")::derive` | 0.9 KB | 643.0 KB | 4501 frames, 48 events |
| `ratchet_clicks_tenth` | the ratchet above with a tenth of its frames written: each click is found at the step it happens, so the count is the same though most clicks fall between two frames | `RatchetClicks("ratchet_clicks_tenth")::derive` | 0.9 KB | 55.4 KB | 451 frames, 48 events |
| `ratchet_hold` | two ratchet wheels each turned back into its pawl's tooth by a load ramped up and held, one under the moment the tooth's face and the pawl's weight hold and one over it: the first holds with no travel, its pawl seated at the tooth's foot, and the second's pawl climbs the face and slips over it | `RatchetHold::derive` | 0.9 KB | 15.7 KB | 51 frames, 2 events |
| `scissor_lift` | a scissor lift of two stages, each two arms pinned where they cross, raised and lowered by an actuator sliding its foot along the base under a load on the top: the top's height and the actuator's force at each hold, by virtual work | `ScissorLift::derive` | 1.0 KB | 136.1 KB | 501 frames, no events |
| `screw_lift` | a lead screw lifting its load: a right-hand screw with its axis up, turned by a motor at full duty against its weight through its thread's friction: the torque it takes, the efficiency, the rate of turn and the lift speed in the steady lift, by Shigley's power screw with the motor's line | `ScrewLift::derive` | 0.8 KB | 19.9 KB | 101 frames, no events |
| `screw_lock` | the self-locking threshold: two screws on one thread but for the lead, released with no torque under their weight: the one whose lead angle is under its friction angle holds, the other back-drives at the acceleration its thread's friction and its turn's inertia leave | `ScrewLock::derive` | 0.7 KB | 19.8 KB | 101 frames, no events |
| `sleeve_bunch` | the bunch: three sleeves of four twisted segments over three runners laid taut, one on a rough core and one on a smooth one, their tips retreating by their tables, and one on a rough core fed by its ring's twist, the ring turning back against the lay: on the rough cores the runners at the fixed end lock at their lay, the one beside the driven end sticks, slips and locks where the statics name, and the slack piles beside the driven end; on the smooth one it spreads evenly | `SleeveBunch::derive` | 1.1 KB | 1187.9 KB | 251 frames, 7 events |
| `sleeve_friction` | a sleeve held by friction: four twisted segments over three runners on a fixed core's cylinder guide, from an end at the core's base to a tip drawn out along the axis by its table, so the tension falls along the sleeve by the runners' friction and each runner slides at its bound, the ring's end carrying the residue | `SleeveFriction::derive` | 0.8 KB | 50.1 KB | 31 frames, no events |
| `sleeve_strings` | the strings' friction: a weight and a counterweight on one cord over a rough via inside a sleeve's core, the weight slipping, while a ring twists the sleeve round the core so its pressure on the via grows, until the via holds the weight | `SleeveStrings::derive` | 1.0 KB | 524.1 KB | 1001 frames, no events |
| `slide_pressed` | GitHub #27's slide: two blocks on rough slides, each pressed from above by a presser foot through a contact and pulled along the slide: the one pulled under its friction with the foot's push in it holds, the other slides with that friction against it | `ContactSlidePress::derive` | 1.0 KB | 24.3 KB | 201 frames, 2 events |
| `soft_cup` | GitHub #21's cup: a free disc seated in a right-angle cup on a hinged arm, against a wall and a floor both with friction, gravity into the corner; the arm held, then turned at a steady rate from rest: the turn's start throws the disc off the faces, it lands back on each, and the faces' friction holding its turn, which the rigid step cannot settle, is taken by the regularized step: the disc rides the cup seated, the cup's push on it what keeps it on its circle, its creep on the faces within the bound | `SoftCup::derive` | 1.0 KB | 32.4 KB | 101 frames, 7 events |
| `soft_jam` | GitHub #19's ratchet: a wheel turned by a constant load into its pawl's holding face past the jam angle, the light pawl held up by a spring, the face's friction at the pawl's tip: the wheel reaches the face's top with speed, where the rigid step cannot settle the jam, and the regularized step stops it there with the pawl held by the face's friction, each within the creep bound; on this scene and on the variants `soft_jam_envelope.rs` names, at their loads and frictions: the hold depends on the wheel's phase at the knot, so the variants say nothing of a load or friction they do not name | `SoftJam::derive` | 0.9 KB | 16.5 KB | 41 frames, 1 event |
| `spring_cord` | a cord from the ceiling to a light link, and a damped spring from the link down to a weight: the two in series, the weight ringing on both | `SpringCord::derive` | 0.7 KB | 52.7 KB | 301 frames, no events |
| `spring_preload` | a weight on a vertical slide hung from the world by a damped spring laid off its rest under the weight: it settles where the spring carries the weight | `SpringPreload::derive` | 0.7 KB | 20.7 KB | 161 frames, no events |
| `spring_ring` | a weight on a level slide on a damped spring from a wall, released stretched: it rings about the spring's rest, the ringing decaying | `SpringRing::derive` | 0.7 KB | 29.8 KB | 251 frames, no events |
| `spring_slip` | a weight on a level slide with Coulomb friction, on an undamped spring from a wall, released stretched: each swing ends nearer the middle, until friction holds it | `SpringSlip::derive` | 0.7 KB | 272.8 KB | 4001 frames, no events |
| `spring_stop` | a weight on an undamped spring from the world, falling onto a stop on a fixed floor short of where the spring would carry it: it strikes and stops dead | `SpringStop::derive` | 0.8 KB | 10.1 KB | 21 frames, no events |
| `spun_shaft` | a shaft that turns and slides: the static incline's weight made a shaft on a cylindrical joint along the same inclined axis, its centre of mass off the axis, hung from the post by the same damped cord tied on its axis and spun by an angle table on its turn: it settles along the bearing where the weight would, whatever its turn | `SpunShaft::derive` | 0.7 KB | 19.7 KB | 51 frames, no events |
| `static_incline` | a weight on a slide inclined from the vertical, hung from a post by a damped cord at an angle to the slide: it rings and settles where the cord's pull along the slide meets gravity's | `StaticIncline::derive` | 0.6 KB | 13.0 KB | 51 frames, no events |
| `tackle` | a block on a sheave hung from the ceiling and a weight over a second sheave, one cord with friction at both, laid at rest so it drops and rings | `Rigid("tackle")` | 0.7 KB | 19.2 KB | 41 frames, no events |
| `thread_pushed` | GitHub #27's thread: two lead screws, each loaded down its axis by a ram resting on its tip through a contact: the self-locking one holds the ram's load by its thread's friction, the other back-drives with that load in its thread's normal force | `ContactScrewPush::derive` | 1.0 KB | 51.9 KB | 201 frames, 2 events |
| `toggle_clamp` | a toggle clamp: two links pinned to a jaw on a slide, the knee pushed toward straight by a handle; the jaw held at three poses short of the toggle, the clamp's force growing as the links straighten, its amplification 1 / (2 tan) of the angle off straight | `ToggleClamp::derive` | 1.0 KB | 94.6 KB | 501 frames, no events |
| `torsion_lid` | a lid on a torsion spring: a hinged lid laid level, its spring's rest above it, released: it lifts and settles where the spring's moment holds its weight's, damped by the spring's damper | `TorsionLid::derive` | 0.7 KB | 32.9 KB | 201 frames, no events |
| `torsion_swing` | the lid on its torsion spring with its axis along gravity, laid off the spring's rest by its preload and released: it swings to rest about the rest, ringing at the spring's period and decaying at its damper's rate | `TorsionSwing::derive` | 0.7 KB | 61.5 KB | 401 frames, no events |
| `twist_actuator` | a twisted-string actuator: a ring on a hinge, turned by its table, twists one stiff cord on which a weight hangs below it, so the cord's helix shortens and lifts the weight; when the ring stops, the weight rises on past its balance, the cord goes slack for a moment, and the weight falls back and settles | `TwistActuator::derive` | 0.7 KB | 27.4 KB | 61 frames, 1 event |
| `twist_statics` | a weight on a slide hung from a ring on one cord twisted round the ring's axis, the ring held at its angle: the weight settles where the helix's pull along the axis carries it, and the ring's drive holds the twist's torque | `TwistStatics::derive` | 0.7 KB | 37.0 KB | 61 frames, no events |
| `twist_stroke` | a sleeve-like stroke: a ring untwisting a cord laid twisted and pretensioned while the tip it pulls slides out, both by their tables, so the helix is shorter than the cord through the middle of the stroke and the cord goes slack there, one spell | `TwistStroke::derive` | 0.7 KB | 200.3 KB | 101 frames, 1 event |
| `twist_swing` | a weight on a slide released on a cord twisted a negative, fractional number of turns round a fixed ring: it rings along the slide on the helix's stiffness, the ringing decaying by the cord's damping | `TwistSwing::derive` | 0.7 KB | 48.9 KB | 61 frames, no events |
| `winch_stall` | a motor's drum winding a cord that lifts a load on a slide: the load rises at the speed where the motor's torque line meets its weight, until a stop above catches it and the motor stalls, the cord holding the stall torque | `WinchStall::derive` | 1.5 KB | 28.0 KB | 121 frames, no events |
| `world_reactions` | a lever on a pin held out level by a stay to a bracket, and a carriage on a slide with its weight across the slide: the force each joint carries to the ground (the pin's, the slide's, the bracket's), and the two weights they carry together | `WorldReactions::derive` | 0.7 KB | 17.2 KB | 51 frames, no events |
