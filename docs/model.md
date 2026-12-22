# The model

What each part of a scene does when the scene runs. `scene-format.md`
says which fields a scene may hold, their types and their defaults; this
page says what those fields mean once `involve run` steps them, so that
you can predict a run before you make it. Since 2.0.0 there is one
solver, the one `involve run` steps every scene with, and the scene
format has no mode to choose it (`migrating.md` names what the format
before it called each part).

Every number on this page is one of the binary's constants. Each is
written as its key in `involve limits --json` with its value beside it,
`solver.halvings` (8) for example, and the table "Numbers" at the end
lists them all; a test reads that table and holds each value to the
binary's. Each section ends with the tests and examples that prove what
it says, by name; a test marked "(full tier)" needs Involve's reference
set and runs only with `cargo test --features reference`, the others in
every build's tests.

## Units and frames

Every quantity is SI: metres, kilograms, seconds, newtons, radians.
Angles are right-handed: a positive angle about an axis turns the way
the fingers of the right hand curl when the thumb points along the axis.

There are three frames:

- The world frame is the scene's own. Gravity (`scenario.gravity`), a
  load's force, a joint's `axis` and every body's `position` and
  `quaternion` are in it. Gravity points where things fall.
- A body's frame is fixed to the body. Its origin is the body's
  `position` and its orientation the body's `quaternion` (x, y, z, w,
  normalised when read), both at the scene's pose. The body's mesh,
  `com`, `inertia`, guides, a load's `point` and every point, axis and
  `ref` of a cord's node on that body are written in it, and move with
  the body.
- A parent's frame: a body with a `parent` is carried by it (below). Its
  own fields are still written in the world at the scene's pose and in
  its own frame, as any body's are.

The scene's pose is where every body sits as written. Every joint's
coordinate is zero there, so a scene file is a picture of the mechanism
at its zero. The outputs give positions in the world, except a joint's
coordinate, which is its own (relative to its parent, for a body that
has one).

Proved by: `hang_static_stretch`,
`a_body_on_the_world_keeps_its_poses_bits`,
`docs/examples/6-arm/claims.json` (world positions, a joint's own
angle), `t_1_hang_down` (full tier), `t_1_hang_sideways` (full tier),
`t_1_hang_oblique` (full tier).

## Bodies and their joints

Each body has one joint, its `kind`, and the coordinates its kind gives
it: none, one (q), or since 1.19.0 two, three or six:

- `fixed`: no coordinate. It never moves, unless its parent carries it.
- `slide`: q is the travel along the unit `axis`, in metres, positive
  along the axis. The body translates; it never turns.
- `hinge`: q is the angle about the unit `axis` through the body's
  `position` (its frame's origin), in radians, positive by the
  right-hand rule: a hinge about +y turns a point on its +x side toward
  -z as q grows. To hinge a part about a pin, put the body's `position`
  on the pin's axis.
- `screw` (since 1.14.0): q is the travel along the unit `axis`,
  in metres, and the body turns about the same axis through its
  `position` as it travels, by `2 pi q / pitch` (rad): `pitch` is its
  travel a turn (a lead screw's lead), and its `hand` the turn's sign,
  a `right` one turning positively about the axis by the right-hand
  rule as q grows, a `left` one negatively. A lead screw, a bolt, a
  threaded lid: the travel is the coordinate and the turn follows it.
  A screw is on the world: one in a chain (a `parent` on it, or a body
  that names it as its `parent`) is refused (65) with "bodies[i](B).parent:
  expected a screw on the world, in no chain", and one in a closed loop
  ("Closed loops") is refused too. Its thread's friction is its
  `joints[]` entry ("Friction at a joint").
- `driven`: a hinge whose motion a drive gives. It must have a drive (an
  `angle` table, a `velocity` or a `motor`); without one the scene is
  refused (65) with "bodies[i](B).kind: expected a driven body with a
  drive; found "driven", driven without a drive (an angle table, a
  velocity or a motor); adjust: ...". A `hinge` may have a drive too; `driven` only
  insists on it.
- `ball` (1.19.0): three coordinates, `rx`, `ry` and `rz`, the
  rotation vector phi of the body's turn about its `point`, in its
  parent's frame (the world's, for a ball on the world), in radians.
  Its map: the body is the scene's pose turned by `exp(phi)` about the
  point, a turn of |phi| about the direction of phi, so its rotation is
  `exp(phi) R0` and a point x of it goes to `c + exp(phi) (x0 - c)`, c
  the point. Its rate is not phi's rate: it is the body's angular
  velocity w relative to its parent, in rad/s in its parent's frame (see
  "The multiplicative update", below). A ball socket, a gimbal's pivot,
  a tripod head.
- `cylindrical` (1.19.0): two coordinates, `turn` (rad) and `travel`
  (m), on one unit `axis` through the body's `position`. Its map: the
  body turned by the turn about the axis and moved by the travel along
  it, the screw's pose with its turn a coordinate of its own; the two
  motions commute, so either order gives the same pose. A shaft that
  turns and slides in its bearing.
- `universal` (1.19.0): two coordinates, `a` and `b` (rad), the turns
  about its `axis_a` and its `axis_b`, two unit axes square to each other
  through its `point` (an `axis_b` not square to `axis_a`, its cosine past
  `scene_bounds.AXES_PARALLEL.high` (1e-12), is refused). Its map: the
  body's rotation is `rot(axis_a, a) rot(axis_b, b) R0` about the point,
  so it turns about `axis_a` first and then about `axis_b` as that turn
  carried it, two hinges in series through one point. The order of the
  axes is the order of the turns. A gimbal's two rings, a Cardan joint's
  cross.
- `free`: since 1.19.0 the solver's too (the particle solver's before
  it), on the world (a free body with a `parent` is refused): six
  coordinates, `x`, `y` and `z`, its centre of mass's travel from the
  scene's pose (m, world), then `rx`, `ry` and `rz`, the rotation vector
  of its turn about its centre of mass, as a ball's about its point. Its
  map: the body turned by `exp(phi)` about its centre of mass and moved
  by the travel; its travel's rate is its centre of mass's velocity and
  its turn's its angular velocity. Turning about its centre of mass
  keeps its travel and its turn apart in its inertia. A dropped part, a
  swinging load on two cords.

Each of the four needs its `mass` and its `inertia`. Without its
`inertia` it is refused (65) by name, as a hinge with nothing to move is
(below): "bodies[i](B).inertia: expected an inertia about the com, body
frame (kg m^2): a ball body turns with it; found nothing; adjust: ...".
A drive gives one of a cylindrical joint's or a universal's coordinates,
named by its `on` (`"turn"` or `"travel"`, `"a"` or `"b"`): an `angle`
table, in rad on a turn and m on a travel. A ball's and a free body's
turn takes no drive: it is a rotation vector, which no table gives. The
joints take friction since 1.19.0, a row on each coordinate the
friction bears on, each reading the joint's reaction ("Friction at a
joint"), and a free body none: any friction field on one is refused
(65). A twisted segment or a sleeve on or under such a joint is
refused.

**The multiplicative update, and why no pose is singular.** A ball's
and a free body's turn is stepped as a rotation, not as three numbers.
The step's unknown is the angular velocity w1 at the step's end, not
phi's rate, and the step turns the body from its turn at the step's
start, phi0, by the product

`exp(phi1) = exp(h w1) exp(phi0)`, so `phi1 = log(exp(h w1) exp(phi0))`,

the turn `h w1` taken about the parent's axes and composed on the left,
never added to phi. The step's Jacobian goes through the left Jacobian
of `exp` at the step's own small turn `h w1`, which differs from the
identity by that small turn alone, and never through one at phi. So the three
columns of a ball's turn are the parent's three axes at every pose, and
none is ever lost. Three hinges in series, the way Euler angles or
roll, pitch and yaw write a turn, have a singular pose: with the middle
hinge at a quarter turn the first and last hinges' axes line up, the
joint loses a direction, and a turn about the lost direction needs an
infinite rate of the angles (gimbal lock). The rotation vector, updated
by the product, has no such pose, so the design check has none to refuse
("The design check"). The one seam is in the output. phi is `log` of the
turn, at most pi, so past a half turn from the scene's pose `q` flips to
the opposite sense while the body turns on smoothly. A universal is two
hinges in series, but only two: its columns are `axis_a` and `axis_b`
as the first turn carried it, square to each other at every pose, so it
has no singular pose either. A cylindrical joint's are its axis's turn
and travel, always independent.

The kinds' rates and their outputs: a ball's and a free body's `v` is
the angular velocity (and a free body's travel's rate its centre of
mass's velocity), the others' each coordinate's rate. `tendon.npz`'s `q`
and `v` carry a body's n coordinates in n adjacent columns, named by
`meta.coords` ("The output quantities").

A ball's entry may give its `damping` c (N m s/rad; refused on any other
kind), a torque `-c w` against its turn's rate w relative to its parent.
A steady turn under it, the ladder's conical pendulum, is reached at
first order in the step, not to the solve's tolerance. A step's momentum
difference is the chord of the turn `w h`, not its tangent, which drags
the bob by a share `w h / 2` of its centripetal force. The damper holds
that at a lag of the rate of `(w h / 2) m w^2 r^2 / c` (r the cone's
radius), so the case is held as backward Euler's convergence to the
cone.

q is zero at the scene's pose. A run starts at rest: every coordinate
that no drive gives starts at q zero with zero rate, and a coordinate a
drive gives starts at the drive's value at t zero. The cords are laid
from that pose (see "Cords").

What resists a joint's motion, its generalised mass:

- a slide's is its `mass`;
- a hinge's is its moment of inertia about the hinge's axis: the
  `inertia` (about the centre of mass, in the body's frame) turned into
  the world, plus `mass` times the square of the centre of mass's
  distance from the axis;
- a screw's is its `mass` plus its inertia about its axis (the hinge's,
  above) times the square of its turn per metre, `(2 pi / pitch)^2`:
  the turn's inertia felt on the travel, which on a fine thread is most
  of it;
- a fixed body has none;
- a body of more than one coordinate's is an n x n block, one row and
  one column a coordinate: for coordinates i and j, `m c_i . c_j + s_i
  . I s_j`, with c_i the velocity a unit rate of i gives its centre of
  mass, s_i the spin it gives the body and I its `inertia` turned into
  the world. A ball's is its inertia about its point, turned. A free
  body's is its mass on its travel and its inertia about its centre of
  mass on its turn, with nothing between them. A cylindrical joint's is
  its mass on its travel and a hinge's on its turn, with nothing
  between them (the travel moves every point along the axis, the turn
  across it). A universal's is its inertia about its point, taken across
  each pair of its two axes.

Left out, `com` is the body's origin and `inertia` is zero (the solver
does not compute them from the mesh). So a hinge whose `com` is on
its axis and which has no `inertia` has nothing to move; a moving body
with no mass about its joint is refused (65) with "bodies[i](B).mass:
expected a mass (and an inertia about its axis if it turns) on a body
that moves; found ...: moves on its joint with no mass (or inertia
about the axis); adjust: ...", unless an `angle` table
or a `velocity` gives its motion (a motor does not). The solver needs
`mass` and takes none from a mesh: since 2.0.0 a body's `density` is
not a field of the format, and a scene that gives one is refused by
`involve check` and `involve run` alike (65, `bodies[i](B).density:
expected a field of the scene format's version 19; found "density":
..., a field of the particle solver, which no version runs; adjust:
remove `density`, or run `involve migrate` on the scene as it was
written for an earlier version`). A scene written for an earlier
version whose moving body has a density and a mesh but no mass (a scene
the run refused) is refused by `involve migrate` (65, "bodies[i](B).mass:
expected a body's mass (kg): a mass from its mesh and density is not
computed; ...; adjust: give the body its mass (kg) ..."), and so is one
whose fixed body a parent carries, its weight on the parent; a fixed
body on the world has no use for a mass, and the migration drops its
density. The solver does not weigh the mesh
because a mesh's volume is a mass only where the mesh is closed and
drawn in metres; one drawn in millimetres would make the part heavier by
the cube of a thousand, where a mass given by hand is checked against
the mesh by `involve check --design`'s density finding (below).

Gravity acts on each body's mass at its centre of mass: along a slide's
axis as `mass` times gravity's component along it, and about a hinge's
axis as the weight's moment; on a screw both, the weight along the
axis and its moment about it times the turn per metre. A body's `material` names it in the
friction table. Its mesh is drawn, checked against its guides and
against every cord's spans, but the solver never touches it: parts do
not collide, except where a stop says two faces meet.

### Every element on a joint of more than one coordinate

Every element that acts on a body, as the 1.19.0 derivation listed
them, and how each acts on a ball, a cylindrical joint, a universal and
a free body. "its columns": the element acts through the joint's
columns, one for each coordinate: the velocity of a point of the body
for a unit rate of that coordinate, and the body's angular velocity for
that rate. So a cord, a spring, a stop, a contact, a load or gravity on
such a body moves each of its coordinates, and its parents' coordinates
too. A ball's or a free body's turn is moved as the step moves it, by a
turn about the parent's axes and not by adding to its rotation vector.
"its coordinate": the element acts on the one coordinate a drive's `on`
names. "a row a coordinate": the joint's friction has a row of its own
on each coordinate it bears on ("Friction at a joint", since 1.19.0).
"refused by name": the element cannot be attached to that kind, and
`involve check` and `involve run` say so, naming the field and the
kind:

- a joint spring, a coupling or a law (with or without its friction)
  names one coordinate of its body, and these joints have more than
  one;
- a pin or a slot whose loop has such a joint is a spatial loop;
- a twisted segment or a sleeve reads a hinge's turn;
- a free body has no joint, so no joint friction;
- a motor's torque, current and outputs belong to a body with one turn
  (a cylindrical joint's turn is driven by an angle or a velocity drive
  `on` it, or by a belt from a pulley on a hinge that carries the motor:
  a closed cord acts through its columns);
- a ball's or a free body's turn is a rotation vector, which no table
  gives.

| Element | ball | cylindrical | universal | free |
|---|---|---|---|---|
| Cords, open route (length rows G) | its columns | its columns | its columns | its columns |
| Cords, closed (belts) | its columns | its columns | its columns | its columns |
| Cords' Q | its columns | its columns | its columns | its columns |
| Springs (point) | its columns | its columns | its columns | its columns |
| Joint springs | refused by name | refused by name | refused by name | refused by name |
| Stops | its columns | its columns | its columns | its columns |
| Contacts (normal and the two friction rows) | its columns | its columns | its columns | its columns |
| Couplings | refused by name | refused by name | refused by name | refused by name |
| Pins and slots (closed loops) | refused by name | refused by name | refused by name | refused by name |
| Laws between joints | refused by name | refused by name | refused by name | refused by name |
| Laws' friction | refused by name | refused by name | refused by name | refused by name |
| Loads | its columns | its columns | its columns | its columns |
| Gravity | its columns | its columns | its columns | its columns |
| Twisted segments | refused by name | refused by name | refused by name | refused by name |
| Runners (sleeves) | refused by name | refused by name | refused by name | refused by name |
| Joint friction rows | a row a coordinate | a row a coordinate | a row a coordinate | refused by name |
| Drives: motor | refused by name | refused by name | refused by name | refused by name |
| Drives: angle and velocity | refused by name | its coordinate | its coordinate | refused by name |
| Reactions (1.17.0) | its columns | its columns | its columns | its columns |
| Generalised mass, a body on the world | its columns | its columns | its columns | its columns |
| Chain inertia (Kane's force and the mass matrix) | its columns | its columns | its columns | its columns |
| Momenta and kinetic energy | its columns | its columns | its columns | its columns |
| Outputs (q, v) | its columns | its columns | its columns | its columns |

Each row is checked on each kind by a test of the step, its own
name, then `_on_every_kind`. Where the element acts through the columns,
the test compares its Jacobian with a central difference of what it
measures (an energy, a gap, a load's work, a momentum) taken over every
coordinate, a ball's or a free body's turn moved as the step moves it.
Where the element is refused, the test holds the refusal's words. The
table above is the tests' list, and a test fails when they differ.

Proved by: `tests/cases/soft_cup` (a free disc seated on two friction faces of a hinged cup, run through its regularized steps), `tests/cases/contact_coplanar_four`, `tests/cases/contact_coplanar_handover`, `tests/cases/contact_coplanar_twist`, `tests/cases/contact_coplanar_mixed_mu` and `tests/cases/contact_coplanar_frames` (a free tote on four coplanar pads, a free can on two coplanar faces, a tote turned on its pads, pads of unequal mu and a pad whose frame is turned, each one patch), `tests/cases/contact_handover_hinged` (a free can handed from a shelf to a hinged door's plate), `hang_static_stretch`,
`the_list_is_ac0s_inventory_on_the_model_page`,
`every_inventoried_element_has_its_test` and each row's test
(`stops_on_every_kind`, `contacts_normal_and_the_two_friction_rows_on_every_kind`,
`springs_point_on_every_kind`, `loads_on_every_kind`,
`couplings_on_every_kind` and the rest of the table's),
`a_turn_moved_additively_misses_the_bound` (the check bites),
`what_a_scene_may_not_ask_for_is_refused`,
`exit_65_check_refuses_what_run_refuses`,
`a_mass_from_density_is_refused_saying_to_give_the_mass`,
`each_joint_of_more_than_one_coordinate_is_read_and_refused_by_name`
(the free body and the joints of more than one coordinate
read), `a_joint_of_more_than_one_coordinate_is_built_and_its_friction_read_by_kind`
and `the_turns_momentum_rows_jacobian_is_its_central_difference_through_jl`
(built and stepped; their friction read by kind),
`a_balls_damping_is_read_and_refused_on_any_other_kind_by_name` and
`the_balls_damping_is_read_from_its_scene_onto_its_turn` (a
ball's damping), `every_ladder_case_holds` (`tests/cases/conical_pendulum`,
the cone at first order),
`docs/examples/4-lever/claims.json` (a hinge about +y lifted by a
negative angle, its weight's moment at its centre of mass); the screw: `every_ladder_case_holds` (`tests/cases/screw_lift` and `tests/cases/screw_lock`,
its travel and its turn read apart from the body's pose),
`a_screws_pose_travels_and_turns_and_its_column_is_its_difference`,
`a_chained_screws_column_is_its_chained_poses_difference` (a screw on a
turning parent, its column the chained poses' difference),
`a_screws_generalised_mass_is_its_momentum_rows`,
`a_screws_generalised_mass_turn_and_thread_are_its_constants`,
`a_screw_where_it_cannot_go_is_refused_by_name`,
`a_screw_in_a_loop_is_refused_as_a_spatial_joint`,
`a_screw_is_refused_by_name`,
`a_screw_run_writes_its_turn_and_friction_torque_named_by_the_meta`,
`docs/examples/16-lead-screw/claims.json` (a platform lifted on a lead
screw, its speed and its lift time); the joints of more than one
coordinate (1.19.0): the ladder's three cases, `every_ladder_case_holds`
(`tests/cases/conical_pendulum`, a bob on a ball under a driven
spindle riding its cone, cos th = g / (w^2 L); `tests/cases/gimbal`,
a platform on a universal under two angle tables, its turn the two
composed; `tests/cases/dropped_part`, a free part caught by a cord at
its centre of mass, not spinning; `tests/cases/spun_shaft`, a shaft
on a cylindrical joint spun by its turn's table, settling on its travel
as a slide would) and `tests/cases/free_drop`; the
maps and the update: `a_rotations_step_is_a_left_product_and_its_derivative_is_jl`,
`jl_is_exps_left_derivative`, `log_undoes_exp_below_pi`,
`a_balls_columns_are_its_poses_differences_through_jl`,
`a_cylindricals_motions_commute_and_its_columns_are_its_differences`,
`a_universals_columns_are_its_poses_differences`,
`a_universals_two_columns_are_perpendicular_at_the_scenes_pose` (no
singular pose), `a_free_bodys_columns_are_its_poses_differences_through_jl`,
`a_free_bodys_travel_moves_its_com_and_its_turn_does_not`,
`the_coordinates_are_the_scenes_kind_by_kind`,
`a_one_coordinate_body_beside_a_new_kind_keeps_its_bits`; the step: `the_turns_momentum_rows_jacobian_is_its_central_difference_through_jl`,
`the_multi_coordinate_rows_jacobian_at_rest_is_its_central_difference`,
`jl_against_the_identity_in_newton_on_the_ladders_cases`,
`the_conical_pendulums_chord_lag_is_its_doc_s`;
every element on them: `a_turn_moved_additively_misses_the_bound`,
`generalised_mass_a_body_on_the_world_on_every_kind`,
`drives_angle_and_velocity_on_every_kind`,
`a_damping_on_any_body_but_a_ball_is_refused_by_the_model_too`; their
friction: `a_ball_and_a_universal_hold_under_mu_r_m_g_and_turn_past_it`,
`a_weighted_shaft_holds_then_slips_past_mu_m_g`,
`a_body_of_one_coordinates_rows_are_as_before`,
`friction_these_joints_cannot_take_is_refused_by_name`; the output's
seam, `a_balls_q_is_its_turns_log_through_the_branch`; and
`docs/examples/21-gimbal/claims.json` (a camera held level on a
universal on a universal, level while the deck under it tilts, and
off by the turns' commutator when they are undone in the wrong order),
`the_gimbals_level_tilt_and_holding_torque_are_derived_from_its_scene`;
`a_cylindrical_joint_is_turned_by_a_belt_from_a_motor_on_a_hinge` (a motor on a cylindrical turn refused, a belt from a hinge's motor turning it).

## Parents and chains

A body's `parent` puts its joint on another body (an elbow on its upper
arm); without one the joint is on the world. Its `position`,
`quaternion` and `axis` are still given in the world at the scene's
pose. When the parent moves, it carries the child: the rigid motion that
takes the parent from its scene pose to where it is takes the child's
pose, its joint's axis and its joint's pivot with it. So the child's
coordinate is relative to the parent: a forearm's angle is its angle at
the elbow, not its angle in the world. A fixed body with a parent has no
coordinate and is carried rigidly (a tool on an arm's tip).

A chain is at most `scene_bounds.CHAIN.high` (16) parents deep; a parent
that is the body itself, or a loop of parents, is refused (65).

In a chain the inertia counts. The momentum of every body the chain
carries enters each coordinate that moves it: the masses at their
centres of mass and each body's `inertia` about its centre of mass, so a
chained body without `inertia` is a point mass at its `com`. Gravity, a
load, a cord or a stop on a carried body acts through every coordinate
that moves the point it acts at.

**A body of more than one coordinate in a chain (1.19.0).** Its n
coordinates are n columns, each the velocity a unit rate of that
coordinate gives every point the coordinate moves, its own body's and
every body it carries, and the spin it gives them. The chain's inertia
is a block on those columns: for any two coordinates i and j of the
chain, the sum over every body both move of `m c_i . c_j + s_i . I s_j`
(c the velocity at the body's centre of mass, s its spin, I its
`inertia` turned into the world). A body's own n x n block sits on the
diagonal ("Bodies and their joints"), and its coupling to each parent's
coordinates sits beside it, the same sum over the bodies both carry. The
rate-dependent part, the force the columns' turning gives a moving chain
(Kane's), is taken from the same columns. A one-coordinate chain's block
is the single entry it always was, by the same arithmetic. A ball or a universal
may be carried (the conical pendulum's bob is a ball on a driven
spindle) and may carry (`docs/examples/21-gimbal`'s gimbal is a
universal on a universal, its camera fixed on it). A ball's turn and a
free body's are taken about the parent's axes, so the update and the
columns above hold in a chain. A free body is on the world: one with a
`parent` is refused (65).

In the outputs, `trajectory.npz`'s positions, orientations and
velocities (`X`, `Q`, `V`, `W`) are in the world, the parents' motion
included, and its `angle` is a hinge's own coordinate, relative to its
parent; `tendon.npz`'s `q` and `v` are each joint's own coordinate and
rate, a joint of more than one coordinate's n of them relative to its
parent.

A friction coefficient on a joint in a chain is taken since 1.17.0.
A joint is in a chain when it has a parent or carries a body: a hinge
or a slide on the world that carries a body (a latch hinged on a sash,
an arm on a carriage) is in a chain too, and its `mu` reads its
reaction as a chained joint's does. Its normal force is the joint's reaction: what the parent exerts on the
body through the joint, which carries the bodies beyond it and their
inertia ("Friction at a joint"; "Reactions" under "The output
quantities"). It is read from the last
accepted step, the same one-step lag as a thrust bearing's pull. A
hinge's bound is its `drag`, plus `mu` x `pin_radius` x the reaction
across its axis, plus `mu` x `radius` x the reaction along it. A
slide's bound is its `drag` plus `mu` x the reaction across its axis.
Before 1.17.0 such a `mu` was refused, because the model's normal force
then held only the forces on the body itself.

What a chain may still not have:
- a joint entry naming a parent other than the body's own, refused with
  "its parent is its body's";
- a body on the world sliding on a body in a chain, refused with
  "friction against a chained body is not in this engine", even when
  its entry carries only a `drag`.

A `drag` on a joint in a chain acts along the joint's own coordinate,
against its motion on its parent. Its row in `meta.friction` is `body|`
(see "Friction at a joint").

A loop of parents is refused, and a loop of parts is not: a linkage (a
four-bar, a crank and slider, a toggle clamp) keeps its bodies a tree,
each body with one parent and its one joint, and the loop is closed by
a pin's force (`pins[]`, or a slot's, `slots[]`): the
pin holds a point of one body on a point of another, its reaction the
force that does it, and gives no body a second parent, so the chain's
inertia above is each body's on its own chain, loop or no loop ("Closed
loops").

Proved by: `tests/cases/soft_cup` (a free body among the regularized fallback's cases), `tests/cases/contact_coplanar_four`, `tests/cases/contact_coplanar_handover`, `tests/cases/contact_coplanar_twist`, `tests/cases/contact_coplanar_mixed_mu` and `tests/cases/contact_coplanar_frames` (free bodies on one patch), `tests/cases/contact_handover_hinged` (a free can handed to a hinged door's plate), `a_two_link_arm_stands_at_its_static_angles`,
`a_drive_holds_a_two_link_arm_with_its_weights_moments`,
`a_two_link_arm_swings_at_its_modes_frequencies`,
`what_a_chain_may_not_ask_for_is_refused`,
`a_mu_beside_a_pin_reads_the_joints_reaction`,
`every_ladder_case_holds` (`tests/cases/chain_pendulum`, a pendulum on
a chained hinge whose pin's friction shrinks its swing by the same
amount each period, at first order in the step),
`the_lagged_pin_bound_keeps_the_pendulums_decay_and_its_steps`,
`a_world_slides_friction_on_a_chained_body_is_refused`,
`a_chained_joints_drag_is_taken_and_a_slide_on_it_refused`,
`a_child_is_carried_by_its_parent`, `a_bad_tree_is_refused`,
`docs/examples/6-arm/claims.json`,
`the_linkage_builds_with_its_pin_and_its_slot` (a loop closed by a pin,
each body on its own chain);
the joints' reactions (since 1.17.0):
`every_ladder_case_holds` (`tests/cases/chain_reactions`, a two-link
chain's reactions at each hinge against its statics;
`tests/cases/world_reactions`, the reactions of bodies on the world
against their force balance; `tests/cases/chain_pendulum`, a pendulum
on a chained hinge whose pin's friction shrinks its swing by the same
amount each period; `tests/cases/pin_friction`, a pinned hinge held
until its motor passes its weight's moment and its pin's friction),
`a_chained_joints_reaction_along_its_free_direction_is_its_drive_and_friction`,
`the_lays_reactions_are_the_statics_at_the_scenes_pose`,
`a_scene_without_a_chain_or_a_pin_computes_no_reaction`,
`a_chained_run_writes_its_joints_reactions_named_by_the_meta` (the
recursion and its arrays),
`the_lagged_pin_bound_keeps_the_pendulums_decay_and_its_steps`,
`the_lags_gain_is_the_carried_bodies_mu_r_p_m_c_over_i`,
`a_pins_friction_the_reaction_cannot_give_is_refused_by_name` (the
friction that reads them),
`a_reaction_read_mu_is_refused_only_across_its_joints_subtree` and
`exit_65_a_reaction_read_mu_only_beside_an_element_across_its_joint`
(a world slide that carries a hinge reads its reaction, refused only
for an element across its subtree),
`the_quasi_static_reactions_are_the_carried_weights_and_loads`,
`a_slides_pin_load_is_the_part_across_its_travel` (the design check's
pin load), `docs/examples/19-arm/claims.json` (a two-link
printed arm lifted by a motor at each joint: each pin's load at rest
and its peak, each pin's friction over its load, and the design
check's REFUSE on an undersized pin); the joints of more than one
coordinate in a chain (1.19.0): `every_ladder_case_holds`
(`tests/cases/conical_pendulum`, a ball carried by a driven spindle;
`tests/cases/gimbal`, a universal's two turns composed;
`tests/cases/dropped_part` and `tests/cases/free_drop`, a free
body's travel and turn apart in its inertia; `tests/cases/spun_shaft`,
a cylindrical joint's turn and travel apart in its), `a_balls_columns_are_its_poses_differences_through_jl` (a
ball's columns on a turning parent),
`a_one_coordinate_body_beside_a_new_kind_keeps_its_bits`,
`the_turns_momentum_rows_jacobian_is_its_central_difference_through_jl`,
`chain_inertia_kane_s_force_and_the_mass_matrix_on_every_kind`,
`an_off_origin_tilted_universal_on_a_turning_parents_columns_are_its_differences`,
`momenta_and_kinetic_energy_on_every_kind`,
`reactions_1_17_0_on_every_kind` (the chain's block and its coupling to
the parent's),
`a_ball_and_a_universal_hold_under_mu_r_m_g_and_turn_past_it` (their
friction on the reaction the chain carries), and
`docs/examples/21-gimbal/claims.json` (the camera's mass on the deck's
coordinates through the gimbal's: the holding torque's centripetal
share), `the_gimbals_level_tilt_and_holding_torque_are_derived_from_its_scene`.

## Cords

A scene may have no cord (since 2.0.0): `cords` empty or
left out reads when the scene has a drive or another element (a joint
entry, a spring, a coupling, a pin, a slot, a law, a force law, a stop,
a contact or a load), and steps as the same scene with a slack cord
between two fixed bodies did, the stay that such a mechanism carried
until then: nothing such a cord touches moves, so it changed nothing.
Bodies alone, nothing driving, joining or loading them, are refused
(65). A run with no cord writes tendon.npz's cord tables with no column
and summary.md's line "no cords" (`outputs.md`).

A cord (`cords[]`) is a route of nodes, first to last. A route
of n nodes has n - 1 segments; segment k runs from node k to node k + 1.
A cord has no mass: its tension is the same along a segment and changes
only across an inner node (a `via` or a `wrap`), by that node's
friction.

Each segment has its own rest length, set once at the start ("the lay"):
the route is laid at the starting pose and each segment's rest length is
made from its length there.

- Left as it is (no `pretension`, no `slack`), the cord is laid at rest:
  each rest length is its segment's length, so the cord is just taut and
  carries nothing until something pulls it longer. A weight hung on such
  a cord falls until the cord has stretched by its weight.
- `pretension` T: each segment's rest length is its length over 1 + T /
  `EA`, so the cord starts at tension T. One number sets every segment;
  a list gives one tension for each segment, in order.
- `slack` s: the rest lengths are the segments' lengths, the whole made
  s longer, shared among the segments in proportion to their lengths.
  The cord carries nothing until its ends have moved s farther apart.
- `pretension` and `slack` together are refused (65).

**A closed cord: a belt** (since 1.18.0). A cord with `closed` true has
no ends: its route's last node joins its first. A closed route of n
nodes has n segments: each runs from its node to the next, and the
last from the last node back to the first. Every node is
an inner node, so each is a `via` or a `wrap` (an `end`, a `drum`, a
runner or a twist is refused (65)), there are at least two, and the
cord gives a `pretension` or a `slack`: a belt has no end to take up its
length, so it is laid at a tension or a length on purpose (`"slack": 0`
lays it at its route's length, carrying nothing). Its wraps turn about
parallel axes and its spans do not cross where the route is laid: a
twisted belt, crossing itself, is refused by name (65).

- **The circle of `s`.** Each node's place `s` is the rest length of
  belt from the first node's place to it, round the route, and the
  whole rest length L closes the circle: a segment's rest length is the
  next node's `s` less its own node's, and the last segment's is the
  first node's `s` plus L less the last node's, so the segments' rest
  lengths sum to L whatever the nodes' places are. Every node's `s` is
  solved, the first node's too: moving all of them together moves no tension
  (it is the belt running round its pulleys), and any node that holds
  fixes it. On a belt whose every node is frictionless none holds, and
  the slide's drag (`solver.node_drag` (1e-7) N s/m) alone fixes it.
- **The lay.** The closed path is laid at the starting pose as an open
  route is, segment by segment, the closing segment included; a
  `pretension` (one number, or one for each of the n segments) and a
  `slack` (shared over all n in proportion to their lengths) make the
  rest lengths from it as above. L is their sum.
- **No creep.** A wrap's place is a point of its pulley (its marker,
  "Nodes"), so a node that holds turns with its pulley, and with every
  node held and the spans' tensions steady a pulley of radius r2 driven
  by one of radius r1 turns at r1 / r2 of its speed, exactly. A real
  elastic belt creeps: it leaves the driver stretched as the tight side
  is and arrives as the slack side is, so the driven pulley lags by
  about the tension difference over `EA`, a fraction of a percent on a
  printed drive. The model has none of it: the ratio moves only while
  the spans' stretch changes (the length a span gains as its tension
  rises), and returns to r1 / r2 when they are steady.
- **A belt's slip.** A wrap's place is its marker, a point of its
  pulley ("Nodes"): while the belt grips, the marker turns with the
  pulley and the belt with it. Where the belt slips, the pulley's surface
  slides under it, and after each step in which the node slid its marker
  is put back where it stood on the arc, the belt over the arc it moved
  across handed from one segment to the other at the strain of the
  segment it leaves (since 1.21.1). So a slip moves no rest length from
  one span to the other: a belt held still by one pulley while another
  spins under it keeps both spans' rest lengths, and its tensions at the
  capstan's bound, for as long as it slips. The node's `slide` is how far
  the belt has slipped over the pulley, and its `s` moves by the belt's
  motion relative to the wrap's place, not at all while it grips; the
  slip's work is booked as `node`. Through 1.21.0 the marker turned on
  with the pulley and moved rest length from the span ahead of it into
  the other by the pulley's surface travel, so the grip fell as the belt
  slipped and a segment could run out.
- **An open cord's slip** is not handled so (a known limit): a cord's
  wrap on a pulley that turns under it while the cord slips keeps its
  marker on the pulley, and the segment ahead of the marker gives up the
  length the pulley turns under the cord, its tensions at the bound
  meanwhile. It can slip in all about that segment's rest length; past
  that the segment runs out and the run stops with its event, by name
  ("A segment that runs out"). The cord's rest length is kept: the
  segment behind the marker takes what the segment ahead gives up, and
  softens with it, its stiffness `EA / L0` falling as its `L0` grows
  (GitHub #39's flywheel brake sprang its flywheel back on the softened
  span). A wrap on a
  post or a pulley that does not turn is not affected: its marker stays
  where it was laid.

A belt is drawn, listed, plotted and exported as a cord is, its route
closed and with no end markers; its tight and slack sides are its
segments, their tensions the `tension` columns (`outputs.md`).

The tension law, for each segment of length L and rest length L0, strain
e = L / L0 - 1:

- taut: when e is above zero and e + `damping` e' is above zero, the
  tension is `EA` (e + `damping` e');
- slack: otherwise the tension is zero. A cord never pushes.

e' is the rate of the cord's own stretch: of e over the step where the
segment was taut at the step's start, and from zero where it was slack
(a slack segment's e is below zero, its route shorter than its cord,
which is not a stretch of the cord). So a segment coming taut starts
from zero tension, and where the law in continuous time jumps at once
to `EA` x `damping` x e', the step is split at that instant: a step in
which a damped segment comes taut from slack ends where its length
reaches its rest length, and the rest of the step is taken from there,
the damper pulling from the first step after the contact ("The step").

The threshold is the rest length: a segment carries tension exactly when
it is longer than its rest length. `damping` is a time in seconds; a
damped cord relaxing faster than its damping allows carries nothing. A
cord with no `damping` rings: a weight dropped on it bounces, and only
the step's own damping (see "The energy balance") takes the energy out.

**A damped cord's catch.** A cord with `damping` that is slack and comes
taut catches what pulls it, over a `via` or a `wrap` as well as end to
end, one segment first or all together, laid with `slack`, at rest or at
a `pretension`: the run goes on, and the cord settles at the damping its
`damping` gives it. Over a node, the segment that comes taut first pulls
cord from the slack one until both carry the load. A weight caught on a
damped cord over a frictionless via is the Kelvin-Voigt cord's catch, one
cord of the whole rest length: `m x'' = m g - k x - c x'` (k = `EA` /
L0, c = `EA` `damping` / L0), its ringing decaying at its damping ratio,
c / (2 sqrt(k m)). That ratio is one cord's along one weight's motion:
the damper acts on the cord's stretch, so a mode of a larger mechanism
is damped by it only as far as the mode stretches the cord, and a mode
that barely does (a body ringing on a spring across the cord's line, a
weight swinging on it) is barely damped by it whatever its `damping`:
only the step's own damping takes that mode's energy ("The energy
balance"). How near the run's peak tension is to that law's, at
the default step, on sixty weights hung end to end (measured in
1.3.1, against a model of the step written apart from the solver): within
about two percent up to a ratio of 0.8 (a stiff, lightly damped cord up
to two percent high, the step's own error; the calibration's catch at a
ratio of 0.2, 1.1 % low); one to two and a half percent low from 0.8 to
1.5; and lower where the damping is heavy against the load, by how many
steps m / c is (the time the damper takes to stop the load): two and a half to thirteen percent
low where m / c is four to fourteen steps, 21 % at three and a half,
and a third or so low where it is a step or less (0.66 to 0.81 of the
law's peak; 0.68 at a ratio of ten). Where m / c is a few steps or less
these shares are also the phase's, where in its step the cord comes
taut, and the sixty hangs came taut where their slack put them: at a
ratio of ten, 0.33 of the law's peak for a cord coming taut at the
step's start to 0.99 at its end; at seven, a half to 0.995; with m / c
four steps, 0.81 to 0.999 (the same model of the step, measured
in 1.3.1). The late shares are high mostly because a
frame reads the tension at the end of the short rest of the step after
the contact, where the damper pulls at nearly the speed the cord came
taut at, before the load has slowed: the peak the law has at the
contact itself. The step splits at the instant the
cord comes taut, so the damper's jump to c times the speed it came taut
at is where the law puts it; what is left is backward Euler's own, a
damper over a step that is long against m / c, and a shorter
`solver.step`, m / c some fifteen steps or more, resolves it.
Before 1.3.1 the step ramped the damper's pull in over the step the cord
came taut in, and the heavy catches came out lower: 9 to 29 % low where
m / c was three to fourteen steps, under half the law's where it was a
step or less (0.28 at a ratio of ten), 0.95 at 0.84 where the split
gives 0.99. Whether the damped peak is above or below the undamped one,
which the energy argument gives (m g + sqrt((m g)^2 + 2 m g k s) for a
fall of s), is not the ratio's alone: on those hangs it was below up to
a ratio of about 0.6 and above from 0.8, the damper's own pull as the
cord comes taut being the larger. A damped catch that stops the run now
stops for a reason of its own, named: an end drawn up to its node runs
out ("A segment that runs out").

Before 1.3.0 the damping's rate was read from the slack
segment's e as well, so a segment just taut carried `EA` x `damping` x
the rate at which its slack closed, even at its rest length, and a node
balancing it against a slack segment had no place to stand: such a catch
stopped the run with "the step does not converge" (79 of 80 slack-laid
pairs over a post, every weight dropped over a via to a fixed end).

Three behaviours of the solver are choices of design. A damped
segment coming taut from slack: 1.3.0 runs it (the rate from zero,
above), and since 1.3.1 the step is also split at the instant of
contact. A node between two stretched segments carrying nothing: cord
runs over it at the drag's pull, as above (7e-9 N on `T1/work`); 1.3.1 keeps
that slide at the drag's resolution rather than resolving it tighter (a
hundred times tighter stopped 22 golden runs and multiplied the sweeps'
halvings 3400-fold), and books its energy as "Friction at a node"
says, the stored energy carried over it under `damp` (1.3.0 slid it and booked the whole
flux as `node`, which went negative). A wrap that has come off:
since 1.3.1 its angle is read as zero in the capstan law ("Nodes")
and never as the negative angle. The tests that hold
mk2 to its design (its cords undamped, no wrap of it coming off) meet
none of these.
The motor calibration meets the first: its cord comes taut again at
0.0305 s inside a step. The numbers it is held to are Involve's own run.

What to do: lay a cord at its working tension (`pretension`, one value
for each segment where they differ) or with the `slack` the mechanism
has, and keep its `damping` where it should settle; the mechanism
settles in about a second, and the numbers at rest can be read as soon
as it has. Without `damping` a load caught on a cord bounces for
seconds, and only the step's own damping settles it (see "The energy
balance"): give such a run more time, or a larger
`solver.step`, which damps more. `building-scenes.md`'s
counterweight recipe has both.

`diameter` gives the cord's radius (half of it), which the route checks
and the design check use as its clearance; the solver uses only the
centre line. `material` names the cord in the friction table.
`min_bend_radius` is read by the design check alone.

The overload: with a `break_load`, each segment is judged at every
output frame; a segment whose tension is over `break_load` /
`safety_factor` raises `cable_overload` (see "The events"). The run goes
on: the model does not break the cord.

Proved by: `hang_static_stretch`, `docs/examples/1-hang/claims.json`
(the stretch at rest, the damping's overshoot),
`a_weight_dropped_on_a_damped_cord_over_a_via_is_caught`,
`a_heavily_damped_catch_is_split_at_its_contact`,
`a_damped_cord_coming_taut_one_segment_first_runs`,
`docs/examples/2-incline/claims.json` (its slack variants),
`docs/examples/5-drum/claims.json` (a cord laid at a pretension, slack
for a moment), `docs/examples/9-counterweight/claims.json` (a damped
cord caught after a slack moment, settled; undamped, ringing),
`t_1_hang_down` (full tier), `t_1_capstan_180_0_3` (full
tier), `faults_events_and_summary_equal_the_reference` (the
overload); the closed cord: `every_ladder_case_holds` on
`tests/cases/belt_ratio` (the speed ratio r1 / r2 and the ringing as
the belt takes up its pulley, converging with the step),
`tests/cases/belt_hold_slip` (a belt slipping on a motor's pulley
under a pulley fixed to the frame: both spans' rest lengths unchanged,
its grip kept), `tests/cases/belt_slip` and
`tests/cases/belt_tensioner`,
`a_closed_cords_jacobian_blocks_are_their_rows_central_difference`
(the circle of `s`: the first node's segments the last and the first),
`a_frictionless_belts_gauge_is_conditioned_by_the_node_drag`,
`a_held_wrap_on_a_hinge_gives_its_joint_the_tension_difference_times_r`,
`a_toothed_wrap_holds_past_its_capstan_limit`,
`a_belt_slipping_keeps_its_segments_rest_lengths` (a belt's slip: a
pulley spinning under a frictionless belt past a segment's rest
length), `an_open_cord_slipping_on_a_turning_wrap_runs_its_segment_out`
(an open cord's slip, the limit), `docs/examples/20-belt/claims.json` (a turntable's speed ratio,
r1 / r2 to a millionth);
`a_damped_cords_ratio_damps_only_the_motion_that_stretches_it` (the same damped cord along a ringing mass's motion and across it);
`random_scenes_keep_the_invariants` (full tier: every
generated belt's rest length and circle of `s` at every frame);
no cord: `every_ladder_case_holds` on `tests/cases/cordless_driven_arm`
(the arm's angle the table's at every frame, its drive holding its
weight) and `tests/cases/cordless_spring_pendulum` (its period from its inertia
and its spring's stiffness), `a_cordless_run_writes_empty_cord_tables_and_says_no_cords`,
`a_lid_without_its_stay_runs_to_the_bit_of_the_lid_with_it` (the stay
changed nothing).

## Nodes

A route has an `end` or a `drum` at each of its ends and `via` or `wrap`
nodes between. Every node is fixed to its `body` and moves with it; its
`point`, `axis` and `ref` are in that body's frame. The cord's path is
straight between nodes (a span), and each kind of node decides where a
span meets it, what length it adds and how the tension changes across
it.

Each inner node (a via or a wrap) has a place on the cord, which the
step solves: `s`, the rest length of cord from the route's first node (a
first drum's anchor) to the node. Cord slides through an inner node as
its friction allows (see "Friction at a node"); `slide` is how far it
has slid since the lay, positive when cord has run through the node
toward the route's first node. An `end` holds its cord: nothing slides
there.

### end

The cord is tied at `point`. Its span starts or ends there; the end adds
no length and has no friction. Its `normal` is kept for the viewer and
judged by nothing.

### via

A hole or fairlead: the cord passes through `point`, its two spans
meeting there. The via adds no length. The cord's turn there, `theta`,
is the angle between the incoming and outgoing spans' directions (zero
for a cord running straight through, pi for one folded back), plus a
whole turn for each of `turns`: wrapping a cord round a post n times at
one place adds n turns to its friction and nothing to its length. Its
`normal`, given, is the hole's axis: a span reaching the via from the
wrong side of it is a fold (`route_fold`). Without a normal, a via folds
when its bend comes within `solver.fold_margin` (0.017453292519943295)
rad of pi.

### wrap

A cylinder or rounded edge the cord goes round: its centre line is a
circle of `radius` about `axis` through `point`. Each span meets the
circle on a tangent, and the cord follows the circle between the two
tangent points, **turning positively about `axis` from the route's first
node toward its last**. The axis's sign picks the side: reversed, the
cord goes round the other way. On the side you drew, the wrap's
`theta` at the first frame (`tendon.npz`'s `theta`, the column
`meta.nodes` names for the wrap) is the turn the drawing shows (pi for a
cord hanging either side of a post); on the wrong side the cord goes
round the far side and crosses itself between its tangent points, and
`theta` comes out larger (`3.3414` rad against pi for weights hanging
`0.2` m below a post of `radius` `0.01`). The run raises no event for
it, and the viewer draws the cord's points as the run lays them, round
the far side and crossed. The design check reports it (since 1.22.0): a
`wrap_angle` WARN where the wrap's arc, `turns` aside, exceeds the turn
its neighbours imply by more than `design.wrap_side_margin`
(0.017453292519943295) rad, naming the cord crossing itself and the
axis's sign as the fix. It is judged at each pose of the stroke and
reported once, at its worst pose: the report keeps one finding a class
and a wrap, so a wrap that is also within `design.angle_near`
(0.08726646259971647) rad of a whole turn shows whichever of the two is
the more severe. The turn the neighbours imply is found in the plane normal to the axis: the bend phi of a cord
running from the previous neighbour through the wrap's centre to the
next, plus, for each neighbour at rho from the axis, the angle
asin(radius / rho) by which its tangent span leaves that line. On the
side drawn the arc is that turn; on the far side it is larger by twice
pi less phi, so a wrong side goes unreported only where the neighbours
fold the cord back to within half the margin of straight back (the
fold a via is refused for). When the two neighbours sit at different
heights along the axis, the cord runs a helix between the tangent
points. A belt's pulley may travel along its own axis (on a carriage
that slides along it): its spans run from tangent to tangent wherever
the pulleys are, out of one plane, and the belt drives as on fixed
centres; no face width is read, so nothing keeps a belt on a pulley
carried past where its face would end.

The wrap's length is its arc (plus its rise, on a helix) and a whole
circumference for each of `turns`. Its arc is split at a marker fixed on
the body (at the middle of the arc as laid): the first part belongs to
the segment before the wrap, the second to the segment after, and the
wrap's place `s` is at the marker. Its `theta` is the arc's angle,
`turns` included, divided by the square root of one plus the helix's
slope squared (on a flat wrap, the angle itself).

What comes off: when the wrap's angle, its arc plus a whole turn for
each of `turns`, goes below zero (the cord would leave the circle on the
far side; a wrap with `turns` comes off only once those turns have
unwound too) or a neighbour comes onto or inside the circle (within
`solver.inside_eps` (1e-12) of its radius), the wrap raises
`route_unwrap`. The model keeps the wrap as it was: its angle
goes negative (the `theta` output shows it) and the run goes on, so the
numbers after the event are not the mechanism's. The capstan law reads
the angle as zero while it is negative: the node carries the tension
through unchanged, the slide's drag aside, with no friction and nothing
lost, as a cord off its post does. Before 1.3.1 the law ran with the
negative angle, e^(mu theta) under one, so a sliding node held the
smaller tension on the side the cord came from and friction fed energy
in (21 of a sweep of random two-node cords run at a tenth of the
default step, up to 1.3e-2 J). The monitors look only at output frames, so a
neighbour that reaches the circle between two frames does not raise
`route_unwrap`: its segment runs out first (below, "A segment that runs
out"), read by its straight span (the segment's length and rest length
hold half the wrap's arc and do not near zero), damped or not. A neighbour whose path only grazes the circle, as the slipping
tail's slide does in the capstan of `building-scenes.md`'s third step,
passes it: run for `8` s, that tail is drawn up past the post's level,
the cord's pull rises as the tail climbs on, it falls back with both the
cord's segments slack, the damped cord catches it, and within a second it
rests in the crook of the post, the cord over the post's top; no event.
Before 1.3.0 the damped cord's catch stopped that run at t = 0.551189 s
("Cords").

### drum

A winding at the route's first or last node. The cord is wound on a
helix of `radius` about `axis` through `point`, advancing `pitch` along
the axis each turn (its sign the direction). Its anchor is at angle
`anchor` about the axis, measured from `ref` (projected off the axis)
toward `axis` x `ref`, and at `z` along the axis from `point`. Left out,
a drum's or a wrap's `ref` is the x of its body's frame made
perpendicular to the axis, or the frame's y when the axis is within
25.8 degrees of x (its x part `solver.ref_fallback_x` (0.9) of its
length or more). A `ref` along
the axis is refused (65) with "cords[i](c).nodes[k](C).ref:
expected a ref across the node's axis (where its angles start); found
...; adjust: set `ref` to a direction not along `axis`, or remove it
...". From the
anchor the cord runs **positively about the axis** to the take-off,
where the free span leaves the drum on a tangent toward its neighbour.

`wound` is the angle from the anchor to the take-off at the start. It
picks which turn the take-off is on: the take-off sits at the tangent
point toward the neighbour, on the turn nearest `anchor` + `wound`, so
the angle wound at the start can differ from `wound` by up to half a
turn. The length on the drum is that angle times the helix's radius, the
hypotenuse of `radius` and `pitch` over a whole turn's angle;
`tendon.npz`'s `wound` is that length, in metres.

Turning the drum positively about its axis pays cord out: the wound
length falls by the helix's radius for each radian. Turning it
negatively winds cord in. The take-off moves along the axis with it, a
`pitch` a turn: paying out, back toward the anchor's place `z`; winding
in, away from it. The wound cord keeps the strain its segment was laid
at; cord leaving the drum carries its share of the drum segment's rest
length. The drum's span is one segment, its `theta` zero; a drum has no
friction of its own (what holds it is its joint's).

**Its static tension.** A drum held still by a torque `M` on its joint
(a motor at its stall, a cord's load on a brake) does not hold its span
at `M / r`. The span's force on the drum is the rate of the cord's
elastic energy `EA (l - l0)^2 / (2 l0)` with the drum's turn, and a
radian takes `xs` of rest length from the span, `xs = hypot(radius,
pitch / (2 pi))` the helix's radius (the `radius` at no pitch); so, for
a cord laid at rest whose span leaves square to the axis,
`M = xs (T + T^2 / (2 EA))`, and the span's tension is
`T = EA (sqrt(1 + 2 M / (xs EA)) - 1)`: `M / xs` less the strain-order
term `T^2 / (2 EA)`, a share `T / (2 EA)` of it. A span that leans
along the axis (its take-off `d` along the axis from the far end, over
its length `l`, as a pitch walks it) adds the lean's share,
`M = xs (T + T^2 / (2 EA)) + T (pitch / (2 pi)) d / l`. The rigid
cord's `M / radius` is the limit as `EA` grows. A drum drawn for a lever
`R` at a pitch has `radius = sqrt(R^2 - (pitch / (2 pi))^2)`, so
`xs = R`; with its load hung plumb under the take-off where it holds
(`d = 0` there), its holding tension is the flat drum's at `R`. `d` is
signed: the take-off's place along the drum's `axis` less the far end's,
so a far end displaced toward -`axis` gives a positive `d`, and with a
positive `pitch` (signed along the same `axis`) the lean adds to `M`. A
cord laid at a `pretension` T0 keeps its laid strain `e0 = T0 / EA` on
the drum, so a radian pays out `xs / (1 + e0)` of rest length and, with
it, the strain energy that rest length holds, `T0^2 / (2 EA)` a metre of
it:
`M = xs (T + T^2 / (2 EA) + T0^2 / (2 EA)) / (1 + e0) + T (pitch / (2 pi)) d / l`,
the laid-at-rest form at `e0 = 0`, and `M = xs T` while the span holds
its laid tension. Neither the laid-at-rest form with the arm `xs / (1 +
e0)` nor `T xs (1 + e) / (1 + e0)` is it (GitHub #44: each misses a
pretensioned lay by more than a thousandth).

What comes off: wound past the anchor (the wound length below minus
`solver.tangent_tol` (1e-13) m) or a neighbour on or inside the circle
raises `route_unwrap`. The model winds one layer at `radius`, whatever
the pitch: turns that would lie on one another are the design check's
finding (`drum_capacity`), not the solver's.

### a hole

A hole is a `via`, its `normal` the hole's axis. The surface the cord
bears on is described by the body's guides (an `aperture` or a `rim`; an
`edge` for a rounded lip), which the start checks hold to the mesh and
the design check measures the cord's bend against. The solver reads no
guide for a cord: a via is a point.

### A segment that runs out

A segment runs out when its span between two nodes goes to zero length:
a tail end drawn up to its via, a tail run into its wrap's post, or an
end driven through its via while the cord is slack; or when its end
passes its node close beside it, its span turned round while short. The model has no
contact between a cord's end and a node, so it has no reading of what
comes after; the run stops there, exit 1, with a `route_run_out` event
naming the cord, the segment and the node ("The events"), and `involve
run` says "stopped at t = T s: TendonError: t = T s: cord C's segment N
ran out at node K (the via on B)". It is found at the step it happens,
not at a frame: a step whose span came out reversed (its end went
through the node) or of zero length, or a step that fails at the
smallest step while a segment's straight span or its rest length,
shrinking at its rate over the last step, would reach zero within
`solver.run_out_steps` (10) steps of `solver.step`. The span,
not the segment's length: beside a wrap the length holds half the
wrap's arc, so a tail drawn onto its post fails with its span under a
millimetre and its segment's length still the arc's 26 mm. And a step
whose span points against its direction at its longest while it is
shorter than `solver.run_out_pass` (0.05) of that length: its end went
past its node beside it, over several steps (a tail driven up two
millimetres beside its via; `docs/examples/5-drum`'s weight wound in
past its take-off, its slide 5.8 mm off the drum's tangent, which before
ran on with its tension climbing to 1.3e8 N and no event; a weight
drawn up past its via a centimetre beside it). The share is of the
span's own longest length: the same share of the segment's rest length
missed 76 of 192 run-outs measured at 1.3.1 (beside a node the rest
length holds the cord the segment had, far longer than its span), and of
the span's length at the step's start 79, every one an end going by its
node over several steps. That share is a choice,
not a contact: the model has no body where an end meets its node, so an
end passing farther off runs on, its cord swinging round the node (two
centimetres beside that via, it does), and the numbers are the model's
whether or not the real end would have caught on the node. The frames written are the output frames
before it. The capstan of `building-scenes.md`'s third step with its
slipping tail's slide moved under the post (x 0.205, inside its radius)
runs its tail into the post and ends so at t = 0.4579 s, `step_failed`
False; a tail drawn up to a via ends with `step_failed` True.

### Friction at a node

A via's or a wrap's coefficient mu is the friction table's (`friction`)
for the cord's `material` and the node's `material` (the node's body's,
when the node gives none), in either order; a pair not in the table has
none. At each inner node the step holds the capstan law between the
tensions of the segments on either side:

- the node holds (no slide) while each side's tension is at most e^(mu
  theta) times the other's;
- otherwise cord slides toward the higher tension, and the higher is
  e^(mu theta) times the lower, plus a small viscous drag on the slide
  rate, `solver.node_drag` (1e-7) N s/m;
- with both segments carrying nothing and one of them slack (its route
  shorter than its cord), the node holds; with both stretched and
  carrying nothing (a damped cord relaxing faster than its damping lets
  it pull), cord runs over it at the drag's pull alone, so each segment
  relaxes as the tension law says. So it does where the stretched one
  runs between two nodes on bodies fixed in the world (a segment between
  two posts): it can shorten only by cord running over its nodes, so the
  node next to it does not hold, even with its other side slack.

Where both tensions are zero the drag alone sets the slide, and the
step resolves it no finer than `newton_tol` over the drag per step
(`solver.newton_tol_default` (1e-8) N against `solver.node_drag` (1e-7)
N s/m over `solver.step_default` (0.0001) s, ten micrometres a step):
cord may run over such a node by up to that much a step whatever the
stretched side's damping would allow, with no force to show for it, so
the stretched segment relaxes at that pace and not at its damping's (a
cord anchored to a post over a via, its anchor segment relaxing while
the weight's side is slack: six milliseconds in, its strain 9.9e-7
where the Kelvin-Voigt law has 3.4e-4; the node 78 micrometres ahead
mid-relaxation and at the same place once it is done, the tensions at
the drag's size either way).

With mu zero the two tensions are equal (an ideal pulley). The
dissipated work is booked as the energy record's `node`: for each slide,
an elastic cord's friction loss, the tension's work at the cord's speed
less the strain energy carried through, `T (1 + e / 2)` across the node
times the cord slid (T the tension, e the strain); never less than the
tension difference times the cord slid, the drag's work
`solver.node_drag` (1e-7) x the slide squared over the step included.
So `node` is never negative where the law holds. On a damped cord it
can exceed the drag's work even at a frictionless node: two segments at
one tension but different strains (one relaxing) make the flux form the
larger by about the tension times half the strain difference times the
slide, which a frictionless sheave books though it dissipates nothing.
On a counterweight caught over a frictionless sheave that is 1.2e-8 J of
`node` against the drag's 2.9e-9 J. Everything else a
slide moves out of the cords' accounts is a damped cord's: the stored
energy its dampers hold, carried over the node between two segments of
different strain, booked under `damp`. Where a segment carries less than
its elastic part (relaxing faster than its damping lets it pull: no
tension while `EA` x e is over zero) that is all of it, and as often
given as taken. Before 1.3.1 `node` booked it, and read negative: -2.7e-6
J on a counterweight caught over a frictionless sheave, where the drag's
own work was 2.9e-9 J. A term negative within the step's resolution
(`newton_tol` times the slide: its sign is the solve's roundoff) is left
to the balance. A loss negative past it is booked as it is, the cord
sliding against its tension difference (telemetry's
`solver.node_terms` names it `against`); before 1.3.1 a wrap that had
come off did that (its angle negative, e^(mu theta) under one;
`route_unwrap`, "Nodes"), and since the law reads that angle as zero none
does. A few runs still book a little of it, where a slide's term lies
just past the step's resolution: 19 cords of that sweep (three of them
after a wrap came off and back on), at most 6.4e-11 J; mk2's golden
runs of the reference set, at most 1.8e-12 J; two variants of the
counterweight example, at most 6.5e-20 J.

The capstan formula a maker writes for a slipping cord, a load M
falling against a tail m at a = g (M - m e) / (M + m e) with e = e^(mu
theta), takes the cord inextensible. In the model each side keeps its
own strain, e1 = T1 / `EA` on the load's side and e2 = T2 / `EA` on the
tail's, and rest length runs through the node from one to the other, so
the load moves `(1 + e1) / (1 + e2)` times as fast as the tail. With the
tensions steady the load's acceleration is that factor times the
tail's, and the formula's lies between the two; solved with the factor
k (the tail's T2 = m (g + a2), the load's M g - e T2 = M k a2), both
are the run's to a few parts in a million (`building-scenes.md`, its
third step).

**A belt's slip** (since 1.18.0). On a closed cord ("Cords") every node
holds the same law, the first node between the last segment and the
first. A
wrap on a hinged body that holds is a point of its pulley: the belt
turns the pulley with it, and the pulley takes the tension difference
across it times its radius as a torque on its joint (a held wrap gives
its hinge `(T_out - T_in) r`). Where the ratio of the two sides' tensions
reaches e^(mu theta) the node slides at the bound: the belt slips, the
pulley turning under it. That is the open cord's law, and the step
solves the tight side's and the slack side's tensions together with the
bodies. Since a belt has no end, its tensions are set by how it is
laid and held:

- on fixed centres the closed path's length holds the sum of the
  segments' rest lengths times their tensions where it was laid, so as
  the tight side rises the slack side falls; two pulleys laid at one
  `pretension` T0 slip at a difference of `2 T0 (e - 1) / (e + 1)`, the
  belt-drive texts' rule for the initial tension, exactly where the
  tight side is half the belt's rest length and nearly elsewhere;
- a tensioner, a free pulley on a `slide` pulled out by a spring or a
  load, holds the side it is on at its pull over the belt's length per
  metre of its travel (half its pull where its two spans run along its
  slide): on the slack side, that side stays where the tensioner holds
  it whatever the load, and the belt grips its pulley up to
  `T_slack (e - 1)`; a spring's rate relaxes it a little as the belt stretches.

The pulley that slips first is the one with the smaller mu theta of the
two that carry the drive (a free idler carries none). The design check
judges the motor's torque against that grip at rest ("The design
check", `belt`); in a run a belt slipping on a pulley raises
`route_slip` there, once a spell ("The events"), and its node's `slide`
column is how far the belt has slipped over it since the lay, while
its `s` moves only by the belt's motion relative to the wrap's place,
not at all while it grips: the slip hands no rest length from one span
to the other ("Cords", "A belt's slip"). An open
cord's node that slides is the cord running over it and raises none. The
work a slip does against the bound is booked as `node`, as an open
cord's.

**A toothed wrap.** A `wrap` with `teeth` true is a timing belt's
toothed pulley: its node holds whatever the tensions either side, a
held node's row in every pass, so the belt never slips there and no
`route_slip` is raised; the design check leaves it out when it looks
for the binding pulley. Teeth are allowed on any wrap, open cords' too.
A tooth's own load and a skip over the teeth are not modelled: a toothed
wrap holds past any ratio.

Proved by: `the_model_pages_statements_hold_on_small_scenes`,
`a_stiff_damped_cord_at_a_fine_step_runs`,
`a_wraps_side_and_a_nodes_ref_are_as_the_page_says`,
`each_class_triggers_and_just_does_not` (the wrong side's pair,
`tests/design/wrap_angle/crossed/` and `tests/design/wrap_angle/uncrossed/`,
one step either side of the margin),
`the_drawn_side_is_the_expected_turn_and_the_far_side_exceeds_it_by_twice_the_fold`,
`a_wrap_comes_off_with_its_turns_unwound`,
`a_wrap_come_off_carries_the_tension_through`,
`docs/examples/3-capstan/claims.json`, `docs/examples/5-drum/claims.json`,
`docs/examples/8-mesh/claims.json`; the belt's slip and the toothed
wrap: `every_ladder_case_holds` on `tests/cases/belt_slip` (the
torque at which a belt slips on its smaller pulley, run under and over
it), `tests/cases/belt_tensioner` (the same, its slack side held by a
loaded idler), `tests/cases/belt_hold_slip` (a belt held still while
a motor's pulley slips under it: its grip kept) and
`tests/cases/belt_ratio`,
`a_held_wrap_on_a_hinge_gives_its_joint_the_tension_difference_times_r`,
`a_toothed_wrap_holds_past_its_capstan_limit`,
`a_closed_cords_jacobian_blocks_are_their_rows_central_difference`,
`a_frictionless_belts_gauge_is_conditioned_by_the_node_drag`,
`a_belt_slipping_keeps_its_segments_rest_lengths`,
`an_open_cord_slipping_on_a_turning_wrap_runs_its_segment_out`,
`docs/examples/20-belt/claims.json` (a turntable's belt slipping under
a rising load, at its tensioner's grip); `t_1_capstan_120_0_1` (full tier),
`t_1_capstan_540_0_3` (full tier), `t_1_tackle_mu0` (full tier),
`t_1_tackle_mu0_2` (full tier), `t_1_drum_p0` (full tier),
`t_1_drum_p1_2mm` (full tier), `t_2_windings` (full tier), `t_2_pin`
(full tier), `t_1_route_events` (full tier),
`a_segment_run_out_stops_the_run_with_its_event`,
`a_damped_tail_drawn_onto_its_wrap_runs_out_by_its_span`,
`an_end_passing_its_node_beside_it_runs_out`,
`a_damped_cord_relaxing_over_a_node_runs`; a drum's static tension:
`every_ladder_case_holds` on `tests/cases/winch_stall` (a motor's
stall on a drum wound at a pitch, drawn for its lever and hung plumb at
the stall, its span leaning on the lift),
`a_drum_laid_at_a_pretension_holds_its_derived_moment` (a drum held
still, its cord laid at rest, at a pretension, and at the pretension
leaning along the axis, each the derived moment);
`a_belt_runs_on_with_a_pulley_carried_along_its_axis` (a belt's pulley on a carriage along its axis).

## Friction at a joint

A joint has friction only through its entry in `joints[]`; the
friction table alone gives a slide none. One entry for each body.

A slide's friction is Coulomb: the force along its axis is at most mu
times the normal force, plus `drag` (N). The normal force is the part
across the slide's axis of the force on the body itself: its cords'
pull, its springs' and force laws' push, its weight, its loads and
each contact's push on it (not a stop's force, nor a coupling's, a
loop's or a law's). That is a slide on
the world that carries no body; a slide that carries one, or has a
parent, is in a chain and reads its reaction, which holds the bodies it
carries (below). While the force
needed to hold the slide is under that bound it sticks; past it, it
slides and the friction is the bound, against the motion.

**A contact's push (1.23.1).** A contact with an end on the slide's
body (a presser foot, a latch, a clamp pad) pushes it with its normal
force along the contact's normal, and that push is in the normal force
above, its part across the axis, as a bumper's is. It is the contact's
normal force of the step before, as a reaction is read below: a
contact's force is solved within the step, and reading it there would
tie the friction's bound to it. Its own friction (a contact with a
`mu`) is not counted, only its normal force. At the first step the
step before is the lay, which solves no contact, so that step's bound
has no push in it: a body the push alone holds slides for that step
and sticks from the next (`tests/cases/slide_pressed`'s held block
slides one step; its place is derived in
`the_contact_pair_matches_its_bumper_twin_but_for_the_first_steps_slip`).
A screw's thread reads its contacts' push within the step instead
(since 1.27.0, the screw's paragraph below). Before
1.23.1 the push was left out: the presser's block held mu m g alone,
and slid under a pull its foot should have held.

- mu is the entry's own `mu`; without one, the friction table's for the
  body's material and its `parent`'s; with neither, zero.
- `parent` is the body it slides on: the table's other material, and
  where the reaction goes. With a slide as parent, the friction reads
  the two bodies' relative motion along the axis and pushes the parent
  back. With no parent, the world is both: the `mu` acts against the
  world and the reaction goes to it. A hinge on the world (or a driven
  body) named as `parent` is refused by `involve check` and `involve
  run` (65): "joints[i](S).parent: expected the body the slide
  slides on for its friction (a fixed body, a slide on the world, or its
  own bodies[].parent); found slide friction on S: its entry names the
  parent P, a hinge on the world that does not carry S; adjust: ...". A slide whose axis is fixed in the world cannot
  ride on a turning body, so the relative motion and the reaction's
  moment about the hinge would describe no mechanism; a slide the hinge
  carries is a body with the hinge as its `bodies[].parent`, whose joint
  takes a `drag`. Before 1.3.0 such an entry took the hinge's material
  and nothing else.
- `friction` false switches the entry's friction off.

A screw's entry is its thread's (since 1.14.0): its `mu` (or, with
none, the friction table's between the screw's material and the fixed
body its entry names as its `parent`, the nut its thread turns in; a
`parent` that moves is refused (65)), the thread's mean `radius` (half
its pitch diameter; a `mu` without one is refused (65)), and an
optional `flank_angle` alpha_n, which makes the thread's coefficient
mu_eff = mu / cos(alpha_n), the square thread's form for a thread with
flanks. Its lead angle is
`lambda = atan(pitch / (2 pi radius))` and its friction angle `phi =
atan(mu_eff)`. The thread's friction is the slide's row on the travel,
Coulomb in box form: the thread presses its flank with a normal force
N, the axial force on the body, its torque about the axis and its
acceleration's share (`cos(lambda) (m - I / r^2)` times it), all read
within the step itself, not from the step before; along the thread the
friction is at most mu_eff |N|, which on the travel is a bound of
mu_eff |N| / sin(lambda). The axial force and the torque are those of
the screw's cords, springs, force laws, joint spring, weight and loads,
and (since 1.23.1) each contact's push on it, a ram's or a load's tip
on the screw: its part along the axis in the axial force and its moment
in the torque, as a bumper's push is in both. Since 1.27.0 that push is
the contact's normal force within the step itself, as the rest of N
is: the bound moves with the contact's normal in the step's own solve
(a column on it), so the first step reads the push it makes. From
1.23.1 to 1.26.0 it was the normal force of the step before, as the
slide's still is; with a load heavy beside the screw (a ram some twenty
times the screw's own mass on its travel) that lag fed itself, each step's bound
the push of the one before and each push the bound's answer, and a
screw raising the load cycled every few steps (the tip's normal from
nothing to twice the load, the contact opening one step in four, the
thread booking a third of its work): `tests/cases/screw_contact_heavy` is
that screw, now raising its ram at the steady push W and the thread's
friction W r (tan(lambda + phi) - tan(lambda)) over r tan(lambda) on the
travel at every frame. Lowering is bounded: while the contact is closed
its push carries the ram's momentum, so the thread is a screw of mass
m + M, M the ram's mass on the travel, and past the Painleve bound below
with m + M in it, M over `M* = I (1 + mu_eff tan(lambda)) / (r^2
tan(lambda) (mu_eff - tan(lambda))) - m`, a screw lowering its ram (the
thread's friction against the push, whose net force on the travel then
points back at the ram) has no single step. The closed pair's mass on
the travel is negative there, each step's departure from the steady
push grows, and the contact closes and opens, its strikes' energy in
`balance`. How far past M* a run goes before it shows depends on the
step: a coarse step's own damping can carry the lowering through, and a
finer one cycles. At a fine step (the default's eighth, say) the step
at the thread's breakaway can have no rigid answer down to the
halving's floor, nor a regularized one; there, and only there, and not
under `strict` (which stops there, as it stops before a regularized
step, its message saying this try was withheld too), the step is
solved with the thread reading the contact's push of the step before,
as 1.26.0 read it everywhere, so the run goes on where
it would stop. Such steps are said where the other fallbacks' are: a
line of summary.md ("N steps at the halving's floor solved on a
thread's push of the step before", with the first one's time, step,
screw and contact, and whether it solved rigid or regularized; the
contact is the one pushing a screw hardest at the step before, the push
that step read, or, where none pushed there, in the step solved, never
an open contact on the screw), the
run's line on stdout ("N on a thread's push of the step before"), a
`push_lagged` event in events.csv at the first such step's end, on the
screw, its values `contact`, `h` and `how`, which the viewer marks as
it marks every event, and a `solver.push_lagged` event under
`INVOLVE_TELEMETRY` for each; a run that never reaches the floor's stop
has none of them.
Raising is not touched (the push and its friction both
resist the travel). A bumper with damping in the contact's place lowers
the same ram steady: its push is a force of the gap, so the ram's mass
is not in the thread's normal. The design check warns of a contact past
M* (its `screw` class, "The design check"). From 1.23.1 to 1.26.0 the
lagged push left the ram's mass out, and a heavy ram lowered steady at
the default step and cycled at a finer one. A stop's, a coupling's, a loop's
or a law's force is not counted. Before 1.23.1 a contact's push was
left out: a self-locking screw loaded through a contact at its tip read
the bound of its own weight alone and ran back under the load.
A drive's force on a screw whose travel an `angle` or `velocity` table
prescribes is not counted either, and that is the thread's own
mechanics, not an omission (1.27.0's record derives it from the free
body of the screw in its nut, GitHub #44): the thread holds the screw's
two motions, along the axis and about it, to one, and the table's force
is the generalized force on that one coordinate, the travel, along the
thread's own motion, square to the flank, so it presses no flank. Only
the loads and torques the screw carries do: a table-driven screw raising
its weight W at a steady speed reads N = W cos(lambda), its thread's
friction `mu_eff W / tan(lambda)` on the travel against the raise and
its drive `W (1 + mu_eff / tan(lambda))` on the travel, less than the
turned screw's `W tan(lambda + phi) / tan(lambda)` below. A motor is a
torque about the axis, whose flank share is in N: the textbook's screw
turned by a handle or a motor is that one, so a maker who wants the
textbook's raising torque drives the screw with a motor (or turns it by
a cord or a coupling), not with a table.
What follows is the textbook square thread's, a screw turned by a torque:

- raising a load W at a steady speed takes the torque W r
  tan(lambda + phi), r the `radius`, of which `W pitch / (2 pi)` lifts
  the load and the rest is the thread's friction: the raising
  efficiency is tan(lambda) / tan(lambda + phi);
- lowering it takes W r tan(phi - lambda) held against the motion. When
  lambda is at or under phi (mu_eff at least tan(lambda)) that is a
  torque the screw must be turned with, and with none it holds its
  load: the thread sticks, its friction carrying the weight's moment
  `W pitch / (2 pi)`, and a lead screw stays where its motor left it with
  the motor off (self-locking). Over phi it runs back, its weight
  turning it and whatever it drives;
- a `drag` adds a constant bound, N along the travel.

A self-locking thread with too little inertia about its axis has two
ways to slip, and no step can say which it takes (its Painleve case:
it is unique only while `mu_eff tan(lambda) |m r^2 - I| < tan(lambda)^2
m r^2 + I`); such a screw is refused (65) with
"joints[i](B).mu: expected a thread inside its Painleve bound
...; adjust: give the screw its inertia about its axis ...". A screw's travel is not
an angle, so a `noback` or a `duty_cap` on one is refused (65).

A hinge has `drag` (a constant friction torque, N m) and a thrust
bearing: with a `radius`, the bearing's torque is at most `mu` x
`radius` x the pull along the hinge's axis (its cords', weight and
loads), that pull read from the step before (`solver.thrust_lag` (1)
step). A hinge may also have a pin, its `pin_radius` (or its `pin`'s
`radius`).

**A joint's friction from its reaction (1.17.0).** For a hinge with a
pin, a hinge in a chain, or a slide in a chain, the normal force is
the joint's reaction: the force its parent, or the world, exerts on
the body through the joint (`tendon.npz`'s `reaction_force`, "The
output quantities"). It is read from the step before, as the thrust
bearing's pull is. That reaction includes the body's inertia and
everything the joint carries.
- A hinge's torque is at most `drag` + `mu` x `pin_radius` x the
  reaction across its axis + `mu` x `radius` x the reaction along it.
- A slide's force is at most `drag` + `mu` x the reaction across its
  axis.
- A hinge on the world without a pin and a slide on the world keep
  their normal force as above when they carry no body. A joint on the
  world that carries a body is in a chain ("Parents and chains"): its
  `mu` reads its reaction, which holds the bodies it carries, their
  weight and their inertia.

Reading the reaction one step late is first order in the step, as the
step itself is. On the ladder's chained pendulum it moves the swing's
drop a period by under a thousandth of the step's own error there, which
`the_lagged_pin_bound_keeps_the_pendulums_decay_and_its_steps` holds.

The friction moves the reaction it reads. On a hinge, a friction torque
moves the reaction by `M d / I_a` per N m: M is the mass of the bodies
the joint carries, d their centre's distance from the axis, and `I_a`
their inertia about it. So the lag feeds back with the gain `mu`
`pin_radius` M d / `I_a`, read at the scene's pose. A gain at or past
`solver.pin_lag_gain` (0.5) is refused (65) by `involve check` and
`involve run`: "joints[i](B).mu:
expected a pin's friction whose lag feeds back under ...; adjust: ...".

What the bound asks of a joint held by its pin's friction alone (a stiff
elbow) depends on where the carried centre hangs. Let theta be the
centre's angle from straight below the axis; the weight's moment about
the axis is then `M g d sin(theta)` and the pin's bound is about `mu`
x `pin_radius` x `M g`, so the hold takes `mu` x `pin_radius` at least
`d sin(theta)`, and the gain is then at least `M d^2 sin(theta) / I_a`.
Near hanging the hold is light, its gain small, and it runs. Held
near level, its sine near one, the gain reaches `M d^2 / I_a`, which is
past `solver.pin_lag_gain` (0.5) whenever the centre is farther from the
axis than the carried bodies' radius of gyration about their own
centre, as it is on any link: such a hold is refused. A `drag` holds a
joint there, or a motor at its stall, as `docs/examples/19-arm` holds
its arm, its pins' friction a band about the motors' hold.

A `mu` that reads the reaction is also refused (65) where an element
the reactions leave out acts across its joint. Those elements are a
coupling, a law, a runner, a twisted cord, or a friction against a body
that is not the joint's parent (`meta.reaction_omits`), and such an
element acts across a joint when some of the bodies it acts on are in
the subtree the joint carries (its body and every body beyond it) and
some are outside it. Its part across the joint is in no reaction, so
the pin's load would be short of it: "... on a model whose reactions
hold every force across a joint; found coupling:mesh ...", naming the
first such joint and the elements across it. An element with all its
bodies inside the subtree acts on it as an equal and opposite pair,
whose sum the reaction does not need, and one with all its bodies
outside acts on nothing the joint carries: neither is refused, so a
rough slide that carries a latch runs beside a gear pair elsewhere in
the machine. Before 1.23.1 any such element anywhere in the scene
refused every `mu` that reads a reaction.

A hinge's `mu` with neither a `radius` nor a pin radius is refused, and a hinge's entry
may name a `parent` only when it is the hinge's own `bodies[].parent`:
on a hinge on the world it is refused (65) with
"joints[i](B).parent: expected only the hinge's own
bodies[].parent, or no parent; found hinge friction on B: its entry
names the parent P, but the hinge is on the world (no bodies[].parent);
adjust: remove `parent`: the hinge turns against the world".

**The joints of more than one coordinate (1.19.0).** A ball, a
cylindrical joint and a universal take friction too, a row of its own
on each coordinate the friction bears on, each reading the joint's
reaction from the step before, as a pinned hinge's does:

- A ball's three rows, one on each of its turns about its parent's
  axes, each at most `drag` + `mu` x `pin_radius` x the size of the
  reaction force, all of which bears on the socket (a ball has no free
  direction of force). Its `mu` needs its `pin_radius`, the ball's; a
  `radius` is refused (65), a ball having no axis for a thrust bearing.
- A cylindrical joint's travel has a slide's row, at most `mu` x the
  reaction across its axis; its turn has a hinge's, at most `mu` x
  (`pin_radius` x the reaction across the axis + `radius` x the
  reaction along it), when its entry gives either radius. A `drag` is
  refused (65): it would be newtons on one row and newton metres on the
  other.
- A universal's two rows, one on each axis, each a hinge's about that
  axis: at most `drag` + `mu` x (`pin_radius` x the reaction across that
  axis + `radius` x the reaction along it). Its `mu` needs either
  radius, as a hinge's does.
- A free body has no joint, and any friction on one is refused (65).
  A `flank_angle`, a `noback`, a `duty_cap` or a `pin` on any of the
  three is refused (65), and so is a `parent` other than the body's own.

Each row is a box of its own, the contacts' law: a ball's friction
turning about an axis between its rows' axes can reach up to the square
root of three times the disc's bound, and a shaft that turns and slides at
once up to the square root of two times one Coulomb bound on its surface's
slip. The `mu` is the entry's own; the friction table is not read.
`meta.friction` names such a row `body:coordinate|` (`Socket:rx|`), so a
ball's three rows have three names.

When nothing free moves a joint (a drive gives its motion, and its
parent's), its friction is the slip's at the given rate (since 1.21.1):
the bound (`drag` plus `mu`'s terms) against the given motion, so a
hinge turned at a steady rate against its `drag` reads minus the drag
(with its rate's sign) in `friction`, its drive supplies it (`drive`, "Drives"), and its work is
in the energy record's `slide` and in `in` alike. The motion is still
the drive's: the friction moves nothing free. Only at a given rate of
exactly zero (a `noback` holding its joint) is it zero, the hold's
friction doing no work. Before 1.21.1 it was zero at every given rate,
and `drive` and `slide` left it out. `tendon.npz`'s `friction` holds each row's force
along its coordinate (N or N m), negative against positive motion;
`meta.friction` names the rows `body|parent`: the `parent` the entry
names for a body on the world, empty after the bar when it names none
(the world); a screw's row is the generalised force on its travel (N),
and `tendon.npz`'s `screw_torque` is that times `pitch / (2 pi)`, the
friction's torque about the axis. A chained body's row is `body|` whether or not its entry
names its `bodies[].parent`: its drag acts on its joint, against its
parent, all the same. The dissipated work is the energy record's
`slide`.

A joint inside a closed loop whose rate the loop fixes (a four-bar's
rocker when a drive turns its crank: the pin's two rows leave the
coupler and the rocker no motion of their own) takes its `drag` the
same way, since 1.21.1: its friction is the slip's at the rate the loop
moves it, minus the drag with the rocker's rate's sign, through each of
the rocker's reversals, and the drive and the pin carry it. The loop's
angles are the drag-free linkage's: the drag moves nothing the loop
fixes. A joint a loop leaves free to move (the same four-bar with no
drive) keeps its stick: it can hold. Before 1.21.1 the joint's stick
row repeated the loop's rows, so the first step took a least-norm
direction (a `loop_singular` event) and the run stopped at the rocker's
first reversal. A `mu` on a joint a loop moves is still refused
("Closed loops").

**A row whose rate the other rows fix (1.24.0).** The loop's case above
is one case of a rule the step applies to every friction row of box
form, a joint's `drag` or `mu`, a lossy coupling's loss ("Couplings")
and each of a contact's two tangent rows ("Contacts"): where the rows
that fix a rate at the step (a loop's pins and slots, a coupling seated
at a band's edge or without backlash, a contact's or a law's closed
normal, and the stuck rows of a joint or a mesh the rule kept before it)
already fix the rate the friction reads, its stick would hold that rate
a second time, so it takes the slip at that rate's sign, its bound
against the motion, and zero where the rate is at rest: within its stick
row's own reach (`|k v| < newton_tol`, k the row's `m / h`), or within
float64's floor of the rate, `solver.floor_ulps` (4) doubles of each
coordinate it reads over the step (the rows that hold a body still read
its place, so a rate at rest resolves no finer than that), or (since
1.27.0) within the rate the rows that fix it resolve: each such row's
gap read to the same floor, its found points' and its coordinates'
doubles over the step, carried onto the friction's rate through the
rows' share of it (a loop's pins and slots add no resolution of their
own, their precision being the loop's singular bound, so a rate a loop
alone fixes keeps the stick's reach and the floor). The stick's reach
shrinks with the step and the rate the fixing rows leave at rest does
not, so at a fine step the rule read that roundoff's sign and the
friction took its bound one way, nothing or its bound the other way
frame by frame (a sear's hold at a fine step,
GitHub #34, its push changing with it); judged against the fixing rows'
floor, the hold reads the same at every step. Their Newton tolerance is
not counted: a hold creeps within it with a direction, and the friction
resists that creep (a turnstile's head held on its face). The rows that
fix the rate carry the load; where they are still singular (a loop at
its dead point) the least-norm split shares it. The order is fixed: the
lossy meshes nearest the load first (a held train's split, below), then
a contact's tangent rows (since 1.27.0 those that move a closed law's
follower before the others: a stuck contact tangent may hold a rate that
a closed law holds only on the law's follower, "A law closed under a
steady load" in "Laws between joints"), then the joints', each kept
where it sticks with its force inside its bound by more than twice
`newton_tol`. A contact's tangent row neither kept nor determined at its
turn (at its bound, or slipping) is judged again once every contact's
row is: where the kept rows fix its rate it is clamped at its bound at
its force's sign if the rate is at rest and the kept rows push the same
way, and determined otherwise (since 1.27.0, where a law row is
engaged). Without an engaged law row (since 1.27.0, GitHub #37) a row at
its bound is judged again after the joints' rows too, against the rows
that fix a rate and every row kept: where they fix its rate and it is at
rest it takes its bound at its force's sign, with no stick branch, so
its stick no longer repeats the kept row's; where the kept rows push
back against it (its bound past what the load needs) it is kept in
their place, first among the contacts, and the rows it repeated are
determined, nothing at rest, the forces continuous where the kept rows'
push crosses zero; a row they do not fix keeps its box. A two-pad
gripper holds its part with one pad at its bound and the other stuck
with the rest: the pad at its bound, judged before its peer was kept,
kept its stick, and the step took a least-norm direction at nearly every
other step (838 `loop_singular` rows on #37's minimal) where the split
is the one the order and the bound give, which the run now reads with
no singular step. Judged before the joints' rows, as the law's case is,
a press's nose at its bound held its block's one rate on its stick, the
block's drag behind it went to nothing, and the stick could not hold the
load alone: the rows went round and nearly every step halved; judged
after them, the drag is kept and the nose clamped (the press takes one
least-norm direction where 1.26.0 took 596). A
pressed contact comes before the joints because it is where a mechanism
is made to hold (a brake, a latch, a clamp), a joint's drag a bearing's
loss beside it: a bicycle's wheel braked to rest with a hill on its bike
holds by its brake, each drag determined and zero at rest, where the
drag kept first could not hold the hill and the choice went round. A
contact that shares its two bodies with another (two faces of one cup, a
part handed from one face to the next) is not judged and keeps its
stick, so two faces' friction on one free body (#21's cup) stays the
fallback's ("Regularized friction"). An engaged stop counts as a row
that fixes a rate for a contact's friction (a tape dispenser's lever on
its stop with its latch), not for a joint's: a slide's `drag` held
against a stop keeps its least-norm split with the stop's force, as
before 1.24.0. Before it, each of these stuck rows repeated a rate and
the step took a least-norm direction, or stopped where the load moved: a
turnstile's head pressed on a face by one contact with a drag on the
counter its coupling turns (`tests/cases/contact_drag_held`; a hub
whose several arms press on one face body is not among them, since its
contacts share their two bodies and keep their friction's stick, so its
steps still take least-norm directions, "The step"), a tape
dispenser's lever held by its stop, its latch's normal and the latch's
stuck friction, #22's crank-rocker at its dead point under a stuck pad,
a worm turntable's worm with a drag on its table, a bicycle's wheel
braked to rest at a `newton_tol` far finer than the default, with a drag
on each of its three coordinates (the fallback took its hold). A loss
row's stick reads the train's mass (a mesh without backlash makes its
two coordinates one): any k gives the same box at a solution, but the
turntable's worm, its own inertia small beside the table's as the mesh
reflects it, read its trial by its force alone and Newton chose a stick
the train had left. What remains of the turntable is a self-locking worm
lowering a load it overhauls, which has no rigid answer at a short step
(the worm's friction grows as the mesh's force falls, a negative
inertia): the fallback takes those steps in its minimal, and its full
scene still stops ("Couplings").

Proved by: `the_model_pages_statements_hold_on_small_scenes`,
the joints of more than one coordinate:
`each_rows_bound_is_derived_from_its_scenes_constants`,
`a_weighted_shaft_holds_then_slips_past_mu_m_g` (held under mu m g,
then sliding, its rate the closed form's and its friction's work booked
as slide),
`a_ball_and_a_universal_hold_under_mu_r_m_g_and_turn_past_it`,
`friction_these_joints_cannot_take_is_refused_by_name`,
`joint_friction_rows_on_every_kind`;
`a_slides_mu_with_no_parent_acts_against_the_world`,
`a_slides_mu_without_its_parent_is_taken_by_check_and_run`,
`a_chained_joints_drag_is_taken_and_a_slide_on_it_refused`,
`a_slide_naming_a_hinge_on_the_world_as_its_parent_is_refused`,
`seated_stop_with_stuck_friction`,
`motor_noback_duty_cap_drag_thrust_as_python` (against Involve's own
recorded numbers, "Cords"),
`docs/examples/2-incline/claims.json`; the screw's thread:
`a_table_driven_screws_thread_reads_n_without_the_drives_force`
(`tests/cases/screw_lift` on a `velocity` table: its drive and its
thread's friction the derived forms at every frame, the drive under the
turned screw's),
`every_ladder_case_holds` (`tests/cases/screw_lift`, the lifting
torque, its efficiency, the rate of turn and the lift speed;
`tests/cases/screw_lock`, a screw on each side of lambda = phi, one
holding and one falling from rest),
`the_energy_balance_holds_on_every_ladder_case` (the thread's work
booked as slide),
`a_screws_thread_bound_gives_the_raising_and_lowering_torques`,
`a_screw_self_locks_at_mu_eff_tan_lambda_on_either_side`,
`a_screws_thread_row_is_its_central_difference`,
`a_screw_where_it_cannot_go_is_refused_by_name` (the Painleve bound, the
nut that moves, the noback),
the pin's friction: `every_ladder_case_holds`
(`tests/cases/pin_friction`, a hinge on the world whose pin holds it
until the motor's torque passes its weight's moment and the pin's
friction;
`tests/cases/chain_pendulum`),
`the_energy_balance_holds_on_every_ladder_case` (the pin's work booked
as slide), `a_mu_beside_a_pin_reads_the_joints_reaction`,
`the_lags_gain_is_the_carried_bodies_mu_r_p_m_c_over_i`,
`a_pins_friction_the_reaction_cannot_give_is_refused_by_name`,
`exit_65_a_pins_friction_the_reaction_cannot_give`,
`a_reaction_read_mu_is_refused_only_across_its_joints_subtree` (the issue's
two minimal scenes taken, a law from a gear to the carriage refused, a
coupling inside the subtree taken),
`exit_65_a_reaction_read_mu_only_beside_an_element_across_its_joint`
(the scenes as the issue packed them checked and run; the law across
refused by `check` and `run`),
`docs/examples/16-lead-screw/claims.json` (the platform held by its
thread's friction with the duty at zero, the friction torque the
weight's moment through the thread, and with a coarser lead running
back down);
a contact's push in the bound (since 1.23.1, GitHub #27):
`every_ladder_case_holds` (`tests/cases/slide_pressed`, a block on a
world slide pressed by a presser foot's contact, held under mu times
its weight and the foot's push and sliding past it at that friction;
`tests/cases/thread_pushed`, a self-locking screw holding a ram's
load through a contact at its tip, and a screw back-driving under its
ram with the push in its thread's N),
`the_contact_pair_matches_its_bumper_twin_but_for_the_first_steps_slip`
(each case against its twin with a bumper for each contact: the
friction rows and rates the twin's, the held block's place the twin's
plus its first step's slip derived, the screw's the twin's from the
first step),
`a_contacts_push_of_the_step_before_is_in_a_slides_and_a_threads_bound`
(the bound's push, unit by unit, on a step's evaluation);
the thread's push within the step (since 1.27.0, GitHub #35):
`every_ladder_case_holds` (`tests/cases/screw_contact_heavy`, a
motor raising a heavy ram through a contact at a screw's tip, the tip's
normal W, the thread's friction and the screw's rate the square
thread's at every frame, one close and no open),
`a_contacts_push_on_a_thread_is_a_column_on_its_normal` (the bound's
column on the contact's multiplier against its central difference and
mu_eff cot(lambda)),
`a_screw_lowering_through_a_contact_holds_inside_its_painleve_bound`
(the case's screw lowering: a ram of half M* steady at the lowering
friction and rate, the case's ram past M* opening its contact, and a
damped bumper in its place steady at the same friction),
`a_screw_lowering_past_its_bound_at_a_fine_step_runs_on_the_push_of_the_step_before`
(the case's ram and a lighter one, both past M*, lowered at the
default step's eighth past the breakaway, each with steps solved on
the push of the step before, where the run stopped without them),
`a_run_on_a_threads_push_of_the_step_before_says_it_in_summary_and_events`
(the case's ram lowered at the default step's eighth through the
binary: summary.md's line, the stdout count and one push_lagged row
in events.csv, naming the contact pushing the screw where an open one
is listed before it, and none of them on the case as it is),
`the_lagged_push_names_the_contact_pushing_the_screw_not_an_open_one_listed_first`
(the contact named is the pushing one, not an open one listed first),
`a_strict_stop_where_the_lagged_push_was_reachable_says_it_was_withheld`
(the stop under `strict` names the withheld try),
`a_screw_loaded_through_a_contact_past_its_painleve_bound_is_warned`
(the design check's WARN a part in a million over M* and none a part in
a million under);
the joints' reactions (since 1.17.0):
`every_ladder_case_holds` (`tests/cases/chain_reactions`, a two-link
chain's reactions at each hinge against its statics;
`tests/cases/world_reactions`, the reactions of bodies on the world
against their force balance; `tests/cases/chain_pendulum`, a pendulum
on a chained hinge whose pin's friction shrinks its swing by the same
amount each period; `tests/cases/pin_friction`, a pinned hinge held
until its motor passes its weight's moment and its pin's friction),
`a_chained_joints_reaction_along_its_free_direction_is_its_drive_and_friction`,
`the_lays_reactions_are_the_statics_at_the_scenes_pose`,
`a_scene_without_a_chain_or_a_pin_computes_no_reaction`,
`a_chained_run_writes_its_joints_reactions_named_by_the_meta` (the
recursion and its arrays),
`the_lagged_pin_bound_keeps_the_pendulums_decay_and_its_steps`,
`the_lags_gain_is_the_carried_bodies_mu_r_p_m_c_over_i`,
`a_pins_friction_the_reaction_cannot_give_is_refused_by_name` (the
friction that reads them),
`the_quasi_static_reactions_are_the_carried_weights_and_loads`,
`a_slides_pin_load_is_the_part_across_its_travel` (the design check's
pin load), `docs/examples/19-arm/claims.json` (a two-link
printed arm lifted by a motor at each joint: each pin's load at rest
and its peak, each pin's friction over its load, and the design
check's REFUSE on an undersized pin);
a given coordinate's friction (since 1.21.1):
`every_ladder_case_holds` (`tests/cases/drive_drag`, a hinge on a
velocity drive against its joint's drag: the drive the drag, the
friction its row, the energy's slide its work),
`a_given_coordinates_friction_is_its_rows_its_drives_and_slides_at_every_frame`
(the three at every frame after the first),
`the_energy_balance_holds_on_every_ladder_case` (the drag's work in the
energy's in and slide alike);
a drag inside a pin loop (since 1.21.1): `every_ladder_case_holds`
(`tests/cases/fourbar_drag`, a four-bar on a velocity drive with its
rocker's pivot dragged: the rocker's angle Freudenstein's root, its
friction the slip against its rate, no singular step),
`a_drag_inside_a_driven_loop_slips_at_the_loops_rate_through_a_reversal`,
`a_rate_a_loop_fixes_is_determined_and_a_free_loops_is_not`,
`a_drag_inside_an_undriven_loop_holds_it_against_a_weak_motor` (a joint
the loop leaves free keeps its stick);
a row whose rate the other rows fix (since 1.24.0):
`every_ladder_case_holds` (`tests/cases/contact_drag_held`, the turnstile's
head held by a face alone, its counter's drag nothing at rest and the
slip against its rate while the face carries the head back;
`tests/cases/contact_latch_trip`, the tape dispenser's latch, its friction nothing
where its stop and its push hold the lever; `tests/cases/dead_point_rub`,
#22's pad, nothing at the dead point and slipping at its bound as the
rocker breaks away, no step regularized; `tests/cases/coupling_brake_rest`,
the bicycle's wheel at its scene's fine Newton tolerance, its drags slipping at
their bounds while it rolls and nothing once its brake holds it, the
brake's friction the hill's through the coupling, no step regularized;
`tests/cases/determined_rest_fine_step`, #34's sear and hammer at a
fine step, the hook's friction nothing and its push the load's moment
over its lever at every frame, the hammer's rate within its normal's
floor; `tests/cases/determined_pair_at_bound`, #37's two-pad gripper,
the first pad holding the pull alone to its bound and the second the
rest, no singular step),
`a_pad_at_its_bound_beside_a_stuck_peer_takes_no_least_norm_direction`,
`a_press_with_no_law_keeps_its_box_rows` (the second judgement without
a law row after the joints': the invariant tester's scenes of presses
alone, none past its halved share at its step or a finer one),
`a_held_two_stage_coupling_train_is_held_by_the_stage_nearest_the_load`
(the held train's split, the rule's other case),
`the_contact_cases_record` (the rest band's work bounded).

## Drives

A drive (`drives[]`) acts on one body's joint; a drive on a fixed body
is refused (65) with "the body has no joint".

- `angle`: the table gives q at each time, linear between rows and held
  at its first and last values outside them (rad on a hinge, m on a
  slide). The body starts at the table's value at t zero, wherever that
  is from the scene's pose, and its cords are laid at that pose, not the
  drawn one: a cord from a driven body's tip to a post has, at the first
  frame, the length the table's first value gives it.
- `velocity`: q is the rate times t, from zero.

  A table is read straight between its rows, so its rate jumps at each
  row (a corner), as a `velocity` drive's does at t zero, and whatever
  the drive carries seated (a gear in mesh, a body on a stop, a contact
  or a law) takes that jump in one step: the seat's force there is the
  impulse over the step, the momentum change over h, larger the shorter
  the step, and a seat with play may part and meet again on it (its
  events in pairs). Nothing smooths a drive's table; rows closer
  together make each jump smaller.
- `motor` (a hinge, or a screw, which counts as one for the motor's
  line; on a slide refused with
  "drives[i](B).body: expected motor on B: a hinge, a driven hinge or a
  screw; found ...; adjust: ..."):
  a DC motor's torque line, torque = `stall_torque` x u -
  (`stall_torque` / `noload_speed`) x the joint's rate, u the duty. The
  duty is the `duty` table's value at t (linear, held at its ends), or a
  full positive duty with no table; its sign is the way the motor turns
  the joint. On a screw the torque turns it about its axis and the
  rate in the line is its rate of turn, so the motor's force on the
  travel is its torque times `2 pi / pitch` (negative for a `left`
  hand). Past `torque_limit` the torque is held at the limit. A
  motor does not give the motion: the mechanism and the motor's line
  decide it.

A joint with both an `angle` table and a `motor` follows the table to
its last time, then the motor drives it from there. The motor's line
acts under the table too: while the table runs, the motor gives its
torque at the joint's rate and duty, the table's drive supplies the rest
(its `drive`, below, is what it adds beyond the line, and `motor_torque`
on that joint reads the same net drive, not the motor's own), and the
motor's current is its line's. The whole torque the table's motion
takes is `drive` plus the line (the page says so since 1.23.1; the run
has always done it).

On a motor-driven hinge, `joints[]` adds two more:

- `duty_cap`: rows of (angle, cap out, cap in), angles increasing. The
  duty's size is capped by the joint's own angle, linear between rows
  and held at the ends: by the second column while the duty is positive,
  the third while negative.
- `noback`: a brake that acts only while the duty table reads exactly
  zero. `true` holds the joint still both ways; `1` lets it turn only
  the positive way, `-1` only the negative way. A `noback` or a
  `duty_cap` on a joint with no motor is refused (65). The hold takes the
  joint at the first step whose end reads the duty zero: a joint still
  turning then is stopped in that one step, its momentum taken as an
  impulse spread over the step (its `drive` reads `I w / h` there), as a
  stop's catch takes it, and a part it drives through friction (a roller
  pressed on it, a belt) meets that impulse through its friction alone,
  slipping where it is past the friction's bound.

A motor's `current` line ({`i0`, `i_stall`, `limit`}, amperes) gives
its current from its own torque on its line: i = `i0` + (`i_stall` -
`i0`) x |torque| / `stall_torque`, `i0` only while the duty is not zero
(the motor's own losses are drawn only while it is driven). A
`noback`'s hold is not the motor's torque: while one holds the joint the
duty is zero and the motor, at rest, gives none, so the current is zero
whatever the hold carries. `trajectory.npz`'s `motor_current` holds it
at every frame for a motor that declares one, and NaN for every other
body; at the first frame the torque reads zero, so the current is `i0`
(zero where the duty starts at zero). Two monitors judge a motor at every frame (see
"The events"): `motor_current` when the current goes over `limit`, and
`motor_stall` when, with the duty not zero, the joint has turned slower
than `stall_fraction` (a share; `scene-format.md` gives its default)
of `noload_speed` x |duty|
for `stall_window` seconds: the firmware's own stall, no encoder
progress while driven. The rate judged is the one in the motor's line:
on a screw its rate of turn, |`2 pi / pitch` x the travel's rate| in
rad/s, not the travel's m/s (since 1.23.1; 1.23.0 judged the travel's,
and a screw lifting near its no-load speed was called stalled one
window after its duty started). A motor without a `limit` is not judged for its
current, one without a `stall_window` not for a stall. A stall shorter
than a frame's interval is caught only if a frame falls in it, so a run
that must time one finely writes more frames. Before 1.3.0 the solver
read these three fields and used none of them.

What `drive` is in the outputs (`tendon.npz`'s `drive`, one column per
coordinate, and `trajectory.npz`'s `motor_torque` for a hinge): while a
table or a rate gives the motion, the force or torque (N or N m) the
drive adds to make the joint follow it, positive along q, the joint's
own friction at the given rate included (since 1.21.1: a hinge turned
at a steady rate against a `drag` reads the drag, with the sign of its
rate; "Friction at a joint"), and since 1.27.0 a contact's friction
against the slip the drive gives (a pad on its table rubbing a pressed
block, "Contacts"); with a motor
on the same joint, what it adds beyond the motor's own torque. For a
motor alone, the motor's torque, but while a `noback` holds the joint,
the torque the hold carries (the motor's own is zero then). Zero for a
joint with no drive. A drive
holding a weight up reads the weight's moment with the opposite sign.
At the first frame (t zero) `drive` is zero, as are `stop_force`,
`friction` and the energy's flows: the first frame is the laid state,
before any step is solved (see "The output quantities"). The second
frame is the first solved one; read a held drive there or later. A cord
laid at a `pretension` carries that number at the first frame, so a peak
or a least over all frames includes the laid value: take the peak from
the second frame on when the lay is not the question.

Proved by: `motor_noback_duty_cap_drag_thrust_as_python` (against
Involve's own recorded numbers, with its damped catch and its
split, "Cords"),
`a_drive_holds_a_two_link_arm_with_its_weights_moments`,
`a_motors_current_and_stall_are_its_monitors`,
`a_screws_motor_monitors_read_its_turn_rate` (a screw judged on its
rate of turn),
`a_spring_past_its_travel_is_one_event_and_one_inside_none`,
`a_no_backs_hold_draws_no_motor_current`,
`a_motor_under_a_table_drives_beside_it` (a motor's line under an
angle table, the drive the rest),
`what_a_scene_may_not_ask_for_is_refused`,
`docs/examples/4-lever/claims.json` (a motor stalled at its torque),
`docs/examples/5-drum/claims.json` and `docs/examples/6-arm/claims.json`
(angle tables, the drives' moments),
`docs/examples/7-design-check/claims.json` (a velocity drive's force);
a motor on a screw: `every_ladder_case_holds`
(`tests/cases/screw_lift`, the motor's line meeting the lifting
torque), `a_screws_generalised_mass_turn_and_thread_are_its_constants`
(the motor taken on a screw),
`docs/examples/16-lead-screw/claims.json` (the lift's speed and time
from rest, and the motor's line braking a screw that runs back);
the joint's friction in a given drive (since 1.21.1):
`every_ladder_case_holds` (`tests/cases/drive_drag`, the drive at a
steady rate the drag's),
`a_given_coordinates_friction_is_its_rows_its_drives_and_slides_at_every_frame`;
a contact's friction in a given drive (since 1.27.0):
`every_ladder_case_holds` (`tests/cases/contact_driven_slip`, the
pad's drive at a steady rate the contact's friction bound);
`a_no_backs_catch_stops_its_joint_in_one_step` (the hold's one-step catch, its drive I w / h), `a_tables_corner_is_an_impulse_through_a_seated_mesh` (a corner's impulse through a mesh, twice at half the step).

## Loads

A load (`loads[]`) is a force on a body: the table gives the
force in the world (N) at each time, linear between rows and held at its
ends, applied at `point` in the body's frame (its centre of mass when
left out). It moves the body only through its joint: on a slide, its
component along the axis; on a hinge, its moment about the axis. A load
on a fixed body does nothing, unless the body is carried, when it acts
on the joints that carry it.

Proved by: `seated_stop_with_stuck_friction`,
`a_two_link_arm_stands_at_its_static_angles`,
`a_damped_cord_coming_taut_one_segment_first_runs` (a load
table throwing a weight), `t_1_stop` (full tier).

## Stops

A stop (`stops[]`) keeps two faces from passing through each
other: `face_a` and `face_b` name `face` guides of `body_a` and `body_b`
(the first face guide of each name). Its gap is face a's unit normal (in
the world, moving with body a) dotted with face b's point less face a's
point:

- positive while open, zero touching, negative past;
- the stop's force (N) is never negative and pushes the faces apart
  along face a's normal; it is zero while the gap is open.

The solver treats face a as the whole plane through its point and face b
as its `point` alone: the faces' extents (`u0` to `u1`, `radius_out`) do
not limit where the stop acts. So put face a on the fixed part, or the
larger of the two (a buffer, a frame's pad), and face b on the moving
one, its `point` where it touches (the middle of a car's underside, a
lever's corner). A stop above a cord (a top stop over a counterweight
whose cord rises from it) would put its part on the cord's line, and the
cord would run through that part's mesh (`route_through_body` from the
first frame): set the part beside the cord's line, and face b's point
on that side of the moving part. Whether the faces really overlap where
the gap closes is the design check's `stop` finding. The two normals
must face each other at the scene's pose: their dot product at most
`solver.stop_opposed` (-0.999), else the stop is refused (65) with "the
faces do not face each other (normals not opposed)".

The stop takes no energy back: a body falling onto it stops dead, and
what it had shows in the energy record's `balance`. A stop already past
at the start is pushed open in the first step, which flings the body. A
closed stop whose gap is within `solver.gap_hold` (1e-12) m of zero
holds that gap; a loaded one in a hold whose gap drifts past it is
held within the step's resolution on its row of the band's edge, never
snapped to zero in one step (since 1.27.0, "A seated gap that drifts"
in "Laws between joints"). A gap below minus `solver.stop_past` (1e-6) m raises
`joint_past_stop`.

Face guides need a mesh on their body and the scene's `mesh_deflection`
(the start checks hold every guide to its mesh); `tendon.npz` has each
stop's `stop_gap` (m) and `stop_force` (N), named `A.face_a|B.face_b` in
`meta.stops`. A stop's touch is not an event (`joint_past_stop` fires only
past the gap's bound): the moment a stop engages is read from `stop_gap`
reaching zero or `stop_force` leaving it, to the output frame, so a run
that needs that moment finely takes a higher `scenario.output_rate`. The
design check's `plausible` class holds a body's mass to its mesh's volume:
a small box standing in for a heavy part draws a density WARN, which a
larger box or the real mass clears.

A stop is a contact without friction, and stays a stop. Since 1.15.0 a
contact (`contacts[]`, "Contacts" below) between a `face`'s
`point` on one body and a face of another is the same row with the same
gap, its sides swapped (the stop's `face_b`, its point, is the contact's
`guide_a`, and the stop's `face_a`, its plane, the contact's `guide_b`), and with a `mu` of zero it runs as the stop does, frame for frame
(`a_point_on_a_face_with_mu_0_is_the_stop`); where they differ, the stop
is the simpler of the two: its face a is the whole plane through its
point, where a contact's face ends at its extent and is met at its
border beyond it, and the stop has no friction rows. A scene keeps its
stops as written, and no stop is read as a contact, so no run of a scene
that has one moved with the contacts. A stop that should hold by
friction (a hook's tooth on a catch) or whose part slides off its face's
edge is a contact.

Proved by: `seated_stop_with_stuck_friction`,
`stop_gref_never_snaps_a_seated_gap_past_gap_hold` (a loaded stop's
drifted gap in a hold moved toward the band's edge by at most twice the
step's resolution on its row, a move the step must make),
`a_seated_gap_outside_a_hold_snaps_as_before`,
`docs/examples/4-lever/claims.json` (a stop's gap and force),
`docs/examples/9-counterweight/claims.json` (a buffer and a top stop
beside the cord),
`tests/design/stop/past`, `t_1_stop` (full tier), `t_1_step_stop` (full
tier), `faults_events_and_summary_equal_the_reference`,
`a_point_on_a_face_with_mu_0_is_the_stop` (a stop's twin).

## Contacts

A contact (`contacts[]`, since 1.15.0) is a named pair of
patches on two bodies that touch: a latch's hook on its catch, a
detent's nose in its notch, a pin in a slot with play, a lever's round
tip on a block. Contact is declared, not found: the scene names the two
guides that meet, as a cord names the guides it runs over, and parts
whose meshes meet anywhere else pass through each other
(`mechanisms.md`, "What the catalogue leaves out").

**The pairs.** `guide_a`, on `body_a`, is the convex side and `guide_b`,
on `body_b`, the surface it meets; their kinds make one of four pairs,
and any other is refused by name:

- a point on a face: `guide_a` a `face`, standing for its `point` (a
  latch's nose, a lever's corner): the stop's law, with friction;
- a cylinder on a face (a pin, a round tip, a printed beam's hook): its
  nearest line to the face's plane;
- a cylinder in a bore (a pin in a hole, a shaft in its bearing): the
  bore a whole turn, parallel to the cylinder, the clearance their radii's
  difference, the gap that clearance less the two axes' offset;
- an edge on a face (a rounded rim, a nose's fillet): a torus, or a
  straight fillet, at its nearest point to the plane.

**The gap and its normal.** The gap `g` is the least signed distance
between the two patches within their extents: positive open, zero
touching, negative past. Its unit normal points from b's surface toward
a. Where they touch is found on the two patches in closed form at every
evaluation of the step, not frozen where the step began, so a tip
rolling on a face is held at its gap at every step; the gap's row over
the bodies' coordinates is the found points' relative velocity along the
normal (the found point's own motion adds nothing to it: Danskin's
theorem). Beyond a face's extent the face is met at its border: the gap
is the distance to the border's nearest point less the patch's radius,
with no sign, so a part passing the end of a face rounds its corner and
goes on (a part a load carries past the border with no face under it in
the same plane can stop at that corner: "Where the step cannot settle
them yet"). A patch that has gone behind a face beyond its extent is held
open until it is clear of the face's plane again, so a face is never met
from behind. A point (a face's `point`, of no radius) that a load holds
on a face and a step carries past its border is let go there, since
1.24.0: a corner of no radius holds nothing, and the point,
pressed behind the plane by the load it bore, would come back under the
face's extent within a fraction of a microsecond, where the face would
read it as passing through. A step that does not converge with such a
point is split at the instant the point reaches the border, found along
the step's start rates as a law's crest is, each part one halving deeper
(the split line of `summary.md`); the point is let go at that instant and
held open while it is less than `solver.stop_past` (1e-6) m in front of
the plane, and from there on as any patch behind a face. A remainder
step that solves with the point still at the corner is taken as it
solved, the point let go only where that step does not converge. Where the
halvings cannot locate the instant, the point is let go over the whole
step that crosses. `summary.md` counts both, "N loaded points let go at
their face's border". A step that solves carrying such a point past its
border is taken as it solved (a latch's nose leaving its tooth), and a
patch with a radius rounds the corner as above.

**A free part's landing.** The design check judges a contact at the
poses of its stroke ("The design check"), and the stroke moves only what
the drives move: a body no drive prescribes (a block dropped onto a pad,
a part loose on its slide) is held at its lay through the whole stroke
(its note reads "every joint held at rest"), so where gravity or a
spring brings it is not a pose the check visits, and the check does not
solve its fall. What it judges of such a pair is where the gap would
close seen from the lay (a slide's travel by the gap over its rate): a
point that would bear beyond the face's extent there is refused at the
lay ("the patches do not meet where the gap closes"). Run past that
refusal (`--no-check`), the solver meets the face at its border as
above, so a block whose foot comes down beside a pad's edge passes the
pad's plane with no event, its gap the distance to the border.

**A pair the drives bring together.** Since 1.23.1 (GitHub #28), a pair
whose bodies are both fixed or prescribed (each by its own joint, as the
"drives move it past" rule reads them, whatever its parents), and a pair
the coordinate that closes it best at the lay is a drive's (a lug on a
free hinge carried by a prescribed shifter), is judged where the stroke
closes it: at the first pose along the stroke where the gap is within
`solver.stop_past` (1e-6) m, the finding at that time. The contact is
walked between two of the stroke's poses in the stroke's own sub-steps
(the hinges up any body's chain turning, summed, no more than
`design.hinge_substep` (0.39269908169872414) rad between two: a screw's
turn, a ball's and a free body's are not counted; the coordinates
interpolated as the routes' are), and
the pose is found between two of those where the gap passes from open to
past, or the patch from in front of the face to behind its plane beyond
its extent: a dog turning fast enough to sweep past its lug and out of
its face's extent between two of the stroke's poses, the lug never past
at either, is met where its face reaches the lug. A gap that comes
within `solver.stop_past` (1e-6) m and opens again inside one sub-step
is not seen. The run's
behind flag is carried along the stroke as the run carries it: a patch
that comes into the face's extent behind its plane is held open, its
gap jumping there from the distance to the border to past by more than
`solver.stop_past` (1e-6) m with no pose within it, so that crossing closes
nothing (the run meets no face from behind). A dog clutch's lug laid
beside its dog and carried onto it by a shifter's table before the dog
comes round is judged with the lug where the table puts it, and passes;
the same table stopping short of the dog's edge leaves the patches apart
and is refused at the lay; a lug whose patch faces away from the dog is
refused at the stroke's pose. A pair a free coordinate closes whose
bodies are not both fixed or prescribed, or one the stroke never closes
(the lug carried in behind the face among them), is judged where the
lay's linear closing puts it, as above. A
dog turned by a motor is the second kind: the stroke holds a motor's
joint at rest ("The design check"), so the dog never comes round in the
stroke and its lug laid beside it is refused at the lay as before (an
`acknowledged` entry notes it).

**The normal force.** One row a contact, the stop's:
`min(g - g_ref, gam lam) = 0`, `lam` the normal force (N). It pushes a
along the normal and b the other way, never pulls, and is zero while the
gap is open; a closed contact holds its gap within `solver.gap_hold`
(1e-12) m of zero, and a gap below minus `solver.stop_past` (1e-6) m
raises `contact_past` ("The events"). A loaded contact in a hold whose
gap drifts past `solver.gap_hold` (1e-12) m (a held mechanism's least-norm drift)
is held within the step's resolution on its row of the band's edge,
never snapped to zero in one step (since 1.27.0, "A seated gap that
drifts" in "Laws between joints").

**Its friction.** Two rows in the plane where the patches touch, in a
frame fixed in body a: the first direction the cylinder's or the edge's
axis, or the point's face's `u`, made square to the normal, the second
the normal across it. Each row's force is held within `mu lam`, on the
same step's `lam`, as a slide's friction is held within its bound
("Friction at a joint"): it sticks, the slip along it nil, inside the
bound, and slips at it, against the slip. `mu` is the contact's own,
else the friction table's for the two bodies' materials. A direction
along which no coordinate moves either body (a lever's tip along its own
axis) carries no force, and an open contact's rows carry none. A
direction along which the bodies move by their drives alone (a pad on an
angle table slid past a block that moves only across it) is a slip at a
given rate, and since 1.27.0 its row takes `mu lam` against that rate,
as a joint's friction at a given rate does ("Friction at a joint"): the
drive supplies it (`drive`, "Drives"), its work is in the energy
record's `slide` and in `in` alike, and the motion is still the drive's;
at a given rate of exactly zero (the drive holding its body still) it
carries nothing. Before 1.27.0 such a row carried nothing at any rate
(GitHub #36). The bound holds
each direction on its own, a box rather than Coulomb's circle, so where
the slip is diagonal to the two the friction's resultant can reach the
square root of two times `mu lam`: a known limit, which the ladder's
contact cases meet in two places only, each pad of a tote spun on its
four pads sliding on a circle at its box's corner and a tote whose pads
have unequal `mu` slipping for a few steps where its tray's table stops
(`tests/cases/contact_coplanar_twist/` and
`tests/cases/contact_coplanar_mixed_mu/`; every other case slips along
one direction, the other carrying nothing). The
friction's work, its force times its slip, is booked in the energy
record's `slide` ("The energy balance").

**Coplanar contacts, one patch.** Since 1.24.0 contacts on one body
pair (a fixed body counting as the world, so a part on two fixed
bodies' faces is one pair) whose normals are parallel and whose faces
are coplanar solve as one patch: one normal row and one friction pair
at the load's centre. A body on four pads has four normal rows on the
three directions a plane holds (its push and two tilts), and a band on
two coplanar faces two rows on one, so their split is not determined;
before 1.24.0 the step took the least-norm one, and where a rate step or
a handover sent one member's share through zero its row flipped and the
step did not converge (GitHub #23's tote on four pads under a tilting
table, #29's can handed from a shelf to a coplanar plate). The members
are found at each step's start: normals parallel within
`solver.gap_hold` (1e-12) m over the patch's reach (the farthest
member's point from the first's, at least `solver.stop_past` (1e-6) m:
two normals that far apart part their planes by no gap the model
measures across the patch), face b's points on one plane within
`solver.gap_hold` (1e-12) m, their gaps within `solver.stop_past` (1e-6)
m of each other, and the gaps on one plane of body a (each combination
the plane does not see within twice `solver.gap_hold` (1e-12) m). Over the members
the step writes one normal row on their mean gap, `min(G - G_ref, gam
lam)` as every contact's, engaged where the lowest member touches, and
two rows holding the patch's tilts while it is engaged, whose forces
are the moments that put the load's centre where it is (points within
`solver.stop_past` (1e-6) m of each other are one point, with no tilt
there); the members carry the least-norm split of that load, written as
rows rather than left to a singular pivot. The friction is one pair at
the load's centre and, where the members' points spread, a twist about
the normal: the members' own boxes (each `mu lam` of its own, along its
own face's tangents) allow the patch the pair's total within the sum
of the members' `mu lam` along each direction and, at that total, a
twist between the two extremes
those boxes give it, exactly (the box holds each direction on its own,
so each extreme is the members raised to their bounds in the order of
their arms). While the patch sticks (the stick's trial, the pair's rate
at the load's centre and the twist's spin, each at its row's stiffness,
within that set) its rows hold the three rates the plane leaves, three
rows on three rates where the members' own stuck rows were twice their
number, and each member carries its share: its own `mu lam` times one
rigid field over the patch, the split that puts every member at its
bound when the pair is at its own (so with equal `mu` each member's
share of the load), drawn toward a split within every member's box as
far as needed where pads of unequal `mu` ask a twist of some. Once the
trial leaves that set the patch slides, and each member's rows are its
own contact's, its force against its own slip as before 1.24.0, the box
law's answer to a slide and a turn together (a tote spun on its four
pads: each at its box's corner, their moment `sum mu lam (|r_x| +
|r_y|)` about its centre); a patch whose members meet at one point (a
band on two faces) has no twist, its pair a box on each direction and
each member `mu lam` of its own over their sum of the total. The set is
read along the first member's tangents; a member whose face's `u` turns
its tangents from those by an angle `theta` has there the largest box
inside its own, `mu lam / (|cos theta| + |sin theta|)` (its own at a
quarter turn, `1/sqrt(2)` of it at 45 degrees), so the patch's split
keeps it within its own box along its own tangents, and where that
smaller set refuses the stick (or the trial of a patch at one point
leaves it) each member's rows are its own contact's, each its own box,
as before 1.24.0. A patch whose pair or twist the drives alone move (a
block on three or four tips on a pad its table slides past it, the
block free only across the plate) slides at that given rate since
1.27.0: each member's rows are its own contact's, each `mu lam` of its
own against its own given slip ("Its friction" above), and a tilt of
the patch no free coordinate turns takes the step's compliance for a
row with no column, not one read from its weights' roundoff, so the
patch is not solved again for a gap's last doubles. In the regularized step each
member takes its own smooth law. Each member's
own `contact_friction` is its share. After the step the patch is kept where its members still meet those
conditions and the load's centre lies within `solver.stop_past` (1e-6) m
of the members' hull; otherwise the step is solved again with each
contact its own rows (a body tipping about an edge of its pads, as #23's
tote does for two steps when its table's rate steps up, the tray
dropping away faster than the tote falls, before it lands flat again). A contact past its
face's border whose patch, the same guide of the same body (on any
pair since 1.27.0, "A handover between faces" below), is over another
contact's coplanar face (their normals within
`solver.gap_hold` (1e-12) m over `solver.stop_past` (1e-6) m, their
planes within `solver.stop_past` (1e-6) m) is held open for the step: its gap, the distance
to the border less the patch's radius, is never under the other's, so
the border's corner adds no row (#29's can rolls onto the plate held by
the shelf, the two one patch where the faces overlap, and onto the
plate alone past the shelf's end). Each step solved again is counted,
in `summary.md` and on the run's line on stdout (`outputs.md`), and is a
`solver.patch` event under `INVOLVE_TELEMETRY`. A tote on
four pads under a couple below its pads' friction torque stays still
(`tests/cases/contact_coplanar_twist/`), and pads of unequal `mu` each
stay within their own box while their tote rides a tilting tray
(`tests/cases/contact_coplanar_mixed_mu/`), as they do with one
pad's frame turned 45 degrees from the others'
(`tests/cases/contact_coplanar_frames/`).

**A handover between faces.** A part's patch passing from one face to
another laid in the same plane (their normals within `solver.gap_hold`
(1e-12) m over `solver.stop_past` (1e-6) m, their planes within
`solver.stop_past` (1e-6) m) is handed over: a can rolled from a shelf
onto a plate laid flush with it, or onto a trap door's plate hinged
under it. Where the two faces are on one body pair they are one patch
over the overlap (above), the load shared. Since 1.27.0 they may be on
any two bodies, the second on a body that moves apart from the first's
(GitHub #29's trap door on its hinge, #25's plate). Over the overlap
the face that carries the part keeps its rows and the other is held
open: a door's hinge under its plate puts its row and the shelf's on
one line at the border, and its seat yields to any share it would take,
so the rigid face carries all of it. The step that carries the patch's
core past the carrying face's border is solved again with that face let
go and the other engaged, so the load moves in the step of the crossing,
and the face let go is held open while its corner stands in the part.
A patch past the arriving face's border, with the other face under it,
holds that face open too, so the arriving face's border is never met by
grazing on a loaded line (1.26.0 stopped there, #29's can just short of
the plate's back border).

The two faces must meet or overlap: the arriving face's border at or
behind the leaving face's, to within `solver.stop_past` (1e-6) m. Faces
parted by more leave a gap whose two corners the patch must round, and
the run can stop there with "the step does not converge"
(a gap of 10 micrometres stops, between the step where the band's line
reaches the shelf's border and the one where it reaches the plate's;
#29's re-cut ran with gaps up to 6 micrometres and stopped from 7,
its can at 0.125 m/s). The design check warns of faces parted by more
than `solver.stop_past` (1e-6) m at the lay (`contacts A|B: handover`, "The
design check"), and of none that meet. A face laid
within `solver.stop_past` (1e-6) m of the other's plane, above it or
below, is read as coplanar: a part handed down onto a face below drops
that far as the other lets it go, and a face above stands its border's
corner that far into the part until the part's core is over it (#25's
plate, 3.955e-10 m under its shelf from numbers written to nine digits,
is handed over, and its run goes to its end). A face further off the
plane is not a handover: a part carried down off the leaving face's
border, or up against the arriving face's, can stop at the corner
("Where the step cannot settle them yet").

**What it does not do.** It takes no energy back: a contact closing on a
moving part stops it as a stop does, and what the part had shows in the
balance. A contact's bodies may be on any joint: one coordinate, a
chain of them, or (since 1.19.0) a joint of more than one coordinate, a
free body among them, whose rows read its columns ("Every element on a
joint of more than one coordinate"). 1.23.1 runs a contact on each of
them; what it does not yet run is a configuration the rigid step cannot
settle, stopping with "the step does not converge" and the row it
failed on named: those named below ("Where the step cannot settle them
yet") and a loop laid at a dead point with a contact's friction on it
("Closed loops"), each of which 1.23.1's design check warned of at the lay.
Since 1.24.0 the regularized step ("The step") finishes two of them,
a law's holding face past the jam angle reached with speed (#19's
ratchet) and a free body on two friction faces of a moving part (#21's
cup), and the rigid step settles a third, the loop at its dead point
with a contact's friction (#22's crank-rocker: the pad's tangent rows
read a rate the loop and its normal fix, "A row whose rate the other
rows fix" in "Friction at a joint"), and its WARN is retired; and the
rigid step settles the last two, four coplanar pads (#23's tote) and a
handover between coplanar faces (#29's can), as one patch (above). A cylinder or an edge given over part of a turn (`a0`, `a1`) is
met at its range's nearer end where its nearest point lies outside the
range, but beyond a face's border the gap reads the whole cylinder's
radius: such a patch must not pass a face's border while its nearest
point lies outside its range (Newton does not converge there). A hook seated on a stop and stuck at its tooth is held in two
ways at once: since 1.24.0 the tooth's friction, whose rate the stop
and the tooth's normal fix, is the slip at that rate's sign and nothing
at rest, the stop and the normal carrying the hold. Where two stuck rows
still hold one motion and no row fixes it besides, the split between
them is not determined, and the step takes the least-norm one (as a
held train's, "Couplings"; the hook's before 1.24.0); the totals are. So is a body on three or more pads with friction where its pads
are not one patch at the step: three pads' normal forces are
determinate (they hold a plane's force and two moments), but their
stuck friction rows hold the body's motion along the plane several
times over, so the split of the friction among the pads is the step's
least-norm one at each step it sticks, each counted among `involve
run`'s least-norm directions, and after a catch a pad's share is where
that step left it. The design fixture `contact/coplanar_three`'s tote,
its centre of mass over the diagonal of its three pads, rocks about
that diagonal once its tray tilts, the load's centre past the pads'
hull, so its steps are solved pad by pad and count hundreds of
least-norm directions over its run (and none on frictionless pads). On
a patch that holds, the friction is its one pair, split by the members'
shares of the pair and the twist, each within its own box. The
friction's total and the body's motion are determinate; a pad's own
`contact_friction` is one admissible split.

**Where the step cannot settle them yet.** Five configurations of
contacts, and of a law's contact, have no rigid answer the step can
always find, and a run of them may stop with "the step does not
converge" (GitHub #19, #21, #23, #29 and, since 1.27.0, #44's cam and
seat). Since 1.24.0 the regularized step ("The step") finishes the
first two, #19's jam and #21's cup, and
the patch ("Coplanar contacts, one patch") settles the third and
fourth rigidly where their contacts are on one body pair (#23's tote on
its tray, #29's can on two fixed faces: their minimal scenes run, and
#29's with the can started 88 mm further back too); since 1.27.0 the
step settles a handover between faces of two bodies that move apart
too (#29's trap door on its hinge and #25's plate, "A handover between
faces"), and the fourth's WARN is left for what it does not settle. What
still stops there: two faces parted in their plane by a gap of more than
`solver.stop_past` (1e-6) m ("A handover between faces"), which the
fourth WARN names; a part a load carries past a face's border with no
face under it in the same plane, which rounds the border's corner
toward nothing and can stop there, an older limit (1.26.0's too) no WARN
names: #29's re-cut with its trap's contact taken out, or its plate laid
ten times `solver.stop_past` (1e-6) m below the shelf, stops at the shelf's corner
(0.128002 s, a step after the crossing, on the shelf's contact row),
and its plate laid ten times `solver.stop_past` (1e-6) m above the shelf is a step the
can strikes and stops at (0.106870 s, on the trap's friction row,
before the shelf's border); and, after the handover, a part rolling on a
door whose seat yields under it, which can stop from some starts and
not from others (#29's re-cut, started from other places along its
shelf, stopped from some on the door's row after the handover or as the
door swung open, and ran from the rest: a limit of the door's own rows,
recorded with the starts in 1.27.0's record, not of the handover).
The design check names each of the five at the lay, a
WARN in the `stop` class (the laws' in the `law` class), and none says
whether the run will meet it; since 1.24.0 each says what the
regularized fallback does there and names `solver.strict`
("The design check", "The WARNs at the lay that name `strict`"):

- *A holding face past the jam angle, with friction, that `body_a` can
  reach with speed* (region `law NAME: holding jam`): a law's face that
  no drive pushes up, at or past the jam angle `90 deg - atan(mu)`, with friction, on
  a `body_a` no angle table or velocity prescribes, so a load, a cord or
  a motor can turn it into the face. Stopping a part that arrives there
  with speed takes an impulse, and the step's friction is a force on the
  same step's normal (the Painleve jam, "Laws between joints"). The
  triage's way round it: bring `body_a` to the face slowly (#19's
  minimal with its load ramped in over 0.02 s ran), or no friction at the
  point, the return holding the follower. Since 1.24.0 the `soft_jam`
  case holds on its scene: the regularized step stops #19's wheel at the
  knot and its pawl at the table's value, each within the creep bound
  (`tests/cases/soft_jam/`). Each variant of that scene in
  `the_jam_holds_across_its_loads_friction_and_grids` holds at the load,
  the face's friction and the frame rate it names, each a run an earlier
  rule for the knot's friction stopped. The hold depends on the phase at
  which the wheel arrives at the knot, so the variants say nothing of a
  load or a friction they do not name.
- *A free body on two or more friction faces of a moving part* (region
  `contacts A|B: friction faces`): a free body seated at the lay (its
  gap within `solver.stop_past` (1e-6) m) on two or more of one part's
  guides, each contact with friction, the part on a joint or carried by
  one. As the part moves the faces trade the body's load, each face's
  friction sticking or slipping on its own rows, and the states can flip
  from one iterate to the next. Four pads on one face are one face (the
  next rule's case). The way round it: friction on one face alone (#21's
  cup with its wall frictionless ran).
- *Four or more coplanar contacts between two bodies* (region `contacts
  A|B|C|D: coplanar`): face contacts between the same two bodies whose
  normals are within `COPLANAR_ANGLE` (1e-6 rad, a scene's seven digits
  of an angle near a radian) and whose found points lie within
  `COPLANAR_OFFSET`, which is `solver.stop_past` (1e-6) m, of one plane,
  their gaps within it of each other. The plane's contacts hold three
  directions, its normal force and two moments, so a fourth normal row
  is one the others fix, the split among them is the step's least-norm
  one, and a pad whose share passes through zero flips its row (without
  friction too). The way round it: three pads (#23's tote on three of its
  four ran). Since 1.24.0 a set the step solves as one patch is not
  warned (#23's tote is not): the WARN is left for a set the patch's
  tighter tolerances leave apart (normals within `COPLANAR_ANGLE` but not
  within the patch's, a pad off its body's plane, or contacts written
  each way round between the two bodies).
- *A handover across a gap* (region `contacts A|B: handover`): one
  patch (the same `body_a` and `guide_a`) in contact with two faces whose
  normals are within `COPLANAR_ANGLE` and whose planes are within
  `COPLANAR_OFFSET`, a part handed from a shelf to a flap laid flush with
  it, whose two rectangles are parted in their plane at the lay by more
  than `solver.stop_past` (1e-6) m (the least distance between them, so
  the narrowest gap the patch can cross). Until 1.24.0 the second face
  closed by grazing at the first's border along the first's normal and
  the step did not converge, and the WARN named every such pair; 1.24.0's
  step took the handover where the two faces were on one body pair, and
  since 1.27.0 it takes it on any pair where the faces meet or overlap
  ("A handover between faces"), so the WARN names only faces parted by a
  gap: the patch rounds the leaving face's corner toward a face not yet
  under it, and the step may stop there. Its line is the resolution, not
  the step's measured one:
  #29's re-cut ran with gaps up to 6 micrometres and stopped from 7,
  its can at 0.125 m/s, so a gap between is warned and may run. An
  annulus face is not judged. The way
  round it: lay the arriving face's border at or behind the leaving
  face's (#25's faces, overlapping as laid, run). The triage's older ways
  round a handover are no longer needed: tilting the second face so the
  two planes cross inside both extents
  (#29's plate turned 1e-4 rad to cross the shelf 0.2 mm before its
  border ran), or no friction on either contact.
- *A law and a contact both closed on one coordinate at the lay* (region
  `law NAME|contact CONTACT: both closed`, since 1.27.0): a law whose gap
  at the lay is within `solver.stop_past` (1e-6) in its follower's unit,
  beside a contact whose gap is within it too and whose normal moves the
  law's follower coordinate: a cam holding a gate on its seat where the
  seat is a contact. Two normal rows then hold one coordinate, one fixed
  by the other, so their split is the step's least-norm one and a row
  whose share passes through zero flips its branch; the regularized
  fallback leaves normal rows rigid, so it cannot take that stall
  (#44's cam dispenser stopped in its first step on 1.25.0, both of its
  attempts' worst rows the law's and the contact's). Whether a given lay
  stops is not judged: the design fixture `tests/design/law/closed_beside`
  (a hinged gate on its seat, the law and the contact both with friction)
  runs to its end, at the cost of a rescue, more halvings and ten times
  or more the least-norm directions of its peer
  `tests/design/law/closed_beside_open`, the seat laid twice
  `solver.stop_past` (1e-6) m below the gate, which is not warned. The
  way round it: one of the two holds the follower at the lay, a clearance
  under the seat (#44's scene kept a millimetre) or the law's table clear
  of the follower where the seat holds it.

**What it writes.** `tendon.npz`'s `contact_normal` (N),
`contact_friction` (N, the friction on body a as a world vector),
`contact_gap` (m) and `contact_point` (m, the found point, in the world),
named by `meta.contacts`, only in a run with one; the events
`contact_close`, `contact_open` and `contact_past` ("The events"); and
the design check judges each pair in the `stop` class ("The design
check"). Refused by name, besides a pair not in the four: two guides of
one body, a guide not of the kind its side needs, a bore not a whole
turn, not parallel to its pin or without clearance, a `mu` past its
bound, and a pin a joint of its bodies would tilt in its bore.

Proved by: `tests/cases/contact_lever_hold/`,
`tests/cases/contact_dog_catch/` (GitHub #28's dog clutch,
its normal row closing on a heavy output coarser than the tolerance),
`tests/cases/soft_cup/` and `tests/cases/soft_jam/` (#21's cup and #19's jam, run through their regularized steps),
`tests/cases/dead_point_rub/`, `tests/cases/contact_drag_held/`,
`tests/cases/contact_latch_trip/` and `tests/cases/coupling_brake_rest/` (#22's crank-rocker, the turnstile's head, the tape dispenser's latch and the
braked bicycle wheel, each a contact's friction whose rate the other rows fix or
that holds the rate its drags then read, rigid through),
`tests/cases/contact_coplanar_four/` and
`tests/cases/contact_coplanar_handover/` (#23's tote on four
coplanar pads under a tilting table and #29's can handed from a shelf to
a coplanar plate, each one patch, its least-norm split and its friction
at the load's centre against the closed form),
`tests/cases/contact_handover_hinged/` (#29's full scene re-cut, its
trap door on its hinge: the shelf carrying the can alone over the
overlap, the door engaged and the shelf let go in the frame of the
crossing), `a_hinged_handover_runs_where_its_faces_meet_and_stops_across_a_gap`
(the faces overlapping, meeting and parted by the drawn resolution, the
plate laid above, below and turned within the coplanar tolerance, each
running, and a gap ten times as wide stopping between the two borders;
the plate laid ten times the resolution below the shelf, or taken out,
stopping at the shelf's corner, and laid that far above, stopping where
the can strikes it),
`the_handover_rule_warns_where_the_ladder_case_stops_and_not_where_it_runs`
(the design check's handover WARN on the same variants: the gaps that
stop warned, the runs not),
`a_law_and_a_contact_closed_together_are_warned_and_their_peer_is_not`
(a law and a contact both closed on a gate at the lay: warned, and its
step's least-norm directions and halvings against its open peer's),
`tests/cases/contact_coplanar_twist/` and
`tests/cases/contact_coplanar_mixed_mu/` (a
tote held by its pads' twist under one couple and spun under a larger,
each pad then at its box's corner and their moment the box law's, and
pads of unequal `mu` each within its own box under a tilting tray),
`tests/cases/contact_coplanar_frames/` (those pads
with one pad's frame turned 45 degrees, each within its own box along its
own tangents),
`tests/cases/contact_border_drop/` (a pin carried past its
ramp's top border, let go at the crossing and at its spring's rest),
`four_coplanar_pads_have_a_mean_two_tilts_and_one_null_mode`,
`two_members_at_one_point_have_the_mean_and_one_null_mode`,
`the_hull_holds_its_corners_and_its_inside_and_refuses_past_its_margin`,
`the_parallel_tolerance_is_the_held_gap_over_the_reach` (the patch's
modes, hull and tolerance),
`the_split_keeps_every_member_in_its_box_where_the_mu_differ`,
`equal_mu_splits_a_pull_by_the_loads`, `the_twist_range_is_the_box_laws`,
`the_fits_columns_are_its_central_difference` (the friction's split and
the twist's range), `the_coplanar_pads_and_the_handover_run_and_are_not_warned`
(the two minimals run, unwarned),
`a_stop_that_does_not_converge_names_its_worst_row` (a self-locking
worm overhauled by its load, both attempts named),
`tests/cases/contact_lever_drag/`, `tests/cases/contact_pin_slot/`,
`tests/cases/contact_journal/`, `tests/cases/contact_latch/`,
`tests/cases/contact_detent/`, `tests/cases/contact_snap/` (the
ladder's cases, each against its closed form), `every_ladder_case_holds`,
`a_point_on_a_face_reads_the_plane_inside_and_the_border_beyond`,
`a_cylinder_on_a_face_is_y0s_worked_number_and_the_brute_forces`,
`a_cylinders_range_clamps`, `a_cylinder_in_a_bore_is_y0s_worked_number`,
`an_edge_on_a_face_is_y0s_worked_number_and_the_brute_forces` (the four
pairs' gaps and points),
`a_point_on_a_faces_gap_and_row_are_its_closed_form_and_central_difference`,
`a_cylinder_on_a_faces_gap_and_row_are_its_closed_form_and_central_difference`,
`a_cylinder_in_a_bores_gap_and_row_are_its_closed_form_and_central_difference`,
`an_edge_on_a_faces_gap_and_row_are_its_closed_form_and_central_difference`,
`a_point_on_a_face_with_mu_0_is_the_stop`,
`a_pin_its_joint_would_tilt_is_refused_by_name`,
`tests/design/contact/beside` and `tests/design/contact/on_edge` (a
free part's landing: a slide no drive moves, held at its lay, its point
refused at the lay just beyond the face's extent and passed just inside
it), `a_pair_the_drives_close_is_judged_where_the_stroke_closes_it` and
the fixture pair `tests/design/contact/dog_carried_in` and
`tests/design/contact/dog_carried_short` (a pair the drives bring
together: GitHub #28's minimal, passed where the stroke closes it, and
its table stopping short, refused), with `tests/design/contact/dog_laid_in`
(the lug laid on the dog, passed as the minimal is),
`tests/design/contact/dog_carried_away` (the lug facing away, refused at
the stroke's pose),
`a_lug_carried_in_behind_the_face_is_held_open_by_the_flag`,
`a_dog_that_sweeps_past_between_two_poses_is_judged_where_it_closes`,
`a_face_that_passes_the_lug_beyond_its_extent_sets_the_flag_at_the_jump`,
`a_pair_of_prescribed_bodies_is_judged_on_the_stroke_whatever_its_closer`,
`a_lug_carried_in_facing_away_is_refused_at_the_stroke_pose`,
`the_friction_rows_blocks_are_their_central_difference`,
`a_planar_pairs_out_of_plane_row_is_null`,
`a_contacts_mu_is_its_own_or_the_tables`,
`a_contacts_friction_is_booked_as_slide`, `the_contact_cases_record`
(the contacts' friction), `a_contact_adds_its_arrays`,
`docs/examples/17-latch/claims.json` (a latch's holding force and release
torque), `the_latchs_hold_release_and_open_lid_are_derived_from_its_scene`; where
the step cannot settle them yet:
`each_several_contacts_warn_names_its_minimal_and_not_its_twin`,
`the_coplanar_thresholds_are_straddled_by_their_constants`,
`each_clean_twin_is_its_warned_scene_with_the_triages_one_change`,
`a_holding_face_a_free_body_a_can_reach_is_warned_in_the_notes_place`,
`the_contacts_limits_quote_the_coplanar_constants`, and the fixture
pairs, each the triage's minimal and the twin it ran,
`tests/design/law/holding_jam` and `tests/design/law/holding_jam_mu0`,
`tests/design/contact/friction_faces` and
`tests/design/contact/friction_face_one`,
`tests/design/contact/coplanar_four` and
`tests/design/contact/coplanar_three`, `tests/design/contact/handover`
and `tests/design/contact/handover_tilted`;
`a_body_on_three_friction_pads_takes_least_norm_steps` (three pads with friction, the split least-norm), `contacts_normal_and_the_two_friction_rows_on_every_kind` (a contact's rows on a body of each kind, a free body's among them),
`tests/cases/law_seated_drift/` and `tests/cases/law_open_reach_halved/`
(GitHub #38's lock: the block's contact, loaded on a held plug, its gap
drifting past the held band with no step regularized and held within
the band plus the step's resolution on the pin's row),
`contact_gref_never_snaps_a_seated_gap_past_gap_hold` (a loaded
contact's drifted gap moved toward the band's edge by at most twice the
step's resolution on its row),
`tests/cases/contact_touch_no_load/` (GitHub #42's pad touching a
block under no load: its close judged against the engaged row's zero,
"The events"), `tests/cases/contact_driven_slip/` (GitHub #36's pad
on its drive under a pressed block: the friction at its bound against
the drive's slip, the drive supplying it and the energy's slide its work
at every frame),
`a_tangent_on_a_given_rate_slips_at_its_bound_against_the_drive`,
`a_tangent_on_a_given_rate_of_zero_carries_nothing`,
`a_tangent_on_a_given_rate_is_live_in_the_soft_mode`,
`a_given_rate_reads_the_prescribed_columns_alone` (the row on a given
rate, held still, regularized, and its rate read over the drives'
columns alone), `a_patch_on_a_given_rate_slides_at_its_members_bounds`
(the block on two, three and four coplanar tips on the driven pad: one
patch, its friction mu lam in all, the energy's slide its work, no step
solved again) and `a_patch_on_a_given_spin_slides_at_its_members_bounds`
(the four tips on a pad turned about the plate's normal: each tip at its
box's corner against its own slip, the drive supplying their moment).

## Laws between joints

A law (`laws[]`, since 1.16.0) is a one-sided relation between
two bodies' joint coordinates, given as a table: a cam's lift against
its angle, a ratchet's pawl against its wheel, a detent wheel's notch, a
wedge's incline under its follower. The table is the part: its shape is
not read from a mesh or met by one, so a cam drawn as rows of (angle,
lift) runs from those rows (`scene-format.md`, "laws[]"), and
`docs/examples/18-cam/` is a cam and a ratchet on one shaft.

**The table.** `profile`'s rows are (q_a, f): q_a `body_a`'s coordinate
(the cam, the wheel) and f the bound on `body_b`'s (the follower, the
pawl), each in its body's unit (rad on a hinge, m on a slide), q_a
strictly increasing. Between rows f is read straight (`interp`
`"linear"`, the default) or as the cubic spline through the rows
(`"spline"`): natural, with no curvature at its ends, without a
`period`, and periodic with one, so that f, f' and f'' are continuous at
every row and, with a period, across the seam where the table repeats.
A spline's f'' is linear between rows, so its extremes are at rows. Past
the ends of a table without a period, its end piece's line goes on. A
`period` repeats the table along q_a: it is the rows' span, and the
table closes under it, its last row's f its first's; q_a is wrapped into
the span to its own double, so a wheel turned many times reads its tooth
as finely as on its first turn. A tooth's face is rows of finite slope,
not a drop. A linear table's row is a corner only where its two pieces'
slopes differ by more than roundoff, `KNOT_SLOPE_ROUNDOFF` of the larger
slope (`crates/tendon/src/law.rs`): rows written to a dozen
digits along one straight face, a periodic table's seam in the middle of
a face among them, are one line, as rows exactly in line always were. A
seam read as a corner gave its face a second row a hair under the table,
and the step stopped where the wheel struck it.

**The law and its force.** With `s = 1` for `">="` and `s = -1` for
`"<="`, the gap `g = s (q_b - f(q_a))` is held at or above zero by one row, the
stop's: `min(g - g_ref, gam lam) = 0`, `lam` the law's multiplier, never
negative. It is zero while the follower is off its table (the law
open), and holds g within `solver.gap_hold` (1e-12) of zero while the
follower rides it (closed; since 1.27.0, at its last gap in a cycle of
stuck rows, "A law closed under a steady load", and a loaded gap past
the band held within the step's resolution of the band's edge, "A
seated gap that drifts"), to the step's reach on
the row past the band (`newton_tol` times its row's own scale, h squared over the
follower's mass since 1.24.0, or for a law with friction over the
heavier of its two coordinates' masses since 1.27.0, "The step": Newton
takes the row at a
residual under `newton_tol`), so a law with its
load on it is closed at any gap within that reach ("The events",
`law_open`). With friction the heavier, not the follower's: a pawl lifted
off a tooth whose face is past its jam angle re-catches that face, and
on the light pawl's mass the row was too soft beside its own friction
row: Newton's line search would not take the catch, and the row read a
gap its lever was opening as still closed (GitHub #32's recliner,
`law_pawl_recatch`). Between a turn and a shift the two masses are
compared as they stand, kg m^2 against kg, as reading a's mass where the
step gives b already did: the row's gap is in b's unit and a's mass is
not scaled into it. It acts on the two coordinates as a pair:
`s lam` on b's, the push that keeps the follower on its side (N on a
slide, N m on a hinge), and `-s f'(q_a) lam` on a's, the same push
through the table's slope (a cam's torque against its drive, a wheel's
hold against its load). Each coordinate is its joint's own, relative to
its parent ("Parents and chains"): a follower on a slide an arm carries
reads its travel along the arm, and the law's push acts in that joint,
on the follower and back on the arm, so the arm's coordinate feels it
through the chain as it feels its child's weight. Without friction it does no work: closed, the
two coordinates move along the table, where `q_b' = f' q_a'`, and the
pair's power `s lam (q_b' - f' q_a')` is zero. A gap below minus
`solver.stop_past` (1e-6), in b's unit, raises `law_past` ("The
events").

**A tooth's foot.** Where a face meets the next tooth's back the table
has a corner the follower can sit in with both faces touching (a pawl
seated at its wheel's foot). The law holds it there with two rows, one
each face's line, each with its own multiplier: `law_force` is their
sum, and `law_reaction` takes each through its own face's slope, so a
seated pawl holds its wheel's load whatever share each face carries. A
spline has no corner and one row. A step whose q_a would pass a whole
piece of the table below a corner (a wheel turned past a tooth within
one step, its pawl never meeting the face) is halved, and at the
halvings' floor the run stops naming the law; a step that carries q_a
over a crest and ends with the follower on the next face, below whose
line it started, is split at the crest, so the follower lands where the
face meets it and not a step later. A step that carries q_a over one
crest with the follower below it, the step's own motion carrying the
follower into the line of the face it started on (a wheel driven onto
a pawl or pallet its drive is still lowering, struck on the face at the
follower's height), is halved as well: the face's line has no row past
the crest, so the step taken whole would hold the follower on the next
tooth's back and throw the wheel on. Halved, the face stops the wheel
where it meets the follower, and at the halvings' floor the run stops
naming the law. A follower riding its own face or back over the crest,
or lifted clear of it, is not halved.

**Lift-off.** Nothing holds the follower on its table but its return:
its weight, a spring, a load. On the table its acceleration is
`f'' w^2 + f' a` (w and a the rate and acceleration of q_a), and the
law pushes with what that takes beyond the return; it opens where the
push would have to pull. At a cam's nose f' is zero, so whatever the
drive does there the follower leaves the cam once `m |f''| w^2` passes
the return F, at `w* = sqrt(F / (m |f''|))`, f'' the table's (a
spline's, not the curve its rows were sampled from). The design check
warns of it at a drive's rate ("The design check"). An open law lands
again where the follower meets its table: the landing stops the
follower's motion into the table as a stop's catch does, and takes its
energy with it.

**Its friction.** A law with a `point` (a point of `body_b` in its
frame: a knife edge, a roller's centre, a pawl's tip) has a contact
there. `mu` is the law's own, else the friction table's for the two
bodies' materials; a `mu` without a `point` is refused. The point
slides over `body_a`'s surface along `t = f' e - u` (e its motion per
unit q_b, u `body_a`'s surface's motion there per unit q_a), and the
contact's normal force is `lam |t| / |e x u|`. The friction is one force
along t, held within `mu` times that normal force on the same step's
`lam`, as a slide's friction is held within its bound ("Friction at a
joint"): it sticks inside the bound and slips at it, against the slip.
Seated at a tooth's foot, the two faces lock the pair and the friction
carries nothing. A law with friction whose point has no normal at the
scene's pose (b's motion there along a's surface's) is refused at its
`point`. Two hinges on one axis (a freewheel, or a one-way clutch
written as a law between the two turns) have no such point: wherever it
is, both motions there are round the shared axis, so a law with friction
between them is refused at any `point`. Such a clutch is a law without
friction, and the drag it slips with is a `drag` on `body_b`'s joint
(`joints[]`), which acts on its turn relative to its parent: so
parent `body_b` on `body_a` (`parent` in its body entry) for the drag to
act on the slip between them; on a hinge on the world it acts against
the frame, and `body_a` turning carries nothing. The friction's work is booked in the energy record's `slide`
("The energy balance"). A drive pushing the follower up a face at the
pressure angle phi needs `P tan(phi)` without friction and
`P tan(phi + atan(mu))` with it, and a face at the jam angle,
`90 deg - atan(mu)`, cannot be pushed up at all: the design check judges
both (`law`, "The design check").

**A catch past the jam.** Since 1.27.0, a law that carried nothing at the
step's start and catches its follower on a face past the jam angle
sticks there for the step. The friction does not slip. Why: on its slip
branch the friction is `+-mu` times the contact's normal force, so the
pair's force per unit `lam` is `J_n + sgn mu kappa J_t`. Here `J_n =
s (-f', 1)` is the row's, `J_t` the slip's per unit rate of each
coordinate, and `kappa = |t| / |e x u|`. How fast that force opens the
gap is

    W = sum over the two coordinates of J_n (J_n + sgn mu kappa J_t) / m

with m each coordinate's mass. On a face past the jam (`mu kappa
|J_t[b]| > 1`) the slip whose friction drags the follower into the face
has W at or below zero. A larger push then closes the gap faster, so
that slip has no answer with the law pushing (Painlevé's inconsistent
case). The slip the other way (`1 + mu kappa |J_t[b]|` on b) is
consistent. The step works on the rates, so its answer is the
tangential impulse that stops the slip, the stick, inside the friction
bound (Stewart and Trinkle's step, which always has one). Newton chooses
each row's branch from its iterate. At a grazing catch the law's
multiplier starts near zero, so the stick's bound `mu kappa lam` is
empty, and the rigid step never reached it: the row cycled between its
open and slip branches to the halving's floor, and halving the step did
not help.

The rule is the rigid step's, on Coulomb's box with both of the law's
coordinates free: with one given by a drive, the kinematic slip's capped
row holds the friction within its bound, and the regularized step keeps
its smooth law. At such a catch the row takes its stick whatever its
iterate's bound says, but only where the slip its trial points to has W at or below zero
on the step start's slip. A law already carrying load keeps Coulomb's
box: a seated pawl under that rule stuck past its bound. A step
whose stick at a catch stands past its bound by more than `newton_tol`
is not Coulomb's answer either. It is halved like a step that did not
converge, and at the halvings' floor the run stops: "law NAME's friction
at a catch past its jam stands past its bound".

GitHub #32's recliner shows it. Its pawl rides up its back's tooth face
under the lever and catches it again. b's term in W is the larger
negative one, so W is below zero there. The stick holds the catch
inside its bound, and the case runs at its step and at half of it.
From 1.24.0 to 1.26.0 the recliner stopped at its own step on the
ratchet's law row, before this catch (the rows' scale, above); 1.23.1
ran it at its step, and at half its step went past this catch and
stopped later on a cord's node row.

**A law closed under a steady load.** Since 1.27.0, a closed law whose
follower and leader are each pressed on one part by a stuck contact
(a wringer's two rollers on the cloth, the top one carried by its
gear's law) stays closed under the load it carries. The law, the two
contacts' stuck tangents and the row that sets the leader (its
coupling) hold the same rates twice over, so one tangent's stick is
redundant: the step keeps the follower's stuck tangent first and
determines the leader's ("A row whose rate the other rows fix", in
"Friction at a joint"). A stuck contact tangent may hold a rate that a
closed law holds only on the law's follower: there it carries the
follower's share of the load, and the law carries it on, its force
that share's torque over the gear's lever. The leader's stuck tangent
is determined, its force the slip's at its rate's sign, zero at rest.
Kept the other way round (the contacts in the model's order, 1.24.0 to
1.26.0), the follower's tangent was the determined one, at rest and at
force zero, the law carried nothing, and a closed law at zero load was
decided by its gap's roundoff: it opened and closed 204 times (408 law
events) from
3.787 s and the step stopped at 4.607 s (GitHub #33). Two more rules
hold it there. A contact's tangent at its bound, judged before the row
that fixes its rate was kept, is judged again after it: clamped at its
bound where its rate is at rest and the kept row pushes the same way (a
row at its bound holds no rate, and the kept row takes the rest),
determined where it moves or where the kept row pushes back against it
(its bound is then more than the load needs, and at rest it carries
nothing until it is kept again); so at the crank's stop, the cloth held
against its tray with each roller at or near its bound, the rows do not
go round, and as the load falls under the top roller's bound the top
takes it all again (this second judgement runs only where a law row is
engaged, as here). And a law row whose rate the other rows and the stuck ones
also fix (the law in a cycle of stuck rows) keeps its gap at the next
step whatever its size, where a gap past `solver.gap_hold` (1e-12)
would have its reference snapped to zero: its drift is Newton's
acceptance of the stuck rows' rates, and a correction is a rate they
refuse (the determined row took it as a slip and its whole bound, or
the step stalled at its halvings' floor). The case runs at its step and
at half of it, and the exhibit's scene at its own `newton_tol` (the
maker's, a hundred times the default) and at the default's, which no
release ran to its end before. At the default's, and at half the case's
step, the gear opens once for about 160 ms as the load falls under the
top roller's bound: the top's tangent, held at its bound, reads its
rate's noise as a slip past the rest band (`|k v| < newton_tol`, a band
that narrows with the tolerance).

**A seated gap that drifts.** A mechanism held still by stuck frictions
on more rows than it has rates (a lock's plug held by its bow spring
against a pin's shoulder, the pin's law friction stuck on its cut) is a
statically indeterminate hold, and the step answers it with its
least-norm split; the bodies are not at rest to the digit, but drift at
the rate Newton accepts on the stuck rows, and a seated row's gap creeps
with them. Within `solver.gap_hold` (1e-12) of zero the row holds that
gap. Past it, since 1.27.0, a row in a hold (carrying load, its
multiplier above `newton_tol`, and its rate fixed by the other rows that
hold a rate at the step: the loaded normals and law rows, the friction
rows stuck at rest within their bounds or at them, the loops and the
seated couplings) has the band's edge for its reference, moved toward
it from the gap by at most twice the step's resolution on the row,
`newton_tol` times its own scale (h squared over the mass it moves): a
move the step must make, since it accepts a row already within
`newton_tol` times its scale of its reference, and one the stuck rows
take at every step, its residual twice `newton_tol` however fine the
step. Never snapped to zero and never inside the band in one step: a
converged step leaves such a gap within `newton_tol` times the row's
scale of the band's edge, so it stands at most `solver.gap_hold` (1e-12)
plus that past zero (the law's reach, below), and a gap farther past is
brought back by at least `newton_tol` times its scale a step. GitHub
#38's lock reads both of its seated gaps, the pin's law and the block's
contact, against that bound over its hold, at its step
(`law_seated_drift`) and at half of it (`law_open_reach_halved`). The
stops', the contacts' and the laws'
rows alike. Any other row is as before: one carrying nothing has zero
for its reference, and a loaded row no other row holds has zero too, a
gap Newton closes by moving its body (an escapement's pallet driven
along its lock on a free wheel: relaxing such a row as well moved
`escapement_strike` at half its step to a stop on its catch).
Until 1.26.0 the reference snapped to zero, and the row was asked to
close `solver.gap_hold` (1e-12) m in one step against the stuck rows: a residual of the gap
over the row's scale, some ten times `newton_tol` at the lock's step and
growing fourfold with each halving (as h squared falls), so the step reached its halvings'
floor and the regularized fallback finished it, moving the held split
(GitHub #38's lock: the pin's law friction from -0.445 N to -0.404 N at
1.3919 s, and with `strict` the run stopped there). Now the lock runs
rigid to its end at its step and at half of it, no step halved, the
split where the approach left it (to the run's `newton_tol` over the hold). A
latch held by its stop and its catch's contact (`contact_latch_trip`)
is such a hold too: its events are unchanged, and the steps that bring
a gap back take more Newton iterations. And a
law carrying its load is closed at any gap within the step's reach on
its row, which is `solver.gap_hold` (1e-12) plus `newton_tol` times the row's
scale, past the larger of its rows' reference gaps: until 1.26.0 it was
the larger of `solver.gap_hold` (1e-12) and `newton_tol` times the row's scale,
which is `solver.gap_hold` (1e-12) itself where the step resolves less than the
band (a light follower, a halved step), so a gap just past the band read
open at any load (the lock's pin at half its step, pressed on its cut at
1.48 N, opened and closed at 1.5524 s on a gap of 1.0000135e-12 m).

**What it does not do.** A law is one-sided: a grooved cam or a
desmodromic follower, held both ways, is two laws, one each `sense`. It
reads two coordinates, each body's one joint (a `hinge`, a `driven`
hinge or a `slide`), not both given by a drive; a law over more is
not modelled yet. A cam's or a wheel's shape is not built from its table:
the viewer draws the table, as a profile turning with `body_a`, and the
parts' meshes, if any, are the maker's and are not met. It takes no
energy back at a landing, as a stop does not, and it has no impulse: a
`body_a` arriving with speed at a holding face past the jam angle, with
friction, has no friction force that stops it on the step (the Painleve
jam, GitHub #19), and the rigid step may not settle it; the design check warns
of such a face ("Contacts", "Where the step cannot settle them yet").
Since 1.24.0 the regularized step ("The step") does: at a convex knot
of the table, where both of the law's rows close and the rigid step
leaves its friction off (a third row on two coordinates for Coulomb's
box), it keeps the friction on, along the line of the row the step
enters (open at the step's start where the other was seated) or, at a
knot the step starts on, of the row carrying the larger contact force
(each row's multiplier, or how far its iterate stands past its line,
times the contact's normal force per unit of it), and bounded by that
row's force alone, so a wheel arriving at the top of a holding face
stops there with its follower held, each within the creep bound
(`tests/cases/soft_jam/`, and
`the_jam_holds_across_its_loads_friction_and_grids` across the ratchet's
loads, the frame rate and its face's friction at the variants it names,
each held at its own values). The hold depends on the phase at which the
wheel arrives at the knot, so the variants say nothing of a load or a
friction they do not name ("Where the step cannot settle them yet").
Nor does a law's friction settle a closed loop laid at a dead point: a
law with `mu` whose stuck friction holds a joint of a loop that is at
the dead point of its other joints with that joint held holds the same
motion as the loop's rows (GitHub #22's case, there a contact's pad).
1.23.1's design check warned of it at the lay; since 1.24.0 the WARN is
retired: a law's friction keeps its stick in any loop, and the run
settles #22's contact case rigidly ("Closed loops", "A dead point with
friction on the loop").
**A follower held at a fine step.** A law's row is its gap over its own
scale ("The step"), and the gap, `s (q_b - f(q_a))`, resolves no finer
than one double of q_b, one of the line's value and one of q_a times
the line's slope: a steep face read far from zero resolves coarsely,
and the spacing of doubles doubles with each binade the driver turns
through. Below the step where that resolution over the row's scale
reaches the tolerance, `h_c = sqrt(m |f'| ulp(q_a) / newton_tol)` (m
the mass the row moves, `newton_tol` by default
`solver.newton_tol_default` (1e-8)), no Newton brings the row under
`newton_tol` but by chance, and each halving makes it four times
coarser. Until 1.27.0 such a step went down the halving tree, and where
the follower was carried into a convex knot the run stopped at its
floor: there both of the law's rows engage, and the two lines, each
computed from its own knot (across the period's wrap at a tooth's
foot), meet only to the steeper one's resolution, so the row on the
shallow line could stand at many times its own. The
escapement of `escapement_strike`'s scene at a hundredth of its step, a third of
its crossover (the face's slope 40, the wheel past one radian), stopped
so where the pallet carried the wheel into the second foot, five ninths
of the way through its run.
Since 1.27.0 a law's engaged rows are among the rows a stalled step is
accepted with at their float floor at any depth ("The step"), and at a
knot with both rows engaged each row's reach is both lines' together:
the escapement at that step runs to its end, its strikes as at its
scene's step, no step halved (`law_fine_step`: the same mechanism at a
step under its crossover, derived from its scene, which 1.26.0 stopped
at its first foot). The price is the stalled Newton's iterations on
each such step, as for a contact's coarse row.

**What it writes.** `tendon.npz`'s `law_force` (b's unit), `law_reaction`
(a's), `law_gap` (b's), `law_opens` and `law_closes` (the spells so far,
counted at the step) and, where a law has friction, `law_friction` (N),
named by `meta.laws`, only in a run with one (`outputs.md`); the events
`law_open` and `law_close`, once a spell and found at the step, a close
naming the tooth for a law with a period, and `law_past` ("The
events"); and the design check's `law` class. Refused by name, besides
the above: a table of fewer than two rows or whose q_a is not strictly
increasing, a period that is not the table's span or a periodic table
that does not close, a body with no joint, the two bodies one, and both
coordinates given by drives.

Proved by: `tests/cases/law_pin_lay/` (GitHub #25's law held
closed, its reach its own row's), `tests/cases/cam_lift/`, `tests/cases/cam_liftoff/`,
`tests/cases/ratchet_hold/`, `tests/cases/ratchet_clicks/`,
`tests/cases/law_wedge/` (the law's five cases, each against its
closed form: the lift curve, the lift-off speed run just under and just
over, the ratchet holding its load, the clicks counted against the turn,
the wedge's push with friction), `tests/cases/soft_jam/` (a wheel arriving at a holding face past the jam angle, stopped at the
face's top by the regularized step), `tests/cases/law_fine_step/`
(the strike's escapement held at its feet at a step under its law
row's crossover, run to its end),
`the_jam_holds_across_its_loads_friction_and_grids` (the same jam at the
loads, friction and frame rates the knot's earlier rules stopped at),
`soft_law_friction_at_a_knot_rides_the_row_the_step_enters` and
`soft_law_friction_at_a_knot_rides_the_larger_contact_force` (the line
the knot's friction rides), `tests/cases/law_wedge_smooth/`,
`tests/cases/law_wedge_lock/`, `tests/cases/ratchet_clicks_tenth/`,
`tests/cases/ratchet_clicks_mu/`, `tests/cases/escapement_catch/` (a
pallet lifted off its wheel's tooth letting it go one tooth a lift),
`tests/cases/escapement_strike/` (a wheel driven onto a pallet still
coming down, struck on the face at the pallet's height and carried down
it to the foot, one tooth a lift: its turn at the end minus three
periods),
`tests/cases/law_pawl_recatch/` (GitHub #32's pawl
re-catching a tooth as its lever lifts it, run at its step and at half
of it in the energy walk: since 1.27.0 its law's rows with friction are
scaled by the heavier of its two coordinates' masses, and a catch past
the jam sticks), `a_catch_past_the_jam_is_inconsistent_for_one_slip_alone`
(the gap's response W on the recliner's catch, below zero for the slip
that catch makes and above for the other),
`a_laws_rows_take_the_heavier_of_its_two_coordinates` (a law with
friction scaled by the heavier of its two coordinates' masses, one
without by its follower's),
`tests/cases/law_gear_steady/` (GitHub #33's law closed
under a steady load: closed once and quiet to the exhibit's end at its
step; at half of it the run goes to its end too and the gear opens once
for about 160 ms; on the ladders' red list from the start of
1.27.0's work until its step held it: it opened and closed where it should stay
closed),
`a_step_over_one_crest_with_the_follower_below_it_is_halved_not_committed`,
`every_ladder_case_holds`,
`the_energy_balance_holds_on_every_ladder_case`,
`a_law_is_refused_by_name`, `the_cam_and_the_ratchet_pass_with_their_laws_read`
(the laws' reader),
`a_laws_jacobian_rows_are_their_central_difference_on_a_line_and_a_spline`,
`a_splines_f_prime_and_f_second_are_continuous_at_every_knot_and_the_seam`,
`a_step_carrying_q_a_across_a_knot_lands_on_it_with_the_piece_in_sig`,
`a_law_run_writes_its_force_and_reaction_named_by_the_meta` (the
laws' step),
`a_laws_friction_box_jacobian_is_its_central_difference_in_stick_and_slip`,
`a_laws_friction_with_one_coordinate_free_is_its_kinematic_slip_and_its_central_difference`,
`a_law_with_friction_in_a_valley_holds_its_friction_open`,
`a_laws_friction_reads_its_slip_from_the_engaged_rows_line`,
`a_laws_friction_is_at_most_mu_kappa_times_its_multiplier_as_written`,
`a_law_builds_and_its_friction_needs_a_normal_at_its_point`,
`a_periodic_line_moves_with_each_double_of_q_a`,
`a_tables_knots_are_its_rows_and_none_past_its_ends`,
`a_wheel_past_whole_teeth_at_the_halvings_floor_stops_naming_the_law`,
`a_law_le_without_force_writes_plus_zero` (the laws' gap, spells and
friction), `law_open_and_close_are_one_event_a_spell_at_the_step`,
`a_law_knot_whose_slope_changes_by_roundoff_is_no_knot` and
`a_law_seam_on_a_face_runs_past_its_stop` (a periodic table's seam on a
face), `a_held_law_at_its_reach_writes_no_law_spell`
(a law the step holds loaded writes no spell),
`a_pawls_clicks_are_law_closes_each_on_the_next_tooth` (the
laws' events), `tests/cases/law_seated_drift/` and
`tests/cases/law_open_reach_halved/` (GitHub #38's lock held still,
at its step and at half of it: no step regularized and its pin's law
never open while pressed on its cut; on 1.26.0 the first regularized a
step as a seated gap drifted past the held band, and the second
opened and closed the loaded law on a gap just past it),
`law_gref_never_snaps_a_seated_gap_past_gap_hold`,
`seated_gref_at_its_edges` (a drifted seated gap in a hold moved toward
the band's edge by at most twice the step's resolution on its row),
`a_seated_gap_outside_a_hold_snaps_as_before`,
`law_open_keeps_its_force_test_where_the_reach_is_under_gap_hold`, `a_dead_point_with_friction_runs_and_is_not_warned`
and `tests/design/singular/dead_friction` (a friction
row on a loop laid at its dead point, run rigidly and not warned),
`docs/examples/18-cam/claims.json` (a cam's lift
at three angles, its lift-off speed read at its nose, and a ratchet's
hold), `the_cams_lift_lift_off_speed_and_hold_are_derived_from_its_scene`;
`a_law_on_a_chained_follower_reads_and_pushes_its_joint_on_the_parent` (a follower carried by a turning arm), `a_coaxial_laws_point_has_no_normal_wherever_it_is` (a clutch's point refused wherever it is), `a_coaxial_clutchs_drag_acts_on_the_slip_when_b_is_parented_on_a` (its drag on the slip with body_b parented on body_a, against the frame without).

## Springs

A spring (`springs[]`) joins a point of `body_a` to a point of
`body_b`, or to a point of the world when it names no `body_b`, each
point in its body's frame (the world's for a world end). Its force acts
along the line between its two ends:

- P = k (L - L0) + c dL/dt (N), positive stretched: k its `stiffness`
  (N/m), c its `damping` (N s/m), L its length and L0 its rest length,
  dL/dt the length's change over the step;
- a stretched spring pulls its ends together and a compressed one pushes
  them apart (a cord only pulls): its force on `body_a` is P along the
  line toward `body_b`'s end, and the opposite on `body_b`;
- it is laid at a `preload` (its force at the lay, so L0 is the lay's
  length less preload / k; zero lays it at rest) or at a `rest_length`.
  A preload that leaves no rest length, or two ends laid at one point
  (no line to pull along), is refused (65) naming the spring, by `check`
  as by `run`;
- it has no contact at zero length: a step that brings its two ends
  through each other stops the run (exit 1) naming the spring, as a
  span that runs out does.

Its stored energy, half of k times its stretch L - L0 squared, is in `elastic`
and its damper's work in `damp` ("The energy balance"). Its force enters
the joints it pulls on as any force does, so a spring across a slide
with friction presses it and moves its friction's bound ("Friction at a
joint").

Its travel, `min_length` to `max_length` (each optional), is the
shortest and longest the part allows: a compression spring's solid
length, an extension spring's longest before it yields. The model does
not hold a spring to it. The design check refuses a spring beyond it at
rest or at a pose of the stroke (`spring`, "The design check"), and a
run says when a spring leaves it (`spring_travel`, "The events") and
goes on. The scene crate's writer (`Scene::to_json`) raises the
version it writes for a scene with a spring, and again, to the format's
newest, for one that gives a spring's size or a `color`
(`scene-format.md`); a scene with neither is written as it always was. `involve pack` and `involve run` keep the
version the file states.

A spring may give its coil's outer `diameter`, its `wire_diameter`
and its active `turns`. The model reads none of them: its
force is its `stiffness` and its damping alone. The design check
judges them (`spring`, "The design check").

`tendon.npz` has each spring's `spring_force` (N, P above) and
`spring_length` (m) at every frame, named by `meta.springs` in the
scene's order; a run with no spring writes neither, nor the meta's key.
The viewer draws each spring as a coil between its two ends and names
it under the pointer.

A spring may act on a joint instead (since 1.14.0): one that names
a body's `joint` and no points is a joint spring, on that body's own
coordinate q. A torsion spring on a lid's hinge, a clothes-peg's, a
return spring along a slide, an axial spring on a screw:

- M = k (q - q0) + c dq/dt, in N m on a hinge (k in N m/rad, c in N m
  s/rad) and in N on a slide or a screw (k in N/m, c in N s/m), positive
  wound past its rest q0 toward +q; the joint feels -M, so it is pushed
  back toward q0 either way;
- it is laid at a `preload`, its moment or force at the lay, so q0 is
  -preload / k (a positive preload pushes the joint toward -q, as a
  stretched spring pulls its ends together; a lid held up toward +q is
  laid with a negative one), or at a `rest`, q0 itself; not both (65).
  With neither it is laid at rest, q0 zero, the scene's pose;
- k zero with a damping is a pure damper, which takes no `preload` or
  `rest`; a stiffness of zero with no damping is refused (65), and so
  is a joint spring on a fixed body, or one that gives a point, a
  `body_a`, a `body_b` or a `rest_length` beside its `joint`, each by
  its field;
- on a screw it is axial: its force is along the travel, so it presses
  the thread as any axial load does ("Friction at a joint").

Its energy, half of k times (q - q0) squared, is in `elastic` and its
damper's work in `damp`, as a point spring's. Its travel is
`max_deflection`, the largest |q - q0| the part allows (`min_length`
and `max_length` are refused on it): judged
by the design check (`spring`) and the run's `spring_travel` event,
not enforced. A living hinge, a thin printed web that bends, is a
hinge with a joint spring of the web's stiffness, `E b t^3 / (12 L)` for a
web of modulus E, width b, thickness t and length L, the beam's; the
model takes the `stiffness` the scene gives and computes none from a
web. The scene crate's writer raises the version it writes, to the
format's newest, for a scene with a joint spring or a screw
(`scene-format.md`). `tendon.npz` has each joint spring's
`joint_spring_moment` (M) and `joint_spring_q` (its body's q) at every
frame, named by `meta.joint_springs`; the viewer draws one as a coil
about its joint's axis, coloured by its moment.

Proved by: `every_ladder_case_holds` (the five spring cases: a
preloaded equilibrium, the natural frequency and damped decay, in series
with a cord, against a stop, and slipping under Coulomb friction),
`a_springs_force_energy_and_stiffness_are_its_law`,
`a_springs_damper_books_its_work_a_step`,
`a_spring_across_a_rough_slide_moves_its_friction_bound`,
`a_spring_with_no_rest_length_or_no_line_is_refused`,
`a_spring_whose_ends_pass_through_each_other_stops_the_run`,
`a_spring_raises_the_version_written`,
`a_springs_travel_is_read_and_refused_by_name`,
`a_spring_adds_its_force_and_length_and_nothing_else_does`,
`a_spring_past_its_travel_is_one_event_and_one_inside_none`,
`a_spring_scene_alone_and_its_run_answer_the_same_springs` (the
viewer's springs, `ui/e2e/spring.spec.ts` drawing and naming them),
`docs/examples/10-spring/claims.json` (a return spring's force, length
and travel, its event and its refusal),
`a_springs_stiffness_and_damping_are_bounded_by_name` (the
stiffness and the damping refused by name past their bounds),
`the_method_loss_on_the_spring_cases` (the step's own loss on
the five cases, the energy record's balance, first order in the step);
the joint spring: `every_ladder_case_holds`
(`tests/cases/torsion_lid`, a lid's rest angle on its torsion spring
under its weight; `tests/cases/living_hinge`, a web's deflection
under a weight, its stiffness the beam's;
`tests/cases/torsion_swing`, the lid released and swinging to rest
under its damper, its decay and its period),
`the_energy_balance_holds_on_every_ladder_case`,
`a_joint_springs_moment_energy_and_stiffness_are_its_law_on_each_joint`,
`a_joint_springs_rest_is_its_rest_or_minus_its_preload_over_k`,
`a_joint_springs_damper_books_its_work_a_step`,
`a_joint_spring_on_a_screw_enters_the_threads_normal_force_axially`,
`a_joint_spring_is_built_on_its_bodys_coordinate_with_its_rest`,
`a_joint_spring_is_refused_by_name`,
`a_screw_or_a_joint_spring_raises_the_version_written`,
`a_joint_spring_run_writes_its_moment_and_coordinate_named_by_the_meta`,
`a_joint_spring_past_its_travel_is_one_event_and_one_inside_none`,
`a_joint_springs_travel_is_refused_at_rest_and_along_the_stroke`,
`docs/examples/16-lead-screw/claims.json` (a lid held open on its
torsion spring, its rest angle and its spring's moment there).

## Force laws

A force law (`forces[]`, since 1.20.0) is a spring's
sibling: a force between a point of `body_a` and a point of `body_b`, or
of the world when it names no `body_b`, each point in its body's frame,
along the line between them, as a spring's is. Where a spring's force is
its stiffness times its stretch, a force law's is a law of its length L
and its rate dL/dt of its own, and its `kind` says which. P is positive
a pull, in the spring's convention: its force on `body_a` is P along the
line toward `body_b`'s point, and the opposite on `body_b`.

- `magnet`: a pull P = F(L), the gap g the distance L between its two
  points (no axis and no dipole's torque: the law is along the line). Its closed form is `F0 (g0 / (g0 + g))^2`, F0 its
  pull with the points together and g0 the gap at which the pull has
  fallen to a quarter of that, so its holding force at a seat is the law
  at the seat's gap (a pot magnet's pull against its gap, a datasheet's
  curve). Or a `table` of [gap, force] rows read straight between rows,
  its first gap zero, its forces never rising and its last force zero,
  the pull zero past it (so the pull is continuous and its potential
  smooth). Its potential U(L), the work its pull does as its gap closes
  (`F0 g0 L / (g0 + L)` on the closed form, the table's trapezoids summed
  on a table), is in `elastic`, and P is U's slope, so the record books
  its pull's work exactly. U is concave, so the step's own share of the
  balance on it may be of either sign; it is first order in the step,
  as every other share is ("The energy balance").
- `damper`: P = c dL/dt, c its `damping` (N s/m), positive while it
  lengthens; no stiffness and no rest, so it holds nothing still (an air
  damper, a dashpot). Its work over a step, c dL^2 / h, is in `damp`
  and never negative. A damper with no damping is refused (65).
- `bumper`: a one-sided spring, a rubber foot or a pad: while it is
  shorter than its free length L0, P = k (L - L0) + c dL/dt, k its
  `stiffness` and c its `damping`, a push (P negative); at or past L0 it
  is zero. A push its damping would turn into a pull, on a fast rebound,
  is held at zero, so it never pulls. It is one-sided
  as a force, not a constraint: no multiplier, the step's Newton takes
  its slope, k + c / h while it presses and none while it is open, and
  a strike is not split at the step it closes in. It is laid at a
  `rest_length`, L0 itself, or at a `preload`, its push at the lay (L0
  the laid length plus preload / k); not both. A bumper given a
  `rest_length` longer than it is laid, with no `preload`, is refused
  at the lay (65), as the design check refuses it. A bumper holds
  nothing across its line: its push is along the line between its ends,
  so a body offset across it tilts the line and is pushed further off,
  an inverted pendulum's offset `x0 cosh(sqrt(P / (m L)) t)` under a push
  P at a length L, and a free body set on bumpers (rubber feet) is not
  seated by them. Seat it on contacts, whose friction holds across their
  face, or on a joint. Its pressed spring,
  half of k times (L0 - L) squared, is in `elastic`, and its damping's
  share of its push in `damp`, never negative (held at zero, the share is
  k (L0 - L) times a lengthening).

Each enters the joints it pulls on as a spring's force does: across a
slide with friction it presses the slide and moves its friction's bound,
along a screw it presses the thread, along a hinge's axis it loads the
hinge's thrust, and it is in the joints' reactions. Two points laid at
one point (no line to pull along) are refused (65) naming the force law,
and a step that brings its length to zero or reverses its line stops the
run (exit 1) naming it, as a spring's ends passing through each other
do.

The scene crate's writer (`Scene::to_json`) writes a scene with a force
law as the version that reads one, `FORCE_SCENE_VERSION`, or the display
fields' version where it gives one of them (`scene-format.md`); a scene
with none is written as it always was. `tendon.npz` has each force law's
`force_law_force` (N, P above) and `force_law_length` (m, L: a magnet's
gap) at every frame, named by `meta.forces` (each its `name` and its
`kind`) in the scene's order; a run with none writes neither, nor the
meta's key. A magnet letting go is a `magnet_release` event, a bumper
closing a `bumper_strike` ("The events"); a magnet whose pull at rest is
under what the rest of the scene opens it with (a seat bumper taken at its
push as laid, its easing as the gap opens not counted, nor what the stops,
contacts, pins, slots, laws between joints and couplings carry) is a WARN
and a bumper laid pressed a REFUSE of the design check's `spring` class ("The design check"). The viewer draws a
magnet as its two faces, a damper as a dashpot and a bumper as a pad,
each between its points, names each with its force under the pointer,
lists them in Components with show and hide, and plots and exports their
force and length (`viewer.md`). `docs/examples/22-lid` is a lid closing
on its torsion spring against a damper onto a pad, where a magnet holds
it until a finger pulls it open.

Proved by: `every_ladder_case_holds` (the three force-law cases:
`tests/cases/magnet_latch`, a door held on its seat by a magnet and a
load ramped until it lets go, the holding force at the seat's gap as a
threshold; `tests/cases/damper_terminal`, a part falling against an
air damper, its terminal speed F / c; `tests/cases/bumper_settle`, a
part dropped onto a critically damped bumper, its strike, where it
settles and no rebound), `the_energy_balance_holds_on_every_ladder_case`;
the laws: `a_magnets_pull_is_its_potentials_slope`,
`each_force_laws_jacobian_block_is_its_central_difference`,
`a_dampers_work_a_step_is_c_dl2_over_h_never_negative`,
`a_force_law_across_a_rough_slide_moves_its_friction_bound`,
`a_force_law_laid_at_one_point_is_refused_by_name`,
`a_magnet_along_a_hinges_axis_loads_its_thrust_bearing`,
`a_bumper_is_zero_open_and_the_spring_s_law_closed`,
`a_bumpers_clamp_keeps_it_from_pulling_on_a_fast_rebound`,
`a_bumpers_jacobian_is_its_central_difference_on_each_side_of_l0`,
`a_bumper_on_a_screw_enters_the_threads_normal_force_as_a_spring`,
`a_bumper_laid_compressed_without_preload_is_refused_by_name`,
`every_force_law_builds_in_the_scene_s_order`,
`exit_65_a_bumper_laid_compressed_without_preload`; the reader: `a_force_law_is_refused_by_name`,
`a_force_law_raises_the_version_written`; the outputs and the events: `a_force_law_run_writes_its_force_and_length_named_by_the_meta`,
`a_magnet_pulled_off_is_one_release_and_one_holding_none`,
`a_bumper_struck_is_one_event_a_closing_and_one_pressed_none`,
`a_force_law_run_writes_its_release_and_strike_rows`,
`a_magnet_that_cannot_hold_is_warned_and_a_bumper_laid_compressed_refused`;
the viewer: `a_force_scene_alone_and_its_run_answer_the_same_forces`,
`the_forces_series_are_the_files_arrays_number_for_number`; the example: `docs/examples/22-lid/claims.json` (the lid's closing time
and its release force, its strike and its release),
`the_lids_closing_time_and_release_force_are_derived_from_its_scene`,
`the_energy_balance_holds_on_every_docs_example`;
`a_bumper_line_pushes_a_body_off_it_sideways` (a bumper's push across its line, an inverted pendulum's), `a_magnet_square_to_its_joints_motion_is_not_judged` (the design check's magnet square to its joint).

## Couplings

A coupling (`couplings[]`, since 1.12.0) says that one
joint turns another: two gears, a rack and its pinion, a worm and its
wheel, a stage of a gear train. It joins `body_a`'s joint coordinate,
`q_a`, to `body_b`'s, `q_b`: each body a `hinge`, a `driven` hinge or a
`slide`, its coordinate the angle or the travel about or along its own
axis relative to its parent, from the scene's pose. No teeth are
modelled. The teeth decide three numbers, the ratio, the efficiency and
the backlash; the scene states them, as the maker knows them from the
gears they drew, and the mechanism is held to them.

**The law.** The coupling holds `q_b - ratio q_a = d`, with `d` within
the band `[-backlash / 2, backlash / 2]`, centred where the coupling is
laid: `q_b - ratio q_a` at t zero, which is the scene's pose save where
a drive's table gives its body another first value, the lay then at that
value as the cords' is ("Drives"), so a pinion whose table starts away
from its drawn angle meshes in the middle of its band there. Its multiplier `lam` is the torque (N m, on a
hinge) or the force (N, on a slide) the mesh puts on `body_b`; the
reaction on `body_a` is `-ratio lam`. `ratio` is `q_b` per `q_a`,
signed: two gears meshing outside turn opposite ways. It may be typed,
on two hinges or two slides, or derived from the pitch radii, which is
how a maker who drew the gears knows it:

- two hinges on parallel axes with `pitch_radius_a` and
  `pitch_radius_b`: `-(r_a / r_b)` meshing outside, at the centre
  distance `r_a + r_b`, and `+(r_a / r_b)` inside (a ring gear), at
  `|r_b - r_a|`, each sign turned over when the axes point opposite
  ways;
- a hinge and a slide (a rack and its pinion): the hinge's pitch radius
  alone, the metres of rack a radian, its sign from the side of the
  pinion the rack lies on (a typed `ratio` there is refused). The rack's
  pitch line is the line through the slide's `position` along its
  `axis`: the slide is placed with that line the pinion's pitch radius
  from the pinion's axis, anywhere along it.

A pose the pitch radii do not fit (the axes' distance neither their
sum nor their difference, or a rack's pitch line off the pinion's
circle, within the share `mesh_fit` of `docs/limits.md`) is refused,
naming the coupling and the distance it found.

**The band.** The coupling is one row of the step, with `lam` its
unknown beside the stops' and the friction's, in the same solve. Inside
the band the row is open: `lam` is zero and `d` moves freely, the teeth
apart. At an edge it seats and holds, as a stop seats ("Stops"), with
`lam` of the sign that keeps `d` in the band. At a backlash of zero the
row is the equality `d = 0` at every step. It is one row and not two
stops because two stops at zero backlash would hold the same rate
twice, a singular step. Teeth that meet across the band take the
kinetic energy their closing speed had, as a stop's catch does, and the
band books nothing: it shows in the energy record's `balance` (the
energy walk names that catch).

**The loss, in `slide`.** An `efficiency` eta in `(0, 1]` (default
one) is a friction in the mesh: on `body_a`'s coordinate, in the box
form of a joint's friction ("Friction at a joint"), its bound
`c |ratio lam|` with `c = 1 / eta - 1`, moving with the torque the mesh
passes. Driving from `body_a`, `body_a`'s torque is `ratio lam (1 + c)`,
so eta of its power reaches `body_b`. Driven back from `body_b`,
`body_a` receives `2 - 1 / eta` of `body_b`'s power, a little less than
eta (by `(1 - eta)^2 / eta`), so the order of the two
bodies matters for a lossy mesh: a worm is `body_a`. Where `body_a` is
given by a drive (an angle table or a velocity), the loss rides on
`body_b`'s coordinate instead (a given coordinate has no friction row of
its own), its bound `c` times the force the mesh passes to `body_b` net
of the loss, `body_a`'s bound scaled by one over the ratio, and the drive
supplies the loss, as a free `body_a`'s torque would. It is the same
form, not a second one: the drive reads `ratio W (1 + c)`, `ratio W /
eta`, driving a load W, and `ratio W (1 - c)` driven back by it, as a
free `body_a`'s torque does; the share `2 - 1 / eta` is the back-driven
way's alone, whichever way `body_a` is moved (since 1.23.1 the page
says so; the run has always done it). The loss's work is booked in the
energy record's `slide`, with the joints' friction ("The energy
balance"), and each coupling's own share is `tendon.npz`'s
`coupling_loss`. A catch books the mesh's slip, not the catch's
energy (since 1.21.1). On the step whose teeth meet across the
backlash, the mesh force is mostly the impulse that brings `body_b`,
and whatever `body_b` drives (a train behind it, a load on a cord), to
the new speed. Its loss over that step would be the catch's energy
over again: a jump in the loss that does not shrink with the step,
when `balance` already holds that energy as the catch's. So a catch
step takes the impulse out of the force before it books the loss. The
impulse is the change of the mesh's relative rate over the step divided
by that rate's response to a unit mesh force, read from the step's own
equations with every other part of the mechanism in them, so a wheel
behind `body_b` adds its inertia as `body_b`'s own does. Where the
loss rides on a free `body_a`, its force is the impulse's share too (it
is bounded by the mesh's force), so the impulse taken out has the loss's
own in it, and a heavy crank's catch books no jump either. The step
books `c` times what is left (the force the mesh passes to the rest of
the load), never more than the whole force, times the move after the
teeth met: the step's move less the approach at the step's starting
rate, which for a crank that crosses the play at speed is most of
it.
Every other step books `c` times the whole force it passes, the
inertia's share included, so the step after a catch books
`(1 / eta - 1)` times the power the mesh passes times the step. A step
is a catch when the band is seated at its end and, at its start, open
or closing at a rate the seated rows do not leave (two edges' tolerance
and the angle's rounding over the step); a backlash of zero has none.
Where a drive gives `body_a`, the drive's work on a catch step still
carries the loss's factor: catching `body_b` (inertia J, with whatever
it drives) from rest to w, the drive does `(1 + c) J w^2` and `slide`
books none of it, so `balance` holds `(1/2 + c) J w^2`, the catch's `J
w^2 / 2` and the mesh's `c J w^2`, which is in no account (GitHub #44).
A drive's corner on a mesh already seated (a table restarting with the
teeth in contact) is not a catch: its step books `c` times the impulse
it passes, `c J w2 (w2 - w1)` from w1 to w2 (`c J w^2` from rest), in
`slide` and `coupling_loss`, and `balance` holds only the step's own
`J (w2 - w1)^2 / 2`.
A new account would have changed the record every run
writes, so the mesh's loss joins the account the joints' friction
already keeps.

This is the lossy gear of Modelica's standard library (a Coulomb
friction whose bound is proportional to the torque passed) on the step's
own friction rows. A textbook spur mesh loses about the same either way;
here the back share is `2 - 1 / eta`, within `(1 - eta)^2 / eta` of it.
A textbook worm passes `tan L / tan (L + phi)` forward (L its lead
angle, phi its friction angle, `mu = tan phi`) and locks at `L <= phi`,
where its forward efficiency is `(1 - mu^2) / 2`, a little under one
half; here the line is one half exactly, so a worm whose stated
efficiency falls between the two locks here and would just back-drive
in the textbook's form.

**Self-locking is a consequence, not a flag.** At eta of one half or
less, `2 - 1 / eta` is not positive: driven back from `body_b`, the
mesh's friction on `body_a` can take all `body_b` pushes with, and its
stick holds `body_a` still under any load on `body_b`, the coupling
holding `body_b` with it. A worm that cannot be back-driven is a
coupling of such an efficiency with the worm as `body_a`. The design
check warns when a self-locking mesh's only drive is on `body_b`'s side
("The design check", `coupling`).

**The chain rule.** Couplings chain: the `body_b` of one may be the
`body_a` of the next, a gear train, each stage its own row. Along a
chain the ratios multiply, `q_c = ratio_2 ratio_1 q_a`, and so do the
efficiencies, driving forward. At a steady speed the output torque is
the input times the efficiencies over the ratio's size,
`T_out = T_in eta_1 eta_2 / |ratio_1 ratio_2|`, and the mesh's loss is
`(1 / (eta_1 eta_2) - 1)` times the output power
(`docs/examples/14-gearbox/`, whose README derives each). Couplings
that close a cycle over the bodies (two on one pair included) are
refused: a loop of parts is closed by a pin ("Closed loops"), not by a
coupling.

**A held train is statically indeterminate.** A chain of lossy stages
held still (a self-locking train with its load on it) can be held by
any split of the holding between its stages within their bounds. The
step takes the textbook's split, the stage nearest the load holding it
(since 1.24.0 one case of "A row whose rate the other rows fix",
"Friction at a joint": a stage whose rate the held stage downstream fixes
through its mesh is nothing at rest; a `drag` on a joint the held train
fixes, nothing too),
and where no stage holds with room to spare (the first step from rest,
a stage exactly at its bound) the least-norm one. So in a held lossy
chain a stage's own `coupling_force` is one admissible split; the
totals (the output torque, the speed, the loss) are determinate, and
those are what a claim reads. Two lossy meshes from one `body_a` held
still (a pinion holding two racks, each with its load) are held the same
way: each mesh's force is its own load's, determinate, and the holding of
`body_a`'s one coordinate between their two losses is split as a held
train's, the least-norm one at the first step from rest and at any later
step whose Newton moves it. Which end of
its bound a held stage takes is where the step that stopped it left it.

**A self-locking worm lowering its load.** A worm of efficiency one
half or less whose motor turns it the way its load overhauls (a
turntable whose weight helps the drive) has no rigid answer at a short
step: lowering, the mesh's force falls as the table speeds up, and the
worm's friction, its bound c |ratio lam|, falls with it, so the faster
the table the less holds the worm back, a negative inertia (the
worm's own beside the table's through the ratio times `1 - c`). The
step finds the answer only where the step is long enough for the jump
it makes; below, the regularized step takes it, and where that fails
too the run stops, both attempts named: a worm turntable with a drag on
its table runs its minimal so since 1.24.0 (its drag's row the
determined one, "A row whose rate the other rows fix" in "Friction at a
joint"), and its full scene still stops, past its regularized steps,
on the corner below.

**A self-locking mesh driven past its hold.** A mesh of efficiency
under one half (its `c = 1 / eta - 1` over one) holding its load on `body_b`,
whose motor on `body_a` turns it the way the load pulls, can stop the
run where the motor overcomes the hold, the stop naming the mesh's loss
row "at its friction's corner" ("The step"); a friction on `body_b`'s
joint, a `drag`, is one term of where, not the cause. The issues' worm
turntable cut to its motor's start is the case
(`tests/cases/coupling_lossy_drag_reversal/`, on the ladder's red
list). The mesh holds the table's slug at the top of its band, the
slug's weight a moment G about the table's axis, and the motor's duty
rises from nothing at 0.2 s to 0.6 at 0.25 s, its torque T at rest the
motor's `stall_torque` times the duty. The worm at rest sticks while `T
+ |ratio lam|` is within `c |ratio lam|`, so while `T <= (c - 1) |ratio
lam|`, which only a mesh with c over one meets at all. The mesh's torque
`|lam|` can rise past G only as far as a friction on the table's joint
resists the slug's pull the other way: with a drag of bound D, the
step's split of the load between the mesh and the drag, which the rigid
model leaves free ("A row whose rate the other rows fix": a row at its
bound holds no rate), loads the drag the way the slug pulls, up to D.
So the stuck answer lasts up to `T = (c - 1) |ratio| (G + D)`, with no D
where the table has no friction. There none is left. The answers that
are left, the worm slipping with the mesh's force turned round (a
negative inertia, as in the paragraph above) or the mesh jamming within
the step, are each a jump Newton does not make from where it stands,
and it stalls on the loss row where its stick and its slip leave the
same residual. With the case's drag of 0.003 N m the bound is at
0.2014626 s and the run stops at 0.201463 s; at a third of that drag at
0.2012404 s and 0.201240 s. With no friction on the table at all, at ten
times the slug (0.296 kg) the bound is at 0.2112924 s and the run stops
at 0.211293 s, and at an efficiency of 0.2 at 0.2025408 s and 0.202541
s. A run can slip past the bound and stop at the corner of a later
catch, or off it with the floor's words, never before the bound: with
no friction and a slug of 0.05 kg the bound is at 0.2019075 s and the
run stops at 0.202250 s. The case's own variant without its drag runs
to its end, as some others do (0.3 to
0.45 of efficiency at its slug), but that is the exception: of the
variants measured with no drag (1.27.0's record), the slug at 0.05 to
0.3 kg or the efficiency from a tenth to a quarter each stopped. Neither the
tolerance nor the step settles it: at ten or a hundred times the default
`newton_tol`, or at a quarter or a tenth of the step, the run stops
within a millisecond of it, on the same row. The turntable's full scene,
its magnet holding the table at the start, reaches the same corner
later, past its regularized steps. What runs is an efficiency of one half or
more, where the mesh does not self-lock and there is no stuck answer to
leave (the case, its full scene and the drag-free variant at ten times
the slug each run to their end at one half); removing the drag or moving it
to the worm's joint is not a way round (moved there, ten times the slug
still stops). A start of the step at the jam (tried in 1.27.0) took the
case past its first reversal only for its regularized steps to rattle
the table in its band with the worm unloaded, which is not the
mechanism, so it was not kept.

**What is refused.** The reader refuses by name (exit 65,
`scene-format.md`'s rules): a coupling whose body has no joint
coordinate (a `fixed` body), both ends on one body, joints on different
parents (a planetary train's moving carrier), both ends given by a
drive, couplings that close a cycle, a ratio of zero or past its bounds
(`RATIO`), an efficiency outside `(0, 1]`, a negative backlash, a typed
`ratio` beside a pitch radius or on a rack, and a pose the radii do not
fit. The design check's `coupling` class refuses a rack whose slide is
not across its pinion's axis, and warns on a self-locking mesh driven
only from `body_b`'s side.

**What a run writes.** `tendon.npz` has each coupling's
`coupling_force` (N m or N, `lam` above, on `body_b`), `coupling_d` (the
relative coordinate less its value at the lay, in `body_b`'s units) and
`coupling_loss` (J, its share of `slide`), named by `meta.couplings`; a
run with no coupling writes none of them, nor the meta's key. A
reversal that takes the backlash up the other way is a `coupling_band`
event ("The events"). The viewer draws a coupling as its pitch circles,
or a rack's pitch line, turning with the bodies, and names it with its
ratio, its torque and its band under the pointer. The scene crate's
writer raises the version it writes for a scene with a coupling to the
format's newest (`scene-format.md`).

Proved by: `every_ladder_case_holds` (the coupling cases:
`tests/cases/coupling_arm/`, `tests/cases/coupling_backdrive/`,
`tests/cases/coupling_backlash/`, `tests/cases/coupling_brake_rest/`,
`tests/cases/coupling_catch_loss/`,
`tests/cases/coupling_hoist/`, `tests/cases/coupling_idle_band/`,
`tests/cases/coupling_rack/`, `tests/cases/coupling_train/`,
`tests/cases/coupling_worm/`),
`a_self_locking_mesh_stops_where_its_bound_ends_the_stuck_answer`
and `a_loss_row_stalled_at_its_boxs_corner_names_the_corner` (a
self-locking mesh driven past its hold),
`a_coupling_at_backlash_zero_is_the_equality_and_takes_no_least_norm_direction`,
`a_tables_catch_through_a_lossy_mesh_leaves_its_loss_in_balance` (a
table's catch through a lossy mesh and its corner on the seated mesh,
each step's books against the derived shares),
`a_couplings_jacobian_blocks_are_their_rows_central_difference_in_each_piece`,
`a_coupling_rack_written_slide_first_is_the_same_mesh`,
`a_couplings_row_is_in_the_rescues_sig_and_fixed_reach` (the
band's row),
`a_couplings_loss_rows_bound_is_c_times_the_ratio_times_lc_and_its_lc_column_its_central_difference`,
`a_lossy_coupling_back_drives_at_two_less_one_over_eta_and_drives_at_eta`,
`a_coupling_of_efficiency_at_most_one_half_holds_a_still`,
`a_couplings_loss_rides_on_bs_coordinate_scaled_by_one_over_the_ratio_where_a_is_given`,
`a_held_two_stage_coupling_train_is_held_by_the_stage_nearest_the_load`
(the loss row),
`a_catch_books_the_meshs_slip_at_every_step_and_no_jump`,
`a_catch_with_its_load_behind_a_train_books_the_meshs_slip_and_no_jump`,
`a_catch_books_the_cranks_move_after_the_teeth_meet_not_its_approach`,
`a_catch_on_a_heavy_crank_books_no_more_than_the_steady_step`,
`a_catch_at_efficiency_one_books_no_mesh_loss` (the catch
books the mesh's slip, with its load on the driven gear or behind
it, over the move after the teeth met, with the loss on a heavy crank
too, and none at an efficiency of one),
`the_energy_balance_holds_on_every_ladder_case`,
`the_energy_balance_holds_on_every_docs_example`,
`a_coupling_is_refused_by_name`,
`a_couplings_numbers_are_held_to_their_bounds`,
`a_coupling_raises_the_version_written`,
`a_coupling_run_writes_its_columns_named_by_the_meta`,
`coupling_band_is_one_event_a_reversal_and_none_at_backlash_zero`,
`a_coupling_band_crossing_is_one_event_row` (the event),
`a_rack_not_across_its_pinion_is_refused_by_the_coupling_class`,
`a_self_locking_mesh_driven_from_its_b_side_is_warned_by_the_coupling_class`
(the design check),
`a_coupling_scene_alone_and_its_run_answer_the_same_couplings` (the
viewer's couplings, `ui/e2e/coupling.spec.ts` drawing and naming them),
`docs/examples/14-gearbox/claims.json` (a motor through a two-stage
reduction to a drum lifting a load: the output torque, the speed and
the loss) and
`the_gearboxs_operating_point_is_derived_from_its_scene`;
`a_couplings_band_is_centred_where_a_table_lays_body_a` (the band centred at a table's first value), `a_racks_pitch_line_runs_through_its_slides_position_along_its_axis`, `a_pinion_holding_two_racks_through_lossy_meshes_holds_both` (two lossy meshes from one pinion held).

## Closed loops

A pin (`pins[]`, since 1.13.0) closes a loop of parts:
a four-bar's coupler on its rocker, a crank and slider's rod on its
slider, a toggle clamp's link on its jaw, a scissor lift's arms where
they cross. It joins `body_a`'s `point_a` to `body_b`'s `point_b`,
each in its own body's frame, about an `axis` (in `body_a`'s frame); a
slot (`slots[]`) holds `body_a`'s `point_a` on a line of
`body_b`, through `line_point` along `line_dir`, about an `axis` (both
in `body_b`'s frame): a pin in a slot, a slotted lever. Each of the two
bodies has its own joint on its own chain to the world, and the scene
is drawn closed.

**The law.** A pin holds the two points together in the plane normal
to its axis n: two rows `t_j . (x_a - x_b) = 0`, `t_1` and `t_2` a unit
pair normal to n, made at the scene's pose and fixed for the run. The
third direction, along n, is the hinges' own: in a planar loop, every
hinge about n and every slide across it, it is zero at every pose, and
a row for it would make every step singular, so there is none. A slot
holds the point on the line in the one direction normal to both the
line and the axis: one row `m . (x_a - x_l) = 0`, `m` the unit `axis x
line_dir`, turning with `body_b`. Each row's multiplier is the
reaction: the pin's force on `body_a` at its point is `lam_1 t_1 + lam_2
t_2`, the slot's `lam m`, and `body_b` takes its negative at the same
point.

**Closed by force.** The rows are rows of the step, beside the stops'
and the couplings', their multipliers unknowns of the same solve, held
at zero as a coupling's equality is held ("Couplings") and linearised at
each Newton iterate. The bodies stay a tree ("Parents and chains"): each
keeps its one coordinate on its own chain, the chain's inertia is
unchanged, and the loop is closed by the pin's force alone. This is the
cut joint of the multibody codes (Lagrange multipliers on a spanning
tree, Featherstone's loop joints), with one difference: the joint that
is cut is the maker's, the pin they declare, never one the program
picks.

**A pin does no work.** Its forces on its two bodies are equal and
opposite at one point, which moves as one point while the loop is
closed, so the energy record has no account for it: whatever a pin
passes from one body to the other shows in the bodies' kinetic energy
and the drives' work ("The energy balance"), and the energy walk holds
every loop case to that.

**Rank and singular poses.** At the start the loop's rows are checked
at the scene's pose. Two pins that close one loop in one plane hold the
same thing twice (a redundant pin): refused with the pair named. A loop
whose rows lose rank there (a parallelogram laid flat, at the change
point where its two branches meet) is refused: the motion from it is
not determined. Within the stroke the design check lays the mechanism
at its poses and warns, `singular`, at a dead point the drives bring it
to (a toggle at straight), and refuses, `pin`, a loop the drives
over-constrain or pull open ("The design check"). In a run, a step at
a singular pose, its rows' least singular value under sqrt(eps_p / L)
(`scene_bounds.PIN_GAP.high` (1e-6) m, L the loop's span), or one whose
Newton took the least-norm direction, is a
`loop_singular` event, once a spell ("The events"); a least-norm spell
that starts again within an output frame's steps of its last singular
step is the same spell (since 1.27.0). A loop there is the
pins and slots joined by a joint coordinate their rows read, every
coordinate on either pinned body's chain. The least-norm direction is the
whole step's, so a step left singular by any row raises the event on
every loop of the scene, at a pose far from a dead point: a stuck
friction row or a seated law or stop that holds what the loop already
holds, a redundant contact. Its `least_norm` is then True and its `sigma`
over its `bound`; a dead point reads `sigma` under it.

**What is refused.** The reader refuses by name (exit 65,
`scene-format.md`'s rules): a body with no joint on its chain to the
world, both ends on one body, an axis or a line of zero, a pin whose
two points (or a slot's point and its line) are more than eps_p apart
at the scene's pose, named with the gap (the scene is drawn closed: the
reader never moves a body to close a pin), and more pins and slots
together than `scene_bounds.PINS.high` (4). The step refuses at its
start: a spatial loop (a joint on either chain about another axis than
the loop's, a pin of three rows or a spherical joint, which wait for a
later release, more joints), a slot whose axis lies along its line, a
change point at rest, a redundant pin, and a `mu` on a joint a loop
moves (the bound's normal force does not read the pin's reaction; a
`drag` there is taken).

**A drag inside a loop (1.21.1).** A `drag` on a joint whose rate the
loop's rows fix (every coordinate of the loop but the driven ones
determined by the pins) is the slip's at that rate, never a stick: a
stick would hold that rate at zero a third time beside the pin's two
rows, and the step would be singular at rest and at every reversal.
So the rates come from the loop, the drag from their sign, and the
pin's reaction from the bodies' momentum ("Friction at a joint"). A
joint the loop leaves a motion of its own keeps its stick. Since 1.24.0
a contact's friction on a part of the loop is taken the same way, and
any row that fixes the rate besides the pins' ("A row whose rate the
other rows fix" in "Friction at a joint").

**A dead point with friction on the loop (1.23.1).** A friction row that
sticks holds the motion it reads, as a drive would: a contact's friction
(a pad on a part of the loop or on a part it carries), a joint's `drag`,
a law's friction. Where the loop is laid at a dead point of its other
joints with that coordinate held (a crank-rocker with crank and coupler
in line, its rocker held by a pad's stuck friction: GitHub #22), the
loop's rows and the stuck friction hold the same motion, the split
between the pin's force along the coupler and the friction is not
determined, and the step may not settle it: #22's minimal
(`tests/design/singular/dead_friction`) stopped in its first
milliseconds before 1.24.0, its worst row the pin's; 1.24.0's
regularized step ("Regularized friction") first ran it through, and
since its determined-row rule the rigid step does, `strict` or not: the
pad's tangent rows read the rocker's and the arm's rates, which the
loop's rows and the pad's normal fix (at the dead point the rocker's
rate is nothing whatever the crank's), so the pad is nothing at rest and
slips at its bound as the rocker breaks away. A drag whose rate the loop
fixes is the slip's (the paragraph above); where the loop's rows at its
dead point no longer fix it (their span, within sigma_s, no longer holds
the drag's row) its stick returns; a law's friction keeps its stick in
any loop. 1.23.1's design check warned of the lay (`singular`, region
`loop PINS: friction of ELEMENT`), predicting the stop; since 1.24.0 the
step no longer makes it, so the WARN is retired, a finding that predicts
a stop the step does not make being a wrong one: #22's minimal and its
twins, the crank laid 0.25 rad past
(`tests/design/singular/dead_friction_past`) and the pad frictionless
(`tests/design/singular/dead_friction_mu0`), each run with no step
regularized and no finding.

**What a run writes.** `tendon.npz` has `pin_force`, each pin's and
slot's force on its `body_a` in the world, three columns a loop, the
pins then the slots; `pin_reaction`, each pin's two components along
its normals; and `slot_reaction`, each slot's along its line's normal;
named by `meta.pins` and `meta.slots`, whose entries give each one's
name and normals. A run with no pin or slot writes none of them, nor
the meta's keys. The reaction is the step's multiplier: first order in
the step, as backward Euler's forces are. The viewer draws a pin as a
short pin along its axis at the joined point and a slot as its line,
names each with its reaction under the pointer, lists them in
Components, and plots and exports their reactions. The scene crate's
writer raises the version it writes for a scene with a pin or a slot
to the format's newest (`scene-format.md`).

Proved by: `tests/cases/determined_pair_at_bound/` (#37's gripper: two jaws closed by slots on a part, one pad at its bound and the other stuck, no singular step; `a_least_norm_hold_restarting_within_a_frame_is_one_spell`), `tests/cases/dead_point_rub/` (the regularized fallback's case until 1.24.0 ran it rigid: a crank-rocker laid at its dead point, a pad's friction on its rocker's arm, nothing at rest and slipping at its bound, no step regularized), `tests/cases/law_pin_lay/` (a pin laid open a fraction of a micrometre closed in the first step beside a law held closed), `every_ladder_case_holds` (the five loop cases:
`tests/cases/fourbar/`, the four-bar's angles against Freudenstein's
equation at each pose; `tests/cases/crank_slider/`, the slider's
place against its closed form through a turn;
`tests/cases/parallelogram/`, the coupler's angle constant;
`tests/cases/scissor_lift/`, the height against the actuator's
travel; `tests/cases/toggle_clamp/`, the force amplification short of
the toggle),
`the_crank_sliders_pin_reaction_converges_at_first_order_through_two_turns`,
`the_loop_cases_derive_the_same_moved`,
`a_pins_and_a_slots_jacobian_blocks_are_their_rows_central_difference`,
`a_planar_pins_third_row_is_zero_at_every_pose`,
`the_linkage_builds_with_its_pin_and_its_slot`,
`a_redundant_pin_is_refused_naming_the_pair`,
`a_change_point_at_rest_is_refused`,
`a_spatial_loop_is_refused_naming_the_later_batch`,
`a_mu_on_a_looped_joint_is_refused_and_its_drag_taken`,
`a_slot_whose_axis_is_along_its_line_is_refused` (the rows
and the start's refusals), `tests/cases/fourbar_drag/` (a
four-bar on a velocity drive with its rocker's pivot dragged, the
rocker's angle the drag-free linkage's),
`a_drag_inside_a_driven_loop_slips_at_the_loops_rate_through_a_reversal`,
`a_rate_a_loop_fixes_is_determined_and_a_free_loops_is_not`,
`a_drag_inside_an_undriven_loop_holds_it_against_a_weak_motor` (a drag
inside a loop),
`a_dead_point_with_friction_runs_and_is_not_warned` (a dead point with friction on the loop, run and not warned, the
fixtures
`tests/design/singular/dead_friction`,
`tests/design/singular/dead_friction_past` and
`tests/design/singular/dead_friction_mu0`),
`a_pin_or_a_slot_is_refused_by_name`,
`a_loop_raises_the_version_written` (the reader and the writer),
`the_energy_balance_holds_on_every_ladder_case`,
`the_energy_balance_holds_on_every_docs_example` (a pin does no work),
`loop_singular_is_one_event_through_a_change_point`,
`a_change_point_is_one_loop_singular_row`,
`a_spell_after_the_last_frame_is_the_stopped_runs_event` (the event),
`a_pin_run_writes_its_column_named_by_the_meta`,
`a_slot_run_writes_its_reaction_named_by_the_meta` (the outputs),
`each_ladder_loop_closes_to_its_closed_form_at_every_pose`,
`a_pin_the_drives_leave_open_is_refused_at_the_first_pose_past_eps_p`,
`the_toggle_draws_singular_at_its_toggle_and_none_before_it` (the design check),
`a_pin_scene_alone_and_its_run_answer_the_same_pins_and_slots` (the
viewer's pins, `ui/e2e/pin.spec.ts` drawing and naming them),
`docs/examples/15-linkage/claims.json` (a crank-rocker four-bar with a
motor and a load on its rocker: the rocker's sweep and the pin's peak
reaction) and
`the_linkages_sweep_and_peak_reaction_are_derived_from_its_scene`;
`a_least_norm_step_is_a_loop_singular_on_every_loop_whatever_row_made_it`.

## Twisted segments

A cord's segment may be twisted (1.9.0): its length is then the helix a
fibre runs between its two nodes, twisted about an axis by the turn of
one node's body against the other's. A twisted-string actuator's string
pair is one, a motor twisting it to shorten it; a fabric sleeve twisted
round what it covers is another. The segment is declared on the first
node of a route of two `end` nodes, as its `twist` (`scene-format.md`):
the cylinder the fibre lies on, its `axis`, a `point` on it (the body's
origin left out) and its `radius`, in that node's body's frame, with the
names, the meaning and the bounds a `cylinder` guide gives them, and
the `turns` laid at the scene's pose, signed and possibly a fraction.
The node's own `point` stays what an end's is: where the fibre is tied,
off the axis. Since 1.10.0 a route of several twisted segments over
`runner` nodes is a sleeve laid on its core ("Runners", below): each
runner carries the `turns` of the segment it starts, its cylinder the
runner's guide's. A `twist` anywhere else (on a `via`, a `wrap`, a
`drum`, the route's last node, or a segment to one of those) is refused
(65) by name.

- **Its twist angle** is `theta = 2 pi n0 + turn_A - turn_B`: n0 the
  laid `turns`, and each node's body's turn about the axis since the
  lay, the sum of the hinge coordinates along its chain (itself and its
  parents, "Parents and chains"), each counted from its value at the lay
  (a table that starts away from zero twists nothing at the start). A
  ring turning against a slide twists the segment; two bodies turning
  together on a hinge their chains share do not.
- **The parallel-axis rule.** Every hinge on either node's chain turns
  about the twist's axis: one turning about another axis would carry
  the axis round, and the angle would depend on the path taken, so a
  hinge more than 1e-6 rad off the axis is refused (65) naming the body
  and the angle. The bound is a scene's precision: axes and quaternions
  written to seven digits stay within it; an axis written to fewer
  digits can fall outside it, and is then refused.
- **Its length** is `P = sqrt(S^2 + (r theta)^2)`, S the reach between
  its two tie points along the axis and r its `radius`. **The radius is
  constant**: the fibre stays on the declared cylinder whatever the
  twist, the stretch or the tension. A real string pair's strands bed
  into each other and, twisted far, coil on themselves, and a stretched
  fabric thins; the model has neither (the hoop stretch round the tip
  and the ring is not in it either).
- **Its law** is the cord's ("Cords") on that length: its tension follows
  `EA` and `damping` on P against the segment's rest length, never
  negative, so a helix shorter than its rest length is slack and pulls
  nothing (the fabric never pushes). It is laid as every segment is, at
  rest, at a `pretension` or with `slack`, the helix at the lay its
  laid length. Its pull on the bodies is its tension times the length's
  derivative: on a body moving along the axis T S / P, and on a turning
  body a torque T r^2 theta / P (the twisted string actuator's statics,
  the motor's holding torque). Both enter Newton's Jacobian
  analytically, as a span's do, the geometric stiffness left out of the
  Jacobian and never out of the force. Its stored energy is the cord's,
  in `elastic`, and its damper's work in `damp` ("The energy balance").
- **Its pressure on its core** (1.10.0). A fibre at tension T wound at
  helix angle a (from the axis) on a radius r presses on the cylinder
  by `T sin^2(a) / r` a unit length of fibre: a helix is a geodesic of
  its cylinder, so all its curvature, `sin^2(a) / r`, is normal to the
  surface. Over the segment that sums to `N = T r theta^2 / P`, the
  same as the length's derivative against the radius, `T dP/dr` (the
  third partial of the P whose `dP/dS` is the pull and `dP/dtheta` the
  torque). N is a sum of magnitudes, never negative: over whole turns
  the radial pushes cancel as vectors, and Coulomb friction is the
  integral of mu times their magnitude. Half of it stands on each of
  the segment's two nodes. A segment between two `end`s presses on
  nothing the run reports, except through a `bears_on` (below); a
  sleeve's runners carry it as their normal force ("Runners"). A
  slack segment presses on nothing.
- **What its pressure bears on.** A twisted segment may name, in its
  `twist`'s `bears_on`, a `via` or a `wrap` of another cord on the body
  of the node that starts it (the blade strings' via inside the stack a
  sleeve covers). That node's holding bound gains `mu N`, mu the
  node's own (the friction table's for its cord and its body) and N
  the pressures bearing on it, in the capstan form it already has: it
  holds while `T_high <= e^(mu theta) T_low + mu N`, and slips at that
  bound otherwise. The added term moves with the sleeve's tension and
  twist, and enters Newton's Jacobian with its derivative over every
  coordinate N reads: the first coupling between two cords' node rows.
  A node on another body, or not a via or a wrap, is refused (65) by
  name (`scene-format.md`).
- **Its line** is the fibre's helix, sampled 24 pieces a turn: the route
  check judges the helix at each frame's own twist, not the chord
  between the tie points. `trajectory.npz` draws the cord along it with
  its point count fixed at the lay (that many pieces a turn of the
  twist laid, at least a turn's), so a segment twisted far past its lay
  is drawn coarser: the twisted-string example, laid untwisted, draws
  its stalled helix in one turn's pieces. A run without a twisted
  segment writes the cords' points as before.

`tendon.npz` gives the segment's tension in its cord's columns as every
segment's, and each twisted segment's `twist_angle` (rad) and
`twist_length` (m, P), named by `meta.twists` (`cord:j`, j the segment's
index in its route, several a cord in a sleeve); a run with none
writes neither, nor the key (`outputs.md`). Its slack is an event of its
own, `twist_slack` ("The events"), one a spell, and `cable_overload`
judges its tension as any segment's. The design check's `twist` class
refuses a segment stretched past its `max_stretch` at rest or at a pose
of the stroke, and notes where the poses find it slack ("The design
check"). The scene crate's writer writes a scene with a `twist` as
`"involve_scene": 6`, the format's newest; a scene without one is
written as it always was.

The viewer draws the segment as the fabric's tube of its radius between
its tie points, fibres on it at the frame's twist, coloured by its
stretch, and **draws its slack as folds** over the segment's own span.
The folds are a drawing: the run gives each segment's slack length, and
where the fabric gathers is where the segment is. One segment between
two ends places its slack nowhere finer than its whole span; a sleeve
over runners places it segment by segment where the solve puts the
runners ("Runners"). The folds' shape is the viewer's (`viewer.md`), as
a spring's coil is.

Proved by: `every_ladder_case_holds` (the four twisted cases, each
against its closed form: `tests/cases/twist_statics/`, a weight
hanging on a twisted cord, the ring's holding torque;
`tests/cases/twist_stroke/`, a ring and a tip by their tables, slack
exactly on the computed window; `tests/cases/twist_actuator/`, the
contraction lifting a weight; `tests/cases/twist_swing/`, the helix's
stiffness, at its step, half and a quarter of it),
`every_twist_case_derives_on_its_scene_and_moved`,
`the_twisted_strokes_plain_cord_twin_steps`,
`a_twisted_segments_dp_dq_holds_node_by_node_untwisted_mid_and_many_turns_moved`
(the Jacobian against a central difference),
`the_helix_ends_on_its_tie_points_and_lies_on_its_surface`,
`a_twisted_segment_on_a_hinge_about_another_axis_is_refused_by_name`,
`a_twisted_segment_written_to_seven_digits_runs`,
`a_twisted_segment_counts_its_turns_from_the_lay`,
`a_twisted_segment_runs_and_one_out_of_its_bounds_or_its_axis_is_refused_65`,
`a_twist_is_read_with_the_cylinder_guides_names_and_bounds`,
`a_twist_is_refused_by_name_off_a_routes_first_end`,
`a_twist_raises_the_version_written`,
`twists_leave_every_scene_before_them_byte_identical`,
`a_twisted_run_writes_its_columns_and_one_slack_event_a_spell`,
`a_twisted_segment_adds_its_angle_and_length_and_nothing_else_does`,
`twist_slack_is_one_event_a_spell`,
`a_twisted_segments_chord_through_a_rod_raises_no_route_through_body`,
`a_twisted_segment_is_refused_past_its_max_stretch_and_its_slack_is_noted`,
`a_twist_scene_alone_and_its_run_answer_the_same_twists` (the viewer's
twists, `ui/e2e/twist.spec.ts` drawing the tube and its folds),
`docs/examples/11-twisted-string/claims.json` (a motor stalled on a
string pair: its twist, its lift and the torque law) with
`the_twisted_strings_lift_and_torque_are_derived_from_its_scene`, and
`docs/examples/12-sheath/claims.json` (a sleeve's stroke: its slack
window, its depth, its max_stretch refused) with
`the_sheaths_slack_window_is_derived_from_its_scene`; the pressure and
`bears_on`: `a_sleeve_segments_pressure_is_its_law_and_its_gradient_its_difference`
(T r theta^2 / P against T dP/dr and its gradient against a central
difference), `a_via_a_sleeve_bears_on_holds_by_its_pressure` (the via's
added term mu N to three ulps, and a weight drawn under it held),
`tests/cases/sleeve_strings/` (a weight that slipped before the
sleeve tightened holds after, at the derived threshold) and
`docs/examples/13-sheath-core/claims.json` (the friction the sleeve
adds to the strings' via).

## Runners

A runner (1.10.0) is a point of a sleeve's fabric that slides along a
`cylinder` guide of its body, held there by friction. A sleeve is one
cord whose route is the ring's `end`, runners, and the far `end`, every
segment between them twisted ("Twisted segments"), so the fabric lies
on the core the guide declares. A runner is a node of type `runner`
with a `body`, the `guide` it slides along (one of that body's, a
`cylinder`: a guide that is missing, of another kind or on another body
is refused (65) by name, `scene-format.md`), its `point` as laid, and
the `turns` of the segment it starts. It stands between two twisted
segments, or between a twisted segment and an `end`, and nowhere else.

- **It is a material point of the fabric.** The cord does not run
  through it: it has no `s`, the cord's rest length on each side of it
  stays as laid, and it has no capstan row. Its unknowns are its place
  `z` along the guide's axis, measured from the guide's `point` (laid
  from the node's `point` projected onto the axis), and its turn `psi`
  about the axis. A segment's twist is its laid turns plus the turn of
  the node that starts it less the turn of the node that ends it, a
  runner's turn being its `psi` and an end's its body's.
- **Its normal force** is the pressure of the half segment either side
  of it: `N_k = T_k r theta_k^2 / (2 P_k) + T_k+1 r theta_k+1^2 / (2 P_k+1)`
  (each segment's `T r theta^2 / P` halved between its two nodes,
  "Twisted segments"). It is a sum of magnitudes and never negative.
  The half segment beside an `end` presses on that end, which is bonded
  and carries it.
- **Its friction.** Each of its two unknowns is held by Coulomb
  friction against the core, in the slide row's box form. Along the
  axis, it holds while the segments' net pull along the axis (each
  segment's `T S / P`) is at most `mu N_k`, and slides at that bound
  otherwise. About the axis, it holds while the net torque over the
  radius is at most `mu N_k`, and turns at that bound otherwise. mu is
  the friction table's for the cord's `material` and the guide's body's.
  A runner is massless, so its rows are statics, not momentum. Where
  both neighbours carry nothing it holds by the via's hold rule
  (`solver.node_drag` (1e-7) N s/m, "Friction at a node"). The bound moves with the
  tensions and twists, and enters Newton's Jacobian with its derivative.
- **What it does to a sleeve.** A sleeve held at its far end and pulled
  at the other is held by the runners in a chain. Each runner at its
  bound passes on `(1 - y) / (1 + y)` of the tension, with
  `y = mu theta / (2 max(cos a, sin a))` and `theta` its two
  half-segments' turn. As the runners grow many, the log of the ratio over
  the sleeve tends to the capstan's exponent divided by `max(cos a, sin a)`.
  The box binds the larger of the two slips, along the axis or about
  it, where the exact sleeve slips along the fibre. The sum's error is
  first order in one over the runner count. Beside a slack segment a
  runner holds its angle only while its taut neighbour's twist is at
  least `2 / mu` rad, and its place only while that neighbour's reach is
  at most `mu r theta^2 / 2`. So where the fabric bunches is decided by
  mu and the lay: on a rough core the slack piles beside the end that
  makes it, and on a smooth one it spreads.
- **Its track's ends.** At the guide's `z0` or `z1` a runner stops: it
  holds there whatever pulls it on, the end carrying the rest, and
  `runner_end` says so, once a spell ("The events").
- **Its pressure on what runs inside.** A runner may name, in its
  `bears_on`, a `via` or a `wrap` of another cord on its body. That
  node's holding bound gains `mu N_k`, as a twisted segment's
  `bears_on` adds its whole pressure ("Twisted segments"). Since the
  sleeve's tension sets N, a via the sleeve held at rest slips once the
  sleeve unloads.
- **The runner count is a resolution.** Between two runners the model
  knows only the segment's length, twist and tension. So a sleeve's
  runners are chosen as a mesh's elements are: halve the spacing and
  keep the coarsest count whose answer the next refinement leaves
  within the accuracy wanted. `docs/examples/13-sheath-core/` does so,
  and its `README.md` has the table.

`tendon.npz` gives each runner's `runner_z` (m, its place along the
guide), `runner_friction` (N, the friction holding it along the axis)
and `runner_normal` (N, `N_k`), named by `meta.runners`
(`cord:k:body:guide`), and each segment's `twist_angle` and
`twist_length`; a run without a runner writes none of them
(`outputs.md`). A runner's slips are booked as the energy record's
`node` at the work its two rows do: each is a Coulomb box on `mu N_k`
with the node drag, so a slip of `dz` along the axis books `(mu N_k +
drag) |dz|` and a turn of `dpsi` the same on the arc `r |dpsi|`, `N_k`
at the step's end. A runner that starts a step out of its box (a smooth
sleeve let go at a lay that is not its balance) jumps to balance rather
than slipping at its bound, and that step books the elastic energy the
jump releases. The design check notes a sleeve's pressure profile and the
friction it adds to each `bears_on` node ("The design check"). The
viewer draws the sleeve's tube in sections at the runners' places, each
segment's fibres at its own twist and its slack as folds in its own
span, and each runner as a collar named under the pointer with its
place, normal force and friction (`viewer.md`). A scene with a runner
or a `bears_on` is written as `"involve_scene": 7`.

The model has one guide kind for a runner, the `cylinder`. It does not
have fabric off its surface, folds as geometry, the fabric touching
itself, or the hoop stretch round the tip and the ring.

Proved by: `every_ladder_case_holds` (the three sleeve cases, each
against its closed form: `tests/cases/sleeve_friction/`, a sleeve held
by friction, its tension falling runner by runner by the chain's ratio;
`tests/cases/sleeve_bunch/`, the bunch, which runner locks first and
where the slack piles, at its step, half and a quarter of it, a rough core against a smooth
one and a ring feeding twist; `tests/cases/sleeve_strings/`, the
strings' via held by the sleeve's pressure at the derived threshold),
`the_energy_balance_holds_on_every_ladder_case`,
`the_energy_balance_holds_on_every_docs_example` (13-sheath-core's
runners turn at their bound),
`a_runners_slips_are_booked_at_their_rows_work_its_angles_too`,
`a_runners_normal_force_and_turn_are_its_half_segments_pressure`,
`the_runners_sum_approaches_the_capstan_integral_as_one_over_m_squared`,
`the_runners_jacobian_blocks_are_their_rows_central_difference`,
`a_runner_stops_at_its_tracks_end_and_the_end_carries_the_rest`,
`a_runner_builds_and_a_bears_on_resolves_to_its_node`,
`a_runner_and_a_bears_on_are_refused_by_name`,
`runners_leave_every_scene_before_them_byte_identical`,
`a_runner_run_writes_its_columns_named_by_the_meta`,
`a_runner_at_its_tracks_end_is_one_event_a_spell`,
`docs/examples/13-sheath-core/claims.json` (the sheath's stroke on its
core: it bunches at the ring, the pressure at rest, the friction added
to the strings' via and their slip) with
`the_sheath_cores_pressure_bunch_and_runner_count_are_derived_from_its_scene`.

## The step

The run steps the whole mechanism by backward Euler: each step finds the
state at its end (every free coordinate's rate, every inner node's place
on its cord, every stop's force and every friction force) such that
every equation balances there, by Newton's method.

- The step is `solver.step`, `solver.step_default` (0.0001) s
  when left out. It is shortened where needed to land on each output
  frame (`scenario.output_rate`), so a step longer than the frames'
  spacing is cut to it.
- The run's clock is a count of steps, not a sum: frame f is at f /
  `scenario.output_rate`, computed from f, and the steps from one frame
  to the next end at the first frame's time plus a whole number of
  steps, the last on the next frame itself. Where the step divides the
  frames' spacing (the default step into a hundredth of a second, a
  hundred steps a frame) every step is the step exactly, however long
  the run; where it does not, the last step before each frame is the
  part of a step left over, unless that part is under
  `solver.step_absorb` (0.01) of the step: then it is the last whole
  step's, which is that much longer (a `step` of 3.333333e-5 s at a
  hundred frames a second takes three hundred steps a frame, the last a
  nanosecond longer, not one more of a nanosecond).
- A step is accepted when every equation's residual is under
  `solver.newton_tol`, `solver.newton_tol_default` (1e-8) N
  (or N m) when left out. Newton has `solver.newton_max`
  iterations, `solver.newton_max_default` (30) when left out.
- A row's scale (since 1.24.0). A stop's, a contact's, a loop's, a
  coupling's and a law's row reads its gap over a compliance, `(g -
  g_ref) / gam`, so `newton_tol` on the row holds the gap to `newton_tol`
  times gam. gam is the row's own: h squared over the mass the row moves,
  seen along it, in the row's units (kg for a gap in metres, kg m^2 for a
  coupling's or a law's angle): of the free coordinates the row moves, the
  one it moves most, its mass over the square of its lever on the row (the
  heavier of two it moves alike, a free body's three shifts as one and its
  three turns as another), a law's its follower's, and a coordinate turned
  by others through a mesh without backlash carries their inertia with it.
  A coordinate a drive gives is no mass of any row's. Until 1.23.1 every
  row took h squared over the scene's heaviest coordinate, slide or hinge:
  a heavy slide a table held still beside small gears (a two-speed
  gearbox's report) asked
  each gear's band to a gap some ten thousand times finer than its own row
  resolves, and the step halved to float64's floor; an escapement's law
  held closed while a pin laid open closed in the first step (GitHub #25) read the
  carriage's mass for its light type bar's, and stopped. Both run now with
  no step halved. A held contact creeps by up to its own row's
  resolution a step, as before, at its own scale.
- A step that does not converge in those iterations is halved: it is
  taken again as two half steps, each of which may be halved again, at
  most `solver.halvings` (8) deep (the step over two to that power). A
  trial that would make a segment's rest length zero or less counts as
  not converging.
- At that smallest step, a Newton that cannot reach `newton_tol` is
  accepted all the same when every residual is within
  `solver.floor_ulps` (4) times the most one double of each quantity it
  depends on (the unknowns and the bodies' positions) could change it:
  the residual is as small as float64 resolves it there. So is a step
  at any depth where a taut cord has a `damping` at least the step: its
  stiffness in the step, `EA` / L0 times one plus `damping` / h, is
  then mostly its damping's, a double of a node's place or a body's
  coordinate moves its tension by that much (1.1e-8 N for an `EA` of
  twenty thousand newtons, damping 0.02 s, a step of ten microseconds
  and 0.2 m of cord, over the default `newton_tol`), and halving the
  step multiplies it by one plus twice `damping` / h over one plus
  `damping` / h, at least one and a half where `damping` is at least h
  and nearly two where it is many times h, so halving could never bring
  such a step under `newton_tol`. So is a step at any depth where a
  taut segment's tension resolves no finer than `newton_tol`: one double
  of the material coordinate at its ends moves it by `EA` / L0 times
  one plus `damping` / h, times that double, `newton_tol` or more, and
  that does not fall as the step is halved (the fuzz input found in 1.4.0, the smoke subset's `r4_broken` with a cord's `EA` raised to a
  million newtons, is such a step: before 1.4.0 each of its steps went
  down its whole halving tree, every part failing; its segment's
  resolution and its count of solves are a measurement on that input,
  recorded beside `a_cord_too_stiff_for_newton_tol_is_not_halved_to_the_floor`,
  not figures this page gives). Since 1.26.0 that tension is read
  through the rows that read it: a node whose row is the capstan law
  holds one segment's tension times `e^(mu theta)`, so the segment
  resolves to the largest such factor of its two nodes times the above
  (the ladder case `capstan_short_span`: a capstan via of seven turns,
  its factor e 95, into a 0.14 mm span of a cord of `EA` 5900 N: 95 times
  4.7e-9 N, 4.5e-7 N, where the span's own 4.7e-9 N read finer than the
  tolerance and each such step went down the halving tree; the mast
  lowering of the 1.7.1 issue, a capstan into a span as short, halves and
  rescues fewer steps since: its counts on 1.25.0 and after are a
  measurement on that issue's scene, recorded in the CHANGELOG's 1.26.0
  entry, not figures this page gives), and
  such a step stands where every residual is at its float floor or under
  `newton_tol`, as the rescue's Newton judges it. The bodies' positions a
  residual
  depends on are a cord's ends and, since 1.23.1, a
  spring's, a damper's and a force law's: each acts along the line
  between two world points, so one double of each end's largest
  coordinate moves its force by its stiffness in the step (a spring's
  `stiffness` plus its `damping` over h, a damper's `damping` over h, a
  magnet's slope, an engaged bumper's as a spring's, an open one's none)
  times that double, and a joint's row by as much again times how far
  the joint moves the line. A heavily damped bumper at the smallest step
  is a stiff spring: before 1.23.1 the floor did not count it, and a
  tester's hand drill stopped where its bumpers carried a hundred newtons. The
  iterate judged is the one with the least
  residual, where Newton's last has wandered off it. Such steps are
  counted: summary.md says "N steps accepted with the residual at
  float64's resolution (within 4 times one double's reach of every
  quantity it depends on)", and the run's line on stdout adds "N at
  float64's floor".
- A step in which a segment of a damped cord comes taut from slack (its
  length below its rest length at the step's start and above it at the
  end by more than a solve resolves, a strain of `solver.split_strain`
  (1) times `newton_tol` over the cord's `EA`) is split at that instant: its first part ends where the
  segment's length reaches its rest length, and the rest of the step is
  taken from there, so the damper pulls `EA` x `damping` x e' from the
  first step after the contact, where the law jumps (see "Cords"). The
  instant is located by solving the first part again: first at the
  instant the segment's strain, at its rate at the step's start, reaches
  zero, then on the bracket the solves leave (a solve that fails counts
  as past the contact, and a strain within the solve's resolution as
  short of it: a segment that reaches its rest length and is held there
  while the cord's other side is still slack does not pull until that
  side comes taut), until the bracket is within `solver.split_tol`
  (1e-6) of the step: each solve aimed at the instant a model of the
  strain predicts (the slack side's free motion, or the taut side's line
  after a taut solve and where the slack side is flat), and wherever the
  last two solves did not together halve the bracket, at its middle, so
  any three solves halve the bracket and `solver.split_iters` (60) solves
  locate any instant. The first part
  ends at the bracket's slack end, at most that share of the step before
  the contact and never past it, where the segment is a hair short of
  its rest length. Most splits take four solves; where a node holds the
  segment at its rest length its strain stands still until a kink, which
  no model aims at from the slack side, and the bisection finds it (up to
  37 solves over the v1.5 sweeps; until 1.4.0 the cap was eight solves, and
  596 of 3459 splits there ended at it with the first part up to 0.032 of
  the step short of the contact).
  No part is shorter than `solver.split_least`
  (0.00390625) of the step, the halving's floor: a crossing located
  nearer either end is taken as at that end, the step taken whole. A step is split at most
  `solver.splits_per_segment` (1) times for each segment; where several
  come taut in one step it splits at the earliest and the rest of the
  step may split again for another. Each part is a step of its own as
  far as converging goes (a part that fails is halved as any step is),
  but the clock does not count it: the two parts are one step of the
  count, the frame's time unchanged. An undamped cord's tension is zero
  where it comes taut and grows with its stretch, so its step is not
  split; nor is a segment that reaches its rest length and stays there
  while cord runs over a node, which ends its step a solve's resolution
  either side of it (a node's row resolves its slide to `newton_tol` x
  L0 / `EA`, a strain of `newton_tol` / `EA`), a crossing that places
  nothing. summary.md says "N steps split at the instant a damped segment
  came taut (each counted once above)", and the run's line on stdout
  adds "N split".
- Since 1.16.0 a step is also split where a law's follower reaches a
  crest of its table: a step that carries `body_a`'s coordinate over a
  crest and ends with the follower on the next face, below whose line it
  started, is split at the crest, the instant estimated along the step,
  its parts one halving deeper and the step taken whole at the halvings'
  floor ("Laws between joints"). These are counted with the others:
  summary.md says "N steps split at the instant a law's follower reached
  a crest of its table (each counted once above)", or both counts where
  both kinds split the run, and the run's line on stdout adds "N split".
  The damped segment's `solver.split` telemetry event is not written for
  them.
- A step that fails at that smallest step, its residual not at the
  floor, is solved once more before the run stops (1.7.1: slides
  stacked with drag, held by chain cords that go slack or come
  taut as the cascade hands over to the slides' friction). That rescue
  starts from the same guess, first with every node on its capstan law
  (a node between two segments that carry nothing slides at its drag's
  tension rather than holding, so its equation does not jump where a
  segment crosses slack with cord still running over it), then, where
  that fails, with the node holding as before. Each Newton step goes no
  further along its direction than where the first equation changes
  piece (a segment taut or slack, a node held or sliding, a slide stuck
  or slipping), and on from there with the other piece's slope; an
  equation already at float64's floor is not chased, and the step is
  accepted once every other is under `newton_tol`. Where both of those
  fail (a segment resting at its slack corner within one double of its
  strain, whose corner each Newton step would stop at while the residual
  stands elsewhere), a third pass rounds every node's and every undamped
  segment's corner by a force mu, so a step goes across a corner instead
  of stopping at it, and brings mu down as the residual falls; the step
  is still accepted only on
  the unrounded equations, as above. It acts first where
  the run would otherwise stop, so a run that never needs it is
  unchanged to the byte. Once it has solved a step, the run is armed
  for as many clock steps after it as half the clock's step holds
  steps at the floor, and each rescue
  that solves arms it anew: while armed, a step that fails at half the
  clock's step or less goes to the rescue at that length before it is
  halved again (1.7.2: through a handover every step failed the same
  way at each halving, and was halved to the floor and rescued leaf by
  leaf, minutes for a few milliseconds of the run; the clock's own step
  is still halved once first, so a step straddling the instant a
  segment goes slack is split there). Each rescue is a `solver.rescue`
  event under `INVOLVE_TELEMETRY` (the step's start and length, over
  the floor's for a rescue the arming gave, whether it was solved, how
  many passes it took, all three where the rounding ran, and its Newton
  iterations), and a rescued step accepted
  with an equation left at float64's floor (not one that converged under
  `newton_tol`) counts among the steps accepted at float64's resolution.
- Where the rescue fails too, the step is solved once more as a
  regularized step (since 1.24.0): every friction row (a joint's drag, a
  contact's tangent pair, a law's, a coupling's loss) takes the smooth,
  single-valued law f = -B v / sqrt(v^2 + v_t^2) in place of Coulomb's
  box, B the row's bound and v its rate, so the stuck row's force has one
  value at every rate and Newton a slope everywhere. Its transition rate
  v_t is the run's creep bound, `solver.soft_creep` (1e-6) m, over the
  run's duration and the row's lever (one for a point's rate, a turn's
  radius for a rate in rad/s): what the step gives up is stated, a stuck
  row creeps at most `solver.soft_creep` (1e-6) m at the farthest point
  it carries over the whole run while its load is within one over the
  square root of two of its bound (more as the load nears the bound), and
  a slipping row's force is short of its bound inside the transition
  only. It acts only where the run would otherwise stop, so a run that
  never needs it takes every step as before. A regularized step that
  solved arms the run as a rescue does: within the same count of clock
  steps after it, a step that fails at the rescue's depth is regularized
  there before it is halved deeper. Each regularized step is counted
  (`Counters::regularized`) and is a `solver.regularized` event under
  `INVOLVE_TELEMETRY` (the step's start and length, whether it was
  solved, its Newton iterations and the duration its rates came from).
  It reaches friction rows only, and a law's at a convex knot of its
  table, where both its rows close and the rigid step leaves the
  friction off, it keeps on, along the row the step enters (else, on a
  knot the step starts on, the row carrying the larger contact force)
  and bounded by that row's alone (#19's ratchet's wheel arriving at a
  holding face past the jam angle stops there at the scene and the
  variants its tests name, "Laws between joints"; the hold depends on
  the wheel's phase at the knot, and a value they do not name can stop).
  A step
  whose normal rows have no answer (a handover between faces of two
  bodies that move apart, GitHub #25's plate on its hinged trap) still
  stops, both attempts named; a body on four coplanar pads (#23) is one
  patch since 1.24.0 ("Contacts"). The rigid attempt's worst row is the
  row with the largest residual where its Newton stalled, not the row
  that blocked it: a step whose worst row is a normal row (a law's, a
  contact's) can still be solved by the fallback, where the stuck
  friction rows fixed the rate that row needed and their smooth law
  frees it. `tests/cases/soft_jam`'s step is one (its rigid worst row
  the law row of its ratchet's law, and the regularized step holds the
  wheel), and so was GitHub #38's held lock on 1.26.0 (a law's drifted
  gap closed against three stuck frictions; since 1.27.0 the gap is held
  and the step is rigid). summary.md's count line and the
  `friction_regularized` event name that worst row beside the rows the
  step smoothed (since 1.27.0). `solver.strict`
  (since 1.24.0, default false) restores the rigid verdict: the
  regularized step is not tried, and a step whose rigid solve and rescue
  fail at the floor stops the run, the message adding "the regularized
  fallback was not tried: the scene's `strict` (solver) is
  true". The rigid attempt is the same with it on or off, so a run that
  never needs the fallback is the same to the byte.
- When the Jacobian is singular (a pivot under `solver.singular_pivot`
  (1e-13) times the largest), the step takes the least-norm direction: a
  seated stop and a stuck friction on one joint share their load where
  the last step left it. These are counted as "least-norm directions".
  The determined-row rule ("Friction at a joint", since 1.24.0) settles
  the stuck rows whose rate the other rows fix, and four kinds of rows
  still take them (checked against the rule's code at 1.27.0, GitHub
  #44): two or more contacts between the same two bodies (a tote on
  three pads, a cup in two faces, a hub's arms on one face), whose
  friction keeps its stick; a joint's `drag` or a mesh's loss beside an
  engaged stop, which fixes a contact's rate and not a joint's; rows
  still singular once the rule has run, a loop at its dead point
  (`loop_singular`); and a seated coupling, law or stop, or a contact's
  normal, holding what other rows already hold (a law and a contact
  closed on one coordinate, "Contacts"). No output names the rows that
  took them: `involve run`'s count is the step's alone, and a run whose
  results hold with a count beside them is not wrong for it.

A step that fails even at the floor, in the rescue and regularized, stops the run: every file is written
with the frames up to the last whole one, `involve run` exits 1 with
"stopped at t = T s: TendonError: t = T s: the step does not converge at
h = H s: its worst row is the K row of E, residual R, not at float64's
floor (Q times it); nor does its regularized step (every friction row on
the smooth law): its worst row is ...", the second attempt's row in the
same words, and summary.md has an "ABORTED at t = ..." note
with the same words. Since 1.23.1 the message names the row of the step's
system with the largest residual when Newton stalled at that last step,
before the rescue: K is its kind (momentum, node, stop, friction,
runner, coupling, coupling loss, loop, contact, contact friction, law or
law friction, the words `INVOLVE_TELEMETRY`'s `solver.stall` event
writes) and E its element by the scene's names (`body "Lever"`, with its
coordinate on a joint of more than one, counted from zero in the joint's own order, `body "Lever" coordinate 1`; `cable "tape"'s node 1 (a via)`;
`stop "Frame.seat|Lever.under"`; `coupling "rack"`; `pin "knee"` or `slot
"guide"`; `contact "latch"`; `law "click"`). R is that row's residual in
its own unit, and Q its ratio to the row's floor, `solver.floor_ulps` (4) times one double's
reach of every quantity it depends on (the measure a step accepted "at
float64's resolution" holds every row to): "at float64's floor" where Q
is at most one, so the row is as close as float64 resolves it there and
another row kept the step from being accepted, "not at float64's floor"
otherwise (a worm turntable, its self-locking worm overhauled by the
table it drives, stops on `the coupling loss row of
coupling "worm"` and its regularized step on `the friction row of body
"Table"`, each residual many orders above its floor; the 1.23.0
tester's tape dispenser, which stopped on its latch's friction row, and
#19's ratchet, its wheel driven into a holding face past the jam angle,
run since 1.24.0 through their regularized steps, and #23's tote on
four coplanar pads since 1.24.0 as one patch, "Contacts"), and "its floor not read" where no ratio could be
formed (the row's floor read as zero, or not read at all). Since 1.27.0 a
row whose residual is its whole load says so in place of the ratio:
`residual R, its whole load: an active-set cycle (the row's force set and
released in turn), which a larger newton_tol or a smaller step
(solver) may settle`. That is a row that carries a force (a stop,
a contact, a law, a coupling or its loss, a loop, a friction row; not a
momentum, node or runner row) whose residual is its own force to the
bit, the side of its equation that reads the force alone: a law's or a
stop's row open (`r = l`), a coupling's loss row inside its band (`r =
f`). Newton on that side, whose row is linear in the force, sets the
force to zero in one step, so a last iterate still carrying all of it
has the row read open with the load it was given engaged: the rows'
active set has not settled. Its ratio to its floor would be the load
over a few doubles of itself, about 1e15 whatever the row, which says
nothing ("Choosing `newton_tol`" below). Since 1.27.0 too a coupling's
loss row stalled at the corner of its friction's box says so in place
of the ratio: `residual R, at its friction's corner (its stick and its
slip leave the same residual, body "A" turning): a self-locking mesh
driven past its hold, which neither newton_tol nor a smaller step
settles (docs/model.md, "A self-locking mesh driven past its hold")`.
That is the loss row of a self-locking mesh (efficiency under one half)
whose `body_a` is free, its residual its
stick side's (`body_a`'s rate times the row's mass over the step) or its
slip side's (its force past its bound) to the bit, `body_a` not at rest,
and its trial force at its bound within a tenth of that residual: there
the two sides differ by that much alone, so neither is the step's
answer, and the ratio, a rate's or a force's over a few doubles of it,
says nothing either ("A self-locking mesh driven past its hold" in
"Couplings"). A stop
whose solve failed before Newton stalled says only the first clause, up to `h = H s`. The step it
fails at is the step over 2 to the `solver.halvings` (8), whatever the
step is, so a shorter `solver.step` does not help a step that
fails for its model's sake. Before 1.3.0 the case a maker met was a
damped cord's catch over a via or a wrap ("Cords"); that catch runs now,
and so does a damped cord's relaxing over a node with both its segments
stretched and carrying nothing ("Friction at a node"); so does a stiff,
heavily damped cord at a short step, which stopped there too (a catch
with friction at its node, an `EA` of twenty thousand newtons, damping
0.02 s, a step of ten microseconds: its tension's resolution over
`newton_tol`, the halving only making it coarser). Where a run still
stops so and its cord is stiff and damped, a larger
`solver.newton_tol` (3e-8 N for that cord) is the way round
it, at that tolerance's cost in every step.

**Choosing `newton_tol`.** It is the residual every row of the step is
accepted at, each in its own unit (N on a slide's momentum row, N m on a
hinge's), so it is the run's force resolution, and two judgements read
it: an open contact's force is zero to it (`contact_close` and
`contact_open`, "The events"), and a law's gap is held to its reach on
the row, `newton_tol` times its row's own scale (`law_open`; "A row's
scale" above). Leave it at its default unless a run stops with "the step
does not converge" on a row "at float64's floor", or on a row "its whole
load: an active-set cycle" (below). The first row cannot be
resolved to the tolerance in float64 at the scale its stiffness gives it
(the stiff damped cord above, a stiff bumper, a heavy chain's rows), and
a larger tolerance is the way round it, as it is for that cord. Raising
it coarsens both judgements by the same factor. A stop "not at
float64's floor" names a row far from its floor, which the tolerance
does not decide, but for one stop that says what it is instead (since
1.27.0): a row whose residual is its whole load, "an active-set cycle"
(the message above). There Newton has the row engaged at one iterate and
released at the next, and the tolerance does decide it: a larger one
accepts the engaged side at a coarser residual, and the cycle settles.
A smaller step changes the row's scale and the step's start and may
settle it too, but need not. GitHub #40's deadbeat clock is the case:
its escapement's `exit` law is locked on a dead face, carrying 4.08e-5
N m, as the winding dog lets go at 7.1678 s. At the default
`newton_tol` the step there stalls with the law row's residual its
load. With `strict` the run stops so, the message naming the cycle.
Without it the regularized step takes that step, and the run ends at
about two and a half times the wall time the scene takes at a hundred
times the default (four times on 1.26.0, whose steps also went down the
halving tree on the clock's law rows at their float floor, "A follower
held at a fine step"). At ten times the default it runs with no
regularized step; at a hundred times it runs rigid with none. At half
its step and the default tolerance it stopped on 1.26.0, at 4.5868 s, on
the same cycle on its `entry` law, its regularized step too; since
1.27.0 it runs to its end, the law rows let off at their floor, but at
some forty times the control's wall time, so the tolerance is the
remedy to try first. The
worm turntable above is not such a stop, and the tolerance does not
decide it. Its Newton crawls onto the corner of the mesh's loss row, the
trial force at its bound to the last double, where the row's stick side
(the worm's rate times the row's mass over the step) and its slip side
(the force past its bound) leave the same residual, 0.00451 N m, with
the worm still turning. The stop names the stick side, a rate's
residual, whose ratio to its floor is about 1e15 by the same arithmetic
(the rate over a few doubles of itself), so the ratio says nothing there
either, and since 1.27.0 the stop says the corner instead (the message
above); at ten, a hundred and a thousand times the default tolerance the
run stops sooner, on the same row. What the mesh does there is "A
self-locking mesh driven past its hold" ("Couplings").

A stop's or a contact's row that the arithmetic cannot resolve to
`newton_tol` is not halved for it (since 1.24.0), nor a loop's (a pin's
or a slot's, whose reach is its two world points' doubles alone), nor
since 1.27.0 a law's (its gap resolves to one double of
q_b, of the line's value and of q_a times the line's slope, and at a
knot where both of its rows are engaged each row's to both lines'
together, the two lines meeting only as finely as the coarser
resolves; "Laws between joints", "A follower held at a fine step"). Its row is its gap over
its own scale (the step squared over the mass it moves, "A row's scale"
above), and the gap resolves to no finer than one double of each world
point it is measured between and one double of each coordinate those
points are posed from, times the gap's rate on it: a hinge turned
through tens of radians reads its angle to about 7e-15 rad, near 1e-16 m
at a lever of a centimetre. Over a heavy part's scale at a short step that is more than
`newton_tol`, and halving the step makes it four times more each time. A
step whose Newton stalls with such a row within `solver.floor_ulps` (4)
doubles of its reach and every other row under `newton_tol` is accepted
at that step, counted among the steps accepted at float64's resolution.
GitHub #28's two-speed gearbox, whose dog clutches each join its heavy
output to a light gear on the same axis, stopped at its second dog's
catch on 1.24.0's own row scales until this, after rescuing nearly every
step from its first dog's catch on; it runs to its end, the dogs
catching as on 1.23.1. The Newton is not cut short for it: a stalled
step spends its iterations first, so such a run takes the longer for it
(that gearbox about seven times 1.23.1's wall time).

A run without `damping` rings for as long as it runs, and takes its
steps all the same: `building-scenes.md`'s counterweight, without
`damping` and with its counterweight against its top stop, runs `20` s
at the default step, `200000` steps, the car hanging on the ringing
cord.

A run also stops, exit 1, on an interrupt, `--max-steps` or `--max-wall`, its
summary.md saying "stopped: ... at t = ...".

A run that finishes prints one line: "F frames, E events, S steps (H
halved, N Newton iterations, L least-norm directions), W s -> path";
summary.md has "mode tendon: S steps of h s (H halved), N Newton
iterations, F frames".

The step is implicit and damps: a bounce or a swing loses a share of its
energy each step, more as the step grows against the motion's period. To
know whether a number is the mechanism's or the step's, halve
`solver.step` and run again; what does not move is the
mechanism's. A few mechanisms answer the step's rounding with a change
of their own: mk2's stick-slip friction sweeps (the reference set's
`L5/sweep_mu*`, steps of a millisecond) moved 0.0136 rad mid-run, of 71
rad turned, when 1.3.0's counted clock shifted their step ends by a
tenth of a picosecond, three times the 4.6e-3 rad a linear response to
that shift gives, and came back to within 1.4e-4 rad by the last frame
(measured in 1.3.0): the stick-slip is chaotic there, so a change that
moves such a run mid-run is the mechanism's sensitivity, not a change of
the solver's.

Proved by: `the_step_defaults_are_the_solvers`,
the least-norm directions that remain:
`a_body_on_three_friction_pads_takes_least_norm_steps`,
`a_least_norm_step_is_a_loop_singular_on_every_loop_whatever_row_made_it`,
`a_law_and_a_contact_closed_together_are_warned_and_their_peer_is_not`;
a rigid worst row that is a normal row, solved by the fallback:
`the_fallbacks_cases_say_each_softened_row_and_the_rigid_worst_row`
(`tests/cases/soft_jam`'s law row);
`tests/cases/coupling_idle_band/` (the two-speed
gearbox's gears at their bands' edges, no step halved), `tests/cases/law_pin_lay/` (GitHub #25's law held closed beside a pin laid open, no step
halved), `tests/cases/contact_dog_catch/` (GitHub #28's dog clutch caught after tens of radians, its contact row
coarser than the tolerance, the dog's force against the closed form),
`tests/cases/law_fine_step/` (an escapement at a step under
its law row's crossover, the wheel carried into each foot and held,
run to its end),
`a_gap_rows_reach_counts_each_coordinates_double_times_its_rate`, `a_pins_and_a_slots_jacobian_blocks_are_their_rows_central_difference`
(each loop row's own gam, its Jacobian exact),
`a_coupling_at_backlash_zero_is_the_equality_and_takes_no_least_norm_direction`
(a mesh without backlash's train mass),
`a_stop_that_does_not_converge_names_its_worst_row`,
`stall_rows_of_every_kind_name_their_element`,
`a_row_stalled_with_its_whole_load_names_an_active_set_cycle` (a law
row and a coupling loss row stalled with their whole loads, said as an
active-set cycle with its two remedies),
`a_loss_row_stalled_at_its_boxs_corner_names_the_corner` (a coupling's
loss row stalled at its box's corner, said as the corner with the
section that says what the mesh does),
`stall_row_reads_the_cycle_on_the_rows_own_load` (the stop's own path
reading the row's load from the iterate, row for row),
`the_counterweight_pushed_at_0_7_s_runs_to_its_end`,
`the_counterweight_900_m_out_runs_to_its_end`,
`a_residual_within_one_double_of_its_root_is_at_the_floor`,
`a_residual_at_float64s_floor_is_accepted`,
`a_cord_too_stiff_for_newton_tol_is_not_halved_to_the_floor`,
`a_coarse_segment_is_one_double_of_its_ends_over_the_tolerance`,
`a_coarse_segment_weighs_its_tension_by_its_nodes_capstan_factor`,
`tests/cases/capstan_short_span/` (a capstan into a 0.14 mm
span, its slip taken with no step halved,
`a_capstan_into_a_short_span_slips_with_no_step_halved`; its figures
on this page derived from its scene,
`the_step_pages_capstan_figures_are_capstan_short_spans`),
`indeterminate_pair_takes_the_least_norm_step`,
`the_floor_line_says_what_the_check_proves`,
`exit_1_a_run_that_stopped`,
`a_damped_cord_coming_taut_one_segment_first_runs`,
`a_heavily_damped_catch_is_split_at_its_contact`,
`the_split_line_is_said_only_when_a_step_was_split`,
`the_locate_lands_on_the_slack_side_within_its_tolerance`,
`a_crossing_held_at_its_rest_length_is_located`,
`the_locate_halves_its_bracket_in_any_three_solves`,
`a_stop_closing_far_out_is_taken_at_its_step_as_a_coarse_gap_row`,
`a_stiff_damped_cord_at_a_fine_step_runs`,
`fixed_reach_is_one_double_of_the_cords_ends`,
`fixed_reach_is_one_double_of_a_force_elements_ends` (a
spring's, a damper's, a magnet's and a bumper's reach, engaged and open),
`a_damped_bumpers_reach_runs_14s_scene_past_its_stop` (the hand
drill, past its stop of before),
`fourteens_minimal_stops_on_a_friction_row_past_its_stop` (its issue's
minimal, whose stop at a wheel's rest under friction the reach does not
decide),
`a_cords_run_at_its_float_floor_runs_without_the_positions_reach`,
`a_stiff_cords_run_at_its_float_floor_needs_the_positions_reach`,
`docs/examples/9-counterweight/claims.json` (the long undamped run),
`a_long_runs_frames_are_counted_steps`, `steps_to_counts_a_frames_steps`,
`an_interrupt_at_a_fixed_step_writes_every_file_marked_stopped`,
`caps_stop_a_run_as_an_interrupt_does`, `every_ladder_case_holds` (the ladder harness's run-twice rows, where determinism moved in 1.4.0),
`t_1_step_hang` (full tier), `t_1_step_capstan` (full tier),
`t_1_step_drum` (full tier),
`the_rescues_first_pass_has_no_hold_rule_jump_where_a_segment_crosses_slack`
(the jump the rescue's first pass removes, derived from a scene's
constants), `a_rescue_is_counted_and_written_as_a_solver_rescue_event`
(each rescue counted, and written as a solver.rescue event under
INVOLVE_TELEMETRY), `a_smoothed_rescue_is_counted_and_written_with_its_third_pass`
(the third pass counted, and written with all three passes),
`smooth_max_is_max_at_zero_and_within_mu_of_it` (the rounding within mu
of its corner, and none in the unrounded equations),
`a_solved_rescue_arms_the_run_at_rescue_depth_for_rescue_armed_clock_steps`
(the arming, derived from a scene's step and the halvings: no rescue
before the floor until one has solved, none at the clock's own step,
each within its clock steps of the last, fewer halvings than unarmed),
`handover_corners_crawl_halves_each_failed_clock_step_at_most_solver_halvings_times`
(a crawl's clock step halved no more times than the halving allows
along one path down its tree, where 1.7.1 halved handover_corner's
crawl to the floor leaf by leaf),
`every_ladder_case_holds` and
`the_energy_balance_holds_on_every_ladder_case` (the ladder cases
friction_handover and chain_catch: a chain letting go of slides held by their drag, and a
slack chain coming taut across stuck slides, both run through their
rescued steps; handover_corner: the chain letting go with a segment
resting at its slack corner, run through the rescues the arming gives;
unarmed, as 1.7.1 ran it, through its third pass);
`a_contacts_force_at_the_solvers_zero_writes_no_event` and `a_held_law_at_its_reach_writes_no_law_spell` (the two judgements the tolerance sets);
`tests/cases/soft_cup/` and `tests/cases/soft_jam/`, run by
`every_ladder_case_holds` and walked by
`the_energy_balance_holds_on_every_ladder_case` (GitHub #21's
disc in a two-face cup and #19's wheel jammed at its law's face, its
arrival the walk's catch at a convex knot,
each stopping before the regularized step and running through it, seated
or held, its creep within the bound, at least one step regularized;
#22's crank-rocker through its dead point was the third until 1.24.0
settled it rigidly, `tests/cases/dead_point_rub/`), `no_run_but_the_fallbacks_cases_regularizes_a_step` (every
ladder case, docs example and smoke run takes none),
`only_the_fallback_and_the_test_hook_set_the_soft_mode`,
`the_fallbacks_span_is_the_runs_duration_and_never_under_a_step` and
`a_regularized_step_is_counted` (the count, and the duration the rates
come from), `the_jam_holds_across_its_loads_friction_and_grids` (#19's
jam at the loads, friction and frame rates the knot's earlier rules
stopped at), `soft_incline_creep`, `soft_slide_decel` and
`soft_hinge_hold` (the law's creep and its deceleration in closed form),
`the_cup_under_strict_stops_naming_the_setting_and_the_fallback` (#21's
cup under `strict` stops, the message naming the setting and the
fallback; with it false it runs) and
`strict_moves_nothing_where_the_fallback_is_not_needed`.

## Regularized friction

Rigid bodies with Coulomb's friction have configurations with no answer
and configurations with several: a free body held between two faces
with friction on both, a self-locking worm lowering the load it
overhauls, a ratchet's wheel driven into its pawl's face past the jam
angle (a crank-rocker started at its dead point with a stuck friction on
its rocker was one until 1.24.0's determined-row rule, "A row whose
rate the other rows fix" in "Friction at a joint", settled it rigidly). There the rigid step's Newton has nothing to
converge to, and before 1.24.0 the run stopped with "the step does not
converge". Since 1.24.0 such a step is solved once more with every
friction row regularized ("The step"): a joint's drag, a contact's
tangent pair, a law's friction and a coupling's loss each take the smooth
law `f = -B v / sqrt(v^2 + v_t^2)` in place of Coulomb's box, B the
row's bound and v its rate. The rigid step is always tried first, so a run
that never needs this takes every step as before, to the byte.

**The transition rate is derived, not tuned.** v_t is the creep bound
`solver.soft_creep` (1e-6) m over the run's duration T and the row's
lever (one for a point's rate, a turn's radius for a rate in rad/s): at
a stuck row's farthest point it is the bound over T, so over the whole
run a row whose load stays within one over the square root of two of its
bound creeps at most the bound, a length the drawing resolves (the
depth past a face that is an event). A load nearer the bound creeps more,
as `v_t s / sqrt(1 - s^2)`, s the load's share of the bound; a slipping row
is Coulomb's once its rate is past the transition.

**The answer near such a step is the regularized one.** From a
regularized step on, the run is the answer of the smooth law at that
step, not of the rigid one, which has none there: a held part may have
crept by up to the bound, the friction's force at the step is the smooth
law's, and the energy balance books the change of model at that step
("The energy balance"). A run with regularized steps says so in four
places, and a run without writes none of them:

- summary.md, after the rescue's line: `N steps solved with friction
  regularized at v_t = V m/s` (V the bound over T, with what it comes
  from) and, since 1.27.0, `the first at t = T1 s, where the rigid step's
  worst row was the K row of E`, the row the rigid attempt could not
  settle at the first such step (often not a friction row: a law's
  normal row on a held lock, a coupling's loss row on a self-locking
  worm); then `largest creep under the regularized friction: C m at the
  farthest point of the K row of E`, the friction row that crept the most
  over the run's regularized steps and how far, its creep its travel at
  its farthest point while its smooth law held it below its bound by more
  than `newton_tol`, or `none`; since 1.27.0, where that creep passes the
  bound, a line saying by how many times, with the row's largest load
  share s while it crept (the creep grows as `s / sqrt(1 - s^2)`: a
  locking cam held near its bound in #41's indexing table crept hundreds
  of times the bound, and the summary said nothing); and, since 1.27.0,
  one line per row the fallback softened (one that carried a bound in a
  regularized step), `regularized the K row of E: N steps, slip at its
  bound P m, creep below it C m`, its regularized steps, its travel at
  its farthest point while at its bound to `newton_tol` (sliding as
  Coulomb's would, not creep: until 1.26.0 counted nowhere, so a
  self-locking worm's loss row taken to its bound at every band catch, the
  mesh let go, was in no line) and its creep;
- the run's line on stdout, `, N regularized`;
- a `friction_regularized` event at the end of the first such step,
  naming the row it softened, the friction row that crept the most in it
  (else the one held farthest below its bound): its kind (`row`), its
  contact, law or coupling by name, v_t, and since 1.27.0 the rigid
  attempt's worst row there (`rigid_row`, `rigid_element`) ("The events",
  and `outputs.md`);
- the viewer, which says, marks and frames that event as it does a
  loop's.

`solver.strict` (default false) restores the rigid verdict:
the regularized step is not tried, and the run stops where the rigid
step and the rescue fail ("The step"). The fallback reaches friction
rows only: a step whose normal rows have no answer (a handover between
faces of two bodies that move apart, #25's) still stops, both attempts
named; a body on four coplanar pads is one patch ("Contacts").

Proved by: `soft_joint_rows_jacobian_is_its_central_difference`,
`soft_contact_rows_jacobian_is_its_central_difference`,
`soft_law_friction_rows_jacobian_is_its_central_difference`,
`soft_coupling_loss_rows_jacobian_is_its_central_difference`,
`the_smooth_sign_is_its_closed_form`, `soft_incline_creep` (a stuck
row's creep rate in closed form), `soft_slide_decel`, `soft_hinge_hold`
and `only_the_fallback_and_the_test_hook_set_the_soft_mode` (the smooth law, its Jacobian and its creep);
`tests/cases/soft_cup/`, run by
`every_ladder_case_holds` (GitHub #21's disc held in a
two-face cup, stopping before the regularized step and running through
it, its creep within the bound; #22's crank-rocker through its dead
point was its twin until 1.24.0 settled it rigidly), `a_regularized_step_is_counted`,
`the_fallbacks_span_is_the_runs_duration_and_never_under_a_step` and
`no_run_but_the_fallbacks_cases_regularizes_a_step` (every
other ladder case, docs example and smoke run takes none);
`the_fallback_logs_its_first_step_its_row_and_its_creep`,
`the_log_books_slip_at_the_bound_creep_below_it_and_each_rows_steps`,
`a_regularized_slide_books_its_slip_at_the_bound_and_its_creep_below_it`,
`the_regularized_lines_are_said_only_when_a_step_was_regularized` and
`a_regularized_run_counts_shows_and_names_its_softened_row` (the summary's lines, stdout's count and the event, on the cup, and
none on a rigid run).

## The start checks

`involve check` and `involve run` (before its first step) make two
checks, in order; the first that finds anything refuses the start (exit
2). Each event is printed on stderr, then a line beginning "refused to
start"; `run` writes only events.csv and summary.md, whose note reads
"REFUSED TO START: guide_off_mesh at t = 0 (check.py / design.py)" (the
kinds that refused) before the events.

- `path_invalid`: a particle cable (the particle solver's `cables[]`)
  laid through a body's mesh; since 2.0.0 no scene has one, so it finds
  nothing. A cord is never judged here: a cord laid through a part
  starts, and the run reports it as `route_through_body` from its first
  frame (and the design check as `cord_clearance`).
- `guides_on_mesh`: every guide of every body against the body's own
  mesh, in the body's frame. A guide passes when its nearest sample lies
  within `start.guide_tolerance_deflections` (2) declared
  `mesh_deflection`s of the mesh, at least `start.guide_coverage_least`
  (0.75) of its samples lie on the mesh (within
  `start.guide_tolerance_deflections` (2) times the deflection the
  mesh's own facets show there, never less than `mesh_deflection`), no
  sample is inside the part by more than that, and it faces out of the
  part. A guide that fails is a `guide_off_mesh` event. A guide that
  passes with samples off the mesh (a face across a notch) is a
  `guide_uncovered` warning, and one too fine to resample past
  `start.guide_dense_most` (4194304) samples a `guide_not_resampled`
  warning: both printed, neither written to the run's files, neither
  refusing.

`involve check` names the fix for a guide off its mesh (since 1.25.0):
after each `guide_off_mesh` event's line, unchanged, it fits the body's
mesh as `involve guides` does (the deflection inferred) and prints the
patch of the guide's kind whose surface lies nearest the guide's
samples, "guide `bar` is 1.0e-3 m off its mesh; the cylinder fitted
there has radius 0.015 about (0, 1, 0)" on `docs/examples/8-mesh` with
its guide's `radius` made 0.016, then that patch as a `guides[]` entry
named as the guide, which passes the check where it is pasted. The
distance is the guide's samples' largest from the fitted surface (at
most `fit.hint_samples_most` (4096) of them), the lengths are rounded
where the patch's tolerance resolves them and the directions at that
tolerance over its size. A patch farther than the guide's own size
(half its samples' bounding-box diagonal) is another feature: then the
line says that no patch of the kind is kept within that reach ("kept":
a patch the fitter finds there and the start check's rule withholds,
as `involve guides` withholds it, is not offered), and how far off the
guide is where the event points. A guide that lies on a patch's surface
(within its tolerance, the patch's extents not clamped) and whose range
runs past the patch is told so however far it runs: with `z1` moved
past the post's end on the same example, "guide `bar` is 3.5e-2 m off
its mesh; the guide's range runs 3.5e-2 m past the cylinder fitted
there, which has radius 0.015 about (0, 1, 0)", the post's cylinder
ending 3.5e-2 m before the guide's `z1` along its axis. `check --json`
writes
the refusal's document on stdout, `{"refused": N, "guide_off_mesh":
[...]}`, each hint with the body, the guide, `off`, `near`, `fitted` (the
entry, or null) and `says` (the line). `involve pack` prints the same
lines as `check`; `involve run` prints no hint; events.csv and
summary.md do not change.

A scene with guides and no `mesh_deflection`, or a body with guides and
no mesh, is not valid (65). Before both checks, each stop's two faces
are held to face each other at the scene's pose (the stop's rule,
"Stops"): a face whose `normal` is written flipped points into its part,
which `guides_on_mesh` would count as `facing_wrong` and refuse as
`guide_off_mesh`, so the stop's rule is judged first and the scene is
refused (65) with the stop's own words, "stops[i].face_b:
expected two faces whose normals oppose ...; found stop A.f|B.g: the
faces do not face each other (normals not opposed); adjust: flip ..."
(since 1.21.1; the path and the adjustment since 1.25.0). A scene the
model cannot be built from (a body with nothing to move, a stop
whose faces are not opposed, a motor on a slide) is refused by `check`
with `run`'s words and status (65); since 1.23.1 so is one the lay
cannot place (a spring whose preload over its stiffness leaves no rest
length, a spring or force law laid with its two ends at one point). A
bumper laid compressed is the design check's REFUSE at `check`, and
a refusal (65) at `run`.

`--no-check` skips the start checks and the design check; the run's
monitors still report what happens, and a finished run's stdout says
"checks skipped (--no-check)".

Proved by: `exit_2_a_scene_the_start_checks_refuse`,
`exit_65_check_refuses_what_run_refuses`,
`exit_65_a_flipped_stop_normal_names_the_stop`,
`docs/examples/8-mesh/claims.json` (a guide on its mesh, and off it),
`a_guide_moved_off_its_mesh_is_refused` (full tier),
`a_guide_far_off_a_coarse_mesh_is_not_resampled_past_the_cap` (full
tier), `start_checks_pass_where_the_manifest_says` (full tier),
`refusals_equal_the_reference` (full tier),
`a_guide_off_its_mesh_names_the_cylinder_fitted_there`,
`a_guide_with_no_patch_of_its_kind_near_says_so`,
`a_guide_whose_range_overruns_its_cylinder_is_told_by_how_much`,
`a_guide_on_a_withheld_patch_says_none_is_kept`.

## The design check

`involve check` always runs the design check once the start checks pass,
and prints its findings as a table (or JSON with `--json`). It judges
the scene as a design without stepping it: the routes laid at rest (the
run's own start) and at the stroke's poses, `design.stroke_poses` (16)
more evenly to `scenario.duration` plus the times each angle table
reaches its least and its greatest value. At each, a joint a table or a
rate gives is where its drive puts it then, without solving; every other
joint is held at its scene pose (a joint only a motor moves too, and a
note says so). Between two poses the routes are re-laid in sub-steps of
at most `design.hinge_substep` (0.39269908169872414) rad of any body's
turn on the hinges up its chain, summed (a screw's turn, a ball's and a
free body's are not counted).

A closed loop (pins and slots) is closed at every pose: the joints its
rows read that no drive gives follow the drives. At each sub-step,
Newton on the loop's rows moves them from where the last sub-step left
them, at most `solver.newton_max_default` (30) iterations, stopping when
the largest gap stops falling; each direction is the run's own (LU, or
the least-norm solve where the rows are singular or outnumber the free
joints). A sub-step Newton cannot close within eps_p
(`scene_bounds.PIN_GAP.high` (1e-6) m), or over which any body turns more
than the larger of the sub-step's turn and the drives' own turn over it, is halved, at most
`solver.halvings` (8) times. A loop no drive's table or rate moves (a
motor alone) is held at rest with its joints, under the motor's note.

Each finding has a level:

- REFUSE: the design cannot work as the model says. Enforced, a REFUSE
  stops `involve run` before the solve (exit 2): stderr has a line
  "design REFUSE class:region at t = ... s: reason -> adjustment" for
  each, then "refused to start (the design check)", and summary.md's
  note reads "REFUSED TO START: stop at t = 0 (the design check)" (the
  classes that refused) before the findings.
- WARN: worth a look; never stops a run. Enforced, WARNs become notes in
  summary.md.

The check is enforced by the scene's `design_check: true` or by
`--design` on `run` or `check`. Not enforced (the default), `involve
run` does not run it and says "design check not enforced" on stdout, and
`involve check`'s status ignores it. `acknowledged` patterns (a shell
pattern on a finding's `class:region`) make the findings they match
NOTED: shown with the pattern's reason, never refusing, never warning.

**The rows the check notes itself (2.0.0).** Three rows are NOTED with no
pattern, their `noted` reading "by the check itself: a note, never a
warning or a refusal": each says the picture is wrong where the run is
not, so each is counted in `noted`, never stops a run (enforced, it is a
NOTED line of summary.md), and an `acknowledged` pattern that matches it
puts its own reason there instead.

- A law with no `point` (`law`, region `law NAME: no point`, at the
  lay): "the profile is drawn from the follower's origin; give `point`".
  The viewer draws the law's profile from `body_b`'s origin, seldom where
  the follower touches; the law's pressure angle is not judged either (a
  note says so).
- A force law's end off its part (`spring`, the force laws' class, region
  `force NAME: point_a` or `point_b`): an end whose point, in its body's
  frame, is outside that body's mesh by more than the touch tolerance
  (the scene's `mesh_deflection`, else `design.touch_tol` (1e-06) m), by
  the mesh's nearest face; the reason names the end, the body and the
  distance in millimetres, the adjustment the mesh's nearest point. The
  viewer draws a bumper's disc or a magnet's mark there, floating beside
  the part. An end on the world or on a body with no mesh is not judged;
  a point inside the mesh or on it is on the part.
- A cord touching nothing (`cord_clearance`, region `CORD/touches
  nothing`, at rest): every node on a fixed body and, at rest, outside
  every body's mesh by more than the touch tolerance (a wrap's or drum's
  node judged at its centre, the point the scene gives): "every node is
  on a fixed body and outside every mesh: the cord pulls nothing and
  touches no part". The old stay a scene of the particle solver's
  needed, if a migrated scene kept one (`involve migrate` drops one and
  says so). A body with no mesh is no part to touch, so in a scene
  without a mesh every cord on fixed bodies alone is noted.

The classes, each with its rule:

- `cord_clearance`: every straight span against every body's mesh.
  REFUSE where the cord touches a part (its centre line nearer than its
  radius) or runs inside it; WARN where it passes within its radius plus
  `design.cord_clearance` (0.0001) m. The stretch at a span's own end on
  the body it starts or ends on is the node's contact and is excepted.
- `bend_radius`: a wrap's or drum's `radius`, or a via's radius from an
  `edge` or `rim` guide at it, against the cord's `min_bend_radius`
  (REFUSE under it) or, when the cord declares none,
  `design.bend_diameters_default` (2) diameters (WARN under it).
- `wrap_angle`: REFUSE when the cord is off the wrap (its arc below
  zero, or a neighbour on or inside the circle); WARN when the arc,
  `turns` aside, is within `design.angle_near` (0.08726646259971647) rad
  of zero or of a whole turn, or exceeds the turn the wrap's neighbours
  imply by more than `design.wrap_side_margin` (0.017453292519943295)
  rad (the axis's sign sends the cord round the far side, crossing
  itself; "wrap").
- `via_angle`: REFUSE when the via folds the cord (a span from the wrong
  side of its `normal`, or a bend within `solver.fold_margin`
  (0.017453292519943295) rad of pi); WARN for a bend within
  `design.angle_near` (0.08726646259971647) rad of pi, or under it on a
  via with no `turns` (the cord may not bear on it).
- `capstan`: WARN when mu theta at a via or wrap is past the natural log
  of `design.capstan_ratio` (10000): friction is not known well enough
  to hold so many times the tension.
- `drum_capacity`: REFUSE when the winding runs past the drum's grooved
  length (its coaxial `helix` guide, else its mesh's barrel), when the
  stroke pays out past the anchor, when turns lie on one another (a
  pitch under the cord's diameter with more than a turn wound), or when
  two windings on one drum overlap.
- `stop`: REFUSE when past at rest (the gap below minus
  `solver.stop_past` (1e-6) m), when the drives alone move it past, or
  when the faces do not meet where the gap closes; WARN when no joint
  can close it (its gap changing slower than `design.stop_rate_none`
  (1e-12) per unit of every coordinate) or the drives never close it.
  Since 1.15.0 a contact (`contacts[]`) is judged in the same
  class, its region `contact NAME` and its body `body_a`, its gap the
  pair's own found at each pose (the run's, its rate its row): REFUSE when
  past at rest (a patch that starts behind its face beyond the face's
  extent is open, never past, and is not refused), when the drives alone
  move it past, or when its patches do not meet where the gap closes (the
  point found beyond the face's extent, a pin outside its bore's length,
  or `body_a`'s patch not facing the surface there: an arc or a tube
  range that leaves its edge to bear); where the gap closes is, for a
  pair the drives close (since 1.23.1: its two bodies fixed or prescribed
  by their own joints, or the coordinate that closes it best at the lay a
  drive's), the first pose along the stroke where the gap is within
  `solver.stop_past` (1e-6) m, the run's behind flag carried along it,
  the finding at its time, and for any other pair, or one the stroke
  never closes, the lay's linear closing (a slide's travel
  by the gap over its rate, or rest where the gap is within it;
  "Contacts", "A pair the drives bring together");
  WARN when no joint can close it or
  the drives never close it, and where a line contact is not exact: a
  cylinder whose axis lies in the face's plane, or an edge's rim square to
  it, touches along a line (a circle) and the run bears it at one point
  of it, so a joint that tilts that line gets a moment from the one point
  that is not the parts'. Since 1.23.1 (GitHub #21, #23, #29) three WARNs
  judge several contacts at once at the lay, each region naming its
  contacts: a free body seated on two or more friction faces of a moving
  part (`contacts A|B: friction faces`), four or more coplanar contacts
  between two bodies (`contacts A|B|C|D: coplanar`), and one patch on two
  near-coplanar faces (`contacts A|B: handover`), as "Contacts", "Where
  the step cannot settle them yet" states them, with its tolerances and
  the triage's ways round each; since 1.24.0 the last two leave the sets
  the step solves as one patch, or hands over, unwarned, and since 1.27.0
  the handover's names only faces parted in their plane by more than
  `solver.stop_past` (1e-6) m (the step hands a part over between faces on any two
  bodies where they meet).
- `spring`: REFUSE when a spring's length, the distance
  between its two ends at the pose, is under its `min_length` or over
  its `max_length` at rest or at a pose of the stroke; the finding is
  at the pose where it is farthest beyond. The stroke poses the drives
  alone, so a spring on a joint no drive moves is judged as laid.
  WARN when its `wire_diameter` is at or over its `diameter` times
  `design.spring_wire_share` (0.5): the coil's mean diameter is then
  no more than the wire's, and the coil has no bore. WARN when its
  `min_length` is under its solid height, (`turns` +
  `design.spring_end_coils` (2)) times `wire_diameter`: the end coils
  of a spring with squared and ground ends (Shigley's *Mechanical
  Engineering Design*, its table of a compression spring's ends;
  `crates/design/src/springs.rs` cites the row). Each is judged only when the
  sizes it needs are given, and each has its own region (`spring
  NAME: wire`, `spring NAME: solid height`), beside the travel's.
  A joint spring (one naming a `joint`) has no length: it is REFUSEd,
  in the travel's region `spring NAME`, when its deflection from its
  rest, the size of `q - q0`, is over its `max_deflection` (rad on a
  hinge, m on a slide or a screw) at rest or at a pose of the stroke,
  by the rule the run's `spring_travel` reads, so a spring laid farther
  from its rest than its travel is refused as laid.
  The force laws (`forces[]`, the springs' siblings) are judged
  in this class too, each in its region `force NAME`, at rest. WARN when
  a magnet's pull at its gap, F(L), is under the pull the rest of the
  scene opens it with: the generalized force Q that gravity, the loads at
  the run's start, the springs (at their pose, their rest lengths as the run lays
  them), the joint springs, the cords at the tension the run lays them
  with and the other force laws put on the joints no drive gives, read
  along the magnet's line as P* = (G^T W Q) / (G^T W G), G = dL/dq and
  W the inverse of M, the generalized masses (one a coordinate: exact off a chain; a
  chained joint's own body's alone, an approximation), each derivative a
  central difference of the pose map over `design.force_fd_step`
  (1e-06), G the difference of the line's two ends read along its
  direction at rest, not of its length, so a magnet laid touching (its
  gap under the step) reads as any other. On a lone joint that is Q over G: a door's load along the line,
  a lid's spring moment less its weight's over the magnet's lever. A
  magnet whose line no free joint moves along at rest (its line square
  to every motion the drives leave free, G zero) has no pull to compare
  and is not judged, and no note says so. Stops,
  contacts, pins, slots, laws between joints and couplings are left out, as for
  `pin_load`, and a bumper is counted at its push as laid, though a seat
  on the magnet's own points eases as soon as the gap opens. The WARN
  needs P* over F(L) by more than `MAGNET_HOLD_RTOL` (1e-4 of F(L),
  `crates/design/src/forces.rs`; since 1.23.1, where 1.23.0 compared
  exactly and warned a seat laid at the balance with a pull and a need
  equal in every digit it printed). It says the magnet alone does not hold the part there and names
  what it did not count: what the stops, contacts, pins, slots, laws
  between joints and couplings carry, and a bumper's push easing as the gap opens. It does
  not say the run lets the part go: a gate resting on a face, or a boom
  on its seat, is warned and held (1.23.0's words, "lets go at the run's
  start", predicted what the rule cannot see). REFUSE a
  bumper laid compressed without `preload`, its `rest_length` longer than
  its laid length beyond the lay's rounding: judged by the run's own lay,
  so the check and `involve run` (exit 65) refuse the same bumper, and the
  finding gives the run's words and the `preload` that lays it.
- `twist`: REFUSE when a twisted segment's helix over its rest length
  is past its `max_stretch` at rest or at a pose of the stroke, at the
  pose where it is past most; a note where the poses find it slack. A
  sleeve (a cord of twisted segments over runners on a `cylinder`
  guide) is judged segment by segment, each against its own
  `max_stretch`, its region `cable/segment j`, and two notes more: its
  **pressure profile** at rest and at each pose, each runner's normal
  force on the core, its half-segments' pressures (a segment's whole,
  T r theta^2 / P, halved between its nodes) at its place along the
  guide, and each end's half segment's;
  and the **friction it adds** to each node a `bears_on` names, mu N,
  mu the node's own (the friction table's for its cord and body) and N
  the pressures bearing on it, the term a run adds to that node's
  holding bound. The check does not solve, so the runners stand where
  they were laid at every pose and each tension is the cord's static
  law on its helix: the sleeve held by friction throughout. At rest that
  is the run's own state; where a run's runners slide, its
  `runner_normal` is the solved profile.
- `coupling`: judged from the scene alone, before the stroke (a rack the
  model refuses leaves no stroke to pose). REFUSE when a coupling's two
  bodies are a hinge and a slide (a rack and its pinion) and the slide's
  axis is not across the hinge's (the two not perpendicular within the
  fit the model holds a rack's pitch radius to, `mesh_fit` in
  `docs/limits.md`): the pitch line would leave the plane the pinion turns
  in. The model refuses that pose by name too: `involve check` writes
  the design report first, then, enforced (`--design` or the scene's
  `design_check`), exits 2 and writes the refusal under `--out` as
  `involve run --design` does (its gate refuses before the model is
  built), and not enforced exits 65 with the model's refusal, as
  `involve run` does.
  WARN when its `efficiency` is at or under one half and a drive is on
  `body_b`'s side of it (on `body_b`, or on a body reached from it through
  other couplings without passing `body_a`) with none on `body_a`'s:
  driven back from b the mesh passes `2 - 1 / efficiency` of the power,
  which is not positive there, so it locks in the drive's own direction.
  Regions `coupling NAME: rack axis` and `coupling NAME: self-locking`.
  Since 1.23.0 a coupling's display fields (drawn, read by no solver) are
  judged against its solver fields, each where both are given, each a
  WARN in its own region, by one relative fit, `DISPLAY_FIT` (0.005)
  (`crates/design/src/displays.rs`): its `teeth_a` and `teeth_b` beside a
  typed `ratio` whose size is not `teeth_a / teeth_b` (the gear of more
  teeth turns slower, so `teeth_b / teeth_a` is one over the ratio, the
  reduction; region `coupling NAME: teeth`); on two hinges on parallel
  axes, its teeth against its pitch radii, those that derive the ratio or
  those drawn beside a typed one, whose modules `2 r / z` differ, the two
  gears of a mesh having one module (`coupling NAME: module`); and the
  pitch radii drawn beside a typed `ratio`, `r_a / r_b` not its size
  (`coupling NAME: pitch radii`). Crossed axes (a worm) are judged on
  their teeth alone: a worm's pitch radius is not its starts' module.
- `pin`: REFUSE a pin's two points, or a slot's point and its line,
  left more than eps_p (`scene_bounds.PIN_GAP.high` (1e-6) m) apart by the closure
  at a pose the drives give, or on the way to it from the pose before:
  the drives over-constrain the loop (two joints of a one-joint linkage
  driven by tables that disagree; the closure is then the least-squares
  one) or drive it past its reach (a toggle pushed past straight). At
  the first such pose; region `pin NAME` or `slot NAME`, its reason the
  gap in millimetres and the pose's time. WARN (since 1.23.0) a pin's
  drawn `diameter` against the joint pin it is: a hinge of one of its two
  bodies whose axis lies along the pin's and through its point (within
  eps_p), with a
  `pin` given on its `joints[]` entry, one pin through three
  parts, `diameter` not twice that `pin`'s `radius` within `DISPLAY_FIT`
  (0.005); region `pin NAME: diameter`. From 1.23.1 to 1.24.0 a pin
  laid open within eps_p beside a law held closed on its loop was a
  WARN (GitHub #25: the first step's closing stopped on the law's row);
  since 1.24.0, each row reading its own mass ("The step"), that lay
  runs, and the WARN is gone.
- `singular` (WARN): the first pose where a loop's rows, the columns of
  the joints a drive gives removed, have a least singular value (a
  hinge's column over the loop's span L, the largest distance at the
  scene's pose from one of its joints to a pin's point) under sqrt(eps_p
  / L): a dead point of the loop as its drives move it, the toggle at
  straight, where the drive no longer moves the other joints and a run
  takes least-norm steps (`loop_singular`, "The events", which a run
  also raises for a least-norm step any other row causes). A loop here is
  the run's: the pins and slots joined by a joint their rows read. Its
  region `loop PINS: JOINTS` names the loop's pins and slots and the
  driven joints; the reason gives the pose's time, the value and the
  bound. A loop with more rows than free joints is the `pin` class's, and
  one no drive moves is not judged. 1.23.1 (GitHub #22) added a second
  WARN in the class, a loop laid at a dead point with a friction row on
  it (region `loop PINS: friction of ELEMENT`), predicting a stop; since
  1.24.0 the run settles that lay rigidly, so the WARN is retired
  ("Closed loops", "A dead point with friction on the loop").
- `screw`: judged from the scene alone, before the stroke, as the
  coupling's lock is. A screw's thread self-locks when its lead angle is
  at or under its friction angle, mu_eff = `mu / cos(flank_angle)` at or
  over tan(lambda), the `pitch` over the thread's circumference at its
  `radius` (its `joints[]` entry's `mu`, or the friction table's
  for the nut it names): its load along the axis cannot turn it, the edge
  the run holds it to. WARN when such a screw has no drive: whatever
  moves it along its axis moves it the way it locks, so it stays where it
  is laid; its adjustment is a motor on it or a pitch over that
  circumference times mu_eff. Only a drive on the screw itself counts (an
  angle, a velocity or a motor in `drives[]`): a screw turned through a
  belt, a coupling or a law from a driven part is warned as undriven,
  though the run turns it as the belt or the mesh drives it; read the
  WARN there as its own load's not turning it. Where a drive turns it, a note instead,
  naming the angles and its raising efficiency tan(lambda) / tan(lambda +
  phi): the lead screw that holds its load with the motor off (an angle
  table or a velocity turns it whatever the thread's friction, and the
  note says it would hold the load undriven). Region
  `screw NAME: self-locking`. A frictionless thread never locks; a
  `pitch` of zero or a `hand` not named the scene's reader refuses first.
  WARN (since 1.27.0, GitHub #35) a screw loaded through a contact by a
  body of one coordinate on the world (a ram on a slide, an arm on a
  hinge), no drive prescribing either, past the thread's Painleve bound
  with that body's mass in it: the body's generalised mass carried onto
  the screw's travel by the contact's rates at the lay, M, over `M*`
  ("Friction at a joint", the screw's thread), where a lowering with the
  contact closed has no single step (the contact closes and opens, and
  at a fine step the steps the halving's floor cannot solve are solved
  on the push of the step before); its adjustment is a bumper with
  damping in the contact's place, or the load under M*. The check cannot
  tell a raise, which is steady, from a lowering, so it warns of either;
  a body in a chain, or a load the push reaches through other bodies, is
  not followed. Region `screw NAME: contact CONTACT`.
  WARN (since 1.23.0) a screw's drawn thread `diameter` (its
  `joints[]` entry's) at or under twice its mean `radius`: a
  thread's outer diameter is over its mean one; region `screw NAME:
  diameter`.
- `law`: each law between two joints, judged on its table and the
  geometry at its `point`, b laid on the table at each of its rows and
  at evenly spaced points of each piece between, every other joint at
  rest. REFUSE a law past at rest, as a stop or a contact: its gap at
  rest, `s (q_b - f(q_a))` in b's unit, below minus `solver.stop_past`
  (1e-6): the run would start with `law_past` and kick the follower out; its
  adjustment is the move of b along its joint that seats it. The stop's
  other past rule, the drives alone moving it past, has no case for a
  law: the reader refuses a law whose two coordinates a drive gives. The
  pressure angle phi there is the angle between the contact's normal
  and b's motion e at the point: with u `body_a`'s surface's motion there
  and `t = f' e - u` the point's slip over it, `tan(phi) = |e . t| / |e x
  t|` (a wedge's f', a radial follower's f' over its radius, a pawl's f'
  times its arm over its radius about the wheel). The jam angle is 90 deg
  less atan(mu): a drive pushing the follower up a face (down, for a
  `<=` law) needs
  `P tan(phi + atan(mu))`, without bound as phi reaches it. REFUSE a face
  the drive pushes up (`body_a` driven by an angle table, a velocity or a
  motor, and turning it the way the drive does moves the table into the
  follower) at or past the jam angle; its adjustment is the slope under
  which the face clears it. A face no drive pushes up at or past the jam
  angle, on a `body_a` an angle table or a velocity prescribes, holds a
  load turning `body_a` into it whatever the follower's return (a
  ratchet's tooth face, the drive never turning the wheel into it): a
  note, OK, with its least pressure angle and its margin past the jam
  angle. Since 1.23.1 the same face with friction on a `body_a` nothing
  prescribes is a WARN in the note's place (region `law NAME: holding
  jam`, GitHub #19): a load can bring it into the face with speed, which
  the rigid step cannot stop; the regularized step stops #19's ratchet
  since 1.24.0, and another face may still stop the run ("Contacts",
  "Where the step cannot settle them yet"); the rule does not judge whether it arrives with speed. A frictionless law's jam angle
  is 90 deg: none of its faces jams or holds so (its hold is its
  return's). WARN a lift-off within the stroke at the drive's rate:
  `body_a` driven by an angle table (each segment's rate) or a velocity,
  `body_b` a lone joint (not driven, in a chain or on a cord), and a
  point the drive passes where the table asks more of the follower's
  return than it gives, `s (M f'' w^2 - Q) < 0` (M b's generalized mass,
  w the drive's rate, Q the generalized force on b from its gravity, the
  loads, the springs and the joint springs on it); its adjustment is the
  least rate over the stroke under which the return holds it,
  `sqrt(-s Q / (-s M f''))`. A linear table's corners throw the follower
  by the jump in its rate, which this rule does not judge (a ratchet's
  click is by design); a motor's rate is not known before the run, and a
  note says its follower's lift-off is not judged. WARN a spline that
  leaves its two rows' range between them by more than `solver.stop_past`
  (1e-6) in b's unit (a cubic through a dwell and a rise dips under the
  dwell), found at the roots of the piece's f'. Regions `law NAME: past
  at rest`, `law NAME: jam`, `law NAME: lift-off`, `law NAME:
  overshoot`.
- `pin_load`: each joint whose `joints[]` entry gives a `pin`
  with a `break_load` (since 1.17.0), its pin held to its limit,
  `break_load` / `safety_factor`, at rest and at each pose of the
  stroke. The load is the part across the joint's free direction (a
  hinge's radial load, the part across its axis; a slide's, the part
  across its travel) of the joint's reaction with every body at rest at
  the pose: minus the weights, the loads and the springs on the body and
  on every body it carries, and at rest the cords at the pretension the
  run lays them with, which is the run's own first instant. At a pose of
  the stroke a cord's tension is where it has slid through its guides,
  which the run solves and the check does not, so the cords are left
  out there; stops, contacts, pins and slots, laws, couplings, the
  joints' friction and the bodies' inertia are left out everywhere, and
  a note says so. The dynamic peak is the run's `reaction_force`
  (`docs/outputs.md`). REFUSE past the limit; WARN past
  `design.pin_load_share` (0.5) of it, which leaves no margin for the
  dynamics the check does not see. At the pose of the largest load;
  region `body B/pin`, its reason the load, the limit and its parts in
  newtons and the pin's radius in millimetres, its adjustment the
  `break_load` that clears it.
- `belt`: each closed cord (a belt, since 1.18.0) whose pulleys a motor
  turns, its grip at rest against the motor's torque: the stall torque
  times the duty's largest |u| each way it turns, capped by its
  `torque_limit`, against `r_m dT`, `r_m` the motor's pulley's radius
  and `dT` the tension difference the binding pulley holds at the
  capstan bound (see "Friction at a node"). The binding pulley is the
  smaller mu theta of the motor's and its load's (a pulley fixed, driven
  or with anything on it but the belt; a free pulley is an idler, or the
  load when the motor's is the only other), a `teeth` wrap left out; a
  belt whose wraps are all toothed cannot slip, has no binding pulley and
  is not judged, and no note says so. On
  fixed centres `dT = (e - 1) S0 / (L + L_t (e - 1))`, `S0` the sum of
  the segments' rest lengths times the tensions they are laid at, `L`
  their sum, `L_t` the tight side's: for two pulleys at one pretension
  T0, `2 T0 (e - 1) / (e + 1)`. With a tensioner (one free pulley on a
  free slide, held by loads, gravity and springs), `T0` is the tension
  its force holds the belt at, `F / c` (`c` the belt's path length per
  metre of the slide's travel), and `dT` is `T0 (e - 1)` on the slack
  side and `T0 (1 - 1 / e)` on the tight side for a constant force, a
  spring's rate between those and the fixed centres'. REFUSE past the
  limit, WARN past it over the cord's `safety_factor`; region
  `cable/node k`, the binding pulley's node, its reason both torques in
  N m, its adjustment the factor on the belt's tension that clears it.
  A loop the derivation does not cover (a via or a drum on it, two
  motors, more than two pulleys carrying the drive, a pulley's centre
  moved by a joint other than the tensioner's slide, a tensioner with
  friction, a stop or a changing load) is not judged, and a note says
  why. A closed cord with an `end` node is the reader's refusal, before
  the check.
- `free_body` (WARN, since 1.19.0): a free body
  that nothing is on: no cord's node, spring's end, force
  law's end (since 1.23.1: a magnet, damper or bumper on it counts, so a
  load hung on a magnet is not warned), stop's or contact's face, pin or
  slot is on it or on a body it carries, so only gravity and the scene's
  loads act on it. The rule counts what is on the body, not whether it
  holds it, and the WARN says what it does not count, the loads as a
  hold; it predicts no motion (1.23.0's "falls from the first step"). Not
  a REFUSE: a part in free fall may be the design, and a cord tied to it
  counts even slack at rest, since it catches the part when it comes
  taut. Region `body B: free`, its adjustment a cord, a spring, a force
  law, a stop or a contact on it. A ball joint has no class here: there is no pose of
  it to refuse. Its coordinates are the rotation vector of its turn and
  its rate the angular velocity, and a step turns it by the product
  `exp(h w) exp(phi)` (see "Bodies and their joints"), so its columns are
  three fixed axes, independent at every pose. A ball written as three
  hinges in series would have a singular pose (its middle hinge at a
  quarter turn, where the first and the last hinge's axes line up and
  the joint loses a direction), and that is the pose a check would
  refuse; the rotation vector has no such pose. Its one seam is in the
  output: past a half turn from the scene's pose, `q` (`log` of the turn,
  `|q| <= pi`) flips to the opposite sense while the body turns on
  smoothly.
- `interference` (WARN, since 2.0.0): two bodies' meshes passing into
  each other at rest or at a pose of the stroke. A face of one crossing a
  face of the other is found by a triangle-against-triangle test (Moller's,
  each triangle through the other's plane and the two cuts overlapping)
  on the two meshes' bounding-volume trees walked together, every
  distance read against the touch tolerance (the scene's
  `mesh_deflection`, else `design.touch_tol` (1e-06) m): two faces flat on
  each other, an edge on a face or two faces meeting at an edge touch and
  are not found, unless two faces lie flat on each other with both parts
  on the same side of them (a point just either side of the faces' overlap
  inside both meshes, by their ray parity): two parts drawn in one place,
  or a block flush in a wall. With no face found, one mesh inside the
  other is found by every vertex of each inside the other's box, so a
  vertex lying on the other's surface decides nothing. The depth is the largest penetration of a
  vertex of either mesh into the other: inside by the mesh's ray parity,
  how far by its nearest face. Region `A|B` (the bodies in the scene's
  order), its reason the pose (at rest, or the stroke's time), the depth
  in millimetres and the deepest vertex; at several poses the deepest is
  kept. A pair a contact, a stop, a law, a pin or a slot names is not
  judged: those parts are meant to bear on each other, and a contact's
  or a stop's overlap is its own class's. A joint's parent and child are
  judged (an axle drawn in its bore with no clearance is warned). A WARN,
  not a REFUSE: the solver reads no mesh but a guide's, so the run is the
  run of a correct scene; the picture is what is wrong. Its limit: the
  depth is a vertex's, so two thin walls, or two long faces, passing
  through each other between their vertices are warned with the depth
  unmeasured ("their faces cross with no vertex of either inside the
  other"), as are two parts drawn in one place, every vertex of each on
  the other's surface ("faces of the two lie flat on each other"), and a
  depth is never more than the overlap's own. A body
  with no mesh (a `shape`, or none) is not judged.
- `plausible` (WARN): a mass outside `design.mass_least` (1e-05) to
  `design.mass_most` (1000) kg; mass over the mesh's volume outside
  `design.density_least` (50) to `design.density_most` (25000) kg/m^3;
  an inertia no body has; a cord's `EA` over its section outside
  `design.modulus_least` (1000000) to `design.modulus_most`
  (400000000000) Pa, or its `break_load` over its section outside
  `design.strength_least` (1000000) to `design.strength_most`
  (6000000000) Pa; a friction coefficient outside `design.mu_least` (0)
  to `design.mu_most` (1). Since 1.23.0, a body's `shape` (the box or
  cylinder drawn where it has no mesh, read by no solver and no output:
  the run's mass and inertia are the numbers the scene gives, never
  derived from it) beside its given `mass` and `inertia`: WARN when a
  diagonal of the inertia is more than `SHAPE_INERTIA_FACTOR` (2) times
  off, either way, the solid's of that mass, a box's `m (b^2 + c^2) / 12`
  about each side's axis, a cylinder's `m r^2 / 2` about its axis and
  `m (3 r^2 + L^2) / 12` across it, turned into the body's frame by the
  shape's `offset` (`crates/design/src/displays.rs`). It reads the
  diagonal alone, about the solid's own centre: the offset's rotation
  turns the solid, its position does not move it to the body's `com`, so
  a `com` away from the shape's centre is not judged (a rod drawn about
  its middle with its `com` at a pivot), and products of inertia, a part
  drawn turned in the body's frame, are neither compared nor named in
  the adjustment (since 1.27.0 the page says so, GitHub #44). A hollow shell (a
  tube, a box's walls) is within twice its solid's inertia (a thin
  tube's `m r^2` against the rod's `m r^2 / 2`, the extreme) and is not
  warned; a part whose mass sits at its envelope's corners or near its
  centre can be warned though it is real (a frame of four corner posts
  in a cube is three times the solid's, a core of two fifths the drawn
  radius 0.16 times), to be looked at and acknowledged; a unit slip or a
  part drawn at the wrong size is warned; region `body NAME: shape`, its
  worst axis named.
- `units` (WARN): a mesh across less than `design.mesh_size_least`
  (0.0001) m or more than `design.mesh_size_most` (10) m; a cord's
  diameter outside `design.diameter_least` (1e-05) to
  `design.diameter_most` (0.05) m; a wrap's or drum's radius over
  `design.radius_most` (1) m; gravity neither zero nor within
  `design.gravity_tolerance` (0.05) of `design.gravity_standard` (9.81)
  m/s^2; a span longer than `design.span_most` (10) m.

**The WARNs at the lay that name `strict` (1.24.0).** Five WARNs (the
fifth since 1.27.0)
judge a configuration the rigid step may not settle ("Regularized
friction"), and since 1.24.0 each ends its reason with what the
regularized fallback does there and names `solver.strict`, as
the scene gives it. One is the decision's own: a body on four or more
coplanar contacts (with or without friction, as "Contacts" states it;
`stop`, region `contacts A|B|C|D: coplanar`, GitHub #23); the decision's
other, a loop laid at a dead point with a stuck friction on it (`loop
PINS: friction of ELEMENT`, GitHub #22), is retired, since 1.24.0's
determined-row rule settles its dead point rigidly, no step regularized,
`strict` or not. The others are the holding jam (`law NAME: holding jam`,
#19), the friction faces (`contacts A|B: friction faces`, #21), the
handover (`contacts A|B: handover`, #29) and, since 1.27.0, a law and a
contact both closed on one coordinate (`law NAME|contact CONTACT: both
closed`, #44's cam and seat). What each says is what its
fixture's run does. A stall in friction rows (the jam, the friction
faces) is one the fallback takes: the reason says the
run solves that step again with every friction row on a smooth law and
counts it, its answer near that step the regularized one (a regularized
step that fails too stops the run, both attempts named),
and that `strict` true stops it there instead. A stall in normal rows
(the coplanar pads, the handover, the law and the contact both closed)
is one it does not: the reason says
the fallback leaves those rows rigid, so the run can still stop there
with or without `strict`, both attempts named (#23's minimal stopped
so until 1.24.0's patch; the two WARNs then left what the patch settles
unwarned, #23's and #29's minimals among it, and fired on what it left
apart, a handover between faces of two bodies that move apart, which
the step takes since 1.27.0 where the faces meet, so the handover's WARN
is left for faces parted by a gap, a stall in normal rows the step
still makes).
A scene that sets `strict` true reads, in each, that the fallback is not
tried. None of them fires on a docs example or on a ladder case
other than the two of their configurations, `tests/cases/soft_cup` and
`tests/cases/soft_jam`, which are #21's and #19's scenes and draw their
own issue's WARN; #22's `tests/cases/dead_point_rub` draws none.

A finding's region names where it is (`cable/segment k/body`,
`cable/node k`, `stop A.f|B.g`, `body B/mass`); its reason gives the
rule and the numbers in millimetres and degrees; its adjustment, when
the rule can name one, the change that clears it.

Proved by: `each_class_triggers_and_just_does_not`,
`each_fallback_warn_names_strict_and_the_fallback`,
`the_words_say_what_the_run_does`,
`no_fallback_warn_on_a_docs_example_or_a_ladder_case_but_the_fallbacks`,
`the_coplanar_pads_and_the_handover_run_and_are_not_warned` (the fixtures
`tests/design/contact/coplanar_four` and `tests/design/contact/handover`
run, unwarned, laid and under `strict`),
`a_law_and_a_contact_closed_together_are_warned_and_their_peer_is_not`
(the fixtures `tests/design/law/closed_beside` and
`tests/design/law/closed_beside_open`),
`the_table_names_each_finding`, `check_refuses_when_enforced`,
`a_free_body_nothing_holds_is_warned_and_one_its_child_holds_is_not` (and
the fixtures `tests/design/free_body/loose`,
`tests/design/free_body/floating` and `tests/design/free_body/held`),
`a_force_law_on_a_free_body_counts_as_on_it`,
`the_magnet_and_free_body_warns_say_what_they_do_not_count` (the magnet's
tolerance either side, a gate resting on a face warned and held, the
part on a magnet: `tests/design/force/magnet_balance`,
`tests/design/force/magnet_past_balance`,
`tests/design/force/gate_on_rest`, `tests/design/free_body/on_magnet`),
`a_balls_q_is_its_turns_log_through_the_branch`,
`an_interference_names_the_two_bodies_the_pose_and_the_depth` (the
fixtures `tests/design/interference/shaft_through_wall` and
`tests/design/interference/arm_into_block`),
`each_fixtures_depth_is_its_derived_overlap` (`tests/design/interference/`:
a shaft through a wall, a pin missing its bore, an arm turned into a
block, report 0052's buried anchor, and their clean peers),
`a_pair_a_contact_names_is_not_judged`,
`two_triangles_cross_touch_or_are_apart`,
`two_meshes_overlap_by_their_deepest_vertex`,
`two_thin_shells_crossing_have_no_depth`,
`a_block_flush_in_a_wall_or_two_parts_in_one_place_overlap`,
`a_flush_block_or_two_parts_in_one_place_are_warned` (the fixtures
`tests/design/interference/block_flush_first_on_face`,
`tests/design/interference/block_flush_first_inside` and
`tests/design/interference/parts_coincident`),
`an_acknowledged_finding_is_noted_and_never_refuses`,
`the_noted_rows_say_what_the_goal_says` and
`the_noted_rows_are_noted_and_never_stop_a_run` (the rows the check notes
itself, each on its fixture and its clean peer:
`tests/design/noted/law_no_point` and `tests/design/noted/law_point`,
`tests/design/noted/force_point_off` and
`tests/design/noted/force_point_on`,
`tests/design/noted/cord_touches_nothing` and
`tests/design/noted/cord_on_block`),
`run_enforced_refuses_before_the_solve`,
`run_not_enforced_is_untouched`, `a_region_keeps_its_worst_finding`,
`how_far_beyond_is_zero_within_and_the_distance_past_an_end`,
`the_spring_class_triggers_along_the_stroke_and_just_does_not`,
`a_magnet_that_cannot_hold_is_warned_and_a_bumper_laid_compressed_refused`
(the fixtures under `tests/design/force/`),
`a_springs_sizes_are_warned_by_name_beside_its_travel` (the fixture
pairs `tests/design/spring/wire_half` and
`tests/design/spring/wire_under_half`, `tests/design/spring/below_solid`
and `tests/design/spring/above_solid`),
`the_solid_height_counts_the_end_coils`,
`sub_steps_keep_each_hinge_turn_within_an_eighth`, `tests/design/`,
`docs/examples/7-design-check/claims.json`,
`a_sleeves_stretch_is_judged_segment_by_segment`,
`a_sleeves_stretch_is_judged_by_its_segment`,
`a_sleeves_pressure_profile_is_its_tensions_over_its_helices`,
`a_sleeves_pressure_profile_is_noted_at_rest_and_at_each_pose`,
`the_friction_a_sleeve_adds_is_mu_times_its_pressure`,
`the_friction_a_sleeve_adds_to_its_bears_on_node_is_noted`,
`a_rack_not_across_its_pinion_is_refused_by_the_coupling_class`,
`a_self_locking_mesh_driven_from_its_b_side_is_warned_by_the_coupling_class`,
`a_thread_self_locks_at_and_under_its_friction_angle`,
`a_self_locking_screw_is_noted_with_its_motor_and_warned_without_one`,
`a_self_locking_screws_note_names_what_its_drive_does`,
`a_screw_loaded_through_a_contact_past_its_painleve_bound_is_warned`,
`each_display_warn_has_its_fixture_pair` (the fixture pairs
`tests/design/display/teeth_off` and `tests/design/display/teeth_fit`,
`tests/design/display/module_off` and `tests/design/display/module_fit`,
`tests/design/display/radii_off` and `tests/design/display/radii_fit`,
`tests/design/display/screw_inside` and
`tests/design/display/screw_outside`, `tests/design/display/pin_off` and
`tests/design/display/pin_fit`, `tests/design/display/shape_off` and
`tests/design/display/shape_fit`), `each_display_pair_straddles_its_threshold`,
`no_ladder_case_or_example_draws_a_display_warn`,
`the_model_page_quotes_the_display_fit`, `the_shape_inertia_is_the_solids`,
`the_shape_margin_holds_shells_and_warns_frames_and_cores`,
`the_shape_warn_reads_the_diagonal_about_the_solids_centre`,
`the_model_page_quotes_the_shape_inertia_factor`,
`a_shape_is_read_by_no_solver_and_its_inertia_stays_as_given`,
`a_joint_springs_travel_is_refused_at_rest_and_along_the_stroke`,
`the_ladders_contact_cases_draw_no_finding`,
`a_contact_past_at_rest_is_refused_and_one_within_stop_past_is_not`,
`a_contact_no_joint_closes_is_warned`,
`a_contact_the_drives_move_past_or_never_close_is_judged_as_a_stop`,
`a_patch_that_does_not_face_where_the_gap_closes_is_refused`,
`a_line_contact_a_joint_tilts_is_warned`,
`a_pair_the_drives_close_is_judged_where_the_stroke_closes_it`,
`a_lug_carried_in_behind_the_face_is_held_open_by_the_flag`,
`a_dog_that_sweeps_past_between_two_poses_is_judged_where_it_closes`,
`a_face_that_passes_the_lug_beyond_its_extent_sets_the_flag_at_the_jump`,
`a_pair_of_prescribed_bodies_is_judged_on_the_stroke_whatever_its_closer`,
`a_lug_carried_in_facing_away_is_refused_at_the_stroke_pose` (and the
fixture pairs `tests/design/contact/past` and
`tests/design/contact/seated`, `tests/design/contact/beside` and
`tests/design/contact/on_edge`, `tests/design/contact/dog_carried_in`
and `tests/design/contact/dog_carried_short`, with
`tests/design/contact/dog_carried_away`),
`the_pressure_angle_is_the_textbooks_and_the_jam_edge_is_one_over_mu`,
`a_face_pushed_up_past_the_jam_angle_is_refused_and_one_under_it_is_not`,
`a_lift_off_at_the_drives_rate_is_warned_at_z0s_omega_star`,
`a_splines_overshoot_past_its_rows_is_warned_and_a_linear_tables_not`,
`a_holding_face_is_noted_with_its_margin_past_the_jam_angle`,
`a_holding_face_a_free_body_a_can_reach_is_warned_in_the_notes_place`
(the fixture pair `tests/design/law/holding_jam` and
`tests/design/law/holding_jam_mu0`),
`each_several_contacts_warn_names_its_minimal_and_not_its_twin`,
`the_coplanar_thresholds_are_straddled_by_their_constants` (the fixture
pairs `tests/design/contact/friction_faces` and
`tests/design/contact/friction_face_one`,
`tests/design/contact/coplanar_four` and
`tests/design/contact/coplanar_three`, `tests/design/contact/handover`
and `tests/design/contact/handover_tilted`),
`belt_ratios_grip_binds_at_small_and_drives_at_its_torque_limit`,
`a_belts_grip_is_its_ladder_cases_derived_slip_threshold`,
`a_belt_the_derivation_does_not_cover_is_not_judged_and_an_end_is_refused`
(and the fixtures `tests/design/belt/past`, `tests/design/belt/near`,
`tests/design/belt/within` and `tests/design/belt/toothed`),
`a_follower_laid_into_its_table_is_refused_past_at_rest`,
`a_law_with_both_coordinates_driven_is_the_readers_refusal`,
`a_mirrored_jam_is_refused_with_the_follower_pushed_down` (and the
fixture pairs `tests/design/law/jam` and `tests/design/law/jam_clear`,
`tests/design/law/liftoff` and `tests/design/law/liftoff_under`,
`tests/design/law/overshoot` and `tests/design/law/overshoot_linear`,
`tests/design/law/past` and `tests/design/law/past_seated`,
and `tests/design/law/holding` and `tests/design/law/jam_down`),
`each_ladder_loop_closes_to_its_closed_form_at_every_pose`,
`a_loop_a_motor_alone_drives_is_held_at_rest`,
`the_loops_and_their_measure_are_the_runs`,
`an_over_constrained_loop_is_closed_by_least_squares`,
`a_pin_the_drives_leave_open_is_refused_at_the_first_pose_past_eps_p` (the
fixture pair `tests/design/pin/open` and `tests/design/pin/closed`),
`a_pin_laid_open_beside_a_held_law_runs_and_is_not_warned`
(GitHub #25: `tests/design/pin/law/open`, `tests/design/pin/law/closed`
and `tests/design/pin/law/driven`, none warned since 1.24.0, each run),
`the_toggle_draws_singular_at_its_toggle_and_none_before_it` (the
fixtures `tests/design/singular/toggle`, `tests/design/singular/near` and
`tests/design/singular/short`),
`a_dead_point_with_friction_runs_and_is_not_warned` (none warned since 1.24.0, each run: the fixtures `tests/design/singular/dead_friction`,
`tests/design/singular/dead_friction_past` and
`tests/design/singular/dead_friction_mu0`),
`the_quasi_static_reactions_are_the_carried_weights_and_loads`,
`a_pin_past_its_limit_is_refused_and_past_its_share_warned` (the fixture
pairs `tests/design/pin/load/past` and `tests/design/pin/load/within`,
`tests/design/pin/load/share` and `tests/design/pin/load/under_share`);
the joints' reactions (since 1.17.0):
`every_ladder_case_holds` (`tests/cases/chain_reactions`, a two-link
chain's reactions at each hinge against its statics;
`tests/cases/world_reactions`, the reactions of bodies on the world
against their force balance; `tests/cases/chain_pendulum`, a pendulum
on a chained hinge whose pin's friction shrinks its swing by the same
amount each period; `tests/cases/pin_friction`, a pinned hinge held
until its motor passes its weight's moment and its pin's friction),
`a_chained_joints_reaction_along_its_free_direction_is_its_drive_and_friction`,
`the_lays_reactions_are_the_statics_at_the_scenes_pose`,
`a_scene_without_a_chain_or_a_pin_computes_no_reaction`,
`a_chained_run_writes_its_joints_reactions_named_by_the_meta` (the
recursion and its arrays),
`the_lagged_pin_bound_keeps_the_pendulums_decay_and_its_steps`,
`the_lags_gain_is_the_carried_bodies_mu_r_p_m_c_over_i`,
`a_pins_friction_the_reaction_cannot_give_is_refused_by_name` (the
friction that reads them),
`the_quasi_static_reactions_are_the_carried_weights_and_loads`,
`a_slides_pin_load_is_the_part_across_its_travel` (the design check's
pin load), `docs/examples/19-arm/claims.json` (a two-link
printed arm lifted by a motor at each joint: each pin's load at rest
and its peak, each pin's friction over its load, and the design
check's REFUSE on an undersized pin);
`a_belt_driven_self_locking_screw_is_warned_as_undriven`, `a_magnet_square_to_its_joints_motion_is_not_judged`, `a_belt_whose_wraps_are_all_toothed_is_not_judged_and_nothing_says_so`.

## The events

The run's monitors look at every output frame (`route_run_out` alone is
found at the step). An event is written when
its condition starts to hold; while it holds there is no second one, and
a fault that clears and comes back is two events. Each is a row of
events.csv: `time` (s), `kind`, `where` (the cord and the body as
`cable/body`, or one of them) and `value` (key=value pairs).

- `route_through_body` (`cable/body`): a span's centre line more than
  `solver.route_clearance_radii` (1) cord radius inside a body's mesh,
  the stretch at the span's own end on its own body excepted. Values:
  `segment`, `depth` (m, how deep; `inf` when no face is within
  `solver.route_depth_radii` (4) cord radii of the deepest point),
  `clearance` (m, the threshold). Checked at the first frame, the last,
  and every `solver.route_interval` s between (every frame
  when zero); `route_check` false switches it off. A body without a mesh
  is never judged.
- `route_unwrap` (`cable/body`, the node's body): a wrap or drum the
  cord has come off (see "Nodes"). Values: `node`, then `wrap_deg` (the
  wrap's angle, its `turns` included, degrees) or `wound` (the drum's wound length, m), and
  `inside` (True when a neighbour is on or inside the circle).
- `route_run_out` (`cable/body`, the node's body): a segment that ran
  out, its span to zero length (see "Nodes", "A segment that runs
  out"); found at the step, not at a frame, and the run's last event,
  since the run stops there. Values: `segment`, `node` (the segment's
  node that is not an end, the later one when neither is), `span` (m,
  the straight span's length), `length` and `rest` (m, the segment's,
  which beside a wrap holds half the wrap's arc), `step_failed` (True
  when the step after it did not converge, False when its span came out
  reversed, of zero length, or turned round short beside its node). The
  one that ran out is the one near zero: the span, or at a failed step
  the rest length (a drum winding a cord's rest length away).
- `route_slip` (`cable/body`, the pulley's body): a belt (a closed cord,
  see "Cords") slipping on a pulley, its node sliding at the capstan
  bound (see "Friction at a node"), once a spell. Slipping is the node's
  last step's slide past the held row's resolution, `newton_tol` times
  its row's scale (its two segments' least rest length over `EA`), so a
  node that grips raises none. Judged at the output frames, on a closed
  cord's nodes alone: an open cord's via or wrap that slides is the
  cord running over it, its `slide` column, and raises none. A `teeth`
  wrap never slips, and a frictionless node has no grip to lose (its
  bound is e^0, no ratio at all), so neither is judged. Values: `node`, `ratio` (the larger
  of its two segments' tensions over the smaller), `bound` (e^(mu
  theta) there) and `slide` (m, the node's `slide` column: how far the
  belt has slipped over it since the lay).
- `route_fold` (`cable/body`): a via that folds the cord. Values:
  `node`, then `in_deg` and `out_deg` (each span's angle from the via's
  normal) or, with no normal, `bend_deg`.
- `cable_overload` (`cable`): a segment's tension over `break_load` /
  `safety_factor`. Values: `segment`, `tension` (N), `limit` (N).
- `joint_past_stop` (`body`, the stop's `body_b`): a stop's gap below
  minus `solver.stop_past` (1e-6) m. Values: `stop`
  (`A.face_a|B.face_b`), `gap` (m).
- `contact_close` and `contact_open` (`body`, the contact's `body_a`): a
  contact's normal force rising above the solver's zero, and falling back
  to it, once a spell each. Closed is the force, not the gap: a pair
  touching with no load carries nothing, as a stop's touch is no event. The
  solver's zero is `newton_tol` over the open contact's row's scale: on its
  open branch the row is the force itself (one newton per newton), and a step
  is accepted with every row under `newton_tol`, so an open contact's force
  is zero only to that (`solver.newton_tol`, else
  `solver.newton_tol_default` (1e-8) N). Before 1.21.1 the rule was a force
  above exactly zero, and a cam's gate whose gap stood open closed and opened
  a spell a frame apart on that zero's rounding. A real close under the
  tolerance writes no event. Since 1.27.0 the zero is the force the
  step's rate resolution puts through the touch, as the laws' reach is
  derived: an engaged contact's row is its gap over its compliance gam
  (h squared over the mass its gap moves most, at the scene's step),
  accepted under `newton_tol`, its seated reference anywhere within
  `solver.gap_hold` (1e-12) of zero, so the step resolves its gap only to the
  reach `gap_hold + newton_tol gam` and its rate to that over h; the force
  that rate puts through the touch's mass in a step is the reach over gam,
  `gap_hold / gam + newton_tol`, never under the open row's zero. A
  gripper's pad touching a light block with no load read a force of a few
  times `newton_tol` for one step (its pinion settling on its motor's
  no-load speed, the rate it leaves passed through the rack onto the
  block) and wrote a close and an open a frame apart until 1.26.0
  (GitHub #42); the zero there is above that force and far under the
  catch's. The bound it sets: a contact whose steady load is under
  `gap_hold m / h^2` reads open, so a body resting on a contact by its
  weight alone reads open at a step under `sqrt(gap_hold / g)`. The
  first frame's force is zero, so a contact loaded from the start closes
  at the first frame after it. Judged at the
  output frames: a spell shorter than an output interval is not seen.
  Values: `contact` (its name), `gap` (m), and on a close `normal` and
  `friction` (N, the size of its friction vector). These are the frame's
  forces, the last step's: a contact that closed in the step ending at
  that frame reads that step's share of the impact, not the load it then
  rests under. The gap's row holds the gap at the step's end, so the
  closing step only brings the gap to zero, leaving the body at minus the
  gap it started from over `h`, and the next step stops the rest: the
  closing step's `normal` is any part of the impact `m v / h`, set by
  where in the step the gap closed, and it and the next step's sum to
  `m v / h` plus two steps' weight. At an `output_rate` of one frame a
  step those are the close's frame and the next. At a coarser rate a
  frame is still only the step that ends at it, so the close's `normal`
  is one of three forces, by where the closing step ends against the
  frames: the closing step's share (if it ends at the frame), the
  stopping step's force (the rest of the impact and a weight, if the
  closing step ends one step before it), or the seated load itself (if
  both end before it); the next frame then reads the seated load, and no
  two frames sum to the impact. Read an impact from a run at one frame a
  step, and a seated contact's load at a later frame.
- `contact_past` (`body`, the contact's `body_a`): a contact's gap below
  minus `solver.stop_past` (1e-6) m, as `joint_past_stop`. A patch open
  because it came round its face's edge from behind reads a gap that is
  never past, and raises none. Values: `contact`, `gap` (m).
- `law_open` and `law_close` (`body`, the law's `body_b`): a law's
  follower lifting off its table (at a step's end its gap above
  `solver.gap_hold` (1e-12) and, besides, either its multiplier zero to
  the run's `newton_tol` or its gap past the step's reach on the row,
  `solver.gap_hold` (1e-12) plus `newton_tol` times the row's own scale since
  1.27.0 (until 1.26.0 the larger of the two, which left no room for
  the force test where the step resolves less than the band), h squared
  over the follower's mass since 1.24.0 ("The step"; until 1.23.1 the
  scene's heaviest coordinate's), past the larger of the law's two rows'
  reference gaps at the step since 1.27.0 (Newton leaves an engaged row
  within that reach of its reference, not of zero): a law
  the step holds with its load on it is not open at a gap Newton leaves
  within that reach) and landing back on it (open no longer): a
  cam's follower thrown and caught, a pawl riding off a tooth's crest and
  clicking onto the next. Once a spell each, found at the step and not at
  a frame, so a click is counted the same at any output rate, and written
  even when the run fails or stops before the next frame (as
  `loop_singular`). A spell that opens and closes within one step is not
  seen. A spell is the follower off its table, not a tooth: a follower
  lifted clear while the wheel turns several teeth under it is one spell,
  one `law_open` and one `law_close`, so count teeth from the closes'
  `tooth`, not from the closes. A pawl that rides the holding face down,
  seated from the crest to the root, never leaves its table and writes
  no spell at all for that click, so the law's events need not count
  the clicks (`docs/outputs.md`, events.csv: count from the pawl's
  coordinate or the wheel's turn). Values: `law` (its name), `q_a`
  (`body_a`'s coordinate at that step, rad or m), and on a close `tooth`: for a law with a `period`, the
  whole periods `q_a` is past the table's first row (the tooth it landed
  on, one more at each click of a wheel turned forward), `None` for a
  table without one.
- `law_past` (`body`, the law's `body_b`): a law's gap below minus
  `solver.stop_past` (1e-6), in `body_b`'s unit (m on a slide, rad on a
  hinge), as `joint_past_stop`. Values: `law`, `gap`.
- `spring_travel` (`body`, the spring's `body_a`): a spring's length
  beyond its travel, under its `min_length` or over its `max_length`
  (see "Springs"), again after it has come back within it. Values:
  `spring` (its name), `length` (m), `min_length` and `max_length` (m;
  None where the scene gives no end). A spring on a joint (one that
  names a `joint`) has no length: its travel is its `max_deflection`,
  and the event is its deflection from its rest, |q - q0|, over it (NaN
  past it), once a spell, on its joint's body. Values: `spring`, `q`
  (rad or m, its body's coordinate), `deflection` (q - q0) and
  `max_deflection`.
- `magnet_release` (`body`, the magnet's `body_a`): a magnet's pull
  falling under half of its F0 (its pull at no gap: the closed form's
  `F0`, a table's first force; the share set in 1.20.0), from
  at or above it at the last frame, once a spell; back at or above it
  arms it again. A magnet laid where its pull is already under half (on
  the closed form, a gap past g0 times the square root of two, less one)
  is never armed and raises none. Judged at the output frames. Values: `force_law` (its
  name), `pull` (N), `gap` (m) and `threshold` (N, half of F0).
- `bumper_strike` (`body`, the bumper's `body_a`): a bumper closing, its
  length falling under its free length L0 from at or past it at the last
  frame, once a closing; it opens again only when its length is back at
  or past L0 (a clamped bumper, pushing nothing while still pressed, has
  not opened). The first frame sets the state, so a bumper laid pressed
  raises none until it has opened. Judged at the output frames: a closing
  and its opening within one output interval are not seen. Values:
  `force_law` (its name), `speed` (m/s, the rate its length closed at the
  last frame it was open, -G v with G = dL/dq: the approach, before the
  bumper's push acts, so under an approach acceleration a it is within
  a dt of the speed at contact, dt the output interval, and exact for a
  coast), `length` (m, at the frame it is found closed) and `rest_length`
  (m, L0).
- `motor_stall` (`body`, the motor's): a motor stalled for its
  `stall_window` (see "Drives"), once a spell: a frame not stalled ends
  the spell. Values: `speed` (rad/s, the joint's; a screw's rate of
  turn), `threshold` (rad/s,
  `stall_fraction` x `noload_speed` x |duty|), `noload` (rad/s), `duty`,
  `since` (s, the spell's first frame), `window` (s), `torque` (N m,
  the motor's own on its line), `current` (A; left out without a current
  line, as `contact_open` leaves out its normal: 1.26.0 wrote `current=nan`
  there, since 1.27.0 the row ends at `torque`).
- `motor_current` (`body`): a motor's current over its `current.limit`,
  strictly, again after it has fallen back to the limit or under it. A
  motor held at its `torque_limit` draws that torque's current exactly,
  so a limit declared at that current is never crossed. Without a
  `torque_limit` a stalled motor's current is `i_stall` only to rounding,
  and a limit declared at `i_stall` is passed by a rounding's width now
  and then, an event each time (fifteen in sixty frames of a stall):
  declare the rating to judge it against, a driver's continuous current
  for one. Values:
  `current`, `limit` (A), `torque` (N m, the motor's own), `duty`,
  `speed` (rad/s; a screw's rate of turn, as `motor_stall`'s).
- `twist_slack` (`cable/body`, the segment's first node's body): a
  twisted segment gone slack, its helix shorter than its rest length
  (see "Twisted segments"), once a spell. A sleeve's each segment is its
  own, slack past the rounding its rest length carries (the difference
  of two laid material coordinates) and the solve's resolution of its
  runners' places (each `newton_tol` times its row's scale, as
  `runner_end`'s below), so a sleeve laid at rest is not slack at its
  lay. Values: `segment` (its index in the route), `length`
  and `rest` (m), `slack` (m, rest less length).
- `runner_end` (`cable/body`, the guide's body): a runner come to its
  track's end, `z0` or `z1` of its guide, where it stops and the end
  carries the rest of the pull along the axis, once a spell. At the end
  is within the place a converged step leaves the runner from it,
  `newton_tol` times its row's scale (its two segments' least rest
  length over `EA`) and the end's rounding. Values: `node`, `runner`
  (`cord:k:body:guide`, as `meta.runners` names it), `end` (`z0` or
  `z1`), `z` (m), `friction` (N, its bound mu N against the pull) and
  `normal` (N).
- `coupling_band` (`body`, the coupling's `body_b`): a coupling's teeth
  come to the far edge of its backlash's band, the edge opposite the one
  they last stood at: once a crossing of the dead band, a reversal that
  takes the slack up the other way. The band is centred at the scene's
  pose, so the first edge reached from it is no crossing, and a coupling
  with no backlash has no band and no event. At an edge is within the
  place a converged step leaves the teeth from it, `newton_tol` times the
  row's own scale (the step squared over the mass the coupling's row
  moves, "The step"; over the largest generalized mass until 1.23.1). A
  reversal and its return within one output interval are not seen.
  Values: `coupling` (its name, as `meta.couplings` names it), `edge`
  (`upper`, d at half the backlash, or `lower`), `d` (`body_b`'s units) and
  `force` (N or N m, the multiplier on `body_b`).
- `loop_singular` (`body`, the loop's first pin's `body_a`): a closed
  loop at a singular pose, once a spell. A loop here is the pins and slots
  joined by a joint coordinate their rows read. Its rows' least singular
  value is taken over the coordinates no drive gives at the step's end,
  each hinge's column divided by the loop's span L (the largest distance
  at the scene's pose from a joint of the loop to a pin's point, so the
  value has no unit), and the loop is singular when that value is under
  sqrt(eps_p / L), eps_p the largest gap a pin is drawn closed within,
  `scene_bounds.PIN_GAP.high` (1e-6) m: the bound the start check holds a
  scene's pose to (the pose within eps_p of a dead point cannot be told
  from it at the scene's precision), or
  when the step's Newton took the least-norm direction (its system
  singular), whatever row made it so. That is a toggle at its dead point (the
  drive meets it) and a parallelogram through its flat pose (a change
  point, where two branches meet), and also any other row that left the
  step singular (a stuck friction row, a seated law or stop holding what
  the loop holds, a redundant contact): the least-norm direction is the
  step's, so it is raised on every loop, with `least_norm` True and
  `sigma` over its `bound` ("Closed loops"). A spell the least-norm
  direction began goes on through steps without it: a least-norm step
  within an output frame's clock steps of the loop's last singular step
  continues it (since 1.27.0: a hold whose steps went least-norm and
  plain by turns wrote a row every few steps). Judged at every step, not at the
  output frames: the event is at the step the spell begins, a spell
  shorter than an output interval is seen, and a spell begun after the
  last frame is written when the run then fails or stops (a toggle driven
  past its dead point fails just beyond it). Values: `pins` (the loop's
  pins' and slots' names, `|`-joined, pins first), `sigma` (the scaled
  least singular value at that step), `bound` and `least_norm` (True when
  the step took the least-norm direction).
- `friction_regularized` (`body`, the body the softened row moves; since
  1.24.0): the run's first step solved by the regularized fallback
  ("Regularized friction"), once a run, at that step's end, written when
  the run then fails or stops too. Not judged at a frame: the solver
  books the step, and the run places the event among the others in time
  order. Values: `row` (the kind of the row it softened, the friction row
  that crept the most in that step, else the one held farthest below its
  bound: `friction`, a joint's, `contact_friction`, `law_friction` or
  `coupling_loss`), `contact`, `law` or `coupling` (its element's name;
  none for a joint's friction, whose body is the event's), `v_t` (m/s,
  the transition rate at a row's farthest point) and, since 1.27.0, the
  rigid attempt's worst row at that step: `rigid_row` its kind and
  `rigid_element` its element, each its words joined by `_` with the
  quotes dropped (`rigid_row=law rigid_element=law_bitting3`), left out
  where that attempt named none.

A refusal's events.csv holds the start checks' events (`path_invalid`,
`guide_off_mesh`, at time zero) or the design check's REFUSE and WARN
findings, each as its class with `level`, `region`, `reason` and
`adjustment`. `guide_off_mesh` (`body`) has `guide`, `name`, `kind`,
`distance`, `at` (the sample it points at, body frame), `least`,
`samples`, `samples_on`, `samples_inside`, `facing_wrong`, `deflection`
and `tolerance`.

Floats are written to six significant digits and times to six decimals;
a list's elements (`guide_off_mesh`'s `at`) are written in full, each as
the shortest decimal that reads back to the same double.
summary.md lists the events grouped by kind after its notes.

Proved by: `values_print_as_python`, `tests/golden/smoke/T1/faults`,
`tests/cases/contact_touch_no_load/` (GitHub #42's pad, run by
`every_ladder_case_holds`: one close and one open),
`an_engaged_touch_under_no_load_is_under_its_zero_and_the_catch_over_it`,
`a_pawl_riding_its_face_down_writes_no_law_events` (a ratchet whose pawl
follows each back face to its root: three drops, no law row),
`a_body_resting_by_its_weight_reads_open_under_the_step_sqrt_gap_hold_over_g`,
`a_segment_run_out_stops_the_run_with_its_event`,
`a_motors_current_and_stall_are_its_monitors`,
`a_stall_without_a_current_line_writes_no_current`,
`a_stall_without_a_current_line_writes_no_current_key`,
`a_screws_motor_monitors_read_its_turn_rate`,
`the_smoke_runs_are_the_references_bits`, `t_1_route_events` (full
tier), `faults_events_and_summary_equal_the_reference`,
`refusals_equal_the_reference` (full tier), `twist_slack_is_one_event_a_spell`,
`a_sleeves_slack_is_one_event_a_spell_named_by_its_segment`,
`runner_end_is_one_event_a_spell_at_its_tracks_end`,
`a_runner_at_its_tracks_end_is_one_event_a_spell`,
`coupling_band_is_one_event_a_reversal_and_none_at_backlash_zero`,
`a_coupling_band_crossing_is_one_event_row`,
`loop_singular_is_one_event_through_a_change_point`,
`a_change_point_is_one_loop_singular_row`,
`a_regularized_run_counts_shows_and_names_its_softened_row`,
`a_spell_after_the_last_frame_is_the_stopped_runs_event`,
`a_spell_found_after_the_last_frame_is_written_when_the_run_fails`,
`a_joint_spring_past_its_travel_is_one_event_and_one_inside_none`,
`contact_close_and_open_are_one_event_a_spell`,
`a_contacts_force_at_the_solvers_zero_writes_no_event`,
`a_contacts_force_above_the_tolerance_closes_and_opens_once`,
`contact_past_is_one_event_below_stop_past`,
`a_contact_run_writes_its_columns_and_its_close_and_open_rows`,
`a_contact_past_at_the_start_is_one_contact_past_row`,
`law_open_and_close_are_one_event_a_spell_at_the_step`,
`a_pawls_clicks_are_law_closes_each_on_the_next_tooth`,
`law_past_is_one_event_below_stop_past`,
`a_law_spell_after_the_last_frame_is_the_stopped_runs_event`,
`a_law_run_writes_its_open_and_close_rows_at_the_step`,
`a_held_law_at_its_reach_writes_no_law_spell`,
`a_rough_law_run_writes_law_friction_and_a_close_a_tooth`,
`route_slip_is_one_event_a_spell_at_the_derived_pulley_and_none_held`,
`an_open_cords_slipping_capstan_raises_no_route_slip`,
`a_closed_cord_run_writes_n_segments_and_nodes_and_one_slip_event`,
`a_magnet_pulled_off_is_one_release_and_one_holding_none`,
`a_bumper_struck_is_one_event_a_closing_and_one_pressed_none`,
`a_force_law_run_writes_its_release_and_strike_rows`;
`a_contact_closes_normal_is_its_closing_steps_share_of_the_impact`, `a_periodic_laws_spell_may_pass_several_teeth`, `a_least_norm_step_is_a_loop_singular_on_every_loop_whatever_row_made_it`;
`random_scenes_keep_the_invariants` (full tier: every
generated contact's events and pushes against its gaps, and the same
events under a load of half the Newton tolerance).

## The energy balance

`tendon.npz`'s `energy` holds, at each frame, in joules: `in` (work done
on the mechanism by the drives, gravity and the loads), `node` (lost to
friction at vias, wraps and runners, a cord's drag where it slides
over a node, `solver.node_drag` (1e-7), included; a joint's own `drag`, a
slide's or a hinge's, is in `slide`), `damp` (lost
in the cords' damping, with the stored energy a damped cord carries over
its nodes: "Friction at a node"; in the springs' dampers; and since
1.20.0 in a damper's and a bumper's),
`slide` (lost to joint friction and to a coupling's mesh, and since
1.15.0 to a contact's friction, and since 1.16.0 to a law's, its force
times its slip over the step: each coupling's own share is `tendon.npz`'s
`coupling_loss`, each contact's force `contact_friction`, each law's
`law_friction`), `kinetic` (the bodies'; cords have no
mass), `elastic` (in the stretched cords, the cord wound on drums
included, and in the springs; since 1.20.0 also a magnet's potential,
the work its pull does as its gap closes, and a pressed bumper's
spring), `start` (kinetic plus elastic at the start) and `balance`,
which is `in` less the change in kinetic plus elastic less what was
lost. summary.md prints the last frame's.

What it tells: a balance that is a small share of `in` (or of `start`)
means the step kept the motion's energy; a large one means something
took energy the record does not book. Three things do that and are not
faults: the step's own damping (halve the step: if the balance halves,
it is the step's), a stop catching a moving body (all the body had
shows as balance, since a stop books nothing; a law's follower landing
on its table, a pawl's click, is such a catch), and a corner of a given
motion. An `angle` table is linear between its rows, so its rate jumps
at each row, and a `velocity` drive jumps from rest at t zero; the step
that meets a jump dv of a given rate does the drive's work dv^T M v1
while the kinetic energy changes by dv^T M times the mean of v0 and v1
(the rates before and after, M the generalised mass the jump moves), so
it takes half of dv^T M dv however short the step, as a catch does. A table
sampled at the step therefore books a balance that does not halve with
it (T1/tackle_mu0's corners 3.456e-5 J). What it cannot tell: where the
energy went, or whether a number is right. Involve does not warn about
the balance.

**A regularized step is a change of model at that step** (since
1.24.0). On a step the regularized fallback solves ("The step"), every
friction row takes the smooth law in place of Coulomb's box, so the
answer near such a step is the regularized one: a stuck row may creep at
its transition rate over the step, and the work the smooth law does that
Coulomb's would not is at most the row's bound times that creep, mu N
times `solver.soft_creep` (1e-6) m times the step over the run's duration.
The record books the step's friction as it books any (`slide`), and the
balance carries the difference from the rigid answer from that step on;
it is not first order in the step, since the run at the halved step
takes other steps soft.

**The step's own damping, its rate.** Backward Euler takes from an
undamped oscillation of angular frequency w the same share of its energy
at every step: what it keeps is `1 / (1 + (w h)^2)` of what it had, so
after a time t its energy is `(1 + (w h)^2)^(-t / h)` of the start's,
about `exp(-w^2 h t)` while `w h` is small. That is a damping ratio of
`w h / 2`, which halves with the step: a mode much faster than the
motion a run is about (a stiff cord's, a contact's) is damped by the
step at once, and a slow one keeps its energy for many periods.

Involve's tests hold the record to this at every frame (the ladder
harness's energy walk, `crates/involve/tests/ladders.rs`): every ladder
case, docs example and golden run is run at its step and at half of it
(mk2's motor runs at a half and a quarter), and the balance's part that
does not move with the step, twice the balance at the finer step less the
balance at the coarser, is held within 0.125 of the coarser's (the
second-order share a first-order method leaves) plus the arithmetic's
floor (`newton_tol` times the travel, the steps' rounding, the cords'
strain rounding, and since 1.24.0 gravity's work over one rounding of
each body's position a step, which a body at rest under friction books)
plus the named jumps: a stop's catch, at most the
kinetic energy of the bodies the stop's push reaches, a given
motion's corners, half of dv^T M dv each, derived from the scene, and
(since 1.24.0) each regularized step, booked at its step as a change of
model, its contacts' mu N times the creep bound times the step over the
duration, read from the run's own `solver.regularized` events. A run with
a catch or a corner it is not named for fails, and so does a named run
with none; a run named for regularized steps that takes none fails too. Each run is also held to its own record at every frame: the
balance equal to `in` - (kinetic + elastic - start) - (node + damp +
slide) to the rounding, `start` constant, `node` and `damp` never below
zero, `slide` not below minus the floor, and summary.md's line the last
frame's.

**On scenes nobody wrote** (since 1.24.0). The full tier also runs the
invariant tester (`crates/involve/tests/invariants.rs`): scenes drawn by
a seeded generator from the format's grammar (pendulums with a joint's
drag, slides on springs against their friction, a block pressed through
a contact with friction, a pin lifted off a face, two hinges in a lossy
mesh, a belt under a motor, a weight on a damped cord, one to three in a
scene), each valid, each run at its step, at a half and at a quarter of
it, and with a load of half `newton_tol` on one body of each module,
placed where it has a lever on that body's coordinate (a hinge's off its
axis, a slide's along it). Each is held to what any run must keep, with
no known answer: the record closes; the balance is never below minus the
floor; its step-free part, extrapolated through the balance's first and
second orders from the three steps (a load meeting stuck friction at the
start books a second-order part at its first step, which two steps would
read as step-free), is within the bound above with no named jump (the
generator lays no catch and no corner), its share widened where a cord's
own damping `tau` is light beside the step's: the step takes the share
`z / (1 + z)` of a mode's loss, `z = h / tau`, rational in h, which the
extrapolation leaves `z^2 / ((2 + z)(4 + z))` of, past the walk's share
below `tau` of about 0.63 h; a belt's rest length and its circle of `s`
are kept at every frame; every loss the record books (`node`, `damp`,
`slide`, each coupling's loss, and the balance) changes no more from the
half step to the quarter than from the step to the half, its largest
change over the run (a slide stopped by its friction cancels its
first-order part where it sticks, so the last frame alone can read the
stick's own quantization), allowing a slip's onset its lag (a threshold
the step locates at its end starts a loss up to a step late, so up to
one and a half steps of its rate between the comparisons); a run that
spent more than a quarter of the walk's share of its time at halved
steps was at half its step there, and the three are then read a halving
finer (at a half, a quarter and an eighth); the contacts' events and
pushes agree with their gaps to the row's reach; and the
half-`newton_tol` load changes no event, so no event turns on an exact
zero of a solver quantity, while the perturbed run's frames differ from
the run's (a load that moves nothing checks nothing). The seed, the
count and the steps are printed; a scene that fails is written whole
under `out/invariants/<seed>/`, and fails the test unless its seed is
listed with the issue filed for it.

Proved by: `the_energy_balance_holds_on_every_ladder_case`,
`the_energy_balance_holds_on_every_docs_example`,
`the_energy_balance_holds_on_every_golden_run` (full tier),
`a_catch_counted_twice_leaves_the_bound` (full tier),
`every_ladder_case_holds` (its two energy cases, each account from the
state), `a_contacts_friction_is_booked_as_slide` (a block dragged under
a lever's tip books mu N times its travel), `the_contact_cases_record`
(each contact case's friction booked at Coulomb's loss),
`docs/examples/17-latch/claims.json` (a tooth sliding off a latch's nose,
its friction in slide), `docs/examples/18-cam/claims.json` (a pawl's
clicks, its landings named as catches), `hang_static_stretch`,
`t_1_work` (full tier);
`the_steps_own_damping_is_backward_eulers_rate` (backward Euler's share kept a step, at two steps), `a_given_coordinates_friction_is_its_rows_its_drives_and_slides_at_every_frame` (a joint's drag booked as slide);
`the_energy_balance_holds_on_every_ladder_case` for the regularized
step's booking (the ladder's cup, #21's disc in a two-face
cup, books its soft steps at the step, the term named in the walk's soft
columns, and its balance closes; #22's dead point did too until
1.24.0 ran it rigid);
`random_scenes_keep_the_invariants` (full tier),
`each_invariant_fails_on_its_defect` and
`the_refinements_terms_are_their_derivations` (the invariant
tester, its checks each failing on a run read back with its defect
written in, and the extrapolation's term for a lightly damped cord
against its closed form).

## The output quantities

`outputs.md` says which file holds what and in which shape; this is what
each quantity means.

`tendon.npz`, one row a frame:

- `t` (s): the frame's time; frames are at `scenario.output_rate` a
  second from zero to `scenario.duration` (or `--duration`). The first
  frame, at zero, is the laid state, before any step is solved: every
  body at its start, each cord's `tension` its lay's (zero laid at rest,
  its `pretension` laid so), and the forces the step solves for,
  `drive`, `stop_force` and `friction`, zero, as is `trajectory.npz`'s
  `motor_torque`. The second frame is the first solved one.
- `q`, `v`: each moving joint's coordinate (m on a slide, rad on a
  hinge, relative to its parent) and its rate (m/s, rad/s), in
  `meta.dofs`' order (the moving bodies in the scene's order). A joint
  of more than one coordinate (since 1.19.0) has its n adjacent, in its
  joint's order, named by `meta.coords` (`body:coordinate`, written only
  on such a run): a ball's `q` is the rotation vector of its own turn,
  at most pi, and its `v` its angular velocity relative to its parent,
  both in its parent's frame (see "Bodies and their joints").
- `drive` (N or N m): see "Drives".
- `tension` (N), `length` (m), `rest` (m): each segment's tension, its
  length (spans and arcs) and its rest length, named `cable:k`.
- `theta` (rad): each node's turn (see "Nodes"), named
  `cable:k:type:body`; zero at ends and drums.
- `s`, `slide` (m): each via's and wrap's place on its cord and its
  slide since the lay (see "Nodes"), named `cable:k`.
- `wound` (m): each drum's wound length, named `cable:k`.
- `stop_gap` (m), `stop_force` (N): see "Stops".
- `friction` (N or N m): see "Friction at a joint".
- `energy` (J): see "The energy balance".
- `spring_force` (N), `spring_length` (m): each spring's force and
  length, named by `meta.springs`; only in a run with a spring (see
  "Springs").

`trajectory.npz`, one row a frame, every body in the scene's order:

- `X` (m): the centre of mass in the world; `Q`: the orientation (x, y,
  z, w) in the world; `V` (m/s): the centre of mass's velocity; `W`
  (rad/s): the angular velocity (zero for a slide or a fixed body on the
  world).
- `angle` (rad): a hinge's own coordinate, zero for other bodies.
- `motor_torque` (N m): a hinge's `drive` (see "Drives"); zero
  elsewhere.
- `x` (m): each cord's points in the world, as drawn: an end's or via's
  point, a wrap's in-tangent point, marker and out-tangent point, a
  drum's take-off. `tension` (N): the tension of the cord from each
  point to the next, zero at a cord's last point.
- `motor_current` (A): a motor's current on its `current` line (see
  "Drives"); NaN for every body whose motor declares none and every body
  with no motor.
- `ctype`, `cbody`, `reaction` and `bb_depth_end` are the particle
  solver's, at their neutral values.

**Reactions (1.17.0).** `tendon.npz`'s `reaction_force` (N) and
`reaction_moment` (N m) hold, at every frame and for every body, what
its parent exerts on it through its joint (the world, for a body on the
world): the force, and the moment about the joint's point (a hinge's
pivot, or the origin of a slide's, a screw's or a fixed body's frame,
where the body has moved it), both in the world. Its negative acts on
the parent. `meta.reactions` names the bodies, every body of the scene
in its order. They are written for a run whose scene has a chained body
or a joint's `pin`; a run with neither writes neither, so the files of a
scene without one are the bytes they were before.

After each accepted step the reactions are found from the leaves of
each chain inward, the backward pass of the recursive Newton-Euler
method: a body's reaction is what moves it (its mass times its centre's
acceleration, and its angular momentum's rate) less every other force
on it (its weight, loads, cords, springs, stops, pins, slots, contacts),
plus what its children's joints carry. The acceleration is backward
Euler's own: each body's change of momentum over the step, over the
step, the same difference the step's rows hold, so no second derivative
is taken and the reaction lags the instant by half a step, as the step
does. At the first frame, before any step, they are the statics at the
scene's pose.

Along a joint's free direction (a hinge's axis for the moment, a
slide's for the force) the reaction is what drives or holds the joint:
its drive, its friction, its spring, exactly in a chain and to first
order in the step for a hinge on the world. Across it, it is what the
pin and its bearing carry: a hinge's pin's radial load, the force's
part across its axis, and a slide's normal load, its part across the
travel. That load is what a `mu` that reads the reaction takes, a step
late ("Friction at a joint"), and what the design check's `pin_load`
holds to the pin's limit, from the statics alone ("The design check");
the run's is the dynamic one, its peak over the frames above the
statics while the bodies accelerate.

A force the run does not resolve into a point (a coupling's mesh, a
law, a runner on its sleeve, a twisted segment's torque about its axis,
a joint's friction against a body that is not its parent) is in a
reaction only along the joint's free direction: the run names each one
in `meta.reaction_omits`, so a reaction across a joint is never short
of a force without the file saying which, and a `mu` that would read
such a reaction is refused ("Friction at a joint").

No event says a pin is past its limit while the run goes: the design
check's `pin_load` judges a pin's load from the statics before the run,
and the run's peak is read from these arrays (a `pin_overload` event at
the run's peak is not in this release).

Proved by: `the_smoke_runs_are_the_references_bits`,
`the_model_pages_statements_hold_on_small_scenes`,
`a_spring_adds_its_force_and_length_and_nothing_else_does`,
`a_body_of_several_coordinates_names_each_column_and_nothing_else_does`,
`a_run_of_each_joint_kind_writes_its_coordinates_against_its_poses`,
`checked_runs_are_the_unchecked_bytes`,
`a_run_repeats_to_the_byte` (full tier);
the joints' reactions (since 1.17.0):
`every_ladder_case_holds` (`tests/cases/chain_reactions`, a two-link
chain's reactions at each hinge against its statics;
`tests/cases/world_reactions`, the reactions of bodies on the world
against their force balance; `tests/cases/chain_pendulum`, a pendulum
on a chained hinge whose pin's friction shrinks its swing by the same
amount each period; `tests/cases/pin_friction`, a pinned hinge held
until its motor passes its weight's moment and its pin's friction),
`a_chained_joints_reaction_along_its_free_direction_is_its_drive_and_friction`,
`the_lays_reactions_are_the_statics_at_the_scenes_pose`,
`a_scene_without_a_chain_or_a_pin_computes_no_reaction`,
`a_chained_run_writes_its_joints_reactions_named_by_the_meta` (the
recursion and its arrays),
`the_lagged_pin_bound_keeps_the_pendulums_decay_and_its_steps`,
`the_lags_gain_is_the_carried_bodies_mu_r_p_m_c_over_i`,
`a_pins_friction_the_reaction_cannot_give_is_refused_by_name` (the
friction that reads them),
`the_quasi_static_reactions_are_the_carried_weights_and_loads`,
`a_slides_pin_load_is_the_part_across_its_travel` (the design check's
pin load), `docs/examples/19-arm/claims.json` (a two-link
printed arm lifted by a motor at each joint: each pin's load at rest
and its peak, each pin's friction over its load, and the design
check's REFUSE on an undersized pin).

## Numbers

Every number on this page, by its key in `involve limits --json` (the
exit statuses by theirs in `exit_statuses`). A test reads this table and
fails when a value is not the binary's.

| Key | Value | Unit | What |
|---|---|---|---|
| `exit_statuses.0` | 0 |  | done |
| `exit_statuses.1` | 1 |  | the run stopped |
| `exit_statuses.2` | 2 |  | refused to start |
| `exit_statuses.65` | 65 |  | an input is not valid |
| `scene_bounds.CHAIN.high` | 16 |  | the deepest chain of parents |
| `scene_bounds.PIN_GAP.high` | 1e-6 | m | eps_p: a pin's or a slot's gap at the scene's pose, most; `loop_singular`'s bound sqrt(eps_p / L) |
| `scene_bounds.PINS.high` | 4 |  | a scene's pins and slots together, most |
| `scene_bounds.AXES_PARALLEL.high` | 1e-12 |  | the cosine of the angle between a universal's two axes, most (square to each other) |
| `solver.step_default` | 0.0001 | s | the step left out |
| `solver.newton_tol_default` | 1e-8 | N or N m | the residual a step is accepted at, left out |
| `solver.newton_max_default` | 30 |  | Newton's iterations before a halving, left out |
| `solver.halvings` | 8 |  | the most a step is halved |
| `solver.floor_ulps` | 4 |  | the floor's reach, in doubles |
| `solver.singular_pivot` | 1e-13 |  | a pivot under this share of the largest: singular |
| `solver.node_drag` | 1e-7 | N s/m | the drag on a node's slide rate |
| `solver.run_out_steps` | 10 | steps | a failed step this near a span's or rest length's zero is a run-out |
| `solver.run_out_pass` | 0.05 |  | a span turned round under this share of its longest: run out |
| `solver.step_absorb` | 0.01 |  | a leftover under this share of the step joins the last step |
| `solver.split_least` | 0.00390625 |  | a split's shortest part, a share of the step |
| `solver.split_strain` | 1 | newton_tol / EA | a crossing's least strain at the unsplit end, for a split |
| `solver.splits_per_segment` | 1 |  | a step's splits for one segment, most |
| `solver.split_iters` | 60 |  | the solves spent locating a split's instant, most |
| `solver.soft_creep` | 1e-6 | m | the creep the regularized friction gives up: a stuck row's most at its farthest point over the run |
| `solver.split_tol` | 1e-6 |  | a split's instant located within this share of the step |
| `solver.thrust_lag` | 1 | steps | a thrust bearing's pull read this many steps before |
| `solver.pin_lag_gain` | 0.5 |  | a reaction-read friction's lag gain, most |
| `solver.inside_eps` | 1e-12 |  | a neighbour this near a circle is on it |
| `solver.ref_fallback_x` | 0.9 |  | an axis's x part from which its default `ref` is y |
| `solver.tangent_tol` | 1e-13 | m | a drum wound past its anchor by more than this is off |
| `solver.fold_margin` | 0.017453292519943295 | rad | a via folds within this of pi |
| `solver.stop_opposed` | -0.999 |  | the most a stop's normals' dot product may be |
| `solver.gap_hold` | 1e-12 | m | a closed stop's gap held |
| `solver.stop_past` | 1e-6 | m | a stop's gap past this is `joint_past_stop`, a contact's `contact_past` |
| `solver.route_clearance_radii` | 1 | cord radii | `route_through_body`'s depth |
| `solver.route_depth_radii` | 4 | cord radii | the depth measured, past it `inf` |
| `start.guide_tolerance_deflections` | 2 | deflections | a guide's samples' reach of its mesh |
| `start.guide_coverage_least` | 0.75 |  | the share of a guide's samples on its mesh |
| `start.guide_dense_most` | 4194304 | samples | the most a guide is resampled at |
| `fit.hint_samples_most` | 4096 | samples | a refused guide's samples measured against each fitted patch, most |
| `design.stroke_poses` | 16 |  | the stroke's poses |
| `design.hinge_substep` | 0.39269908169872414 | rad | the largest turn between route evaluations |
| `design.cord_clearance` | 0.0001 | m | a cord's clearance beyond its radius |
| `design.touch_tol` | 1e-06 | m | the touch tolerance without `mesh_deflection`: a cord's, and two meshes' (`interference`) |
| `design.bend_diameters_default` | 2 | cord diameters | the least bend radius by default |
| `design.angle_near` | 0.08726646259971647 | rad | an angle near its range's end |
| `design.capstan_ratio` | 10000 |  | the most a capstan holds |
| `design.wrap_side_margin` | 0.017453292519943295 | rad | a wrap's arc over the turn its neighbours imply |
| `design.stop_rate_none` | 1e-12 | m per m or rad | a gap that does not close |
| `design.mass_least` | 1e-05 | kg | a plausible mass, least |
| `design.mass_most` | 1000 | kg | a plausible mass, most |
| `design.density_least` | 50 | kg/m^3 | a plausible density, least |
| `design.density_most` | 25000 | kg/m^3 | a plausible density, most |
| `design.modulus_least` | 1000000 | Pa | a plausible cord modulus, least |
| `design.modulus_most` | 400000000000 | Pa | a plausible cord modulus, most |
| `design.strength_least` | 1000000 | Pa | a plausible cord strength, least |
| `design.strength_most` | 6000000000 | Pa | a plausible cord strength, most |
| `design.mu_least` | 0 |  | a plausible friction coefficient, least |
| `design.mu_most` | 1 |  | a plausible friction coefficient, most |
| `design.mesh_size_least` | 0.0001 | m | a mesh's size, least |
| `design.mesh_size_most` | 10 | m | a mesh's size, most |
| `design.diameter_least` | 1e-05 | m | a cord's diameter, least |
| `design.diameter_most` | 0.05 | m | a cord's diameter, most |
| `design.radius_most` | 1 | m | a wrap's or drum's radius, most |
| `design.gravity_standard` | 9.81 | m/s^2 | standard gravity |
| `design.gravity_tolerance` | 0.05 |  | gravity's share off standard |
| `design.span_most` | 10 | m | a span's length, most |
| `design.spring_end_coils` | 2 | coils | a spring's end coils, beside its active turns |
| `design.spring_wire_share` | 0.5 |  | the share of a spring's diameter its wire must be under |
| `design.pin_load_share` | 0.5 |  | the share of a pin's limit its load may reach before it is warned |
| `design.force_fd_step` | 1e-06 | m or rad | the central difference's step for a magnet's load at rest |
