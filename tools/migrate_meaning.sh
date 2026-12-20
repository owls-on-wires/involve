#!/usr/bin/env bash
# Does the migration keep each scene's meaning?  (rung AN.6, 2.0.0's item 2:
# the one rewrite of the repository's scenes by `involve migrate`.)
#
# Each scene a rewrite commit changed is run twice: its text before the
# rewrite (that commit's parent) by 1.27.0's binary, and its text after (the
# last rewrite commit's) by this one.  The rewrite is the commits whose
# subject begins "involve: rung AN.6 - every scene of the repository
# rewritten": the one rewrite of every `.json` and `.iscene` scene, and a
# second pass for the twelve `scene.display` fixtures its list missed.  The two copies stand in two trees with the same relative paths
# (each scene's folder, meshes and all, as `git archive` gives it), so a
# path written into an output is the same in both.  Then:
#
#   - a scene the migration dropped nothing from (its `involve migrate`
#     print names no stay) must give tendon.npz, trajectory.npz and
#     events.csv byte-identical (`cmp`);
#   - a scene that lost a stay (and the bare anchor body only the stay
#     named) must give every array that remains equal within the scene's
#     `newton_tol` (`solver.newton_tol`, else the step's default 1e-8),
#     each array compared with the dropped cord's and bodies' entries taken
#     out (an array whose entries are per cord, segment, node or body loses
#     those; the comparison finds them as the columns the new run lacks, in
#     order), and events.csv with the same rows once the rows naming the
#     dropped cord or bodies are taken out of the old;
#   - a scene both binaries refuse must be refused by both with the same
#     exit status.
#
# The flags are the harness's: a case's `flags` file, else none; a run its
# start checks refuse (exit 2) is run again by both with --no-check, so
# the comparison is of the run.  Every run is `--no-pack --quiet`.
#
#   tools/migrate_meaning.sh [OUT]
#     OUT              default out/migrate_meaning: the two trees, the runs,
#                      and table.md (one row a scene), which the record quotes
#     INVOLVE_OLD_BIN  1.27.0's binary; default: built from the tag
#                      involve-v1.27.0, `git archive`d into a folder under
#                      TMPDIR with its own CARGO_TARGET_DIR (a copy never
#                      shares this checkout's target/), removed on any exit.
#                      An archive has no .git, so the build is told the
#                      tag's commit (INVOLVE_GIT_COMMIT) and the --version
#                      check below holds; and no ui/dist (git-ignored), which
#                      1.27.0's release build refuses to lack, so it is given
#                      INVOLVE_APP_DIST: that variable if set, else this
#                      checkout's ui/dist (tools/build-app.sh), the build
#                      stopping with 66 when neither holds an index.html.
#                      Which app the old binary carries does not matter
#                      here: only `involve run` is asked of it, never
#                      `serve`.  (AN.6 attempt 5: attempt 4's default built
#                      in a worktree with no app and failed every time,
#                      leaving the worktree registered.)
#     INVOLVE_BIN      this binary, default target/release/involve
#     MIGRATE_REWRITE  the rewrite commits, separated by spaces; default
#                      the commits whose subject begins "involve: rung
#                      AN.6 - every scene of the repository rewritten"
#     JOBS             runs at once, default half the CPUs
#
# Exit 0 when every scene keeps its meaning, 1 when one does not (the table
# names it), 64 to 74 for a usage, input or system failure.  Needs git,
# tar, python3 (the standard library: npz is read by hand).
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$here"
out="${1:-$here/out/migrate_meaning}"
bin="${INVOLVE_BIN:-$here/target/release/involve}"
jobs="${JOBS:-$(( ($(nproc) + 1) / 2 ))}"
subject='^involve: rung AN.6 - every scene of the repository rewritten'
# oldest first; `last` is the tree every scene is read after
read -ra rewrites <<< "${MIGRATE_REWRITE:-$(git log --reverse --format=%H --grep="$subject" | tr '\n' ' ')}"
if [ "${#rewrites[@]}" = 0 ]; then
    echo "$0: no commit whose subject matches /$subject/ (set MIGRATE_REWRITE)" >&2
    exit 66
fi
last="${rewrites[${#rewrites[@]} - 1]}"
if [ ! -x "$bin" ]; then
    echo "$0: no binary at $bin (cargo build --release first, or set INVOLVE_BIN)" >&2
    exit 66
fi
tmp="${TMPDIR:-/tmp}"
old_bin="${INVOLVE_OLD_BIN:-}"
tag_commit="$(git rev-parse --short=12 'involve-v1.27.0^{commit}')"
built=""
# the trap before anything is made, so a failed build leaves nothing behind
cleanup() {
    if [ -n "$built" ]; then
        rm -rf "$built"
    fi
}
trap cleanup EXIT
if [ -z "$old_bin" ]; then
    app="${INVOLVE_APP_DIST:-$here/ui/dist}"
    if [ ! -f "$app/index.html" ]; then
        echo "$0: no built app at $app, which 1.27.0's release build needs (run tools/build-app.sh, or set INVOLVE_APP_DIST or INVOLVE_OLD_BIN)" >&2
        exit 66
    fi
    app="$(cd "$app" && pwd)"
    built="$(mktemp -d "$tmp/involve-1.27.0.XXXXXX")"
    mkdir "$built/src"
    git archive involve-v1.27.0 | tar -x -C "$built/src"
    (cd "$built/src" && CARGO_TARGET_DIR="$built/target" INVOLVE_GIT_COMMIT="$tag_commit" \
        INVOLVE_APP_DIST="$app" cargo build --release --locked -q -p involve)
    old_bin="$built/target/release/involve"
fi
"$old_bin" --version | grep -q "^commit $tag_commit" || {
    echo "$0: $old_bin is not 1.27.0's binary (commit $tag_commit): $("$old_bin" --version | head -2 | tr '\n' ' ')" >&2
    exit 65
}
rm -rf "$out"
mkdir -p "$out/old" "$out/new" "$out/runs"
# the scenes each rewrite changed: scene files (.json, .display saying
# involve_scene) and .iscene; the old tree takes each scene's folder from
# its own rewrite's parent, the new tree from the last rewrite
: > "$out/scenes.txt"
for c in "${rewrites[@]}"; do
    git diff --name-only "$c^" "$c" -- '*.json' '*.display' '*.iscene' |
        while read -r f; do
            case "$f" in
                *.iscene) echo "$f" ;;
                # grep -c reads the whole text: -q would close the pipe early, and
                # pipefail would then drop a large scene for git's SIGPIPE
                *) git cat-file -p "$c:$f" | grep -c '"involve_scene"' > /dev/null && echo "$f" ;;
            esac
        done | sort > "$out/scenes.$c"
    dirs="$(xargs -n1 dirname < "$out/scenes.$c" | sort -u)"
    # shellcheck disable=SC2086
    git archive "$c^" -- $dirs | tar -x -C "$out/old"
    cat "$out/scenes.$c" >> "$out/scenes.txt"
    rm "$out/scenes.$c"
done
sort -u -o "$out/scenes.txt" "$out/scenes.txt"
dirs="$(xargs -n1 dirname < "$out/scenes.txt" | sort -u)"
# shellcheck disable=SC2086
git archive "$last" -- $dirs | tar -x -C "$out/new"
echo "$(wc -l < "$out/scenes.txt") scenes in ${#rewrites[@]} rewrite commit(s); 1.27.0: $old_bin; this: $bin ($("$bin" --version | head -1))"

# run_pair SCENE: both runs of one scene, and what the old text's migration drops
run_pair() {
    local f="$1" key flags=() code_old code_new
    key="$(echo "$f" | tr '/' '_')"
    local r="$out/runs/$key"
    mkdir -p "$r"
    if [ -f "$out/old/$(dirname "$f")/flags" ]; then
        read -ra flags < "$out/old/$(dirname "$f")/flags"
    fi
    "$bin" migrate "$out/old/$f" -o "$r/migrated.${f##*.}" > "$r/migrate.txt" 2>&1 || true
    run_one() { # BIN TREE DEST FLAGS...
        local b="$1" tree="$2" dest="$3"
        shift 3
        rm -rf "$dest"
        (cd "$out/$tree" && "$b" run "$f" --out "$dest" --no-pack --quiet "$@") > "$dest.log" 2>&1
    }
    set +e
    run_one "$old_bin" old "$r/old" "${flags[@]}"
    code_old=$?
    run_one "$bin" new "$r/new" "${flags[@]}"
    code_new=$?
    if [ "$code_old" = 2 ] && [ "$code_new" = 2 ]; then
        run_one "$old_bin" old "$r/old" "${flags[@]}" --no-check
        code_old=$?
        run_one "$bin" new "$r/new" "${flags[@]}" --no-check
        code_new=$?
        echo "--no-check" > "$r/rerun"
    fi
    set -e
    echo "$code_old $code_new" > "$r/codes"
}
export -f run_pair
export out bin old_bin
# shellcheck disable=SC2016 # $1 is the inner bash's, expanded there
xargs -P "$jobs" -I{} bash -c 'run_pair "$1"' _ {} < "$out/scenes.txt"

python3 -I - "$out" <<'PY'
import json, os, re, struct, sys, zipfile

out = sys.argv[1]
NEWTON_TOL = 1e-8  # the step's default (involve_geom::consts::NEWTON_TOL)
# the meta list naming each array's entries (axis 1), tendon.npz's and trajectory.npz's
NAMED = {
    "q": "coords", "v": "coords", "drive": "coords",
    "tension": "segments", "length": "segments", "rest": "segments",
    "theta": "nodes", "slide": "inner_nodes", "wound": "drums",
    "stop_force": "stops", "stop_gap": "stops", "friction": "friction", "energy": "energy",
    "contact_normal": "contacts", "contact_gap": "contacts",
    "contact_friction": "contacts", "contact_point": "contacts",
    "reaction_force": "reactions", "reaction_moment": "reactions",
    "X": "bodies", "Q": "bodies", "V": "bodies", "W": "bodies", "angle": "bodies",
    "motor_torque": "bodies", "motor_current": "bodies",
}
# 1.27.0's refusal of a scene with no cord, which 2.0.0 runs (rung AN.4)
NO_CORD = "expected a tendons section with at least one cable"


def npy(b):
    """A .npy member: (shape, numbers) for a numeric dtype, else (shape, the text or bytes)."""
    major = b[6]
    at = 10 if major == 1 else 12
    hl = struct.unpack("<H" if major == 1 else "<I", b[8:at])[0]
    h = b[at:at + hl].decode("latin1")
    descr = re.search(r"'descr':\s*'([^']*)'", h).group(1)
    shape = tuple(int(x) for x in re.search(r"'shape':\s*\(([^)]*)\)", h).group(1).split(",") if x.strip())
    data = b[at + hl:]
    if descr.startswith("<U"):
        return shape, data.decode("utf-32-le").rstrip("\x00")
    codes = {"f8": "d", "f4": "f", "i8": "q", "i4": "i", "i2": "h", "i1": "b", "u1": "B", "b1": "?", "u8": "Q", "u4": "I"}
    code = codes.get(descr[1:])
    if code is None:
        return shape, data
    n = 1
    for s in shape:
        n *= s
    vals = struct.unpack((">" if descr[0] == ">" else "<") + code * n, data[: n * struct.calcsize(code)])
    return shape, [float(x) for x in vals]


def load(p):
    z = zipfile.ZipFile(p)
    a = {n[:-4]: npy(z.read(n)) for n in z.namelist()}
    meta = json.loads(a.pop("meta")[1]) if "meta" in a else {}
    return a, meta


def close(a, b, tol):
    return a == b or (a != a and b != b) or abs(a - b) <= tol


def entries(shape, vals):
    """Axis 1's entries, each its values over the frames and the other axes."""
    rows, cols = shape[0], shape[1]
    inner = len(vals) // (rows * cols) if rows * cols else 0
    return [[vals[(r * cols + c) * inner + k] for r in range(rows) for k in range(inner)] for c in range(cols)], inner


def names(k, meta, n):
    key = NAMED.get(k)
    v = meta.get(key) if key else None
    if isinstance(v, list) and len(v) == n and len(set(map(str, v))) == n:
        return [str(x) for x in v]
    return None


def of_dropped(name, cords, bodies):
    return name in bodies or any(name == c or name.startswith(c + ":") for c in cords)


def compare(k, o, n, mo, mn, tol, cords, bodies):
    """None when the array keeps its meaning, else why not; the entries that differ by the stay's
    own terms are returned for the caller to reconcile."""
    (so, vo), (sn, vn) = o, n
    if not isinstance(vo, list) or not isinstance(vn, list):
        return ("bytes differ" if (so, vo) != (sn, vn) else None), {}
    if len(so) < 2 or so[1:] == sn[1:] and not (cords or bodies):
        if so != sn:
            return f"shape {so} to {sn}", {}
        bad = [abs(a - b) for a, b in zip(vo, vn) if not close(a, b, tol)]
        return (f"differs by {max(bad):.3g}" if bad else None), {}
    if len(so) != len(sn) or so[0] != sn[0] or so[2:] != sn[2:]:
        return f"shape {so} to {sn}", {}
    eo, inner = entries(so, vo)
    en, _ = entries(sn, vn)
    no, nn = names(k, mo, so[1]), names(k, mn, sn[1])
    pairs = []
    if no and nn:
        for j, nm in enumerate(nn):
            if nm not in no:
                return f"{nm} is not an entry of the old run", {}
            pairs.append((no.index(nm), j))
        gone = [no[i] for i in range(len(no)) if i not in {p[0] for p in pairs}]
        if any(not of_dropped(g, cords, bodies) for g in gone):
            return f"entries {gone} gone, not the stay's", {}
    else:
        i = 0
        for j, c in enumerate(en):
            while i < len(eo) and not all(close(a, b, tol) for a, b in zip(eo[i], c)):
                i += 1
            if i == len(eo):
                return f"shape {so} to {sn}: an entry of the new run is not in the old", {}
            pairs.append((i, j))
            i += 1
    differ = {}
    for i, j in pairs:
        if not all(close(a, b, tol) for a, b in zip(eo[i], en[j])):
            differ[(no[i] if no else str(i))] = [a - b for a, b in zip(eo[i], en[j])]
    # a dropped body's reaction is the stay's pull on it, reconciled with the rest; any other
    # entry gone with the stay (its segments, its nodes, a dropped body's pose) is the stay's own
    for i in range(len(eo)):
        if k.startswith("reaction_") and i not in {p[0] for p in pairs} and no:
            differ.setdefault("gone:" + no[i], eo[i])
    return None, {"differ": differ, "inner": inner, "frames": so[0]}


def stay_nodes(scene, cords):
    """Each dropped cord's nodes' bodies, from the old scene's text."""
    out = {}
    for c in (scene.get("tendons") or {}).get("cables") or []:
        if c.get("name") in cords:
            out[c["name"]] = [nd.get("body") for nd in c.get("nodes") or []]
    return out


def reconcile(k, d, old, mo, cords, nodes, tol):
    """The entries of `k` that differ, explained as the dropped stay's own terms: its strain energy
    (energy's `elastic` and `start`), its pull on the bodies it ties (reaction_force, balanced:
    the cord holds itself, so its pulls sum to nothing, and an end's pull is its segment's
    tension), and its moment on them (reaction_moment).  None when explained, else why not."""
    differ, inner, frames = d["differ"], d["inner"], d["frames"]
    seg = mo.get("segments") or []
    def col(a, name):
        s, v = old[a]
        e, _ = entries(s, v)
        return e[seg.index(name)]
    tied = {b for ns in nodes.values() for b in ns}
    if k == "energy":
        u = [0.0] * frames
        for c in cords:
            for name in [s for s in seg if s.startswith(c + ":")]:
                t, ln, r = col("tension", name), col("length", name), col("rest", name)
                u = [x + 0.5 * a * (b - cc) for x, a, b, cc in zip(u, t, ln, r)]
        for name, dv in differ.items():
            want = {"elastic": u, "start": [u[0]] * frames}.get(name)
            if want is None or not all(close(a, b, tol) for a, b in zip(dv, want)):
                return f"energy's {name} differs by more than the stay's strain energy"
        return None
    if k in ("reaction_force", "reaction_moment"):
        for name in differ:
            if name.removeprefix("gone:") not in tied:
                return f"{k} of {name}, which no dropped stay ties, differs"
        if k == "reaction_force":
            for f in range(frames):
                tot = [sum(dv[f * inner + x] for dv in differ.values()) for x in range(inner)]
                if any(abs(x) > tol * max(1, len(differ)) for x in tot):
                    return f"the stay's pulls do not balance at frame {f}"
            for c, ns in nodes.items():
                segs = [s for s in seg if s.startswith(c + ":")]
                for end, s in ((ns[0], segs[0]), (ns[-1], segs[-1])):
                    if ns.count(end) != 1 or (end not in differ and "gone:" + end not in differ):
                        continue
                    dv = differ.get(end) or differ["gone:" + end]
                    t = col("tension", s)
                    for f in range(frames):
                        m = sum(dv[f * inner + x] ** 2 for x in range(inner)) ** 0.5
                        if abs(m - t[f]) > tol * max(1.0, t[f]):
                            return f"the pull on {end} is not the tension of {s} at frame {f}"
        return None
    return f"{k} differs: {sorted(differ)}"


def dropped_names(text):
    cords, bodies = [], []
    for line in text.splitlines():
        m = re.match(r"\s+tendons\.cables\[\d+\]\(([^)]*)\): a stay", line)
        if m:
            cords.append(m.group(1))
        m = re.match(r"\s+bodies\[\d+\]\(([^)]*)\): a body fixed to the world", line)
        if m:
            bodies.append(m.group(1))
    return cords, bodies


def scene_doc(path):
    if path.endswith(".iscene"):
        return json.loads(zipfile.ZipFile(path).read("scene.json"))
    return json.load(open(path))


rows, bad, newcap, refused = [], 0, 0, 0
for f in open(os.path.join(out, "scenes.txt")).read().split():
    r = os.path.join(out, "runs", f.replace("/", "_"))
    co, cn = open(os.path.join(r, "codes")).read().split()
    mig = open(os.path.join(r, "migrate.txt")).read()
    vm = re.search(r"version (\d+) to", mig)
    cords, bodies = dropped_names(mig)
    new_doc, old_doc = scene_doc(os.path.join(out, "new", f)), scene_doc(os.path.join(out, "old", f))
    tol = (new_doc.get("solver") or {}).get("newton_tol") or NEWTON_TOL
    nodes = stay_nodes(old_doc, cords)
    rerun = " (--no-check)" if os.path.exists(os.path.join(r, "rerun")) else ""
    cells = {k: "-" for k in ("tendon.npz", "trajectory.npz", "events.csv")}
    ok, verdict = True, "kept"
    if co != cn:
        if co == "65" and cn == "0" and NO_CORD in open(os.path.join(r, "old.log")).read():
            verdict = "1.27.0 refuses a scene with no cord, which 2.0.0 runs (rung AN.4)"
            newcap += 1
        else:
            ok, verdict = False, f"exit {co} to {cn}"
    else:
        if co != "0":
            lo = open(os.path.join(r, "old.log")).read().replace("/old/", "/new/")
            same_words = lo == open(os.path.join(r, "new.log")).read()
            verdict = f"refused by both (exit {co}), " + ("in the same words" if same_words else "the words differ")
            refused += 1
        for name in ("tendon.npz", "trajectory.npz"):
            a, b = os.path.join(r, "old", name), os.path.join(r, "new", name)
            if not (os.path.exists(a) and os.path.exists(b)):
                if os.path.exists(a) != os.path.exists(b):
                    ok, cells[name] = False, "written by one run only"
                continue
            if not cords and not bodies:
                same = open(a, "rb").read() == open(b, "rb").read()
                cells[name] = "identical" if same else "DIFFERS"
                ok = ok and same
                continue
            (oa, mo), (na, mn) = load(a), load(b)
            notes, explained = [], []
            for k in sorted(set(oa) | set(na)):
                if k not in oa or k not in na:
                    notes.append(f"{k}: only in {'old' if k in oa else 'new'}")
                    continue
                why, d = compare(k, oa[k], na[k], mo, mn, tol, cords, bodies)
                if why is None and d and d["differ"]:
                    why = reconcile(k, d, oa, mo, cords, nodes, tol)
                    if why is None:
                        explained.append(k)
                if why:
                    notes.append(f"{k}: {why}")
            ok = ok and not notes
            cells[name] = "; ".join(notes) if notes else (
                "within newton_tol" + (f", {', '.join(explained)} less the stay's own terms" if explained else ""))
        ea, eb = os.path.join(r, "old", "events.csv"), os.path.join(r, "new", "events.csv")
        if os.path.exists(ea) and os.path.exists(eb):
            eo, en = open(ea).read().splitlines(), open(eb).read().splitlines()
            names_gone = cords + bodies
            gone = [l for l in eo[1:] if names_gone and any(re.search(r"(^|[,:\"])" + re.escape(n) + r"($|[,:\[\"])", l) for n in names_gone)]
            same = [l for l in eo if l not in gone] == en
            cells["events.csv"] = (f"the same, the stay's own {len(gone)} taken out" if gone else "identical") if same else "DIFFERS"
            ok = ok and same
        elif os.path.exists(ea) != os.path.exists(eb):
            ok, cells["events.csv"] = False, "written by one run only"
    if not ok:
        bad += 1
        verdict = "NOT KEPT" if verdict == "kept" else verdict + ", NOT KEPT"
    drop = ", ".join([f"stay `{c}`" for c in cords] + [f"body `{b}`" for b in bodies]) or "nothing"
    rows.append(f"| `{f}` | {vm.group(1) if vm else '?'} | {drop} | {cells['tendon.npz']} | {cells['trajectory.npz']} | {cells['events.csv']} | {verdict}{rerun} |")
with open(os.path.join(out, "table.md"), "w") as t:
    t.write("| Scene | From version | Dropped | tendon.npz | trajectory.npz | events.csv | Meaning |\n|---|---:|---|---|---|---|---|\n")
    t.write("\n".join(rows) + "\n")
n = len(rows)
lost = sum(1 for x in rows if "| stay `" in x)
print(f"{n} scenes: {n - bad} kept their meaning ({lost} lost a stay; {refused} refused or failed alike by both; "
      f"{newcap} run only by 2.0.0, having no cord), {bad} did not; the table: {os.path.join(out, 'table.md')}")
sys.exit(1 if bad else 0)
PY
