"""The solver: implicit cables, XPBD-style rigid bodies, Coulomb contact.

Why cables are not plain XPBD (found on the test ladder, rung 0.2): XPBD
projects the axial constraint implicitly but leaves a cord's *transverse*
motion explicit, and a light cord under tension T carries transverse waves at
sqrt(T / mass-per-length) - about 850 m/s for Spectra at 35 N, which at 0.3 mm
spacing would need sub-microsecond substeps.  So every cable is integrated by
a theta-method (trapezoidal at theta = 0.5, implicit Euler at 1) linearised
once per substep, whose system matrix carries both the axial stiffness
EA/l and the geometric stiffness T/l.  That matrix is block-tridiagonal
(3x3 blocks) along the cable and is solved exactly, one cable per thread.
Contacts and pins enter that solve as constrained directions (a projector per
particle), so a particle on a surface stays on it implicitly; its reaction
force comes out of the solve and sets the Coulomb limit for stick/slip, which
is what makes the capstan effect emerge.

Damping in the cable solve (rung 1.1): stiffness-proportional, beta, on the
axial stiffness against the rate of stretch, and on the geometric stiffness
against the rate of BENDING only - a segment's relative velocity less the
rigid turn its neighbours share (their turning rate, averaged over the last
two substeps).  Applied to the whole relative velocity it damped a segment's
turning, a drag on any cord running round a curve.  A constrained direction's
velocity after the solve is its mean over the substep (u / dt), not the
theta-method's end velocity, which alternates sign for a particle held on a
surface.

One substep:

1. Bodies predict (velocities take gravity, loads, the motor and the cable
   forces from the last substep; poses integrate; the angular update is a
   midpoint step with the gyroscopic term).
2. Cables: assemble, then the friction iteration (rung 1.2): constrain,
   solve, update the contact states - `friction_iterations` times - then
   constrain, solve and apply.  Each particle's state is free / fixed /
   pinned / in contact (stick or slip); fixed particles land on their
   target (moved by a `motion` table if they have one); contact particles
   are constrained to their surface point's motion (normal only when
   slipping, on the tangent plane at the theta-point of the substep so the
   reaction does not lag the slide).  Each update reads the trial solve's
   reactions: a contact the surface would have to pull is released, a stuck
   one whose tangential reaction exceeds mu N slips with friction mu N
   along that reaction, a slipping one whose slide stopped or reversed
   sticks, and a slipping one's friction takes the trial's N (capped at
   the normal load the cord's own tensions and weight can make, because a
   slack segment's linearised stiffness puts pushes into the reaction).  The
   iteration is warm-started from the last substep (states, friction
   directions and forces), so a steady slide is already its fixed point.
   Sliding friction enters the right-hand side per pass, not the assembly.
   A particle's friction coefficient is scaled for the turn it makes, so its
   point contact holds the capstan's e^(mu delta) for its turn delta, not a
   point's larger (1 + mu tan(delta/2)) / (1 - mu tan(delta/2)) (rung 1.3).
   A scene with no friction anywhere solves once.
3. Contact refresh: every particle is queried against every nearby body's
   mesh (float32, in the body's own frame).  A free particle that will reach
   a surface within the next substep becomes a contact before it crosses
   (speculative entry); one already inside is pushed out.  New contacts
   stick, or slip if the pair is frictionless (mu = 0 never sticks); a
   contact whose final reaction pulls is released.

Cables in frictional contact need theta = 1 (rung 1.2): the trapezoidal rule
is unstable under the stick / slip / free switching of contact particles
(blow-up within milliseconds at theta = 0.5, 0.6 and 0.75), implicit Euler
is not.  Frictionless contact (rung 1.1) and free cords run at 0.5.
4. Body-body contacts: sampled surface points against the other meshes.
   The normal corrections are applied sequentially in a fixed order
   (Gauss-Seidel, `iterations` sweeps: a Jacobi average loses most of a
   resting face's support), each sample's impulse accumulated.  Friction is
   then solved once per body pair as a contact patch: the pair's summed
   normal impulse, its impulse-weighted centroid and mean normal; the
   relative tangential motion at the centroid is cancelled up to mu x the
   sum, and twist about the normal up to mu x sum x the mean lever arm.
   Per-sample friction, clamped by each sample's own share of the load,
   blurred the stick/slip threshold by sample order (rung 0.4).
5. Forces on bodies from cables: minus the reaction on every attached or
   touching particle, summed per body in fixed order (deterministic).
6. Velocities from the pose change.

Positions are float64 throughout; only the mesh queries are float32, in
frames small enough for that to be far inside the precision target.  The
float32 query only picks the face; distance, normal and closest point are
recomputed in float64 (face_distance), with a guard for points over a seam
between coplanar faces, where the float32 pick can be the neighbour.  Where
the closest point is an edge or a vertex, inside / outside is decided by
that feature's angle-weighted pseudo-normal (precomputed per face,
pseudo_normals), not by the picked face's normal, which is wrong on the far
side of a sharp edge (rung 1.3).

Known error, not corrected (rung 1.3): the system is linearised once per
substep, so a segment that TURNS through alpha in a substep ends L alpha^2 / 2
longer than the solve allowed for (|d + du| = L + n.du + |du_perp|^2 / 2L),
and the next substep reads that length as tension, EA alpha^2 / 2.  A cord
sliding round a curve of radius R turns each segment by v dt / R per
substep; relaxed lopsidedly (the cord flows one way) it is a drag.  On a
20 mm pulley it is nothing; over a plate's edge, which the cord's centre
wraps at the cord's radius (0.5 mm), 0.7 % of the tension at 0.05 m/s and
0.1 ms, growing as (v dt / R)^2.  Putting the turning stretch back into the
right-hand side from each trial solve (a modified Newton step) took it to
0.2 % but diverged on a slack, flailing start (rung 1.2's 540 deg wrap blew
up within 10 ms), and taken from the start-of-substep velocity (explicit) it
blew up a cord pulled over an edge at 0.1 m/s.  Rung 1.4 (0.44 m/s over a
lip) needs it solved; see INVOLVE-GOAL.md, known limitations.
"""

import math

import numpy as np
import trimesh

from . import gpu
from .scene import Scene, piecewise

wp = gpu.warp()
DEVICE = gpu.device()

K_FIXED, K_FREE, K_SLIDE, K_HINGE, K_DRIVEN = 0, 1, 2, 3, 4
KIND_CODE = {"fixed": K_FIXED, "free": K_FREE, "slide": K_SLIDE, "hinge": K_HINGE, "driven": K_DRIVEN}
C_FREE, C_FIXED, C_PIN, C_STICK, C_SLIP = 0, 1, 2, 3, 4
CHUNKS = 128

f64 = wp.float64
vec3d = wp.vec3d
mat33d = wp.mat33d


# ---------------------------------------------------------------------------
# Warp functions
# ---------------------------------------------------------------------------
@wp.func
def to_f32(v: vec3d):
    return wp.vec3(wp.float32(v[0]), wp.float32(v[1]), wp.float32(v[2]))


@wp.func
def to_f64(v: wp.vec3):
    return vec3d(f64(v[0]), f64(v[1]), f64(v[2]))


@wp.func
def body_point(X: vec3d, Q: wp.quatd, local: vec3d):
    return X + wp.quat_rotate(Q, local)


@wp.func
def body_local(X: vec3d, Q: wp.quatd, p: vec3d):
    return wp.quat_rotate_inv(Q, p - X)


@wp.func
def inv_inertia_world(Q: wp.quatd, invI: mat33d):
    R = wp.quat_to_matrix(Q)
    return R * invI * wp.transpose(R)


@wp.func
def identity3():
    return mat33d(f64(1.0), f64(0.0), f64(0.0), f64(0.0), f64(1.0), f64(0.0), f64(0.0), f64(0.0), f64(1.0))


@wp.func
def zero3():
    return mat33d(f64(0.0), f64(0.0), f64(0.0), f64(0.0), f64(0.0), f64(0.0), f64(0.0), f64(0.0), f64(0.0))


@wp.func
def rot_exp(Q: wp.quatd, w: vec3d, dt: f64):
    """Rotate Q by angular velocity w over dt (exact for constant w)."""
    a = wp.length(w) * dt
    if a < f64(1e-14):
        return Q
    return wp.quat_from_axis_angle(w / wp.length(w), a) * Q


@wp.func
def closest_point_triangle(p: vec3d, a: vec3d, b: vec3d, c: vec3d):
    """Ericson, Real-Time Collision Detection 5.1.5, in float64.  Returns the
    closest point and the feature it lies on: 0 the face's interior, 1 2 3
    the vertices a b c, 4 5 6 the edges ab ac bc (face_distance signs by the
    feature's pseudo-normal; rung 1.3)."""
    ab = b - a
    ac = c - a
    ap = p - a
    d1 = wp.dot(ab, ap)
    d2 = wp.dot(ac, ap)
    if d1 <= f64(0.0) and d2 <= f64(0.0):
        return a, 1
    bp = p - b
    d3 = wp.dot(ab, bp)
    d4 = wp.dot(ac, bp)
    if d3 >= f64(0.0) and d4 <= d3:
        return b, 2
    vc = d1 * d4 - d3 * d2
    if vc <= f64(0.0) and d1 >= f64(0.0) and d3 <= f64(0.0):
        return a + ab * (d1 / (d1 - d3)), 4
    cp = p - c
    d5 = wp.dot(ab, cp)
    d6 = wp.dot(ac, cp)
    if d6 >= f64(0.0) and d5 <= d6:
        return c, 3
    vb = d5 * d2 - d1 * d6
    if vb <= f64(0.0) and d2 >= f64(0.0) and d6 <= f64(0.0):
        return a + ac * (d2 / (d2 - d6)), 5
    va = d3 * d6 - d5 * d4
    if va <= f64(0.0) and (d4 - d3) >= f64(0.0) and (d5 - d6) >= f64(0.0):
        return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6))), 6
    denom = f64(1.0) / (va + vb + vc)
    return a + ab * (vb * denom) + ac * (vc * denom), 0


@wp.func
def face_distance(pl: vec3d, b: int, face: int,
                  mverts: wp.array(dtype=vec3d), mfaces: wp.array(dtype=int),
                  vert_off: wp.array(dtype=int), face_off: wp.array(dtype=int),
                  fpn: wp.array(dtype=vec3d)):
    """Signed distance (float64) from a body-frame point to one face of the
    body's mesh, with the outward unit direction from the closest point.  The
    float32 mesh query only chooses the face; a particle on a 0.5 m body
    penetrates by tens of nanometres per substep, below float32 there."""
    gf = face_off[b] + face
    vo = vert_off[b]
    a = mverts[vo + mfaces[3 * gf]]
    bb = mverts[vo + mfaces[3 * gf + 1]]
    cc = mverts[vo + mfaces[3 * gf + 2]]
    n = wp.normalize(wp.cross(bb - a, cc - a))
    c, feat = closest_point_triangle(pl, a, bb, cc)
    # Seam guard (rung 0.4).  The float32 query's barycentrics carry an error
    # of ~1e-7 of the face's size, so a point over the seam between two
    # coplanar triangles (a block's centre on a plane's diagonal) may get
    # the neighbouring face.  Its float64 closest point then lies on the
    # shared edge, and the direction (p - c) / |p - c| - at 1e-7 m depth, of
    # the same order as that miss - points anywhere: normals of
    # [-0.31, 0.31, 0.90] were seen, which inflated a resting face's summed
    # normal impulse by 2.9 % and with it the friction limit.  When the
    # point's projection onto the face's plane is within the query's error of
    # the triangle, the true closest face is a coplanar neighbour (or this
    # one): use the plane's distance and normal.  The tolerance scales with
    # the face, so on a convex edge it changes a distance by at most 1e-6 of
    # the face's size.
    hp = wp.dot(pl - a, n)
    pp = pl - n * hp
    tol = f64(1e-6) * wp.max(wp.length(bb - a), wp.max(wp.length(cc - a), wp.length(cc - bb)))
    if wp.length(pp - c) <= tol:
        return hp, n, pp
    d = pl - c
    dist = wp.length(d)
    # The sign: inside or outside.  Where the closest point is the face's
    # interior, the face's normal decides.  Where it is an edge or a vertex,
    # that face's normal is not enough (rung 1.3): a cord over a plate's
    # 90 deg edge has its centre a radius from the edge, and a particle just
    # past the edge on the wall's side lies BEHIND the top face's plane while
    # outside the solid.  The float32 pick may name either face of the edge
    # (both have the same closest point), and naming the top face called the
    # particle a cord diameter deep and pushed it out through the edge - to
    # its mirror image on the plate's top face, inside the cord's own
    # wrap; the cord jammed at 30 kN.  The sign there comes from the
    # feature's angle-weighted pseudo-normal (Baerentzen & Aanaes 2005: the
    # sum of the edge's two face normals; at a vertex, the incident face
    # normals weighted by their angles at it), which is exact for any point
    # of a watertight mesh whose closest point is that feature.
    sn = n
    if feat > 0:
        sn = fpn[6 * gf + feat - 1]
    sgn = f64(1.0)
    if wp.dot(d, sn) < f64(0.0):
        sgn = f64(-1.0)
    dirn = n
    if dist > f64(1e-12):
        dirn = d * (sgn / dist)
    return sgn * dist, dirn, c


@wp.func
def generalized_inv_mass(kind: int, inv_m: f64, invIw: mat33d, axis: vec3d, r: vec3d, n: vec3d):
    """1 / effective mass of a body for a unit impulse along n at r from its com."""
    if kind == K_FREE:
        rn = wp.cross(r, n)
        return inv_m + wp.dot(rn, invIw * rn)
    if kind == K_SLIDE:
        an = wp.dot(axis, n)
        return an * an * inv_m
    if kind == K_HINGE:
        rn = wp.cross(r, n)
        ia = wp.dot(axis, invIw * axis)
        c = wp.dot(rn, axis)
        return c * c * ia
    return f64(0.0)


@wp.func
def apply_body_impulse(kind: int, inv_m: f64, invIw: mat33d, axis: vec3d, r: vec3d, p: vec3d,
                       X: vec3d, Q: wp.quatd, ang: f64, Q0: wp.quatd):
    """Pose after a positional impulse p (mass x length) at r.  Returns
    (X, Q, angle)."""
    if kind == K_FREE:
        X = X + p * inv_m
        dth = invIw * wp.cross(r, p)
        Q = rot_exp(Q, dth, f64(1.0))
    elif kind == K_SLIDE:
        X = X + axis * (wp.dot(axis, p) * inv_m)
    elif kind == K_HINGE:
        da = wp.dot(wp.cross(r, p), axis) * wp.dot(axis, invIw * axis)
        ang = ang + da
        Q = wp.quat_from_axis_angle(axis, ang) * Q0
    return X, Q, ang


# ---------------------------------------------------------------------------
# Cables: implicit theta-method, block tridiagonal
# ---------------------------------------------------------------------------
@wp.kernel
def k_cable_seg_omega(x: wp.array(dtype=vec3d), v: wp.array(dtype=vec3d), cable_of: wp.array(dtype=int),
                      c_end: wp.array(dtype=int), seg_w: wp.array(dtype=vec3d), seg_w_prev: wp.array(dtype=vec3d),
                      seg_w_ref: wp.array(dtype=vec3d)):
    """Each segment's rate of turning, d x (v[i+1] - v[i]) / |d|^2, at the
    start of the substep, and the reference the bending-rate damping in
    k_cable_assemble uses: its mean with the previous substep's.  Why the
    mean: the reference is explicit, the damped velocity implicit, and for
    the mode that zig-zags in space AND alternates every substep (the
    stiffest transverse mode, which the trapezoidal rule leaves neutral) a
    one-substep-old reference equals minus the old velocity, i.e. the new
    one, and the damping cancelled exactly: the cord blew up within 0.1 s of
    sliding at 0.5 mm spacing.  Averaged over two substeps that mode's
    reference vanishes, while a steady turn's is unchanged to O(dt)."""
    i = wp.tid()
    w = vec3d()
    if i < c_end[cable_of[i]] - 1:
        d = x[i + 1] - x[i]
        w = wp.cross(d, v[i + 1] - v[i]) / wp.dot(d, d)
    seg_w_ref[i] = (w + seg_w_prev[i]) * f64(0.5)
    seg_w_prev[i] = w
    seg_w[i] = w


@wp.func
def neighbour_turn(j: int, first: int, last: int, seg_w: wp.array(dtype=vec3d)):
    """The mean turning rate of segment j's neighbours (j-1, j+1) within
    the cable; a segment with none uses its own (no bending to damp)."""
    s = vec3d()
    k = f64(0.0)
    if j > first:
        s = s + seg_w[j - 1]
        k = k + f64(1.0)
    if j + 1 < last:
        s = s + seg_w[j + 1]
        k = k + f64(1.0)
    if k == f64(0.0):
        return seg_w[j]
    return s / k


@wp.kernel
def k_cable_assemble(x: wp.array(dtype=vec3d), v: wp.array(dtype=vec3d), mass: wp.array(dtype=f64),
                     cable_of: wp.array(dtype=int), c_start: wp.array(dtype=int), c_end: wp.array(dtype=int),
                     l0: wp.array(dtype=f64), EA: wp.array(dtype=f64),
                     seg_w: wp.array(dtype=vec3d),
                     g: vec3d, dt: f64, theta: f64, beta: f64,
                     D: wp.array(dtype=mat33d), U: wp.array(dtype=mat33d), rhs: wp.array(dtype=vec3d),
                     tension: wp.array(dtype=f64), n_seg: wp.array(dtype=vec3d)):
    """Per particle: its diagonal block, its super-diagonal block (segment to
    the next particle) and its right-hand side, for the system
    (M + (dt beta + theta^2 dt^2) K) dv
        = dt F - theta dt^2 K v - dt beta (Ka v + Kg (v - v_turn)),
    K = Ka + Kg the axial and geometric stiffness, v_turn the part of a
    segment's relative velocity that is the rigid turning its neighbours
    share.

    Why the damping is split (rung 1.1).  Stiffness-proportional damping on
    the axial part damps the rate of stretch: material damping, objective.
    On the geometric part, applied to the whole relative velocity, it also
    damped the rate at which a taut segment TURNS, which no material does:
    a cord running round a pulley turns every segment as it goes, and that
    was a drag of T x (wrap angle) x beta v / R - 0.15 % of the tension per
    m/s on a 20 mm pulley, as if the pulley had friction.  The transverse
    damping cannot simply go: the trapezoidal rule leaves the stiff
    transverse modes (omega dt ~ 7 at 1 mm, 1 N) undamped and the cord blew
    up within 0.15 s of sliding; damping only the increment dv was stable
    but let them ring at 0.4 % of the tension.  So it damps BENDING rate:
    each segment's relative velocity less (mean turning rate of its two
    neighbours) x the segment.  A cord turning uniformly round a curve has
    no bending rate and feels nothing; a zig-zag mode, whose neighbours turn
    the other way, is damped twice over.  The neighbours' rates are taken at
    the start of the substep (explicit), so the matrix stays tridiagonal."""
    i = wp.tid()
    c = cable_of[i]
    first = c_start[c]
    last = c_end[c] - 1
    I3 = identity3()
    F = g * mass[i]                     # (sliding friction enters per iteration, in k_cable_constrain)
    Kd = zero3()
    Kv = vec3d()
    cs = theta * theta * dt * dt
    cv = theta * dt * dt
    cb = dt * beta
    # segment ahead (i, i+1)
    if i < last:
        d = x[i + 1] - x[i]
        L = wp.length(d)
        n = d / L
        n_seg[i] = n
        eps = L / l0[i] - f64(1.0)
        T = f64(0.0)
        if eps > f64(0.0):
            T = EA[i] * eps
        # The Jacobian keeps the axial stiffness even when the segment is
        # slack (the force is one-sided, the matrix is not): a chain that
        # starts exactly at rest length would otherwise see no stiffness at
        # all, overshoot, and chatter between taut and slack.
        Ka = wp.outer(n, n) * (EA[i] / l0[i])
        Kg = (I3 - wp.outer(n, n)) * (T / L)
        K = Ka + Kg
        tension[i] = T
        F = F + n * T
        Kd = Kd + K * (cs + cb)
        # v[i] - v[i+1] for a rigid turn at w is -(w x d)
        vturn = -wp.cross(neighbour_turn(i, first, last, seg_w), d)
        Kv = Kv + (K * cv + Ka * cb) * (v[i] - v[i + 1]) + Kg * ((v[i] - v[i + 1] - vturn) * cb)
        U[i] = -K * (cs + cb)
    else:
        tension[i] = f64(0.0)
        n_seg[i] = vec3d()
        U[i] = zero3()
    # segment behind (i-1, i)
    if i > first:
        d2 = x[i] - x[i - 1]
        L2 = wp.length(d2)
        n2 = d2 / L2
        eps2 = L2 / l0[i - 1] - f64(1.0)
        T2 = f64(0.0)
        if eps2 > f64(0.0):
            T2 = EA[i - 1] * eps2
        Ka2 = wp.outer(n2, n2) * (EA[i - 1] / l0[i - 1])
        Kg2 = (I3 - wp.outer(n2, n2)) * (T2 / L2)
        K2 = Ka2 + Kg2
        F = F - n2 * T2
        Kd = Kd + K2 * (cs + cb)
        vturn2 = wp.cross(neighbour_turn(i - 1, first, last, seg_w), d2)
        Kv = Kv + (K2 * cv + Ka2 * cb) * (v[i] - v[i - 1]) + Kg2 * ((v[i] - v[i - 1] - vturn2) * cb)
    D[i] = I3 * mass[i] + Kd
    rhs[i] = F * dt - Kv


@wp.func
def projector(t: int, n: vec3d):
    I3 = identity3()
    if t == C_SLIP:
        return I3 - wp.outer(n, n)
    if t != C_FREE:
        return zero3()
    return I3


@wp.func
def sel_normal(t: int, i: int, cnormal: wp.array(dtype=vec3d), cn_slip: wp.array(dtype=vec3d)):
    """The constraint normal a particle uses in its current state: a slipping
    particle's is the tangent plane's at the theta-point of its slide
    (k_cable_known), a stuck one's the surface normal at its stuck point."""
    if t == C_SLIP:
        return cn_slip[i]
    return cnormal[i]


@wp.func
def sel_known(t: int, i: int, dv_known: wp.array(dtype=vec3d), dv_slip: wp.array(dtype=vec3d)):
    if t == C_SLIP:
        return dv_slip[i]
    return dv_known[i]


@wp.kernel
def k_cable_constrain(cable_of: wp.array(dtype=int), c_start: wp.array(dtype=int), c_end: wp.array(dtype=int),
                      ctype: wp.array(dtype=int), cnormal: wp.array(dtype=vec3d), dv_known: wp.array(dtype=vec3d),
                      cn_slip: wp.array(dtype=vec3d), dv_slip: wp.array(dtype=vec3d),
                      fric_force: wp.array(dtype=vec3d), dt: f64,
                      D: wp.array(dtype=mat33d), U: wp.array(dtype=mat33d), rhs: wp.array(dtype=vec3d),
                      Dp: wp.array(dtype=mat33d), Up: wp.array(dtype=mat33d), bp: wp.array(dtype=vec3d),
                      cn_used: wp.array(dtype=vec3d)):
    """Apply each particle's projector P (free: I; stick/pin/fixed: 0; slip:
    tangent plane): solve P A P dv' = P (b - A (I-P) dv_known), dv = P dv'
    + (I-P) dv_known.  A slipping particle's sliding friction (fric_force,
    set by k_friction_update) is added to its right-hand side here, not in
    the assembly, because the friction iteration changes it, and the states,
    between solves of the same substep."""
    i = wp.tid()
    c = cable_of[i]
    first = c_start[c]
    last = c_end[c] - 1
    I3 = identity3()
    t = ctype[i]
    ni = sel_normal(t, i, cnormal, cn_slip)
    cn_used[i] = ni
    P = projector(t, ni)
    ki = sel_known(t, i, dv_known, dv_slip)
    b = rhs[i] - D[i] * ((I3 - P) * ki)
    if t == C_SLIP:
        b = b + fric_force[i] * dt
    if i < last:
        tn = ctype[i + 1]
        Pn = projector(tn, sel_normal(tn, i + 1, cnormal, cn_slip))
        b = b - U[i] * ((I3 - Pn) * sel_known(tn, i + 1, dv_known, dv_slip))
        Up[i] = P * U[i] * Pn
    else:
        Up[i] = zero3()
    if i > first:
        tm = ctype[i - 1]
        Pm = projector(tm, sel_normal(tm, i - 1, cnormal, cn_slip))
        b = b - wp.transpose(U[i - 1]) * ((I3 - Pm) * sel_known(tm, i - 1, dv_known, dv_slip))
    Dp[i] = P * D[i] * P + (I3 - P)
    bp[i] = P * b + (I3 - P) * ki


@wp.kernel
def k_cable_solve(c_start: wp.array(dtype=int), c_end: wp.array(dtype=int),
                  Dp: wp.array(dtype=mat33d), Up: wp.array(dtype=mat33d), bp: wp.array(dtype=vec3d),
                  Di: wp.array(dtype=mat33d), y: wp.array(dtype=vec3d), dv: wp.array(dtype=vec3d)):
    """Block Thomas, one cable per thread.  Symmetric: the sub-diagonal block
    of row i is Up[i-1]^T."""
    c = wp.tid()
    p0 = c_start[c]
    p1 = c_end[c]
    Di[p0] = wp.inverse(Dp[p0])
    y[p0] = Di[p0] * bp[p0]
    for i in range(p0 + 1, p1):
        Lm = wp.transpose(Up[i - 1])
        S = Dp[i] - Lm * (Di[i - 1] * Up[i - 1])
        Di[i] = wp.inverse(S)
        y[i] = Di[i] * (bp[i] - Lm * y[i - 1])
    dv[p1 - 1] = y[p1 - 1]
    for k in range(1, p1 - p0):
        j = p1 - 1 - k
        dv[j] = y[j] - Di[j] * (Up[j] * dv[j + 1])


@wp.func
def row_residual(i: int, first: int, last: int, D: wp.array(dtype=mat33d), U: wp.array(dtype=mat33d),
                 rhs: wp.array(dtype=vec3d), dv: wp.array(dtype=vec3d)):
    r = D[i] * dv[i] - rhs[i]
    if i < last:
        r = r + U[i] * dv[i + 1]
    if i > first:
        r = r + wp.transpose(U[i - 1]) * dv[i - 1]
    return r


@wp.kernel
def k_cable_apply(x: wp.array(dtype=vec3d), xp: wp.array(dtype=vec3d), v: wp.array(dtype=vec3d),
                  cable_of: wp.array(dtype=int), c_start: wp.array(dtype=int), c_end: wp.array(dtype=int),
                  D: wp.array(dtype=mat33d), U: wp.array(dtype=mat33d), rhs: wp.array(dtype=vec3d),
                  dv: wp.array(dtype=vec3d), ctype: wp.array(dtype=int), cnormal: wp.array(dtype=vec3d),
                  fric_force: wp.array(dtype=vec3d),
                  dt: f64, theta: f64, decay: f64, reaction: wp.array(dtype=vec3d)):
    i = wp.tid()
    c = cable_of[i]
    first = c_start[c]
    last = c_end[c] - 1
    # reaction force on a constrained particle: the residual of its
    # unconstrained row, less the sliding friction (which the row's
    # right-hand side did not carry; k_cable_constrain added it), so that
    # `reaction` is the constraint force alone
    r = row_residual(i, first, last, D, U, rhs, dv)
    if ctype[i] == C_SLIP:
        r = r - fric_force[i] * dt
    if ctype[i] == C_FREE:
        reaction[i] = vec3d()
    else:
        reaction[i] = r / dt
    xp[i] = x[i]
    x[i] = x[i] + (v[i] + dv[i] * theta) * dt
    # Constrained directions (all three for fixed / pinned / stuck, the
    # normal for slipping) land exactly where k_cable_known put them, so
    # their velocity is the mean over the substep, v + theta dv = u / dt,
    # not the theta-method's end velocity v + dv = 2 u / dt - v (at theta =
    # 0.5): that one alternates sign every substep for a particle resting on
    # a surface or starting to move with a pulled end, and through K v in
    # its neighbours' rows it pumped energy into the cord until a cable over
    # a cylinder blew up within 20 ms (rung 1.1; no level-0 rung has a cable
    # touching a body).  Free directions keep the theta-method's update.
    I3 = identity3()
    P = projector(ctype[i], cnormal[i])
    v[i] = P * (v[i] + dv[i]) * decay + (I3 - P) * (v[i] + dv[i] * theta)


@wp.kernel
def k_cable_known(x: wp.array(dtype=vec3d), v: wp.array(dtype=vec3d), ctype: wp.array(dtype=int),
                  cbody: wp.array(dtype=int), clocal: wp.array(dtype=vec3d), cnormal_local: wp.array(dtype=vec3d),
                  X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                  Xp: wp.array(dtype=vec3d), Qp: wp.array(dtype=wp.quatd), ftarget: wp.array(dtype=vec3d),
                  rad: wp.array(dtype=f64), mesh: wp.array(dtype=wp.uint64),
                  mverts: wp.array(dtype=vec3d), mfaces: wp.array(dtype=int),
                  vert_off: wp.array(dtype=int), face_off: wp.array(dtype=int), fpn: wp.array(dtype=vec3d), margin: f64,
                  dt: f64, theta: f64, dv_known: wp.array(dtype=vec3d), cnormal: wp.array(dtype=vec3d),
                  dv_slip: wp.array(dtype=vec3d), cn_slip: wp.array(dtype=vec3d)):
    """The velocity change every constrained particle must make this substep
    so that it lands where it must: pinned/stuck particles on their body
    point; slipping ones on the (moving) surface, normal direction only;
    fixed ones on their world target (their start, or where a `motion`
    table has moved it by the end of this substep).

    A slipping particle's plane is the surface's tangent plane at the point
    it passes at the theta-point of the substep (its start in the body's
    start pose blended with its free prediction in the body's end pose),
    not where it started (rung 1.1).  The reaction acts along that plane's
    normal; taken from the start point, it lags the slide by v dt / R on a
    curve of radius R, and its tangential part, summed over a wrap whose
    normal forces add to T x (wrap angle), is a drag of T x angle x
    theta v dt / R: 0.24 % of the tension per 0.1 m/s on a 20 mm pulley at
    0.1 ms, which a frictionless pulley must not have.  At the theta-point
    the lag cancels to first order.  The particle then ends a second-order
    distance off the surface, which the contact refresh projects away."""
    i = wp.tid()
    t = ctype[i]
    dv_known[i] = vec3d()
    dv_slip[i] = vec3d()
    if t == C_FREE:
        return
    u = vec3d()
    if t == C_FIXED:
        u = ftarget[i] - x[i]
    else:
        b = cbody[i]
        pw = body_point(X[b], Q[b], clocal[i])
        n = wp.quat_rotate(Q[b], cnormal_local[i])
        u = pw - x[i]
        cnormal[i] = n
        # A contact particle gets both targets: the stuck one above and the
        # slipping one here, because the friction iteration may move it
        # between the two states within this substep (k_friction_update).
        if t == C_STICK or t == C_SLIP:
            ns = n
            ps = pw
            pl0 = body_local(Xp[b], Qp[b], x[i])
            pl1 = body_local(X[b], Q[b], x[i] + v[i] * dt)
            pm = pl0 * (f64(1.0) - theta) + pl1 * theta
            q = wp.mesh_query_point_sign_normal(mesh[b], to_f32(pm), wp.float32(rad[i] + margin))
            if q.result:
                sd, dirn, cl = face_distance(pm, b, q.face, mverts, mfaces, vert_off, face_off, fpn)
                ns = wp.quat_rotate(Q[b], dirn)
                ps = body_point(X[b], Q[b], cl + dirn * rad[i])
            cn_slip[i] = ns
            dv_slip[i] = (ns * (wp.dot(ps - x[i], ns)) / dt - v[i]) / theta
    dv_known[i] = (u / dt - v[i]) / theta


@wp.kernel
def k_friction_update(x: wp.array(dtype=vec3d), v: wp.array(dtype=vec3d), dv: wp.array(dtype=vec3d),
                      cable_of: wp.array(dtype=int), c_start: wp.array(dtype=int), c_end: wp.array(dtype=int),
                      D: wp.array(dtype=mat33d), U: wp.array(dtype=mat33d), rhs: wp.array(dtype=vec3d),
                      ctype: wp.array(dtype=int), cbody: wp.array(dtype=int), clocal: wp.array(dtype=vec3d),
                      cn_used: wp.array(dtype=vec3d), cnormal: wp.array(dtype=vec3d),
                      ctang: wp.array(dtype=vec3d), fric_force: wp.array(dtype=vec3d), cflag: wp.array(dtype=int),
                      X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                      Xp: wp.array(dtype=vec3d), Qp: wp.array(dtype=wp.quatd),
                      pmat: wp.array(dtype=int), bmat: wp.array(dtype=int), mu_table: wp.array2d(dtype=f64),
                      tension: wp.array(dtype=f64), n_seg: wp.array(dtype=vec3d), mass: wp.array(dtype=f64), g: vec3d,
                      dt: f64, theta: f64):
    """One pass of the Coulomb friction iteration (rung 1.2), between two
    solves of the same substep.  From the trial solve: each contact
    particle's constraint force R (the residual of its row, less its sliding
    friction), its normal part N and tangential part Rt.

    - N <= 0 (stuck or slipping): the surface would have to pull; the
      particle is released now.  Released, if the next trial carries it back
      through the surface, it is held along the normal only (see below).
    - Stuck, |Rt| > mu N: it slips; sliding friction mu N along Rt (the
      force that would have held it, so it can slow the slide but never
      reverse it); the slide is expected along -Rt (ctang).
    - Slipping: if its slide this substep, relative to the body under it,
      has stopped or turned back against ctang, the friction overshot and it
      sticks (at its start-of-substep point).  Otherwise friction is mu N
      against ctang, N this trial's, ctang re-projected onto this trial's
      tangent plane.

    Why inside the substep (found on rung 1.2): decided once per substep
    from the last substep's reaction, sliding friction mu N dt is a large
    impulse against a 1e-6 kg particle; it ran backwards, re-stuck with a
    reversed reaction, slipped the other way, and a cord wrapped on a
    cylinder with friction blew up within 10 ms.  Iterated, a substep's
    states and friction forces agree with its solve.

    Convergence.  N is the previous pass's (a fixed-point iteration): round a
    wrap, friction moves tension and tension sets N, so the passes converge
    like a Picard iteration of dT/ds = mu T kappa.  Started cold each
    substep (everything tried stuck), the slip front had to spread from the
    pulled end pass by pass, and four passes left particles stuck that
    should slide: a 180 deg wrap at mu = 0.3 held 2x - 4x e^(mu theta),
    and twelve passes were needed for 1e-4.  So the iteration starts WARM:
    states, friction directions and forces carry over from the last
    substep, and a steady slide is already the fixed point.  Why ctang is
    re-projected every pass: carried over unchanged, a particle's friction
    direction stayed the world direction it first slipped in while the
    particle travelled round the cylinder, and the ratio drifted 4 % high
    over a 180 deg wrap.  Why not the slide's own direction: on a slack
    cord a particle is free across the cord, its slide there is noise, and
    friction along it drove it off along the cylinder's axis at 0.5 m/s."""
    i = wp.tid()
    t = ctype[i]
    b = cbody[i]
    if b < 0:
        return
    if t == C_FREE:
        # Released earlier in this iteration.  If this solve carries it back
        # through the surface (the plane of its stuck point), the surface
        # holds it again - but only along the normal, without friction, and
        # for the rest of the substep (cflag).  Why not stuck: holding it
        # tangentially is what made the surface pull (N < 0) in the first
        # place, and stick / release then alternated pass by pass.  A fixed
        # pass count ends on either; ending stuck, the particle at the
        # pulled tangent point - which peels off the facet it is sliding
        # down while the free run below it swings in and out by a micron -
        # stayed pinned every substep, and the pulled run's tension climbed
        # without limit (rung 1.2: 640 N against a 1 N hold).  N there is
        # nearly zero, so leaving out its friction for a substep loses
        # nothing measurable.
        xe = x[i] + (v[i] + dv[i] * theta) * dt
        pw = body_point(X[b], Q[b], clocal[i])
        if wp.dot(xe - pw, cnormal[i]) < f64(0.0):
            ctype[i] = C_SLIP
            cflag[i] = 1
            fric_force[i] = vec3d()
        return
    if t != C_STICK and t != C_SLIP:
        return
    if cflag[i] != 0:
        return
    mu = mu_table[pmat[i], bmat[b]]
    c = cable_of[i]
    r = row_residual(i, c_start[c], c_end[c] - 1, D, U, rhs, dv)
    if t == C_SLIP:
        r = r - fric_force[i] * dt
    R = r / dt
    n = cn_used[i]
    N = wp.dot(R, n)
    if N <= f64(0.0):
        # The surface would have to pull: the particle leaves it, here, not
        # a substep later.  Left to the contact refresh, a particle at a
        # tangent point (where the leaving run is within nanometres of the
        # surface) was released and at once re-captured by speculative
        # entry, stuck, and held the pulled run against a reaction pointing
        # INTO the cylinder: 640 N on a 1 N hold (rung 1.2).
        ctype[i] = C_FREE
        fric_force[i] = vec3d()
        return
    if mu <= f64(0.0):
        return
    # The normal load friction is taken from: the reaction, but never more
    # than the cord can press with - its two segments' tensions (start of
    # substep) and its weight, resolved on the normal.  In a steady wrap
    # the two agree (N = T x turn); they part where the cord is slack.  A
    # slack segment keeps its axial stiffness in the linearised solve (see
    # k_cable_assemble), so a slack chain can push within a substep, and a
    # stuck particle's reaction then carries that push: N of 1 N where the
    # cord carried 0.07 N, friction mu N on a microgram particle, a 3.5 N
    # spike next substep, and a slack 540 deg wrap blew up within 2 ms
    # (rung 1.2).
    Fc = g * mass[i]
    if i < c_end[c] - 1:
        Fc = Fc + n_seg[i] * tension[i]
    if i > c_start[c]:
        Fc = Fc - n_seg[i - 1] * tension[i - 1]
    N = wp.min(N, wp.max(-wp.dot(Fc, n), f64(0.0)))
    # The friction coefficient a particle stands in for (rung 1.3).  A
    # particle is a point contact where the cord turns by delta between its
    # two segments; Coulomb's law at a point, friction mu N with N =
    # (T1 + T2) sin(delta / 2) along the bisector, holds a tension ratio of
    # (1 + mu tan(delta/2)) / (1 - mu tan(delta/2)) - more than the capstan's
    # e^(mu delta) for the length of cord the particle stands for, by
    # mu (1 + mu^2) delta^3 / 12 per particle.  On rung 1.2's 20 mm cylinder
    # at 1 mm spacing (delta = 0.05 rad) that is 1e-5; on a plate's edge,
    # which the cord's centre wraps at the cord's own radius, delta is the
    # spacing over the radius - 0.5 rad at r / 2 - and a 60 deg bend at
    # mu = 0.3 held 0.8 % over e^(mu theta).  So the point contact is given
    # mu_d = tanh(mu delta / 2) / tan(delta / 2), with which its ratio is
    # exactly e^(mu delta): the cord's own wrap over the turn the particle
    # makes, at any spacing.  (delta -> 0: mu_d -> mu.)
    if i > c_start[c] and i < c_end[c] - 1:
        cd = wp.clamp(wp.dot(n_seg[i - 1], n_seg[i]), f64(-1.0), f64(1.0))
        hd = f64(0.5) * wp.acos(cd)
        if hd > f64(1e-6):
            mu = wp.tanh(mu * hd) / wp.tan(hd)
    if t == C_STICK:
        Rt = R - n * N
        rl = wp.length(Rt)
        if rl > mu * N:
            ctype[i] = C_SLIP
            ctang[i] = -Rt / rl
            fric_force[i] = Rt * (mu * N / rl)
        return
    # slipping: its displacement over the substep (the mean velocity) less
    # the motion of the body's material point under it
    u = (v[i] + dv[i] * theta) * dt
    ub = body_point(X[b], Q[b], clocal[i]) - body_point(Xp[b], Qp[b], clocal[i])
    ut = u - ub
    ut = ut - n * wp.dot(ut, n)
    if wp.dot(ut, ctang[i]) <= f64(0.0):
        ctype[i] = C_STICK
        fric_force[i] = vec3d()
        return
    d = ctang[i] - n * wp.dot(ctang[i], n)
    dl = wp.length(d)
    if dl > f64(0.0):
        d = d / dl
    ctang[i] = d
    fric_force[i] = -d * (mu * wp.max(N, f64(0.0)))


@wp.kernel
def k_friction_begin(cflag: wp.array(dtype=int)):
    """Start of a substep's friction iteration: clear the 'held along the
    normal only' marks of the last one (k_friction_update).  Everything else
    carries over: the iteration is warm-started."""
    cflag[wp.tid()] = 0


@wp.kernel
def k_set_moving(idx: wp.array(dtype=int), pos: wp.array(dtype=vec3d), ftarget: wp.array(dtype=vec3d)):
    """Moved fixed particles: where each must be at the end of this substep."""
    k = wp.tid()
    ftarget[idx[k]] = pos[k]


@wp.kernel
def k_particle_contacts(x: wp.array(dtype=vec3d), xp: wp.array(dtype=vec3d), v: wp.array(dtype=vec3d),
                        dt: f64, Xp: wp.array(dtype=vec3d), Qp: wp.array(dtype=wp.quatd),
                        rad: wp.array(dtype=f64), pmat: wp.array(dtype=int),
                        ctype: wp.array(dtype=int), cbody: wp.array(dtype=int), clocal: wp.array(dtype=vec3d),
                        cnormal_local: wp.array(dtype=vec3d), cnormal: wp.array(dtype=vec3d), cN: wp.array(dtype=f64),
                        ctang: wp.array(dtype=vec3d), fric_force: wp.array(dtype=vec3d), reaction: wp.array(dtype=vec3d),
                        contact_depth: wp.array(dtype=f64),
                        nb: int, X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                        mesh: wp.array(dtype=wp.uint64), bound: wp.array(dtype=f64), bmat: wp.array(dtype=int),
                        mverts: wp.array(dtype=vec3d), mfaces: wp.array(dtype=int),
                        vert_off: wp.array(dtype=int), face_off: wp.array(dtype=int), fpn: wp.array(dtype=vec3d),
                        mu_table: wp.array2d(dtype=f64), margin: f64, release_margin: f64):
    """After the cable solve: refresh every particle's contact.  A particle in
    contact: read its reaction; a pull away from the surface releases it
    (stick and slip were settled inside the substep by k_friction_update;
    a slipping particle keeps its friction force as the next substep's first
    guess).  Then re-query the mesh so stick/slip particles carry the surface point
    and normal under them, and free particles inside a body are pushed out
    and start sticking."""
    i = wp.tid()
    t = ctype[i]
    contact_depth[i] = f64(0.0)
    if t == C_FIXED or t == C_PIN:
        return
    r = rad[i]
    if t == C_STICK or t == C_SLIP:
        # Stick / slip was decided by the friction iteration inside the
        # substep (k_friction_update); here only release, from the final
        # reaction: a surface that pulls the particle in lets it go.
        b0 = cbody[i]
        n0 = cnormal[i]
        R = reaction[i]
        N = wp.dot(R, n0)                 # > 0: the surface pushes the particle out
        mu = mu_table[pmat[i], bmat[b0]]
        if N <= f64(0.0):
            t = C_FREE
        elif mu <= f64(0.0):
            # Frictionless: nothing holds the particle tangentially, ever.
            # Without this a particle that touches sticks for its first
            # substep and re-sticks whenever its slide pauses, and each stuck
            # substep carries a tangential reaction that a frictionless
            # surface cannot (rung 1.1: tension equal both sides of a pulley).
            t = C_SLIP
            ctang[i] = vec3d()
        cN[i] = N
    if t != C_SLIP:
        fric_force[i] = vec3d()
    best = int(-1)
    best_depth = f64(-1.0e30)
    best_n = vec3d()
    best_land = vec3d()
    for b in range(nb):
        if mesh[b] == wp.uint64(0):
            continue
        if wp.length(x[i] - X[b]) > bound[b] + r + margin:
            continue
        pl = body_local(X[b], Q[b], x[i])
        q = wp.mesh_query_point_sign_normal(mesh[b], to_f32(pl), wp.float32(r + margin))
        if not q.result:
            continue
        sd, dirn, cl = face_distance(pl, b, q.face, mverts, mfaces, vert_off, face_off, fpn)
        depth = r - sd
        if depth > best_depth:
            best_depth = depth
            best = b
            best_n = wp.quat_rotate(Q[b], dirn)
            best_land = cl + dirn * r
    if best < 0:
        ctype[i] = C_FREE
        cbody[i] = -1
        return
    if t == C_FREE:
        if best_depth > f64(0.0):
            x[i] = x[i] + best_n * best_depth
            contact_depth[i] = best_depth
            t = C_STICK
            if mu_table[pmat[i], bmat[best]] <= f64(0.0):
                t = C_SLIP                # frictionless: see above
            ctang[i] = vec3d()
            cN[i] = f64(0.0)
        else:
            # Speculative entry (rung 1.1): a free particle that will reach
            # the surface within the next substep, at its velocity relative
            # to the body, becomes a contact now, before it crosses, landing
            # point the surface point under it.  The next implicit solve then
            # stops its approach with a reaction its neighbours share.  The
            # alternative - let it cross, then push it out by the depth - is
            # a position jump that no force accounts for: at the tangent
            # point of a wrap it lengthened the segment to the wrapped
            # neighbour by depth x sin(turn per particle), a 0.2 N kick on a
            # 1 N cord at every entry, which rang through the cable as
            # 1e-3 tension noise.  The push-out stays for particles that are
            # already inside (the start, or faster than one substep allows).
            pl = body_local(X[best], Q[best], x[i])
            vb = (x[i] - body_point(Xp[best], Qp[best], pl)) / dt
            approach = -wp.dot(v[i] - vb, best_n) * dt
            if best_depth + approach <= f64(0.0):
                ctype[i] = C_FREE
                cbody[i] = -1
                return
            t = C_STICK
            if mu_table[pmat[i], bmat[best]] <= f64(0.0):
                t = C_SLIP
            ctang[i] = vec3d()
            cN[i] = f64(0.0)
            ctype[i] = t
            cbody[i] = best
            cnormal[i] = best_n
            cnormal_local[i] = wp.quat_rotate_inv(Q[best], best_n)
            clocal[i] = best_land
            return
    else:
        if best_depth < -release_margin:
            ctype[i] = C_FREE
            cbody[i] = -1
            return
        if best_depth > f64(0.0):
            contact_depth[i] = best_depth
        x[i] = x[i] + best_n * best_depth
    ctype[i] = t
    cbody[i] = best
    cnormal[i] = best_n
    cnormal_local[i] = wp.quat_rotate_inv(Q[best], best_n)
    clocal[i] = body_local(X[best], Q[best], x[i])


@wp.kernel
def k_particle_body_forces(x: wp.array(dtype=vec3d), ctype: wp.array(dtype=int), cbody: wp.array(dtype=int),
                           reaction: wp.array(dtype=vec3d), fric_force: wp.array(dtype=vec3d),
                           X: wp.array(dtype=vec3d),
                           force_body: wp.array(dtype=int), force_lin: wp.array(dtype=vec3d), force_ang: wp.array(dtype=vec3d)):
    i = wp.tid()
    t = ctype[i]
    if t == C_FREE or t == C_FIXED:
        force_body[i] = -1
        force_lin[i] = vec3d()
        force_ang[i] = vec3d()
        return
    b = cbody[i]
    F = -(reaction[i] + fric_force[i])
    force_body[i] = b
    force_lin[i] = F
    force_ang[i] = wp.cross(x[i] - X[b], F)


@wp.kernel
def k_reduce_partial(n: int, which: wp.array(dtype=int), lin: wp.array(dtype=vec3d), ang: wp.array(dtype=vec3d),
                     part_lin: wp.array(dtype=vec3d), part_ang: wp.array(dtype=vec3d)):
    b, c = wp.tid()
    sl = vec3d()
    sa = vec3d()
    for i in range(c, n, CHUNKS):
        if which[i] == b:
            sl = sl + lin[i]
            sa = sa + ang[i]
    part_lin[b * CHUNKS + c] = sl
    part_ang[b * CHUNKS + c] = sa


@wp.kernel
def k_reduce_final(part_lin: wp.array(dtype=vec3d), part_ang: wp.array(dtype=vec3d),
                   out_lin: wp.array(dtype=vec3d), out_ang: wp.array(dtype=vec3d)):
    b = wp.tid()
    sl = vec3d()
    sa = vec3d()
    for c in range(CHUNKS):
        sl = sl + part_lin[b * CHUNKS + c]
        sa = sa + part_ang[b * CHUNKS + c]
    out_lin[b] = sl
    out_ang[b] = sa


# ---------------------------------------------------------------------------
# Bodies
# ---------------------------------------------------------------------------
@wp.kernel
def k_bodies_predict(kind: wp.array(dtype=int), X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                     Xp: wp.array(dtype=vec3d), Qp: wp.array(dtype=wp.quatd),
                     V: wp.array(dtype=vec3d), W: wp.array(dtype=vec3d),
                     inv_m: wp.array(dtype=f64), I_body: wp.array(dtype=mat33d), invI_body: wp.array(dtype=mat33d),
                     axis: wp.array(dtype=vec3d), angle: wp.array(dtype=f64),
                     F_cable: wp.array(dtype=vec3d), T_cable: wp.array(dtype=vec3d),
                     F_ext: wp.array(dtype=vec3d), T_ext: wp.array(dtype=vec3d),
                     motor_stall: wp.array(dtype=f64), motor_k: wp.array(dtype=f64), motor_duty: wp.array(dtype=f64),
                     drive_angle: wp.array(dtype=f64), Q0: wp.array(dtype=wp.quatd),
                     g: vec3d, dt: f64):
    b = wp.tid()
    Xp[b] = X[b]
    Qp[b] = Q[b]
    k = kind[b]
    if k == K_FIXED:
        return
    if k == K_DRIVEN:
        ang = drive_angle[b]
        W[b] = axis[b] * ((ang - angle[b]) / dt)
        angle[b] = ang
        Q[b] = wp.quat_from_axis_angle(axis[b], ang) * Q0[b]
        return
    m = f64(1.0) / inv_m[b]
    F = F_cable[b] + F_ext[b] + g * m
    T = T_cable[b] + T_ext[b]
    if k == K_FREE:
        V[b] = V[b] + F * (inv_m[b] * dt)
        wb = wp.quat_rotate_inv(Q[b], W[b])
        tb = wp.quat_rotate_inv(Q[b], T)
        k1 = invI_body[b] * (tb - wp.cross(wb, I_body[b] * wb))
        wm = wb + k1 * (dt * f64(0.5))
        k2 = invI_body[b] * (tb - wp.cross(wm, I_body[b] * wm))
        wb = wb + k2 * dt
        W[b] = wp.quat_rotate(Q[b], wb)
        X[b] = X[b] + V[b] * dt
        Q[b] = rot_exp(Q[b], W[b], dt)
    elif k == K_SLIDE:
        ax = axis[b]
        V[b] = ax * (wp.dot(ax, V[b]) + wp.dot(ax, F) * inv_m[b] * dt)
        X[b] = X[b] + V[b] * dt
    elif k == K_HINGE:
        ax = axis[b]
        invIw = inv_inertia_world(Q[b], invI_body[b])
        ia = wp.dot(ax, invIw * ax)
        om = wp.dot(ax, W[b])
        tau = wp.dot(ax, T) + motor_stall[b] * motor_duty[b] - motor_k[b] * om
        om = om + tau * ia * dt
        W[b] = ax * om
        angle[b] = angle[b] + om * dt
        Q[b] = wp.quat_from_axis_angle(ax, angle[b]) * Q0[b]


@wp.kernel
def k_bodies_finalize(kind: wp.array(dtype=int), X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                      Xp: wp.array(dtype=vec3d), Qp: wp.array(dtype=wp.quatd),
                      V: wp.array(dtype=vec3d), W: wp.array(dtype=vec3d), axis: wp.array(dtype=vec3d),
                      angle: wp.array(dtype=f64), dt: f64, decay: f64):
    """Velocities from the pose change (after contact corrections)."""
    b = wp.tid()
    k = kind[b]
    if k == K_FIXED or k == K_DRIVEN:
        return
    V[b] = ((X[b] - Xp[b]) / dt) * decay
    if k == K_SLIDE:
        return
    dq = Q[b] * wp.quat_inverse(Qp[b])
    vv = vec3d(dq[0], dq[1], dq[2])
    s = wp.length(vv)
    if s < f64(1e-18):
        W[b] = vec3d()
        return
    ang = f64(2.0) * wp.atan2(s, dq[3])
    W[b] = vv * (ang / s / dt * decay)
    if k == K_HINGE:
        om = wp.dot(axis[b], W[b])
        W[b] = axis[b] * om


@wp.kernel
def k_body_body_detect(s_body: wp.array(dtype=int), s_local: wp.array(dtype=vec3d),
                       nb: int, X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                       mesh: wp.array(dtype=wp.uint64), bound: wp.array(dtype=f64), margin: f64,
                       mverts: wp.array(dtype=vec3d), mfaces: wp.array(dtype=int),
                       vert_off: wp.array(dtype=int), face_off: wp.array(dtype=int), fpn: wp.array(dtype=vec3d),
                       c_body: wp.array(dtype=int), c_local_b: wp.array(dtype=vec3d), c_normal_b: wp.array(dtype=vec3d),
                       c_depth: wp.array(dtype=f64), c_lam: wp.array(dtype=f64)):
    """Every sample point against every other body: the deepest penetration,
    stored as the closest point and normal in the other body's frame."""
    i = wp.tid()
    a = s_body[i]
    c_body[i] = -1
    c_depth[i] = f64(0.0)
    c_lam[i] = f64(0.0)
    pw = body_point(X[a], Q[a], s_local[i])
    best = f64(0.0)
    for b in range(nb):
        if b == a or mesh[b] == wp.uint64(0):
            continue
        if wp.length(pw - X[b]) > bound[b] + margin:
            continue
        pl = body_local(X[b], Q[b], pw)
        q = wp.mesh_query_point_sign_normal(mesh[b], to_f32(pl), wp.float32(margin))
        if not q.result:
            continue
        sd, dirn, cl = face_distance(pl, b, q.face, mverts, mfaces, vert_off, face_off, fpn)
        depth = -sd
        if depth > best:
            best = depth
            c_body[i] = b
            c_local_b[i] = cl
            c_normal_b[i] = dirn
            c_depth[i] = depth


@wp.kernel
def k_body_body_solve(ns: int, s_body: wp.array(dtype=int), s_local: wp.array(dtype=vec3d),
                      c_body: wp.array(dtype=int), c_local_b: wp.array(dtype=vec3d), c_normal_b: wp.array(dtype=vec3d),
                      kind: wp.array(dtype=int), X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                      inv_m: wp.array(dtype=f64), invI_body: wp.array(dtype=mat33d), axis: wp.array(dtype=vec3d),
                      angle: wp.array(dtype=f64), Q0: wp.array(dtype=wp.quatd), c_lam: wp.array(dtype=f64)):
    """Gauss-Seidel over every body-body contact's NORMAL constraint, in
    sample order, in one thread (a Jacobi average loses most of a resting
    face's support).  Each sample's positional impulse is accumulated in
    c_lam; friction is solved afterwards per body pair from their sum
    (k_body_body_friction), not here: see that kernel for why."""
    for i in range(ns):
        b = c_body[i]
        if b < 0:
            continue
        a = s_body[i]
        pa = body_point(X[a], Q[a], s_local[i])
        pb = body_point(X[b], Q[b], c_local_b[i])
        n = wp.quat_rotate(Q[b], c_normal_b[i])
        depth = wp.dot(pb - pa, n)
        if depth <= f64(0.0):
            continue
        ra = pa - X[a]
        rb = pb - X[b]
        invIa = inv_inertia_world(Q[a], invI_body[a])
        invIb = inv_inertia_world(Q[b], invI_body[b])
        wa = generalized_inv_mass(kind[a], inv_m[a], invIa, axis[a], ra, n)
        wb = generalized_inv_mass(kind[b], inv_m[b], invIb, axis[b], rb, n)
        if wa + wb == f64(0.0):
            continue
        lam = depth / (wa + wb)
        c_lam[i] = c_lam[i] + lam
        p = n * lam
        Xa, Qa, anga = apply_body_impulse(kind[a], inv_m[a], invIa, axis[a], ra, p, X[a], Q[a], angle[a], Q0[a])
        Xb, Qb, angb = apply_body_impulse(kind[b], inv_m[b], invIb, axis[b], rb, -p, X[b], Q[b], angle[b], Q0[b])
        X[a] = Xa
        Q[a] = Qa
        angle[a] = anga
        X[b] = Xb
        Q[b] = Qb
        angle[b] = angb


@wp.func
def rotation_vector(Q: wp.quatd, Qp: wp.quatd):
    """The rotation (axis x angle) taking Qp to Q, in the world frame."""
    dq = Q * wp.quat_inverse(Qp)
    if dq[3] < f64(0.0):
        dq = wp.quatd(-dq[0], -dq[1], -dq[2], -dq[3])
    vv = vec3d(dq[0], dq[1], dq[2])
    s = wp.length(vv)
    if s < f64(1e-18):
        return vec3d()
    return vv * (f64(2.0) * wp.atan2(s, dq[3]) / s)


@wp.func
def angular_inv_mass(kind: int, invIw: mat33d, axis: vec3d, n: vec3d):
    """1 / effective moment of inertia of a body for a unit angular impulse about n."""
    if kind == K_FREE:
        return wp.dot(n, invIw * n)
    if kind == K_HINGE:
        an = wp.dot(axis, n)
        return an * an * wp.dot(axis, invIw * axis)
    return f64(0.0)


@wp.func
def apply_body_angular(kind: int, invIw: mat33d, axis: vec3d, L: vec3d, Q: wp.quatd, ang: f64, Q0: wp.quatd):
    """Orientation after a positional angular impulse L (inertia x angle)."""
    if kind == K_FREE:
        Q = rot_exp(Q, invIw * L, f64(1.0))
    elif kind == K_HINGE:
        ang = ang + wp.dot(L, axis) * wp.dot(axis, invIw * axis)
        Q = wp.quat_from_axis_angle(axis, ang) * Q0
    return Q, ang


@wp.kernel
def k_body_body_friction(ns: int, nb: int, s_body: wp.array(dtype=int),
                         c_body: wp.array(dtype=int), c_local_b: wp.array(dtype=vec3d),
                         c_normal_b: wp.array(dtype=vec3d), c_lam: wp.array(dtype=f64),
                         kind: wp.array(dtype=int), X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                         Xp: wp.array(dtype=vec3d), Qp: wp.array(dtype=wp.quatd),
                         inv_m: wp.array(dtype=f64), invI_body: wp.array(dtype=mat33d), axis: wp.array(dtype=vec3d),
                         angle: wp.array(dtype=f64), Q0: wp.array(dtype=wp.quatd), bmat: wp.array(dtype=int),
                         mu_table: wp.array2d(dtype=f64),
                         p_lam: wp.array(dtype=f64), p_cen: wp.array(dtype=vec3d), p_nrm: wp.array(dtype=vec3d),
                         p_rad: wp.array(dtype=f64)):
    """Coulomb friction per body PAIR, as one contact patch (rung 0.4).

    Why not per sample: friction applied at each sample, clamped by that
    sample's own normal impulse, in a Gauss-Seidel sweep, does not add up to
    mu x N for the face.  Within a sweep the normal load lands unevenly on the
    samples (the first ones in order lift the body, the rest see little
    depth), and each sample's tangential correction rotates the body a little,
    which the next sample sees as motion to cancel.  The result was a block on
    a 16 deg incline (tan = 0.29 < mu = 0.3) creeping at 3e-4 m/s, in y as
    much as x: a threshold blurred by sample order, not by physics.

    So the normal sweeps run first and record each sample's positional
    impulse; then, per pair (a, b), the patch's total normal impulse
    Lam = sum(lambda), its impulse-weighted centroid c and mean normal n are
    formed, and the relative tangential displacement of the two bodies AT c
    over this substep is cancelled by one correction clamped to mu x Lam.
    Sticking holds exactly when the tangential load is below mu x N, because
    Lam / dt^2 is the face's whole normal force, however it was shared.
    The same holds for twist about n: the patch resists it up to
    mu x Lam x r, r the impulse-weighted mean distance of the contacts from
    c (exact for spin about c under any pressure distribution).

    A pair whose contacts form several separate patches (a tube touching its
    parent at two lands) is treated as one patch at their combined centroid:
    the friction force is right, its point of application is averaged.
    Pairs are visited in index order in one thread (deterministic)."""
    for k in range(nb * nb):
        p_lam[k] = f64(0.0)
        p_cen[k] = vec3d()
        p_nrm[k] = vec3d()
        p_rad[k] = f64(0.0)
    for i in range(ns):
        b = c_body[i]
        lam = c_lam[i]
        if b < 0 or lam <= f64(0.0):
            continue
        k = s_body[i] * nb + b
        p_lam[k] = p_lam[k] + lam
        p_cen[k] = p_cen[k] + body_point(X[b], Q[b], c_local_b[i]) * lam
        p_nrm[k] = p_nrm[k] + wp.quat_rotate(Q[b], c_normal_b[i]) * lam
    for k in range(nb * nb):
        if p_lam[k] > f64(0.0):
            p_cen[k] = p_cen[k] / p_lam[k]
    for i in range(ns):
        b = c_body[i]
        lam = c_lam[i]
        if b < 0 or lam <= f64(0.0):
            continue
        k = s_body[i] * nb + b
        p_rad[k] = p_rad[k] + wp.length(body_point(X[b], Q[b], c_local_b[i]) - p_cen[k]) * lam
    for k in range(nb * nb):
        Lam = p_lam[k]
        if Lam <= f64(0.0):
            continue
        a = k / nb
        b = k - a * nb
        nl = wp.length(p_nrm[k])
        if nl <= f64(0.0):
            continue
        n = p_nrm[k] / nl
        c = p_cen[k]
        mu = mu_table[bmat[a], bmat[b]]
        # tangential: the material points of a and b now at c, and where they were
        ca = body_local(X[a], Q[a], c)
        cb = body_local(X[b], Q[b], c)
        rel = (c - body_point(Xp[a], Qp[a], ca)) - (c - body_point(Xp[b], Qp[b], cb))
        tang = rel - n * wp.dot(rel, n)
        tl = wp.length(tang)
        if tl > f64(0.0):
            tdir = tang / tl
            ra = c - X[a]
            rb = c - X[b]
            invIa = inv_inertia_world(Q[a], invI_body[a])
            invIb = inv_inertia_world(Q[b], invI_body[b])
            wta = generalized_inv_mass(kind[a], inv_m[a], invIa, axis[a], ra, tdir)
            wtb = generalized_inv_mass(kind[b], inv_m[b], invIb, axis[b], rb, tdir)
            if wta + wtb > f64(0.0):
                imp = tl / (wta + wtb)
                if imp > mu * Lam:
                    imp = mu * Lam
                pt = -tdir * imp
                Xa, Qa, anga = apply_body_impulse(kind[a], inv_m[a], invIa, axis[a], ra, pt, X[a], Q[a], angle[a], Q0[a])
                Xb, Qb, angb = apply_body_impulse(kind[b], inv_m[b], invIb, axis[b], rb, -pt, X[b], Q[b], angle[b], Q0[b])
                X[a] = Xa
                Q[a] = Qa
                angle[a] = anga
                X[b] = Xb
                Q[b] = Qb
                angle[b] = angb
        # torsion about n
        twist = wp.dot(rotation_vector(Q[a], Qp[a]) - rotation_vector(Q[b], Qp[b]), n)
        if twist != f64(0.0) and p_rad[k] > f64(0.0):
            invIa2 = inv_inertia_world(Q[a], invI_body[a])
            invIb2 = inv_inertia_world(Q[b], invI_body[b])
            iwa = angular_inv_mass(kind[a], invIa2, axis[a], n)
            iwb = angular_inv_mass(kind[b], invIb2, axis[b], n)
            if iwa + iwb > f64(0.0):
                L = twist / (iwa + iwb)
                # mu x Lam x (mean lever arm), and p_rad already holds sum(lambda x r)
                lim = mu * p_rad[k]
                if wp.abs(L) > lim:
                    L = wp.sign(L) * lim
                Qa2, anga2 = apply_body_angular(kind[a], invIa2, axis[a], -n * L, Q[a], angle[a], Q0[a])
                Qb2, angb2 = apply_body_angular(kind[b], invIb2, axis[b], n * L, Q[b], angle[b], Q0[b])
                Q[a] = Qa2
                angle[a] = anga2
                Q[b] = Qb2
                angle[b] = angb2


# ---------------------------------------------------------------------------
# Host-side helpers
# ---------------------------------------------------------------------------
def quat_from_axis_angle(axis, angle):
    a = np.asarray(axis, float)
    a = a / np.linalg.norm(a)
    s = math.sin(angle / 2)
    return np.array([a[0] * s, a[1] * s, a[2] * s, math.cos(angle / 2)])


def quat_mul(q1, q2):
    x1, y1, z1, w1 = q1
    x2, y2, z2, w2 = q2
    return np.array([w1 * x2 + x1 * w2 + y1 * z2 - z1 * y2,
                     w1 * y2 - x1 * z2 + y1 * w2 + z1 * x2,
                     w1 * z2 + x1 * y2 - y1 * x2 + z1 * w2,
                     w1 * w2 - x1 * x2 - y1 * y2 - z1 * z2])


def quat_rotate(q, v):
    x, y, z, w = q
    u = np.array([x, y, z])
    return v + 2 * np.cross(u, np.cross(u, v) + w * v)


def quat_rotate_inv(q, v):
    return quat_rotate(np.array([-q[0], -q[1], -q[2], q[3]]), v)


def resample(points, spacing):
    """Particles along a polyline, evenly spaced, the ends kept."""
    P = np.asarray(points, float)
    seg = np.linalg.norm(np.diff(P, axis=0), axis=1)
    L = seg.sum()
    n = max(1, int(round(L / spacing)))
    s = np.linspace(0.0, L, n + 1)
    cum = np.concatenate([[0.0], np.cumsum(seg)])
    out = np.empty((n + 1, 3))
    for k in range(3):
        out[:, k] = np.interp(s, cum, P[:, k])
    return out, s


def pseudo_normals(tm):
    """Each face's six angle-weighted pseudo-normals (Baerentzen & Aanaes
    2005), as rows [6 F, 3] in face_distance's order: its vertices a b c,
    then its edges ab ac bc.  An edge's is the sum of its two faces' normals,
    a vertex's the sum of its incident faces' normals each weighted by the
    face's angle at it.  The sign of (p - closest point) against the
    pseudo-normal of the feature the closest point lies on is the inside /
    outside test that holds at edges and corners of a watertight mesh, where
    a single face's normal does not (rung 1.3)."""
    V = np.asarray(tm.vertices, float)
    F = np.asarray(tm.faces, np.int64)
    fn = np.cross(V[F[:, 1]] - V[F[:, 0]], V[F[:, 2]] - V[F[:, 0]])
    fn /= np.linalg.norm(fn, axis=1)[:, None]
    ang = trimesh.triangles.angles(V[F])                 # [F, 3], at a b c
    vn = np.zeros_like(V)
    for k in range(3):
        np.add.at(vn, F[:, k], fn * ang[:, k:k + 1])
    # edges: every directed edge (u, v) of a face, keyed unordered; a
    # watertight mesh has exactly two faces per edge
    en = {}
    for f in range(len(F)):
        for u, v in ((F[f, 0], F[f, 1]), (F[f, 0], F[f, 2]), (F[f, 1], F[f, 2])):
            key = (min(u, v), max(u, v))
            en[key] = en.get(key, 0.0) + fn[f]
    out = np.empty((len(F), 6, 3))
    for k in range(3):
        out[:, k] = vn[F[:, k]]
    for f in range(len(F)):
        for k, (u, v) in enumerate(((F[f, 0], F[f, 1]), (F[f, 0], F[f, 2]), (F[f, 1], F[f, 2]))):
            out[f, 3 + k] = en[(min(u, v), max(u, v))]
    out /= np.linalg.norm(out, axis=2)[:, :, None]
    return out.reshape(-1, 3)


def sample_surface(tm, spacing, subset=None):
    """Deterministic surface samples: the mesh's vertices plus a grid on each
    face at about `spacing`, optionally restricted to a region of the body
    frame (so a tube's ledges can be sampled without its whole length)."""
    pts = [np.asarray(tm.vertices, float)]
    V, F = np.asarray(tm.vertices, float), np.asarray(tm.faces)
    for f in F:
        a, b, c = V[f]
        la, lb = np.linalg.norm(b - a), np.linalg.norm(c - a)
        n1 = int(math.ceil(max(la, lb) / spacing))
        if n1 < 2:
            continue
        for i in range(n1 + 1):
            for j in range(n1 + 1 - i):
                u, v = i / n1, j / n1
                if (i == 0 and j == 0) or (i == n1) or (j == n1):
                    continue
                pts.append((a + u * (b - a) + v * (c - a))[None, :])
    P = np.concatenate(pts, axis=0)
    if subset:
        r = np.hypot(P[:, 0], P[:, 1])
        keep = np.ones(len(P), bool)
        if "radius_min" in subset:
            keep &= r >= subset["radius_min"]
        if "radius_max" in subset:
            keep &= r <= subset["radius_max"]
        if "z_min" in subset:
            keep &= P[:, 2] >= subset["z_min"]
        if "z_max" in subset:
            keep &= P[:, 2] <= subset["z_max"]
        P = P[keep]
    return P


# ---------------------------------------------------------------------------
# The solver
# ---------------------------------------------------------------------------
class Solver:
    def __init__(self, scene: Scene):
        self.scene = scene
        self.settings = scene.solver
        self.dt = self.settings.substep
        self.theta = self.settings.theta
        self.beta = self.settings.beta_damping * self.dt
        self.decay = math.exp(-self.settings.damping * self.dt)
        self.time = 0.0
        self.step_count = 0
        self._build_materials()
        self._build_bodies()
        self._build_cables()
        self._build_samples()

    # -- construction --------------------------------------------------------
    def _build_materials(self):
        names = sorted({b.material for b in self.scene.bodies} | {c.material for c in self.scene.cables})
        self.materials = {n: i for i, n in enumerate(names)}
        m = max(len(names), 1)
        table = np.zeros((m, m))
        for a, b, mu in self.scene.friction:
            if a in self.materials and b in self.materials:
                table[self.materials[a], self.materials[b]] = mu
                table[self.materials[b], self.materials[a]] = mu
        self.mu_table = wp.array2d(table, dtype=f64, device=DEVICE)
        self.has_friction = bool((table > 0).any())     # no friction anywhere: one solve per substep

    def _build_bodies(self):
        sc = self.scene
        self.bodies = sc.bodies
        nb = len(sc.bodies)
        self.nb = nb
        nba = max(nb, 1)
        self.meshes = []
        self.trimeshes = []
        X, Q, kind, inv_m, I_b, invI_b, axis, bound, mesh_id, bmat = [], [], [], [], [], [], [], [], [], []
        mverts, mfaces, vert_off, face_off, fpns = [], [], [], [], []
        for b in sc.bodies:
            tm = None
            path = sc.mesh_path(b)
            if path is not None:
                tm = trimesh.load(path, force="mesh")
                if not tm.is_watertight:
                    raise ValueError(f"body {b.name}: mesh {b.mesh} is not watertight")
            if b.mass is not None:
                mass = float(b.mass)
                com = np.asarray(b.com if b.com is not None else [0, 0, 0], float)
                I = np.asarray(b.inertia, float) if b.inertia is not None else np.eye(3) * mass * 1e-4
            elif tm is not None and b.density is not None:
                tm.density = b.density
                mass = float(tm.mass)
                com = np.asarray(tm.center_mass, float)
                I = np.asarray(tm.moment_inertia, float)
            else:
                mass, com, I = 1.0, np.zeros(3), np.eye(3) * 1e-4
            # The solver's body frame has its origin at the com.
            vert_off.append(sum(len(v) for v in mverts))
            face_off.append(sum(len(f) for f in mfaces))
            if tm is not None:
                tm = tm.copy()
                tm.apply_translation(-com)
                tm.fix_normals()               # outward winding: face_distance signs by it
                mverts.append(np.asarray(tm.vertices, float))
                mfaces.append(np.asarray(tm.faces, np.int32))
                fpns.append(pseudo_normals(tm))
                pts = wp.array(np.asarray(tm.vertices, np.float32), dtype=wp.vec3, device=DEVICE)
                idx = wp.array(np.asarray(tm.faces, np.int32).flatten(), dtype=wp.int32, device=DEVICE)
                wm = wp.Mesh(points=pts, indices=idx)
                self.meshes.append(wm)
                mesh_id.append(wm.id)
                bound.append(float(np.linalg.norm(tm.vertices, axis=1).max()))
            else:
                self.meshes.append(None)
                mesh_id.append(0)
                bound.append(0.0)
            self.trimeshes.append(tm)
            q = np.asarray(b.quaternion, float)
            X.append(np.asarray(b.position, float) + quat_rotate(q, com))
            Q.append(q)
            k = KIND_CODE[b.kind]
            kind.append(k)
            inv_m.append(0.0 if k in (K_FIXED, K_DRIVEN) else 1.0 / mass)
            I_b.append(I)
            invI_b.append(np.linalg.inv(I))
            axis.append(np.asarray(b.axis, float) / np.linalg.norm(b.axis) if b.axis is not None else np.array([0, 0, 1.0]))
            bmat.append(self.materials[b.material])
        self.body_index = {b.name: i for i, b in enumerate(sc.bodies)}
        mv = np.concatenate(mverts) if mverts else np.zeros((1, 3))
        mf = np.concatenate(mfaces).flatten() if mfaces else np.zeros(3, np.int32)
        self.mverts = wp.array(mv, dtype=vec3d, device=DEVICE)
        self.mfaces = wp.array(mf.astype(np.int32), dtype=int, device=DEVICE)
        fp = np.concatenate(fpns) if fpns else np.zeros((6, 3))
        self.fpn = wp.array(fp, dtype=vec3d, device=DEVICE)
        self.vert_off = wp.array(np.array(vert_off or [0], np.int32), dtype=int, device=DEVICE)
        self.face_off = wp.array(np.array(face_off or [0], np.int32), dtype=int, device=DEVICE)

        def A(v, dt):
            return wp.array(np.asarray(v, float).reshape(nb, -1) if nb else np.zeros((1, dt._length_)),
                            dtype=dt, device=DEVICE)
        self.X, self.Xp = A(X, vec3d), A(X, vec3d)
        self.Q, self.Qp, self.Q0 = A(Q, wp.quatd), A(Q, wp.quatd), A(Q, wp.quatd)
        self.V = wp.zeros(nba, dtype=vec3d, device=DEVICE)
        self.W = wp.zeros(nba, dtype=vec3d, device=DEVICE)
        self.kind = wp.array(np.array(kind or [0], np.int32), dtype=int, device=DEVICE)
        self.inv_m = wp.array(np.array(inv_m or [0.0]), dtype=f64, device=DEVICE)
        self.I_body = wp.array(np.array(I_b).reshape(nb, 3, 3) if nb else np.eye(3).reshape(1, 3, 3), dtype=mat33d, device=DEVICE)
        self.invI_body = wp.array(np.array(invI_b).reshape(nb, 3, 3) if nb else np.eye(3).reshape(1, 3, 3), dtype=mat33d, device=DEVICE)
        self.axis = A(axis, vec3d)
        self.bound = wp.array(np.array(bound or [0.0]), dtype=f64, device=DEVICE)
        self.mesh_id = wp.array(np.array(mesh_id or [0], np.uint64), dtype=wp.uint64, device=DEVICE)
        self.bmat = wp.array(np.array(bmat or [0], np.int32), dtype=int, device=DEVICE)
        self.angle = wp.zeros(nba, dtype=f64, device=DEVICE)
        self.F_cable = wp.zeros(nba, dtype=vec3d, device=DEVICE)
        self.T_cable = wp.zeros(nba, dtype=vec3d, device=DEVICE)
        self.F_ext_np = np.zeros((nba, 3))
        self.T_ext_np = np.zeros((nba, 3))
        self.F_ext = wp.zeros(nba, dtype=vec3d, device=DEVICE)
        self.T_ext = wp.zeros(nba, dtype=vec3d, device=DEVICE)
        self.motor_stall_np = np.zeros(nba)
        self.motor_k_np = np.zeros(nba)
        self.motor_duty_np = np.zeros(nba)
        self.drive_angle_np = np.zeros(nba)
        for d in sc.drives:
            i = self.body_index[d.body]
            if d.type == "motor":
                self.motor_stall_np[i] = d.stall_torque
                self.motor_k_np[i] = d.stall_torque / d.noload_speed
        self.motor_stall = wp.array(self.motor_stall_np, dtype=f64, device=DEVICE)
        self.motor_k = wp.array(self.motor_k_np, dtype=f64, device=DEVICE)
        self.motor_duty = wp.array(self.motor_duty_np, dtype=f64, device=DEVICE)
        self.drive_angle = wp.array(self.drive_angle_np, dtype=f64, device=DEVICE)
        self.part_lin = wp.zeros(nba * CHUNKS, dtype=vec3d, device=DEVICE)
        self.part_ang = wp.zeros(nba * CHUNKS, dtype=vec3d, device=DEVICE)

    def _build_cables(self):
        sc = self.scene
        self.moving = []                   # (particle, start position, [[t, dx, dy, dz], ...])
        xs, mass, rads, cable_of, l0, EA, ctype, cbody, clocal, pmat = [], [], [], [], [], [], [], [], [], []
        c_start, c_end = [], []
        self.cable_info = []
        Xn = self.X.numpy().reshape(-1, 3)
        Qn = self.Q.numpy().reshape(-1, 4)
        for ci, c in enumerate(sc.cables):
            pts, s = resample(c.points, self.settings.spacing)
            n = len(pts)
            start = len(xs)
            c_start.append(start)
            c_end.append(start + n)
            seg = np.diff(s)
            area = math.pi * c.diameter ** 2 / 4
            m = np.zeros(n)
            m[:-1] += c.density * area * seg / 2
            m[1:] += c.density * area * seg / 2
            r = np.full(n, c.diameter / 2)
            ct = np.full(n, C_FREE, np.int32)
            cb = np.full(n, -1, np.int32)
            cl = np.zeros((n, 3))
            feats = []
            for f in c.features:
                k = int(np.argmin(np.abs(s - f["s"])))
                feats.append((f, k))
                if f["type"] == "fixed":
                    ct[k] = C_FIXED
                    if f.get("motion"):
                        self.moving.append((start + k, pts[k].copy(), np.asarray(f["motion"], float)))
                elif f["type"] == "pin":
                    b = self.body_index[f["body"]]
                    ct[k] = C_PIN
                    cb[k] = b
                    cl[k] = quat_rotate_inv(Qn[b], pts[k] - Xn[b])
                elif f["type"] == "knot":
                    r[k] = f["diameter"] / 2
                elif f["type"] == "mass":
                    m[k] += f["mass"]
            xs.extend(pts)
            mass.extend(m)
            rads.extend(r)
            cable_of.extend([ci] * n)
            l0.extend(list(seg) + [1.0])
            EA.extend([c.EA] * n)
            ctype.extend(ct)
            cbody.extend(cb)
            clocal.extend(cl)
            pmat.extend([self.materials[c.material]] * n)
            self.cable_info.append({"name": c.name, "start": start, "end": start + n, "s": s,
                                    "features": feats, "diameter": c.diameter})
        self.n = len(xs)
        self.nc = len(sc.cables)
        n = max(self.n, 1)

        def A(v, dt):
            return wp.array(np.asarray(v, float).reshape(len(v), -1) if len(v) else np.zeros((1, dt._length_)),
                            dtype=dt, device=DEVICE)

        def S(v, dt, fill=0):
            return wp.array(np.asarray(v if len(v) else [fill], dt), dtype={np.float64: f64, np.int32: int}[dt], device=DEVICE)
        self.x, self.xp = A(xs, vec3d), A(xs, vec3d)
        self.v = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.mass = S(mass, np.float64)
        self.rad = S(rads, np.float64)
        self.cable_of = S(cable_of, np.int32)
        self.l0 = S(l0, np.float64, 1.0)
        self.EA = S(EA, np.float64)
        self.pmat = S(pmat, np.int32)
        self.c_start = S(c_start, np.int32)
        self.c_end = S(c_end, np.int32, 1)
        self.ctype = S(ctype, np.int32)
        self.cbody = S(cbody, np.int32, -1)
        self.clocal = A(clocal, vec3d)
        self.cnormal = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.cnormal_local = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.cN = wp.zeros(n, dtype=f64, device=DEVICE)
        self.ctang = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.fric_force = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.reaction = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.dv_known = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.dv_slip = wp.zeros(n, dtype=vec3d, device=DEVICE)    # a contact particle's target if it slips
        self.cn_slip = wp.zeros(n, dtype=vec3d, device=DEVICE)    # ... and its slip plane's normal
        self.cn_used = wp.zeros(n, dtype=vec3d, device=DEVICE)    # the normal the last solve constrained
        self.cflag = wp.zeros(n, dtype=int, device=DEVICE)        # re-caught this substep: slip, no friction
        self.tension = wp.zeros(n, dtype=f64, device=DEVICE)
        self.n_seg = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.seg_w = wp.zeros(n, dtype=vec3d, device=DEVICE)    # segment turning rates (bending-rate damping)
        self.seg_w_prev = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.seg_w_ref = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.contact_depth = wp.zeros(n, dtype=f64, device=DEVICE)
        self.ftarget = A(xs, vec3d)       # fixed particles' world targets (start positions until moved)
        nm = max(len(self.moving), 1)
        self.mv_idx = wp.array(np.array([m[0] for m in self.moving] or [0], np.int32), dtype=int, device=DEVICE)
        self.mv_pos = wp.zeros(nm, dtype=vec3d, device=DEVICE)
        self.force_body = wp.full(n, -1, dtype=int, device=DEVICE)
        self.force_lin = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.force_ang = wp.zeros(n, dtype=vec3d, device=DEVICE)
        for name in ("D", "U", "Dp", "Up", "Di"):
            setattr(self, name, wp.zeros(n, dtype=mat33d, device=DEVICE))
        for name in ("rhs", "bp", "y", "dv"):
            setattr(self, name, wp.zeros(n, dtype=vec3d, device=DEVICE))

    def _build_samples(self):
        s_body, s_local = [], []
        for i, (b, tm) in enumerate(zip(self.bodies, self.trimeshes)):
            if b.samples is None or tm is None or b.kind == "fixed":
                continue
            pts = sample_surface(tm, b.samples, b.sample_subset)
            s_body.extend([i] * len(pts))
            s_local.extend(pts)
        self.ns = len(s_body)
        n = max(self.ns, 1)
        self.s_body = wp.array(np.array(s_body if s_body else [0], np.int32), dtype=int, device=DEVICE)
        self.s_local = wp.array(np.asarray(s_local if s_local else np.zeros((1, 3)), float), dtype=vec3d, device=DEVICE)
        self.c_body = wp.full(n, -1, dtype=int, device=DEVICE)
        self.c_local_b = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.c_normal_b = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.c_depth = wp.zeros(n, dtype=f64, device=DEVICE)
        self.c_lam = wp.zeros(n, dtype=f64, device=DEVICE)       # normal impulse per sample, this substep
        npair = max(self.nb * self.nb, 1)                         # per (sampled body, other body) patch
        self.p_lam = wp.zeros(npair, dtype=f64, device=DEVICE)
        self.p_cen = wp.zeros(npair, dtype=vec3d, device=DEVICE)
        self.p_nrm = wp.zeros(npair, dtype=vec3d, device=DEVICE)
        self.p_rad = wp.zeros(npair, dtype=f64, device=DEVICE)

    # -- per-substep host-side inputs ------------------------------------------
    def _set_moving(self, t):
        """Targets of the moved fixed particles at the END of the substep
        starting at t.  Their velocity follows (k_cable_apply: the mean over
        the substep, which for a piecewise-linear table is the table's own)."""
        if not self.moving:
            return
        pos = np.array([p0 + piecewise(tab, t + self.dt) for _, p0, tab in self.moving])
        self.mv_pos.assign(pos)
        wp.launch(k_set_moving, dim=len(self.moving), device=DEVICE,
                  inputs=[self.mv_idx, self.mv_pos, self.ftarget])

    def _set_drives(self, t):
        sc = self.scene
        changed = False
        for d in sc.drives:
            i = self.body_index[d.body]
            if d.type == "angle":
                self.drive_angle_np[i] = piecewise(d.angle, t)[0]
                changed = True
            elif d.type == "velocity":
                self.drive_angle_np[i] = d.velocity * t
                changed = True
            elif d.type == "motor":
                self.motor_duty_np[i] = piecewise(d.duty, t)[0] if d.duty else 1.0
        if changed:
            self.drive_angle.assign(self.drive_angle_np)
        if any(d.type == "motor" for d in sc.drives):
            self.motor_duty.assign(self.motor_duty_np)
        if sc.scenario.loads:
            self.F_ext_np[:] = 0
            self.T_ext_np[:] = 0
            Xn = Qn = None
            for ld in sc.scenario.loads:
                i = self.body_index[ld["body"]]
                F = piecewise(ld["force"], t)
                self.F_ext_np[i] += F
                if "point" in ld:
                    if Xn is None:
                        Xn, Qn = self.X.numpy().reshape(-1, 3), self.Q.numpy().reshape(-1, 4)
                    pw = Xn[i] + quat_rotate(Qn[i], np.asarray(ld["point"], float))
                    self.T_ext_np[i] += np.cross(pw - Xn[i], F)
            self.F_ext.assign(self.F_ext_np)
            self.T_ext.assign(self.T_ext_np)

    # -- the substep ---------------------------------------------------------
    def substep(self):
        dt, th = self.dt, self.theta
        g = vec3d(*self.scene.scenario.gravity)
        nb, n = self.nb, self.n
        self._set_drives(self.time)
        self._set_moving(self.time)
        # Velocity damping only inside the settle window (if one is set):
        # a run can relax its rest-length start, then move undamped.
        du = self.settings.damping_until
        decay = self.decay if (du is None or self.time < du) else 1.0
        if nb:
            wp.launch(k_bodies_predict, dim=nb, device=DEVICE, inputs=[
                self.kind, self.X, self.Q, self.Xp, self.Qp, self.V, self.W, self.inv_m, self.I_body, self.invI_body,
                self.axis, self.angle, self.F_cable, self.T_cable, self.F_ext, self.T_ext,
                self.motor_stall, self.motor_k, self.motor_duty, self.drive_angle, self.Q0, g, dt])
        if n:
            wp.launch(k_cable_seg_omega, dim=n, device=DEVICE, inputs=[
                self.x, self.v, self.cable_of, self.c_end, self.seg_w, self.seg_w_prev, self.seg_w_ref])
            wp.launch(k_cable_assemble, dim=n, device=DEVICE, inputs=[
                self.x, self.v, self.mass, self.cable_of, self.c_start, self.c_end, self.l0, self.EA,
                self.seg_w_ref, g, dt, th, self.beta, self.D, self.U, self.rhs, self.tension, self.n_seg])
            wp.launch(k_cable_known, dim=n, device=DEVICE, inputs=[
                self.x, self.v, self.ctype, self.cbody, self.clocal, self.cnormal_local,
                self.X, self.Q, self.Xp, self.Qp, self.ftarget, self.rad, self.mesh_id,
                self.mverts, self.mfaces, self.vert_off, self.face_off, self.fpn, self.settings.contact_margin,
                dt, th, self.dv_known, self.cnormal, self.dv_slip, self.cn_slip])
            # Friction iteration (rung 1.2): trial solves, each followed by a
            # stick/slip update from its reactions, then the solve that is
            # applied.  A fixed count, so no host sync and the same work
            # every substep (deterministic).
            if self.has_friction:
                wp.launch(k_friction_begin, dim=n, device=DEVICE, inputs=[self.cflag])
            for it in range(self.settings.friction_iterations + 1):
                wp.launch(k_cable_constrain, dim=n, device=DEVICE, inputs=[
                    self.cable_of, self.c_start, self.c_end, self.ctype, self.cnormal, self.dv_known,
                    self.cn_slip, self.dv_slip, self.fric_force, dt,
                    self.D, self.U, self.rhs, self.Dp, self.Up, self.bp, self.cn_used])
                wp.launch(k_cable_solve, dim=self.nc, device=DEVICE, inputs=[
                    self.c_start, self.c_end, self.Dp, self.Up, self.bp, self.Di, self.y, self.dv])
                if it == self.settings.friction_iterations or not self.has_friction:
                    break
                wp.launch(k_friction_update, dim=n, device=DEVICE, inputs=[
                    self.x, self.v, self.dv, self.cable_of, self.c_start, self.c_end, self.D, self.U, self.rhs,
                    self.ctype, self.cbody, self.clocal, self.cn_used, self.cnormal, self.ctang, self.fric_force, self.cflag,
                    self.X, self.Q, self.Xp, self.Qp, self.pmat, self.bmat, self.mu_table,
                    self.tension, self.n_seg, self.mass, g, dt, th])
            # cn_used: the normal each particle's last solve constrained
            # (the slip plane's for a slipping one), which its reaction is along.
            wp.launch(k_cable_apply, dim=n, device=DEVICE, inputs=[
                self.x, self.xp, self.v, self.cable_of, self.c_start, self.c_end, self.D, self.U, self.rhs,
                self.dv, self.ctype, self.cn_used, self.fric_force, dt, th, decay, self.reaction])
            if nb:
                wp.launch(k_particle_contacts, dim=n, device=DEVICE, inputs=[
                    self.x, self.xp, self.v, dt, self.Xp, self.Qp, self.rad, self.pmat, self.ctype, self.cbody, self.clocal,
                    self.cnormal_local, self.cn_used, self.cN, self.ctang, self.fric_force, self.reaction,
                    self.contact_depth, nb, self.X, self.Q, self.mesh_id, self.bound, self.bmat,
                    self.mverts, self.mfaces, self.vert_off, self.face_off, self.fpn, self.mu_table,
                    self.settings.contact_margin, self.settings.release_margin])
        if self.ns:
            wp.launch(k_body_body_detect, dim=self.ns, device=DEVICE, inputs=[
                self.s_body, self.s_local, nb, self.X, self.Q, self.mesh_id, self.bound, self.settings.contact_margin,
                self.mverts, self.mfaces, self.vert_off, self.face_off, self.fpn,
                self.c_body, self.c_local_b, self.c_normal_b, self.c_depth, self.c_lam])
            for _ in range(self.settings.iterations):
                wp.launch(k_body_body_solve, dim=1, device=DEVICE, inputs=[
                    self.ns, self.s_body, self.s_local, self.c_body, self.c_local_b, self.c_normal_b,
                    self.kind, self.X, self.Q, self.inv_m, self.invI_body, self.axis,
                    self.angle, self.Q0, self.c_lam])
            wp.launch(k_body_body_friction, dim=1, device=DEVICE, inputs=[
                self.ns, nb, self.s_body, self.c_body, self.c_local_b, self.c_normal_b, self.c_lam,
                self.kind, self.X, self.Q, self.Xp, self.Qp, self.inv_m, self.invI_body, self.axis,
                self.angle, self.Q0, self.bmat, self.mu_table, self.p_lam, self.p_cen, self.p_nrm, self.p_rad])
        if nb:
            wp.launch(k_bodies_finalize, dim=nb, device=DEVICE, inputs=[
                self.kind, self.X, self.Q, self.Xp, self.Qp, self.V, self.W, self.axis, self.angle, dt, decay])
        if n and nb:
            wp.launch(k_particle_body_forces, dim=n, device=DEVICE, inputs=[
                self.x, self.ctype, self.cbody, self.reaction, self.fric_force, self.X,
                self.force_body, self.force_lin, self.force_ang])
            wp.launch(k_reduce_partial, dim=(nb, CHUNKS), device=DEVICE,
                      inputs=[n, self.force_body, self.force_lin, self.force_ang, self.part_lin, self.part_ang])
            wp.launch(k_reduce_final, dim=nb, device=DEVICE,
                      inputs=[self.part_lin, self.part_ang, self.F_cable, self.T_cable])
        self.time += dt
        self.step_count += 1

    # -- running -------------------------------------------------------------
    def advance(self, duration):
        steps = int(round(duration / self.dt))
        for _ in range(steps):
            self.substep()
        wp.synchronize_device(DEVICE)

    def state(self):
        """Host copies of what a trajectory frame records."""
        nb, n = self.nb, self.n
        return {"t": self.time,
                "X": self.X.numpy().reshape(-1, 3)[:nb],
                "Q": self.Q.numpy().reshape(-1, 4)[:nb],
                "V": self.V.numpy().reshape(-1, 3)[:nb],
                "W": self.W.numpy().reshape(-1, 3)[:nb],
                "angle": self.angle.numpy()[:nb],
                "x": self.x.numpy().reshape(-1, 3)[:n],
                "v": self.v.numpy().reshape(-1, 3)[:n],
                "tension": self.tension.numpy()[:n],
                "ctype": self.ctype.numpy()[:n],
                "cbody": self.cbody.numpy()[:n],
                "reaction": self.reaction.numpy().reshape(-1, 3)[:n],
                "contact_depth": self.contact_depth.numpy()[:n],
                "bb_depth": self.c_depth.numpy()[:self.ns] if self.ns else np.zeros(0),
                "F_cable": self.F_cable.numpy().reshape(-1, 3)[:nb],
                "T_cable": self.T_cable.numpy().reshape(-1, 3)[:nb]}
