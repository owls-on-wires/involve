"""Writes the three parts of this example as STL files (metres, each in its
body's frame) and prints the hook's and the lid's mass, centre of mass and
inertia about it, at the densities named below (steel and aluminium),
which scene.json carries: hook.stl, the hook from its pivot (the tooth's
lip at its foot, over the lid's front edge); lid.stl, the lid from its
hinge out along +x, its top at the hinge's height (its front top edge is
the `nose` guide's point); frame.stl, the block the hook's back rests on
when it is shut.  Python's standard library only: python3 make_meshes.py."""

import math
import struct

STEEL = 7850.0
ALUMINIUM = 2700.0
# the lid: a plate 100 mm long, 60 mm wide, 3 mm thick, its top at the hinge's height
LENGTH, WIDTH, THICK = 0.1, 0.06, 0.003


def prism(profile, w):
    """The convex polygon `profile` (x, z, counter-clockwise seen from -y)
    extruded from y = -w / 2 to w / 2, as facets wound counter-clockwise
    seen from outside: its two caps fanned from the first vertex, and a
    quad a side."""
    lo, hi = -w / 2, w / 2
    n = len(profile)
    tris = []
    for k in range(1, n - 1):
        a, b, c = profile[0], profile[k], profile[k + 1]
        # seen from -y (x right, z up) counter-clockwise is the -y cap's outward winding
        tris.append(((0, -1, 0), [(a[0], lo, a[1]), (b[0], lo, b[1]), (c[0], lo, c[1])]))
        tris.append(((0, 1, 0), [(a[0], hi, a[1]), (c[0], hi, c[1]), (b[0], hi, b[1])]))
    for k in range(n):
        p, q = profile[k], profile[(k + 1) % n]
        dx, dz = q[0] - p[0], q[1] - p[1]
        ln = math.hypot(dx, dz)
        nrm = (dz / ln, 0.0, -dx / ln)
        v = [(p[0], lo, p[1]), (q[0], lo, q[1]), (q[0], hi, q[1]), (p[0], hi, p[1])]
        tris.append((nrm, [v[0], v[3], v[2]]))
        tris.append((nrm, [v[0], v[2], v[1]]))
    return tris


def box(lo, hi):
    """An axis-aligned box from corner `lo` to corner `hi` as a prism."""
    profile = [(lo[0], lo[2]), (hi[0], lo[2]), (hi[0], hi[2]), (lo[0], hi[2])]
    tris = prism(profile, hi[1] - lo[1])
    shift = (hi[1] + lo[1]) / 2
    return [(n, [(x, y + shift, z) for x, y, z in vs]) for n, vs in tris]


def stl(path, tris):
    out = bytearray(path.encode().ljust(80, b" "))
    out += struct.pack("<I", len(tris))
    for n, vs in tris:
        out += struct.pack("<3f", *n)
        for v in vs:
            out += struct.pack("<3f", *v)
        out += struct.pack("<H", 0)
    with open(path, "wb") as f:
        f.write(out)


def section(profile):
    """A polygon's area, centroid and its second moments about the centroid
    (int x^2, int z^2, int x z over the area)."""
    a = cx = cz = ixx = izz = ixz = 0.0
    n = len(profile)
    for k in range(n):
        (x0, z0), (x1, z1) = profile[k], profile[(k + 1) % n]
        c = x0 * z1 - x1 * z0
        a += c / 2
        cx += (x0 + x1) * c / 6
        cz += (z0 + z1) * c / 6
        ixx += (x0 * x0 + x0 * x1 + x1 * x1) * c / 12
        izz += (z0 * z0 + z0 * z1 + z1 * z1) * c / 12
        ixz += (x0 * z1 + 2 * x0 * z0 + 2 * x1 * z1 + x1 * z0) * c / 24
    cx, cz = cx / a, cz / a
    return a, (cx, cz), (ixx - a * cx * cx, izz - a * cz * cz, ixz - a * cx * cz)


def properties(parts, density):
    """Prisms (profile, width, y centre 0) at `density`: the mass, the
    centre of mass and the inertia about it (x z plane symmetric in y)."""
    mass = 0.0
    first = [0.0, 0.0]
    for profile, w in parts:
        a, c, _ = section(profile)
        m = density * a * w
        mass += m
        first[0] += m * c[0]
        first[1] += m * c[1]
    com = (first[0] / mass, first[1] / mass)
    ixx = iyy = izz = ixz = 0.0
    for profile, w in parts:
        a, c, (sxx, szz, sxz) = section(profile)
        m = density * a * w
        dx, dz = c[0] - com[0], c[1] - com[1]
        ixx += density * w * szz + m * w * w / 12 + m * dz * dz
        izz += density * w * sxx + m * w * w / 12 + m * dx * dx
        iyy += density * w * (sxx + szz) + m * (dx * dx + dz * dz)
        ixz += -(density * w * sxz + m * dx * dz)
    return mass, com, (ixx, iyy, izz, ixz)


def rect(x0, z0, x1, z1):
    return [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]


# the hook, its frame at its pivot: a bar from 10 mm below the pivot to 6 mm
# above it, and at its foot the lip, reaching 2 mm over the lid's front edge
HOOK = [(rect(-0.0015, -0.010, 0.0025, 0.006), 0.01), (rect(-0.004, -0.010, -0.0015, -0.007), 0.01)]
# the lid, its frame at its hinge
LID = [(rect(0.0, -THICK, LENGTH, 0.0), WIDTH)]
# the frame's block, in the world: its left face where the hook's back is shut
FRAME = ((0.0045, -0.005, 0.012), (0.009, 0.005, 0.018))

stl("hook.stl", [t for p, w in HOOK for t in prism(p, w)])
stl("lid.stl", [t for p, w in LID for t in prism(p, w)])
stl("frame.stl", box(*FRAME))
for name, parts, density in (("Hook", HOOK, STEEL), ("Lid", LID, ALUMINIUM)):
    m, c, (ixx, iyy, izz, ixz) = properties(parts, density)
    print(f"{name}: mass {m:.6g} kg, com [{c[0]:.6g}, 0, {c[1]:.6g}] m, inertia "
          f"[[{ixx:.4g}, 0, {ixz:.4g}], [0, {iyy:.4g}, 0], [{ixz:.4g}, 0, {izz:.4g}]] kg m^2")
