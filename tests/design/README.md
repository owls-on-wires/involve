# The design check's fixtures

For each class of the design check, a scene that triggers it and the
same scene a step on the safe side of the threshold (since 1.0.0): a
cord 10 um nearer a block than its radius and 10 um further than its
radius + the 0.1 mm clearance, a wrap 10 um under and over its minimum
bend radius, mu theta 1 % over and under ln 10^4, a stop 1.5 um past and
0.5 um into its face, and so on. `fixtures.json` lists each scene, its
class, the level the check must give (`REFUSE`, `WARN`, `NOTED` for the
one acknowledged by a pattern, `none` for no finding of that class) and
why.

`make.py` wrote them once, by hand, with Python's standard library:

    python3 -I tests/design/make.py

No test runs it or any Python; the files are committed. Every scene is a
cord or two of 0.5 mm, boxes for parts (binary STL, 12 facets), no
gravity unless the fixture is about gravity. The test is
`crates/involve/tests/design.rs`: each scene through `involve check
--json`, and `check` and `run` enforced and not on the clearance pair.

The spring class's pair (`spring/past`, `spring/within`; 1.6.0) was
written by hand: a carriage on a slide held 40 mm from the frame by a
cord against a preloaded spring, its travel's `max_length` 10 um under
and over the spring's 40 mm lay. No mesh: the check judges a spring's
length alone.

The spring class's size fixtures (1.7.0) were written from
`spring/within` with Python's standard library, each giving the
spring's optional `diameter`, `wire_diameter` and `turns` (so each is a
version-5 scene): `spring/wire_half` (WARN, a 3 mm wire in a 6 mm coil,
at half its outer diameter) and `spring/wire_under_half` (none, the wire
10 um under half); `spring/below_solid` (WARN, a `min_length` 10 um under
the solid height of 10 active coils and the two end coils of 1 mm wire,
12 mm) and `spring/above_solid` (none, 10 um over it; its carriage, cord
and spring also carry a `color`, which the check does not read).

The closed loops' classes (1.13.0) are made from the ladder's loop cases
by the same script, its `loops` step alone (the default run above is
left as it was):

    python3 -I tests/design/make.py loops

Each lists itself beside its scenes, as twist's: `pin/fixtures.json` and
`singular/fixtures.json`. `pin/open` and `pin/closed` are the
parallelogram (`tests/cases/parallelogram`) with its rocker driven too,
by the crank's table but its last angle further, by the delta that leaves
the pin open by 2 eps_p and eps_p / 2 at the end pose (the closed form of
the least-squares gap, `| |P - B| - g |`; eps_p is `PIN_GAP`'s top).
`singular/toggle`, `singular/near` and `singular/short` are the toggle
clamp (`tests/cases/toggle_clamp`) with its jaw driven on, a second past
its last hold, to its toggle (the links straight), and to where the
links' closed-form least singular value is 0.95 and 1.05 of the bound
sqrt(eps_p / L).

The pin laid open beside a law held at gap 0 (GitHub #25's pin side) was
a WARN of the pin class, region `pin NAME: law LAW`, in 1.23.1 only;
1.24.0 retired it. Its fixtures, listed in `pin/law/fixtures.json`,
stay: `pin/law/open` and `pin/law/closed` are the issue's minimal scene
and its closed twin with each body's `mesh` dropped and nothing else
changed: a typewriter's key, link and type bar closed by `heel_pin`, the
type bar on the escapement wheel's law `esc_fixed` at gap 0, the pin
laid 5e-8 m open in the first and closed in the second (`point_a`'s z
0.04999999675 against 0.05000004675). `pin/law/driven` is the closed
twin with the Key's drive at 0.002 rad at t = 0, its one change, which
opens the pin 0.128 mm at the run's start. Until 1.24.0 the first and
third stopped in their first step on the law's row and were warned;
with each row's gam in its own units all three run, so each now expects
no finding. `crates/involve/tests/design.rs`'s
`a_pin_laid_open_beside_a_held_law_runs_and_is_not_warned` holds all
three, their findings and their runs.

The contacts (1.15.0) are judged in the stop class, and their fixtures
are made from the stop's scene by the same script, its `contacts` step
alone:

    python3 -I tests/design/make.py contacts

The stop is turned into a contact, `collar_on_land`: the collar's
`point` (its centre) on the land, a point on a face (the stop's twin),
and the scene's `contacts` stand at the top level (version 19). They
list themselves in `contact/fixtures.json`. `contact/past` (REFUSE)
and `contact/seated` (none) set the point 1.5 um and 0.5 um into the
land, either side of `STOP_PAST`. `contact/beside` (REFUSE) and
`contact/on_edge` (none) set it 10 um beyond and 10 um inside the land's
edge, 0.5 um clear of it. Beyond the edge the gap is the distance to the
edge, so the collar's slide still closes it, and the patches do not meet
where it closes.

The belt class's fixtures (1.18.0) are made by `belt/make.py` (`python3
-I tests/design/belt/make.py`), which writes the scenes and
`belt/fixtures.json`: one belt over two pulleys on fixed centres at a
10 N pretension, its small pulley's motor's stall torque 1e-4 over the
capstan limit at rest (`belt/past`, REFUSE), 1e-4 under it (`belt/near`,
WARN: over the limit over the cord's `safety_factor` of 2), 1e-4 under
that (`belt/within`, none), and ten times it with both pulleys toothed
(`belt/toothed`, none: a timing belt never slips). The limit is derived
in the script from the scene's numbers, `2 T0 r1 (e - 1) / (e + 1)`,
`e = e^(mu theta1)`. 1.21.0 added three that slip, each REFUSE, whose
adjustment `a_slipping_belts_adjustment_names_its_cause` holds by name:
`belt/frictionless` (no friction pair, so mu 0 and e = 1: the missing
friction named, not "laid slack"), `belt/slipping` (the stall twice the
limit: the tension's factor) and `belt/slack` (no pretension: "laid
slack").

The free body's class (1.19.0), `free_body`, has three scenes written by
hand from the ladder's `free_drop` (a 0.1 kg part hung 0.18 m under the
frame on a slack cord), listed in `free_body/fixtures.json`:
`free_body/held` (none: the cord is tied to the part, so it catches it),
`free_body/loose` (WARN: the cord runs from the frame to a fixed anchor
and nothing is on the part, which falls under gravity) and
`free_body/floating` (WARN: the same with no gravity, the part held by
nothing though nothing moves it). The rule is the scene's alone (no
stroke is posed), so no threshold sits between the pair: the safe side
is a cord on the part. 1.23.1 (GitHub #30 and #26) added two, also by
hand: `free_body/on_magnet` (none: the loose part hung on a magnet
seated by a bumper on the same two points, as #30's `free.iscene` hangs
its load; a force law on the part counts since 1.23.1, and the run holds
it) and `free_body/motor_table` (none: #26's minimal scene as its report
packed it, two arms on hinges under one `angle` table, one with a motor;
no free body, and `crates/involve/tests/docs_model.rs`'s
`a_motor_under_a_table_drives_beside_it` runs it for model.md's
"Drives").

The WARNs before the fallback (1.23.1, GitHub #19, #21, #23 and #29) are
four pairs, each an issue's minimal scene committed as its report packed
it, its meshes under `meshes/`, and its twin, the one change the report
ran, written beside it by `contact/several.py` (`python3 -I
tests/design/contact/several.py`): `law/holding_jam` (WARN, region `law
click: holding jam`: #19's wheel under a step load on a ratchet law with
mu 0.15, its holding face past the jam angle) and `law/holding_jam_mu0`
(none, the law's mu 0); `contact/friction_faces` (WARN, `contacts
cup_wall|cup_floor: friction faces`: #21's free disc in a two-face cup on
a driven arm) and `contact/friction_face_one` (none, the wall's mu 0);
`contact/coplanar_four` (none since 1.24.0, WARN `contacts
tote_c1|tote_c2|tote_c3|tote_c4: coplanar` before: #23's free tote on
four coplanar pads) and `contact/coplanar_three` (none, its first three);
`contact/handover` (none since 1.24.0, WARN `contacts shelf|trap:
handover` before: #29's can handed from a shelf to a coplanar plate) and
`contact/handover_tilted` (none, the plate's face turned 1e-4 rad to
cross the shelf's plane 0.2 mm before its border, inside both faces).
In 1.23.1 each warned scene stopped its run and each twin ran; since
1.24.0 the step solves #23's pads as one patch and takes #29's handover
(both faces fixed), so both minimals run, and a finding predicting a
stop the step no longer makes is a wrong one: the two rules leave such
sets unwarned (the step's own predicates, `one_patch` and
`handed_over`), and `crates/design/src/contacts.rs`'s unit tests hold
them on #23's fourth pad raised off the others' plane and #29's plate on
a hinge of its own. The contact entries name their region in
`contact/fixtures.json`, since #21's and #29's minimals carry a line
contact's WARN in the stop class beside it;
`crates/design/src/contacts.rs`'s
`each_clean_twin_is_its_warned_scene_with_the_triages_one_change` holds
each twin to its change, and
`the_coplanar_thresholds_are_straddled_by_their_constants` straddles
`COPLANAR_ANGLE` and `COPLANAR_OFFSET` from the minimals.

The fifth, the dead point with friction on the loop (GitHub #22), was
judged in the singular class in 1.23.1 and retired in 1.24.0, and lists
itself in `singular/fixtures.json` by region: `singular/dead_friction`
(none since 1.24.0; 1.23.1's WARN was `loop knee: friction of contact
rub`) is #22's minimal as its report wrote it, its meshes under
`meshes/` (a crank-rocker laid with crank and coupler in line, a pad
with mu 0.6 resting on a plate from an arm on the rocker, the crank on a
slow motor), and `singular/dead.py` (`python3 -I
tests/design/singular/dead.py`) writes its twins beside it, each a
change the report ran: `singular/dead_friction_past` (none, the crank
laid 0.25 rad past the dead point, the report's three fields) and
`singular/dead_friction_mu0` (none, the pad's mu 0). The minimal's run
stopped at 0.0027 s until 1.24.0, whose determined-row rule (the pad's
stuck row repeats a rate the loop and the pad's normal fix, so it takes
the slip at its rate's sign) runs it rigidly with no step regularized,
as both twins run; a WARN predicting a stop the step no longer makes is
a wrong one, so it was retired, as the pin WARN above was.
`crates/involve/tests/design.rs`'s
`a_dead_point_with_friction_runs_and_is_not_warned` holds the three to
no finding and to their runs.

Since 1.24.0 the WARNs above (the holding jam and the friction faces;
the coplanar pads, the handover and the dead point with friction while
they were warned) end their reason with what the regularized fallback
does for the configuration and name `solver.strict`
(`crates/design/src/fallback.rs`). No fixture changed: the warned and
clean pairs are the ones above. #23's `contact/coplanar_four` and #29's
`contact/handover` are held by `crates/involve/tests/design.rs`'s
`the_coplanar_pads_and_the_handover_run_and_are_not_warned` to no
finding of their rules and to their runs, each also given `strict` true
in a scratch folder (none committed: no committed scene gives `strict`,
as the scene crate's `no_committed_scene_gives_strict` holds).

The configurations the rigid step may not settle, each a WARN at the
lay that names `solver.strict` and what the regularized
fallback does there (`crates/design/src/fallback.rs`), five since
1.27.0, each with its warned fixture and its clean peer:

| Configuration | Region | Warned | Clean |
|---|---|---|---|
| a holding face past the jam angle (#19) | `law NAME: holding jam` | `law/holding_jam` | `law/holding_jam_mu0` |
| a free body on two friction faces of a moving part (#21) | `contacts A\|B: friction faces` | `contact/friction_faces` | `contact/friction_face_one` |
| four or more coplanar contacts the step does not take as one patch (#23) | `contacts A\|B\|C\|D: coplanar` | (none since 1.24.0: the unit tests of `contacts.rs`) | `contact/coplanar_four`, `contact/coplanar_three` |
| a handover across a gap (#29) | `contacts A\|B: handover` | (none since 1.27.0: the unit tests of `contacts.rs`) | `contact/handover`, `contact/handover_tilted` |
| a law and a contact both closed on one coordinate (#44) | `law NAME\|contact CONTACT: both closed` | `law/closed_beside` | `law/closed_beside_open` |

The fifth configuration (1.27.0, GitHub #44's item 7) is a law and a
contact both closed at the lay on the law's follower coordinate, judged
in the law class, region `law NAME|contact CONTACT: both closed`
(`crates/design/src/laws.rs`). The issue's scene (a cam dispenser whose
cam and seat both held its gate, which stopped its first step on 1.25.0)
is not among its attachments, so the pair is written by
`law/closed_beside.py` (`python3 -I tests/design/law/closed_beside.py`)
from the configuration it names, and listed in `law/fixtures.json` by
region: `law/closed_beside` (WARN: a hinged gate on its frame's seat, the
contact `seated` with mu 0.3, held there too by its cam's law `cam` with
mu 0.5, a dwell and then a rise that lifts it off) and
`law/closed_beside_open` (none: the seat laid twice `STOP_PAST` below
the nose, its one change). Both run to their end; the closed pair costs
the step what the open one does not (a rescue, more halvings and ten
times the least-norm directions or more), which
`crates/involve/tests/design.rs`'s
`a_law_and_a_contact_closed_together_are_warned_and_their_peer_is_not`
holds beside the two findings.

The force laws (1.20.0) are judged in the spring class, each region
`force <name>`, and their fixtures are made by their own script from the
ladder's `magnet_latch` and `bumper_settle` (its docstring derives each
threshold):

    python3 -I tests/design/force/make.py

`force/magnet_weak` and `force/magnet_holds` are the latch's door (its
magnet's pull at the seat's 1 mm gap F(L_s) = 12.5 (4 / 5)^2 = 8 N; the
seat's guides and stop taken off, which have no mesh) under a constant
opening load of 1.01 and 0.99 F(L_s): WARN and none. `force/lid_weak` and
`force/lid_holds` are a lid on a hinge, the same magnet at its tip 0.1 m
out over a plate 1 mm below, its torsion spring wound open (rest 1.2 rad)
at 1.01 and 0.99 of k* = (F(L_s) a + m g c) / 1.2, the stiffness at which
the spring's moment less the lid's weight's, over the tip's lever, is the
magnet's pull: WARN and none. `force/bumper_compressed` is
`bumper_settle`'s pad given a `rest_length` of 12 mm where it is laid at 11
mm, no preload: REFUSE, with the run's lay's own words;
`force/bumper_touching` is the pad laid touching where its laid length,
0.036 - 0.025, rounds a few eps under its 11 mm `rest_length`, which the
lay's rounding allowance builds: none. `force/magnet_touching_weak` and
`force/magnet_touching_holds` are the latch with its plate 1e-9 m behind
the door's point, under the step of the check's central difference (its
seat kept, the frame and the door boxes), at 1.01 and 0.99 of its pull
there: WARN and none, and the run agrees (a `magnet_release`, none);
`force/magnet_rounded_holds` is the seatless door at x 0.1 with its point
at 0.2 over a plate at 0.3, a gap of the sum's rounding alone, under 0.99
F0: none. 1.23.1 (GitHub #30) added the magnet's relative tolerance,
`MAGNET_HOLD_RTOL` in `crates/design/src/forces.rs` (the script's
`RTOL`, a copy `design.rs` holds to the source): `force/magnet_balance`
and `force/magnet_past_balance` are the seatless door under (1 + RTOL /
2) and (1 + 2 RTOL) F(L_s): none and WARN; and `force/gate_on_rest` is
#30's minimal scene as its report packed it (its meshes under
`meshes/`), which the script lists without writing: a 10 g gate on a
hinge, its nose on a world face (a contact), its magnet under the weight
along its line: WARN, the contact not counted and the WARN saying so,
while the run holds the gate. `fixtures.json` lists them beside the
scenes, and `crates/involve/tests/design.rs` reads it.

The wrap's side (1.22.0) is judged in the `wrap_angle` class, and its
pair is written by hand beside the class's four: `wrap_angle/crossed`
(WARN) and `wrap_angle/uncrossed` (none) are `docs/model.md`'s post with
its weights 0.2 m below, its wrap's axis reversed so the cord goes round
the far side, the weights' half-spacing x one 10 um step either side of
0.2 tan(m / 4), where the arc's excess over the turn the neighbours
imply, 4 atan(x / 0.2), meets the margin m (`design.wrap_side_margin`).
`crates/design/src/routes.rs`'s `the_fixtures_pair_straddles_the_margin`
holds the two x against it.

The display fields a solver field contradicts (1.23.0) are judged in the
class of their element (`coupling`, `screw`, `pin`), and their five
pairs are made by `display/make.py` (`python3 -I
tests/design/display/make.py`), which writes the scenes and puts their
entries into this folder's `fixtures.json` (its `display/` entries
replaced, the rest kept). Each is a ladder scene with display fields
added, warned at twice `DISPLAY_FIT` (`crates/design/src/displays.rs`,
0.005) past its rule and clean at half of it: `display/teeth_off` and
`display/teeth_fit` (`coupling_backlash`'s 20 and 40 teeth beside a typed
ratio over `teeth_a / teeth_b`), `display/module_off` and
`display/module_fit` (`coupling_arm`'s gear given a pitch radius whose
module `2 r / z` is over its pinion's, its centre moved to keep the
mesh), `display/radii_off` and `display/radii_fit` (pitch radii drawn
beside `coupling_backlash`'s typed ratio), `display/screw_inside` and
`display/screw_outside` (`screw_lift`'s thread `diameter` 10 um under and
over twice its mean radius) and `display/pin_off` and `display/pin_fit`
(a loop pin on its rod's own hinge, three parts on one pin, its
`diameter` against the rod's joint `pin`). `displays.rs`'s
`each_display_pair_straddles_its_threshold` re-derives each pair from the
constant. Each scene is the file `scene.display`, not `scene.json`: these
are the only committed scenes that give display fields, and the scene
crate's `looks_leave_every_scene_before_them_byte_identical`
(`crates/scene/tests/looks.rs`) holds every `*.json` scene under this
folder to giving none; `displays.rs`'s
`no_display_fixture_is_a_json_scene` keeps it so.

The interference class (2.0.0), `interference`, two bodies' meshes
passing into each other, has its fixtures under `interference/`, listed
in `interference/fixtures.json`. Eight are made by `interference/make.py`
(`python3 -I tests/design/interference/make.py`, which writes the scenes,
their meshes and the list), each a frame and one part on a hinge, driven,
with its depth derived in the script from the parts' numbers:
`interference/shaft_through_wall` (WARN: a 16-sided shaft of 4 mm radius
through a 10 mm wall, its mid ring of vertices on the wall's mid-plane, 5
mm deep) and `interference/shaft_short` (none: the shaft ending 10 um short
of the wall's face); `interference/pin_missing_bore` (WARN: a 2.9 mm pin
9 mm off its boss's 3 mm bore, through the boss's 4 mm, its mid ring 2 mm
deep) and `interference/pin_in_bore` (none: the pin on the bore's axis,
42 um inside the bore's flats); `interference/arm_into_block` (WARN at the
stroke's last pose: a 40 mm arm turned a quarter turn into a block whose
face is 30 mm out, clear at rest, 10 mm deep at t = 1 s);
`interference/block_flush_first_on_face` and
`interference/block_flush_first_inside` (WARN: a 5 by 10 by 10 mm block
held still in the shaft's wall, one face flush with the wall's, its inner
corners on the wall's mid-plane, 5 mm deep; the two differ only in the
STL's first vertex, on the flush face in the first and inside the wall in
the second, which the first version's one-vertex test told apart) and
`interference/parts_coincident` (WARN with the depth unmeasured: a part
whose mesh is the wall's, held in the wall's place, found by the flush
faces with both parts on one side). Two are report
scenes, written by `involve migrate` from their exhibits (the migration
dropped each one's stay and kept its `Anchor`, a fixed body with a mesh),
then the display fields of their stops, contacts and force laws (`color`,
`size`, a stop's `depth`) taken off, which the check does not read and
the scene crate's `looks_leave_every_scene_before_them_byte_identical`
holds every `*.json` scene under this folder to giving none:
`interference/trigger_0052` (WARN, region `Frame|Anchor`: report 0052's
scene 101, `.external/exhibits/issue-0052-trigger/scene.json` and its six
meshes, whose `Anchor`, a 1.6 mm cube, is buried in the receiver's 3 mm
left wall, 0.7 mm deep) and `interference/cordless_0051` (none: report
0051's scene, `.external/exhibits/issue-0051-cordless/scene.json` and its
four meshes, whose `Anchor` cube is 67 mm clear of the frame's box). The
goal named report 0051's scene as the one whose `Anchor` sits in the
frame's wall; measured, it is report 0052's, so both are here, each with
what the check finds on it. `crates/design/src/interference.rs`'s
`each_fixtures_depth_is_its_derived_overlap` re-derives each WARN's depth
from the scene's own meshes and positions and holds the check's to it
within the touch tolerance; `crates/involve/tests/design.rs`'s
`an_interference_names_the_two_bodies_the_pose_and_the_depth` holds the
row's words.

Since 2.0.0 two earlier fixtures carry an `interference` WARN beside
their own class's rows: `contact/handover` and `contact/handover_tilted`
(GitHub #29's minimal, its meshes as the report gave them), region
`Frame|Plate`: the trap plate's end, at x = -2.6 mm, runs into the shelf's
bevel on the frame (its face from x = -0.6 mm to 0), faces crossing with
no vertex of either inside the other, so the depth is unmeasured (the
check's limit). The plate's end cap at y = 35 mm also lies flush on the
frame's side face with the plate inside the frame, a flush pair the
check finds too; the row names the crossing, which the check prefers
when a pair has both. The meshes are the report's and are left as they
were; the tests that read these two filter by their own class and
region.

The rows the check notes itself (2.0.0) have their fixtures under
`noted/`, listed in `noted/fixtures.json`, made by `noted/make.py`
(`python3 -I tests/design/noted/make.py`, which writes the scenes, their
meshes and the list). Each pair is made from a fixture above, with one
change, and expects `NOTED` on the first and no row of the class on the
second:
`noted/law_no_point` (`law`: `law/jam_clear` without its law's `point`
and `mu`, so the profile is drawn from the follower's origin) and
`noted/law_point` (`law/jam_clear` as it is);
`noted/force_point_off` (`spring`: `force/bumper_touching` with a box
mesh on each body, the frame's top face through `point_b` and the part's
bottom face 1 mm above `point_a`, the distance the row prints) and
`noted/force_point_on` (the part's face through `point_a`); and
`noted/cord_touches_nothing` (`cord_clearance`: `cord_clearance/clear`
with a second cord, `stay`, from the fixed `Top` to a point 1 mm above
the fixed `Block`'s top face) and `noted/cord_on_block` (the stay's end
on that face). `crates/design/src/lib.rs`'s
`the_noted_rows_say_what_the_goal_says` holds the rows' words, and
`crates/involve/tests/design.rs`'s
`the_noted_rows_are_noted_and_never_stop_a_run` holds them through the
binary. Since 2.0.0, five earlier fixtures carry a self-noted row
beside their own class's: `pin/law/open`, `pin/law/closed` and
`pin/law/driven` (`law esc_fixed: no point`) and `free_body/loose` and
`free_body/floating` (`cord/touches nothing`, the stay that ties their
frame to their anchor). Their entries are of another class, so the
harness does not count those rows.
