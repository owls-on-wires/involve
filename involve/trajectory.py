"""The trajectory: what a run writes (INVOLVE-GOAL.md, "Boundary: files,
not language": every body's pose, every cable particle's position, every
constraint force, at a fixed output rate; plus events.csv and summary.md).

Format version 1 (rung P.2), one numpy `.npz` file, `trajectory.npz`:

    involve_trajectory   int, the format version (TRAJECTORY_VERSION)
    meta                 a JSON string: {"bodies": [names], "cables": [{name,
                         start, end, s: [arc position of each particle as
                         laid]}], "scene": path, "involve": package version,
                         "output_rate": Hz, "substep": s, ...}
    t        [F]         frame times (s)
    X, V, W  [F, nb, 3]  body com positions, linear and angular velocities (world)
    Q        [F, nb, 4]  body orientations (x y z w)
    angle    [F, nb]     a hinge's / driven body's angle about its axis (rad)
    x        [F, n, 3]   particle positions (world)
    tension  [F, n]      segment tensions (segment i joins particles i and i + 1 of a cable; a cable's last entry is 0)
    ctype    [F, n]      particle state: free / fixed / pin / stick / slip (solver.C_*)
    cbody    [F, n]      the body a particle is pinned to or touches (-1 none)
    reaction [F, n, 3]   the reaction the constraint on a particle applies (N, world)
    bb_depth_end [F, ns] each body-body contact sample's depth at the substep's end (m; ns may be 0)
    motor_torque  [F, nb] a motor's applied torque about its hinge's axis (N m; 0 with no motor; rung P.5)
    motor_current [F, nb] its current from the drive's current line (A; NaN if it declares none)

Every array is float64 (positions and forces) or int32 (ctype, cbody), so
a frame written and read back is the solver's state to the bit.  The
reader refuses any other version.  F frames, nb bodies, n particles of all
cables in order (meta's start / end per cable), ns body-body samples.

events.csv and summary.md are written beside it by monitors.write_events_csv
and monitors.write_summary.
"""

import json

import numpy as np

TRAJECTORY_VERSION = 1

# the per-frame arrays: name -> (dtype, per-frame shape from (nb, n, ns))
FIELDS = {
    "X": (np.float64, lambda nb, n, ns: (nb, 3)),
    "Q": (np.float64, lambda nb, n, ns: (nb, 4)),
    "V": (np.float64, lambda nb, n, ns: (nb, 3)),
    "W": (np.float64, lambda nb, n, ns: (nb, 3)),
    "angle": (np.float64, lambda nb, n, ns: (nb,)),
    "x": (np.float64, lambda nb, n, ns: (n, 3)),
    "tension": (np.float64, lambda nb, n, ns: (n,)),
    "ctype": (np.int32, lambda nb, n, ns: (n,)),
    "cbody": (np.int32, lambda nb, n, ns: (n,)),
    "reaction": (np.float64, lambda nb, n, ns: (n, 3)),
    "bb_depth_end": (np.float64, lambda nb, n, ns: (ns,)),
    "motor_torque": (np.float64, lambda nb, n, ns: (nb,)),
    "motor_current": (np.float64, lambda nb, n, ns: (nb,)),
}


class TrajectoryError(ValueError):
    pass


class Trajectory:
    """Frames of a run.  Build with `Trajectory(meta)` (or `from_solver`),
    `add(state)` once per output frame (a Solver.state() dict, or any dict
    with the FIELDS and "t"), `save(path)`; read with `Trajectory.load`."""

    def __init__(self, meta):
        self.meta = dict(meta)
        self.nb = len(self.meta.get("bodies", []))
        self.n = int(sum(c["end"] - c["start"] for c in self.meta.get("cables", [])))
        self.ns = int(self.meta.get("samples", 0))
        self.t = []
        self.frames = {k: [] for k in FIELDS}

    @classmethod
    def from_solver(cls, solver, **extra):
        """The meta of a solver's scene: body names, each cable's particle
        range and laid arc positions, the body-body sample count."""
        meta = {"bodies": [b.name for b in solver.scene.bodies],
                "cables": [{"name": i["name"], "start": int(i["start"]), "end": int(i["end"]),
                            "s": [float(v) for v in i["s"]]} for i in solver.cable_info],
                "samples": int(solver.ns),
                "substep": float(solver.dt),
                "scene": solver.scene.path}
        meta.update(extra)
        return cls(meta)

    def add(self, state):
        self.t.append(float(state["t"]))
        for k, (dt, shape) in FIELDS.items():
            a = np.asarray(state[k], dtype=dt).reshape(shape(self.nb, self.n, self.ns))
            # a copy: on Warp's CPU backend a state's arrays are views of the
            # solver's buffers, which the next substep overwrites
            self.frames[k].append(a.copy())

    def __len__(self):
        return len(self.t)

    def __getitem__(self, k):
        """The [F, ...] array of one field (or "t")."""
        if k == "t":
            return np.asarray(self.t, np.float64)
        dt, shape = FIELDS[k]
        if not self.frames[k]:
            return np.zeros((0,) + shape(self.nb, self.n, self.ns), dt)
        return np.stack(self.frames[k])

    def cable(self, name):
        """(start, end) particle range of a cable."""
        c = next(c for c in self.meta["cables"] if c["name"] == name)
        return c["start"], c["end"]

    def body(self, name):
        return self.meta["bodies"].index(name)

    def save(self, path):
        from . import __version__
        meta = dict(self.meta, involve=__version__)
        arrays = {k: self[k] for k in FIELDS}
        np.savez_compressed(path, involve_trajectory=np.int64(TRAJECTORY_VERSION),
                            meta=np.array(json.dumps(meta, sort_keys=True)), t=self["t"], **arrays)
        return path

    @classmethod
    def load(cls, path):
        with np.load(path, allow_pickle=False) as z:
            if "involve_trajectory" not in z.files:
                raise TrajectoryError(f"{path}: not an Involve trajectory (no format version)")
            v = int(z["involve_trajectory"])
            if v != TRAJECTORY_VERSION:
                raise TrajectoryError(f"{path}: trajectory version {v} (this reader: {TRAJECTORY_VERSION})")
            tr = cls(json.loads(str(z["meta"])))
            t = z["t"]
            arrays = {k: z[k] for k in FIELDS}
        tr.t = [float(v) for v in t]
        for k, (dt, shape) in FIELDS.items():
            a = arrays[k]
            if a.dtype != dt or a.shape[1:] != shape(tr.nb, tr.n, tr.ns) or len(a) != len(t):
                raise TrajectoryError(f"{path}: field {k} is {a.dtype} {a.shape}")
            tr.frames[k] = list(a)
        return tr
