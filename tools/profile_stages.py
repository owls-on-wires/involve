#!/usr/bin/env python3
"""Where a run's instructions and bytes go, by stage (rung AL.1, 1.26.0's item 0).

    tools/profile_stages.py DIR [--top N]

DIR is one scene's folder that `tools/profile.sh --keep` wrote (its
callgrind.out and, unless --no-dhat, its dhat.json), from a binary with
symbols and line tables: the release profile strips both, so the profile is
taken on `cargo build --profile profiling` (tools/profile.sh's header says
how).  Prints markdown: the stages' instructions, bytes and blocks with their
shares, the source files' self instructions, and the top functions.

The stages partition the total.  Each instruction callgrind counted is given
to a stage by the source location of that instruction (the line tables name
the inlined function's own file and line, so an LU inlined into the solver's
step is still the LU's): a file under one of Involve's crates names its stage
by the crate and, where one file holds two stages (crates/tendon/src/linalg.rs:
the LU and the least-norm SVD), by the Rust function around that line in the
source.  An instruction in a file that names no stage (the standard library,
the allocator, memcpy, a dependency) goes to its function's stage, read the
same way from the symbol; a function that names none either passes its cost
to its callers in proportion to the inclusive cost of each call arc, up the
call graph, until a function that names a stage takes it (a cycle is cut at
its first visit).  What reaches the top unclaimed is "other".  The bytes and
blocks are DHAT's: each allocation site's stack, innermost frame first, is
given to the stage of the first frame that names one.

Prior art (AL.1's notes, the rung's record): callgrind_annotate's self and
inclusive costs, rustc-perf's per-function profiles; the proportional
propagation through the call graph is gprof's (Graham, Kessler and McKusick,
1982), which hands a routine's time to its callers by their call counts;
here by their inclusive cost, which callgrind records exactly.

A row kept from a binary without line tables (the stripped release binary)
gives no instruction a position under crates/, so every stage would read 0 %
and "other" 100 %: the script refuses it by name and exits 65 rather than
print that table (AL.1 attempt 1's verifier's note 3: no silent fallback).
So does a row whose binary had line tables but no symbols (every function
an address, `0x...`: no function names a stage, and what no position names
would reach "other" whole), a dhat.json none of whose frames names a stage
(DHAT run on a stripped binary, or without its full paths: every byte would
be "other"), and any row whose stages, read every way above, claim no
instruction at all (rung AL.13): each refusal names the file and what it
lacks, exit 65.
"""

import json
import os
import re
import sys
from collections import defaultdict

# The stages in the order the record prints them (the brief's seven, then
# the run's other work).
STAGES = [
    "Newton solve",
    "LU",
    "least-norm/SVD",
    "mesh query",
    "monitors",
    "writers",
    "pack",
    "scene read",
    "start checks",
    "other",
]

# (stage, regex on "<path>::<enclosing fn>") for a source location under an
# Involve crate, first match wins.  The path is the file's path from the
# workspace root (crates/<crate>/src/...).
FILE_RULES = [
    ("least-norm/SVD", r"^crates/tendon/src/linalg\.rs::least_norm$"),
    # newton_dir is the LU's caller with lu_solve inlined: its own lines are
    # the operand's copy and negation, the factor's workspace
    ("LU", r"^crates/tendon/src/linalg\.rs::(newton_dir|lu_solve|lu_factor|pivots|pivot_ratio)$"),
    ("start checks", r"^crates/(geom/src/fit|monitors/src/(check|fit|guides)\.rs|design/)"),
    ("mesh query", r"^crates/geom/src/(contact|mesh)\.rs"),
    ("monitors", r"^crates/monitors/"),
    ("writers", r"^crates/output/"),
    ("pack", r"^crates/container/"),
    ("scene read", r"^crates/scene/"),
    # crates/geom's other files (route, chain, pose, num, twist) are shared
    # geometry: they name no stage, so an instruction there goes to the
    # function it was inlined into or to its callers (the solver's
    # residual in a run, the fitter in `involve guides`)
    ("Newton solve", r"^crates/tendon/"),
]

# (stage, regex on a demangled symbol), first match wins: for a function
# whose instructions sit in a file no FILE_RULES names.
SYMBOL_RULES = [
    ("least-norm/SVD", r"(^|[<:\s])nalgebra::|involve_tendon::linalg::least_norm"),
    ("LU", r"involve_tendon::linalg::(newton_dir|lu_solve|lu_factor|pivots|pivot_ratio)\b"),
    ("start checks", r"involve_geom::fit|involve_monitors::(check|fit|guides)|involve_design::"),
    ("mesh query", r"involve_geom::(contact|mesh)::"),
    ("monitors", r"involve_monitors::"),
    ("writers", r"involve_output::"),
    ("pack", r"involve_container::"),
    ("scene read", r"involve_scene::"),
    ("Newton solve", r"involve_tendon::"),
]

# a registry or vendored crate's source: nalgebra is the least-norm's SVD
# (ground rule 6: "nalgebra's SVD, pinned, is the least-norm fallback only")
DEP_FILE_RULES = [("least-norm/SVD", r"/nalgebra-[^/]*/|/simba-[^/]*/")]

# A cross-cut of the stages: the instructions spent inside the allocator
# (glibc's malloc and free and their internals, Rust's growth path) and in
# memset/memcpy/memmove (a zeroed or copied buffer), each still counted in
# the stage it serves.
ALLOC_FNS = re.compile(
    r"^(malloc|free|calloc|realloc|cfree|_int_(malloc|free|realloc|memalign)\w*|malloc_consolidate|"
    r"unlink_chunk\S*|sysmalloc|tcache\w*|__libc_(malloc|free|calloc|realloc)\w*|"
    r"__rust_(alloc|dealloc|realloc|alloc_zeroed)|__rdl_\w+|alloc::raw_vec::\S*(finish_grow|grow_\w+)\S*)$"
)
MEM_FNS = re.compile(r"^__(memset|memcpy|memmove|mempcpy)\w*$")

# A function callgrind could not name (a binary without symbols): its
# address alone.
HEX_FN = re.compile(r"^0x[0-9A-Fa-f]+$")

FN_DEF = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?(?:unsafe\s+)?fn\s+([A-Za-z0-9_]+)")


class Sources:
    """The workspace's Rust sources, for the function around a line."""

    def __init__(self, root):
        self.root = root
        self.cache = {}

    def rel(self, path):
        if path.startswith(self.root + "/"):
            return path[len(self.root) + 1 :]
        return None

    def enclosing_fn(self, rel, line):
        if rel not in self.cache:
            starts = []
            try:
                with open(os.path.join(self.root, rel), encoding="utf-8") as f:
                    for i, text in enumerate(f, 1):
                        m = FN_DEF.match(text)
                        if m:
                            starts.append((i, m.group(1)))
            except OSError:
                pass
            self.cache[rel] = starts
        name = ""
        for start, fn in self.cache[rel]:
            if start > line:
                break
            name = fn
        return name


def first_match(rules, text):
    for stage, rx in rules:
        if re.search(rx, text):
            return stage
    return None


class Classifier:
    def __init__(self, root):
        self.src = Sources(root)
        self.memo = {}

    def location(self, path, line):
        """The stage a source location names, or None."""
        key = (path, line)
        if key in self.memo:
            return self.memo[key]
        stage = None
        rel = self.src.rel(path) if path else None
        if rel and rel.startswith("crates/"):
            fn = self.src.enclosing_fn(rel, line) if line else ""
            stage = first_match(FILE_RULES, f"{rel}::{fn}")
        elif path:
            stage = first_match(DEP_FILE_RULES, path)
        self.memo[key] = stage
        return stage

    @staticmethod
    def symbol(name):
        return first_match(SYMBOL_RULES, name)


def parse_callgrind(path):
    """Self cost by (fn, file, line) and call arcs' inclusive cost."""
    names = {"fn": {}, "fl": {}}
    selfcost = defaultdict(int)  # (fn, file, line) -> Ir
    arcs = defaultdict(int)  # (caller, callee) -> inclusive Ir
    total = 0
    fn = file = None
    callee = None
    in_call = False

    def name_of(kind, value):
        m = re.match(r"\((\d+)\)(?:\s+(.*))?$", value)
        if not m:
            return value
        if m.group(2) is not None:
            names[kind][m.group(1)] = m.group(2)
            return m.group(2)
        return names[kind].get(m.group(1), value)

    with open(path, errors="replace") as f:
        for raw in f:
            line = raw.rstrip("\n")
            if not line or line[0] == "#":
                continue
            c = line[0]
            if c.isdigit() or c in "+-*":
                parts = line.split()
                if len(parts) < 2:
                    in_call = False
                    continue
                cost = int(parts[1])
                if in_call:
                    arcs[(fn, callee)] += cost
                    in_call = False
                else:
                    pos = parts[0]
                    ln = int(pos) if pos.isdigit() else 0
                    selfcost[(fn, file, ln)] += cost
                    total += cost
                continue
            key, _, value = line.partition("=")
            if key == "fn":
                fn = name_of("fn", value)
                file = cur_fl
            elif key == "fl":
                cur_fl = name_of("fl", value)
                file = cur_fl
            elif key in ("fi", "fe"):
                file = name_of("fl", value)
            elif key == "cfn":
                callee = name_of("fn", value)
            elif key in ("cfi", "cfl"):
                name_of("fl", value)
            elif key == "calls":
                in_call = True
            elif key == "summary" or key == "totals":
                pass
    return selfcost, arcs, total


def stage_of_functions(fns, arcs, cls):
    """Each function's distribution over the stages: its symbol's stage, or
    its callers' distributions weighted by the arcs' inclusive cost."""
    callers = defaultdict(list)
    for (a, b), cost in arcs.items():
        if a != b and cost > 0:
            callers[b].append((a, cost))
    dist = {}
    visiting = set()

    def get(fn):
        if fn in dist:
            return dist[fn]
        s = cls.symbol(fn)
        if s:
            dist[fn] = {s: 1.0}
            return dist[fn]
        visiting.add(fn)
        acc = defaultdict(float)
        weight = 0.0
        for caller, cost in callers.get(fn, []):
            if caller in visiting:
                continue
            for st, share in get(caller).items():
                acc[st] += share * cost
            weight += cost
        visiting.discard(fn)
        d = {st: v / weight for st, v in acc.items()} if weight > 0 else {"other": 1.0}
        # memoised only outside a cycle's walk: a function on a cycle is
        # computed again from each entry, its cut caller excluded
        if not visiting:
            dist[fn] = d
        return d

    sys.setrecursionlimit(100000)
    return {fn: get(fn) for fn in fns}


def instructions_by_stage(path, cls):
    selfcost, arcs, total = parse_callgrind(path)
    fns = {k[0] for k in selfcost}
    fdist = stage_of_functions(fns, arcs, cls)
    by_stage = defaultdict(float)
    by_file = defaultdict(int)
    by_fn = defaultdict(int)
    fn_stage = defaultdict(lambda: defaultdict(float))
    alloc = defaultdict(float)
    mem = defaultdict(float)
    for (fn, file, ln), cost in selfcost.items():
        st = cls.location(file, ln)
        shares = {st: 1.0} if st else fdist[fn]
        cross = alloc if ALLOC_FNS.match(fn or "") else mem if MEM_FNS.match(fn or "") else None
        for s, share in shares.items():
            by_stage[s] += cost * share
            fn_stage[fn][s] += cost * share
            if cross is not None:
                cross[s] += cost * share
        rel = cls.src.rel(file or "") or short_path(file or "?")
        if rel == "???":
            rel = "(no line table: glibc, the loader)"
        by_file[rel] += cost
        by_fn[fn] += cost
    return total, by_stage, by_file, by_fn, fn_stage, alloc, mem


def short_path(p):
    for marker in ("/library/", "/registry/src/", "/vendor/"):
        if marker in p:
            return p[p.index(marker) + 1 :].split("/", 2)[-1] if marker == "/registry/src/" else p[p.index(marker) + 1 :]
    return p


FRAME = re.compile(r"^0x[0-9A-Fa-f]+: (.*?)(?: \((?:in )?([^():]+)(?::(\d+))?\))?$")


def bytes_by_stage(path, cls):
    with open(path) as f:
        d = json.load(f)
    frames = d["ftbl"]
    parsed = []
    for fr in frames:
        m = FRAME.match(fr)
        parsed.append((m.group(1), m.group(2), int(m.group(3)) if m.group(3) else 0) if m else (fr, None, 0))
    byte = defaultdict(int)
    blocks = defaultdict(int)
    peak = defaultdict(int)
    for pp in d["pps"]:
        stage = "other"
        for i in pp["fs"]:
            fn, file, ln = parsed[i]
            st = (cls.location(file, ln) if file and file.startswith("/") else None) or cls.symbol(fn)
            if st:
                stage = st
                break
        byte[stage] += pp.get("tb", 0)
        blocks[stage] += pp.get("tbk", 0)
        peak[stage] += pp.get("gb", 0)
    return byte, blocks, peak


def pct(x, t):
    return f"{100.0 * x / t:.2f} %" if t else "-"


def main(argv):
    if len(argv) < 2 or argv[1] in ("-h", "--help"):
        print(__doc__)
        return 64
    folder = argv[1]
    top = int(argv[argv.index("--top") + 1]) if "--top" in argv else 25
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    cls = Classifier(root)
    total, by_stage, by_file, by_fn, fn_stage, alloc, mem = instructions_by_stage(os.path.join(folder, "callgrind.out"), cls)
    # A stripped binary's callgrind.out names no source file of Involve's:
    # the stages could only be read from symbols it does not have either, and
    # the table would be "other" alone.  Refused, not printed (no silent
    # fallback; the header says which build to profile).
    if not any(f.startswith("crates/") for f in by_file):
        print(
            f"profile_stages: {folder}/callgrind.out has no instruction at a source "
            "position under crates/: the binary had no line tables and so no "
            "symbols of Involve's either (a stripped binary: the release profile "
            "strips both); keep the row from the profiling build that "
            "tools/profile.sh's header gives",
            file=sys.stderr,
        )
        return 65
    # A binary with line tables and no symbols (rung AL.13): every function
    # callgrind names is an address, so no symbol names a stage and the
    # instructions without a position under crates/ (the allocator, std,
    # the dependencies) would all be "other" by default, not by reading.
    named = [fn for fn in by_fn if fn and not HEX_FN.match(fn)]
    if not any(Classifier.symbol(fn) for fn in named):
        print(
            f"profile_stages: {folder}/callgrind.out names no function of Involve's "
            f"({len(by_fn) - len(named)} of its {len(by_fn)} functions are bare addresses, "
            "0x...): the binary had no symbols, and every instruction no source position "
            "names would be put in `other`; keep the row from the profiling build that "
            "tools/profile.sh's header gives",
            file=sys.stderr,
        )
        return 65
    # whatever the cause, a table whose stages claim nothing is "other"
    # alone: refused, not printed (rung AL.13)
    if total and by_stage.get("other", 0.0) >= total:
        print(
            f"profile_stages: {folder}/callgrind.out: no instruction of its {total:,} is read "
            "into a stage (every one would be in `other`); the binary's symbols or line "
            "tables do not reach this checkout's crates/ (is it the profiling build of "
            f"this checkout, {root}?)",
            file=sys.stderr,
        )
        return 65
    dh = os.path.join(folder, "dhat.json")
    have_dhat = os.path.exists(dh)
    if have_dhat:
        byte, blocks, peak = bytes_by_stage(dh, cls)
        tb, tbk, tgb = sum(byte.values()), sum(blocks.values()), sum(peak.values())
        # DHAT's frames on a binary without symbols, or without the full
        # paths tools/profile.sh asks for, name no stage: every byte would
        # be `other` (rung AL.13)
        if tb and byte.get("other", 0) >= tb:
            print(
                f"profile_stages: {dh}: no allocation site of its {tb:,} bytes has a frame "
                "that names a stage (the frames carry no symbol or source path of "
                "Involve's: a binary without symbols, or DHAT run without the full "
                "paths tools/profile.sh gives it); every byte would be in `other`",
                file=sys.stderr,
            )
            return 65
    print(f"Instructions (self cost summed): {total:,}\n")
    if have_dhat:
        print("| stage | instructions | share | of which allocator | of which mem* | bytes allocated | share | blocks | share | live at t-gmax | share |")
        print("|---|---|---|---|---|---|---|---|---|---|---|")
    else:
        print("| stage | instructions | share | of which allocator | of which mem* |")
        print("|---|---|---|---|---|")
    for st in STAGES:
        ins = by_stage.get(st, 0.0)
        row = f"| {st} | {ins:,.0f} | {pct(ins, total)} | {pct(alloc.get(st, 0.0), total)} | {pct(mem.get(st, 0.0), total)} |"
        if have_dhat:
            row += f" {byte.get(st, 0):,} | {pct(byte.get(st, 0), tb)} | {blocks.get(st, 0):,} | {pct(blocks.get(st, 0), tbk)} | {peak.get(st, 0):,} | {pct(peak.get(st, 0), tgb)} |"
        print(row)
    ta, tm = sum(alloc.values()), sum(mem.values())
    print(f"| all | {total:,} | 100 % | {pct(ta, total)} | {pct(tm, total)} |" + (f" {tb:,} | | {tbk:,} | | {tgb:,} | |" if have_dhat else ""))
    print(f"\nTop {top} source files by self instructions:\n")
    print("| file | instructions | share |")
    print("|---|---|---|")
    for f, c in sorted(by_file.items(), key=lambda kv: -kv[1])[:top]:
        print(f"| {f} | {c:,} | {pct(c, total)} |")
    print(f"\nTop {top} functions by self instructions (inlined code counted in the function it was inlined into):\n")
    print("| function | instructions | share | stage |")
    print("|---|---|---|---|")
    for fn, c in sorted(by_fn.items(), key=lambda kv: -kv[1])[:top]:
        sts = fn_stage[fn]
        main_st = max(sts.items(), key=lambda kv: kv[1])[0] if sts else "other"
        name = fn if len(fn) <= 110 else fn[:107] + "..."
        print(f"| `{name.replace('|', '/')}` | {c:,} | {pct(c, total)} | {main_st} |")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
