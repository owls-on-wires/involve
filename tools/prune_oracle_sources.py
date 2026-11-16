#!/usr/bin/env python3
"""Prunes reference/oracles/sources to what the three oracles read (rung C.3
of goal-v1.4.0, item 3): the scene oracle's sources (oracles/scene/index.json,
`scenes[].source` and `meshes[].source`), the check oracle's scenes
(oracles/check/index.json, `scenes[].path`) and the geom oracle's meshes
(oracles/geom/index.json, `meshes[].source`), and every file a kept scene
names (its `mesh` fields, resolved against the scene's folder: Scene::load
and the check oracle's guide checks open them).  Everything else under
oracles/sources is listed and, with --apply, deleted, empty folders after it.

    tools/prune_oracle_sources.py [--root reference] [--apply]

Without --apply it is a dry run: it prints what it would keep and delete
(counts, bytes, and each deleted path with --list) and changes nothing.
Nothing here runs the Python engine; it reads three JSON indexes and the
scenes they name.
"""
import argparse
import json
import os
import sys


def mesh_paths(doc):
    """Every string value under a key "mesh" in a scene document."""
    out = []
    stack = [doc]
    while stack:
        v = stack.pop()
        if isinstance(v, dict):
            for k, x in v.items():
                if k == "mesh" and isinstance(x, str):
                    out.append(x)
                else:
                    stack.append(x)
        elif isinstance(v, list):
            stack.extend(v)
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default=os.path.join(os.path.dirname(__file__), "..", "reference"))
    ap.add_argument("--apply", action="store_true")
    ap.add_argument("--list", action="store_true")
    a = ap.parse_args()
    root = os.path.realpath(a.root)
    sources = os.path.join(root, "oracles", "sources")
    named = set()
    idx = lambda name: json.load(open(os.path.join(root, "oracles", name, "index.json")))
    scene, check, geom = idx("scene"), idx("check"), idx("geom")
    named |= {r["source"] for r in scene["scenes"]}
    named |= {r["source"] for r in scene["meshes"]}
    named |= {r["path"] for r in check["scenes"]}
    named |= {m["source"] for m in geom["meshes"]}
    indexed = set(named)
    # the meshes each named scene names, resolved against its folder, where
    # they are there (the set was copied without most of the exports'
    # meshes: Scene::load does not open them, the check oracle's scenes do)
    absent = 0
    for rel in sorted(indexed):
        if not rel.endswith(".json"):
            continue
        p = os.path.join(root, rel)
        try:
            doc = json.load(open(p))
        except (OSError, ValueError) as e:
            print(f"cannot read {rel}: {e}", file=sys.stderr)
            return 1
        for m in mesh_paths(doc):
            q = os.path.normpath(os.path.join(os.path.dirname(p), m))
            if os.path.isfile(q):
                named.add(os.path.relpath(q, root))
            else:
                absent += 1
    keep = {n for n in named if n.startswith("oracles/sources/")}
    missing = sorted(n for n in indexed if not os.path.isfile(os.path.join(root, n)))
    if missing:
        print(f"{len(missing)} named files are not there, first {missing[:5]}", file=sys.stderr)
        return 1
    have = []
    for d, _, fs in os.walk(sources):
        for f in fs:
            have.append(os.path.relpath(os.path.join(d, f), root))
    have.sort()
    drop = [h for h in have if h not in keep]
    size = lambda ps: sum(os.path.getsize(os.path.join(root, p)) for p in ps)
    kept = [h for h in have if h in keep]
    print(f"oracles/sources: {len(have)} files, {size(have):,} bytes; the indexes name {len(indexed)} files, "
          f"their scenes {absent} mesh paths that were never in the set")
    print(f"  kept (named by the scene, check and geom oracles or by a kept scene): {len(kept)} files, {size(kept):,} bytes")
    print(f"  deleted: {len(drop)} files, {size(drop):,} bytes")
    by = {}
    for p in drop:
        k = "/".join(p.split("/")[2:4])
        n, b = by.get(k, (0, 0))
        by[k] = (n + 1, b + os.path.getsize(os.path.join(root, p)))
    for k in sorted(by):
        print(f"    {k}: {by[k][0]} files, {by[k][1]:,} bytes")
    if a.list:
        for p in drop:
            print("    -", p)
    if not a.apply:
        print("dry run: nothing deleted (--apply deletes)")
        return 0
    for p in drop:
        os.remove(os.path.join(root, p))
    for d, ds, fs in sorted(os.walk(sources, topdown=False)):
        if not os.listdir(d):
            os.rmdir(d)
    print(f"deleted {len(drop)} files")
    return 0


if __name__ == "__main__":
    sys.exit(main())
