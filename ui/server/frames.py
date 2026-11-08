"""Frames: reading a trajectory, and the frame encoding the client decodes.

Reading.  involve.trajectory.Trajectory.load decompresses every field of
the file (V, W, reaction, bb_depth_end, motor_* as well) into per-frame
float64 lists; the display needs six of them.  TrajectoryView is the
adapter: the same file, the same version key and TRAJECTORY_VERSION check,
the same FIELDS table for each array's dtype and per-frame shape (all
imported from involve.trajectory, so a format change there is caught here),
but each field loaded only when first asked for and held as float32 (the
display's precision, half the memory).  tests/test_server.py holds it
equal to Trajectory.load.

Encoding (PROTOCOL.md, "Frames").  A chunk is a self-describing binary
message: magic, a JSON header, a record-offset table, then one RECORD per
frame.  A record carries one frame's state in a source-neutral form - each
body's com position, orientation and hinge angle, then each cable as a
polyline of m points with its m - 1 segment tensions and m contact-state
bytes.  The particle solver's cables are fixed-length polylines (meta's
start..end); the tendon mode's routes (involve/tendon.py, being built) are
polylines whose point count can change from frame to frame - every record
says its own m, so either source encodes the same way.

The live seam (phase 2).  `encode_chunk` takes any FrameSource (len() and
record(i) -> Record); a live run is a FrameSource that grows.  Pushing a
live run over a WebSocket is: the runner (or a tap on involve.run's frame
loop) appends Records, and the server sends encode_chunk(source, i, 1) -
the same bytes a fetched chunk holds - for each new frame.  app.py marks
where the route goes.
"""

import json
import struct
import threading
from dataclasses import dataclass

import numpy as np

from involve.trajectory import FIELDS, TRAJECTORY_VERSION, TrajectoryError

MAGIC = b"IVF1"
PROTOCOL = 1
ALIGN = 4
# What the display reads, and its wire type: float32 for positions and
# forces (display precision), uint8 for the contact state (solver.C_*: 0..4).
DISPLAY_FIELDS = {"X": np.float32, "Q": np.float32, "angle": np.float32, "x": np.float32,
                  "tension": np.float32, "ctype": np.uint8}


@dataclass
class CablePolyline:
    points: np.ndarray        # [m, 3] float32, world (m)
    tension: np.ndarray       # [m - 1] float32, segment i joins points i and i + 1 (N)
    state: np.ndarray         # [m] uint8, solver.C_* (0 where a source has none)


@dataclass
class Record:
    frame: int
    t: float
    X: np.ndarray             # [nb, 3] com positions
    Q: np.ndarray             # [nb, 4] x y z w
    angle: np.ndarray         # [nb]
    cables: list              # [CablePolyline], in the scene summary's cable order


def read_head(path):
    """(meta, t) of a trajectory, reading only those two members."""
    with np.load(path, allow_pickle=False) as z:
        _check_version(path, z)
        return json.loads(str(z["meta"])), np.asarray(z["t"], np.float64)


def _check_version(path, z):
    if "involve_trajectory" not in z.files:
        raise TrajectoryError(f"{path}: not an Involve trajectory (no format version)")
    v = int(z["involve_trajectory"])
    if v != TRAJECTORY_VERSION:
        raise TrajectoryError(f"{path}: trajectory version {v} (this reader: {TRAJECTORY_VERSION})")


class TrajectoryView:
    """A trajectory file as a FrameSource, its fields loaded on demand."""

    def __init__(self, path):
        self.path = path
        self.meta, self.t = read_head(path)
        self.nb = len(self.meta.get("bodies", []))
        self.cables = [(int(c["start"]), int(c["end"])) for c in self.meta.get("cables", [])]
        self.n = sum(e - s for s, e in self.cables)
        self.ns = int(self.meta.get("samples", 0))
        self._a = {}
        self._lock = threading.Lock()

    def __len__(self):
        return len(self.t)

    def field(self, k):
        with self._lock:
            if k not in self._a:
                dt, shape = FIELDS[k]
                with np.load(self.path, allow_pickle=False) as z:
                    a = z[k]
                if a.dtype != dt or a.shape[1:] != shape(self.nb, self.n, self.ns) or len(a) != len(self.t):
                    raise TrajectoryError(f"{self.path}: field {k} is {a.dtype} {a.shape}")
                want = DISPLAY_FIELDS[k]
                if want == np.uint8 and a.size and (a.min() < 0 or a.max() > 255):
                    raise TrajectoryError(f"{self.path}: {k} outside 0..255")
                self._a[k] = np.ascontiguousarray(a, dtype=want)
            return self._a[k]

    def record(self, i):
        x, T, ct = self.field("x")[i], self.field("tension")[i], self.field("ctype")[i]
        # a cable's tension entries: one per particle, segment j joining j
        # and j + 1, the last 0 (trajectory.py) - its m - 1 segments
        cab = [CablePolyline(x[s:e], T[s:max(e - 1, s)], ct[s:e]) for s, e in self.cables]
        return Record(int(i), float(self.t[i]), self.field("X")[i], self.field("Q")[i],
                      self.field("angle")[i], cab)

    def tension_range(self):
        """(max over the run, per cable max) of the segment tensions."""
        T = self.field("tension")
        per = [float(T[:, s:max(e - 1, s)].max(initial=0.0)) for s, e in self.cables]
        return max(per, default=0.0), per


def _pad(n):
    return (-n) % ALIGN


def encode_record(r):
    nb = len(r.X)
    parts = [struct.pack("<If", r.frame, r.t),
             np.asarray(r.X, "<f4").reshape(nb, 3).tobytes(),
             np.asarray(r.Q, "<f4").reshape(nb, 4).tobytes(),
             np.asarray(r.angle, "<f4").reshape(nb).tobytes()]
    for c in r.cables:
        m = len(c.points)
        if len(c.tension) != max(m - 1, 0) or len(c.state) != m:
            raise ValueError(f"cable polyline of {m} points with {len(c.tension)} tensions, {len(c.state)} states")
        parts += [struct.pack("<I", m), np.asarray(c.points, "<f4").reshape(m, 3).tobytes(),
                  np.asarray(c.tension, "<f4").tobytes(), np.asarray(c.state, np.uint8).tobytes(),
                  b"\0" * _pad(m)]
    return b"".join(parts)


def encode_chunk(source, first, count):
    """Frames first .. first + count - 1 of a FrameSource (clamped to its
    length) as one chunk."""
    first = max(0, int(first))
    count = max(0, min(int(count), len(source) - first))
    recs = [encode_record(source.record(i)) for i in range(first, first + count)]
    nb = len(source.record(first).X) if count else 0
    nc = len(source.record(first).cables) if count else 0
    head = json.dumps({"protocol": PROTOCOL, "first": first, "count": count, "bodies": nb, "cables": nc},
                      separators=(",", ":")).encode()
    head += b" " * _pad(len(head))
    offsets = np.zeros(count + 1, "<u4")
    offsets[1:] = np.cumsum([len(r) for r in recs])
    return b"".join([MAGIC, struct.pack("<I", len(head)), head, offsets.tobytes()] + recs)


def decode_chunk(buf):
    """The reference decoder (the TypeScript one in app/ mirrors it):
    (header, [Record])."""
    mv = memoryview(buf)
    if bytes(mv[:4]) != MAGIC:
        raise ValueError("not an Involve frame chunk")
    (hl,) = struct.unpack_from("<I", mv, 4)
    head = json.loads(bytes(mv[8:8 + hl]))
    if head["protocol"] != PROTOCOL:
        raise ValueError(f"frame protocol {head['protocol']}")
    count, nb, nc = head["count"], head["bodies"], head["cables"]
    o = 8 + hl
    offsets = np.frombuffer(buf, "<u4", count + 1, o)
    base = o + 4 * (count + 1)
    out = []
    for k in range(count):
        p = base + int(offsets[k])
        frame, t = struct.unpack_from("<If", mv, p)
        p += 8
        X = np.frombuffer(buf, "<f4", nb * 3, p).reshape(nb, 3); p += 12 * nb
        Q = np.frombuffer(buf, "<f4", nb * 4, p).reshape(nb, 4); p += 16 * nb
        A = np.frombuffer(buf, "<f4", nb, p); p += 4 * nb
        cabs = []
        for _ in range(nc):
            (m,) = struct.unpack_from("<I", mv, p); p += 4
            P = np.frombuffer(buf, "<f4", m * 3, p).reshape(m, 3); p += 12 * m
            T = np.frombuffer(buf, "<f4", max(m - 1, 0), p); p += 4 * max(m - 1, 0)
            S = np.frombuffer(buf, np.uint8, m, p); p += m + _pad(m)
            cabs.append(CablePolyline(P, T, S))
        if p != base + int(offsets[k + 1]):
            raise ValueError(f"record {k} is {p - base - int(offsets[k])} bytes, its offsets say "
                             f"{int(offsets[k + 1] - offsets[k])}")
        out.append(Record(frame, t, X, Q, A, cabs))
    return head, out


def record_bytes(nb, points_per_cable):
    """The size of one record (fixed-length cables): sizing chunks."""
    return 8 + 32 * nb + sum(4 + 12 * m + 4 * max(m - 1, 0) + m + _pad(m) for m in points_per_cable)
