"""Meshes: a body's STL as an indexed triangle mesh, decimated on request,
cached on disk.

r4's meshes are 0.3 M faces each (the drum 320 k, ~15 MB of STL apiece):
a browser draws a dozen of them, but has no use for every facet of a
groove at the zoom a whole assembly is seen at.  So a mesh is served at a
level of detail - a face budget - and decimated server-side by quadric
edge collapse: VTK's vtkQuadricDecimation (VTK is already in the
environment, for mk2's renders), ~2.5 s for the 320 k-face drum, once -
the result is cached.  Not fast-quadric-mesh-simplifier (fast_simplification,
tried first): its collapse refuses any move that leaves a triangle with
near-parallel edges, and a revolved CAD mesh is made of such slivers (a
1024-section cylinder's cap fan, a section's walls), so it removed nothing
from the capstan's cylinder and 4 % of r4's A.  `faces=0` (or a budget at
or over the mesh's own count) is the mesh as written.

Binary STL is read with numpy alone (the 50-byte record), ASCII through
trimesh (the ladder's generators write binary; trimesh is Involve's own
dependency).  Vertices are welded by exact coordinate (an STL repeats
each vertex per face; an exporter's mesh shares them bit for bit).

The cache key is the STL's real path, size and mtime plus the budget, so a
re-exported mesh (mk2's are named by content hash anyway) is never served
stale; entries are .ivm files in the cache folder (git-ignored)."""

import hashlib
import os
import struct
import threading

import numpy as np

from .paths import check, real

MAGIC = b"IVM1"
# The default level of detail: faces per body.  A dozen bodies at this is
# ~0.6 M triangles on the GPU - a laptop's browser renders that at frame
# rate - and 50 k faces still shows a drum's grooves.
DISPLAY_FACES = 50_000
STL_HEADER = 80
STL_RECORD = np.dtype([("n", "<f4", 3), ("v", "<f4", (3, 3)), ("attr", "<u2")])

_locks = {}
_locks_lock = threading.Lock()


def stl_face_count(path):
    """The face count of an STL without reading it (binary: the header's
    count, checked against the file size; ASCII: by reading)."""
    size = os.path.getsize(path)
    with open(path, "rb") as f:
        head = f.read(STL_HEADER + 4)
    if len(head) == STL_HEADER + 4:
        (n,) = struct.unpack_from("<I", head, STL_HEADER)
        if STL_HEADER + 4 + n * STL_RECORD.itemsize == size:
            return int(n)
    return int(len(read_stl(path)[1]))


def read_stl(path):
    """(vertices [nv, 3] float32, faces [nf, 3] uint32), welded."""
    size = os.path.getsize(path)
    with open(path, "rb") as f:
        head = f.read(STL_HEADER + 4)
        n = struct.unpack_from("<I", head, STL_HEADER)[0] if len(head) == STL_HEADER + 4 else -1
        if STL_HEADER + 4 + n * STL_RECORD.itemsize == size:
            tri = np.fromfile(f, STL_RECORD, n)["v"].reshape(-1, 3)
        else:
            tri = None
    if tri is None:
        import trimesh
        m = trimesh.load(path, file_type="stl", process=False)
        tri = np.asarray(m.vertices, np.float32)[np.asarray(m.faces)].reshape(-1, 3)
    # weld: identical coordinates are one vertex (the bytes of a float32
    # triple as one 12-byte key; -0.0 and 0.0 differ, harmlessly)
    key = np.ascontiguousarray(tri).view(np.dtype((np.void, 12))).ravel()
    _, first, inv = np.unique(key, return_index=True, return_inverse=True)
    verts = tri[first]
    faces = inv.reshape(-1, 3).astype(np.uint32)
    return verts, faces


def decimate(verts, faces, budget):
    """The mesh at no more than `budget` faces (quadric decimation, the
    volume preserved); itself if already within it."""
    if budget <= 0 or len(faces) <= budget:
        return verts, faces
    import vtk
    from vtk.util.numpy_support import numpy_to_vtk, numpy_to_vtkIdTypeArray, vtk_to_numpy
    pts = vtk.vtkPoints()
    pts.SetData(numpy_to_vtk(np.asarray(verts, np.float64), deep=True))
    cells = vtk.vtkCellArray()
    cells.SetData(numpy_to_vtkIdTypeArray(np.arange(0, 3 * len(faces) + 1, 3, dtype=np.int64), deep=True),
                  numpy_to_vtkIdTypeArray(np.asarray(faces, np.int64).ravel(), deep=True))
    pd = vtk.vtkPolyData()
    pd.SetPoints(pts)
    pd.SetPolys(cells)
    q = vtk.vtkQuadricDecimation()
    q.SetInputData(pd)
    q.SetTargetReduction(1.0 - budget / len(faces))
    q.VolumePreservationOn()
    q.Update()
    o = q.GetOutput()
    v = vtk_to_numpy(o.GetPoints().GetData()).astype(np.float32)
    f = vtk_to_numpy(o.GetPolys().GetConnectivityArray()).reshape(-1, 3).astype(np.uint32)
    return v, f


def encode(verts, faces):
    return b"".join([MAGIC, struct.pack("<II", len(verts), len(faces)),
                     np.asarray(verts, "<f4").tobytes(), np.asarray(faces, "<u4").tobytes()])


def decode(buf):
    """(vertices, faces) of an IVM1 buffer: the reference decoder."""
    if bytes(buf[:4]) != MAGIC:
        raise ValueError("not an Involve mesh")
    nv, nf = struct.unpack_from("<II", buf, 4)
    v = np.frombuffer(buf, "<f4", nv * 3, 12).reshape(nv, 3)
    f = np.frombuffer(buf, "<u4", nf * 3, 12 + 12 * nv).reshape(nf, 3)
    return v, f


def mesh_bytes(path, roots, cache_dir, budget=DISPLAY_FACES):
    """(IVM1 bytes, face count) of the STL at `path` (under a root) at a
    face budget, from the cache when it is there."""
    check(path, roots)
    st = os.stat(path)
    key = hashlib.sha1(f"{real(path)}|{st.st_size}|{st.st_mtime_ns}|{int(budget)}".encode()).hexdigest()[:20]
    cpath = os.path.join(cache_dir, "meshes", key + ".ivm") if cache_dir else None
    with _locks_lock:
        lock = _locks.setdefault(key, threading.Lock())
    with lock:      # one decimation per mesh and budget, however many requests ask at once
        if cpath and os.path.exists(cpath):
            with open(cpath, "rb") as f:
                buf = f.read()
            return buf, struct.unpack_from("<II", buf, 4)[1]
        v, f = decimate(*read_stl(path), int(budget))
        buf = encode(v, f)
        if cpath:
            os.makedirs(os.path.dirname(cpath), exist_ok=True)
            tmp = f"{cpath}.{os.getpid()}.{threading.get_ident()}.tmp"
            with open(tmp, "wb") as fh:
                fh.write(buf)
            os.replace(tmp, cpath)
        return buf, len(f)
