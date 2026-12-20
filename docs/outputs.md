# What a run writes

`involve run` writes four files: `trajectory.npz`, `tendon.npz`,
`events.csv` and `summary.md` - packed with the scene as it ran into one
`.isim` (the default: beside an `.iscene`, and in a loose scene's folder,
named as `involve pack` names the scene; or `--out x.isim`), or loose
into a folder (`--out DIR`) with that `.isim` beside them, `DIR/NAME.isim`
(`--no-pack`: the four files alone). A scene the start checks refuse writes only `events.csv`
and `summary.md`, naming what refused it. This page says what each file
holds; `docs/scene-format.md` is the scene.

Units are SI (m, kg, s, N, rad) and positions are in the world frame
unless a field says otherwise. The first frame (t = 0) is the scene as
laid, before any step is solved: the bodies at their start, each cord's
tension its lay's (0 for a cord laid at rest, its `pretension` for one
laid at one), and the forces a step solves for 0: `drive`, `stop_force`
and `friction` in `tendon.npz`, `motor_torque` in `trajectory.npz`, the
energy record's flows. The second frame is the first solved one: read a
held drive's torque or a stop's force there or later. Each file is written as `NAME.part`, flushed
to the disk and renamed when whole: a file under its own name is always
complete.

## trajectory.npz

Every body and every cord at each output frame: what the viewer draws. A
NumPy `.npz` (a zip of `.npy` arrays, format version 1): `involve
export` writes any of its arrays of a row per frame as CSV
(`docs/cli.md`), `numpy.load`
reads it, and any zip tool lists it. F is the number of frames
(`scenario.duration x scenario.output_rate + 1`), nb the number of bodies
(every body of the scene, in its order), n the number of cord points (all
cords, one after another).

| Array | Shape, type | What it is |
|---|---|---|
| `involve_trajectory` | (), int64 | the file's format version: 1 |
| `meta` | (), unicode | JSON (below) |
| `t` | F, float64 | each frame's time (s) |
| `X` | F x nb x 3 | each body's centre of mass in the world (m) |
| `Q` | F x nb x 4 | each body's orientation in the world, a quaternion x, y, z, w (a body on a parent: turned by its parents too) |
| `V` | F x nb x 3 | each body's centre-of-mass velocity (m/s) |
| `W` | F x nb x 3 | each body's angular velocity (rad/s; a hinge's about its axis, 0 for slides and fixed bodies; a body on a parent: its parents' added) |
| `angle` | F x nb | a hinge's angle (rad), its joint's own (on a parent, relative to it); 0 for other bodies |
| `x` | F x n x 3 | each cord's points as drawn: an end's or a via's point, a wrap's tangent points and the point between, a drum's take-off |
| `tension` | F x n | the tension of the segment that starts at each point (N); a cord's last point carries 0 |
| `motor_torque` | F x nb | a hinge's drive torque (N m: a motor's, or what holds a prescribed or held joint), and a screw's about its axis (its drive force on the travel over its turn per metre); 0 elsewhere. On a joint with a motor under an `angle` table the motor's line acts under the table, and while the table runs this is the table's drive beyond the line (tendon.npz's `drive`), not the motor's own torque; the motor's current (`motor_current`) is from its own torque on its line |
| `ctype`, `cbody` | F x n, int32 | the particle solver's contact fields, at their neutral values here (0, -1) |
| `reaction` | F x n x 3 | the particle solver's contact reactions: zero here |
| `bb_depth_end` | F x 0 | the particle solver's samples: none here |
| `motor_current` | F x nb | a motor's current on its `current` line (A), from the motor's own torque (0 while a `noback` holds the joint, whatever `motor_torque` reads then); NaN for every body whose motor declares none and every body with no motor |

`meta` holds `bodies` (their names, in the arrays' order), `cables` (for
each cord its `name`, its points' range `start`-`end` in `x` and `tension`,
and `s`, each point's arc position as laid, m; a closed cord, a belt, has
`closed`: `true` too, and its last point is its first's place at every
frame, so its points close the loop), `mode` (`"tendon"`),
`substep` (the step, s), `samples` (0), `scene` (the scene file's path as
given to `involve run`) and `involve` (the version of the program that
wrote it).

## tendon.npz

The solver's own state at each frame, for analysis: one float64 array a
quantity, a row a frame, and a `meta` JSON naming the columns.

| Array | Shape | What it is |
|---|---|---|
| `t` | F | time (s) |
| `q`, `v` | F x nq | each moving joint's coordinates (m on a slide, rad on a hinge, m on a screw: its travel along its axis, its turn `screw_turn` below) and their rates, relative to its parent for a body with one (`bodies[].parent`); a joint of more than one coordinate has as many adjacent columns (below); `meta.dofs` names each column's body |
| `drive` | F x nq | each prescribed coordinate's drive force or torque (N, N m), its joint's friction at the given rate included (since 1.21.1; `friction` below), and since 1.27.0 a contact's friction against the drive's own slip (`docs/model.md`, "Contacts"), in its coordinate's terms: on a screw the force on its travel (N), the motor's torque times its turn per metre, 2 pi / `pitch` (negative for a left `hand`); the torque itself is trajectory.npz's `motor_torque`. On a joint with a motor under an `angle` table, the motor's line acts under the table and this is what the table adds beyond it: the whole torque the table's motion takes is this plus the motor's line at the joint's rate (`docs/model.md`, "Drives"). 0 on a coordinate no drive gives |
| `tension`, `length`, `rest` | F x segments | each cord segment's tension (N), length and rest length (m); `meta.segments` names them (`cord:k`) |
| `theta` | F x nodes | each node's turn: the angle the cord wraps or bends through there (rad); `meta.nodes` (`cord:k:type:body`) |
| `s`, `slide` | F x inner nodes | at each via and wrap, the cord's arc position there and how far it has slid from where it was laid (m); `meta.inner_nodes`. A runner is an inner node too: the fabric does not run through it, so its `s` stays where it was laid and its `slide` is 0 (its place is `runner_z`, below). On a belt every node is an inner node, and a pulley's `slide` is how far the belt has slipped over it (0 while it grips, and always 0 at a `teeth` wrap); its `s` is the belt at the wrap's place, which a slip leaves where the belt is: it moves by the belt's motion relative to the wrap's place, not at all while the wrap grips, and not by the pulley's surface sliding under it (since 1.21.1; through 1.21.0 it moved with the surface, and the spans traded rest length as the belt slipped, `model.md`'s "A belt's slip") |
| `wound` | F x drums | the length wound on each drum (m); `meta.drums` |
| `stop_gap`, `stop_force` | F x stops | each stop's gap (m) and contact force (N); `meta.stops` |
| `friction` | F x rows | each joint friction row's force (N, N m), on a coordinate a drive gives the slip's at its given rate, against it (since 1.21.1; 0 before, and 0 at a given rate of exactly 0, a `noback`'s hold); `meta.friction` (`body\|parent`; a row of a joint of more than one coordinate `body:coordinate\|`, one a coordinate, since 1.19.0) |
| `energy` | F x 8 | the energy record (J), `meta.energy` names its columns: `in` (work done by the drives, gravity and the loads), `node` (dissipated by friction at vias and wraps, the cord's drag where it slides over a node, `solver.node_drag`, included; a joint's own `drag` is in `slide`; never negative), `damp` (in the cords' damping, with the stored energy a damped cord carries over its nodes), `slide` (at the joints: their friction, a driven joint's included since 1.21.1, and a coupling's mesh loss, `coupling_loss` below), `kinetic`, `elastic`, `start` (kinetic plus elastic at t = 0), and `balance` = in - (kinetic + elastic - start) - dissipated, which a good step keeps near 0 |

A scene with no cord (since 2.0.0: `tendons.cables` empty or left out)
writes every cord table all the same, with a row a frame and no column:
`tension`, `length`, `rest`, `theta`, `s`, `slide` and `wound` are F x 0,
and `meta.segments`, `meta.nodes`, `meta.inner_nodes` and `meta.drums`
are empty lists; trajectory.npz's cord arrays (`x`, `tension`, `ctype`,
`cbody`, `reaction`, `bb_depth_end`) are F x 0 (x 3) the same way, and
summary.md says `no cords`.

A body on a joint of more than one coordinate (since 1.19.0) has that
many adjacent columns in `q`, `v` and `drive`, in its joint's order, and
`meta.dofs` repeats its name once a column (so looking a body up by name
finds its first column). Such a run's meta adds `coords`, right after
`dofs`: one `body:coordinate` a column, for every body (`Lid:angle`,
`Carriage:travel` for the bodies of one coordinate). A run without such a
body writes no `coords`, and no column of any run moves. The columns:

| Joint | Columns | `q` | `v` |
|---|---|---|---|
| `cylindrical` | `turn`, `travel` | its turn about its `axis` (rad) and its travel along it (m) | their rates |
| `universal` | `a`, `b` | its turns about `axis_a` and about `axis_b` as `axis_a`'s turn carries it (rad) | their rates |
| `ball` | `rx`, `ry`, `rz` | the rotation vector of its own turn, `log` of it: the turn's axis times its angle, at most pi (rad); past a half turn from the scene's pose it flips to the opposite sense while the body turns on smoothly | its angular velocity relative to its parent (rad/s) |
| `free` | `x`, `y`, `z`, `rx`, `ry`, `rz` | its centre of mass's travel from the scene's pose (m), then the rotation vector of its turn about it (rad, as a ball's) | the centre of mass's velocity (m/s), then its angular velocity (rad/s) |

A ball's and a free body's vectors are in its parent's frame: the world
at the scene's pose, carried by the parent as it moves (a free body has
no parent: the world). So `q` is zero at the scene's pose, and the
body's orientation is its parent's carry times `exp(q)` times its scene
quaternion. trajectory.npz's `angle` stays a hinge's: it is 0 for each of
these joints, whose pose is in `X` and `Q`.

A closed cord (`closed: true`, a belt) has as many segments as nodes:
segment j runs from node j to node j + 1 and the last from the last node
back to node 0, so `meta.segments` names `cord:0` to `cord:n-1` and
`meta.inner_nodes` every node from `cord:0`. Its tight and slack sides are
its segments, their tensions the `tension` columns. A run with one adds
no array; its meta lists the closed cords' names under `closed`, written
only when the run has one.

A run with a spring (`tendons.springs[]`) adds two arrays after
`energy`, and a run without one writes neither (nor `meta.springs`):

| Array | Shape | What it is |
|---|---|---|
| `spring_force`, `spring_length` | F x springs | each spring's force along its line (N, positive stretched: k (L - L0) + c dL/dt) and its length between its two ends (m); `meta.springs` names them, in the scene's order |

A run with a twisted segment (a cord's first `end` node with a `twist`,
`docs/scene-format.md`) adds two arrays after those, and a run without
one writes neither (nor `meta.twists`):

| Array | Shape | What it is |
|---|---|---|
| `twist_angle`, `twist_length` | F x twisted segments | each twisted segment's twist angle theta (rad: 2 pi times its laid `turns`, plus the first node's body's turn about the twist's axis since the lay, less the second node's body's) and its helix's length P = sqrt(S^2 + (r theta)^2) (m, S the reach between its two nodes along the axis, r its `radius`), the length its tension follows (the same number as the segment's `length`); `meta.twists` names them (`cord:0`, the cord's first segment; a sleeve's every segment, `cord:j`, several a cord, a runner's turn about the axis counted in theta) |

A run with a runner (a cord's inner node of `type` `runner`, sliding on a
`cylinder` guide: `docs/scene-format.md`, `model.md`, "Twisted segments")
adds three arrays after those, and a run without one writes none of them
(nor `meta.runners`):

| Array | Shape | What it is |
|---|---|---|
| `runner_z`, `runner_friction`, `runner_normal` | F x runners | each runner's place along its guide's axis from the guide's `point` (m, between the guide's `z0` and `z1`), the friction force the surface puts on it along the axis (N, positive along the axis: the pull of its two segments along the axis reversed, `T_{k-1} S_{k-1} / P_{k-1} - T_k S_k / P_k`; at a track's end, where the end carries the rest, its bound `mu N` against the pull) and its normal force on the core (N: the pressure of its two half-segments, `T_{k-1} th_{k-1} + T_k th_k`, th = r theta^2 / (2 P)); `meta.runners` names them `cord:k:body:guide` (its cord, its node's index in the route, its guide's body and the guide's `name`) |

A run with a coupling (`tendons.couplings[]`: two gears, a rack and its
pinion, a worm and its wheel; `docs/scene-format.md`) adds three arrays
after those, and a run without one writes none of them (nor
`meta.couplings`):

| Array | Shape | What it is |
|---|---|---|
| `coupling_force` | F x couplings | the force or torque the mesh holds `body_b` by (N on a slide, N m on a hinge: the multiplier lam of its law `q_b - ratio q_a = d`; the reaction `-ratio lam` on `body_a`), 0 while the teeth are apart inside the backlash, and 0 at frame 0 (no step has solved it yet, even where a load already hangs on the mesh). Where `body_a` is given by a drive the mesh's loss acts on `body_b` too, so what `body_b` receives net of the loss is lam plus it. In a held chain of lossy couplings (a self-locking train with its load on it) each stage's lam is one admissible split of the holding, the least-norm one: the output torque, the speed and the loss are determinate, a stage's own share is not |
| `coupling_d` | F x couplings | the relative coordinate d = `q_b - ratio q_a`, less its value at the scene's pose, in `body_b`'s units (rad on a hinge, m on a slide): within `[-backlash / 2, backlash / 2]` to the solve's tolerance, at an edge while the teeth touch, and 0 to the solve's tolerance at a backlash of 0 |
| `coupling_loss` | F x couplings | the energy the mesh's loss has taken since t = 0 (J, never falling): the coupling's share of the energy record's `slide`, 0 for an efficiency of 1 |

`meta.couplings` names their columns, each coupling's `name`, in the
scene's order. A step the solver halves or splits books a lossy
coupling's `coupling_loss` at the step's end force over the whole step
(summary.md says how many such steps there were, only when there were
any); on every other step the losses add up to the record's mesh loss to
the bit. A step on which the teeth meet across the backlash books the
mesh's slip at the load it passes, not the catch's energy, which
`balance` holds: `(1 / eta - 1)` times the mesh's force less the
catch's impulse (the one that brings `body_b`, and whatever it drives,
to speed, with the loss's own share where the loss is on `body_a`'s
coordinate) times the loss's coordinate's move after the teeth met, the
force scaled by the ratio where that coordinate is `body_a`'s (since
1.21.1; before, `coupling_loss` jumped at a catch by what the step's
impulse times its move made of it).

A run with a pin or a slot (`tendons.pins[]`, `tendons.slots[]`: a loop
of parts closed by joining a point of one to a point or a line of
another; `docs/scene-format.md`) adds an array after those, and the
reactions' components after it, a run with a pin `pin_reaction` and a run
with a slot `slot_reaction`; a run without one writes none of them (nor
`meta.pins` or `meta.slots`):

| Array | Shape | What it is |
|---|---|---|
| `pin_force` | F x 3 loops | the force the pin or the slot puts on its `body_a` at its point, in the world (N; x, y, z, three columns a loop), its negative on `body_b`: a pin's lies in the plane normal to its `axis` (the pin holds the two points together in that plane only), a slot's along the normal to its line in that plane; 0 at frame 0 (no step has solved it yet) |
| `pin_reaction` | F x 2 pins | each pin's force on its `body_a` along its two normals (N; two columns a pin, side by side): the directions across its `axis` that `meta.pins` gives, fixed for the run, so `pin_force` is the sum of the two along them; 0 at frame 0 |
| `slot_reaction` | F x slots | each slot's force on its `body_a` along its line's normal (N): the direction across both its `axis` and its line, which turns with `body_b` (`meta.slots` gives it at the scene's pose); 0 at frame 0 |

`meta.pins` names the pins, in the scene's order, and `meta.slots` the
slots, each key only in a run with one of its kind: each entry is an
object, the pin's or slot's `name` and its `normals`, the unit directions
its reaction's components are along, in the world at the scene's pose (a
pin's two, a slot's one). `pin_force`'s column triples are every pin, then
every slot, in that order.

A run with a screw (a body of `kind` `screw`: a lead screw, a bolt as an
axis, a threaded lid) adds two arrays after those, and a run with a
spring on a joint (a `tendons.springs[]` entry naming a `joint`: a
torsion spring on a lid, a living hinge) two more after them; a run
without one writes none of its pair (nor its meta key). A joint spring's
arrays are its own: `spring_force`, `spring_length` and `meta.springs`
stay the springs between two points.

| Array | Shape | What it is |
|---|---|---|
| `screw_turn` | F x screws | each screw's turn about its axis since the scene's pose (rad): its travel `q` times 2 pi / `pitch`, negative for a left `hand` |
| `screw_torque` | F x screws | the friction torque about the axis (N m), the thread's and a `drag` on the screw's joint together: the friction rows on the screw's travel (`friction`'s row for it, N) times `pitch` / (2 pi), signed as `screw_turn`, the torque that does the friction's work on the turn (a motor lifting through the thread pays it beside the load's own `W pitch / (2 pi)`); 0 for a screw with neither a thread's `mu` nor a `drag`, and 0 at frame 0 |
| `joint_spring_moment` | F x joint springs | each joint spring's moment (N m on a hinge) or force (N on a slide or a screw), k (q - q0) + c dq/dt, positive wound past its rest toward +q (the joint feels its negative); at frame 0 its preload, k (0 - q0) |
| `joint_spring_q` | F x joint springs | its body's coordinate q (rad on a hinge, m on a slide or a screw), the same number as that body's `q` column |

`meta.screws` names the screws' columns, each screw's body, in the
scene's body order, and `meta.joint_springs` the joint springs', each
its `name`, in the scene's order.

A run with a contact (a `scenario.contacts[]` entry: a pin in its slot,
a lever's tip on a block) adds four arrays after those; a run without one
writes none of them (nor the meta key).

| Array | Shape | What it is |
|---|---|---|
| `contact_normal` | F x contacts | each contact's normal force (N, never negative): the push on `body_a`'s patch along the normal from `body_b`'s surface toward it, its negative on `body_b`; 0 while the gap is open, and 0 at frame 0 |
| `contact_gap` | F x contacts | each contact's gap (m): positive open, 0 touching, negative past, between the two patches' nearest points found at the frame's pose; a patch that came round its face's edge from behind reads, until it is clear of the face, how far it still is from clear, always open |
| `contact_friction` | F x contacts x 3 | each contact's friction force on `body_a` (N), a world vector (x, y, z): Coulomb's, at most `mu` times the normal force along each of two tangents fixed in `body_a`, against the two patches' slip; its negative on `body_b`; 0 while the gap is open |
| `contact_point` | F x contacts x 3 | each contact's point (m, world, x, y, z): `body_a`'s surface point nearest `body_b`'s on a face, the wall's on a bore, found at the frame's pose, whether the gap is open or closed |

`meta.contacts` names the contacts' columns, each its `name`, in the
scene's order.

A run with a law (a `tendons.laws[]` entry: a cam's lift against its
angle, a ratchet's pawl against its wheel) adds five arrays after those,
and a sixth, `law_friction`, where one of its laws has friction (a
`point` and a `mu` above 0, its own or the friction table's); a run
without a law writes none of them (nor the meta key), and one whose laws
are all frictionless no `law_friction`.

| Array | Shape | What it is |
|---|---|---|
| `law_force` | F x laws | each law's force on `body_b`'s joint coordinate (N on a slide, N m on a hinge): the push that keeps it on its side of the table, positive along `+q` for a law `">="` and negative for `"<="`, with its friction's share on that coordinate where the law has friction; 0 while the follower is off its profile, and 0 at frame 0 |
| `law_reaction` | F x laws | the same push on `body_a`'s coordinate (N on a slide, N m on a hinge), the force through the table's slope: minus the slope times the push (at a ratchet's foot, the two faces' shares each through its own slope), with its friction's share on that coordinate; a cam's torque against its drive, a wheel's hold against its load, a wedge's push against its drive |
| `law_gap` | F x laws | each law's gap (m on a slide, rad on a hinge): how far `body_b`'s coordinate is off the table on the law's side, `q_b - f(q_a)` for `">="` and `f(q_a) - q_b` for `"<="`; 0 while the follower rides its profile (to the solver's tolerance: a residual penetration reads negative, as `contact_gap`'s past), positive once it has lifted off |
| `law_opens` | F x laws | how many times so far each law has opened (at the end of a step its gap above `solver.gap_hold` and either its force zero, to the run's `newton_tol`, or its gap past the step's reach on the row, `newton_tol` h^2 over the largest coordinate's mass: a law pushing its follower is not open at a gap the step's Newton leaves within that reach): the follower's lift-offs, the pawl's rides over a tooth. Counted at every step, not at the frames, so the count is the same at any `output_rate` |
| `law_closes` | F x laws | how many times so far each law has closed again (open no longer): the follower's landings, the pawl's clicks. Counted at every step, as `law_opens` |
| `law_friction` | F x laws | each law's friction force (N) at its `point`: along the profile's tangent there (on a corner, the tangent of the face it touches) on `body_b`, its opposite on `body_a`, against the slip of the point over `body_a`'s surface, at most `mu` times the contact's normal force at the point (to `solver.newton_tol`). That normal force is the law's multiplier times `|t| / |e x u|`, where `t = f' e - u` is the point's slip direction over `body_a` (the profile's tangent there; only its length enters), `e` the point's motion per unit `q_b` and `u` `body_a`'s surface's motion there per unit `q_a`; the multiplier is `law_force` without its friction's share, `s (law_force - J_b law_friction)` with `s` 1 for `">="` and -1 for `"<="` and `J_b` the slip per unit rate of `q_b`. It is not `law_force` over the cosine of the pressure angle: on a hinge follower `law_force` is a moment (N m) and `|t| / |e x u|` carries the lever arms (1 / m), and on any follower `law_force` carries the friction's share; 0 for a law without friction (written for a run where another law has some) and while the follower is off its profile. Where one of the law's two bodies is driven (or fixed), the profile sets the follower's motion and so the slip: the force is the bound against that slip, and 0 once the drive stops. Seated in a valley of the table (both faces touching), 0: the two faces lock the pair and carry its whole force |

`meta.laws` names the laws' columns, each its `name`, in the scene's
order.

A run whose scene has a body on another moving body (`bodies[].parent`,
an arm's elbow on its upper arm) or a joint with a pin (a
`tendons.joints[]` entry with `pin_radius` or `pin`) adds two arrays after
every one above: what each joint carries. A run with neither writes
neither (nor the meta keys below).

| Array | Shape | What it is |
|---|---|---|
| `reaction_force` | F x bodies x 3 | the force each body's parent (or, for a body on the world, the world) exerts on it through its joint (N, a world vector, x, y, z): what moves the body (its mass times its centre's acceleration) less every other force on it (its weight, loads, cords, springs, stops, pins, slots, contacts) plus what its children's joints carry. Its negative acts on the parent. Every body has one: a fixed body on the world carries what the ground holds there, its weight and the cords' pulls on it. At frame 0 the statics at the scene's pose (no motion yet); at every other frame from the step just taken, the acceleration read from the step's change of momentum, so it lags the instant by half a step, as the step itself does |
| `reaction_moment` | F x bodies x 3 | the moment (N m, a world vector) of the same joint, about the joint's point: a hinge's pivot, or the origin (`position`) of a slide's, a screw's or a fixed body's frame, as the body has moved it. Along a joint's free direction (a hinge's axis for the moment, a slide's for the force) the reaction is what drives or holds that joint: its motor's torque or its drive's, its friction, its spring; across it, what its pin and bearing carry |

`meta.reactions` names the bodies, every body of the scene in its order.
A force that acts between two bodies other than through a point the run
resolves (a coupling's mesh, a law between two joints, a runner on a
sleeve, a twisted segment's torque about its axis, a joint's friction
against a body that is not its parent) is in a reaction only along the
joint's free direction: such a run lists each one in
`meta.reaction_omits` (`coupling:<name>`, `law:<name>`,
`runner:<cord:k:body:guide>`, `twist:<cord>`, `friction:<body>|<other>`),
written before `meta.reactions` and only when the run has one, so a
reaction across a joint is never short of a force without the file saying
which.

Along the free direction the reaction is the joint's drive and
friction exactly for a joint in a chain: both come from the same
momentum difference. For a hinge on the world, its row's mass about the
axis is constant, while the reaction differences the body's full
momentum. So the moment along its axis matches the drive only to first
order in the step, off by about m r^2 |w0| h w1^2 / 2, where r is the
centre's distance from the axis. The force across the axis, which is
what the pin carries, is not affected.

A joint whose `mu` reads its reaction (one in a chain, or a hinge with
a pin radius) takes its normal force from these arrays, a step late:
- a hinge reads the force across its axis at its `pin_radius`, and the
  force along its axis at its thrust bearing's `radius`;
- a slide reads the force across its axis.

See `docs/model.md`, "Friction at a joint".

A run whose scene has a force law (a `tendons.forces[]` entry: a
magnet, a damper or a bumper) adds two arrays after every one above. A
run without one writes neither (nor `meta.forces`).

| Array | Shape | What it is |
|---|---|---|
| `force_law_force` | F x force laws | each force law's force along the line between its two points (N), with the springs' sign: positive pulls the two points together. A magnet's is its pull at the gap, never negative; a damper's is c times the rate its length changes over the step, positive while it lengthens; a bumper's is 0 while it is open (its length at or past its free length) and its push, negative, while it is closed: k (L - L0) + c dL/dt, held at 0 where that would pull (a bumper never pulls). At frame 0 no rate: a damper's is 0 and a bumper's is its preload's push |
| `force_law_length` | F x force laws | each force law's length, the distance between its two points (m): a magnet's gap |

`meta.forces` names the force laws' columns, in the scene's order, each
an object of its `name` and its `kind` (`magnet`, `damper` or `bumper`):
`[{"name": "pad", "kind": "bumper"}]`.

`meta` also holds `step` (s), `tendon` (the file's version, 1) and
`scene`, then, in a run with a spring, `springs`, in a run with a
twisted segment, `twists`, in a run with a runner, `runners`, in a run
with a coupling, `couplings`, in a run with a pin, `pins`, in a run
with a slot, `slots`, in a run with a screw, `screws`, in a run with
a joint spring, `joint_springs`, in a run with a contact,
`contacts`, in a run with a law, `laws`, and in a run with a chain or
a pin, `reaction_omits` (where it has an element listed there) and
`reactions`, and in a run with a force law, `forces`.

The viewer shows the quantities some of these arrays hold, over the
run: a cord's tension, a moving body's coordinate and speed, a drive, a
stop's force, and a spring's force and length, each one a choice of its
plot and a column of its CSV export. It does not plot a twisted
segment's angle and length yet (listed so in `ui/src/plotted.ts`). It reads them from the run's
frames (a cord's tension and a body's pose, as float32) and from
`/api/turns` (a drive, a stop's force and a spring's force and length,
this file's own numbers), not from `tendon.npz` itself. The arrays it
does not plot (the time, which is its axis, and the others) are each
listed with the reason in the viewer's source (`ui/src/plotted.ts`),
and a test fails on an array in neither list. A runner's three arrays
(1.10.0) and a coupling's three (1.12.0) are plotted too, each per
element and exported, from `/api/turns` (`runners=1`, `couplings=1`):
they are in tables of their own beside that list (`RUNNER_PLOTTED` and
`COUPLING_PLOTTED` in `ui/src/plotted.ts`), which the viewer's tests
hold to the output crate's own lists of them.

**Reading the balance.** The step is implicit (backward Euler), and an
implicit step damps: a bounce or a swing loses a share of its energy
every step, more the larger the step is against the motion's period.
That loss is in none of the dissipated columns, so it shows as
`balance`. Read it against `in` (or `start`, for a run that starts
moving): a balance that is a sizeable share of them means the step took
that much out of the motion. To check, halve `tendons.settings.step` and
run again: if the balance halves with it, the loss is the integrator's,
and the smaller step is nearer the motion without it. For example, a
0.5 kg weight dropped 20 mm onto a cord (EA 2000 N, no damping) at the
default 1e-4 s step ends with `in 0.0877 J ... balance 0.0137 J`, 16 % of
what went in, its bounces' peaks falling 46.3, 45.6, 42.8 N; at 1e-5 s
the balance is 0.00145 J. Energy a stop takes when it catches a moving
body is in no column either: a weight dropped onto a stop shows all it
fell as balance. So does a corner of a given motion (an `angle` table's
row, a `velocity` drive's start): each takes 1/2 dv^T M dv of the jump
whatever the step (`model.md`, "The energy balance", which also says how
Involve's tests hold the balance at every frame). Involve does not warn
of a large balance (a stop that
engages makes one in a run with nothing wrong); summary.md prints it for
you to read.

## events.csv

What the monitors saw, one row an event, in time order: a CSV file with
the header `time,kind,where,value` (rows ended by `\r\n`, a field quoted
when it holds a comma or a quote).

- `time`: s, six decimals;
- `kind`: the monitor - `route_through_body` (a span of cord through a
  part's mesh), `route_unwrap` (a cord come off a wrap), `route_fold` (a
  cord folded back at a via), `route_run_out` (a segment run out, its
  span to zero length: a tail end drawn up to its via or into its post,
  or an end gone past its node close beside it; the run stops there,
  exit 1, and the event is its last), `route_slip` (a belt slipping on a
  pulley: a closed cord's node whose last step slid, its tension ratio
  at the capstan bound; once a spell, judged at the output frames, never
  on an open cord, nor at a `teeth` wrap or a frictionless one; on the
  belt and the pulley's body, its values `node`, `ratio` (the larger
  side's tension over the smaller's), `bound` (e^(mu theta) there) and
  `slide` (the node's `slide` column, m)), `cable_overload` (tension past
  `break_load / safety_factor`), `joint_past_stop` (a joint past its stop's faces),
  `contact_close` and `contact_open` (a contact's normal force rising above
  the solver's zero, `newton_tol` over its open row's scale until 1.26.0,
  since 1.27.0 the force the step's rate resolution puts through the
  touch, `gap_hold / gam + newton_tol` (`model.md`, "The events"), and falling
  back to it: once a spell each, judged at the output
  frames, on the contact's `body_a`, its values `contact` (its `name`) and
  `gap` (m), and on a close `normal` and `friction` (N, the friction
  vector's size, the frame's: a contact that closed in the step ending at
  that frame reads that step's share of the impact, any part of `m v / h`
  with the rest in the next step, not the load it then rests under; at an
  `output_rate` coarser than a frame a step, the close's frame reads only
  the step ending at it, the closing step's share, the stopping step's
  force or the seated load, `docs/model.md`'s "The events"); frame 0's force is 0, so a contact loaded from the start
  closes at the first frame after it), `contact_past` (a contact's gap below
  minus `solver.stop_past`, as `joint_past_stop`; on `body_a`, its values
  `contact` and `gap`),
  `law_open` and `law_close` (a law's follower lifting off its table, its
  gap risen above `solver.gap_hold` with the law's force gone or the gap
  past the step's reach on the row (`law_opens`), and landing back on it: a cam's
  follower thrown and caught, a pawl riding off a tooth and clicking onto
  the next; once a spell each, found at the step, not at a frame, so a
  click is counted the same at any `output_rate`, and written even when the
  run fails or stops before the next frame; on the law's `body_b`, its
  values `law` (its `name`) and `q_a` (`body_a`'s coordinate there, rad or
  m), and on a close `tooth`: for a law with a `period`, how many whole
  periods `q_a` is past the table's first row, the tooth it landed on,
  `None` for a table without one), `law_past` (a law's gap below minus
  `solver.stop_past`, in `body_b`'s unit, as `joint_past_stop`; on
  `body_b`, its values `law` and `gap`),
  `magnet_release` (a magnet's pull falling under half its `F0`, its pull
  at no gap, a table's first force: once a spell, armed only from at or
  above half, so a magnet laid where its pull is already under half never
  fires; judged at the output frames; on the magnet's `body_a`, its values
  `force_law` (its `name`), `pull` (N), `gap` (m) and `threshold` (N, half
  of `F0`)), `bumper_strike` (a bumper closing, its length falling under
  its free length from at or past it: once a closing, a bumper laid
  pressed none until it has opened; judged at the output frames; on the
  bumper's `body_a`, its values `force_law`, `speed` (m/s, the rate its
  length closed at the last frame it was open, before its push acts),
  `length` (m, at the frame it is found closed) and `rest_length` (m, its
  free length)),
  `motor_stall` (a motor turning slower than its stall threshold for its
  `stall_window`), `motor_current` (a motor's current over its
  `current.limit`; `model.md`, "Drives" and "The events") and
  `spring_travel` (a spring's length beyond its `min_length` or
  `max_length`, or a joint spring's deflection from its rest beyond its
  `max_deflection`; `model.md`, "Springs") and `twist_slack` (a twisted
  segment gone slack: its helix shorter than its rest length, the fabric
  or the string bunching; one event a spell, at the first output frame
  it is slack, on the cord and its first node's body, its values
  `segment`, `length` and `rest` (m) and `slack`, rest less length (m);
  a sleeve's each segment its own, named by `segment`, its index in the
  route; `cable_overload` judges a twisted segment's tension as any
  segment's) and `runner_end` (a runner come to its track's end, `z0` or
  `z1` of its guide, where the end carries the rest of the pull along the
  axis; one event a spell, on the cord and the guide's body, its values
  `node`, `runner` (`meta.runners`'s name), `end` (`z0` or `z1`), `z` (m),
  `friction` and `normal` (N)) and `coupling_band` (a coupling's teeth
  come to the far edge of its backlash, the one opposite the edge they last
  stood at: one event a crossing of the dead band, a reversal taking the
  slack up the other way; the first edge reached from the scene's pose,
  where the band is centred, is none, and a coupling with no backlash has
  none; on `body_b`, its values `coupling` (its `name`), `edge` (`upper`,
  d = backlash / 2, or `lower`), `d` and `force` (`coupling_d`'s and
  `coupling_force`'s at that frame)) and `loop_singular` (a closed loop,
  the pins and slots joined by a joint they move, at a singular pose: its
  rows' least singular value over the joints no drive gives, each hinge's
  column over the loop's span L, under sqrt(eps_p / L), eps_p the largest
  gap a pin is drawn closed within (`scene_bounds.PIN_GAP.high` in
  `involve limits`), or the step's solve singular; a toggle at its dead
  point, a parallelogram passing its flat pose; one event a spell, found
  at the step it begins, written even when the run fails or stops before
  the next output frame (a toggle driven past its dead point), on the
  first pin's `body_a`, its values `pins` (the loop's pins' and slots'
  names, `|`-joined), `sigma`, `bound` and `least_norm` (`True` when the
  step's solve was singular)), `friction_regularized` (since 1.24.0:
  the run's first step solved by the regularized fallback, every
  friction row on the smooth law where the rigid step and the rescue
  could not settle it; one event a run, at that step's end, written even
  when the run stops after it; on the body the row it softened moves,
  its values `row` (that row's kind: `friction`, a joint's,
  `contact_friction`, `law_friction` or `coupling_loss`), the value naming
  its element as that element's own events do (`contact`, `law` or
  `coupling`; none for a joint's friction, its body the `where`),
  `v_t` (m/s, the transition velocity at a row's farthest point) and,
  since 1.27.0, the rigid attempt's worst row at that step, the row the
  step could not settle (often not a friction row): `rigid_row` its kind
  and `rigid_element` its element, each its words joined by `_` with the
  quotes dropped (`rigid_row=coupling_loss rigid_element=coupling_worm`),
  both left out where that attempt named no row; the row it softened is
  the friction row that crept the most in that step, else the one held
  farthest below its bound; summary.md counts the steps and says each
  softened row and the run's largest creep; `model.md`, "Regularized
  friction") and
  `push_lagged` (since 1.27.0: the run's first step solved with a
  screw's thread reading its contact's push of the step before, at the
  halving's floor where the step had no other answer; one event a run,
  at that step's end; on the screw, its values `contact` (the contact
  pushing it: of the contacts on a screw with a normal force at the step
  before, the push the step read, the largest; where none had one, the
  largest in the step solved; an open contact is never named, and where
  no contact pushed a screw the event has no body and no `contact`),
  `h` (s, the floor's step) and `how` (`rigid` or `regularized`);
  summary.md counts the steps; `model.md`, the screw's thread); in a
  refusal, the start checks' `path_invalid` (a particle cable, `cables[]`,
  laid through a part; a tendon cord through a part is a
  `route_through_body` event of the run instead)
  and `guide_off_mesh` (a guide face not on its part's mesh); in a
  refusal by the design check (`--design`), the finding's class
  (`cord_clearance`, `bend_radius`, `wrap_angle`, `via_angle`, `capstan`,
  `drum_capacity`, `stop`, `spring`, `twist`, `coupling`, `pin`,
  `singular`, `screw`, `law`, `pin_load`, `belt`, `free_body`, `plausible`, `units`), its `value` holding `level`,
  `region`, `reason` and `adjustment`;
- `where`: the cord and the body, `cable/body` (or one of them);
- `value`: the details as `key=value` pairs (`segment=0 tension=8.50428
  limit=5`). A `route_through_body` event's `depth` (and summary.md's
  `deepest`) is `inf` when the span goes deeper into the part than the
  check measures: it finds a sampled point's depth from the nearest face
  within 4 cord radii, and a point with no face that near is more than 4
  cord radii inside (the viewer reads it as "over 4 cord radii (deep
  inside the part)").

```
time,kind,where,value
0.000000,joint_past_stop,B,stop=A.land|B.collar gap=-0.001
0.010000,cable_overload,strong,segment=0 tension=8.50428 limit=5
```

A `route_run_out` row's values are `segment`, `node` (where it ran
out), `span` (the straight span's length, m), `length` and `rest` (the
segment's, m) and `step_failed` (`True` when the step after it did not
converge; `False` when the span came out reversed, of zero length, or
turned round short beside its node), the one that ran out the one near
zero; the frames of `tendon.npz` and `trajectory.npz` end at the
last output frame before it (`model.md`, "Nodes"):

```
time,kind,where,value
0.457900,route_run_out,slips/Smooth,segment=1 node=1 span=2.05808e-05 length=0.0260635 rest=0.0260307 step_failed=False
```

A `friction_regularized` row: the `soft_cup` ladder case (GitHub #21's
cup: a free disc seated on a hinged cup's wall and floor, both with
friction; its turn's start throws the disc off the faces and it lands
back on each), where the friction holding the disc's turn on the wall,
which the rigid step cannot settle, is taken by the regularized step:

```
time,kind,where,value
0.057682,friction_regularized,Disc,row=contact_friction contact=cup_wall v_t=1e-05 rigid_row=contact_friction rigid_element=contact_cup_floor
```

A `route_slip` row: two pulleys of 10 and 25 mm radius 80 mm apart under
a belt at 10 N (mu 0.3), the small one's motor ramped past the belt's
grip, 2 T0 r (e - 1) / (e + 1) at the small pulley's wrap (the
`belt_slip` ladder case's `slip` belt): the belt slips on the small
pulley, the one with the smaller mu theta, its ratio at the bound:

```
time,kind,where,value
0.296000,route_slip,slip/SmallSlip,node=0 ratio=2.29173 bound=2.29173 slide=1.17157e-08
```

A `twist_slack` row: a sleeve laid 5 turns at a 10 mm radius, untwisted
30 rad by its ring while its tip is drawn out 0.35 m, slack mid-stroke:

```
time,kind,where,value
0.170000,twist_slack,sleeve/Ring,segment=0 length=0.298985 rest=0.300107 slack=0.00112167
```

A `runner_end` row: a sleeve of four twisted segments over three runners
on a 10 mm core (the `sleeve_friction` ladder case), its tip drawn out
2 mm, on a guide whose track ends 0.1 mm past the tip-side runner's laid
place, so that runner slides there and stops, its friction at its bound
(mu 0.3 times its normal force) and the end carrying the rest:

```
time,kind,where,value
0.070000,runner_end,sleeve/Core,node=3 runner=sleeve:3:Core:sleeve end=z1 z=0.3001 friction=-1.38034 normal=4.60112
```

A `coupling_band` row: a driven hinge on an angle table, forward 1 rad
and back 0.6, through a mesh of ratio 0.5 and backlash 0.05 rad into a
hinge with a drag (the `coupling_backlash` ladder case); on the way back
the teeth part, the driven coasts, and the driver takes up the slack until
the other flanks meet:

```
time,kind,where,value
1.199000,coupling_band,Driven,coupling=mesh edge=upper d=0.025 force=-0.006
```

The contacts' rows: the ladder's pin in its slot (`contact_pin_slot`: a
driver's pin in a follower's bore with 0.5 mm of clearance, the driver
turned forward and back on an angle table, the follower held by a drag)
bears on the forward wall from the first step, lets go at the reversal,
crosses the dead travel and bears on the other wall:

```
time,kind,where,value
0.001000,contact_close,Driver,contact=pin_in_slot gap=2.1684e-19 normal=0.2 friction=0
0.501000,contact_open,Driver,contact=pin_in_slot gap=1.08e-05
0.600000,contact_close,Driver,contact=pin_in_slot gap=-4.33681e-19 normal=0.6 friction=0
```

and a collar's point set 1.5 um into its land at the scene's pose
(`tests/design/contact/past`, which the design check refuses) is past at
the start, and the contact pushes it out:

```
time,kind,where,value
0.000000,contact_past,B,contact=collar_on_land gap=-1.5e-06
```

The laws' rows: the ladder's `cam_liftoff` turns two cams on one
table, a harmonic rise and its return, each with a spring-returned
follower, one just under the speed at which the return can no longer
hold the follower on the rise's top and one just over it; the fast
follower is thrown just before the top and lands on the return, and the
slow one rides its cam throughout:

```
time,kind,where,value
0.023500,law_open,Fast,law=fast q_a=1.41976
0.034000,law_close,Fast,law=fast q_a=2.05412 tooth=None
```

A ratchet's clicks are `law_close` rows after `law_open` rows, each on
the next `tooth` (the ladder's `ratchet_clicks`: one click a tooth the
wheel turns past the pawl, its `tooth` one more than the last click's),
where the pawl is thrown clear of the face at each crest. A light pawl
that rides the holding face down instead, seated on it from the crest
to the root, never leaves its table, so that click writes no
`law_open` and no `law_close` (a spell is the follower off its table,
`docs/model.md`, "The events"): the law's events then count the clicks
the pawl was thrown at, not the teeth, and a click with no spell has no
close and no `tooth`. Count such a pawl's clicks from its coordinate in
`tendon.npz` (its drop at each root) or from the wheel's turn over the
teeth's `period` (since 1.27.0 the page says so, GitHub #44).

A `loop_singular` row: the `parallelogram` ladder case (crank and rocker
of one length, coupler and ground of another) with its crank turned at a
steady rate through its flat pose at a quarter turn, where its branch and
the crossed one meet; the spell is shorter than an output interval, and
the event is found at its step all the same:

```
time,kind,where,value
0.781000,loop_singular,Coupler,pins=coupler_rocker sigma=0.00303319 bound=0.00304709 least_norm=False
```

The force laws' rows: the ladder's `magnet_latch` (a door held shut by a
magnet of F0 12.5 N and g0 4 mm at a 1 mm gap, its pull 8 N there,
pulled open by a load rising at 4 N/s) lets go at 2 s, and its pull falls
under half of F0 as its gap passes g0 (sqrt(2) - 1) = 1.66 mm; and
`bumper_settle` (a 0.1 kg part dropped 1 mm onto a bumper) strikes at
sqrt(2 d / g) = 14.3 ms, its `speed` the fall's at the last frame before,
g t = 9.81 x 0.014 m/s (the step's free fall is exact there), under the
0.140 m/s it reaches at contact:

```
time,kind,where,value
2.030000,magnet_release,Door,force_law=catch pull=6.12094 gap=0.00171618 threshold=6.25
```

```
time,kind,where,value
0.015000,bumper_strike,Part,force_law=pad speed=0.13734 length=0.00987916 rest_length=0.01
```

## summary.md

The run in words: a title naming the scene file, then notes - the scene's
path, the route checks made, the steps (and how many were halved), the
Newton iterations and frames, the steps accepted with the residual at
float64's resolution (only when there were any: at the smallest step
the halving allows, at any step where a taut cord's `damping` is at
least the step, or in a step the rescue solved, every row within 4 times one double's reach of
every quantity it depends on, the unknowns and the body positions; this
says the residual is as small as float64 resolves it there, not that no
double is nearer the root), the steps the solver's rescue solved and how
many of those its third pass did (only when there were any: a step that
failed at the smallest step the halving allows, where the run would
otherwise have stopped, or at half the step or below for 2^(halvings-1)
clock steps after a rescue solved one, and that the rescue then solved:
`N steps solved by the rescue (M of them by its third pass)`, and the
run's line on stdout adds `, N rescued`; each is a
`solver.rescue` event under `INVOLVE_TELEMETRY`), the steps the
regularized fallback solved (only when there were any, since 1.24.0: a
step the rigid solve and the rescue both failed, solved again with every
friction row on the smooth law; `model.md`, "Regularized friction") in
these lines: `N steps solved with friction regularized at v_t = V m/s (at a
row's farthest point: 1e-06 m over the run's T s, each row's v_t that over
its lever); the first at t = T1 s, where the rigid step's worst row was the
K row of E` (since 1.27.0 the first step's end and the row the rigid step
could not settle there, often not a friction row; the clause after `T1 s`
left out where that attempt named none), `largest creep under the
regularized friction: C m at the farthest point of the K row of E (bounded
by 1e-06 m while a row's load is within 1/sqrt(2) of its bound)` (or `none`
where no row was held below its bound), since 1.27.0 where that creep
passes the bound `largest creep past its bound: C m is X times 1e-06 m, the
load of the K row of E at up to S of its bound while it crept (the creep
grows as s / sqrt(1 - s^2), s the load's share, past the bound for s over
1/sqrt(2))` (S the largest `|f| / B` of a step in which the row crept, to
six digits, or `1 - x` where those round to one), and
since 1.27.0 one line per row the fallback softened (a row that carried a
bound in a regularized step), in the order first met, `regularized the K
row of E: N steps, slip at its bound P m, creep below it C m` (N its
regularized steps, P its travel at its farthest point while at its bound to
`newton_tol`, sliding as Coulomb's would, C its travel while below it: a
self-locking worm's loss row the fallback took to its bound at each catch
shows as slip, where until 1.26.0 it was in no line); the run's line on
stdout adding `, N regularized`, and its first
such step a `friction_regularized` event, the solves again of a step
whose coplanar contacts the step took as one patch (only when there were
any, since 1.24.0; `model.md`, "Coplanar contacts, one patch": `N solves
again of a step with coplanar contacts on one patch: R with a member past
its face's border held open, S with each contact on its own rows`, a step
solved again both ways counting in both, the run's line on stdout adding
`, N patch re-solves`; each is a `solver.patch` event under
`INVOLVE_TELEMETRY`), the loaded points let go at a face's border (only
when there were any, since 1.24.0; `model.md`, "The gap and its normal":
`N loaded points let go at their face's border: C at the crossing
located, R over a whole step at the halving's floor`, the step that
carried one past the border split at the crossing and counted in the
split line, `N steps split at the instant a loaded point reached its
face's border (each counted once above)`, with each kind's count where
two kinds split a run, the run's line on stdout adding `, N let go at a
border`; each is a `solver.border` event under `INVOLVE_TELEMETRY`), the
steps solved on a screw's thread reading its contact's push of the step
before (only when there were any, since 1.27.0; `model.md`, "Friction at
a joint", the screw's thread: a lowering past the thread's Painleve bound
at a fine step, where the halving's floor had no other answer: `N steps
at the halving's floor solved on a thread's push of the step before (the
load's mass out of the thread's normal): the first at t = T s, h = H s,
screw S pushed by contact C, rigid` (or `regularized`; the screw and
the contact the event's, `no contact pushing a screw at that step or
the one before` where it names none), the run's line
on stdout adding `, N on a thread's push of the step before`, the first
such step a `push_lagged` event; each is a `solver.push_lagged` event
under `INVOLVE_TELEMETRY`), the
steps halved or
split in a run with a lossy coupling (only when there were any: `N steps
halved or split with a lossy coupling: its coupling_loss booked at the
step's end force over the whole step`), the wall time, the
energy balance, for a scene with no cord (since 2.0.0) the line `no cords
(the scene has none; tendon.npz's cord tables are empty)`, the
deepest a route went through a part (`inf mm`: more than 4 cord radii
inside it, past what the check measures; see `events.csv`) - then the
events grouped by monitor.
A run that did not finish says why in a `stopped:` line (`stopped:
interrupted at t = ...`, `--max-steps 523 reached`); a run the step
stopped has an `ABORTED at t = T s:` note with the error's words, for a
step that does not converge (since 1.23.1) `t = T s: the step does not
converge at h = H s: its worst row is the K row of E, residual R, not at
float64's floor (Q times it)`, the row's kind, its element by the
scene's names, its residual and its ratio to float64's floor (model.md,
"The step"), or, for a row whose residual is its whole load (since
1.27.0), `residual R, its whole load: an active-set cycle (the row's
force set and released in turn), which a larger newton_tol or a smaller
step (tendons.settings) may settle`, or, for a self-locking coupling's
loss row stalled at its friction's corner (since 1.27.0), `residual R, at its
friction's corner (its stick and its slip leave the same residual, body
"A" turning): a self-locking mesh driven past its hold, which neither
newton_tol nor a smaller step settles (docs/model.md, "A self-locking
mesh driven past its hold")`; a refused start says
`refused to start` and lists what refused it. With the design check
enforced (`--design`), its WARN findings are notes here.

## .iscene and .isim

Both are zip archives - any unzip tool opens them, and `involve unpack`
writes their members out byte for byte - holding, in this order:

| Member | In | What |
|---|---|---|
| `involve.json` | both | the manifest: `{"format": "iscene" or "isim", "version": 1, "name", "involve", "refused" (an .isim of a refusal)}` |
| `scene.json` | both | the scene, each body's `mesh` naming its member (`meshes/A.stl`) |
| `meshes/<file>` | both | every mesh the scene names, as the STL's bytes |
| `trajectory.npz`, `tendon.npz`, `events.csv`, `summary.md` | `.isim` of a run | the four files above, as written |
| `events.csv`, `summary.md` | `.isim` of a refusal | the refusal |

`version` is the layout's (1); a file with a newer one is refused, naming
both versions. `name` is the scene's (shown in the viewer), `involve` the
version of the program that wrote the file. A packed file depends on its
members' bytes and, for a member already deflated, its level bits:
packing the same scene twice gives the same bytes. Since 1.26.0 the `.isim` a run of an `.iscene` packs copies each of the
scene's members (its `scene.json` and meshes) as it is deflated there,
when the member's local header is the one Involve's own writer gives
(its level bits and flags among them); any other member is inflated
and deflated again. A member another writer deflated at another level
without setting the level bits is copied as that writer deflated it:
its content is the same, its compressed bytes are that writer's. The
outputs of a run from an `.iscene` are those of a run from its unpacked
folder, byte for byte, except where the scene's file is named (the
summary's title and `scene:` line, the trajectory's `meta.scene`).
