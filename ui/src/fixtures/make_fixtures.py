"""The decoder tests' fixtures: chunks encoded by the server's own encoder
(server/frames.py encode_chunk), so decode.test.ts checks the TypeScript
decoder against the bytes the server really sends, not against a second
encoder written alongside it.  The fixtures are committed; they were made
with the Python server's package (its `server/` folder, on the path as
PYTHON_UI below), the reference the binary's server reproduces.  To
regenerate after a protocol change:

    PYTHON_UI=<the Python engine's ui folder> python3 src/fixtures/make_fixtures.py

Writes chunk.bin + chunk.json (the same frames as plain numbers, float32-
rounded) and mesh.bin + mesh.json.  The source is synthetic and small: two
bodies, two cables, three frames, and the second cable's point count changes
from frame to frame (1, 2, 5 points) - the tendon mode's case, and the one
that exercises the per-record padding."""

import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
UI = os.environ["PYTHON_UI"]   # the folder holding the Python server's `server` package
sys.path[:0] = [os.path.dirname(UI), UI]

from server import frames as F  # noqa: E402
from server import meshes as M  # noqa: E402


class Source:
    def __init__(self):
        rng = np.random.default_rng(7)
        self.recs = []
        for i, m2 in enumerate((1, 2, 5)):
            cab = [F.CablePolyline(rng.normal(size=(4, 3)).astype("f4"), rng.uniform(0, 3, 3).astype("f4"),
                                   np.array([0, 1, 4, 3], np.uint8)),
                   F.CablePolyline(rng.normal(size=(m2, 3)).astype("f4"), rng.uniform(0, 3, m2 - 1).astype("f4"),
                                   np.arange(m2, dtype=np.uint8) % 5)]
            q = rng.normal(size=(2, 4))
            q /= np.linalg.norm(q, axis=1, keepdims=True)
            self.recs.append(F.Record(10 + i, 0.001 * (10 + i), rng.normal(size=(2, 3)).astype("f4"),
                                      q.astype("f4"), rng.normal(size=2).astype("f4"), cab))

    def __len__(self):
        return len(self.recs)

    def record(self, i):
        return self.recs[i]


def f32(a):
    return [float(v) for v in np.asarray(a, "f4").ravel()]


def main():
    src = Source()
    buf = F.encode_chunk(src, 0, len(src))
    head, recs = F.decode_chunk(buf)          # the reference decoder agrees with itself first
    with open(os.path.join(HERE, "chunk.bin"), "wb") as f:
        f.write(buf)
    out = {"header": head, "frames": [{"frame": r.frame, "t": float(np.float32(r.t)), "X": f32(r.X), "Q": f32(r.Q),
                                       "angle": f32(r.angle),
                                       "cables": [{"points": f32(c.points), "tension": f32(c.tension),
                                                   "state": [int(s) for s in c.state]} for c in r.cables]}
                                      for r in recs]}
    with open(os.path.join(HERE, "chunk.json"), "w") as f:
        json.dump(out, f, indent=1)
    v = np.array([[0, 0, 0], [1, 0, 0], [0, 1, 0], [0, 0, 1]], "<f4")
    fc = np.array([[0, 1, 2], [0, 1, 3], [0, 2, 3], [1, 2, 3]], "<u4")
    with open(os.path.join(HERE, "mesh.bin"), "wb") as f:
        f.write(M.encode(v, fc))
    with open(os.path.join(HERE, "mesh.json"), "w") as f:
        json.dump({"vertices": f32(v), "faces": [int(x) for x in fc.ravel()]}, f)
    print(f"chunk.bin {len(buf)} bytes, {len(recs)} frames")


if __name__ == "__main__":
    main()
