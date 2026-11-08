"""The Warp side of guides.py (float64): the same arithmetic as guides.query,
line for line, for the solver's kernels (rung G.2 on).  Imported by
guides.warp_impl() so that guides.py itself needs no Warp."""

import numpy as np

from . import gpu
from .guides import ANNULUS, bound_sphere, CYL, HELIX, HELIX_NEWTON, RECT, RIM, RIM_ROUNDS, RIM_SAMPLES, TORUS

wp = gpu.warp()
f64 = wp.float64
vec3d = wp.vec3d

G_CYL = wp.constant(CYL)
G_TORUS = wp.constant(TORUS)
G_HELIX = wp.constant(HELIX)
G_ANNULUS = wp.constant(ANNULUS)
G_RECT = wp.constant(RECT)
G_RIM = wp.constant(RIM)
G_RIM_SAMPLES = wp.constant(RIM_SAMPLES)
G_RIM_ROUNDS = wp.constant(RIM_ROUNDS)
G_NEWTON = wp.constant(HELIX_NEWTON)
G_TWO_PI = wp.constant(f64(2.0 * np.pi))
G_FULL = wp.constant(f64(2.0 * np.pi - 1e-12))
G_PI = wp.constant(f64(np.pi))


@wp.struct
class GuideW:
    code: wp.int32
    p: vec3d
    ax: vec3d
    e1: vec3d
    e2: vec3d
    r: f64
    rm: f64
    z0: f64
    z1: f64
    a0: f64
    aspan: f64
    b0: f64
    bspan: f64
    pitch: f64
    hand: f64
    phase: f64
    ext: f64
    side: f64
    rin: f64
    rout: f64
    u0: f64
    u1: f64
    v0: f64
    v1: f64
    stype: wp.int32
    sp: vec3d
    sn: vec3d
    sr: f64
    bc: vec3d       # a sphere holding the patch (guides.bound_sphere): the solver's culling (rung G.2)
    br: f64
    uc: vec3d       # an angular patch's mid direction and cos / sin of its half span (guide_lower, rung G.3t)
    ch: f64
    sh: f64


@wp.struct
class Hit:
    sd: f64
    cp: vec3d
    n: vec3d
    pn: vec3d       # the patch's own normal at cp (zero for a rim, a curve): the solver's touch test (rung G.2)


@wp.func
def _fmod2pi(x: f64):
    return x - G_TWO_PI * wp.floor(x / G_TWO_PI)


@wp.func
def _clamp_angle(th: f64, a0: f64, span: f64):
    if span >= G_FULL:
        return th
    d = _fmod2pi(th - a0)
    if d <= span:
        return a0 + d
    if d - span <= G_TWO_PI - d:
        return a0 + span
    return a0


@wp.func
def _finish(x: vec3d, q: vec3d, n: vec3d, signed: wp.int32, free: wp.int32):
    h = Hit()
    v = x - q
    dist = wp.length(v)
    s = f64(1.0)
    if signed != 0 and wp.dot(v, n) < f64(0.0):
        s = f64(-1.0)
    if free != 0:
        s = f64(1.0)
    h.sd = s * dist
    h.cp = q
    h.pn = n
    if dist > f64(1e-15):
        h.n = v * (s / dist)
    else:
        h.n = n
    return h


@wp.func
def _rim_point(g: GuideW, a: f64):
    """guides.rim_curve at one angle; w = 1 where valid, 0 where the
    hole's line misses the cylinder."""
    c = g.p + (g.e1 * wp.cos(a) + g.e2 * wp.sin(a)) * g.r
    h = f64(0.0)
    ok = f64(1.0)
    if g.stype == 0:
        h = wp.dot(g.sp - c, g.sn) / wp.dot(g.ax, g.sn)
    else:
        w = c - g.sp
        wpp = w - g.sn * wp.dot(w, g.sn)
        up = g.ax - g.sn * wp.dot(g.ax, g.sn)
        A = wp.dot(up, up)
        B = f64(2.0) * wp.dot(wpp, up)
        C = wp.dot(wpp, wpp) - g.sr * g.sr
        disc = B * B - f64(4.0) * A * C
        if disc < f64(0.0):
            ok = f64(0.0)
            disc = f64(0.0)
        sq = wp.sqrt(disc)
        h1 = (-B + sq) / (f64(2.0) * A)
        h2 = (-B - sq) / (f64(2.0) * A)
        h = h2
        if wp.abs(h1) <= wp.abs(h2):
            h = h1
    return wp.vec4d(c[0] + h * g.ax[0], c[1] + h * g.ax[1], c[2] + h * g.ax[2], ok)


@wp.func
def _rim_dist(g: GuideW, x: vec3d, a: f64):
    q = _rim_point(g, a)
    if q[3] == f64(0.0):
        return f64(1e300)
    return wp.length(x - vec3d(q[0], q[1], q[2]))


@wp.func
def _rim_query(g: GuideW, x: vec3d):
    full = g.aspan >= G_FULL
    step = g.aspan / f64(G_RIM_SAMPLES - 1)
    if full:
        step = G_TWO_PI / f64(G_RIM_SAMPLES)
    best = g.a0
    bd = f64(1e301)
    for k in range(G_RIM_SAMPLES):
        a = g.a0 + f64(k) * step
        dk = _rim_dist(g, x, a)
        if dk < bd:
            bd = dk
            best = a
    lo = g.a0
    hi = g.a0 + g.aspan
    for _r in range(G_RIM_ROUNDS):
        step = step / f64(4.0)
        b0 = best
        bd = f64(1e301)
        for j in range(9):
            a = b0 + step * f64(j - 4)
            if not full:
                a = wp.clamp(a, lo, hi)
            dj = _rim_dist(g, x, a)
            if dj < bd:
                bd = dj
                best = a
    q4 = _rim_point(g, best)
    q = vec3d(q4[0], q4[1], q4[2])
    v = x - q
    dist = wp.length(v)
    h = Hit()
    h.sd = dist
    h.cp = q
    if dist > f64(1e-15):
        h.n = v / dist
    else:
        h.n = g.e1 * wp.cos(best) + g.e2 * wp.sin(best)
    return h


@wp.func
def _helix_crest(g: GuideW, x: vec3d, d: vec3d, hh: f64, thx: f64, q_t: vec3d, n_t: vec3d):
    """guides._helix_crest: a helix guide with its crest - the nearest of
    the tube's answer, the walls' and the land's in the axial section at
    the point's angle, signed by the section's inside test."""
    r_e = g.r - g.rm * wp.cos(g.ext)
    w_e = g.rm * wp.sin(g.ext)
    er = g.e1 * wp.cos(thx) + g.e2 * wp.sin(thx)
    rx = wp.dot(d, er)
    u = g.hand * (thx - g.phase) / G_TWO_PI
    u = u - wp.floor(u)
    zc = g.z0 + g.pitch * (u + wp.floor((hh - g.z0) / g.pitch - u + f64(0.5)))
    zeta = hh - zc
    has = int(0)
    if zc >= g.z0 - f64(1e-15) and zc <= g.z1 + f64(1e-15):
        has = 1
    zl = zeta
    if has != 0:
        if zeta >= f64(0.0):
            zl = wp.max(zeta, w_e)
        else:
            zl = -wp.max(-zeta, w_e)
    hl = wp.clamp(zc + zl, g.u0, g.u1)
    q = g.p + g.ax * hl + er * g.rin
    n = er
    best = wp.length(x - q)
    sg = f64(1.0)
    if zeta < f64(0.0):
        sg = f64(-1.0)
    # ties go tube, wall, land (guides._helix_crest's argmin order)
    if has != 0:
        if g.rin > r_e:
            rw = wp.clamp(rx, r_e, g.rin)
            q_w = g.p + g.ax * (zc + sg * w_e) + er * rw
            dw = wp.length(x - q_w)
            if dw <= best:
                best = dw
                q = q_w
                n = g.ax * (-sg)
        dt = wp.length(x - q_t)
        if dt <= best:
            best = dt
            q = q_t
            n = n_t
    az = wp.abs(zeta)
    prof = g.rin
    if has != 0 and az < w_e:
        prof = g.rin
        if az < g.rm:
            prof = g.r - wp.sqrt(wp.max(g.rm * g.rm - az * az, f64(0.0)))
    h = Hit()
    v = x - q
    dist = wp.length(v)
    s = f64(1.0)
    if rx < prof:
        s = f64(-1.0)
    h.sd = s * dist
    h.cp = q
    h.pn = n
    if dist > f64(1e-15):
        h.n = v * (s / dist)
    else:
        h.n = n
    return h


@wp.func
def guide_query(g: GuideW, x: vec3d):
    """Signed distance, closest point and outward direction of x (the
    guide's frame) against guide g: guides.query's arithmetic."""
    d = x - g.p
    hh = wp.dot(d, g.ax)
    zero = wp.int32(0)
    one = wp.int32(1)
    if g.code == G_CYL or g.code == G_TORUS:
        perp = d - g.ax * hh
        th = wp.atan2(wp.dot(perp, g.e2), wp.dot(perp, g.e1))
        a = _clamp_angle(th, g.a0, g.aspan)
        er = g.e1 * wp.cos(a) + g.e2 * wp.sin(a)
        if g.code == G_CYL:
            hc = wp.clamp(hh, g.z0, g.z1)
            q = g.p + g.ax * hc + er * g.r
            sg = zero
            if g.r > f64(0.0):
                sg = one
            return _finish(x, q, er * g.side, sg, zero)
        ct = g.p + er * g.r
        w = x - ct
        b = _clamp_angle(wp.atan2(wp.dot(w, g.ax), wp.dot(w, er)), g.b0, g.bspan)
        m = er * wp.cos(b) + g.ax * wp.sin(b)
        sg2 = zero
        if g.rm > f64(0.0):
            sg2 = one
        return _finish(x, ct + m * g.rm, m, sg2, zero)
    if g.code == G_HELIX:
        perp = d - g.ax * hh
        thx = wp.atan2(wp.dot(perp, g.e2), wp.dot(perp, g.e1))
        u = g.hand * (thx - g.phase) / G_TWO_PI
        u = u - wp.floor(u)
        k = wp.floor((hh - g.z0) / g.pitch - u + f64(0.5))
        z = wp.clamp(g.z0 + g.pitch * (u + k), g.z0, g.z1)
        tp = g.hand * G_TWO_PI / g.pitch
        for _it in range(G_NEWTON):
            t1 = g.phase + tp * (z - g.z0)
            er1 = g.e1 * wp.cos(t1) + g.e2 * wp.sin(t1)
            et1 = g.e1 * (-wp.sin(t1)) + g.e2 * wp.cos(t1)
            c = g.p + g.ax * z + er1 * g.r
            c1 = g.ax + et1 * (g.r * tp)
            c2 = er1 * (-g.r * tp * tp)
            dc = c - x
            gg = wp.dot(dc, c1)
            gp = wp.dot(c1, c1) + wp.dot(dc, c2)
            z = wp.clamp(z - gg / gp, g.z0, g.z1)
        t2 = g.phase + tp * (z - g.z0)
        er2 = g.e1 * wp.cos(t2) + g.e2 * wp.sin(t2)
        et2 = g.e1 * (-wp.sin(t2)) + g.e2 * wp.cos(t2)
        cc = g.p + g.ax * z + er2 * g.r
        tt = wp.normalize(g.ax + et2 * (g.r * tp))
        n1 = -er2
        n2 = wp.normalize(g.ax - tt * wp.dot(tt, g.ax))
        ww = x - cc
        beta = wp.clamp(wp.atan2(wp.dot(ww, n2), wp.dot(ww, n1)), -g.ext, g.ext)
        mm = n1 * wp.cos(beta) + n2 * wp.sin(beta)
        if g.rin > f64(0.0):
            return _helix_crest(g, x, d, hh, thx, cc + mm * g.rm, -mm)
        return _finish(x, cc + mm * g.rm, -mm, one, zero)
    if g.code == G_ANNULUS:
        inpl = d - g.ax * hh
        rho = wp.length(inpl)
        dirn = g.e1
        if rho > f64(1e-15):
            dirn = inpl / rho
        rc = wp.clamp(rho, g.rin, g.rout)
        if g.aspan < G_FULL:
            ths = wp.atan2(wp.dot(inpl, g.e2), wp.dot(inpl, g.e1))
            asec = _clamp_angle(ths, g.a0, g.aspan)
            dd = _fmod2pi(ths - asec + G_PI) - G_PI
            if wp.abs(dd) >= f64(1e-15):
                ers = g.e1 * wp.cos(asec) + g.e2 * wp.sin(asec)
                rc = wp.clamp(wp.dot(inpl, ers), g.rin, g.rout)
                dirn = ers
        fr = zero
        if g.side < f64(0.0) and rho < g.rin:
            fr = one
        return _finish(x, g.p + dirn * rc, g.ax, one, fr)
    if g.code == G_RIM:
        return _rim_query(g, x)
    # RECT
    uc = wp.clamp(wp.dot(d, g.e1), g.u0, g.u1)
    vc = wp.clamp(wp.dot(d, g.e2), g.v0, g.v1)
    return _finish(x, g.p + g.e1 * uc + g.e2 * vc, g.ax, one, zero)


# What guide_lower takes off its bound against the float64 rounding of its
# own arithmetic: its square roots take differences of squares of radial
# sizes (a few mm: ~1e-5 m^2, rounded at ~1e-21 m^2), which near zero is
# up to ~1e-10 m of distance; a nanometre covers it ten times over, and
# costs a search nothing (it culls against a best of a cord's radius).
G_LB_TOL = wp.constant(f64(1.0e-9))


@wp.func
def guide_lower(g: GuideW, x: vec3d):
    """A lower bound on the distance from x to every point of g's patch
    (rung G.3t), from the surface the patch lies on, without the atan2 a
    query solves for: a cylinder patch lies on its infinite cylinder,
    within its angles and between its end planes (sqrt of the horizontal
    gap - to the arc's nearer end where x is outside its angles, else the
    radial gap - and the axial gap, squared and summed: orthogonal); a torus patch on its torus (the
    distance to its centre circle less the tube radius); a helix's groove
    and crest inside the shell of revolution between their least and
    greatest radius over their axial range; an annulus in its plane and
    between its radii; a rectangle in its plane and its bounds; a rim on
    the hole's cylinder AND on the surface it leaves through (a plane, or
    a cylinder: the larger of the gaps).  Each is the distance to a set
    that holds the patch, so no point of the patch is nearer; less
    G_LB_TOL for rounding.  guide_query's arithmetic (atan2, the helix's
    Newton, the rim's sampled search) costs ~10 us of one thread's float64
    latency on the RTX 3090 Ti, and the substep's searches asked ~30
    guides a particle within the contact reach of 4.1's cascade, which a
    bounding sphere does not cull inside a long chamber (out/g3t)."""
    d = x - g.p
    hh = wp.dot(d, g.ax)
    perp = d - g.ax * hh
    rho = wp.length(perp)
    lb = f64(0.0)
    if g.code == G_CYL:
        gr = rho - g.r
        gr2 = gr * gr
        if g.aspan < G_FULL and rho > f64(0.0):
            # outside the patch's angles (at phi from its mid direction,
            # past the half span s / 2): its nearest point is at an end
            # of the arc, delta = phi - s / 2 round, and the horizontal
            # distance rho^2 + r^2 - 2 rho r cos(delta) - from cos(phi)
            # and sin(phi) >= 0, no atan2 (rung G.3t: the chambers' bores
            # and the posts are cut in angular patches, which all have the
            # same radial gap)
            cphi = wp.clamp(wp.dot(perp, g.uc) / rho, f64(-1.0), f64(1.0))
            if cphi < g.ch:
                sphi = wp.sqrt(wp.max(f64(1.0) - cphi * cphi, f64(0.0)))
                cdel = cphi * g.ch + sphi * g.sh
                gr2 = wp.max(gr2, rho * rho + g.r * g.r - f64(2.0) * rho * g.r * cdel)
        ga = wp.max(wp.max(g.z0 - hh, hh - g.z1), f64(0.0))
        lb = wp.sqrt(gr2 + ga * ga)
    elif g.code == G_TORUS:
        gr = rho - g.r
        lb = wp.sqrt(gr * gr + hh * hh) - g.rm
    elif g.code == G_HELIX:
        rlo = g.r - g.rm
        rhi = g.r + g.rm
        zlo = g.z0 - g.rm
        zhi = g.z1 + g.rm
        if g.rin > f64(0.0):
            rhi = wp.max(rhi, g.rin)
            zlo = wp.min(zlo, g.u0)
            zhi = wp.max(zhi, g.u1)
        gr = wp.max(wp.max(rlo - rho, rho - rhi), f64(0.0))
        ga = wp.max(wp.max(zlo - hh, hh - zhi), f64(0.0))
        lb = wp.sqrt(gr * gr + ga * ga)
    elif g.code == G_ANNULUS:
        gr = wp.max(wp.max(g.rin - rho, rho - g.rout), f64(0.0))
        lb = wp.sqrt(hh * hh + gr * gr)
    elif g.code == G_RECT:
        du = wp.dot(d, g.e1)
        dv = wp.dot(d, g.e2)
        gu = wp.max(wp.max(g.u0 - du, du - g.u1), f64(0.0))
        gv = wp.max(wp.max(g.v0 - dv, dv - g.v1), f64(0.0))
        lb = wp.sqrt(hh * hh + gu * gu + gv * gv)
    else:
        # a rim: on the hole's cylinder, and on the surface it exits
        lb = wp.abs(rho - g.r)
        if g.stype == 0:
            lb = wp.max(lb, wp.abs(wp.dot(x - g.sp, g.sn)))
        else:
            w = x - g.sp
            ws = w - g.sn * wp.dot(w, g.sn)
            lb = wp.max(lb, wp.abs(wp.length(ws) - g.sr))
    return lb - G_LB_TOL


@wp.func
def guide_far(g: GuideW, x: vec3d, lim: f64):
    """True where every point of g's patch is further than lim from x: its
    bounding sphere (guides.bound_sphere) or the surface it lies on
    (guide_lower, rung G.3t) is - each a lower bound on the distance - so
    no answer of g can be within lim, and a search keeping answers within
    lim skips its query.  A search's answer is the same with the second
    test as without it (test_G_3t_guide_lower)."""
    if wp.length(x - g.bc) - g.br > lim:
        return True
    return guide_lower(g, x) > lim


@wp.kernel
def k_guides_nearest(guides: wp.array(dtype=GuideW), x: wp.array(dtype=vec3d), sd: wp.array(dtype=f64),
                     cp: wp.array(dtype=vec3d), nn: wp.array(dtype=vec3d), which: wp.array(dtype=wp.int32)):
    """Each point against a body's guides: the nearest patch (least |sd|)
    and its sign, as guides.query_many - culled by the guides' bounding
    spheres as the solver's searches are (guide_far), so that comparing it
    with query_many (test_G_1_guide_warp_matches_numpy) proves the culling
    exact."""
    i = wp.tid()
    best = f64(1e300)
    bi = wp.int32(-1)
    bh = Hit()
    for j in range(guides.shape[0]):
        if guide_far(guides[j], x[i], best):
            continue
        h = guide_query(guides[j], x[i])
        if wp.abs(h.sd) < best:
            best = wp.abs(h.sd)
            bh = h
            bi = wp.int32(j)
    sd[i] = bh.sd
    cp[i] = bh.cp
    nn[i] = bh.n
    which[i] = bi


def to_warp(compiled, device=None):
    """An array of GuideW from compiled guides (guides.compile_guide)."""
    device = device or gpu.device()
    out = []
    for G in compiled:
        g = GuideW()
        g.code = wp.int32(G["code"])
        for k in ("p", "ax", "e1", "e2", "sp", "sn"):
            setattr(g, k, vec3d(*[float(v) for v in G[k]]))
        g.stype = wp.int32(G["stype"])
        g.sr = f64(float(G["sr"]))
        bc, br = bound_sphere(G)
        g.bc = vec3d(*[float(v) for v in bc])
        g.br = f64(min(float(br), 1.0e300))
        am = float(G["a0"]) + 0.5 * float(G["aspan"])
        e1, e2 = np.asarray(G["e1"], float), np.asarray(G["e2"], float)
        g.uc = vec3d(*[float(v) for v in e1 * np.cos(am) + e2 * np.sin(am)])
        g.ch = f64(float(np.cos(0.5 * float(G["aspan"]))))
        g.sh = f64(float(np.sin(0.5 * float(G["aspan"]))))
        for k in ("r", "rm", "z0", "z1", "a0", "aspan", "b0", "bspan", "pitch", "hand", "phase", "ext", "side", "rin",
                  "rout", "u0", "u1", "v0", "v1"):
            setattr(g, k, f64(float(G[k])))
        out.append(g)
    return wp.array(out, dtype=GuideW, device=device)


@wp.kernel
def k_guides_lower(guides: wp.array(dtype=GuideW), x: wp.array(dtype=vec3d), lb: wp.array2d(dtype=f64),
                   sd: wp.array2d(dtype=f64)):
    """Every point against every guide: guide_lower's bound and the
    query's |sd| (for test_G_3t_guide_lower: the bound never exceeds the
    distance)."""
    i, j = wp.tid()
    lb[i, j] = guide_lower(guides[j], x[i])
    sd[i, j] = wp.abs(guide_query(guides[j], x[i]).sd)


def lower_bounds(compiled, P, device=None):
    """(guide_lower, |sd|) of points P against each compiled guide, arrays
    (len(P), len(compiled)), on the Warp device (rung G.3t)."""
    device = device or gpu.device()
    P = np.asarray(P, float).reshape(-1, 3)
    ga = to_warp(compiled, device)
    xa = wp.array(P, dtype=vec3d, device=device)
    lb = wp.zeros((len(P), len(compiled)), dtype=f64, device=device)
    sd = wp.zeros((len(P), len(compiled)), dtype=f64, device=device)
    wp.launch(k_guides_lower, dim=(len(P), len(compiled)), inputs=[ga, xa, lb, sd], device=device)
    return lb.numpy(), sd.numpy()


def nearest(compiled, P, device=None):
    """(sd, cp, n, which) of points P against compiled guides, on the Warp
    device: the kernel's answer, for checking it against guides.query_many."""
    device = device or gpu.device()
    P = np.asarray(P, float).reshape(-1, 3)
    n = len(P)
    ga = to_warp(compiled, device)
    xa = wp.array(P, dtype=vec3d, device=device)
    sd = wp.zeros(n, dtype=f64, device=device)
    cp = wp.zeros(n, dtype=vec3d, device=device)
    nn = wp.zeros(n, dtype=vec3d, device=device)
    wh = wp.zeros(n, dtype=wp.int32, device=device)
    wp.launch(k_guides_nearest, dim=n, inputs=[ga, xa, sd, cp, nn, wh], device=device)
    return sd.numpy(), cp.numpy(), nn.numpy(), wh.numpy().astype(np.int64)
