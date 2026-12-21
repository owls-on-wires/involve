"""The design check's NOTED rows (rung AN.13, 2.0.0's item 5): three rows the
check notes itself (`Finding::note` in `crates/design/src/lib.rs`), each never
a warning or a refusal, each a pair here, a noted scene and its clean peer.
Each is made from a fixture already under `tests/design/`, with one change:

- a law with no `point` (class `law`, region `law incline: no point`):
  `law/jam_clear` (its wedge's law has a `point` and a `mu`, no finding of
  the class) with its `point` and its `mu` taken out (a `mu` is refused
  without a `point`): `law_no_point`, NOTED, "the profile is drawn from the
  follower's origin; give `point`"; `law_point` is `law/jam_clear` as it is,
  none;
- a force law's point outside every mesh of its body (class `spring`, the
  force laws' class, region `force pad: point_a`): `force/bumper_touching`
  (a bumper between a slide and the frame, no finding of the class) with a
  box mesh on each body (40 x 40 x 10 mm), the frame's top face through `point_b` and the
  part's bottom face OFF above `point_a`: `force_point_off` (OFF = 1 mm,
  NOTED, the distance 1.000 mm) and `force_point_on` (OFF = 0, `point_a`
  on the face, none).  The meshes alone change; the bumper and the run do
  not;
- a cord touching nothing (class `cord_clearance`, region `stay/touches
  nothing`): `cord_clearance/clear` (a cord from a fixed top to a load, no
  finding of the class) with a second cord `stay` from the fixed `Top` to
  the fixed `Block`, its end above the block's top face by RISE:
  `cord_touches_nothing` (RISE = 1 mm, NOTED) and `cord_on_block` (RISE = 0,
  the end on the face, none).  The block's top face is the f32 of 5 mm,
  1.1e-10 m under the end: within the touch tolerance (the scene's
  `mesh_deflection`, 1 um).

    python3 -I tests/design/noted/make.py

writes the scenes beside it (as Involve's writer writes them: indented by
one, no newline at the end, the base's fields in their order) and
`fixtures.json`; no test runs it.
"""
import copy
import json
import os
import shutil
import struct

HERE = os.path.dirname(os.path.abspath(__file__))
DESIGN = os.path.dirname(HERE)
OFF = 0.001
RISE = 0.001
HALF = 0.005
# the force pair's boxes, 40 x 40 x 10 mm: the part's 0.1 kg in them is 6250 kg/m^3, inside the
# `plausible` class's density range, as a 10 mm cube's 1e5 kg/m^3 is not
WIDE = 0.02


def base(rel):
    with open(os.path.join(DESIGN, rel, "scene.json")) as f:
        return json.load(f)


def box_stl(lo, hi):
    """A binary STL of the box from corner lo to hi, its normals outward
    (`force/make.py`'s)."""
    tris = []
    for ax in range(3):
        u, v = (ax + 1) % 3, (ax + 2) % 3
        for side, w in ((-1.0, lo[ax]), (1.0, hi[ax])):
            n = [0.0, 0.0, 0.0]
            n[ax] = side

            def pt(a, b):
                p = [0.0, 0.0, 0.0]
                p[ax], p[u], p[v] = w, a, b
                return p
            c = [pt(lo[u], lo[v]), pt(hi[u], lo[v]), pt(hi[u], hi[v]), pt(lo[u], hi[v])]
            order = [(0, 1, 2), (0, 2, 3)] if side > 0 else [(0, 2, 1), (0, 3, 2)]
            for i, j, k in order:
                tris.append((n, c[i], c[j], c[k]))
    out = b"involve design fixture: a box".ljust(80, b" ") + struct.pack("<I", len(tris))
    for n, a, b, c in tris:
        out += struct.pack("<12fH", *n, *a, *b, *c, 0)
    return out


def named(sc, name):
    return next(b for b in sc["bodies"] if b["name"] == name)


def with_mesh(b, mesh):
    """b with its `mesh` set after `kind`, as the writer writes it."""
    out = {}
    for k, v in b.items():
        out[k] = v
        if k == "kind":
            out["mesh"] = mesh
    b.clear()
    b.update(out)


def law(point):
    sc = base("law/jam_clear")
    if not point:
        for k in ("point", "mu"):
            del sc["laws"][0][k]
    return sc, {}


def force(off):
    sc = base("force/bumper_touching")
    pad = sc["forces"][0]
    pb = pad["point_b"][2]
    with_mesh(named(sc, "Part"), "part.stl")
    with_mesh(named(sc, "Frame"), "frame.stl")
    meshes = {
        "part.stl": box_stl((-WIDE, -WIDE, off), (WIDE, WIDE, off + 2 * HALF)),
        "frame.stl": box_stl((-WIDE, -WIDE, pb - 2 * HALF), (WIDE, WIDE, pb)),
    }
    return sc, meshes


def cord(rise):
    sc = base("cord_clearance/clear")
    stay = copy.deepcopy(sc["cords"][0])
    stay["name"] = "stay"
    stay["nodes"][1]["body"] = "Block"
    stay["nodes"][1]["point"] = [HALF, 0, HALF + rise]
    sc["cords"].append(stay)
    with open(os.path.join(DESIGN, "cord_clearance", "clear", "Block.stl"), "rb") as f:
        return sc, {"Block.stl": f.read()}


FIXTURES = [
    ("law_no_point", law(False), "law", "NOTED",
     "law/jam_clear without its point (and its mu, refused without one): the profile is drawn from the follower's origin"),
    ("law_point", law(True), "law", "none",
     "law/jam_clear as it is, its point given"),
    ("force_point_off", force(OFF), "spring", "NOTED",
     "the bumper's point_a 1 mm under its part's mesh: outside every mesh of its body"),
    ("force_point_on", force(0.0), "spring", "none",
     "point_a on the part's bottom face, point_b on the frame's top face"),
    ("cord_touches_nothing", cord(RISE), "cord_clearance", "NOTED",
     "a stay from the fixed Top to the fixed Block, its end 1 mm above the block: every node on a fixed body and outside every mesh"),
    ("cord_on_block", cord(0.0), "cord_clearance", "none",
     "the stay's end on the block's top face: it touches a part"),
]

out = []
for name, (sc, meshes), cls, want, why in FIXTURES:
    d = os.path.join(HERE, name)
    if os.path.isdir(d):
        shutil.rmtree(d)
    os.makedirs(d)
    for mesh, data in meshes.items():
        with open(os.path.join(d, mesh), "wb") as f:
            f.write(data)
    with open(os.path.join(d, "scene.json"), "w") as f:
        f.write(json.dumps(sc, indent=1))
    out.append({"scene": f"noted/{name}/scene.json", "class": cls, "want": want, "why": why})
with open(os.path.join(HERE, "fixtures.json"), "w") as f:
    json.dump(out, f, indent=1)
    f.write("\n")
