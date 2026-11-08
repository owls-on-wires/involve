"""The scene: everything a run needs, nothing a run could derive.

Format version 2 (rung G.1; version 1 files load unchanged - every field
version 2 adds is optional and off by default), JSON, SI units (metres,
kilograms, seconds, newtons, radians).  Meshes are STL files in the body's own frame, in metres, named
relative to the scene file.  See INVOLVE-GOAL.md "The scene".

    {
      "involve_scene": 2,
      "friction": [["steel", "spectra", 0.10], ...],      # per material pair
      "bodies": [{"name", "mesh", "kind", "material", "position", "quaternion",
                  "mass", "com", "inertia" | "density", "axis", "samples",
                  "grooves", "tilt"}],
      "cables": [{"name", "points", "diameter", "EA", "density", "material",
                  "features": [{"type": "fixed"|"pin"|"knot"|"mass"|"cut", "s", ...}], "pretension",
                  "break_load", "safety_factor", "slack"}],
      "drives": [{"body", "type": "angle"|"motor"|"velocity", ...}],
      "scenario": {"gravity", "duration", "output_rate", "loads", "expect", "taut", "stops"},
      "solver": {"spacing", "substep", "iterations", "adaptive", "mode", ...},
      "mesh_deflection", "min_wall", "design_check", "acknowledged",
      "tendons": {"cables", "joints", "settings"}             # version 3 only (rung T.1)
    }

Format version 3 (rung T.1, 2026-11-08): the optional top-level `tendons`
section, the tendon mode's (involve/tendon.py, INVOLVE-GOAL.md "Tendon
mode").  A scene carrying it is written as version 3 and runs in
solver.mode "tendon"; a scene without it is written as version 2, bit for
bit as before, and versions 1 and 2 load unchanged.

    "tendons": {
      "cables": [{"name", "EA", "diameter", "material", "damping" (s),
                  "pretension" (N, or one a segment) | "slack" (m),
                  "break_load", "safety_factor",
                  "nodes": [{"type": "end", "body", "point"},
                            {"type": "via", "body", "point", "normal"?, "turns"?, "material"?},
                            {"type": "wrap", "body", "point", "axis", "radius", "turns"?, "material"?},
                            {"type": "drum", "body", "point", "axis", "ref", "radius", "pitch",
                             "anchor", "z", "wound"}]}],
      "joints": [{"body", "parent"?, "friction"?, "mu"?, "noback"?}],
      "settings": {"step", "newton_tol", "newton_max", "route_check"}
    }

Every point, axis and ref in the body's own frame (its mesh's); a
route is geometry - nodes on bodies - and nothing in it says how far
anything moves.  The particle cables (`cables`) are not read in tendon
mode; the bodies, drives, friction table and Scenario (gravity, loads,
stops, output rate, duration) are read by both.

`solver.adaptive` (rung P.7, default None: every substep is `substep`):
{"omega_dt": target} chooses the substep afresh at the start of every
output interval (1 / scenario.output_rate), from the state alone: the
explicit coupling's guard measures each moving body's omega on the cords
it holds (and on those within the contact margin of it, which the coming
substep can make contacts of), and the interval runs N equal substeps,
N = ceil(interval x max omega / target), none longer than `substep` (the
ceiling).  The target must be under the guard's COUPLING_LIMIT (1.4).  A
run is whole intervals, a frame at each one's end.

`solver.lay_settle` (rung 4.4a, default 0: none): before t = 0 the
cords laid at a tension are run that many substeps at solver.substep with
every body held, their rest lengths re-set after each from their lengths
as the solver measures them at the laid tension (Solver._settle_lay) - a
lay made in the lay's model brought to rest in the solver's.

`Body.wrap` (rung 4.4a, default true): with solver.wrap on, the body's
sharp edges are wrap features; false leaves cords on it to their particle
contacts (chords), as with wrap off - for a body whose edges a cord only
crosses at a few degrees (the exporter's drum: mk2's scene.py says why
and guards the chord's error, drum_chord_error).

Body kinds: `fixed` (never moves), `free` (6 degrees of freedom), `slide`
(translates along `axis`, no rotation), `hinge` (rotates about `axis`
through its position), `driven` (a hinge whose angle a drive prescribes).

A slide's `play` (rung 3.1, default 0): the joint's lateral play.  At 0 the
joint is rigid - the body moves only along its axis, and the joint takes
every load across it.  With play > 0 the joint holds only the rotation and
keeps the com within `play` of its line (through `joint_point`, world
frame, default the initial com, along `axis`): inside that the body
translates freely, so a tube on a slide joint in a bore rests on the bore
and body-body contact carries the load across the axis - and the friction
along it is that contact's mu N.  A scene sets the play larger than the
clearance it means the contact to take up, so the limit is never reached
(the solver reports each substep's limit move, state "joint_clamp").

Cable features sit at arc length `s` from the cable's first point:
`fixed` pins the nearest particle to the world, optionally moved by a
`motion` table [[t, dx, dy, dz], ...] (displacement from its start,
piecewise linear, clamped at the ends: a prescribed-displacement cable
end, for calibration pulls); `pin` to a body (the only
non-emergent attachment: every pin reports the tension ratio across it);
`cut` (rung P.4, below) removes a segment's stiffness from a time;
`knot` makes the particle a bead of `diameter`, optionally with the `hole`
(body, point, normal) it must stay outside of, for the knot_through
monitor; `mass` adds a point mass.  Feature positions `s` are arc lengths
along the polyline as laid.

`pretension` (rung 2.4): the tension the cable is laid at, as a cord is
threaded taut.  Each segment's rest length is its laid length / (1 +
pretension / EA) (the solver sets it from the particles once they are
placed on the surfaces they are laid on, solver.k_lay_contacts), so the
cord carries that tension along its route at t = 0, and its particles laid
touching a body start as stuck contacts on it.  Laid at rest length (0, the
default) a cord carries nothing, and a cord of microgram particles carrying
nothing has no shape of its own: wound on a drum it presses on nothing and
has no friction anywhere, and a load hung on it falls until the cord snaps
taut.  Laid at the tension its load will hold, along a route a taut cord
would take (a straight run, a wrap, a taut path over an edge), it starts
in equilibrium.  A pretensioned route that is NOT such a path is not: on
rung 2.4 a hand-laid climb out of a groove straightened by 4 um in the
first substep, which took 90 % of the tension out of the run to the load,
and the cord blew up within 5 ms.

`Body.sample_margin` (rung 3.3, default None: every sample is kept): which
of a sampled body's surfaces carry contact samples is decided by PROXIMITY
in the initial scene - a sample is kept only if, at the scene's initial
poses, it lies within `sample_margin` of another body's mesh (outside it by
less than that, or inside).  So a tube with two collars in a bore is
sampled on its collars and nowhere else, without the scene naming them
(GOAL, "Body-body contact"); a surface further than the margin at t = 0
that a motion later brings into contact is not sampled (known
limitations), so the margin is set from the motion the scene allows.

`Scenario.expect` (the body_jam monitor, rung 3.6): each {body, axis,
travel, tol, drive, window, follow} declares the motion a stroke should
make - `body` travels `travel` metres along `axis` (world) while `drive`
({"cable": name} for a cable's moved fixed end, {"body": name} for a
drive on that body) runs its stroke.  It is the yardstick a run is held
to, not an input to the physics: nothing in the solver reads it.  The
monitor (monitors.py) judges, over trailing windows of `window` seconds,
whether the drive is at its limit - advancing (a prescribed drive) or
stalled (a motor) - while the body is not following; `tol` is the
smallest motion judged, `follow` the share of the expected motion under
which a body is not following (default 0.5).

`Body.grooves` (the cable_off_groove monitor, rung 2.4): each {radius,
pitch, z0, z1, hand, phase, axis_origin, axis} in the body's scene frame:
the resting cord centre runs at `radius` from the axis, along z = z0 +
hand x pitch x psi / 2 pi at angle phase + psi about it, psi from 0 until
z reaches z1.  Only the monitor reads them; contact is the mesh's.
A drum with several zones (involve.meshing.grooved_revolve, rung P.2)
gives one entry per zone, each with its own radius, pitch, hand and phase.

Rung P.3's fields (format version 1, additive: each defaults to off, and
no solver kernel reads any of them - they are declarations the monitors
judge a run against, monitors.py):

- pin feature `capacity`: the e^(mu theta) of the wrap the pin stands in
  for; `pin_ratio` fires when the tension ratio across the pin and the
  cable's contact with the pinned body around it exceeds it.  Every pin's
  tension is reported (Monitors.report), declared or not.
- `Cable.break_load` (N) and `Cable.safety_factor` (default 1):
  `cable_overload` fires when a segment's tension exceeds break_load /
  safety_factor.  None (the default): not judged.
- `Scenario.taut`: [{cable, s0, s1, after, window}] - the run of `cable`
  from arc position s0 to s1 should carry tension from `after` (default
  0) on; `cable_slack` fires when every segment of it is under
  solver.slack_tension for `window` seconds while its ends are not
  coming together.
- `Scenario.expect` entries gain `end_tol` (m), and optionally `end` (s)
  and `end_window` (s): `stroke_short` / `stroke_over` judge the body's
  progress along `axis` against `travel` +- end_tol once, end_window
  after the stroke's end - `end`, else the drive's (a prescribed table's
  last change, a motor's duty back to 0, else the scenario's end).  An
  entry is judged by body_jam only if it carries `tol` (with `drive` and
  `window`), so a stroke can be declared without a jam test.
- `Body.tilt`: {limit (rad), relative_to (a body; default the world),
  axis (the body's own frame, default z)} - `body_tilt` fires when the
  axis is more than `limit` from where it was at t = 0, carried with the
  reference.
- the existing `solver.penetration_target` is what `penetration` judges.

Rung P.4's fields (format version 1, additive, each off by default):

- `Cable.slack` (m, >= 0): the cable is laid SLACK - its rest length is
  its laid length plus `slack`, each segment's rest length its laid arc
  length times (1 + slack / laid length), and its masses those of the
  longer cord.  A cord laid straight between two points and longer than
  the distance between them, so it carries nothing until its ends have
  separated by `slack`.  Not with `pretension` (a cable is laid either at
  a tension or slack; the scene is refused if both are set).  (Before
  P.4 the only way to say it was a negative pretension.)
- cable feature `cut` {s, t}: from time `t` (the first substep starting at
  or after it) the segment at arc position `s` - the one between the
  particles either side of s as resampled - has zero axial stiffness:
  it carries no tension, and the two pieces are joined by nothing.
  Nothing else changes: the particles, their masses and every other
  segment are as they were (a failure case: a chain cut mid-stroke,
  rung 4.9).
- no field, a behaviour: the solver checks the routes before it starts
  (check.path_invalid) and refuses an invalid scene (PathInvalid).

Rung P.5's fields (format version 1, additive; a `motor` drive's, each
off by default):

- `torque_limit` (N m): the motor's torque is clamped to |tau| <=
  torque_limit - a driver's current chopping (mk2's DRV8874 limit, which
  sets the stall that clamps its lock).  The solver applies it to the
  motor's torque (stall x duty - (stall / noload) x omega) before the
  cords' torque is added.  None: no limit.
- `current` {i0, i_stall, limit} (A): the motor's current line, i = i0 +
  (i_stall - i0) |tau| / stall (i0 only while the duty is not 0), the
  solver's state "motor_current" from the applied torque "motor_torque";
  `limit` is what `motor_current` judges (fires when the current goes
  above it).
- `stall_window` (s) and `stall_fraction` (default 0.05): `motor_stall`
  fires once the hinge's speed has stayed under stall_fraction x
  noload_speed x |duty| (duty not 0) for stall_window - the firmware's
  own stall (mk2: no encoder progress for stall_ms).

Rung P.6's fields (format version 1, additive):

- `Cable.pretension` may be a table [[s, T], ...] instead of a number:
  from arc position s on (to the next entry) the cable is laid at T.  A
  cord with a mid-cord pin standing in for a capstan wrap (mk2's drive
  cord, anchored round A's top and running on as chain A-C) carries a
  different tension either side of it at rest, and a pretension is the
  equilibrium only if each run is laid at its own.  The solver reads it
  per segment (segment_pretension: each segment the entry at its
  midpoint); a number is the table [[0, T]], bit for bit.
- `Cable.particles` (default false): the points ARE the particles, laid
  by the exporter (lay.taut_particles: refined round edges, the free runs
  straight), taken as they are instead of resampled at solver.spacing.
- `solver.lay_forces` (default false): the bodies take the laid cords'
  pull from t = 0, and a laid contact the lay does not press starts free
  where it is (Solver._lay_forces).
- `solver.crease` (default false): a slipping particle that touches a
  second wall of its body more than 45 deg from the one it slides on is
  held on both and slides along their crease (solver.crease_feature).
- `solver.wrap` (default false): a segment whose chord cuts a sharp edge
  or vertex of a mesh is measured as the taut path round it at the cord's
  radius (solver.py, "Wraps"; rung 4.1).

Rung P.2 added no scene field.  What it added around the format:

- `check.path_invalid(scene)` reads a scene as the solver will start it -
  each cable resampled at `solver.spacing` (lay.resample, the solver's
  own), each particle at its radius (the cord's, a knot's bead), each body's
  mesh at its pose - and reports a cable laid into a body (a particle
  closer than its radius less `solver.penetration_target`) or a segment
  crossing a body's surface, one `path_invalid` event per (cable, body).
  `python3 -m involve.run` refuses to start on any.
- A run's output is a folder: `trajectory.npz` (involve/trajectory.py,
  format version 1, its own `involve_trajectory` version key), with
  `events.csv` and `summary.md` beside it (monitors.write_*).

Rung G.1's fields (format version 2, the fast path's; INVOLVE-GOAL.md "The
scene" and fast-path-plan.md).  Every one is optional and off by default,
so a version 1 scene loads and runs bit for bit as before:

- `Body.guides` [{kind, name, ...}]: analytic contact primitives in the
  body's own frame (metres, radians), written by the design's exporter
  from its dimensions (guides.py has the geometry of each, its signed
  distance, closest point and outward normal).  A guide is GEOMETRY: a
  patch of the body's surface, never a behaviour.  Kinds:
  - `cylinder` {point, axis, ref, radius, z0, z1, a0, a1}: the lateral
    surface of a circular cylinder, contact from OUTSIDE (a post, a drum's
    hub, a section's outside): the points point + h axis + radius (cos a
    ref + sin a (axis x ref)) for h in [z0, z1] and a in [a0, a1] (a1 -
    a0 <= 2 pi; default the whole turn).  `ref` (perpendicular to axis)
    is where a is measured from; default guides.default_ref(axis).
  - `bore`: the same patch, contact from INSIDE (a chamber's wall, a
    hole's wall): its outward normal points at the axis.
  - `edge` {point, axis, ref, radius_major, radius_minor, a0, a1, b0, b1}:
    a rounded convex rim, a torus patch: the tube of radius_minor round
    the circle of radius_major (centre `point`, normal `axis`), swept over
    a in [a0, a1] about the axis and over b in [b0, b1] round the tube (b
    from the outward radial toward +axis).  radius_major 0 is a STRAIGHT
    filleted edge: the cylinder of radius_minor round the line point + h
    axis, h in [z0, z1], over b in [b0, b1] about it from `ref`.
    radius_minor 0 is the sharp edge itself (a circle arc or a segment).
  - `helix` {point, axis, ref, radius, pitch, hand, phase, z0, z1,
    groove_radius, extent}: a drum's groove, contact from inside the tube
    of groove_radius round the cutter's centre line point + z axis +
    radius e_r(phase + hand 2 pi (z - z0) / pitch), z in [z0, z1]; the
    tube's patch is the part within `extent` (rad) of the inward radial,
    measured round the centre line (the groove's angular extent below the
    crest).
  - `aperture` {point, normal, radius, radius_out}: a plane with a round
    hole, for beads: the plane's points between radius and radius_out
    (default unbounded) of `point`, outward along `normal` (the side a
    knot's bead stays on).  A bead wider than the hole stops on it; a
    particle passes.
  - `face` {point, normal, radius_in, radius_out} (an annulus) or {point,
    normal, u, u0, u1, v0, v1} (a rectangle, v = normal x u): a plane
    patch, outward along `normal` - a groove's floor, a land, a collar's
    face.  Faces meeting at a stop are named in Scenario.stops.
  A body with guides contacts cords by its guides from rung G.2 on; its
  mesh is kept for rendering and the checks (check.guides_on_mesh proves
  every guide lies on it).  In G.1 nothing in the solver reads guides.
- `Scenario.stops` [{body_a, face_a, body_b, face_b}]: two faces (guide
  names) that can meet: a unilateral constraint on the bodies' joint
  coordinates, engaging where the faces' positions say (rung G.5 reads
  it).  A stop names geometry, never a travel.
- `SolverSettings.mode` "dynamic" (the default: everything as before) or
  "quasistatic" (the fast path's stepping, rung G.3), with `step` (s),
  `newton_tol` (N) and `newton_max`.  Parsed and stored from rung G.1;
  nothing reads them until rung G.3, so a "quasistatic" scene runs
  dynamically until then.
- `Scene.mesh_deflection` (m): the linear deflection the exporter meshed
  its bodies at; guides_on_mesh holds every guide within twice it of the
  mesh (needed when any body has guides).
- `Scene.min_wall` (m): the least resin wall the design allows under a
  cord's bearing (the design check's class 7; not judged when None).
- `Scene.design_check` (default false): the design check (design.py) runs
  at scene load before the solver is built.  False for the ladder's
  calibration scenes, which were built before it and some of which are
  deliberate faults; the design's exporter sets it.
- `Scene.acknowledged` [{region, reason}]: design-check refusals the
  owner has seen and accepts (fnmatch patterns on the region); the run
  starts and the summary says "ran on acknowledged faults".
- `Cable.drawn` {points, allow} (m): the route as the design draws it,
  each waypoint with the distance a taut cord may pass inside it (a
  rounded bend's own offset) - the design check's drift rule (class 8:
  a waypoint the laid cord leaves by more than 2 spacings past its
  allowance).  No solver kernel reads it.
- `Cable.running_tension` (N): the tension the design expects the cord to
  carry while it runs - the yardstick the design check judges a chord's
  tension error against (class 8, a cord crossing an unwrapped body's
  sharp edges).  Declared, like Scenario.expect; nothing reads it as
  physics.
"""

import json
import os
from dataclasses import dataclass, field

import numpy as np

SCENE_VERSION = 2               # what a scene without tendons is written as (unchanged since G.1)
TENDON_SCENE_VERSION = 3        # a scene with a tendons section (rung T.1)
READ_VERSIONS = (1, 2, 3)       # version 1 files load unchanged (rung G.1: every addition optional)
KINDS = ("fixed", "free", "slide", "hinge", "driven")
MODES = ("dynamic", "quasistatic", "tendon")


class SceneError(ValueError):
    pass


@dataclass
class Body:
    name: str
    kind: str = "fixed"
    mesh: str | None = None            # STL path relative to the scene file
    material: str = "default"
    position: list = field(default_factory=lambda: [0.0, 0.0, 0.0])
    quaternion: list = field(default_factory=lambda: [0.0, 0.0, 0.0, 1.0])   # x y z w
    mass: float | None = None
    com: list | None = None            # in the body frame
    inertia: list | None = None        # 3x3 about the com, body frame
    density: float | None = None       # used when mass is None and there is a mesh
    axis: list | None = None           # slide / hinge / driven, world frame
    samples: float | None = None       # surface sample spacing for body-body contact
    grooves: list = field(default_factory=list)   # [{radius, pitch, z0, z1, hand, axis_origin, axis}]
    sample_subset: dict | None = None  # {"radius_min", "radius_max", "z_min", "z_max"} in body frame
    sample_margin: float | None = None # keep only samples within this of another body at t = 0 (rung 3.3)
    play: float = 0.0                  # slide: lateral play of the joint (m); 0 = rigid (rung 3.1)
    joint_point: list | None = None    # slide: a point on the joint's line, world (default: the initial com)
    tilt: dict | None = None           # {limit (rad), relative_to (body name; None: the world), axis (body frame, default z)} body_tilt (rung P.3)
    wrap: bool = True                  # solver.wrap on: this body's sharp edges are wrap features (False: left to the particle contacts, as with wrap off; rung 4.4a)
    guides: list = field(default_factory=list)    # [{kind, name, ...}] analytic contact primitives, body frame (rung G.1; guides.py)


@dataclass
class Cable:
    name: str
    points: list                       # [[x, y, z], ...] the real route, collapsed state
    diameter: float
    EA: float
    density: float = 970.0
    material: str = "default"
    features: list = field(default_factory=list)
    pretension: float | list = 0.0     # N: the tension the cable is laid at (rest lengths = laid / (1 + T / EA)); or [[s, T], ...] per run (rung P.6)
    break_load: float | None = None    # N: cable_overload fires over break_load / safety_factor (rung P.3; None: not judged)
    safety_factor: float = 1.0
    slack: float = 0.0                 # m: rest length over the laid length by this much (rung P.4; not with pretension)
    particles: bool = False            # the points ARE the particles, not resampled at solver.spacing (rung P.6)
    drawn: dict | None = None          # {points, allow} (m): the route as drawn, for the design check's drift rule (rung G.1)
    running_tension: float | None = None  # N: the design's running tension, the design check's yardstick (rung G.1)


@dataclass
class Drive:
    body: str
    type: str                          # angle | velocity | motor
    angle: list | None = None          # [[t, rad], ...] piecewise linear
    velocity: float | None = None      # rad/s (hinge) or m/s (slide)
    stall_torque: float | None = None
    noload_speed: float | None = None  # rad/s
    duty: list | None = None           # [[t, duty -1..1], ...]
    torque_limit: float | None = None  # motor: |torque| <= this (N m), the driver's current chopping (rung P.5); None: unlimited
    current: dict | None = None        # motor: {i0, i_stall, limit} (A): the current line and the limit motor_current judges (rung P.5)
    stall_window: float | None = None  # motor: motor_stall fires after this long stalled (s; rung P.5); None: not judged
    stall_fraction: float = 0.05       # motor: stalled = speed under this share of no-load x |duty| (rung P.5)


@dataclass
class Scenario:
    gravity: list = field(default_factory=lambda: [0.0, 0.0, -9.81])
    duration: float = 1.0
    output_rate: float = 100.0
    loads: list = field(default_factory=list)      # [{body, point (body's scene frame), force: [[t, fx, fy, fz], ...] world, piecewise linear}]
    expect: list = field(default_factory=list)     # [{body, axis, travel, tol, drive, window, follow, end_tol, end, end_window}] what the stroke should do (body_jam, rung 3.6; stroke_short / _over, rung P.3)
    taut: list = field(default_factory=list)       # [{cable, s0, s1, after, window}] runs that should carry tension (cable_slack, rung P.3)
    stops: list = field(default_factory=list)      # [{body_a, face_a, body_b, face_b}] faces (guide names) that can meet (rung G.1; read from G.5)


@dataclass
class SolverSettings:
    spacing: float = 3e-4              # cable particle spacing (m)
    substep: float = 1e-4              # s
    iterations: int = 2
    contact_margin: float = 2e-4       # m: how far outside a surface contact is tracked
    penetration_target: float = 1e-6   # m: deeper is a solver event
    slack_tension: float = 1e-3        # N: below this a segment is slack
    damping: float = 0.0               # 1/s: velocity decay, for runs that must settle (0 = none)
    damping_until: float | None = None # s: damping applies only before this time (None = the whole run)
    theta: float = 0.5                 # cable time integration: 0.5 trapezoidal (no numerical damping), 1 implicit Euler
    beta_damping: float = 0.1          # cable stiffness-proportional damping, as a multiple of the substep
    release_margin: float = 5e-5       # m: a contact particle this far clear of its body is released
    friction_iterations: int = 4       # cable passes per substep before the applied solve: Newton steps and contact updates (rungs 1.2, 1.4)
    lay_forces: bool = False           # the bodies take the laid cords' pull from t = 0, not zero (rung P.6)
    crease: bool = False               # a slipping particle pressed into a second feature slides along the crease (rung P.6)
    wrap: bool = False                 # a segment whose chord cuts a sharp edge is measured round it (rung 4.1)
    lay_settle: int = 0                # substeps the pretensioned cords are relaxed in the solver's own model before t = 0, bodies held (rung 4.4a; 0: none)
    adaptive: dict | None = None       # {"omega_dt": target}: the substep chosen per output interval from the coupling guard, `substep` its ceiling (rung P.7; None: fixed)
    mode: str = "dynamic"              # "dynamic" | "quasistatic" (rung G.1: parsed and stored; nothing reads it until G.3) | "tendon" (rung T.1: run.py runs the scene's tendons, tendon.py)
    step: float | None = None          # quasistatic: the step (s), from the lip-speed rule (G.3)
    newton_tol: float | None = None    # quasistatic: a body's force residual accepted (N), derived from the smallest cord load (G.3)
    newton_max: int | None = None      # quasistatic: Newton iterations before the step halves (G.3)


@dataclass
class Scene:
    bodies: list = field(default_factory=list)
    cables: list = field(default_factory=list)
    drives: list = field(default_factory=list)
    friction: list = field(default_factory=list)   # [[mat_a, mat_b, mu], ...]
    scenario: Scenario = field(default_factory=Scenario)
    solver: SolverSettings = field(default_factory=SolverSettings)
    path: str | None = None            # where it was loaded from (meshes are relative to it)
    mesh_deflection: float | None = None   # m: the deflection the bodies were meshed at (rung G.1; guides_on_mesh holds guides within 2x)
    min_wall: float | None = None      # m: the least resin wall under a cord's bearing (the design check's class 7; rung G.1)
    design_check: bool = False         # the design check runs at load, before the solver is built (rung G.1)
    acknowledged: list = field(default_factory=list)   # [{region, reason}] design-check refusals accepted (rung G.1)
    tendons: dict | None = None        # the tendon mode's routes, joints and settings (rung T.1, version 3; tendon.py)

    # -- construction helpers (used by the scene generators) ----------------
    def add_body(self, **kw):
        b = Body(**kw)
        if b.kind not in KINDS:
            raise SceneError(f"body {b.name}: kind {b.kind!r} is not one of {KINDS}")
        self.bodies.append(b)
        return b

    def add_cable(self, **kw):
        c = Cable(**kw)
        self.cables.append(c)
        return c

    def add_drive(self, **kw):
        d = Drive(**kw)
        self.drives.append(d)
        return d

    def set_friction(self, a, b, mu):
        self.friction = [f for f in self.friction if set(f[:2]) != {a, b}]
        self.friction.append([a, b, float(mu)])

    def mu(self, a, b):
        for x, y, m in self.friction:
            if {x, y} == {a, b} or (x == y == a == b):
                return m
        return 0.0

    def body(self, name):
        for b in self.bodies:
            if b.name == name:
                return b
        raise SceneError(f"no body named {name!r}")

    # -- files ---------------------------------------------------------------
    def to_dict(self):
        from dataclasses import asdict
        d = {"involve_scene": SCENE_VERSION,
             "friction": self.friction,
             "bodies": [asdict(b) for b in self.bodies],
             "cables": [asdict(c) for c in self.cables],
             "drives": [asdict(x) for x in self.drives],
             "scenario": asdict(self.scenario),
             "solver": asdict(self.solver),
             "mesh_deflection": self.mesh_deflection,
             "min_wall": self.min_wall,
             "design_check": self.design_check,
             "acknowledged": self.acknowledged}
        if self.tendons is not None:
            # version 3 only when there is something of it to write: a scene
            # without tendons stays version 2, bit for bit (rung T.1)
            d["involve_scene"] = TENDON_SCENE_VERSION
            d["tendons"] = self.tendons
        return d

    def save(self, path):
        os.makedirs(os.path.dirname(os.path.abspath(path)), exist_ok=True)
        with open(path, "w") as f:
            json.dump(self.to_dict(), f, indent=1, default=_json_default)
        self.path = path
        return path

    @classmethod
    def load(cls, path):
        with open(path) as f:
            d = json.load(f)
        if d.get("involve_scene") not in READ_VERSIONS:
            raise SceneError(f"{path}: scene version {d.get('involve_scene')} (this reader: {READ_VERSIONS})")
        s = cls(path=path)
        s.friction = d.get("friction", [])
        s.bodies = [Body(**b) for b in d.get("bodies", [])]
        s.cables = [Cable(**c) for c in d.get("cables", [])]
        s.drives = [Drive(**x) for x in d.get("drives", [])]
        s.scenario = Scenario(**d.get("scenario", {}))
        s.solver = SolverSettings(**d.get("solver", {}))
        s.mesh_deflection = d.get("mesh_deflection")
        s.min_wall = d.get("min_wall")
        s.design_check = bool(d.get("design_check", False))
        s.acknowledged = list(d.get("acknowledged", []))
        s.tendons = d.get("tendons")
        s.validate_g1()
        if s.tendons is not None or s.solver.mode == "tendon":
            from .tendon import validate
            validate(s)
        for b in s.bodies:
            if b.kind not in KINDS:
                raise SceneError(f"body {b.name}: kind {b.kind!r}")
            if b.kind in ("slide", "hinge", "driven") and b.axis is None:
                raise SceneError(f"body {b.name}: kind {b.kind} needs an axis")
        return s

    def validate_g1(self):
        """Rung G.1's fields as they must be (raises SceneError): every
        guide a known kind with its fields (guides.compile checks each),
        a scene with guides declares the deflection it meshed at, every
        stop names two faces that exist, the mode is one of the two."""
        if self.solver.mode not in MODES:
            raise SceneError(f"solver.mode {self.solver.mode!r} is not one of {MODES}")
        guided = [b for b in self.bodies if b.guides]
        if guided:
            from . import guides as _g
            for b in guided:
                for i, g in enumerate(b.guides):
                    try:
                        _g.compile_guide(g)
                    except (KeyError, ValueError) as e:
                        raise SceneError(f"body {b.name}: guide {i} ({g.get('name')}): {e}") from None
            if not self.mesh_deflection or self.mesh_deflection <= 0:
                raise SceneError("a scene with guides declares mesh_deflection (the deflection its meshes were "
                                 "made at: guides_on_mesh holds every guide within twice it)")
        for st in self.scenario.stops:
            for bk, fk in (("body_a", "face_a"), ("body_b", "face_b")):
                b = self.body(st[bk])
                if not any(g.get("name") == st[fk] and g.get("kind") == "face" for g in b.guides):
                    raise SceneError(f"stop {st}: body {b.name} has no face guide named {st[fk]!r}")

    def mesh_path(self, body):
        if body.mesh is None:
            return None
        base = os.path.dirname(os.path.abspath(self.path)) if self.path else os.getcwd()
        return os.path.join(base, body.mesh)


def _json_default(o):
    if isinstance(o, np.ndarray):
        return o.tolist()
    if isinstance(o, (np.floating, np.integer)):
        return o.item()
    raise TypeError(type(o))


def segment_pretension(cable, s):
    """The tension each segment of `cable` is laid at, for particles at arc
    positions `s` (segment i joins particles i and i + 1): Cable.pretension
    if it is a number; if it is a table [[s0, T0], [s1, T1], ...] (rung
    P.6: s0 = 0, rising), each segment takes the T of the last entry at or
    before its midpoint - a cord whose runs either side of a mid-cord pin
    (a capstan wrap) are laid at different tensions, the pin holding the
    difference."""
    s = np.asarray(s, float)
    T = cable.pretension
    if not isinstance(T, (list, tuple)):
        return np.full(max(len(s) - 1, 0), float(T))
    tab = np.asarray(T, float).reshape(-1, 2)
    if tab[0, 0] > 0 or np.any(np.diff(tab[:, 0]) <= 0):
        raise SceneError(f"cable {cable.name}: a pretension table starts at s = 0 and rises")
    mid = 0.5 * (s[:-1] + s[1:])
    return tab[np.searchsorted(tab[:, 0], mid, side="right") - 1, 1]


def piecewise(table, t):
    """Linear interpolation in a [[t, v...], ...] table, clamped at the ends."""
    tab = np.asarray(table, dtype=float)
    ts = tab[:, 0]
    if t <= ts[0]:
        return tab[0, 1:]
    if t >= ts[-1]:
        return tab[-1, 1:]
    i = int(np.searchsorted(ts, t)) - 1
    f = (t - ts[i]) / (ts[i + 1] - ts[i])
    return tab[i, 1:] * (1 - f) + tab[i + 1, 1:] * f
