#!/usr/bin/env python3
"""Rung P.6's projection of every 4.x rung's wall time (CPU only, no GPU).

    python3 tools/p6_projection.py            # print the table and the rows
    python3 tools/p6_projection.py --write    # also rewrite runtimes.csv's
                                              # P.6-projection rows

Why this exists.  P.6 measured the cost of one substep of the exported r4
scene (and its A-B-C subset) on the GPU at f0 = 0 and f0 = 0.1, and the
coupling guard's omega dt per body against the exporter's estimate (within
0.5 %).  A 4.x rung's wall time is (ms a substep) x (substeps), and the
substep is set by the coupling guard: omega dt <= COUPLING_LIMIT 1.4, the
exporter targeting 1.2 (scene.substep_for).  The first version of this
projection took the substep at the rung's START (4.1e-5 s collapsed), but
omega is not constant along a stroke: B's drive run from A's top pin to B's
top is ~1 mm and almost radial when collapsed, weighted (axis . n)^2 ~ 1e-3
in the slide's coupling, so it adds almost nothing; as B rises it turns
axial and B needs 2.4e-5 s by f = 0.03 and 2.2e-5 by f = 0.1.  A fixed
substep must be the smallest any part of the stroke needs, or the guard
raises CouplingUnstable part way.  So this script:

  1. exports the scene on the CPU (mk2's exporter, radiant-strike-mk2/
     src/scene.py) at a grid of extensions f and reads the exporter's
     coupling estimate omega(f) for each moving body - the same function
     the P.6 test held the guard to - and the particle count n(f);
  2. for each rung and start point, walks the rung's f(t) (settle, the
     stroke on routes.stroke or the 0.2 s minimum-jerk pull, the hold),
     and projects
       fixed:    duration / dt_fix x ms, dt_fix = substep_for(max omega
                 over the f range the rung traverses);
       adaptive: P.7's scheme, dt = interval / ceil(interval omega(f) / 1.2)
                 each 1 ms output interval, summed (omega, n interpolated
                 linearly in f between grid points);
  3. ms a substep from a least-squares line ms = a + b n through P.6's four
     measured scenes (r4 and A-B-C at f0 0 and 0.1), at the n the rung's
     scene has at each f.

What it leaves out (so 4.5 - 4.7 are lower bounds): body samples (seats,
the lands and the foot lip), tier 2's rotational coupling (+~12 % omega,
plan 3.2) and its body-body work.  4.2 / 4.3 have three columns on the A-B-C
subset, which the exporter writes with one: omega x sqrt(3) (three times
the cord stiffness on the same B and C) and n x 3 (4.3's tackle loop adds
the plan's 1500 / 1050 more).

The blade strings away from the start: routes.windings' string route at
f 0.02 and 0.25 - 1 has a waypoint (z 110.99 mm, at the barrel's run to the
fairlead) the taut cord leaves by 3.1 mm, and the exporter's design check refuses the lay (it is
drawn for a route the strings do not take once paid out).  The coupling
estimate reads the cord as it lies, not the sketch, so where export()
refuses, this script lays that cord without the waypoint check (cached
apart from the exporter's lays, so export() never picks it up) and forms
the estimate itself (exporter.coupling, the same function; runs taken at
their laid length - their pretension strain, under 1e-3, changes omega by
under 0.05 %).  The strings only couple to D, which is never the binding
body.

Cost: the grid's 26 CPU exports take about an hour cold (each lay tens of
seconds a cord), cached in out/p6_projection.json and the exporter's lay
cache; `--fresh` recomputes.  The projection itself is instant.
"""

import argparse
import csv
import hashlib
import json
import math
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
sys.path.insert(0, ROOT)
sys.path.insert(0, os.path.join(ROOT, "scenes"))

import level4  # noqa: E402

CACHE = os.path.join(ROOT, "out", "p6_projection.json")
RUNTIMES = os.path.join(ROOT, "tests", "runtimes.csv")
BUDGET_MIN = 15.0           # the user's per-rung budget (2026-11-04)
P7_MIN = 12.0               # plan 4: P.7 is needed if 4.4 - 4.9 project over this
INTERVAL = 1e-3             # s: the exporter's output interval (output_rate 1000)
OMEGA_DT = 1.2              # the exporter's target (scene.substep_for)
MEASURED_COMMIT = "551919d"  # the code P.6's profile measured

# P.6's measured profile (tests/test_level4.py::test_P_6_rest's printout at
# 551919d, INVOLVE-GOAL.md design record P.6 item 7): (scene, f0) ->
# (particles, ms a substep).  Measurements, not derivable on the CPU.
PROFILE = {("r4", 0.0): (5479, 49.21), ("r4", 0.1): (5435, 50.22),
           ("ABC", 0.0): (394, 9.01), ("ABC", 0.1): (380, 10.26)}

# f grid: dense where B's drive run turns from radial to axial (f 0 - 0.1,
# B's omega doubles by f 0.03 and peaks near 0.05), then to each rung's end
# (4.1 - 4.3 on the subset reach f0 + 0.8; 4.4 - 4.9 reach 1, where C binds)
GRID = {"r4": [0.0, 0.01, 0.02, 0.03, 0.04, 0.05, 0.07, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0],
        "ABC": [0.0, 0.01, 0.02, 0.03, 0.04, 0.05, 0.07, 0.1, 0.25, 0.5, 0.75, 0.8, 0.9]}


def ms_line():
    n = np.array([v[0] for v in PROFILE.values()], float)
    m = np.array([v[1] for v in PROFILE.values()], float)
    b, a = np.polyfit(n, m, 1)
    return lambda k: a + b * k


def _manual(ex, L, which, f, cname_fail):
    """The coupling estimate at f built from the pieces of export() (same
    bodies, routes, lays, cord), the cords in `cname_fail` laid without
    the waypoint check and cached under their own name."""
    import trimesh
    from involve.proximity import MeshQuery
    from involve.scene import Scene
    base = os.path.join(ex.OUT, "r4")
    paths = ex.meshes(L, os.path.join(base, "meshes"))
    folder = os.path.join(ROOT, "out", "p6_projection", f"{which}_f{f:g}")
    os.makedirs(folder, exist_ok=True)
    sc = Scene()
    sc.path = os.path.join(folder, "scene.json")
    for b in ex.bodies(L, f, 1, paths, lambda q: os.path.relpath(q, folder), parts=ex.SUBSETS[which]):
        sc.add_body(**b)
    sc.solver.spacing = 3e-4
    mq = {b.name: MeshQuery.from_trimesh(trimesh.load(sc.mesh_path(b), force="mesh"), b.position, b.quaternion,
                                         name=b.name) for b in sc.bodies}
    routes_ = ex.intended_routes(L, f, which, 1 if which == "ABC" else 3)
    cd = ex.cord(L)
    for cname, (W, feats) in routes_.items():
        if cname in cname_fail:
            key = hashlib.sha256(repr((ex._lay_key(L), cname, f, which,
                                       [np.round(np.asarray(w), 9).tolist() for w in W])).encode()).hexdigest()[:12]
            cp = os.path.join(ROOT, "out", "p6_projection", f"lay-nocheck-{cname}-{key}.npz")
            if os.path.exists(cp):
                z = np.load(cp, allow_pickle=True)
                X, fe = z["X"], z["fe"].item()
            else:
                keep = ex._seg_dist
                ex._seg_dist = lambda W_, X_: np.zeros(len(W_))
                try:
                    X, fe = ex.lay(L, W, feats, list(mq.values()), sc.solver.spacing)
                finally:
                    ex._seg_dist = keep
                np.savez(cp, X=X, fe=np.array(fe, dtype=object))
        else:
            X, fe = ex._lay_cached(L, base, cname, W, feats, list(mq.values()), sc.solver.spacing, f, which)
        s = ex._arc(X)
        sc.add_cable(name=cname, points=X.tolist(), features=[dict(v, s=float(s[i])) for i, v in sorted(fe.items())],
                     particles=True, **cd)
    return sc, ex.coupling(sc, mq)


def estimate(which, f):
    """{omega: {body: rad/s}, n: particles, how: export | manual} at f."""
    ex = level4.exporter()
    import mechanics
    from involve.check import particles
    from involve.scene import Scene
    try:
        path, e = ex.export("r4", sections=4 if which == "r4" else 3, f0=f, tier=1, drive="angle",
                            hold=0.05, variant=level4.VARIANT)
        sc = Scene.load(path)
        om, how = e["omega"], "export"
    except mechanics.DesignError as err:
        print(f"  {which} f {f:g}: export refuses ({err}); laying without the waypoint check", flush=True)
        L = ex.layout("r4", level4.VARIANT)
        # which cords the check refuses: the strings at mid-stroke (docstring)
        routes_ = ex.intended_routes(L, f, which, 1 if which == "ABC" else 3)
        bad = [c for c in routes_ if c.startswith("S_")] if which == "r4" else list(routes_)
        sc, om = _manual(ex, L, which, f, set(bad))
        how = "manual (no waypoint check: " + ",".join(bad) + ")"
    n = sum(len(particles(sc, c)[0]) for c in sc.cables)
    return {"omega": om, "n": n, "how": how}


def table(fresh=False):
    data = {}
    if os.path.exists(CACHE) and not fresh:
        with open(CACHE) as fh:
            data = json.load(fh)
    for which, fs in GRID.items():
        for f in fs:
            k = f"{which}@{f:g}"
            if k not in data:
                data[k] = estimate(which, f)
                print(f"  {k}: n {data[k]['n']}, omega {data[k]['omega']}", flush=True)
                os.makedirs(os.path.dirname(CACHE), exist_ok=True)
                with open(CACHE, "w") as fh:
                    json.dump(data, fh, indent=1)
    return data


def curves(data, which, scale_omega=1.0, scale_n=1.0):
    fs = np.array(GRID[which])
    w = np.array([max(data[f"{which}@{f:g}"]["omega"].values()) for f in fs]) * scale_omega
    n = np.array([data[f"{which}@{f:g}"]["n"] for f in fs]) * scale_n
    return fs, w, n


def profile_ft(kind, f_a, f_b, L, settle, hold):
    """f(t) samples (one per output interval) and the duration: settle at
    f_a, the move, then hold at f_b."""
    import routes
    if kind == "stroke":            # the drum on routes.stroke over the stroke's time
        T = L.extension_time if f_b > f_a else L.retraction_time
        move = lambda t: f_a + (f_b - f_a) * routes.stroke(t, T, L.p.accel_time)
    else:                           # 4.1 - 4.3: the 0.2 s minimum-jerk pull (plan, 4.1)
        T = 0.2
        move = lambda t: f_a + (f_b - f_a) * (10 * (t / T) ** 3 - 15 * (t / T) ** 4 + 6 * (t / T) ** 5)
    dur = settle + T + hold
    ts = (np.arange(int(round(dur / INTERVAL))) + 0.5) * INTERVAL
    f = np.array([f_a if t < settle else (move(t - settle) if t < settle + T else f_b) for t in ts])
    return f, dur


def project(data):
    ex = level4.exporter()
    L = ex.layout("r4", level4.VARIANT)
    ms = ms_line()
    settle = ex.SETTLE
    tail = 0.03              # s held after a stroke (plan 3.4's 0.52 s for 4.4 = SETTLE + extension_time + this)
    # 4.3's three-column subset with its tackle (plan 3.4: 1500 vs 4.2's 1050 particles)
    n43 = 1500.0 / 1050.0
    pull = 0.8               # 4.1 (plan 4): the end moves d = 0.8 travel, so B's f by 0.8
    rungs = [  # rung, scene, sqrt-cols, n scale, kind, f range(start)->end, runs, hold, note
        ("4.1", "ABC", 1.0, 1.0, "pull", lambda f0: (f0, f0 + pull), 1, 0.27 - settle - 0.2, ""),
        ("4.2", "ABC", math.sqrt(3), 3.0, "pull", lambda f0: (f0, f0 + pull), 1, 0.30 - settle - 0.2, ""),
        ("4.3", "ABC", math.sqrt(3), 3.0 * n43, "pull", lambda f0: (f0, f0 + pull), 1, 0.30 - settle - 0.2, ""),
        ("4.4", "r4", 1.0, 1.0, "stroke", lambda f0: (f0, 1.0), 1, tail, ""),
        ("4.5", "r4", 1.0, 1.0, "stroke", lambda f0: (f0, 1.0), 2, tail, "lower bound (seats)"),
        ("4.6", "r4", 1.0, 1.0, "stroke", lambda f0: (1.0, 0.0), 1, tail, "1 -> home whatever f0; lower bound (seats)"),
        ("4.7", "r4", 1.0, 1.0, "stroke", lambda f0: (f0, 1.0), 1, tail, "lower bound (tier 2, seats)"),
        ("4.8", "r4", 1.0, 1.0, None, None, 0, 0.0, "refuses at t = 0"),
        ("4.9", "r4", 1.0, 1.0, "stroke", lambda f0: (f0, 1.0), 1, tail, ""),
    ]
    out = []
    for f0 in (0.0, 0.1):
        for r, which, sw, sn, kind, rng, runs, hold, note in rungs:
            if kind is None:
                out.append(dict(rung=r, f0=f0, fixed_s=0.0, adaptive_s=0.0, dt_fix=None, dt_min=None,
                                f_a=None, f_b=None, note=note))
                continue
            fs, w, n = curves(data, which, sw, sn)
            f_a, f_b = rng(f0)
            fts, dur = profile_ft(kind, f_a, f_b, L, settle, hold)
            lo, hi = min(f_a, f_b), max(f_a, f_b)
            # the largest omega the stroke meets: the grid points inside its
            # range and the interpolated ends
            inside = [np.interp(lo, fs, w), np.interp(hi, fs, w)] + [x for g, x in zip(fs, w) if lo <= g <= hi]
            wmax = max(inside)
            dt_fix = ex.substep_for({"max": wmax}, OMEGA_DT)
            n_max = max([np.interp(lo, fs, n), np.interp(hi, fs, n)] + [x for g, x in zip(fs, n) if lo <= g <= hi])
            fixed = runs * dur / dt_fix * ms(n_max) / 1e3
            wt = np.interp(fts, fs, w)
            nt = np.interp(fts, fs, n)
            k = np.ceil(INTERVAL * wt / OMEGA_DT)
            adaptive = runs * float(np.sum(k * ms(nt))) / 1e3
            out.append(dict(rung=r, f0=f0, fixed_s=fixed, adaptive_s=adaptive, dt_fix=dt_fix,
                            dt_min=OMEGA_DT / wmax, f_a=f_a, f_b=f_b, dur=dur, runs=runs,
                            ms=ms(n_max), note=note))
    return out


FIXED_START = {"4.6": "starts extended (f 1 -> home), no start point to choose",
               "4.8": "refuses at t = 0"}


def start_rule(rows):
    """The user's rule: start at f0 = 0, the collapsed state, unless its
    projection exceeds the 15-min budget; then f0 = 0.1, recorded.  Says
    also whether f0 = 0.1 brings the rung inside the budget (it need not:
    the substep a stroke needs is set past f = 0.03 whichever end it
    starts from)."""
    by = {(x["rung"], x["f0"]): x for x in rows}
    res = {}
    for r in sorted({x["rung"] for x in rows}):
        a, b = by[(r, 0.0)], by[(r, 0.1)]
        res[r] = {}
        for mode in ("fixed_s", "adaptive_s"):
            ma, mb = a[mode] / 60, b[mode] / 60
            if r in FIXED_START:
                res[r][mode] = f"{FIXED_START[r]} ({ma:.1f} min)"
            elif ma <= BUDGET_MIN:
                res[r][mode] = f"f0 0 ({ma:.1f} min)"
            elif mb <= BUDGET_MIN:
                res[r][mode] = f"f0 0.1 ({ma:.1f} min at f0 0, {mb:.1f} at 0.1)"
            else:
                res[r][mode] = f"f0 0.1 by the rule, still over ({ma:.1f} min at f0 0, {mb:.1f} at 0.1)"
    return res


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--write", action="store_true", help="rewrite runtimes.csv's P.6-projection rows")
    ap.add_argument("--fresh", action="store_true", help="recompute the coupling grid")
    a = ap.parse_args()
    data = table(a.fresh)
    print("\ncoupling estimate (max over bodies, the binding body) and the substep at omega dt 1.2:")
    for which in GRID:
        for f in GRID[which]:
            d = data[f"{which}@{f:g}"]
            b = max(d["omega"], key=d["omega"].get)
            print(f"  {which:3s} f {f:<5g} n {d['n']:5d}  " +
                  "  ".join(f"{k} {v:8.0f}" for k, v in sorted(d["omega"].items())) +
                  f"  -> {b}, dt {OMEGA_DT / d['omega'][b]:.3g} s  [{d['how']}]")
    rows = project(data)
    rule = start_rule(rows)
    print("\nrung  f0   f range      dur s  dt_fix    ms     fixed min  adaptive min  note")
    for x in rows:
        if x["dt_fix"] is None:
            print(f"  {x['rung']}  {x['f0']:<4g} -                                     0.0        0.0      {x['note']}")
            continue
        print(f"  {x['rung']}  {x['f0']:<4g} {x['f_a']:.2f} -> {x['f_b']:.2f}  {x['dur'] * x['runs']:.3f}  "
              f"{x['dt_fix']:.2g}  {x['ms']:6.2f}  {x['fixed_s'] / 60:8.1f}  {x['adaptive_s'] / 60:10.1f}    {x['note']}")
    print("\nstart point under the 15-min rule (fixed dt | adaptive, P.7):")
    for r, v in rule.items():
        print(f"  {r}: fixed: {v['fixed_s']}\n       adaptive: {v['adaptive_s']}")
    need = any(x["fixed_s"] / 60 > P7_MIN for x in rows if x["f0"] == 0.0 and x["rung"] >= "4.4")
    print(f"\nadaptive_needed (any of 4.4 - 4.9 over {P7_MIN:g} min at f0 0, fixed dt): {need}")
    new = []
    for x in rows:
        tag = f"P.6-projection-{x['rung']}-f0-{x['f0']:.1f}"
        new.append([tag, f"{x['fixed_s']:.0f}", MEASURED_COMMIT])
        new.append([tag + "-adaptive", f"{x['adaptive_s']:.0f}", MEASURED_COMMIT])
    print("\nrows:")
    for row in new:
        print("  " + ",".join(row))
    if a.write:
        with open(RUNTIMES) as fh:
            old = list(csv.reader(fh))
        keep = [r for r in old if not (r and r[0].startswith("P.6-projection-"))]
        i = next((k for k, r in enumerate(keep) if r and r[0] == "P.6"), len(keep))
        with open(RUNTIMES, "w", newline="") as fh:
            csv.writer(fh, lineterminator="\n").writerows(keep[:i] + new + keep[i:])
        print(f"wrote {len(new)} rows to {RUNTIMES}")


if __name__ == "__main__":
    main()
