#!/usr/bin/env python3
"""Rung R.8's measurements: the binary's CPU time per reference scene, the
sweep's wall time with its runs in parallel, the viewer's first frame, and a
digest of every output file (phase R's performance targets, CHANGELOG.md).

    python3 tools/bench.py [--bin B] [--out DIR] [--sets T1,T2,L5] [--sweep]
                           [--viewer] [--digests FILE] [--against FILE]

Each reference run (reference/<set>/<name>/) is run by the
binary alone, one at a time, with the flags of the manifest's own command
(`--no-check` on the level 5 runs, as the reference was made).  Its CPU time
is the child's user + system time from wait4(2), so a busy machine slows the
wall clock but not the figure the targets are stated in.

Every optimisation in R.8 is held to "the same bytes before and after":
`--digests FILE` writes the sha256 of every output file of every run, and
`--against FILE` compares with an earlier one.  summary.md carries two
measured times (the wall time and the span checks' CPU, the very lines the
reference's own content digest masks); those two numbers are masked before
hashing, and nothing else is.

`--sweep` runs level 5.5's fourteen runs (the friction sweep mu 0.05 - 0.15
and the blade up, down and horizontal) as one `involve run` call with
several scenes, which spreads them over a thread pool (rayon), each run
serial; their files are digested too, so a parallel run is shown to give
the bytes of a serial one.  `--viewer` times the viewer's first frame of
5.2's motor cycle from a cold server: /api/runs, /api/run and the first
/api/frames chunk.

This machine (i7-12700K) has two kinds of core: a run the scheduler puts on
an E-core (16-19) takes about 1.5x the CPU time of one on a P-core (0-15),
and other tenants' load moves runs between them, so unpinned figures vary
run to run by that much.  `--cpus 2` pins every child to one P-core thread,
which is how the rung's figures are stated, the least of `--repeat 3`; the sweep is pinned to the
P-cores' 16 threads with `--sweep-cpus 0-15` (without it, every CPU).

No physics is measured here; the comparison with the reference is the
tests' (cargo test: crates/involve/tests/reference_set.rs, level_t.rs,
level_5.rs).
"""
import argparse
import fnmatch
import hashlib
import json
import os
import re
import resource
import shutil
import socket
import subprocess
import sys
import time
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(HERE)
SWEEP = ["L5/cycle", "L5/cycle_down", "L5/cycle_horizontal"] + [f"L5/sweep_mu{m}" for m in (
    "0.05", "0.06", "0.07", "0.08", "0.09", "0.1", "0.11", "0.12", "0.13", "0.14", "0.15")]
# summary.md's two measured times: masked before hashing (the reference's own
# content digest, made when the set was frozen, masks the same two)
TIMES = [(re.compile(r"wall time [0-9.eE+-]+ s"), "wall time <t> s"),
         (re.compile(r"\([0-9.eE+-]+ s CPU\)"), "(<t> s CPU)")]


def digest(path):
    data = open(path, "rb").read()
    if path.endswith("summary.md"):
        text = data.decode()
        for rx, mask in TIMES:
            text = rx.sub(mask, text)
        data = text.encode()
    return hashlib.sha256(data).hexdigest()


def digests_of(d):
    return {f: digest(os.path.join(d, f)) for f in sorted(os.listdir(d)) if os.path.isfile(os.path.join(d, f))}


CPUS = None     # --cpus: the CPUs every child is pinned to (None: wherever the scheduler puts it)


def cpu_set(text):
    """'0-15' or '2' or '0,2-3' as a set of CPU numbers."""
    out = set()
    for part in text.split(","):
        lo, _, hi = part.partition("-")
        out.update(range(int(lo), int(hi or lo) + 1))
    return out


def run_timed(cmd, cpus=None):
    """(exit status, wall s, cpu s, stdout+stderr) of one child, its CPU from wait4."""
    t0 = time.perf_counter()
    cpus = cpus if cpus is not None else CPUS
    pin = (lambda: os.sched_setaffinity(0, cpus)) if cpus else None
    p = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, preexec_fn=pin)
    out = p.stdout.read()
    _, status, ru = os.wait4(p.pid, 0)
    p.returncode = os.waitstatus_to_exitcode(status)
    return p.returncode, time.perf_counter() - t0, ru.ru_utime + ru.ru_stime, out.decode(errors="replace")


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--bin", default=os.path.join(REPO, "target", "release", "involve"))
    # the golden runs' scenes and meshes are committed under tests/golden (rung C.3 of goal-v1.4.0)
    ap.add_argument("--root", default=os.path.join(REPO, "tests", "golden"))
    ap.add_argument("--out", default=os.path.join(REPO, "out", "bench"))
    ap.add_argument("--sets", default="T1,T2,L5", help="comma-separated sets or <set>/<glob> runs; '' for none")
    ap.add_argument("--sweep", action="store_true")
    ap.add_argument("--jobs", type=int, default=0, help="the sweep's threads (0: the binary's default)")
    ap.add_argument("--sweep-cpus", default="", help="pin the sweep to these CPUs (e.g. 0-15, the P-cores)")
    ap.add_argument("--viewer", action="store_true")
    ap.add_argument("--repeat", type=int, default=1, help="run each scene N times: the least CPU time is "
                    "reported (the others are what other tenants' load added), and every repeat must write "
                    "the bytes of the first")
    ap.add_argument("--cpus", help="pin each child to these CPUs, e.g. 2 or 0-15 (this machine's i7-12700K: "
                    "0-15 are the P-cores' threads, 16-19 the E-cores, which run the same code ~1.5x slower)")
    ap.add_argument("--digests", help="write every output file's sha256 here (JSON)")
    ap.add_argument("--against", help="compare the digests with this earlier file")
    ap.add_argument("--rehash", action="store_true", help="digest the outputs already in --out, run nothing")
    a = ap.parse_args()
    global CPUS
    if a.cpus:
        CPUS = cpu_set(a.cpus)
    man = json.load(open(os.path.join(REPO, "tests", "reference_manifest.json")))
    every = {n: e for s in man["sets"].values() for n, e in s.items() if "command" in e}
    pats = [p for p in a.sets.split(",") if p]
    chosen = sorted(n for n in every if any(fnmatch.fnmatch(n, p if "/" in p else p + "/*") for p in pats))
    report = {"bin": os.path.abspath(a.bin), "runs": {}, "digests": {}}
    os.makedirs(a.out, exist_ok=True)
    totals = {}
    for name in chosen:
        got = os.path.join(a.out, "serial", name)
        if a.rehash:
            report["digests"][name] = digests_of(got)
            continue
        shutil.rmtree(got, ignore_errors=True)
        os.makedirs(got)
        flags = every[name]["command"].split("--out DIR", 1)[1].split()
        cpus, walls = [], []
        for rep in range(a.repeat):
            # --force: the repeats write into the same folder (rung V.4's
            # output policy refuses a folder that is not empty without it);
            # --no-pack: the run's time, not DIR/NAME.isim's pack (rung AG.2,
            # R.8's definition, as tests/budgets.toml's budgets)
            code, wall, cpu, text = run_timed([a.bin, "run", os.path.join(a.root, name, "scene.json"), "--out", got]
                                              + flags + ["--force", "--no-pack"])
            if code != 0:
                print(f"FAIL {name}: exit {code}\n{text}")
                return 1
            d = digests_of(got)
            if rep and d != report["digests"][name]:
                print(f"FAIL {name}: run {rep + 1} wrote other bytes than run 1 (not deterministic)")
                return 1
            report["digests"][name] = d
            cpus.append(cpu)
            walls.append(wall)
        cpu, wall = min(cpus), min(walls)
        report["runs"][name] = {"cpu": round(cpu, 3), "wall": round(wall, 3), "cpus": [round(c, 3) for c in cpus]}
        s = name.split("/")[0]
        totals[s] = totals.get(s, 0.0) + cpu
        more = f"  (of {', '.join(f'{c:.2f}' for c in cpus)})" if a.repeat > 1 else ""
        print(f"{name:28s} cpu {cpu:7.2f} s  wall {wall:7.2f} s{more}", flush=True)
    for s, t in totals.items():
        print(f"{s}: {t:.2f} s CPU over {sum(1 for n in chosen if n.startswith(s + '/'))} runs")
    if a.sweep:
        base = os.path.join(a.out, "sweep")
        if not a.rehash:
            shutil.rmtree(base, ignore_errors=True)
            os.makedirs(base)
        cmd = [a.bin, "run"] + [os.path.join(a.root, n, "scene.json") for n in SWEEP] + ["--out", base, "--no-check", "--no-pack"]
        if a.jobs:
            cmd += ["--jobs", str(a.jobs)]
        sweep_cpus = cpu_set(a.sweep_cpus) if a.sweep_cpus else set(range(os.cpu_count()))
        code, wall, cpu, text = run_timed(cmd, sweep_cpus) if not a.rehash else (0, 0.0, 0.0, "")
        print(text, end="")
        if code != 0:
            print(f"FAIL sweep: exit {code}")
            return 1
        report["sweep"] = {"wall": round(wall, 3), "cpu": round(cpu, 3), "runs": len(SWEEP), "jobs": a.jobs}
        for n in SWEEP:
            report["digests"]["sweep/" + n] = digests_of(os.path.join(base, n.split("/")[1]))
            if n in report["digests"] and report["digests"][n] != report["digests"]["sweep/" + n]:
                print(f"FAIL sweep: {n} in parallel is not its serial run's bytes")
                return 1
        print(f"sweep: {len(SWEEP)} runs in {wall:.2f} s wall ({cpu:.1f} s CPU)"
              f"{'; every file the serial run bytes' if all(n in report['digests'] for n in SWEEP) else ''}")
    if a.viewer:
        report["viewer"] = viewer_first_frame(a)
    if a.digests:
        json.dump(report, open(a.digests, "w"), indent=1, sort_keys=True)
    if a.against:
        old = json.load(open(a.against))["digests"]
        same = diff = 0
        for name, files in report["digests"].items():
            if name not in old:
                continue
            for f, h in files.items():
                if old[name].get(f) == h:
                    same += 1
                else:
                    diff += 1
                    print(f"DIFFERENT {name}/{f}")
        print(f"digests against {a.against}: {same} files the same, {diff} different")
        if diff:
            return 1
    return 0


def viewer_first_frame(a):
    """A cold server over 5.2's cycle; the time from the first request to
    the end of the first frame chunk (/api/runs, /api/run, /api/frames)."""
    root = os.path.join(a.out, "viewer")
    shutil.rmtree(root, ignore_errors=True)
    os.makedirs(root)
    ref = os.path.join(a.root, "L5", "cycle")
    shutil.copy(os.path.join(ref, "scene.json"), os.path.join(root, "scene.json"))
    os.symlink(os.path.abspath(os.path.join(a.root, "L5", "meshes")), os.path.join(a.out, "meshes")) \
        if not os.path.exists(os.path.join(a.out, "meshes")) else None
    # the run's outputs are the binary's own (rung C.3: the reference set no longer holds L5's)
    # --no-pack: the folder run alone in the root, as R.8's (rung AG.2)
    subprocess.run([a.bin, "run", os.path.join(root, "scene.json"), "--out", root, "--force", "-q", "--no-pack"],
                   check=True, stdout=subprocess.DEVNULL)
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        port = s.getsockname()[1]
    srv = subprocess.Popen([a.bin, "serve", "--port", str(port), "--root", root], stdout=subprocess.PIPE)
    try:
        srv.stdout.readline()                       # "Involve UI: http://..." once it listens
        url = f"http://127.0.0.1:{port}"
        t0 = time.perf_counter()
        runs = json.load(urllib.request.urlopen(url + "/api/runs"))
        rid = runs["runs"][0]["id"] if isinstance(runs, dict) else runs[0]["id"]
        q = urllib.parse.quote(rid)
        run = json.load(urllib.request.urlopen(f"{url}/api/run?run={q}"))
        n = run["frames"]["chunk_frames"]           # the server's own first chunk (~1 MB of records)
        chunk = urllib.request.urlopen(f"{url}/api/frames?run={q}&start=0&count={n}").read()
        dt = time.perf_counter() - t0
    finally:
        srv.kill()
        srv.wait()
    print(f"viewer: first frame chunk of L5/cycle ({n} frames, {len(chunk)} bytes) {dt:.3f} s after the first request")
    return {"first_frame": round(dt, 4), "frames": n, "bytes": len(chunk)}


if __name__ == "__main__":
    sys.exit(main())
