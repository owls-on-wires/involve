"""Meshers: watertight solids of revolution built face by face, in the
body's own frame (axis z), with no polygon or boolean library.

Design-agnostic: they take radii, profiles and groove parameters, never a
part name.  Moved here from the ladder's scene generators (rung P.2) so
that a design's exporter (radiant-strike-mk2/src/scene.py) can mesh with
the same code the ladder was calibrated on:

- `revolve(profile, sections)` - from scenes/level2.py (rung 2.3's bobbin,
  rung 2.8's slotted collar): a closed (r, z) loop swept as a regular
  polygon whose FLATS stand at each r.
- `ring_revolve(rings)` - from scenes/level3.py (rungs 3.4 - 3.6): a closed
  loop of rings, each with its own vertex count, phase and whether its
  vertices or its flats stand at r; rings of different counts are zipped.
- `groove_profile(...)` - from scenes/level2.py: one period of a drum
  zone's groove as (radius, zeta) rows (mk2's cutter, the resting cord
  centre on the winding radius).
- `grooved_revolve(zones, ...)` - scenes/level2.py's `grooved_drum`
  (rung 2.4: one zone, one helix, flat ends fanned to the axis),
  generalised to several zones along the axis, each its own helix (radius,
  pitch, groove, hand, phase), joined by revolved profiles (flanges,
  separators) and closed by end caps that may leave a bore.  With one zone
  and the default ends it builds exactly what grooved_drum built, vertex
  for vertex and face for face (rung P.2: every ladder STL byte-identical
  through the move); level2.grooved_drum is now a call of it.

Every mesher returns a trimesh with its winding fixed; the caller checks
watertightness (a mesh the solver loads must be watertight, and is
refused otherwise).
"""

import math

import numpy as np


def revolve(profile, sections):
    """A solid of revolution about z, in its own frame: `profile` a closed
    loop of (r, z) points, every r > 0 (the solid has a bore on its axis),
    swept as a regular `sections`-gon whose FLAT sides are at each r (its
    apothem is r, as level1.holed_plate's hole: a bead resting on a bore's
    rim rests on its flats, at the radius the scene names).  Built face by
    face - each profile edge a strip of quads round the axis - so it needs no
    polygon or boolean library; returned as a trimesh with its winding fixed
    (the caller checks it is watertight)."""
    import trimesh
    prof = np.asarray(profile, float)
    m = len(prof)
    a = (np.arange(sections) + 0.5) * 2 * math.pi / sections
    scale = 1.0 / math.cos(math.pi / sections)           # circumradius from the apothem
    V = np.concatenate([np.stack([r * scale * np.cos(a), r * scale * np.sin(a), np.full(sections, z)], axis=1)
                        for r, z in prof])
    F = []
    for k in range(m):
        k2 = (k + 1) % m
        for j in range(sections):
            j2 = (j + 1) % sections
            p, q, s, t = k * sections + j, k2 * sections + j, k2 * sections + j2, k * sections + j2
            F += [[p, q, s], [p, s, t]]
    tm = trimesh.Trimesh(vertices=V, faces=np.array(F), process=True)
    trimesh.repair.fix_normals(tm)
    return tm


def _strip(oa, A, ob, B):
    """The faces joining two rings of vertices round the axis: ring a's
    vertices oa + i at the ascending angles A, ring b's ob + j at B.  Quads
    where the two rings have the same vertex angles, else a zip - triangles
    marched round both rings in order of angle, so a 64-gon neck can meet a
    180-column tube in one face (ring_revolve)."""
    F = []
    na, nb = len(A), len(B)
    if na == nb and np.allclose(A, B):
        for j in range(na):
            j2 = (j + 1) % na
            F += [[oa + j, ob + j, ob + j2], [oa + j, ob + j2, oa + j2]]
        return F
    # The zip: from A's vertex 0 and the last of B's at or before its
    # angle, advance whichever ring's next vertex comes first round the
    # axis, one triangle a step, until both are back where they began.
    j0 = int(np.searchsorted(B, A[0], side="right")) - 1   # -1: B's last, a turn back
    a_un = np.concatenate([A, [A[0] + 2 * math.pi]])
    b_idx = [(j0 + s) % nb for s in range(nb + 1)]
    b_un = np.array([B[j] + 2 * math.pi * ((j0 + s) // nb) for s, j in zip(range(nb + 1), b_idx)])
    i = j = 0
    while i < na or j < nb:
        adv_a = j >= nb or (i < na and a_un[i + 1] <= b_un[j + 1])
        ai, bj = oa + i % na, ob + b_idx[j]
        if adv_a:
            F.append([ai, bj, oa + (i + 1) % na])
            i += 1
        else:
            F.append([ai, bj, ob + b_idx[j + 1]])
            j += 1
    return F


def ring_revolve(rings):
    """A watertight solid of revolution about z from a closed loop of RINGS,
    each (r, z, sections, phase, on_circle): `sections` vertices at the
    angles (k + phase) 2 pi / sections, on the circle of radius r if
    on_circle, else at r / cos(pi / sections) so the ring's FLATS are at r
    (its apothem, as level2.revolve and tube_mesh's bore).  Consecutive
    rings (the last back to the first) are joined by a strip: quads where
    the two rings have the same vertex angles, else a zip - triangles
    marched round both rings in order of angle, so a 64-gon neck can meet a
    180-column tube in one face (rung 3.4: a knot's seat costs per rim
    feature, rung 2.3, and a sampled outside needs the columns its
    clearance and faceting set, sample_columns).  Returned as a trimesh
    with its winding fixed (the caller checks it is watertight)."""
    import trimesh
    V, start, ang = [], [], []
    for r, z, n, phase, on_circle in rings:
        a = (np.arange(n) + phase) * 2 * math.pi / n
        rv = r if on_circle else r / math.cos(math.pi / n)
        start.append(sum(len(v) for v in V))
        ang.append(a)
        V.append(np.stack([rv * np.cos(a), rv * np.sin(a), np.full(n, z)], axis=1))
    F = []
    m = len(rings)
    for k in range(m):
        k2 = (k + 1) % m
        F += _strip(start[k], ang[k], start[k2], ang[k2])
    tm = trimesh.Trimesh(vertices=np.concatenate(V), faces=np.array(F), process=True)
    trimesh.repair.fix_normals(tm)
    return tm


def groove_profile(r_w, pitch, groove_radius, groove_depth, diameter, arc_segments):
    """One period of a drum zone's groove, as rows (radius, zeta) with zeta
    the axial offset from the groove's centre, from -pitch / 2 (the middle of
    a ridge) up to (not including) +pitch / 2, zeta non-decreasing.  The
    groove is cut as mk2's build.zone_groove cuts it (radiant-strike-mk2
    mechanics._drum): a circle of `groove_radius` round a centre on which
    the crest stands `groove_depth` - d / 2 high, so the circle is cut down
    to its equator and the walls above it are straight (a ball-end cutter's
    shank), the crests flat between grooves.  The one change from mk2's
    convention is where the cord centre sits: mk2 puts the cutter's centre
    on the winding radius, but a cord of radius r in a groove of radius rho
    rests on the groove's bottom with its centre rho - r inside the cutter's
    centre.  Here the RESTING cord centre is on `r_w` (the winding radius
    the payout is computed with), so the cutter's centre is at r_w + rho -
    r.  Returns (rows, Rg, Rc, half-width of the groove at the crest)."""
    r = diameter / 2
    rho = groove_radius
    Rg = r_w + rho - r                    # the cutter's centre
    Rc = Rg + groove_depth - r            # the crest
    if Rc >= Rg:                          # cut to the equator, straight walls above it
        a_e, wall = math.pi / 2, True
    else:
        a_e, wall = math.acos((Rg - Rc) / rho), False
    w = rho * math.sin(a_e)
    if 2 * w >= pitch:
        raise ValueError(f"no ridge: the groove is {2 * w * 1e3:.3f} mm wide at the crest on a {pitch * 1e3:.3f} mm pitch")
    rows = [(Rc, -pitch / 2), (Rc, -w)]
    for a in np.linspace(-a_e, a_e, arc_segments + 1):
        rows.append((Rg - rho * math.cos(a), rho * math.sin(a)))
    if wall:
        rows.append((Rc, w))
    else:
        rows.pop()                         # the arc's last point is the crest corner itself
        rows.append((Rc, w))
    return rows, Rg, Rc, w


def _zone_ribbon(zone, sections, arc_segments, V):
    """One grooved zone's outer surface (grooved_revolve), its vertices
    appended to V: returns (faces, rim_bot, rim_top, rim angles, info).
    The rims are each `sections` vertices on the crest's circle at the zone's
    end planes, listed in ascending angle (phase + 2 pi m / sections)."""
    pitch, turns = zone["pitch"], int(zone["turns"])
    plain = int(zone.get("plain", 2))
    plain_top = int(zone["plain_top"]) if zone.get("plain_top") is not None else plain
    hand = int(zone.get("hand", 1))
    phase = float(zone.get("phase", 0.0))
    z0 = float(zone.get("z0", 0.0))
    if hand not in (1, -1):
        raise ValueError("a zone's hand is +1 (right) or -1 (left)")
    rows1, Rg, Rc, w = groove_profile(zone["r_w"], pitch, zone["groove_radius"], zone["groove_depth"],
                                      zone["diameter"], arc_segments)
    K = len(rows1)
    P = plain + turns + plain_top
    zb = z0 - plain * pitch                              # the first period's groove-centre zeta
    rad = []
    zeta = []
    for q in range(P):
        groove = plain <= q < plain + turns
        for (rr, zz) in rows1:
            rad.append(rr if groove else Rc)
            zeta.append(zb + q * pitch + zz)
    rad.append(Rc)
    zeta.append(zb + P * pitch - pitch / 2)
    rad, zeta = np.array(rad), np.array(zeta)
    M = len(rad)
    n = sections
    z_bot, z_top = z0 - pitch, z0 + (turns + plain_top - plain) * pitch + pitch
    th = 2 * math.pi * np.arange(n) / n                  # the helix's parameter at each column
    ang = phase + hand * th                              # ... and the column's angle about the axis
    # Every moved vertex must be a plain one, and every column must reach both
    # ends (so each has its rim point).
    Z = zeta[None, :] + pitch * th[:, None] / (2 * math.pi)
    # A plain vertex within `snap` of an end is moved onto it too: left in
    # place it would make a sliver of a facet that the STL's float32 and the
    # loader's vertex merge (1e-8 m) collapse into a hole.
    snap = 1e-6
    moved = (Z <= z_bot + snap) | (Z >= z_top - snap)
    assert np.all(rad[None, :].repeat(n, 0)[moved] == Rc), "a groove row would be moved onto an end"
    assert np.all(Z[:, 0] < z_bot) and np.all(Z[:, -1] > z_top)
    ids = -np.ones((n, M), np.int64)
    for j in range(n):
        for k in range(M):
            if moved[j, k]:
                continue
            if k > 0 and not moved[j, k - 1] and rad[k] == rad[k - 1] and zeta[k] == zeta[k - 1]:
                ids[j, k] = ids[j, k - 1]           # a plain period's wall row: the same point as the row before
            else:
                ids[j, k] = len(V)
                V.append((rad[k] * math.cos(ang[j]), rad[k] * math.sin(ang[j]), Z[j, k]))
    rim_bot = len(V) + np.arange(n)
    V += [(Rc * math.cos(t), Rc * math.sin(t), z_bot) for t in ang]
    rim_top = len(V) + np.arange(n)
    V += [(Rc * math.cos(t), Rc * math.sin(t), z_top) for t in ang]

    def vid(j, k):
        if j == n:                                       # once round: column 0, one period up
            j, k = 0, k + K
        if k >= M:                                       # past the last row: above z_top (asserted)
            return rim_top[j]
        if ids[j, k] >= 0:
            return ids[j, k]
        return rim_bot[j] if Z[j, k] <= z_bot + snap else rim_top[j]

    F = []
    for j in range(n):
        for k in range(M - 1):
            a, b, c, d = vid(j, k), vid(j + 1, k), vid(j + 1, k + 1), vid(j, k + 1)
            for tri in ((a, b, c), (a, c, d)):
                if len(set(tri)) == 3:
                    F.append(tri)
    if hand < 0:
        # the columns run backwards round the axis: each face's winding
        # turned to match a right-handed ribbon's (outward), so the solid's
        # winding is consistent by construction
        F = [(a, c, b) for a, b, c in F]
    # the rims in ascending angle: column j stands at phase + hand 2 pi j / n
    order = np.arange(n) if hand > 0 else (-np.arange(n)) % n
    rim_ang = phase + 2 * math.pi * np.arange(n) / n
    info = {"Rg": Rg, "Rc": Rc, "w": w, "z0": z0, "z1": z0 + turns * pitch, "z_bot": z_bot, "z_top": z_top,
            "rows_per_pitch": K, "hand": hand, "phase": phase, "r_w": zone["r_w"], "pitch": pitch,
            "turns": turns}
    return F, rim_bot[order], rim_top[order], rim_ang, info


def grooved_revolve(zones, sections=1024, arc_segments=16, joins=None, bottom=None, top=None):
    """A drum: grooved zones along its axis (z, through the origin), as a
    watertight trimesh in its own frame.  Returns (trimesh, [info per zone]).

    `zones`, bottom to top, each a dict {r_w, pitch, groove_radius,
    groove_depth, diameter, turns, plain (2), plain_top (plain), hand (+1),
    phase (0), z0 (0)}: one single-start helical groove of `turns` whole
    turns whose RESTING cord centre (the winding radius r_w, groove_profile)
    runs along

        H(psi) = (r_w cos(phase + hand psi), r_w sin(phase + hand psi), z0 + pitch psi / 2 pi),
        psi in [0, 2 pi turns]

    - right-handed for hand +1, left-handed for -1, rising along z either
    way; the groove starts at angle `phase`, z = z0, and ends a whole number
    of turns up at the same angle, both ends cut square across one facet.
    Cross-section: groove_profile.

    Each zone's outer surface is a grid of `sections` columns (angle theta_j)
    by rows; row k is a point of the profile - (radius, zeta_k) - and lies
    at z = zeta_k + pitch theta_j / 2 pi in column j: the grid is sheared
    along the helix, so every row is itself a helix and the groove's every
    profile point is one row, at every angle (a grid of plain z rows would
    sample the groove's walls at a phase that drifts with the angle).  The
    profile repeats every pitch with the same K rows, so going once round,
    column `sections` is column 0 K rows up: the grid closes on itself as
    one helical ribbon.  `plain` periods below and above the groove have the
    crest's radius in every row.  The zone's flat ends: every vertex below
    z_bot = z0 - pitch (or above z_top = z0 + (turns + plain_top - plain) x
    pitch + pitch) is moved onto that plane, which only happens in the plain
    rows (radius the crest's), and is merged with the other moved vertices
    of its column into one point on the end's RIM, a ring of `sections`
    vertices on the crest's circle; the quads between merged points become
    degenerate and are dropped, and what remains of the ribbon ends in one
    rim edge per column.  `plain_top` (default `plain`) is the number of
    plain periods above the groove instead (rung 2.5: a zone cut short of
    the turns its cord is wound for leaves the rest of the barrel plain, at
    the crest's radius).

    Between zone i's top rim and zone i + 1's bottom rim, `joins[i]` (a list
    of (r, z) points, z rising; may be empty) is revolved as rings of
    `sections` vertices on their circles at zone i's rim angles: a flange is
    [(R, z_top_i), (R, z_bot_i+1)], a step straight to the next rim []
    (the ribbons' rims are joined directly).  A ring meets a rim of another
    phase by a zip (ring_revolve).  `bottom` and `top` close the ends: lists
    of (r, z) going inward from the first zone's bottom rim and the last
    zone's top rim.  A point with r = 0 is the axis: the end is fanned to
    it.  Default [(0, z_bot)] and [(0, z_top)]: flat ends fanned to the axis
    (rung 2.4's drum, built exactly as level2.grooved_drum built it).  When
    both lists end at r > 0 the two innermost rings are joined by the bore's
    wall.

    The zones' z ranges must not overlap; the caller checks the result is
    watertight (a mesh the solver loads must be)."""
    import trimesh
    if not zones:
        raise ValueError("grooved_revolve needs at least one zone")
    joins = joins if joins is not None else [[] for _ in zones[1:]]
    if len(joins) != len(zones) - 1:
        raise ValueError(f"{len(zones)} zones need {len(zones) - 1} joins, got {len(joins)}")
    n = sections
    V, F, infos, rims = [], [], [], []
    for zone in zones:
        Fz, rb, rt, ra, info = _zone_ribbon(zone, sections, arc_segments, V)
        F += Fz
        infos.append(info)
        rims.append((rb, rt, ra))
    for a, b in zip(infos[:-1], infos[1:]):
        if b["z_bot"] < a["z_top"]:
            raise ValueError(f"zones overlap: one ends at z = {a['z_top']}, the next starts at {b['z_bot']}")

    def ring(r, z, ang):
        start = len(V)
        V.extend((r * math.cos(t), r * math.sin(t), z) for t in ang)
        return start + np.arange(n)

    def strip(ia, A, ib, B):
        """The faces from ring a to ring b, b the next along the profile's
        loop (up the outside, in across the top, down the bore, out across
        the bottom), wound outward as the ribbons are (_strip's faces
        turned).  _strip takes each ring as a run of consecutive vertex ids;
        the rims are not (a left-handed zone's runs backwards), so they are
        mapped through."""
        ids_a, ids_b = np.asarray(ia), np.asarray(ib)
        return [[(ids_a[v] if v < n else ids_b[v - n]) for v in (t[0], t[2], t[1])] for t in _strip(0, A, n, B)]

    # the joins between zones
    for i, pts in enumerate(joins):
        lo_ids, lo_ang = rims[i][1], rims[i][2]
        cur_ids, cur_ang = lo_ids, lo_ang
        for r, z in pts:
            ids = ring(r, z, lo_ang)
            F += strip(cur_ids, cur_ang, ids, lo_ang)
            cur_ids, cur_ang = ids, lo_ang
        F += strip(cur_ids, cur_ang, rims[i + 1][0], rims[i + 1][2])

    z_bot, z_top = infos[0]["z_bot"], infos[-1]["z_top"]
    bottom = [(0.0, z_bot)] if bottom is None else list(bottom)
    top = [(0.0, z_top)] if top is None else list(top)
    if not bottom or not top:
        raise ValueError("bottom and top each need at least one point")
    if bottom == [(0.0, z_bot)] and top == [(0.0, z_top)]:
        # flat ends fanned to the axis: rung 2.4's drum, in its own order
        rim_bot, rim_top = rims[0][0], rims[-1][1]
        c_bot, c_top = len(V), len(V) + 1
        V += [(0.0, 0.0, z_bot), (0.0, 0.0, z_top)]
        for j in range(n):
            F.append((c_bot, rim_bot[(j + 1) % n], rim_bot[j]))
            F.append((c_top, rim_top[j], rim_top[(j + 1) % n]))
    else:
        inner = []
        for end, pts, (ids0, ang0) in (("bottom", bottom, (rims[0][0], rims[0][2])),
                                       ("top", top, (rims[-1][1], rims[-1][2]))):
            cur_ids, cur_ang = ids0, ang0
            centre = None
            for r, z in pts:
                if r == 0.0:
                    centre = len(V)
                    V.append((0.0, 0.0, z))
                    for j in range(n):          # wound as rung 2.4's fans
                        F.append((centre, cur_ids[(j + 1) % n], cur_ids[j]) if end == "bottom"
                                 else (centre, cur_ids[j], cur_ids[(j + 1) % n]))
                    break
                ids = ring(r, z, ang0)
                # the loop runs out across the bottom (inner ring to rim) and
                # in across the top (rim to inner ring)
                F += strip(ids, ang0, cur_ids, cur_ang) if end == "bottom" else strip(cur_ids, cur_ang, ids, ang0)
                cur_ids, cur_ang = ids, ang0
            inner.append(None if centre is not None else (cur_ids, cur_ang))
        if (inner[0] is None) != (inner[1] is None):
            raise ValueError("one end is closed on the axis and the other leaves a bore")
        if inner[0] is not None:
            F += strip(inner[1][0], inner[1][1], inner[0][0], inner[0][1])
    tm = trimesh.Trimesh(vertices=np.array(V), faces=np.array(F), process=False)
    trimesh.repair.fix_normals(tm)
    return tm, infos


# ---------------------------------------------------------------------------
# Rung P.6: a solid of revolution whose outer bands are cut by helical
# grooves anywhere along them (a drum with grooved zones at two radii, the
# zones shorter than whole turns plus plain periods), and a conforming split
# of long edges for meshes tessellated from CAD.
# ---------------------------------------------------------------------------
def revolve_rows(rows, sections, phase=0.0):
    """A watertight solid of revolution about z from a closed loop of ROWS
    in the meridian, each (r, z): z a number, r a number or an array of
    `sections` radii, one per column at the angles phase + 2 pi j /
    sections (vertices on those radii).  The loop runs counter-clockwise in
    the (r, z) half-plane - out along the bottom, up the outside, in across
    the top, down the bore - so the material is on its left; every r > 0
    (the solid has a bore).  Consecutive rows (the last back to the first)
    are joined by a strip of quads round the axis, wound outward.

    A row's radii may differ column to column: an outer band cut by
    grooves (grooved_band) is a sequence of such rows, its surface the
    height field r(theta, z) sampled on the columns and rows.  Two rows at
    the same z make a face across the axis (a flange's step); where they
    have the same radius at a column the quad there has no area and is
    dropped after the vertices are merged, which leaves the surface closed
    (its edges are shared with the strips either side).  Returns a trimesh,
    vertices merged, degenerate faces dropped; the caller checks it is
    watertight."""
    import trimesh
    n = int(sections)
    ang = phase + 2 * math.pi * np.arange(n) / n
    c, s = np.cos(ang), np.sin(ang)
    V = []
    for r, z in rows:
        rr = np.broadcast_to(np.asarray(r, float), (n,))
        if np.any(rr <= 0):
            raise ValueError("revolve_rows needs every radius > 0 (a bore on the axis)")
        V.append(np.stack([rr * c, rr * s, np.full(n, float(z))], axis=1))
    V = np.concatenate(V)
    m = len(rows)
    j = np.arange(n)
    j2 = (j + 1) % n
    F = []
    for k in range(m):
        a, b = k * n, ((k + 1) % m) * n
        # quad (k, j) (k, j+1) (k+1, j+1) (k+1, j): material on the loop's
        # left, angles counter-clockwise about z, so this order faces out
        F.append(np.stack([a + j, a + j2, b + j2], axis=1))
        F.append(np.stack([a + j, b + j2, b + j], axis=1))
    tm = trimesh.Trimesh(vertices=V, faces=np.concatenate(F), process=False)
    tm.merge_vertices(digits_vertex=12)
    tm.update_faces(tm.nondegenerate_faces(height=1e-15))
    tm.remove_unreferenced_vertices()
    return tm


def helix_groove_radius(theta, z, groove):
    """The radius a helical groove cuts a solid of revolution down to at the
    angles `theta` (array) and height z: the cutter's circle of
    groove_radius rho (groove_profile's convention: the RESTING cord centre
    on r_w, so the cutter's centre is at Rg = r_w + rho - d / 2) at its
    axial offset zeta from the nearest turn of the groove's centre line,
    Rg - sqrt(rho^2 - zeta^2) where |zeta| < rho, and above the circle's
    equator straight walls out to any radius (so a groove through a flange
    is open: a ball-end cutter's shank; mk2's swept circle leaves a tunnel
    there, which no cord reaches).  inf where it does not cut.

    `groove`: {r_w, pitch, groove_radius, diameter, hand (+1 right-handed
    about +z, -1 left), phase, z0, z1}: the centre line passes angle `phase`
    at height z0 and rises along z, z = z0 + pitch (u + k), u = hand (theta
    - phase) / 2 pi mod 1, for the turns whose centre lies in [z0, z1] (the
    groove starts at z0 and stops at z1, both square across)."""
    th = np.asarray(theta, float)
    p = float(groove["pitch"])
    rho = float(groove["groove_radius"])
    Rg = float(groove["r_w"]) + rho - float(groove["diameter"]) / 2
    u = np.mod(int(groove.get("hand", 1)) * (th - float(groove.get("phase", 0.0))) / (2 * math.pi), 1.0)
    z0, z1 = float(groove["z0"]), float(groove["z1"])
    k = np.round((z - z0) / p - u)
    zc = z0 + p * (u + k)
    zeta = z - zc
    ok = (zc >= z0 - 1e-15) & (zc <= z1 + 1e-15) & (np.abs(zeta) < rho)
    out = np.full(th.shape, np.inf)
    out[ok] = Rg - np.sqrt(rho * rho - zeta[ok] ** 2)
    return out


def grooved_band(steps, grooves, sections, dz, max_row=1e-3, phase=0.0):
    """The rows (revolve_rows) of an outer band of a solid of revolution,
    bottom to top: `steps` [(z_lo, z_hi, R), ...] contiguous and rising, the
    band's radius before grooving (crests, flanges, separators), cut by
    every groove of `grooves` (helix_groove_radius) - a row's radius at
    each column is min(R, every cut).  Where a groove can reach (its centre
    range +- its cutter radius) the rows are dz apart; elsewhere at most
    max_row.  Each step boundary is two rows at the same z, the radii below
    and above it, so a flange's face is exact and a groove running into it
    cuts it.  The rows are on the columns phase + 2 pi j / sections."""
    n = int(sections)
    th = phase + 2 * math.pi * np.arange(n) / n
    reach = [(float(g["z0"]) - float(g["groove_radius"]), float(g["z1"]) + float(g["groove_radius"]))
             for g in grooves]

    def radius(z, R):
        r = np.full(n, float(R))
        for g, (lo, hi) in zip(grooves, reach):
            if lo - dz <= z <= hi + dz:
                r = np.minimum(r, helix_groove_radius(th, z, g))
        return r

    rows = []
    for i, (z_lo, z_hi, R) in enumerate(steps):
        if i and abs(z_lo - steps[i - 1][1]) > 1e-12:
            raise ValueError("grooved_band's steps must be contiguous")
        cut = any(lo < z_hi and hi > z_lo for lo, hi in reach)
        h = dz if cut else max_row
        m = max(1, int(math.ceil((z_hi - z_lo) / h - 1e-9)))
        for z in np.linspace(z_lo, z_hi, m + 1):
            rows.append((radius(z, R), float(z)))
    return rows


def arc_segments_for(radius, deflection):
    """Segments a half circle of `radius` needs for every chord to stand
    within `deflection` of its arc: the chord of angle D sags radius (1 -
    cos(D / 2))."""
    if deflection >= radius:
        return 2
    return max(2, int(math.ceil(math.pi / (2.0 * math.acos(1.0 - deflection / radius)))))


def helix_cutter(groove, sections, arc_segments, r_top):
    """The solid a helical groove removes (helix_groove_radius's cut, as a
    closed trimesh for `subtract`): in the axial section at every angle,
    the cutter's circle of groove_radius rho round the centre line at Rg =
    r_w + rho - d / 2, below its equator, and the straight walls above it
    (|zeta| < rho) out to r_top - the U a ball-end cutter's shank sweeps -
    over the turns whose centre lies in [z0, z1]: the centre line from z0
    at angle `phase` to z1, the two ends square across (the U in the
    meridian planes there, as helix_groove_radius stops the cut).

    Why a cutter and not rows (rung G.4).  grooved_band samples the
    grooved barrel as a height field r(theta, z) on rows at fixed z; on the
    groove's walls near the crest the profile is nearly radial (mk2's
    groove is cut to 87.3 deg of its equator: the crest is 10 um below the
    cutter's centre), so a row 29 um away in z is 70 um away in radius and
    the corner where the wall meets the land is cut by ~13 um - 26 x the
    deflection.  The grid sheared along one helix (grooved_revolve) is
    exact on a lone groove, but mk2's zones are 0.3 mm apart and each
    groove's last and first turns cut the separator between them, two
    helices of different phase in the same band.  The cutter is the
    groove's own geometry; subtract() takes it out of the plain band.

    The U's arc has `arc_segments` chords over its half circle; it is swept
    on `sections` columns a turn (the last column on z1's angle), so a
    point of the swept surface is within the arc's chord sag plus the
    helix's chord sag on its radius, r (1 - cos(pi / sections)), of the
    true groove.  Returns a trimesh (mm or m, as the groove is given)."""
    import trimesh
    p = float(groove["pitch"])
    rho = float(groove["groove_radius"])
    Rg = float(groove["r_w"]) + rho - float(groove["diameter"]) / 2
    hand = int(groove.get("hand", 1))
    phase = float(groove.get("phase", 0.0))
    z0, z1 = float(groove["z0"]), float(groove["z1"])
    if r_top <= Rg:
        raise ValueError("helix_cutter: r_top must be above the cutter's centre")
    a = np.linspace(-math.pi / 2, math.pi / 2, int(arc_segments) + 1)
    prof = [(-rho, r_top)] + [(rho * math.sin(t), Rg - rho * math.cos(t)) for t in a] + [(rho, r_top)]
    K = len(prof)
    psi_end = 2 * math.pi * (z1 - z0) / p
    m = max(1, int(math.ceil(psi_end / (2 * math.pi / int(sections)) - 1e-9)))
    psi = np.linspace(0.0, psi_end, m + 1)
    ang = phase + hand * psi
    zc = z0 + p * psi / (2 * math.pi)
    pz = np.array([q[0] for q in prof])
    pr = np.array([q[1] for q in prof])
    V = np.stack([pr[None, :] * np.cos(ang)[:, None], pr[None, :] * np.sin(ang)[:, None],
                  zc[:, None] + pz[None, :]], axis=2).reshape(-1, 3)
    j, k = np.meshgrid(np.arange(m), np.arange(K), indexing="ij")
    a0, a1, k2 = j * K, (j + 1) * K, (k + 1) % K
    F = np.concatenate([np.stack([a0 + k, a1 + k, a1 + k2], axis=-1).reshape(-1, 3),
                        np.stack([a0 + k, a1 + k2, a0 + k2], axis=-1).reshape(-1, 3)])
    # the ends: the U is convex (a half disc under a rectangle), fanned
    kk = np.arange(1, K - 1)
    caps = np.concatenate([np.stack([np.zeros_like(kk), kk, kk + 1], axis=1),
                           np.stack([np.full_like(kk, m * K), m * K + kk + 1, m * K + kk], axis=1)])
    tm = trimesh.Trimesh(vertices=V, faces=np.concatenate([F, caps]), process=False)
    # wound consistently by construction; outward if the volume is positive
    # (a left hand or the U's order turns it inside out)
    if tm.volume < 0:
        tm = trimesh.Trimesh(vertices=tm.vertices, faces=tm.faces[:, ::-1], process=False)
    if not (tm.is_watertight and tm.is_winding_consistent and tm.is_volume):
        raise ValueError("helix_cutter: the swept U is not a closed volume")
    return tm


def subtract(tm, cutters, tolerance=0.0):
    """`tm` less every solid of `cutters` (trimeshes), by manifold3d's exact
    boolean in float64 (Mesh64): the intersection curves are computed on
    the two tessellations, so every vertex of the result lies on one of
    them.  `tolerance` > 0: then simplified by manifold3d to it (edges
    shorter collapsed, every surface moved by less than it, the result
    still a manifold) - an intersection curve passing within 1e-8 of a
    vertex leaves vertices that close, which an STL's float32 and a
    loader's merge would collapse into a non-manifold edge
    (stl_round_trip).  Returns a trimesh (the caller checks it is a
    closed volume)."""
    import manifold3d
    import trimesh

    def man(t):
        return manifold3d.Manifold(manifold3d.Mesh64(vert_properties=np.asarray(t.vertices, np.float64),
                                                      tri_verts=np.asarray(t.faces, np.uint64)))
    out = man(tm)
    if cutters:
        out = out - manifold3d.Manifold.batch_boolean([man(c) for c in cutters], manifold3d.OpType.Add)
    if tolerance > 0:
        out = out.simplify(float(tolerance))
    if out.status() != manifold3d.Error.NoError:
        raise ValueError(f"subtract: manifold3d {out.status()}")
    mm = out.to_mesh64()
    V = np.asarray(mm.vert_properties, float)[:, :3]
    F = np.asarray(mm.tri_verts, np.int64)
    return trimesh.Trimesh(vertices=V, faces=F, process=False)


def stl_round_trip(tm, scale=1.0):
    """`tm` as the solver will load it from an STL written at `scale`
    (vertices times scale, float32), merged as trimesh's loader merges
    them (tol.merge), the faces that merge collapses dropped,
    returned in tm's own units.  A boolean's result (subtract) can hold
    vertices 1e-8 mm apart - where an intersection curve passes a vertex
    of the other mesh - which float32 and the loader's merge collapse into
    one: the faces between them lose their area, and an edge three faces
    share is left where they met (rung G.4: the drum's STL loaded "not
    watertight").  Done here, the mesh the caller checks is the mesh the
    solver gets."""
    import trimesh
    V = (np.asarray(tm.vertices, float) * scale).astype(np.float32).astype(float)
    t = trimesh.Trimesh(vertices=V, faces=np.asarray(tm.faces), process=True)
    # only the faces the merge gave a repeated vertex (an edge collapsed):
    # a sliver whose float32 corners fall in line keeps its three vertices
    # and its place in the surface (dropped, it would leave a hole)
    F = np.asarray(t.faces)
    keep = (F[:, 0] != F[:, 1]) & (F[:, 1] != F[:, 2]) & (F[:, 0] != F[:, 2])
    t.update_faces(keep)
    t.remove_unreferenced_vertices()
    return trimesh.Trimesh(vertices=np.asarray(t.vertices) / scale, faces=np.asarray(t.faces), process=False)


def split_long_edges(vertices, faces, max_edge, rounds=20, strict=True):
    """Split every edge longer than `max_edge` so that none is left, keeping
    the mesh conforming (watertight in, watertight out).  Why: CAD
    tessellates a straight cylinder as strips one facet wide and the part
    long (50 mm x 0.17 mm on a section's bore), and a float32 face pick on
    such slivers names the wrong triangle of a quad for points within
    microns of their diagonal (rung 3.5, face_distance_checked).

    Each round splits every long edge into equal pieces no longer than
    max_edge (the same points for both its faces), then re-triangulates
    each face that gained points: a face whose shortest edge was not split
    is zipped from that edge to the opposite vertex - triangles marched up
    its two other edges, each step taking the shorter diagonal - so a
    sliver becomes a strip of near-equilateral triangles; a face with all
    three edges split is fanned from its centroid, and its spokes are split
    in the next round.  New points lie on the old edges and faces, so the
    surface is unchanged.  Returns (vertices, faces)."""
    V = np.asarray(vertices, float).copy()
    F = np.asarray(faces, np.int64).copy()
    for _ in range(rounds):
        e0, e1 = F, np.roll(F, -1, axis=1)
        lens = np.linalg.norm(V[e1] - V[e0], axis=2)
        tol = max_edge * (1 + 1e-9)          # a piece of L / ceil(L / max) may round a hair over max
        if lens.max() <= tol:
            return V, F
        BIG = np.int64(1) << 32
        keys = np.minimum(e0, e1) * BIG + np.maximum(e0, e1)
        long_keys, first = np.unique(keys[lens > tol], return_index=True)
        L = lens[lens > tol][first]
        pieces = np.ceil(L / max_edge - 1e-12).astype(np.int64)
        # the interior points of each split edge, from its lower vertex id
        a, b = long_keys // BIG, long_keys % BIG
        start = np.concatenate([[0], np.cumsum(pieces - 1)])[:-1] + len(V)
        newV = [V]
        for ai, bi, k in zip(a, b, pieces):
            t = (np.arange(1, k) / k)[:, None]
            newV.append(V[ai] + t * (V[bi] - V[ai]))
        V = np.concatenate(newV)

        def chain(u, w):
            """The points of edge u -> w, u and w included."""
            key = min(u, w) * BIG + max(u, w)
            i = np.searchsorted(long_keys, key)
            if i < len(long_keys) and long_keys[i] == key:
                ids = list(range(int(start[i]), int(start[i] + pieces[i] - 1)))
                if u > w:
                    ids = ids[::-1]
                return [u] + ids + [w]
            return [u, w]
        pos = np.minimum(np.searchsorted(long_keys, keys), len(long_keys) - 1)
        touched = (long_keys[pos] == keys).any(axis=1)
        out = [F[~touched]]
        new = []
        for f, ln in zip(F[touched], lens[touched]):
            s = int(np.argmin(ln))                         # shortest edge (f[s], f[s+1])
            A, B, C = int(f[s]), int(f[(s + 1) % 3]), int(f[(s + 2) % 3])
            ab, bc, ca = chain(A, B), chain(B, C), chain(C, A)
            if len(ab) == 2:
                Lc, Rc = ca[::-1], bc                      # A .. C and B .. C
                i = j = 0
                while i < len(Lc) - 1 or j < len(Rc) - 1:
                    adv_r = i == len(Lc) - 1 or (j < len(Rc) - 1 and
                                                 np.linalg.norm(V[Rc[j + 1]] - V[Lc[i]]) <=
                                                 np.linalg.norm(V[Lc[i + 1]] - V[Rc[j]]))
                    if adv_r:
                        tri = (Lc[i], Rc[j], Rc[j + 1])
                        j += 1
                    else:
                        tri = (Lc[i], Rc[j], Lc[i + 1])
                        i += 1
                    if len(set(tri)) == 3:
                        new.append(tri)
            else:
                poly = ab[:-1] + bc[:-1] + ca[:-1]
                new.append(("fan", poly))
        fans = [x for x in new if x[0] == "fan"]
        tris = [x for x in new if x[0] != "fan"]
        cent = []
        for _, poly in fans:
            ci = len(V) + len(cent)
            cent.append(V[poly].mean(axis=0))
            tris += [(ci, poly[k], poly[(k + 1) % len(poly)]) for k in range(len(poly))]
        if cent:
            V = np.concatenate([V, np.array(cent)])
        F = np.concatenate(out + [np.array(tris, np.int64).reshape(-1, 3)])
    if strict:
        raise RuntimeError(f"split_long_edges: edges over {max_edge} left after {rounds} rounds")
    return V, F
