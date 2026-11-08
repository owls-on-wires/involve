"""The tendon mode: route-level cables on few-DOF bodies (rung T.1).

WHY.  The owner asked on 2026-11-08 whether the particle solver works at
too fine a level for what is needed: "I really just want to make sure
that all the cable paths and their connections actually make sense, and
will cause the movement I think they will cause when run dynamically."
The particle-on-surface solver resolves cord-resin contact to a micron
(3.5 us substeps, ~97 min for r4's stroke); none of that answers whether
a route makes sense and moves the mechanism as intended.  This module
answers that question at the level of the route: a cord is a sequence of
NODES fixed to bodies, the straight spans and the arcs between them are
its geometry, and its tension follows from its stretch.  Few unknowns,
stiff cords, an implicit step: a stroke in seconds on the CPU.  The
particle solver stays for the close-up questions (a cord leaving a
groove, a slack cord's shape, knots).

THE MODEL (INVOLVE-GOAL.md, "Tendon mode").

Bodies: tier-1 joints only.  Every moving body has one generalized
coordinate q: a `slide` translates along its axis by q (m), a `hinge` /
`driven` turns about its axis through its position by q (rad).  q = 0 is
the scene's pose.  Masses (and the inertia about a hinge's axis) from the
scene (Body.mass / com / inertia, or density x its mesh).  Gravity in any
direction (Scenario.gravity), external loads (Scenario.loads), joint stops
from Scenario.stops (two `face` guides; the gap is computed from the
faces' geometry - never a travel), slide friction where the tendons'
`joints` entry names a parent (mu from the friction table of the two
bodies' materials, against the joint's reaction across its axis) and a
joint's `drag` (rung 5.2: a constant Coulomb bound, N on a slide - a
fit's own friction, acting on the body against its motion over its
parent and back on the parent - N m on a hinge), a hinge's thrust
bearing (`mu` x `radius` x the axial pull on it, lagged a step:
THRUST_LAG), drives: `angle` / `velocity` prescribed, or `motor` (the
torque-speed line, the driver's torque limit), with a no-back law (a
joint entry's `noback`: true - the joint held while the motor's duty is
0; +1 / -1 (rung 5.2) - held only against turning the other way, a
one-way no-back) and a controller's slow-down by position (`duty_cap`
[[angle, cap out, cap in], ...] (rung 5.2): the duty's magnitude capped
by the joint's own angle, the second column while the duty is positive,
the third while negative - as a firmware ramps down by its encoder's
count).  A joint with an `angle` drive and a `motor` both (rung 5.1)
follows the angle table to its last time and the motor after it: a
stroke prescribed, then the motor's own pull (a lock onto the stops).

Cables (Scene.tendons["cables"]): each a route of nodes fixed to bodies,
in the body's own frame:

- `end`  {body, point}: the cord ends on the body (a knot behind a hole,
  a ball on the end, a fixed joint - the owner's "simple ball").
- `via`  {body, point, normal?, turns?}: a hole or a fairlead the cord
  passes through; the cord bends there by the angle between its two
  spans.  `normal` (optional): the direction the cord passes through it,
  for the route_fold monitor.  `turns` (rung T.2): whole turns the cord
  takes round the body there - a capstan anchor (mk2's wraps round a
  section's wall through its anchor hole): its capstan angle is the bend
  plus 2 pi turns, its length the spans' (the wraps' own cord is not
  modelled: it does not move while the anchor holds).
- `wrap` {body, point, axis, radius, turns?}: round a cylinder or a
  rounded edge, the cord's CENTRE at `radius` from the axis (the
  surface's radius plus the cord's).  The cord turns positively about
  `axis` going from the cable's first node to its last.  The tangent
  points are found from the neighbours at every evaluation (the 2-D
  tangent construction in the plane normal to the axis, the axial walk
  across the wrap a helix: the unrolled path straight), so the wrap
  angle comes from the geometry at each instant, never a constant.
  `turns` adds whole turns (a capstan's).
- `drum` {body, point, axis, ref, radius, pitch, anchor, z, wound}: a
  winding on a drum or a hub, at the cable's first or last node.  The
  cord runs from its anchor (angle `anchor` about `axis` from `ref`,
  axial position `z` from `point`) positively about `axis` along the
  helix of `pitch` (axial advance a turn, signed along axis) to its
  take-off, where the free span leaves tangentially toward the next
  node.  `wound` (rad) is the angle wound from anchor to take-off at
  t = 0 (it chooses the turn; the take-off's exact angle is geometry).
  The wound cord is held on the drum (the anchor turns and the groove);
  it pays out or takes in r x turned angle with the helix's pitch
  (sqrt(r^2 + (p / 2 pi)^2) a radian), at the strain it was laid at.

Cord mechanics.  Each segment between two adjacent nodes has its own
rest length L0 = s_(k+1) - s_k, s_k the material coordinate (rest arc
length from the cable's first node) of the material point at node k.
Tension T = EA (eps + beta d eps / dt), eps = l / L0 - 1, zero when slack
(unilateral: eps <= 0 or the sum <= 0); beta is the cable's material
damping (s).  At each via / wrap the cord sticks or slides by the
capstan law: s_k is constant while T_(k-1) / T_k is within
[e^(-mu theta), e^(mu theta)]; beyond it the cord slides through, rest
length passing from one segment to the next, with the ratio held at the
bound.  theta is the node's turn from the geometry (a via: the angle
between its spans; a wrap: its arc, over the helix's cos).  mu from the
friction table (the cable's material against the node body's, or the
node's `material`).  A node with both segments slack holds (nothing
pulls it).  A drum's take-off is not a friction node: the wound cord is
held (s at the drum end is the anchor's plus the wound length at the
laid strain, a function of the drum's angle).

Lengths and their derivatives.  A span between two points A (body a) and
B (body b) has length |B - A| and dl/dq = u . (J_b(B) - J_a(A)), u its
direction, J_x(P) the velocity of the point of body x at P per unit
q-rate.  A wrap's arcs are split at a MARKER fixed on its body (its
mid-arc at t = 0), so each segment's part of a wrap - the span to the
tangent point plus the arc to the marker - is stationary in the tangent
point (the tangent construction is that stationary point) and its
derivative is the span's alone (the envelope theorem).  A drum's
take-off is held axially by its groove, not stationary: its derivative
carries the take-off's own motion, (w . X') dpsi/dq, with dpsi/dq from
the tangent construction in closed form.  All derivatives are analytic.

Integration.  Backward Euler on (q, v) with the node coordinates s, the
stop forces and the slide friction forces as the step's other unknowns;
the friction laws, the stops and slack are complementarity conditions
written as semi-smooth equations (min / max), solved by Newton with the
analytic Jacobian (Gauss-Newton on the cords: the geometric stiffness
T d2l/dq2 is left out of the Jacobian, never out of the forces).  A step
that does not converge in newton_max iterations is halved (up to
HALVINGS times).  A seated stop holds the roundoff gap it starts the step
with (GAP_HOLD), so its row and a stuck friction row on the same
coordinate agree; such a pair leaves the split of the load between the
stop's force and the friction's undetermined (a statically indeterminate
support), and the Newton direction is then the least-norm one
(SINGULAR_PIVOT): the split stays where the last step left it (rung 5.2,
attempt 3).  The step is set by accuracy (settings.step), not
stability: backward Euler is L-stable for any stiffness.

Energy.  Every committed step books the work the drives, gravity and the
loads put in, the friction dissipated at the nodes (F_k ds_k, F_k the
node's force: the generalized force on s_k), at the slides (f dq_rel)
and in the cords' damping, the kinetic energy and the cords' elastic
energy (EA L0 eps^2 / 2, the wound cord's at eps_w included) - rung
T.1's work balance reads them.  The forces are this energy's gradient:
a segment's tension on its length, T (1 + eps / 2) (+ the damping's
part, + EA eps_w^2 / 2 for a drum's wound cord) on its rest length.

Route validity, at every output frame (the owner's "do the cable paths
make sense"): every straight span against every body's mesh
(proximity.MeshQuery, design.segment_hits_chunked): a span whose centre
line goes more than ROUTE_CLEARANCE_RADII cord radii into a body (past
the runs at its own ends that start on that body) is `route_through_body`
(body, segment, depth); a wrap whose angle goes negative, or whose
neighbour comes inside its circle (no tangent), is `route_unwrap`; a via
whose spans fold back (with its `normal`: a span on the wrong side of
the hole's plane; without: within FOLD_MARGIN of 180 deg) is
`route_fold`; a drum paid out past its anchor is `route_unwrap` too.  A
segment over the cable's break_load / safety_factor is `cable_overload`;
a stop's gap below -STOP_PAST is `joint_past_stop`.  These are the tendon
mode's path_invalid: events, edge-triggered, the run continues.

What it cannot show: a slack cord's shape (a slack segment carries
nothing and has no shape), a cord leaving a groove or a route sideways
(a route is given, not found), knots (an end is attached), cable-cable
contact, the tilt of a body on its joint.  Those stay with the particle
solver as close-up questions; the design check covers the route against
the geometry statically.

Outputs (run_tendon): trajectory.npz in the existing format (trajectory.
py: bodies' poses, each route's points as its "particles" - an end or a
via one point, a wrap its two tangent points and its marker, a drum its
take-off - with the segment tension on each piece), tendon.npz (q, v,
the node coordinates, every segment's tension / length / rest length,
the wrap angles, the drums' wound lengths, the drive torques, the stop
and friction forces, the energy accounts), events.csv and summary.md
(monitors.write_*).
"""

import json
import math
import os
import time
import warnings

import numpy as np
import scipy.linalg

from .monitors import Event
from .scene import SceneError

TENDON_VERSION = 1
NODE_TYPES = ("end", "via", "wrap", "drum")

# -- numerical constants (each with its reason) -------------------------------
STEP = 1e-4             # s: default step.  Accuracy, not stability, sets it (backward Euler): the
                        # calibrations' answers move < 0.1 % between STEP / 2 and 2 STEP (test_T_1_step)
NEWTON_TOL = 1e-8       # N (or N m): the residual a step is accepted at - a micro-newton on a
                        # cord tension of order 1 N, far under any tolerance the ladder asks
NEWTON_MAX = 30         # iterations before the step is halved
HALVINGS = 8            # a step halved at most this many times (1/256) before the run stops
TANGENT_TOL = 1e-13     # m: the tangent points' fixed-point iteration converged (float64's floor at 0.1 m)
TANGENT_MAX = 200
INSIDE_EPS = 1e-12      # relative: a neighbour within this of a wrap's circle is taken on it
ROUTE_CLEARANCE_RADII = 1.0   # a span's centre line more than this many cord radii inside a body:
                        # the whole cord section in resin, not a graze of its surface
ROUTE_REACH = 2e-3      # m: a span's start is classed inside / outside by its nearest face within this
                        # (a ray through the whole mesh only past it: 1 s a point on a 0.3 M face mesh)
FOLD_MARGIN = math.radians(1.0)  # a via without a normal folds when its spans are within this of 180 deg
STOP_PAST = 1e-6        # m: a stop's gap below -this is joint_past_stop (the step's resolution is ~1e-9)
THRUST_LAG = 1          # steps: a hinge thrust bearing's normal force (rung 5.2) is the axial pull of the
                        # last committed step, not the step's own.  Why: it depends on every cord's tension,
                        # and left out of the Jacobian it cost a Newton iteration a step (a third of mk2's
                        # cycle); lagged, its error is the pull's change over one step times mu x radius -
                        # on mk2's drum 1e-5 of the motor's torque at the 1 ms step (the run's thrust is ~1 N
                        # and changes by ~1e-2 N a step)
GAP_HOLD = 1e-12        # m: a closed stop whose gap at the step's start is within this of zero holds that
                        # gap through the step instead of driving it to exactly zero (rung 5.2, attempt 3).
                        # Why: the gap is a difference of poses ~1 m from the origin, resolved by float64
                        # to ~1e-16 m, so a seated stop starts each step a few ulps open or shut (mk2's C-D
                        # at the lock stall: -4.6e-15 m).  Driving that to zero asks the stop's row for a
                        # relative velocity g0 / h, while a stuck slide friction on the same coordinate asks
                        # for zero: two rows on one motion, inconsistent by g0 / h - a residual gmass g0 /
                        # h^2 that no Newton iteration can remove and that every halving of the step makes 4x
                        # larger (the verifier's 0.5 ms cycle, halved to 2 us and stopped at t = 1.985 s).
                        # Held, the two rows agree.  1e-12 m is 1e4 ulps at 1 m and 1e6 under STOP_PAST: a
                        # gap held at this size is not a measurable gap; anything larger is closed as before
SINGULAR_PIVOT = 1e-13  # relative: an LU pivot under this x the largest marks the step's Jacobian singular,
                        # and the Newton direction is the least-norm one (lstsq).  Why: a stuck slide friction
                        # and a seated stop on the same coordinate are a statically indeterminate pair - the
                        # rows fix the motion, nothing fixes how the load splits between the stop's force and
                        # the friction's (cond 1e17 against ~1e8 for a determinate step) - and the plain
                        # solve returned an arbitrary split of order 1e7 N, which the line search could only
                        # shrink; the least-norm direction keeps the split where the predictor left it
NODE_DRAG = 1e-7        # N s/m: a viscous drag on every node's slide rate (rung T.2).  Why: a taut
                        # stretch of cord between two slack segments (mk2's blade strings, slack by
                        # design, still carrying a few mN in their middle) can shift along its route
                        # at no cost - the capstan law leaves the slide undetermined, the step's
                        # Jacobian singular (cond 1e18), and Newton thrashed 7 - 12 iterations a step
                        # with every step halved.  The drag picks the shift of least slide.  Its
                        # bias on a sliding node's tension ratio is drag x speed / T: 1e-7 at 1 m/s
                        # and 1 N - under T.1's capstan tolerance (1e-6) and every other criterion


class TendonError(RuntimeError):
    pass


# -- small geometry ------------------------------------------------------------
def _unit(v):
    v = np.asarray(v, float)
    n = float(np.linalg.norm(v))
    if n == 0.0:
        raise SceneError("a zero direction")
    return v / n


def _quat_mat(q):
    x, y, z, w = (float(v) for v in q)
    n = math.sqrt(x * x + y * y + z * z + w * w)
    x, y, z, w = x / n, y / n, z / n, w / n
    return np.array([[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
                     [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
                     [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]])


def _rot(a, ang):
    """Rodrigues: rotation by `ang` about unit axis a."""
    K = np.array([[0, -a[2], a[1]], [a[2], 0, -a[0]], [-a[1], a[0], 0]])
    return np.eye(3) + math.sin(ang) * K + (1 - math.cos(ang)) * (K @ K)


def _quat_mul(p, q):
    x1, y1, z1, w1 = p
    x2, y2, z2, w2 = q
    return np.array([w1 * x2 + x1 * w2 + y1 * z2 - z1 * y2, w1 * y2 - x1 * z2 + y1 * w2 + z1 * x2,
                     w1 * z2 + x1 * y2 - y1 * x2 + z1 * w2, w1 * w2 - x1 * x2 - y1 * y2 - z1 * z2])


def _perp(a):
    """A unit vector perpendicular to a (the default ref)."""
    t = np.array([1.0, 0.0, 0.0]) if abs(a[0]) < 0.9 else np.array([0.0, 1.0, 0.0])
    t = t - a * (t @ a)
    return t / np.linalg.norm(t)


def _near(x, ref):
    """x + 2 pi n nearest ref."""
    return x + 2.0 * math.pi * round((ref - x) / (2.0 * math.pi))


# -- the scene section -----------------------------------------------------------
def _newton_dir(J, R):
    """The Newton direction -J^-1 R: by LU, or the least-norm solution
    when the Jacobian is singular (SINGULAR_PIVOT: a statically
    indeterminate pair of rows - a seated stop and a stuck friction on the
    one coordinate - leaves how their forces split undetermined)."""
    try:
        with np.errstate(all="ignore"), warnings.catch_warnings():
            warnings.simplefilter("ignore")
            lu, piv = scipy.linalg.lu_factor(J, check_finite=False)
        d = np.abs(np.diag(lu))
        if np.all(np.isfinite(lu)) and d.min() > SINGULAR_PIVOT * d.max():
            return scipy.linalg.lu_solve((lu, piv), -R, check_finite=False)
    except (ValueError, np.linalg.LinAlgError, scipy.linalg.LinAlgError):
        pass
    return np.linalg.lstsq(J, -R, rcond=None)[0]


def validate(scene):
    """Rung T.1's tendons section as it must be (raises SceneError): every
    cable a route of known nodes (end or drum at each end, via or wrap
    between), every body named exists and moves on a tier-1 joint, the
    mode 'tendon'.  Called by Scene.load and by TendonSolver."""
    td = scene.tendons
    if not isinstance(td, dict) or not td.get("cables"):
        raise SceneError("tendons: a section with at least one cable")
    if scene.solver.mode != "tendon":
        raise SceneError("a scene with tendons runs in solver.mode 'tendon'")
    names = {b.name for b in scene.bodies}
    for c in td["cables"]:
        nm = c.get("name")
        nodes = c.get("nodes", [])
        if len(nodes) < 2:
            raise SceneError(f"tendon {nm}: a route of at least two nodes")
        for k, n in enumerate(nodes):
            t = n.get("type")
            if t not in NODE_TYPES:
                raise SceneError(f"tendon {nm}: node {k} type {t!r} is not one of {NODE_TYPES}")
            if n.get("body") not in names:
                raise SceneError(f"tendon {nm}: node {k} body {n.get('body')!r} does not exist")
            end = k in (0, len(nodes) - 1)
            if end and t not in ("end", "drum"):
                raise SceneError(f"tendon {nm}: node {k} is an end of the route: 'end' or 'drum', not {t!r}")
            if not end and t not in ("via", "wrap"):
                raise SceneError(f"tendon {nm}: node {k} is inside the route: 'via' or 'wrap', not {t!r}")
            if t in ("wrap", "drum") and not float(n.get("radius", 0)) > 0:
                raise SceneError(f"tendon {nm}: node {k} ({t}) needs a radius > 0")
        for f in ("EA", "diameter"):
            if not float(c.get(f, 0)) > 0:
                raise SceneError(f"tendon {nm}: {f} > 0")
        if c.get("slack") and c.get("pretension"):
            raise SceneError(f"tendon {nm}: laid either at a pretension or slack, not both")
    for b in scene.bodies:
        if b.kind == "free":
            raise SceneError(f"tendon mode: body {b.name} is free - tier-1 joints only (slide, hinge, driven, fixed)")
    for j in td.get("joints", []):
        if j.get("body") not in names or (j.get("parent") is not None and j["parent"] not in names):
            raise SceneError(f"tendons joint {j}: unknown body")


# -- bodies --------------------------------------------------------------------
class _B:
    """One body: its pose at t = 0, its joint, its mass about the joint."""

    def __init__(self, scene, b, i):
        self.name, self.i, self.kind = b.name, i, b.kind
        self.R0 = _quat_mat(b.quaternion)
        self.p0 = np.asarray(b.position, float)
        self.q0 = np.asarray(b.quaternion, float)
        self.axis = _unit(b.axis) if b.axis is not None else None
        self.dof = -1
        self.material = b.material
        m, com, I = b.mass, b.com, b.inertia
        if m is None and b.density is not None and b.mesh is not None:
            import trimesh
            tm = trimesh.load(scene.mesh_path(b), force="mesh")
            tm.density = float(b.density)
            m, com, I = float(tm.mass), tm.center_mass.tolist(), tm.moment_inertia.tolist()
        self.mass = float(m or 0.0)
        self.com = np.asarray(com if com is not None else [0.0, 0.0, 0.0], float)
        self.I = np.asarray(I, float).reshape(3, 3) if I is not None else np.zeros((3, 3))
        if self.kind in ("hinge", "driven"):
            a = self.axis
            d = self.R0 @ self.com
            Iw = self.R0 @ self.I @ self.R0.T
            self.gmass = float(a @ Iw @ a + self.mass * (d @ d - (a @ d) ** 2))
        elif self.kind == "slide":
            self.gmass = self.mass
        else:
            self.gmass = 0.0
        self.mesh = scene.mesh_path(b)


class TendonSolver:
    """The tendon mode's solver for one scene.  `step()` advances one
    output-free step; `run(duration)` steps to a time; `state()` the
    trajectory frame; `tstate()` the tendon arrays."""

    def __init__(self, scene, step=None):
        validate(scene)
        self.scene = sc = scene
        self._tabs = {}
        td = sc.tendons
        st = dict(td.get("settings", {}))
        self.h = float(step if step is not None else st.get("step", STEP))
        self.newton_tol = float(st.get("newton_tol", NEWTON_TOL))
        self.newton_max = int(st.get("newton_max", NEWTON_MAX))
        self.route_check = bool(st.get("route_check", True))
        # the spans against the meshes at most this often (s; 0: every output frame).  Rung
        # T.2: a check of r4's 51 spans against its seven 0.3 M face meshes is ~1 s, the
        # stroke's solve ~0.1 s an output frame; a fault of the route (a hole in resin)
        # lasts as long as the pose that makes it, so a scene may check less often
        self.route_interval = float(st.get("route_interval", 0.0))
        self.g = np.asarray(sc.scenario.gravity, float)
        # bodies and their coordinates
        self.bodies = [_B(sc, b, i) for i, b in enumerate(sc.bodies)]
        self.bi = {b.name: b for b in self.bodies}
        self.dofs = []
        for b in self.bodies:
            if b.kind in ("slide", "hinge", "driven"):
                b.dof = len(self.dofs)
                self.dofs.append(b)
        nq = self.nq = len(self.dofs)
        self.m = np.array([b.gmass for b in self.dofs])
        # drives
        self.pres = {}            # dof -> callable q(t)
        self.pres_end = {}        # dof -> the angle table's last time (an angle drive's)
        self.motor = {}           # dof -> Drive
        for d in sc.drives:
            b = self.bi[d.body]
            if b.dof < 0:
                raise SceneError(f"drive on {d.body}: the body has no joint")
            if d.type == "angle":
                # the table as arrays once (scene.piecewise converts the list on every call: a
                # 4000-point table cost ~1 ms a call, several calls a Newton iteration); np.interp
                # is the same linear interpolation, clamped at the ends
                tab = np.asarray(d.angle, float)
                self.pres[b.dof] = (lambda t, tt=tab[:, 0].copy(), aa=tab[:, 1].copy(): float(np.interp(t, tt, aa)))
                self.pres_end[b.dof] = float(tab[-1, 0])
            elif d.type == "velocity":
                vel = float(d.velocity)
                self.pres[b.dof] = (lambda t, vel=vel: vel * t)
            elif d.type == "motor":
                if b.kind not in ("hinge", "driven"):
                    raise SceneError(f"motor on {d.body}: a hinge")
                self.motor[b.dof] = d
            else:
                raise SceneError(f"drive {d.type!r}")
        for b in self.dofs:
            if b.kind == "driven" and b.dof not in self.pres and b.dof not in self.motor:
                raise SceneError(f"body {b.name}: driven without an angle drive")
            if b.gmass <= 0 and b.dof not in self.pres:
                raise SceneError(f"body {b.name}: moves on its joint with no mass (or inertia about the axis)")
        # joints: slide friction, a joint's drag, a hinge's thrust friction, the no-back, the
        # duty cap by angle
        self.fric = []            # [(body, parent or None, mu, drag, radius)]
        self.noback = {}          # dof -> 0 (holds both ways while the duty is 0) or +-1 (rung 5.2: a
                                  # one-way no-back - the way the joint may still turn then)
        self.duty_cap = {}        # dof -> (angles, cap when duty > 0, cap when duty < 0) (rung 5.2)
        for j in td.get("joints", []):
            b = self.bi[j["body"]]
            nb = j.get("noback")
            if nb is not None and nb is not False:
                if b.dof not in self.motor:
                    raise SceneError(f"noback on {b.name}: a motor-driven hinge")
                if nb is True:
                    self.noback[b.dof] = 0
                elif nb in (1, -1):
                    self.noback[b.dof] = int(nb)
                else:
                    raise SceneError(f"noback on {b.name}: true (both ways) or +1 / -1 (the way it lets turn)")
            if j.get("duty_cap") is not None:
                if b.dof not in self.motor:
                    raise SceneError(f"duty_cap on {b.name}: a motor-driven joint")
                tab = np.asarray(j["duty_cap"], float)
                if tab.ndim != 2 or tab.shape[1] != 3 or np.any(np.diff(tab[:, 0]) <= 0) or np.any(tab[:, 1:] < 0):
                    raise SceneError(f"duty_cap on {b.name}: [[angle, cap out, cap in], ...], angles increasing, caps >= 0")
                self.duty_cap[b.dof] = (tab[:, 0].copy(), tab[:, 1].copy(), tab[:, 2].copy())
            drag = float(j.get("drag", 0.0) or 0.0)
            if drag < 0:
                raise SceneError(f"drag on {b.name}: >= 0")
            if not j.get("friction", True) or b.dof < 0:
                continue
            if b.kind == "slide":
                if j.get("parent") is None and drag == 0.0:
                    continue
                p = self.bi[j["parent"]] if j.get("parent") is not None else None
                if "mu" in j:
                    mu = float(j["mu"])
                elif p is not None:
                    mu = sc.mu(b.material, p.material)
                else:
                    mu = 0.0
                if mu > 0 or drag > 0:
                    self.fric.append((b, p, mu, drag, 0.0))
            else:
                # a hinge: its drag (a constant torque, N m) and a thrust bearing's friction - mu x
                # `radius` x the axial reaction (rung 5.2: mk2's drum on its PTFE washer)
                mu = float(j.get("mu", 0.0) or 0.0)
                rad = float(j.get("radius", 0.0) or 0.0)
                if mu > 0 and not rad > 0:
                    raise SceneError(f"hinge friction on {b.name}: mu with a radius > 0 (the thrust bearing's)")
                if j.get("parent") is not None:
                    raise SceneError(f"hinge friction on {b.name}: against the world (no parent)")
                if mu > 0 or drag > 0:
                    self.fric.append((b, None, mu, drag, rad))
        # stops: two face guides
        self.stops = []
        for s in sc.scenario.stops:
            ba, bb = self.bi[s["body_a"]], self.bi[s["body_b"]]
            fa = next(g for g in sc.body(ba.name).guides if g.get("name") == s["face_a"] and g["kind"] == "face")
            fb = next(g for g in sc.body(bb.name).guides if g.get("name") == s["face_b"] and g["kind"] == "face")
            na, nb = _unit(fa["normal"]), _unit(fb["normal"])
            if (ba.R0 @ na) @ (bb.R0 @ nb) > -0.999:
                raise SceneError(f"stop {s}: the faces do not face each other (normals not opposed)")
            self.stops.append({"a": ba, "b": bb, "pa": np.asarray(fa["point"], float), "na": na,
                               "pb": np.asarray(fb["point"], float), "name": f"{ba.name}.{s['face_a']}|{bb.name}.{s['face_b']}"})
        # cables
        self.cables = [self._compile(c) for c in td["cables"]]
        self.ns = 0
        for c in self.cables:
            c["sidx"] = list(range(self.ns, self.ns + c["K"] - 1))
            self.ns += c["K"] - 1
        # state
        self.t = 0.0
        self.q = np.zeros(nq)
        for i, f in self.pres.items():
            self.q[i] = f(0.0)
        self.v = np.zeros(nq)
        self.refs = None
        self._tan = {}            # the last evaluation's tangent points, per cable (_geometry's warm start)
        geo = self._geometry(self.q, init=True)
        self.refs = geo["refs"]
        self._lay(geo)
        self.nstop, self.nfr = len(self.stops), len(self.fric)
        self._thrust = {}         # hinge body index -> |axial force| at the last committed step (THRUST_LAG)
        self.lam = np.zeros(self.nstop)
        self.ff = np.zeros(self.nfr)
        self.halvings = 0
        self._dv, self._ds, self._h_last = np.zeros(nq), np.zeros(self.ns), 0.0
        self.steps = 0
        self.newton_iters = 0
        self.E = {"in": 0.0, "node": 0.0, "damp": 0.0, "slide": 0.0}
        ev = self._evaluate(self.q, self.v, self.s, self.lam, self.ff, h=self.h, t1=0.0, geo=geo, first=True)
        self._set_thrust(ev)
        self.last = ev
        self.E0 = self.kinetic() + ev["U"]

    # -- compile ------------------------------------------------------------------
    def _compile(self, c):
        sc = self.scene
        nodes = []
        for k, n in enumerate(c["nodes"]):
            b = self.bi[n["body"]]
            d = {"type": n["type"], "b": b, "raw": n}
            if n["type"] in ("end", "via"):
                d["p"] = np.asarray(n["point"], float)
                if n.get("normal") is not None:
                    d["normal"] = _unit(n["normal"])
                if n["type"] == "via":
                    d["turns"] = int(n.get("turns", 0))
            else:
                a = _unit(n["axis"])
                ref = n.get("ref")
                e1 = _perp(a) if ref is None else _unit(np.asarray(ref, float) - a * (np.asarray(ref, float) @ a))
                d.update(c=np.asarray(n["point"], float), a=a, e1=e1, e2=np.cross(a, e1), r=float(n["radius"]))
                if n["type"] == "wrap":
                    d["turns"] = int(n.get("turns", 0))
                else:
                    d["cz"] = float(n.get("pitch", 0.0)) / (2.0 * math.pi)
                    d["psi_a"] = float(n.get("anchor", 0.0))
                    d["z_a"] = float(n.get("z", 0.0))
                    d["wound0"] = float(n["wound"])
                    d["xs"] = math.hypot(d["r"], d["cz"])     # |X'|: helix length a radian
            mat = n.get("material", b.material)
            d["mu"] = sc.mu(c.get("material", "default"), mat) if n["type"] in ("via", "wrap") else 0.0
            nodes.append(d)
        K = len(nodes) - 1
        EA = float(c["EA"])
        out = {"name": c["name"], "nodes": nodes, "K": K, "EA": EA, "beta": float(c.get("damping", 0.0)),
               "r": float(c["diameter"]) / 2.0, "break": c.get("break_load"),
               "sf": float(c.get("safety_factor", 1.0)), "pre": c.get("pretension", 0.0) or 0.0,
               "slack": float(c.get("slack", 0.0) or 0.0)}
        return out

    # -- kinematics ---------------------------------------------------------------------
    def pose(self, b, q):
        """(R, p): world = p + R x for a point x in the body's frame."""
        if b.dof < 0:
            return b.R0, b.p0
        if b.kind == "slide":
            return b.R0, b.p0 + q[b.dof] * b.axis
        return _rot(b.axis, q[b.dof]) @ b.R0, b.p0

    def jac(self, b, x, q=None):
        """[3, nq]: the velocity of the point of body b at world x per unit
        rate of each coordinate."""
        J = np.zeros((3, self.nq))
        if b.dof >= 0:
            J[:, b.dof] = b.axis if b.kind == "slide" else np.cross(b.axis, x - b.p0)
        return J

    def _vel(self, b, x, u):
        """u . (the velocity of body b's point at world x per unit rate of
        its coordinate) - jac(b, x)'s one nonzero column dotted with u,
        without building it (rung T.2: the geometry's hot loop)."""
        if b.kind == "slide":
            return float(u @ b.axis)
        a, r = b.axis, x - b.p0
        return float(u[0] * (a[1] * r[2] - a[2] * r[1]) + u[1] * (a[2] * r[0] - a[0] * r[2])
                     + u[2] * (a[0] * r[1] - a[1] * r[0]))

    # -- geometry -------------------------------------------------------------------------
    def _geometry(self, q, init=False):
        """Every cable's route at coordinates q: per segment its length and
        dl/dq, the q-dependent part of its rest length and its derivative
        (a drum's), per node its turn theta; the spans; the points; the
        branch references to commit."""
        poses = [self.pose(b, q) for b in self.bodies]
        refs_old = self.refs
        refs = []
        out = []
        for ci, c in enumerate(self.cables):
            nodes, K = c["nodes"], c["K"]
            rf = None if init else refs_old[ci]
            W = []                        # per node world data
            for k, n in enumerate(nodes):
                R, p = poses[n["b"].i]
                if n["type"] in ("end", "via"):
                    x = p + R @ n["p"]
                    w = {"in": x, "out": x, "x": x}
                    if "normal" in n:
                        w["normal"] = R @ n["normal"]
                else:
                    C = p + R @ n["c"]
                    w = {"C": C, "a": R @ n["a"], "e1": R @ n["e1"], "e2": R @ n["e2"]}
                    w["in"] = w["out"] = C            # replaced by the tangent iteration
                W.append(w)
            curved = [k for k, n in enumerate(nodes) if n["type"] in ("wrap", "drum")]
            nref = {} if rf is None else dict(rf)
            # The tangent points' fixed point (Gauss-Seidel over the curved nodes), started
            # from the last evaluation's (rung T.2: Newton evaluates near the same state
            # every time; from the centres it took ~4 passes, from the last ~2).  Where
            # it starts changes nothing but the last bits: it stops at TANGENT_TOL.
            warm = None if init else self._tan.get(ci)
            if warm is not None:
                for k in curved:
                    W[k]["in"], W[k]["out"] = warm[k]
            for it in range(TANGENT_MAX):
                change = 0.0
                for k in curved:
                    n, w = nodes[k], W[k]
                    if n["type"] == "wrap":
                        A, B = W[k - 1]["out"], W[k + 1]["in"]
                        o_in, o_out = w["in"], w["out"]
                        self._wrap(n, w, A, B, nref, k, init)
                        d1, d2 = w["in"] - o_in, w["out"] - o_out
                        change = max(change, abs(d1[0]), abs(d1[1]), abs(d1[2]), abs(d2[0]), abs(d2[1]), abs(d2[2]))
                    else:
                        P = W[1]["in"] if k == 0 else W[K - 1]["out"]
                        o_in = w["in"]
                        self._drum(n, w, P, nref, k, init)
                        d1 = w["in"] - o_in
                        change = max(change, abs(d1[0]), abs(d1[1]), abs(d1[2]))
                if change < TANGENT_TOL or not curved:
                    break
            if curved:
                self._tan[ci] = {k: (W[k]["in"], W[k]["out"]) for k in curved}
            # segments
            ell = np.zeros(K)
            G = np.zeros((K, self.nq))
            dL0 = np.zeros((K, self.nq))
            theta = np.zeros(K + 1)
            spans = []
            pts, pseg = [], []
            for j in range(K):
                na, nb = nodes[j], nodes[j + 1]
                A, B = W[j]["out"], W[j + 1]["in"]
                d = B - A
                L = math.sqrt(float(d @ d))
                u = d / L if L > 0 else np.zeros(3)
                ell[j] += L
                ba, bb = na["b"], nb["b"]
                if bb.dof >= 0:
                    G[j, bb.dof] += self._vel(bb, B, u)
                if ba.dof >= 0:
                    G[j, ba.dof] -= self._vel(ba, A, u)
                spans.append((j, na["b"], A, nb["b"], B, u, L, j))
            s_ends = [0.0, None]
            drum = {}
            for k, n in enumerate(nodes):
                w = W[k]
                if n["type"] == "wrap":
                    ell[k - 1] += w["arc_in"]
                    ell[k] += w["arc_out"]
                    theta[k] = w["cap"]
                elif n["type"] == "via":
                    ui = W[k]["x"] - W[k - 1]["out"]
                    uo = W[k + 1]["in"] - W[k]["x"]
                    ui, uo = ui / max(np.linalg.norm(ui), 1e-300), uo / max(np.linalg.norm(uo), 1e-300)
                    w["bend"] = math.acos(max(-1.0, min(1.0, float(ui @ uo))))
                    theta[k] = w["bend"] + 2.0 * math.pi * n["turns"]       # a capstan's whole turns (rung T.2)
                    w["ui"], w["uo"] = ui, uo
                elif n["type"] == "drum":
                    j = 0 if k == 0 else K - 1
                    P = W[1]["in"] if k == 0 else W[K - 1]["out"]
                    Pb = nodes[1]["b"] if k == 0 else nodes[K - 1]["b"]
                    Xt = w["in"]
                    wv = Xt - P
                    wv = wv / max(np.linalg.norm(wv), 1e-300)
                    Jd = self.jac(n["b"], P)
                    dpsi = w["gpsi"] @ (self.jac(Pb, P) - Jd)
                    G[j] += (wv @ w["Xp"]) * dpsi
                    dL0[j] = -n["xs"] * dpsi           # / (1 + eps_w) in _lay's units below
                    drum[k] = {"j": j, "dpsi": dpsi, "wound": n["xs"] * (w["psi"] - n["psi_a"])}
            # the polyline (output and the route check's points)
            for k, n in enumerate(nodes):
                w = W[k]
                if n["type"] in ("end", "via"):
                    pts.append(w["x"])
                    pseg.append(min(k, K - 1))
                elif n["type"] == "wrap":
                    pts += [w["in"], w["M"], w["out"]]
                    pseg += [k - 1, k, k]
                else:
                    pts.append(w["in"])
                    pseg.append(min(k, K - 1))
            refs.append(nref)
            out.append({"ell": ell, "G": G, "dL0": dL0, "theta": theta, "spans": spans, "W": W,
                        "drum": drum, "pts": np.array(pts), "pseg": np.array(pseg, int)})
        return {"cables": out, "refs": refs, "poses": poses}

    def _wrap(self, n, w, A, B, nref, k, init):
        C, a, e1, e2, R = w["C"], w["a"], w["e1"], w["e2"], n["r"]
        dA, dB = A - C, B - C
        xa, ya, za = dA @ e1, dA @ e2, dA @ a
        xb, yb, zb = dB @ e1, dB @ e2, dB @ a
        ra, rb = math.hypot(xa, ya), math.hypot(xb, yb)
        inside = ra <= R * (1 + INSIDE_EPS) or rb <= R * (1 + INSIDE_EPS)
        ra, rb = max(ra, R * (1 + INSIDE_EPS)), max(rb, R * (1 + INSIDE_EPS))
        ha, hb = math.sqrt(ra * ra - R * R), math.sqrt(rb * rb - R * R)
        tin = math.atan2(ya, xa) + math.acos(R / ra)
        tout = math.atan2(yb, xb) - math.acos(R / rb)
        key = ("w", k)
        if init:            # the branch from the lay, re-chosen on every pass of the tangent iteration
            d = (tout - tin) % (2 * math.pi) + 2 * math.pi * n["turns"]
            nref[key] = (tin, d, tin + d / 2.0)
        t_ref, d_ref, tm = nref[key]
        tin = _near(tin, t_ref)
        dth = _near(tout - tin, d_ref)
        den = ha + R * dth + hb
        kk = (zb - za) / den if den > 0 else 0.0
        zi, zo = za + kk * ha, zb - kk * hb
        sf = math.sqrt(1.0 + kk * kk)
        to = tin + dth
        w["in"] = C + R * (math.cos(tin) * e1 + math.sin(tin) * e2) + zi * a
        w["out"] = C + R * (math.cos(to) * e1 + math.sin(to) * e2) + zo * a
        zm = zi + kk * R * (tm - tin)
        w["M"] = C + R * (math.cos(tm) * e1 + math.sin(tm) * e2) + zm * a
        w["arc_in"] = sf * R * (tm - tin)
        w["arc_out"] = sf * R * (to - tm)
        w["cap"] = dth / sf
        w["dth"], w["inside"], w["tin"] = dth, inside, tin
        w["_ref"] = (tin, dth, tm)
        nref[key] = (t_ref, d_ref, tm)          # the committed branch stays until commit

    def _drum(self, n, w, P, nref, k, init):
        C, a, e1, e2, r = w["C"], w["a"], w["e1"], w["e2"], n["r"]
        d = P - C
        x, y = d @ e1, d @ e2
        rho = max(math.hypot(x, y), r * (1 + INSIDE_EPS))
        al = math.atan2(y, x)
        psi = al - math.acos(r / rho)
        key = ("d", k)
        if init:
            nref[key] = _near(psi, n["psi_a"] + n["wound0"])
        psi = _near(psi, nref[key])
        er = math.cos(psi) * e1 + math.sin(psi) * e2
        et = -math.sin(psi) * e1 + math.cos(psi) * e2
        w["in"] = w["out"] = C + r * er + (n["z_a"] + n["cz"] * (psi - n["psi_a"])) * a
        w["Xp"] = r * et + n["cz"] * a
        erp = math.cos(al) * e1 + math.sin(al) * e2
        etp = -math.sin(al) * e1 + math.cos(al) * e2
        w["gpsi"] = etp / rho - r / (rho * math.sqrt(rho * rho - r * r)) * erp
        w["psi"] = psi
        w["inside"] = math.hypot(x, y) <= r * (1 + INSIDE_EPS)

    def _commit_refs(self, geo):
        refs = []
        for c, gc in zip(self.cables, geo["cables"]):
            nr = {}
            for k, n in enumerate(c["nodes"]):
                w = gc["W"][k]
                if n["type"] == "wrap":
                    nr[("w", k)] = w["_ref"]
                elif n["type"] == "drum":
                    nr[("d", k)] = w["psi"]
            refs.append(nr)
        self.refs = refs

    # -- the lay ------------------------------------------------------------------------------
    def _lay(self, geo):
        """Rest lengths from the route at t = 0: each segment's length over
        (1 + T0 / EA) at its pretension (a number, or one a segment), or
        the route's plus `slack` shared in proportion; the node coordinates
        s from them; a drum's wound strain eps_w the laid strain of its
        segment."""
        s = []
        for c, gc in zip(self.cables, geo["cables"]):
            K, EA = c["K"], c["EA"]
            pre = c["pre"]
            T0 = np.full(K, float(pre)) if not isinstance(pre, (list, tuple)) else np.asarray(pre, float)
            if len(T0) != K:
                raise SceneError(f"tendon {c['name']}: a pretension for each of its {K} segments")
            ell = gc["ell"]
            L0 = ell / (1.0 + T0 / EA)
            if c["slack"]:
                L0 = ell * (1.0 + c["slack"] / ell.sum())
            c["eps_w"] = {}
            for k, d in gc["drum"].items():
                c["eps_w"][k] = float(T0[d["j"]] / EA)
            sn = np.r_[0.0, np.cumsum(L0)]
            # the drum ends' offsets: s_0(q) = wound(q) / (1 + eps_w) at a start
            # drum, s_K(q) = S_tot - wound(q) / (1 + eps_w) at an end drum
            c["S0"] = 0.0
            if 0 in gc["drum"]:
                w0 = gc["drum"][0]["wound"] / (1 + c["eps_w"][0])
                sn = sn + w0
            c["Stot"] = None
            if c["K"] in gc["drum"]:
                c["Stot"] = float(sn[-1] + gc["drum"][c["K"]]["wound"] / (1 + c["eps_w"][c["K"]]))
            c["s_lay"] = sn.copy()
            c["eps0"] = ell / L0 - 1.0
            s.append(sn[1:-1])
        self.s = np.concatenate(s) if s else np.zeros(0)
        self.s_lay = self.s.copy()
        self.eps_prev = [c["eps0"].copy() for c in self.cables]

    def _s_nodes(self, c, gc, s):
        """The material coordinate at every node of cable c: the ends' from
        the lay (a drum end's moving with its wound length), the inner from
        the unknowns."""
        K = c["K"]
        sn = np.empty(K + 1)
        sn[1:K] = s[c["sidx"]] if K > 1 else []
        if 0 in gc["drum"]:
            sn[0] = gc["drum"][0]["wound"] / (1 + c["eps_w"][0])
        else:
            sn[0] = 0.0
        if K in gc["drum"]:
            sn[K] = c["Stot"] - gc["drum"][K]["wound"] / (1 + c["eps_w"][K])
        else:
            sn[K] = c["s_lay"][K]
        return sn

    def _released(self, i, t1):
        """Whether coordinate i's angle drive has handed it to its motor by
        the end t1 of a step: a joint with both an `angle` drive and a
        `motor` (rung 5.1) follows the angle up to its table's last time
        and the motor from then on - a stroke prescribed, then the motor's
        own torque (mk2's lock: the motor drives the collars onto their
        stops).  A step that ends past the table's end is the motor's."""
        return i in self.motor and i in self.pres_end and t1 > self.pres_end[i] + 1e-12

    # -- forces --------------------------------------------------------------------------------
    def _duty(self, d, t):
        """The motor's duty table at t (the power: its sign the way it
        drives, 0 off - the no-back's hold)."""
        if not d.duty:
            return 1.0
        tab = self._tabs.get(id(d))
        if tab is None:
            tab = self._tabs[id(d)] = np.asarray(d.duty, float)
        return float(np.interp(t, tab[:, 0], tab[:, 1]))

    def _duty_at(self, i, d, t, q):
        """(duty, d duty / d q_i) of motor i at t and its joint's angle q_i:
        the time table's duty, its magnitude capped by the joint's
        `duty_cap` at that angle (rung 5.2: a controller that slows down by
        position, as mk2's firmware does before each end - the cap for the
        way the duty drives: its second column when > 0, its third when <
        0; linear between the table's angles, its end values beyond)."""
        u = self._duty(d, t)
        cap = self.duty_cap.get(i)
        if cap is None or u == 0.0:
            return u, 0.0
        a, co, ci = cap
        c = co if u > 0 else ci
        x = float(q[i])
        cv = float(np.interp(x, a, c))
        if abs(u) <= cv:
            return u, 0.0
        k = int(np.searchsorted(a, x))
        slope = 0.0 if k <= 0 or k >= len(a) else (c[k] - c[k - 1]) / (a[k] - a[k - 1])
        return math.copysign(cv, u), math.copysign(slope, u)

    def _load(self, ld, t):
        tab = self._tabs.get(id(ld))
        if tab is None:
            tab = self._tabs[id(ld)] = np.asarray(ld["force"], float)
        return np.array([np.interp(t, tab[:, 0], tab[:, k]) for k in (1, 2, 3)])

    def _q_ext(self, q, v, t, poses):
        """Gravity, loads and motors: (Q [nq], dQ/dv diagonal [nq], Q_motor [nq],
        dQ_motor/dq diagonal [nq] - a duty cap's slope)."""
        Q = np.zeros(self.nq)
        dQv = np.zeros(self.nq)
        Qm = np.zeros(self.nq)
        dQq = np.zeros(self.nq)
        for b in self.dofs:
            R, p = poses[b.i]
            if b.kind == "slide":
                Q[b.dof] += b.mass * (self.g @ b.axis)
            else:
                d = R @ b.com
                Q[b.dof] += b.axis @ np.cross(d, b.mass * self.g)
        for ld in self.scene.scenario.loads:
            b = self.bi[ld["body"]]
            if b.dof < 0:
                continue
            R, p = poses[b.i]
            F = self._load(ld, t)
            x = p + R @ np.asarray(ld.get("point", b.com), float)
            Q += self.jac(b, x).T @ F
        for i, d in self.motor.items():
            stall, w0 = float(d.stall_torque), float(d.noload_speed)
            u, du = self._duty_at(i, d, t, q)
            tau = stall * u - stall / w0 * v[i]
            dt, dq_ = -stall / w0, stall * du
            if d.torque_limit is not None and abs(tau) > d.torque_limit:
                tau, dt, dq_ = math.copysign(float(d.torque_limit), tau), 0.0, 0.0
            Qm[i] = tau
            dQv[i] = dt
            dQq[i] = dq_
        return Q, dQv, Qm, dQq

    def _stop_gap(self, st, poses):
        Ra, pa = poses[st["a"].i]
        Rb, pb = poses[st["b"].i]
        xa, na = pa + Ra @ st["pa"], Ra @ st["na"]
        xb = pb + Rb @ st["pb"]
        g = float(na @ (xb - xa))
        Jg = na @ (self.jac(st["b"], xb) - self.jac(st["a"], xb))
        return g, Jg, xb, na

    # -- one step's system --------------------------------------------------------------------
    def _evaluate(self, q1, v1, s1, lam, ff, h, t1, geo=None, first=False):
        """Everything at the end of a step: tensions, forces, the residual
        and its Jacobian over the unknowns (v_free, s, lam, f)."""
        if geo is None:
            geo = self._geometry(q1)
        nq, ns = self.nq, self.ns
        poses = geo["poses"]
        Qc = np.zeros(nq)
        Kqq = np.zeros((nq, nq))
        Kqs = np.zeros((nq, ns))
        segs = []                     # per cable: (P, dP/dq [K, nq], dP/ds rows, N)
        U = 0.0
        F3 = np.zeros((len(self.bodies), 3))     # the cords' force on each body (world)
        for ci, (c, gc) in enumerate(zip(self.cables, geo["cables"])):
            K, EA, beta = c["K"], c["EA"], c["beta"]
            sn = self._s_nodes(c, gc, s1)
            L0 = np.diff(sn)
            if np.any(L0 <= 0):
                raise TendonError(f"tendon {c['name']}: a segment's rest length <= 0 ({L0.min():.3g} m)")
            ell = gc["ell"]
            eps = ell / L0 - 1.0
            epsd = (eps - self.eps_prev[ci]) / h if not first else np.zeros(K)
            raw = eps + beta * epsd
            act = (eps > 0) & (raw > 0)
            P = np.where(act, EA * raw, 0.0)
            # the elastic part wherever the cord is stretched, the damping part the rest of P: a
            # stretched cord relaxing faster than its damping lets it pull (eps > 0, eps + beta
            # eps' <= 0) carries nothing - the damper takes its elastic part (D = -EA eps), and the
            # energy it held is booked as the damping's (without this the energy a cord held when
            # it went slack vanished from the accounts: T.1's work balance, 7.4e-6 J at one slack)
            Pel = np.where(eps > 0, EA * eps, 0.0)
            D = P - Pel
            N = Pel * (1 + eps / 2) + D * (1 + eps)
            lam_ = ell / L0
            kk = np.where(act, EA * (1 + (0 if first else beta / h)) / L0, 0.0)
            dL0 = gc["dL0"].copy()
            for k, d in gc["drum"].items():       # the wound cord's rest length: its length over 1 + eps_w
                dL0[d["j"]] /= 1.0 + c["eps_w"][k]
            Gh = gc["G"] - lam_[:, None] * dL0
            dPdq = kk[:, None] * Gh
            # dP_j / ds_k: L0_j = s_(j+1) - s_j
            dPds = np.zeros((K, ns))
            for j in range(K):
                if j + 1 <= K - 1:
                    dPds[j, c["sidx"][j]] -= kk[j] * lam_[j]
                if j >= 1:
                    dPds[j, c["sidx"][j - 1]] += kk[j] * lam_[j]
            # The cord wound on a drum is stretched too (frozen at eps_w, the strain it was laid
            # at): its elastic energy EA L0w eps_w^2 / 2 leaves with it as the drum pays out, so
            # the force conjugate to a drum segment's rest length is N + EA eps_w^2 / 2.  Without
            # it the drum's torque came out T r (1 - eps / 2) instead of the tension's moment T r
            # (rung T.1's first drum run: 7.4e-4 low at eps 1.5e-3).  A node's force (on s_k, the
            # wound length unchanged) does not carry it.
            Nq = N.copy()
            for k, d in gc["drum"].items():
                ew = c["eps_w"][k]
                Nq[d["j"]] += EA * ew * ew / 2.0
                U += EA * (d["wound"] / (1.0 + ew)) * ew * ew / 2.0
            Qc += -(P[:, None] * gc["G"]).sum(0) + (Nq[:, None] * dL0).sum(0)
            Kqq -= Gh.T @ (kk[:, None] * Gh)
            Kqs -= Gh.T @ dPds
            U += float(np.sum(np.where(eps > 0, EA * L0 * eps * eps / 2.0, 0.0)))
            for (j, ba, A, bb, B, u, L, _) in gc["spans"]:
                F3[ba.i] += P[j] * u
                F3[bb.i] -= P[j] * u
            segs.append({"P": P, "dPdq": dPdq, "dPds": dPds, "N": N, "eps": eps, "L0": L0, "D": D,
                         "ell": ell, "sn": sn})
        Qe, dQv, Qm, dQq = self._q_ext(q1, v1, t1, poses)
        Kqq[np.diag_indices(nq)] += dQq
        # stops
        g = np.zeros(self.nstop)
        Jg = np.zeros((self.nstop, nq))
        for i, st in enumerate(self.stops):
            g[i], Jg[i], _, _ = self._stop_gap(st, poses)
        # joint friction: a slide's bound mu x its reaction across its axis plus its drag (N); a
        # hinge's its drag plus mu x radius x the reaction along its axis (a thrust bearing, N m)
        Jf = np.zeros((self.nfr, nq))
        Nf = np.zeros(self.nfr)
        for i, (b, p, mu, drag, rad) in enumerate(self.fric):
            Jf[i, b.dof] = 1.0
            if p is not None and p.dof >= 0:
                Jf[i, p.dof] = -float(b.axis @ p.axis) if p.kind == "slide" else 0.0
            Nf[i] = drag
            if mu > 0:
                if b.kind != "slide":
                    # a hinge's thrust bearing: its normal force lagged a step - the axial pull the
                    # cords put on the body at the last committed step (THRUST_LAG's reason)
                    Nf[i] += mu * rad * self._thrust.get(b.i, 0.0)
                    continue
                Ftot = F3[b.i] + b.mass * self.g
                for ld in self.scene.scenario.loads:
                    if ld["body"] == b.name:
                        Ftot = Ftot + self._load(ld, t1)
                ax = Ftot @ b.axis
                Nf[i] += mu * float(np.linalg.norm(Ftot - ax * b.axis))
        Qtot = Qc + Qe + Qm + Jg.T @ lam + Jf.T @ ff
        return {"geo": geo, "segs": segs, "Qc": Qc, "Kqq": Kqq, "Kqs": Kqs, "Qe": Qe, "Qm": Qm, "dQv": dQv,
                "g": g, "Jg": Jg, "Jf": Jf, "Nf": Nf, "Qtot": Qtot, "U": U, "F3": F3}

    def _system(self, x, ctx):
        """Residual R and Jacobian J of a step's unknowns x = (v_free, s,
        lam, f); every row in N (or N m)."""
        free, h = ctx["free"], ctx["h"]
        nf, ns, nst, nfr = len(free), self.ns, self.nstop, self.nfr
        v1 = ctx["vp"].copy()
        v1[free] = x[:nf]
        q1 = ctx["q0"] + h * v1
        q1[ctx["presi"]] = ctx["qp"]
        s1 = x[nf:nf + ns]
        lam = x[nf + ns:nf + ns + nst]
        ff = x[nf + ns + nst:]
        ev = self._evaluate(q1, v1, s1, lam, ff, h, ctx["t1"])
        n = nf + ns + nst + nfr
        R = np.zeros(n)
        J = np.zeros((n, n))
        m = self.m
        # momentum rows
        R[:nf] = m[free] * (v1[free] - ctx["v0"][free]) / h - ev["Qtot"][free]
        Kv = -h * ev["Kqq"]                       # d(-Q)/dv = -h dQ/dq
        J[:nf, :nf] = np.diag(m[free] / h) + Kv[np.ix_(free, free)] - np.diag(ev["dQv"][free])
        J[:nf, nf:nf + ns] = -ev["Kqs"][free]
        J[:nf, nf + ns:nf + ns + nst] = -ev["Jg"][:, free].T
        J[:nf, nf + ns + nst:] = -ev["Jf"][:, free].T
        # node rows (capstan stick / slide), scaled by 1 / gamma into N
        r0 = nf
        ev["node"] = []
        for c, sg in zip(self.cables, ev["segs"]):
            P, dPdq, dPds = sg["P"], sg["dPdq"], sg["dPds"]
            th = ev["geo"]["cables"][self.cables.index(c)]["theta"]
            for k in range(1, c["K"]):
                i = c["sidx"][k - 1]
                row = r0 + i
                gam = min(sg["L0"][k - 1], sg["L0"][k]) / c["EA"]
                e = math.exp(c["nodes"][k]["mu"] * th[k])
                ds = s1[i] - self.s[i]
                # the node's drag (NODE_DRAG) on its slide rate: a sliding node holds
                # P[k-1] - e P[k] = drag (ds > 0) or P[k] - e P[k-1] = -drag (ds < 0)
                cd = NODE_DRAG / h
                a = P[k - 1] - e * P[k] - cd * ds
                b = P[k] - e * P[k - 1] + cd * ds
                da_q = dPdq[k - 1] - e * dPdq[k]
                db_q = dPdq[k] - e * dPdq[k - 1]
                da_s = dPds[k - 1] - e * dPds[k]
                db_s = dPds[k] - e * dPds[k - 1]
                da_s[i] -= cd
                db_s[i] += cd
                if P[k - 1] <= 0 and P[k] <= 0:
                    R[row] = ds / gam
                    J[row, nf + i] = 1.0 / gam
                    ev["node"].append(0)
                    continue
                A1 = ds + gam * a > 0
                A2 = -ds + gam * b > 0
                R[row] = (ds - max(0.0, ds + gam * a) + max(0.0, -ds + gam * b)) / gam
                dsrow = np.zeros(ns)
                dsrow[i] = 1.0
                dq = np.zeros(self.nq)
                drow = dsrow.copy()
                if A1:
                    drow = drow - (dsrow + gam * da_s)
                    dq = dq - gam * da_q
                if A2:
                    drow = drow + (-dsrow + gam * db_s)
                    dq = dq + gam * db_q
                J[row, nf:nf + ns] = drow / gam
                J[row, :nf] = h * dq[free] / gam
                ev["node"].append(1 if A1 else (-1 if A2 else 0))
        # stop rows: min(g, gamma_g lam) = 0, in N
        r0 = nf + ns
        gref = ctx["gref"]                        # GAP_HOLD: a seated stop holds its roundoff gap
        for i in range(nst):
            gam = h * h / max(self.m.max(), 1e-12)
            if ev["g"][i] - gref[i] < gam * lam[i]:
                R[r0 + i] = (ev["g"][i] - gref[i]) / gam
                J[r0 + i, :nf] = h * ev["Jg"][i, free] / gam
            else:
                R[r0 + i] = lam[i]
                J[r0 + i, nf + ns + i] = 1.0
        # slide friction rows: f = clip(f - k v_rel, -N, N)
        r0 = nf + ns + nst
        for i in range(nfr):
            b = self.fric[i][0]
            kf = max(b.gmass, 1e-12) / h
            vr = float(ev["Jf"][i] @ v1)
            tr = ff[i] - kf * vr
            Nmax = ev["Nf"][i]
            if not np.any(ev["Jf"][i, free]):
                # the joint held (prescribed, or the no-back's hold): its motion is given, so its
                # friction does no work and enters no free row - zero, not undetermined (rung 5.2)
                R[r0 + i] = ff[i]
                J[r0 + i, nf + ns + nst + i] = 1.0
            elif abs(tr) <= Nmax:
                R[r0 + i] = kf * vr
                J[r0 + i, :nf] = kf * ev["Jf"][i, free]
            else:
                R[r0 + i] = ff[i] - math.copysign(Nmax, tr)
                J[r0 + i, nf + ns + nst + i] = 1.0
        ev.update(v1=v1, q1=q1, s1=s1, lam=lam, ff=ff)
        return R, J, ev

    # -- stepping ---------------------------------------------------------------------------------
    def _solve(self, h):
        """One step of h: (the evaluation at its end, its context), or (None,
        ctx) when Newton fails.  The no-back's hold while a motor's duty is
        0: a two-way no-back holds its joint; a one-way no-back (rung 5.2)
        lets it turn the way it frees - the step is solved with the joint
        free, and again held if the joint then turned the other way (a
        ratchet: the hold is decided each step, as a stop's contact is)."""
        t1 = self.t + h
        off = {i: w for i, w in self.noback.items() if self._duty(self.motor[i], t1) == 0.0}
        hold = {i for i, w in off.items() if w == 0}
        ev, ctx = self._solve_held(h, hold)
        if ev is not None:
            back = {i for i, w in off.items() if w != 0 and ev["v1"][i] * w < 0.0}
            if back:
                ev, ctx = self._solve_held(h, hold | back)
        return ev, ctx

    def _solve_held(self, h, hold):
        t1 = self.t + h
        presi = sorted({i for i in self.pres if not self._released(i, t1)} | hold)
        free = np.array([i for i in range(self.nq) if i not in presi], int)
        presi = np.array(presi, int)
        qp = np.array([self.pres[i](t1) if i in self.pres else self.q[i] for i in presi])
        vp = np.zeros(self.nq)
        vp[presi] = (qp - self.q[presi]) / h
        g0 = self.last["g"]
        ctx = {"free": free, "h": h, "t1": t1, "q0": self.q, "v0": self.v, "vp": vp, "presi": presi, "qp": qp,
               "gref": np.where(np.abs(g0) <= GAP_HOLD, g0, 0.0)}
        # The predictor: the last step's rates carried on (velocity at its acceleration, every node
        # sliding at its rate, the stop and friction forces as they were).  A node sliding steadily
        # then starts in its sliding state; from rest (v = v0, ds = 0) the semi-smooth Newton
        # thrashed between stick and the two slides, ~6 iterations a step (rung T.1's tackle).
        r = h / self._h_last if self._h_last else 0.0
        x = np.r_[self.v[free] + r * self._dv[free], self.s + r * self._ds, self.lam, self.ff]
        R, J, ev = self._system(x, ctx)
        for it in range(self.newton_max):
            self.newton_iters += 1
            if (float(np.abs(R).max()) if len(R) else 0.0) < self.newton_tol:
                return ev, ctx
            dx = _newton_dir(J, R)
            # backtracking on the residual's size (semi-smooth: full steps mostly); the accepted
            # trial's evaluation is the next iteration's
            merit = float(R @ R)
            al = 1.0
            for _ in range(12):
                xn = x + al * dx
                try:
                    Rn, Jn, evn = self._system(xn, ctx)
                    if float(Rn @ Rn) < merit or al < 1e-3:
                        break
                except TendonError:
                    Rn = None
                al *= 0.5
            if Rn is None:
                return None, ctx
            x, R, J, ev = xn, Rn, Jn, evn
        return None, ctx

    def step(self, h=None, depth=0):
        """One step of h (default the scene's), halved on a Newton failure."""
        h = self.h if h is None else h
        ev, ctx = None, None
        try:
            ev, ctx = self._solve(h)
        except TendonError:
            ev = None
        if ev is None:
            if depth >= HALVINGS:
                raise TendonError(f"t = {self.t:.6g} s: the step does not converge at h = {h:.3g} s")
            self.halvings += 1
            self.step(h / 2, depth + 1)
            self.step(h / 2, depth + 1)
            return
        self._commit(ev, ctx, h)

    def _commit(self, ev, ctx, h):
        q0 = self.q
        dq = ev["q1"] - q0
        # energy accounts (the step's end values times its increments)
        drive = self.m * (ev["v1"] - self.v) / h - ev["Qtot"]       # the prescribed coordinates' drive force
        presi = ctx["presi"]
        self.E["in"] += float(drive[presi] @ dq[presi]) + float((ev["Qe"] + ev["Qm"]) @ dq)
        for c, sg in zip(self.cables, ev["segs"]):
            K = c["K"]
            for k in range(1, K):
                i = c["sidx"][k - 1]
                Fk = sg["N"][k - 1] - sg["N"][k]
                self.E["node"] += Fk * (ev["s1"][i] - self.s[i])
            ci = self.cables.index(c)
            self.E["damp"] += float(np.sum(sg["D"] * sg["L0"] * (sg["eps"] - self.eps_prev[ci])))
        if self.nfr:
            self.E["slide"] += float(-(ev["ff"] * (ev["Jf"] @ dq)).sum())
        self.drive_force = np.where(np.isin(np.arange(self.nq), presi), drive, 0.0)
        for i in self.motor:
            self.drive_force[i] = ev["Qm"][i] if i not in presi else drive[i]
        self._dv, self._ds, self._h_last = ev["v1"] - self.v, ev["s1"] - self.s, h
        self.q, self.v, self.s = ev["q1"], ev["v1"], ev["s1"]
        self.lam, self.ff = ev["lam"], ev["ff"]
        self._set_thrust(ev)
        self.eps_prev = [sg["eps"].copy() for sg in ev["segs"]]
        self._commit_refs(ev["geo"])
        self.t += h
        self.steps += 1
        self.last = ev

    def _set_thrust(self, ev):
        """Each hinge thrust bearing's normal force for the next step: the
        axial component of the cords', gravity's and the loads' force on the
        body (THRUST_LAG)."""
        for b, p, mu, drag, rad in self.fric:
            if mu > 0 and b.kind != "slide":
                F = ev["F3"][b.i] + b.mass * self.g
                for ld in self.scene.scenario.loads:
                    if ld["body"] == b.name:
                        F = F + self._load(ld, self.t)
                self._thrust[b.i] = abs(float(F @ b.axis))

    def advance(self, t_end):
        """Steps of h to t_end (the last one shortened to land on it)."""
        while self.t < t_end - 1e-12 * max(1.0, t_end):
            self.step(min(self.h, t_end - self.t))

    # -- reading ----------------------------------------------------------------------------------
    def kinetic(self):
        return float(0.5 * np.sum(self.m * self.v * self.v))

    def energy(self):
        """The accounts so far: in (drives, gravity, loads), dissipated at
        the nodes, in the cords' damping, at the slides; kinetic, elastic;
        and the balance in - (kinetic + elastic - their start) - dissipated."""
        k, u = self.kinetic(), self.last["U"]
        diss = self.E["node"] + self.E["damp"] + self.E["slide"]
        return dict(self.E, kinetic=k, elastic=u, start=self.E0,
                    balance=self.E["in"] - (k + u - self.E0) - diss)

    def tstate(self):
        """This instant's tendon arrays (flat, fixed order: tendon_meta())."""
        ev = self.last
        T = np.concatenate([sg["P"] for sg in ev["segs"]])
        ell = np.concatenate([sg["ell"] for sg in ev["segs"]])
        L0 = np.concatenate([sg["L0"] for sg in ev["segs"]])
        th = np.concatenate([gc["theta"] for gc in ev["geo"]["cables"]])
        wound = [gc["drum"][k]["wound"] for gc in ev["geo"]["cables"] for k in sorted(gc["drum"])]
        e = self.energy()
        return {"t": self.t, "q": self.q.copy(), "v": self.v.copy(), "s": self.s.copy(),
                "slide": self.s - self.s_lay, "tension": T, "length": ell, "rest": L0, "theta": th,
                "wound": np.array(wound, float), "drive": getattr(self, "drive_force", np.zeros(self.nq)).copy(),
                "stop_force": self.lam.copy(), "stop_gap": ev["g"].copy(), "friction": self.ff.copy(),
                "energy": np.array([e[k] for k in ENERGY_KEYS])}

    def tendon_meta(self):
        segs, nodes, drums = [], [], []
        for c in self.cables:
            for j in range(c["K"]):
                segs.append(f"{c['name']}:{j}")
            for k, n in enumerate(c["nodes"]):
                nodes.append(f"{c['name']}:{k}:{n['type']}:{n['b'].name}")
                if n["type"] == "drum":
                    drums.append(f"{c['name']}:{k}")
        return {"dofs": [b.name for b in self.dofs], "segments": segs, "nodes": nodes, "drums": drums,
                "inner_nodes": [f"{c['name']}:{k}" for c in self.cables for k in range(1, c["K"])],
                "stops": [s["name"] for s in self.stops], "friction": [f"{b.name}|{p.name if p is not None else ''}" for b, p, *_ in self.fric],
                "energy": list(ENERGY_KEYS), "step": self.h}

    def seg_index(self, cable, j):
        n = 0
        for c in self.cables:
            if c["name"] == cable:
                return n + j
            n += c["K"]
        raise KeyError(cable)

    def state(self):
        """A frame in trajectory.py's format: the bodies' poses, each
        route's points as its particles with the segment tension on each
        piece."""
        ev = self.last
        poses = ev["geo"]["poses"]
        nb = len(self.bodies)
        X = np.zeros((nb, 3))
        Q = np.zeros((nb, 4))
        V = np.zeros((nb, 3))
        W = np.zeros((nb, 3))
        ang = np.zeros(nb)
        mt = np.zeros(nb)
        for b in self.bodies:
            R, p = poses[b.i]
            X[b.i] = p + R @ b.com
            Q[b.i] = b.q0
            if b.dof >= 0:
                if b.kind == "slide":
                    V[b.i] = self.v[b.dof] * b.axis
                else:
                    a, th = b.axis, self.q[b.dof]
                    Q[b.i] = _quat_mul(np.r_[a * math.sin(th / 2), math.cos(th / 2)], b.q0)
                    W[b.i] = self.v[b.dof] * a
                    V[b.i] = np.cross(W[b.i], X[b.i] - b.p0)
                    ang[b.i] = th
                    mt[b.i] = getattr(self, "drive_force", np.zeros(self.nq))[b.dof]
        x, ten = [], []
        for c, gc, sg in zip(self.cables, ev["geo"]["cables"], ev["segs"]):
            x.append(gc["pts"])
            tt = sg["P"][gc["pseg"]]
            tt[-1] = 0.0
            ten.append(tt)
        x = np.concatenate(x)
        n = len(x)
        return {"t": self.t, "X": X, "Q": Q, "V": V, "W": W, "angle": ang, "x": x, "tension": np.concatenate(ten),
                "ctype": np.zeros(n, np.int32), "cbody": np.full(n, -1, np.int32), "reaction": np.zeros((n, 3)),
                "bb_depth_end": np.zeros(0), "motor_torque": mt, "motor_current": np.full(nb, np.nan)}

    def traj_meta(self):
        cabs, start = [], 0
        for c, gc in zip(self.cables, self.last["geo"]["cables"]):
            n = len(gc["pts"])
            sl = c["s_lay"]
            s = [float(sl[min(int(j), c["K"])]) for j in gc["pseg"]]
            cabs.append({"name": c["name"], "start": start, "end": start + n, "s": s})
            start += n
        return {"bodies": [b.name for b in self.bodies], "cables": cabs, "samples": 0, "substep": self.h,
                "scene": self.scene.path, "mode": "tendon"}


ENERGY_KEYS = ("in", "node", "damp", "slide", "kinetic", "elastic", "start", "balance")


# -- route validity -----------------------------------------------------------------------------
class RouteMonitor:
    """The tendon mode's route events, edge-triggered, at every frame
    (module docstring): route_through_body, route_unwrap, route_fold,
    cable_overload, joint_past_stop."""

    def __init__(self, sol):
        self.sol = sol
        self.events = []
        self.active = set()
        self.worst = {}
        self.mq = {}
        self.t_route = None
        self.route_checks = 0
        self.cpu = 0.0                # s of CPU spent in the span checks
        if sol.route_check:
            import trimesh
            from .proximity import MeshQuery
            for b in sol.bodies:
                if b.mesh is not None and os.path.exists(b.mesh):
                    tm = trimesh.load(b.mesh, force="mesh")
                    self.mq[b.name] = MeshQuery(np.asarray(tm.vertices, float), np.asarray(tm.faces, np.int64),
                                                name=b.name)         # the body's own frame

    def _fire(self, key, on, t, monitor, cable=None, body=None, detail=None):
        if on and key not in self.active:
            self.events.append(Event(t=t, monitor=monitor, cable=cable, body=body, detail=detail or {}))
        if on:
            self.active.add(key)
        else:
            self.active.discard(key)

    def check(self, last=False):
        """This frame's events (the new ones).  The spans against the meshes
        (_through) every settings.route_interval s of the run (every frame
        by default), at its first frame and, with `last`, its last."""
        sol = self.sol
        ev, t = sol.last, sol.t
        geo = ev["geo"]
        new0 = len(self.events)
        for c, gc, sg in zip(sol.cables, geo["cables"], ev["segs"]):
            nm = c["name"]
            for k, n in enumerate(c["nodes"]):
                w = gc["W"][k]
                if n["type"] == "wrap":
                    bad = w["dth"] < 0 or w["inside"]
                    self._fire(("unwrap", nm, k), bad, t, "route_unwrap", nm, n["b"].name,
                               {"node": k, "wrap_deg": math.degrees(w["dth"]), "inside": bool(w["inside"])})
                elif n["type"] == "drum":
                    wound = gc["drum"][k]["wound"]
                    # past its anchor: a winding whose anchor is cut at its take-off (mk2's hub,
                    # collapsed: wound 0) sits at it to the tangent points' own convergence
                    bad = wound < -TANGENT_TOL or w["inside"]
                    self._fire(("unwrap", nm, k), bad, t, "route_unwrap", nm, n["b"].name,
                               {"node": k, "wound": wound, "inside": bool(w["inside"])})
                elif n["type"] == "via":
                    if "normal" in w:
                        ci, co = float(w["ui"] @ w["normal"]), float(w["uo"] @ w["normal"])
                        bad = ci <= 0 or co <= 0
                        det = {"node": k, "in_deg": math.degrees(math.acos(max(-1, min(1, ci)))),
                               "out_deg": math.degrees(math.acos(max(-1, min(1, co))))}
                    else:
                        bad = w["bend"] > math.pi - FOLD_MARGIN
                        det = {"node": k, "bend_deg": math.degrees(w["bend"])}
                    self._fire(("fold", nm, k), bad, t, "route_fold", nm, n["b"].name, det)
            if c["break"] is not None:
                lim = float(c["break"]) / c["sf"]
                for j, T in enumerate(sg["P"]):
                    self._fire(("over", nm, j), T > lim, t, "cable_overload", nm, None,
                               {"segment": j, "tension": float(T), "limit": lim})
        for i, st in enumerate(sol.stops):
            g = float(ev["g"][i])
            self._fire(("stop", i), g < -STOP_PAST, t, "joint_past_stop", None, st["b"].name,
                       {"stop": st["name"], "gap": g})
        if self.mq and (self.t_route is None or t >= self.t_route + self.sol.route_interval - 1e-12 or last):
            t0 = time.process_time()
            self._through(t, geo)
            self.cpu += time.process_time() - t0
            self.t_route = t
            self.route_checks += 1
        return self.events[new0:]

    def _through(self, t, geo):
        """Every span against every body's mesh, in the body's frame.

        How (rung T.2; T.1 sampled every span at half a cord radius and
        classed each sample by mq.signed_distance, whose far points fall
        back to a ray to infinity - 12 s a frame on r4's 51 spans and 0.3 M
        face meshes): the span's crossings with the mesh (segment_hits_
        chunked) split it into intervals; its start is classed once
        (_inside: the nearest face's side, a ray only when no face is
        within ROUTE_REACH) and the intervals alternate from it.  The runs
        at its ends on that body are dropped (as before: a span leaving a
        hole starts in its own body's resin only as far as its node), and
        each interval left inside is sampled at half a cord radius for its
        depth - the distance to the nearest face, or 'more than 4 cord
        radii' (inf, the event's threshold far exceeded) where none is
        that near."""
        from .design import segment_hits_chunked
        sol = self.sol
        rows = []                     # (cable, segment, A, B, body a, body b, radius)
        for c, gc in zip(sol.cables, geo["cables"]):
            for (j, ba, A, bb, B, u, L, _) in gc["spans"]:
                rows.append((c["name"], j, A, B, ba.name, bb.name, c["r"]))
        if not rows:
            return
        P0 = np.array([r[2] for r in rows])
        P1 = np.array([r[3] for r in rows])
        found = {}
        for b in sol.bodies:
            mq = self.mq.get(b.name)
            if mq is None:
                continue
            R, p = geo["poses"][b.i]
            A, B = (P0 - p) @ R, (P1 - p) @ R           # into the body's frame
            lo, hi = mq.bbox
            rad = max(r[6] for r in rows)
            near = np.nonzero(np.all((np.minimum(A, B) <= hi + rad) & (np.maximum(A, B) >= lo - rad), axis=1))[0]
            if not len(near):
                continue
            si, fi, tt = segment_hits_chunked(mq, A[near], B[near])
            start_in = self._inside(mq, A[near])
            for m, i in enumerate(near):
                cn, j, _, _, na, nb, r = rows[i]
                ts = np.unique(np.round(tt[si == m], 15))        # a crossing on a shared edge counted once
                # the intervals [f0, f1] of the span inside, by parity from its start
                edges = np.r_[0.0, ts, 1.0]
                ins = [(edges[q], edges[q + 1]) for q in range(len(edges) - 1) if (q % 2 == 0) == bool(start_in[m])]
                if not ins:
                    continue
                # the runs at its own ends in this body: the first interval if it starts at 0
                # and the span starts on this body, the last if it ends at 1 and ends on it
                if na == b.name and ins and ins[0][0] == 0.0:
                    ins = ins[1:]
                if nb == b.name and ins and ins[-1][1] == 1.0:
                    ins = ins[:-1]
                if not ins:
                    continue
                L = float(np.linalg.norm(B[i] - A[i]))
                depth = -1e300
                for f0, f1 in ins:
                    ns = max(2, int(math.ceil((f1 - f0) * L / (0.5 * r))) + 1)
                    f = np.linspace(f0, f1, ns)[1:-1] if ns > 2 else np.array([0.5 * (f0 + f1)])
                    X = A[i] + f[:, None] * (B[i] - A[i])
                    sd = mq.query(X, 4.0 * r)[0]
                    # no face within the reach (or only a "big" one past it: _inside): deeper
                    # than 4 cord radii, the threshold far exceeded
                    ok = np.isfinite(sd) & (np.abs(sd) <= 4.0 * r)
                    depth = max(depth, float(np.max(np.where(ok, -sd, np.inf))))
                key = (cn, j, b.name)
                found[key] = max(found.get(key, -1e300), depth)
                self.worst[key] = max(self.worst.get(key, -1e300), depth)
                if depth > ROUTE_CLEARANCE_RADII * r:
                    self._fire(("through",) + key, True, t, "route_through_body", cn, b.name,
                               {"segment": j, "depth": depth, "clearance": ROUTE_CLEARANCE_RADII * r})
        # clear the ones that no longer go through
        for k in [k for k in self.active if k[0] == "through"]:
            if found.get(k[1:], -1.0) <= ROUTE_CLEARANCE_RADII * self._radius(k[1]):
                self.active.discard(k)

    @staticmethod
    def _inside(mq, P):
        """Whether each point is inside the mesh: the side of its nearest
        face where one is within ROUTE_REACH, a ray (mq.contains) where
        none is."""
        from .design import segment_hits_chunked
        sd = mq.query(P, ROUTE_REACH)[0]
        # a face beyond the reach is no answer: MeshQuery's candidates take a "big" face (a
        # long sliver, rung 5.1's coarse meshes) by its box, so a point can get a face that
        # is not its nearest and the side of the wrong one (mk2's chains in the bulkhead's
        # bore, 4 - 6 mm from its resin, read inside it)
        near = np.isfinite(sd) & (np.abs(sd) <= ROUTE_REACH)
        out = near & (sd < 0)
        far = np.nonzero(~near)[0]
        if len(far):
            # mq.contains' ray (its skewed +x direction), cut where it leaves the mesh's box
            # and in short pieces (segment_hits_chunked): its crossings are all the mesh has
            d = np.array([1.0, 1.234567e-3, 2.345678e-3])
            d /= np.linalg.norm(d)
            lo, hi = mq.bbox
            Q = P[far] + d * (float(np.linalg.norm(hi - lo)) + 1e-3)
            si, _, tt = segment_hits_chunked(mq, P[far], Q)
            for m, i in enumerate(far):
                out[i] = len(np.unique(np.round(tt[si == m], 15))) % 2 == 1
        return out

    def _radius(self, cable):
        return next(c["r"] for c in self.sol.cables if c["name"] == cable)


# -- the runner ---------------------------------------------------------------------------------
def run_tendon(sc, out, duration=None, title=None, quiet=True, rep=None, t0=None, step=None):
    """Run a tendon scene into the folder `out` (run.run's mode 'tendon'):
    trajectory.npz, tendon.npz, events.csv, summary.md.  Returns run.run's
    dict plus "solver"."""
    from .check import design_events
    from .monitors import write_events_csv, write_summary
    from .trajectory import Trajectory
    t0 = time.time() if t0 is None else t0
    os.makedirs(out, exist_ok=True)
    name = title or f"Involve tendon run: {os.path.basename(sc.path) if sc.path else 'scene'}"
    sol = TendonSolver(sc, step=step)
    mon = RouteMonitor(sol)
    events = list(design_events(rep))
    T = float(duration if duration is not None else sc.scenario.duration)
    dt_out = 1.0 / float(sc.scenario.output_rate)
    nfr = int(round(T / dt_out))
    traj = Trajectory(dict(sol.traj_meta(), output_rate=sc.scenario.output_rate, duration=T))
    tarr = {k: [] for k in ("t", "q", "v", "s", "slide", "tension", "length", "rest", "theta", "wound", "drive",
                            "stop_force", "stop_gap", "friction", "energy")}

    def frame(last=False):
        events.extend(mon.check(last=last))
        traj.add(sol.state())
        ts = sol.tstate()
        for k in tarr:
            tarr[k].append(ts[k])
    frame()
    err = None
    try:
        for f in range(1, nfr + 1):
            sol.advance(f * dt_out)
            frame(last=f == nfr)
            if not quiet and f % 50 == 0:
                print(f"t = {sol.t:.4f} s, {len(events)} events", flush=True)
    except Exception as e:          # written, then re-raised
        err = e
    tr_path = traj.save(os.path.join(out, "trajectory.npz"))
    meta = dict(sol.tendon_meta(), tendon=TENDON_VERSION, scene=sc.path)
    np.savez_compressed(os.path.join(out, "tendon.npz"), meta=np.array(json.dumps(meta)),
                        **{k: np.asarray(v, float) for k, v in tarr.items()})
    wall = time.time() - t0
    write_events_csv(events, os.path.join(out, "events.csv"))
    e = sol.energy()
    notes = [f"scene: {sc.path}", f"route checks: {mon.route_checks} ({mon.cpu:.1f} s CPU)",
             f"mode tendon: {sol.steps} steps of {sol.h:g} s ({sol.halvings} halved), "
             f"{sol.newton_iters} Newton iterations, {len(traj)} frames", f"wall time {wall:.1f} s",
             "energy (J): " + ", ".join(f"{k} {e[k]:.6g}" for k in ENERGY_KEYS)]
    for key, d in sorted(mon.worst.items()):
        notes.append(f"route {key[0]} segment {key[1]} in {key[2]}: deepest {d * 1e3:.4g} mm")
    if rep is not None:
        notes += rep.notes()
    if err is not None:
        notes.append(f"ABORTED at t = {sol.t:.6f} s: {type(err).__name__}: {err}")
    write_summary(events, os.path.join(out, "summary.md"), title=name, notes=notes)
    if err is not None:
        raise err
    return {"refused": False, "events": events, "trajectory": tr_path, "frames": len(traj), "substeps": sol.steps,
            "wall": wall, "solver": sol, "tendon": os.path.join(out, "tendon.npz"), "route_cpu": mon.cpu,
            "route_checks": mon.route_checks}


def load_tendon(path):
    """tendon.npz -> (meta, {name: array})."""
    with np.load(path, allow_pickle=False) as z:
        meta = json.loads(str(z["meta"]))
        return meta, {k: z[k] for k in z.files if k != "meta"}
