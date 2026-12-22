#!/usr/bin/env bash
# One row of the performance baseline per scene (1.26.0's):
# the instructions of one `involve run` under valgrind's callgrind, the
# heap's peak and the allocations under valgrind's DHAT, and the run's own
# counts from a native run (steps, halved steps, Newton iterations,
# least-norm directions, the wall time).  The baseline's table is this
# script's output; any one row is reproduced by giving the
# script that row's scene and flags.
#
#   tools/profile.sh [OPTIONS] SCENE...
#
#   --bin BIN        the binary (default target/release/involve; build it
#                    with `cargo build --release` first)
#   --flags "F..."   the run's flags; without it, a ladder case's own
#                    `flags` file (tests/cases/<case>/flags, beside its
#                    scene.json, or the case of the release folder's
#                    examples/cases/<case>.iscene),
#                    else none.  `--out DIR` is always added.
#   --duration S     run a copy of the scene with scenario.duration = S,
#                    written beside a link to the scene's ../meshes (the
#                    budgets' rule for mk2's cycle to 2.6 s, budgets.rs's
#                    scene_for)
#   --guides         SCENE is a mesh: `involve guides MESH FLAGS` (the
#                    guides budget, flags "--json")
#   --no-dhat        callgrind only (a scene over about 30 min under DHAT)
#   --keep DIR       keep callgrind.out, dhat.json and the native run's
#                    stderr and summary.md under DIR/<slug>/, for
#                    tools/profile_stages.py
#   --no-header      the rows alone
#
# The instruction count is the budgets' own: valgrind --tool=callgrind's
# `Collected` total for the one process, every thread, start and writes
# included (crates/involve/tests/budgets.rs, `callgrind`); its positions
# are written uncompressed and DHAT's frames with their full paths, for
# tools/profile_stages.py (neither moves a count).  It does not
# depend on the host's load.  It does depend on the environment's bytes
# and the paths' lengths (the stack's start and the buffers' alignment
# move with them): r4's stroke was counted 1,731,223 instructions
# (0.023 %) apart from two shells, and up to 2.5 M (0.04 %) was measured between out folders of other lengths.  So every process
# here (the native run, callgrind's, DHAT's) runs as budgets.rs's `Stage`
# runs the budgets: under `env -i`, from a folder
# /tmp/ib<ten digits> holding a copy of the binary (run as ./involve) and
# links `repo` (this repository) and `ref` (its reference/), given the
# scene as repo/... or ref/... (a scene outside the repository by its
# own path) and `--out out`.  The binary reads no variable on these paths
# but its hidden test hooks (INVOLVE_TEST_*), which must stay unset.  Two
# such stages agree within 2 k instructions from any shell, and a row is
# the budget's own count for the same command.
#
# The memory numbers are DHAT's: `peak heap` is the bytes live at t-gmax
# (the heap's maximum, the number massif's peak snapshot samples), `blocks`
# and `bytes` the totals allocated over the run.  The counts come from the
# native run's last stderr line, the solver's own (cli's run line:
# "N steps (H halved, N Newton iterations, N least-norm directions...");
# summary.md carries the steps and Newton iterations, not the least-norm
# count.  `exit` is the run's status: a scene that stops (a triage
# scene's does-not-converge) is measured to its stop and said so.
#
# The by-stage profile (tools/profile_stages.py DIR, on a row kept with
# --keep DIR) needs symbols and line tables, which the release profile
# strips: give --bin a build of the same tree with release's settings and
# both kept (its count is the release binary's within 0.03 %; 0.0012 % was
# measured on r4's stroke):
#
#   cargo build --locked --profile profiling \
#     --config 'profile.profiling.inherits="release"' \
#     --config 'profile.profiling.strip=false' \
#     --config 'profile.profiling.debug="line-tables-only"' -p involve --bin involve
#   tools/profile.sh --bin target/profiling/involve --keep DIR SCENE
#
# Needs valgrind and python3 on PATH (nix-shell -p valgrind python3).
# Wall time is printed beside the counts and asserted nowhere (a ruling of
# 2026-12-12: the host's load moves it).
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
bin="$here/target/release/involve"
flags=""
flags_set=0
duration=""
guides=0
dhat=1
keep=""
header=1
scenes=()
while [ $# -gt 0 ]; do
    case "$1" in
    --bin) bin="$2"; shift 2 ;;
    --flags) flags="$2"; flags_set=1; shift 2 ;;
    --duration) duration="$2"; shift 2 ;;
    --guides) guides=1; shift ;;
    --no-dhat) dhat=0; shift ;;
    --keep) keep="$2"; shift 2 ;;
    --no-header) header=0; shift ;;
    -h | --help) sed -n '2,/^set -euo/p' "${BASH_SOURCE[0]}" | sed '$d'; exit 0 ;;
    --*) echo "tools/profile.sh: unknown option $1" >&2; exit 64 ;;
    *) scenes+=("$1"); shift ;;
    esac
done
if [ ${#scenes[@]} -eq 0 ]; then
    echo "tools/profile.sh: no scene (tools/profile.sh --help)" >&2
    exit 64
fi
if [ ! -x "$bin" ]; then
    echo "tools/profile.sh: no binary at $bin (cargo build --release first)" >&2
    exit 66
fi
for tool in valgrind python3; do
    if ! command -v "$tool" >/dev/null; then
        echo "tools/profile.sh: $tool is not on PATH (nix-shell -p valgrind python3)" >&2
        exit 69
    fi
done
bin="$(cd "$(dirname "$bin")" && pwd)/$(basename "$bin")"
# valgrind by its path: the measured commands run under `env -i`, with no PATH
valgrind="$(command -v valgrind)"
work="$(mktemp -d "${TMPDIR:-/tmp}/involve-profile.XXXXXX")"
stages=()
trap 'rm -rf "$work" "${stages[@]}"' EXIT

# a stage (budgets.rs's `Stage`): /tmp/ib and ten digits, the binary
# copied in, links to the repository and its reference set; its path in
# $stage (a global, not printed: a counter bumped in $(...) would not
# persist, and two stages would share a name)
staged=0
stage=""
new_stage() {
    staged=$((staged + 1))
    stage="$(printf '/tmp/ib%010d' $((($$ * 1000 + staged) % 10000000000)))"
    stages+=("$stage")
    rm -rf "$stage"
    mkdir -p "$stage"
    cp "$bin" "$stage/involve"
    ln -s "$here" "$stage/repo"
    ln -s "$here/reference" "$stage/ref"
}

# SCENE as the stage names it: ref/... under reference/, repo/... under
# the repository, else its own path
in_stage() {
    local abs
    abs="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
    case "$abs" in
    "$here"/reference/*) printf 'ref/%s' "${abs#"$here"/reference/}" ;;
    "$here"/*) printf 'repo/%s' "${abs#"$here"/}" ;;
    *) printf '%s' "$abs" ;;
    esac
}

# the flags a scene runs with: --flags, else its ladder case's file
scene_flags() {
    local scene="$1" dir case
    if [ "$flags_set" = 1 ]; then
        printf '%s' "$flags"
        return
    fi
    dir="$(dirname "$scene")"
    if [ -f "$dir/flags" ]; then
        tr '\n' ' ' <"$dir/flags" | sed 's/ *$//'
        return
    fi
    case "$scene" in
    *examples/cases/*.iscene)
        case="$(basename "$scene" .iscene)"
        if [ -f "$here/tests/cases/$case/flags" ]; then
            tr '\n' ' ' <"$here/tests/cases/$case/flags" | sed 's/ *$//'
        fi
        ;;
    esac
}

# a copy of SCENE with scenario.duration = D in the stage DST, beside a
# link to its meshes, written in Involve's form (indent 1, the bytes
# budgets.rs's scene_for writes: the copy's bytes are read, and counted)
with_duration() {
    local src="$1" d="$2" dst="$3"
    mkdir -p "$dst/scene"
    ln -s "$(cd "$(dirname "$src")/.." && pwd)/meshes" "$dst/meshes"
    python3 -I - "$src" "$d" "$dst/scene/scene.json" <<'EOF'
import json, sys
src, d, dst = sys.argv[1], float(sys.argv[2]), sys.argv[3]
with open(src) as f:
    scene = json.load(f)
scene["scenario"]["duration"] = d
with open(dst, "w") as f:
    json.dump(scene, f, indent=1)
EOF
    printf 'scene/scene.json'
}

# the command's words for SCENE (as the stage names it), from its stage:
# run or guides, its flags, the out folder `out`
command_for() {
    local scene="$1" f="$2"
    if [ "$guides" = 1 ]; then
        # shellcheck disable=SC2086 # the flags are words
        printf '%s\0' ./involve guides "$scene" $f
    else
        # shellcheck disable=SC2086 # the flags are words
        printf '%s\0' ./involve run "$scene" $f --out out
    fi
}

# a stage for SCENE in $stage (with --duration, its copy written there)
stage_for() {
    new_stage
    if [ -n "$duration" ]; then
        with_duration "$1" "$duration" "$stage" >/dev/null
    fi
}

if [ "$header" = 1 ]; then
    echo "| scene | flags | exit | instructions | peak heap (B) | blocks | bytes | frames | steps | halved | Newton | least-norm | wall (s) |"
    echo "|---|---|---|---|---|---|---|---|---|---|---|---|---|"
fi

n=0
for scene in "${scenes[@]}"; do
    n=$((n + 1))
    w="$work/$n"
    mkdir -p "$w"
    f="$(scene_flags "$scene")"
    # each process in a stage of its own (budgets.rs's `Stage`)
    run_scene="$(in_stage "$scene")"
    if [ -n "$duration" ]; then
        run_scene="scene/scene.json"
    fi
    stage_for "$scene"
    st_native="$stage"
    stage_for "$scene"
    st_cg="$stage"
    stage_for "$scene"
    st_dh="$stage"
    mapfile -d '' -t cmd < <(command_for "$run_scene" "$f")

    # the native run, for its counts and its wall time; the two valgrinds
    # side by side (the counts do not depend on load)
    start=$(date +%s.%N)
    set +e
    (cd "$st_native" && env -i "${cmd[@]}") >"$w/native.out" 2>"$w/native.err"
    status=$?
    set -e
    end=$(date +%s.%N)
    (cd "$st_cg" && env -i "$valgrind" --tool=callgrind --compress-pos=no \
        --callgrind-out-file="$w/callgrind.out" "${cmd[@]}") >/dev/null 2>"$w/cg.err" &
    cgpid=$!
    if [ "$dhat" = 1 ]; then
        (cd "$st_dh" && env -i "$valgrind" --tool=dhat --fullpath-after= \
            --dhat-out-file="$w/dhat.json" "${cmd[@]}") >/dev/null 2>"$w/dhat.err" &
        dhpid=$!
        wait "$dhpid" || true
    fi
    wait "$cgpid" || true

    instr="$(sed -n 's/.*Collected : *\([0-9]*\).*/\1/p' "$w/cg.err" | tail -1)"
    if [ -z "$instr" ]; then
        echo "tools/profile.sh: no Collected line from callgrind on $scene:" >&2
        tail -5 "$w/cg.err" >&2
        exit 70
    fi
    peak="-"
    blocks="-"
    bytes="-"
    if [ "$dhat" = 1 ]; then
        peak="$(sed -n 's/.*At t-gmax: *\([0-9,]*\) bytes.*/\1/p' "$w/dhat.err" | tr -d ,)"
        read -r bytes blocks < <(sed -n 's/.*Total: *\([0-9,]*\) bytes in \([0-9,]*\) blocks.*/\1 \2/p' "$w/dhat.err" | tr -d ,)
        if [ -z "$peak" ] || [ -z "$blocks" ]; then
            echo "tools/profile.sh: no DHAT totals on $scene:" >&2
            tail -5 "$w/dhat.err" >&2
            exit 70
        fi
    fi
    # the run's own line (on stdout or stderr): "N frames, N events, N steps (H halved, N Newton
    # iterations, N least-norm directions...), W s -> PATH"
    read -r frames steps halved newton leastnorm < <(python3 -I - "$w/native.out" "$w/native.err" <<'EOF'
import re, sys
text = "".join(open(p, errors="replace").read() for p in sys.argv[1:])
m = None
for m in re.finditer(r"(\d+) frames?, \d+ events?, (\d+) steps? \((\d+) halved, "
                     r"(\d+) Newton iterations?, (\d+) least-norm directions?", text):
    pass
print(" ".join(m.groups()) if m else "- - - - -")
EOF
    )
    wall="$(python3 -I -c 'import sys; print(f"{float(sys.argv[2]) - float(sys.argv[1]):.2f}")' "$start" "$end")"
    if [ -n "$keep" ]; then
        slug="$(printf '%s' "$scene" | sed 's#^\./##; s#[/ ]#_#g')"
        if [ -n "$duration" ]; then
            slug="${slug}@${duration}"
        fi
        mkdir -p "$keep/$slug"
        cp "$w/callgrind.out" "$w/cg.err" "$w/native.out" "$w/native.err" "$keep/$slug/"
        if [ "$dhat" = 1 ]; then
            cp "$w/dhat.json" "$w/dhat.err" "$keep/$slug/"
        fi
        if [ -f "$st_native/out/summary.md" ]; then
            cp "$st_native/out/summary.md" "$keep/$slug/"
        fi
    fi
    shown="${f:-none}"
    if [ -n "$duration" ]; then
        shown="$shown (duration $duration)"
    fi
    if [ "$guides" = 1 ]; then
        shown="guides $shown"
    fi
    echo "| $scene | $shown | $status | $instr | $peak | $blocks | $bytes | $frames | $steps | $halved | $newton | $leastnorm | $wall |"
    rm -rf "$w" "$st_native" "$st_cg" "$st_dh"
done
