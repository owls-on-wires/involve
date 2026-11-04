"""The scene: everything a run needs, nothing a run could derive.

Format version 1, JSON, SI units (metres, kilograms, seconds, newtons,
radians).  Meshes are STL files in the body's own frame, in metres, named
relative to the scene file.  See INVOLVE-GOAL.md "The scene".

    {
      "involve_scene": 1,
      "friction": [["steel", "spectra", 0.10], ...],      # per material pair
      "bodies": [{"name", "mesh", "kind", "material", "position", "quaternion",
                  "mass", "com", "inertia" | "density", "axis", "samples",
                  "grooves"}],
      "cables": [{"name", "points", "diameter", "EA", "density", "material",
                  "features": [{"type": "fixed"|"pin"|"knot"|"mass", "s", ...}], "pretension"}],
      "drives": [{"body", "type": "angle"|"motor"|"velocity", ...}],
      "scenario": {"gravity", "duration", "output_rate", "loads", "expect"},
      "solver": {"spacing", "substep", "iterations"}
    }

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
"""

import json
import os
from dataclasses import dataclass, field

import numpy as np

SCENE_VERSION = 1
KINDS = ("fixed", "free", "slide", "hinge", "driven")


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


@dataclass
class Cable:
    name: str
    points: list                       # [[x, y, z], ...] the real route, collapsed state
    diameter: float
    EA: float
    density: float = 970.0
    material: str = "default"
    features: list = field(default_factory=list)
    pretension: float = 0.0            # N: the tension the cable is laid at (rest lengths = laid / (1 + T / EA))


@dataclass
class Drive:
    body: str
    type: str                          # angle | velocity | motor
    angle: list | None = None          # [[t, rad], ...] piecewise linear
    velocity: float | None = None      # rad/s (hinge) or m/s (slide)
    stall_torque: float | None = None
    noload_speed: float | None = None  # rad/s
    duty: list | None = None           # [[t, duty -1..1], ...]


@dataclass
class Scenario:
    gravity: list = field(default_factory=lambda: [0.0, 0.0, -9.81])
    duration: float = 1.0
    output_rate: float = 100.0
    loads: list = field(default_factory=list)      # [{body, point (body's scene frame), force: [[t, fx, fy, fz], ...] world, piecewise linear}]
    expect: list = field(default_factory=list)     # [{body, axis, travel, tol, drive, window, follow}] what the stroke should do (body_jam, rung 3.6)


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


@dataclass
class Scene:
    bodies: list = field(default_factory=list)
    cables: list = field(default_factory=list)
    drives: list = field(default_factory=list)
    friction: list = field(default_factory=list)   # [[mat_a, mat_b, mu], ...]
    scenario: Scenario = field(default_factory=Scenario)
    solver: SolverSettings = field(default_factory=SolverSettings)
    path: str | None = None            # where it was loaded from (meshes are relative to it)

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
             "solver": asdict(self.solver)}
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
        if d.get("involve_scene") != SCENE_VERSION:
            raise SceneError(f"{path}: scene version {d.get('involve_scene')} (this reader: {SCENE_VERSION})")
        s = cls(path=path)
        s.friction = d.get("friction", [])
        s.bodies = [Body(**b) for b in d.get("bodies", [])]
        s.cables = [Cable(**c) for c in d.get("cables", [])]
        s.drives = [Drive(**x) for x in d.get("drives", [])]
        s.scenario = Scenario(**d.get("scenario", {}))
        s.solver = SolverSettings(**d.get("solver", {}))
        for b in s.bodies:
            if b.kind not in KINDS:
                raise SceneError(f"body {b.name}: kind {b.kind!r}")
            if b.kind in ("slide", "hinge", "driven") and b.axis is None:
                raise SceneError(f"body {b.name}: kind {b.kind} needs an axis")
        return s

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
