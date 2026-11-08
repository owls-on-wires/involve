"""Level T scenes: the tendon mode (involve/tendon.py; INVOLVE-GOAL.md,
"Tendon mode" and level T).

Rung T.1 - the tendon mode's calibrations, each a small scene with an
analytic answer (tests/test_levelT.py derives it from the scene):

    hang(g_dir)          a mass on a cord from a fixed end, gravity along
                         `g_dir`: the static stretch m g L / EA
    capstan(case, mu, factor)
                         a cord over a fixed cylinder between two masses,
                         one on an inclined slide: the wrap angle from the
                         geometry; the masses at `factor` x the capstan's
                         holding ratio (under 1: it holds; over: it slips)
    tackle(mu)           a 2:1 tackle: a cord from a fixed end round a
                         pulley on a hanging block to a drum taking in
    drum(pitch)          a drum paying out turns of a pitched winding to a
                         hanging mass
    stop()               a slide body falling onto its stop (two faces)
    work()               a block on a rail with friction, pulled by a cord
                         through a fairlead (a via, 90 deg) by a drum
    route_faults()       the route monitors made to fire (a span through a
                         body, a wrap unwrapping, a via folding back, a
                         cord over its strength, a body started past its
                         stop)

Rung T.2 - r4 in the tendon mode, from mk2's exporter (radiant-strike-mk2/
src/scene.py, export(tendons=True): the routes from the design's own
routes and mechanics, no particle lay):

    r4_stroke(...)       r4 collapsed, the drum turned through the stroke
                         as rung 4.4 turns it (the exporter's stroke_angle)
    r4_broken(...)       the same scene with one hole moved into resin
                         (BD_0's way through C's top hole, a hole's
                         diameter down the land): route_through_body

Every number below is a scene INPUT (a geometry, a mass, a stiffness, a
friction coefficient) with its reason; nothing in a scene is an expected
answer.  The routes are geometry: nodes on bodies.
"""

import math
import os

import numpy as np

from involve.scene import Scene

OUT = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "out", "levelT")

G = 9.81
EA = 2000.0              # N: a 0.5 mm braided cord's axial stiffness (mk2's strings are of this order)
DIAMETER = 0.5e-3        # m
CORD = "cord"
STEP = 1e-4              # s: the calibrations' step (test_T_1_step halves and doubles it)
ZETA = 0.5               # the damping ratio the cord's material damping gives the scene's slowest
                         # cord-mass mode: a transient gone within a few periods, a steady state
                         # unchanged (the damping acts only on the strain rate)


def beta_for(L, m, ea=EA, zeta=ZETA):
    """The material damping (s) that gives a mass m on a cord of length L
    the damping ratio zeta: zeta = beta omega / 2, omega = sqrt(EA / (L m))."""
    return 2.0 * zeta / math.sqrt(ea / (L * m))


def _scene(duration, rate=200.0, gravity=(0.0, 0.0, -G)):
    sc = Scene()
    sc.solver.mode = "tendon"
    sc.scenario.gravity = list(gravity)
    sc.scenario.duration = float(duration)
    sc.scenario.output_rate = float(rate)
    return sc


def axis_for(radial, heading):
    """The axis a cord turns positively about at a point of a cylinder:
    radial (outward, from the axis to the point) x heading (the cord's
    direction there), normalised."""
    a = np.cross(np.asarray(radial, float), np.asarray(heading, float))
    return (a / np.linalg.norm(a)).tolist()


def smooth_angle(w, t_ramp, t_end, t_stop=None, spacing=STEP):
    """[[t, angle], ...]: a drive's angle whose rate rises smoothly
    (smoothstep) from 0 to w over t_ramp, holds, and (with t_stop) falls
    smoothly back to 0 over t_ramp ending at t_stop.  The table is
    piecewise linear (the format's), so the speed steps at every point:
    its points are `spacing` apart (the calibrations' step), each step a
    speed change of the size the smooth ramp makes in it.  (At 600 points
    over 0.4 s - 0.67 ms apart - each point was a small impulse on the
    drum, and test_T_1_work's balance missed 2.1e-5 J of them, whatever
    the step: first run, 2026-11-08.)"""
    n = int(round(t_end / spacing)) + 1
    t = np.linspace(0.0, t_end, n)

    def rate(tt):
        r = np.clip(tt / t_ramp, 0, 1)
        s = r * r * (3 - 2 * r)
        if t_stop is not None:
            d = np.clip((t_stop - tt) / t_ramp, 0, 1)
            s = s * d * d * (3 - 2 * d)
        return w * s
    fine = np.linspace(0.0, t_end, 20 * (n - 1) + 1)
    ang = np.r_[0.0, np.cumsum(0.5 * (rate(fine[1:]) + rate(fine[:-1])) * np.diff(fine))]
    return np.c_[t, np.interp(t, fine, ang)].tolist()


# -- (1) hang -------------------------------------------------------------------------------
HANG_L, HANG_M = 0.4, 0.2


def hang(g_dir=(0.0, 0.0, -1.0)):
    """A mass on a cord of length HANG_L from a fixed end, on a slide along
    gravity (any direction), laid at rest length: it drops, rings and
    settles at the static stretch."""
    gd = np.asarray(g_dir, float) / np.linalg.norm(g_dir)
    sc = _scene(0.3, gravity=(G * gd).tolist())
    sc.add_body(name="Top", kind="fixed")
    sc.add_body(name="Load", kind="slide", axis=gd.tolist(), position=(HANG_L * gd).tolist(), mass=HANG_M)
    sc.tendons = {"cables": [{"name": "hanger", "EA": EA, "diameter": DIAMETER, "material": CORD,
                              "damping": beta_for(HANG_L, HANG_M),
                              "nodes": [{"type": "end", "body": "Top", "point": [0, 0, 0]},
                                        {"type": "end", "body": "Load", "point": [0, 0, 0]}]}],
                  "settings": {"step": STEP}}
    return sc


# -- (2) capstan ------------------------------------------------------------------------------
CAP_R = 0.01             # m: the cord centre's radius round the post
CAP_H = 0.2              # m: each strand's length
CAP_M2 = 0.1             # kg: the inclined side's mass
CAP_CASES = {"120": (30.0, 0), "180": (90.0, 0), "540": (90.0, 1)}   # (alpha deg, extra turns)


def capstan(case="180", mu=0.2, factor=1.01):
    """Mass 1 hangs on a vertical slide from the post's left side; the cord
    goes up, over the post (POST: wrap, axis from the right-hand rule) and
    down its right side at alpha below horizontal to mass 2 on a slide
    along that strand (gravity's pull along it g sin alpha).  The wrap angle
    is pi / 2 + alpha (+ 2 pi per extra turn) - the solver finds it from the
    geometry.  m1 = factor x e^(mu theta) m2 sin alpha: under 1 it holds,
    over 1 it slips.  Laid at the static tensions (m1 g, m2 g sin alpha)."""
    alpha_deg, turns = CAP_CASES[case]
    al = math.radians(alpha_deg)
    theta = math.pi / 2 + al + 2 * math.pi * turns       # the builder's own reason for the masses only
    m2 = CAP_M2
    m1 = factor * math.exp(mu * theta) * m2 * math.sin(al)
    sc = _scene(0.25)
    sc.set_friction(CORD, "post", mu)
    sc.add_body(name="Post", kind="fixed", material="post")
    d2 = [math.cos(al), 0.0, -math.sin(al)]
    t2 = [CAP_R * math.sin(al), 0.0, CAP_R * math.cos(al)]
    sc.add_body(name="M1", kind="slide", axis=[0, 0, -1], position=[-CAP_R, 0, -CAP_H], mass=m1)
    sc.add_body(name="M2", kind="slide", axis=d2, position=(np.asarray(t2) + CAP_H * np.asarray(d2)).tolist(), mass=m2)
    sc.tendons = {"cables": [{"name": "rope", "EA": EA, "diameter": DIAMETER, "material": CORD,
                              "damping": beta_for(CAP_H, max(m1, m2)),   # the slowest mode damped (the faster ones more)
                              "pretension": [m1 * G, m2 * G * math.sin(al)],
                              "nodes": [{"type": "end", "body": "M1", "point": [0, 0, 0]},
                                        {"type": "wrap", "body": "Post", "point": [0, 0, 0],
                                         "axis": axis_for([-1, 0, 0], [0, 0, 1]), "radius": CAP_R, "turns": turns},
                                        {"type": "end", "body": "M2", "point": [0, 0, 0]}]}],
                  "settings": {"step": STEP}}
    return sc


# -- (3) tackle ----------------------------------------------------------------------------------
TK_R = 0.008             # m: the cord centre's radius round the block's pulley
TK_RD = 0.006            # m: the drum's winding radius
TK_H = 0.25              # m: the ceiling above the block's pulley axis
TK_M = 0.5               # kg: the block
TK_W = -120.0            # rad/s: the drum's speed, taking in (negative: the winding's sense pays out)
TK_RAMP, TK_T = 0.05, 0.3


def tackle(mu=0.0):
    """A cord from the ceiling's anchor down to the block's pulley (a wrap
    on the block, round its underside), up to the drum on the ceiling,
    which takes it in at TK_W after a smooth ramp.  Laid at W / 2 a strand
    with mu = 0 (the static tackle), the capstan-split statics with mu."""
    e = math.exp(mu * math.pi)
    W = TK_M * G
    Tf, Td = W / (1 + e), W * e / (1 + e)
    sc = _scene(TK_T)
    sc.set_friction(CORD, "pulley", mu)
    sc.add_body(name="Ceiling", kind="fixed")
    sc.add_body(name="Block", kind="slide", axis=[0, 0, 1], position=[0, 0, 0], mass=TK_M, material="pulley")
    sc.add_body(name="Drum", kind="driven", axis=axis_for([-1, 0, 0], [0, 0, -1]),
                position=[TK_R + TK_RD, 0, TK_H], mass=0.02, inertia=np.diag([2e-6] * 3).tolist())
    sc.add_drive(body="Drum", type="angle", angle=smooth_angle(TK_W, TK_RAMP, TK_T))
    turns = 4
    sc.tendons = {"cables": [{"name": "fall", "EA": EA, "diameter": DIAMETER, "material": CORD,
                              "damping": beta_for(TK_H, TK_M), "pretension": [Tf, Td],
                              "nodes": [{"type": "end", "body": "Ceiling", "point": [-TK_R, 0, TK_H]},
                                        {"type": "wrap", "body": "Block", "point": [0, 0, 0],
                                         "axis": axis_for([-1, 0, 0], [0, 0, -1]), "radius": TK_R},
                                        {"type": "drum", "body": "Drum", "point": [0, 0, 0],
                                         "axis": axis_for([-1, 0, 0], [0, 0, -1]), "ref": [-1, 0, 0],
                                         "radius": TK_RD, "pitch": 0.0, "anchor": 0.0, "z": 0.0,
                                         "wound": 2 * math.pi * turns}]}],
                  "settings": {"step": STEP}}
    return sc


# -- (4) drum ---------------------------------------------------------------------------------------
DR_R = 0.006             # m: the winding radius (cord centre)
DR_H = 0.15              # m: the mass below the drum's axis
DR_M = 0.3               # kg
DR_TURNS0 = 4.0          # turns wound at t = 0
DR_N = 2.0               # turns paid out
DR_T, DR_RAMP = 0.45, 0.05
DR_SETTLE = 0.1          # s: the drum still at the end this long (the mass's ring on its cord gone:
                         # zeta 0.5 at ~210 rad/s, e^-10 in 0.1 s), so the payout reads at rest


def drum(pitch=1.2e-3):
    """A drum on a driven hinge, the cord wound DR_TURNS0 turns of a helix
    of `pitch` from its anchor, leaving its side straight down to a mass on
    a vertical slide (placed under the take-off at t = 0); the drum turns
    DR_N turns paying out (a smooth start and stop): the take-off walks
    along the groove, the span leans."""
    sc = _scene(DR_T)
    a = axis_for([-1, 0, 0], [0, 0, -1])                 # the winding's sense: leaving the left side downward
    wound = 2 * math.pi * DR_TURNS0
    c = pitch / (2 * math.pi)
    y_t0 = (np.asarray(a) * c * wound)[1]                # the take-off's axial place at t = 0
    sc.add_body(name="Drum", kind="driven", axis=a, position=[0, 0, 0], mass=0.02,
                inertia=np.diag([2e-6] * 3).tolist())
    w = 2 * math.pi * DR_N / (DR_T - DR_SETTLE - DR_RAMP)  # the rate whose smooth profile turns ~DR_N turns
    tab = smooth_angle(w, DR_RAMP, DR_T, t_stop=DR_T - DR_SETTLE)
    k = (2 * math.pi * DR_N) / tab[-1][1]                # scaled to exactly DR_N turns
    sc.add_drive(body="Drum", type="angle", angle=[[t, ang * k] for t, ang in tab])
    sc.add_body(name="Mass", kind="slide", axis=[0, 0, -1], position=[-DR_R, y_t0, -DR_H], mass=DR_M)
    T0 = DR_M * G
    sc.tendons = {"cables": [{"name": "line", "EA": EA, "diameter": DIAMETER, "material": CORD,
                              "damping": beta_for(DR_H, DR_M), "pretension": T0,
                              "nodes": [{"type": "drum", "body": "Drum", "point": [0, 0, 0], "axis": a,
                                         "ref": [-1, 0, 0], "radius": DR_R, "pitch": pitch, "anchor": 0.0,
                                         "z": 0.0, "wound": wound},
                                        {"type": "end", "body": "Mass", "point": [0, 0, 0]}]}],
                  "settings": {"step": STEP}}
    return sc


# -- (5) stop ----------------------------------------------------------------------------------------
ST_GAP = 0.004           # m: the collar above the land at t = 0 (geometry: where the boxes are)
ST_M = 0.05              # kg
ST_F = 2.0               # N: a push down on top of gravity, so the stop carries a load of note
ST_BOX = 0.02            # m: the boxes' side


def _box_stl(path, extents, centre):
    import trimesh
    tm = trimesh.creation.box(extents=extents)
    tm.apply_translation(centre)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    tm.export(path)
    return os.path.basename(path)


def stop(folder=None):
    """B (a box on a vertical slide) above A (a fixed box), B's underside
    (face 'collar', normal down) ST_GAP above A's top (face 'land', normal
    up); gravity and ST_F push B down onto A.  Meshes and faces: the
    stop is two faces of the geometry (Scenario.stops), never a travel."""
    folder = folder or os.path.join(OUT, "stop")
    sc = _scene(0.2)
    s = ST_BOX
    ma = _box_stl(os.path.join(folder, "A.stl"), [s, s, s], [0, 0, -s / 2])
    mb = _box_stl(os.path.join(folder, "B.stl"), [s / 2, s / 2, s / 2], [0, 0, s / 4])
    sc.mesh_deflection = 1e-6
    sc.add_body(name="A", kind="fixed", mesh=ma,
                guides=[{"kind": "face", "name": "land", "point": [0, 0, 0], "normal": [0, 0, 1],
                         "u": [1, 0, 0], "u0": -s / 2, "u1": s / 2, "v0": -s / 2, "v1": s / 2}])
    sc.add_body(name="B", kind="slide", axis=[0, 0, 1], position=[0, 0, ST_GAP], mass=ST_M, mesh=mb,
                guides=[{"kind": "face", "name": "collar", "point": [0, 0, 0], "normal": [0, 0, -1],
                         "u": [1, 0, 0], "u0": -s / 4, "u1": s / 4, "v0": -s / 4, "v1": s / 4}])
    sc.scenario.stops = [{"body_a": "A", "face_a": "land", "body_b": "B", "face_b": "collar"}]
    sc.scenario.loads = [{"body": "B", "point": [0, 0, 0], "force": [[0.0, 0, 0, -ST_F], [1.0, 0, 0, -ST_F]]}]
    # a cord hangs from B to a weight, slack until B lands: the stop holds what B and its cord bring
    sc.add_body(name="Top", kind="fixed")
    sc.tendons = {"cables": [{"name": "tether", "EA": EA, "diameter": DIAMETER, "material": CORD,
                              "nodes": [{"type": "end", "body": "Top", "point": [0, 0, 0.2]},
                                        {"type": "end", "body": "B", "point": [0, 0, s / 2]}],
                              "slack": 2 * ST_GAP}],
                  "settings": {"step": STEP}}
    sc.save(os.path.join(folder, "scene.json"))
    return sc


# -- (6) work -----------------------------------------------------------------------------------------
WK_M = 0.3               # kg: the block
WK_MU_SLIDE = 0.2        # the block on its rail
WK_MU_VIA = 0.15         # the cord in the fairlead
WK_X = 0.3               # m: the fairlead from the block's start
WK_RD = 0.006            # m: the drum's radius
WK_HD = 0.15             # m: the drum above the fairlead
WK_W = -40.0             # rad/s: taking in
WK_T, WK_RAMP = 0.4, 0.08


def work(folder=None):
    """A block on a rail (friction WK_MU_SLIDE: the joint's parent 'Rail'),
    pulled along +x by a cord that runs to a fairlead (a via on a fixed
    body, the cord turning 90 deg up through it, friction WK_MU_VIA) and up
    to a drum taking in with a smooth start and stop.  Every joule the
    drive puts in goes to friction (the fairlead, the rail, the cord's
    damping), the block's motion and the cord's stretch."""
    sc = _scene(WK_T)
    sc.set_friction("slider", "rail", WK_MU_SLIDE)
    sc.set_friction(CORD, "fairlead", WK_MU_VIA)
    sc.add_body(name="Rail", kind="fixed", material="rail")
    sc.add_body(name="Block", kind="slide", axis=[1, 0, 0], position=[0, 0, 0], mass=WK_M, material="slider")
    sc.add_body(name="Fairlead", kind="fixed", material="fairlead")
    a = axis_for([-1, 0, 0], [0, 0, -1])
    sc.add_body(name="Drum", kind="driven", axis=a, position=[WK_X + WK_RD, 0, WK_HD], mass=0.02,
                inertia=np.diag([2e-6] * 3).tolist())
    sc.add_drive(body="Drum", type="angle", angle=smooth_angle(WK_W, WK_RAMP, WK_T, t_stop=WK_T - 0.02))
    T0 = WK_MU_SLIDE * WK_M * G
    sc.tendons = {"cables": [{"name": "pull", "EA": EA, "diameter": DIAMETER, "material": CORD,
                              "damping": beta_for(WK_X, WK_M), "pretension": [0.0, 0.0],
                              "nodes": [{"type": "end", "body": "Block", "point": [0, 0, 0]},
                                        {"type": "via", "body": "Fairlead", "point": [WK_X, 0, 0]},
                                        {"type": "drum", "body": "Drum", "point": [0, 0, 0], "axis": a,
                                         "ref": [-1, 0, 0], "radius": WK_RD, "pitch": 0.0, "anchor": 0.0,
                                         "z": 0.0, "wound": 2 * math.pi * 3}]}],
                  "joints": [{"body": "Block", "parent": "Rail"}],
                  "settings": {"step": STEP}}
    del T0
    if folder:
        sc.save(os.path.join(folder, "scene.json"))
    return sc


# -- route monitors -----------------------------------------------------------------------------------
def route_faults(folder=None):
    """Each route monitor made to fire, one cable each:
    - 'through': a cord from Top to Load routed straight through the Wall
      box (a span through a body);
    - 'unwrap': a cord round a post whose far end a slide draws up past
      the post's far side (the wrap angle goes negative);
    - 'fold': a cord through a via with a normal, its far end moved to
      behind the hole's plane;
    - 'strong': a cord with a break load under the load it holds;
    - and B started 1 mm past its stop (joint_past_stop at t = 0)."""
    folder = folder or os.path.join(OUT, "faults")
    sc = _scene(0.2, gravity=(0, 0, 0))
    s = 0.02
    sc.mesh_deflection = 1e-6
    wall = _box_stl(os.path.join(folder, "Wall.stl"), [s, s, s], [0, 0, 0])
    # the faults set apart along x (through at -0.5, unwrap at 0, fold at y 0.2, the stop at 1, the weak
    # cord at 2), so each cord meets only its own fault
    sc.add_body(name="Top", kind="fixed")
    sc.add_body(name="Wall", kind="fixed", mesh=wall, position=[-0.5, 0, 0.1])
    sc.add_body(name="Load", kind="slide", axis=[0, 0, -1], position=[-0.5, 0, 0.0], mass=0.1)
    sc.add_body(name="Post", kind="fixed")
    # steeply up and a little left, over the post's top: the line from the cord's end to Swing comes
    # to clear the post on its left above it, the wrap angle falling through 0 (round the post's
    # left side instead the cord wraps MORE - a real cord cannot jump it)
    sc.add_body(name="Swing", kind="slide", axis=[-0.3, 0, 1], position=[0.05, 0, -0.1], mass=0.1)
    sc.add_drive(body="Swing", type="velocity", velocity=1.5)
    sc.add_body(name="Plate", kind="fixed")
    sc.add_body(name="Back", kind="slide", axis=[0, 0, 1], position=[0.0, 0.3, -0.05], mass=0.1)
    sc.add_drive(body="Back", type="velocity", velocity=1.0)
    A = _box_stl(os.path.join(folder, "A.stl"), [s, s, s], [0, 0, -s / 2])
    B = _box_stl(os.path.join(folder, "B.stl"), [s / 2, s / 2, s / 2], [0, 0, s / 4])
    sc.add_body(name="A", kind="fixed", mesh=A, position=[1.0, 0, 0],
                guides=[{"kind": "face", "name": "land", "point": [0, 0, 0], "normal": [0, 0, 1],
                         "u": [1, 0, 0], "u0": -s / 2, "u1": s / 2, "v0": -s / 2, "v1": s / 2}])
    sc.add_body(name="B", kind="slide", axis=[0, 0, 1], position=[1.0, 0, -0.001], mass=0.05, mesh=B,
                guides=[{"kind": "face", "name": "collar", "point": [0, 0, 0], "normal": [0, 0, -1],
                         "u": [1, 0, 0], "u0": -s / 4, "u1": s / 4, "v0": -s / 4, "v1": s / 4}])
    sc.scenario.stops = [{"body_a": "A", "face_a": "land", "body_b": "B", "face_b": "collar"}]
    sc.add_body(name="Anchor", kind="fixed")
    sc.add_body(name="Weight", kind="slide", axis=[0, 0, -1], position=[2.0, 0, -0.2], mass=0.5)
    sc.scenario.loads = [{"body": "Weight", "point": [0, 0, 0], "force": [[0.0, 0, 0, -10.0], [1.0, 0, 0, -10.0]]}]
    sc.tendons = {
        "cables": [
            {"name": "through", "EA": EA, "diameter": DIAMETER, "material": CORD,
             "nodes": [{"type": "end", "body": "Top", "point": [-0.5, 0, 0.2]},
                       {"type": "end", "body": "Load", "point": [0, 0, 0]}]},
            {"name": "unwrap", "EA": EA, "diameter": DIAMETER, "material": CORD,
             "nodes": [{"type": "end", "body": "Post", "point": [-0.01, 0, -0.1]},
                       {"type": "wrap", "body": "Post", "point": [0, 0, 0], "axis": axis_for([-1, 0, 0], [0, 0, 1]),
                        "radius": 0.01},
                       {"type": "end", "body": "Swing", "point": [0, 0, 0]}], "slack": 0.5},
            {"name": "fold", "EA": EA, "diameter": DIAMETER, "material": CORD,
             "nodes": [{"type": "end", "body": "Plate", "point": [0, 0.2, 0.1]},
                       {"type": "via", "body": "Plate", "point": [0, 0.2, 0], "normal": [0, 0, -1]},
                       {"type": "end", "body": "Back", "point": [0, -0.1, 0]}], "slack": 0.5},
            {"name": "strong", "EA": EA, "diameter": DIAMETER, "material": CORD, "break_load": 5.0,
             "nodes": [{"type": "end", "body": "Anchor", "point": [2.0, 0, 0]},
                       {"type": "end", "body": "Weight", "point": [0, 0, 0]}]},
        ],
        "settings": {"step": 1e-3}}
    sc.save(os.path.join(folder, "scene.json"))
    return sc


# -- rung T.2: r4 from mk2's exporter --------------------------------------------------------------
# The tendon solver's step for r4: 2e-4 s.  Accuracy sets it (backward Euler is L-stable): r4's
# stroke at 1e-4 and at 2e-4 agreed on every rung-T.2 answer to 1e-4 relative or better (the
# sections' travels to 0.1 um, the cruise tensions to 0.01 %, the payouts to 0.1 um, the frames of
# the first 98 ms to 0.1 um - 2026-11-08, out/t2/run0 and run1), and 2e-4 halves the stroke's time.
R4_STEP = 2e-4
# The spans against the meshes every 20 ms of the run (tendon settings.route_interval): one check
# of r4's 51 spans against its seven 0.3 M face meshes is ~1 s, the solve ~0.07 s a millisecond of
# stroke; every 20 ms is 25 poses over the 0.49 s stroke, D (the fastest section, ~0.27 m/s at the
# cruise) at most 5.5 mm on between two.  A route through resin is a fault of a pose: it lasts as
# long as the pose does (the design check, G.1, holds the geometry at f 0, 0.5 and 1 besides).
R4_ROUTE_INTERVAL = 0.02
R4_HOLD = 0.005          # s held at the stroke's end (rung 4.4's EXTEND_HOLD)


def _mk2():
    import level4
    return level4.exporter()


def r4_stroke(step=R4_STEP, route_interval=R4_ROUTE_INTERVAL, hold=R4_HOLD, name="T2_r4_stroke"):
    """Rung T.2's scene: r4 as mk2's exporter writes it for the tendon
    mode - A, the foot and the bulkhead fixed, B, C and D+tip on slides,
    the drum driven; per column the drive and chain A-C as one route
    ACE_i (the hub, the finger's rounded fairlead, A's top hole, the
    tackle's U round B's web fillets, A's top anchor - its capstan wraps
    a via with mechanics' turns - B's top hole, C's base anchor), chain
    B-D BD_i (B's base anchor, C's top hole, D's base anchor) and the
    blade strings S_i (the barrel, the skirt's rounded fairlead, the
    bulkhead's hole, the tip's hole, the knot); each run laid at its
    frictionless static tension on the routes, the strings snug; the
    stops as face pairs.  The one input is the drum's angle, turned from
    routes.drum_angle(L, 0) to (L, 1) on routes.stroke over L.
    extension_time after the exporter's 20 ms settle (rung 4.4's: its
    time axis is 4.4a's), then held `hold` s, the table at the step's
    spacing.  Nothing says how far anything moves.  The cords carry no
    material damping (the design gives none).  Returns (Scene, answer):
    the exporter's expected (the routes' statics, each segment's role,
    the nodes' places) with the layout and the stroke."""
    ex = _mk2()
    L = ex.layout("r4")
    path, expected = ex.export("r4", f0=0.0, f1=1.0, hold=hold, tendons=True, step=step, name=name)
    sc = Scene.load(path)
    sc.tendons["settings"]["route_interval"] = float(route_interval)
    sc.save(path)
    return sc, dict(expected, layout=L)


def r4_broken(hold=R4_HOLD):
    """r4 collapsed, held, with BD_0's two nodes in C's top hole moved a
    hole's diameter (mechanics' cord_hole_diameter) down C's land, in
    C's frame: its way through C's wall runs through resin where the part
    has no hole.  A deliberately broken route (a test variant, not mk2):
    route_through_body must fire on it, and only on it."""
    ex = _mk2()
    L = ex.layout("r4")
    path, expected = ex.export("r4", f0=0.0, hold=hold, tendons=True, step=R4_STEP, name="T2_r4_broken")
    sc = Scene.load(path)
    cab = next(c for c in sc.tendons["cables"] if c["name"] == "BD_0")
    at = expected["at"]["BD_0"]
    moved = []
    for k in (at["C_top_out"], at["C_top_out"] + 1):
        cab["nodes"][k]["point"][2] -= L.p.cord_hole_diameter * 1e-3
        moved.append(k)
    sc.save(os.path.join(os.path.dirname(path), "scene.json"))
    return sc, dict(expected, layout=L, moved=("BD_0", moved))
