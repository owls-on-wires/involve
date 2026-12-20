#!/usr/bin/env bash
# The examples' runs (since 1.6.0): the one writer of examples/*.isim.
# Every scene in examples/ has its run beside it, <name>.isim, as
# `involve run <name>.iscene` writes it by default, so a reader opens a
# run in the viewer without running anything.  Since rung AN.2 (2.0.0's
# item 1) examples/ is 1.27.0's committed folder, kept until its last
# readers (the e2e suite, the fuzz seeds) build their own and then removed
# with this script; the release's asset is tools/pack_examples.sh's, built
# from the sources.
#
# Since 1.7.0, also the one writer of examples/ladders/.  Each ladder
# case, tests/cases/<case>/ (its scene.json the one copy anyone edits),
# is packed to examples/ladders/<case>.iscene by `involve pack` (the name
# pack's default, the case's folder), then run from inside
# examples/ladders/ as `involve run <case>.iscene <flags> --force`, <flags>
# the case's own `flags` file (the harness's: spring_stop's --no-check,
# since its guides have no mesh and the start checks refuse it).  An
# examples/ladders/ file without its case is removed, and said.
#
#   tools/run_examples.sh [BIN]     BIN: default target/release/involve
#
# Build the binary from the tree first (`cargo build --release`).  Each
# scene is run from inside its folder as `involve run <name>.iscene`: the
# scene path a run records (summary.md's `- scene:`, the npz metas'
# `scene`) is the path as given, so it is `<name>.iscene` here, in the
# test that holds the runs, and in a user's run from the unpacked folder.
# `--force` replaces the run already there (byte-identical to a fresh run,
# measured).
#
# The runs are Involve's output and follow the goldens' rules: a run moves
# only in a named change by this command, and
# crates/involve/tests/files.rs
# (every_example_has_its_run_beside_it_as_this_binary_writes_it,
# every_ladder_case_is_an_example_packed_from_its_scene) fails when a
# committed run or ladder scene is not what the binary writes, the
# writer's version and the run's timing aside.  The script prints each
# file's size and whether its bytes moved, for the change's record.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
bin="${1:-$here/target/release/involve}"
if [ ! -x "$bin" ]; then
    echo "tools/run_examples.sh: no binary at $bin (cargo build --release first)" >&2
    exit 66
fi
bin="$(cd "$(dirname "$bin")" && pwd)/$(basename "$bin")"
"$bin" version | head -2
shopt -s nullglob
before="$(mktemp -d)"
trap 'rm -rf "$before"' EXIT
total=0
moved=0
count=0
last=0

# same_but_timing A B: the two runs are the same but for summary.md's
# wall time and route-check CPU, masked as the test masks them
# (involve_golden::masked_summary).  A rerun differs from the committed run
# in its timing alone on a busy host (0.0 s against 0.1 s, measured
# on capstan's and drum's), and keeping the committed bytes then
# keeps a run from moving in a change that did not move it; the writer's
# version is not masked here, so a version bump still moves every run.
mask_timing() {
    sed -E 's/^- wall time .*/- wall time */; s/^(- route checks: [^(]*) \(.*/\1 (* CPU)/' "$1"
}
same_but_timing() {
    local ua ub
    ua="$(mktemp -d "$before/unpacked.XXXXXX")"
    ub="$(mktemp -d "$before/unpacked.XXXXXX")"
    "$bin" unpack "$1" -o "$ua" > /dev/null
    "$bin" unpack "$2" -o "$ub" > /dev/null
    diff -r -q -x summary.md "$ua" "$ub" > /dev/null \
        && cmp -s <(mask_timing "$ua/summary.md") <(mask_timing "$ub/summary.md")
}

# red_cases: the cases on crates/involve/tests/ladders.rs's RED, one a line: each
# waits for a capability, written in its proposed fields, which the reader refuses by name (the
# harness holds that it does), so it has no run to ship and is skipped here, as
# crates/involve/tests/files.rs's example-parity pair skips it.  RED's rows are one a line,
# ("case", "capability", "field"); the list not found is an error, not an empty list.
red_cases() {
    local harness="$here/crates/involve/tests/ladders.rs"
    grep -q '^const RED: &\[(&str, &str, &str)\] = &\[' "$harness" || {
        echo "$0: no three-column RED in $harness" >&2
        return 66
    }
    sed -n '/^const RED: &\[(&str, &str, &str)\] = &\[/,/^\];/p' "$harness" \
        | sed -nE 's/^[[:space:]]*\("([A-Za-z0-9_]+)",.*/\1/p'
}
# keep REL: a copy of examples/REL as it was, for `note` to compare.
# note FILE REL: print FILE's size (also left in $last) and whether it
# moved against the copy `keep` took of examples/REL before it was written.
note() {
    local file="$1" rel="$2" size state
    if [ ! -f "$before/$rel" ]; then
        state="new"
        moved=$((moved + 1))
    elif cmp -s "$before/$rel" "$file"; then
        state="unchanged"
    elif [ "${file##*.}" = isim ] && same_but_timing "$before/$rel" "$file"; then
        cp "$before/$rel" "$file"
        state="unchanged (but for its timing: the committed bytes kept)"
    else
        state="moved"
        moved=$((moved + 1))
    fi
    count=$((count + 1))
    size="$(wc -c < "$file")"
    printf '%-32s %9s bytes  %s\n' "$rel" "$size" "$state"
    last="$size"
}

keep() {
    local rel="$1"
    if [ -f "$here/examples/$rel" ]; then
        mkdir -p "$(dirname "$before/$rel")"
        cp "$here/examples/$rel" "$before/$rel"
    fi
}

# The examples' scenes.
cd "$here/examples"
scenes=(*.iscene)
if [ "${#scenes[@]}" -eq 0 ]; then
    echo "tools/run_examples.sh: examples/ holds no .iscene" >&2
    exit 66
fi
runs=0
for scene in "${scenes[@]}"; do
    name="${scene%.iscene}"
    keep "$name.isim"
    "$bin" run "$scene" -q --force > /dev/null
    note "$name.isim" "$name.isim"
    total=$((total + last))
    runs=$((runs + 1))
done

# The ladder cases.
red="$(red_cases)"
cases=()
for dir in "$here"/tests/cases/*/; do
    case_name="$(basename "$dir")"
    if grep -qxF "$case_name" <<< "$red"; then
        printf '%-32s %9s        red: waits on RED, no run\n' "ladders/$case_name" ""
        continue
    fi
    cases+=("$case_name")
done
if [ "${#cases[@]}" -eq 0 ]; then
    echo "tools/run_examples.sh: tests/cases/ holds no case" >&2
    exit 66
fi
mkdir -p "$here/examples/ladders"
cd "$here/examples/ladders"
for f in *; do
    case_name="${f%.*}"
    if [ ! -d "$here/tests/cases/$case_name" ] || grep -qxF "$case_name" <<< "$red"; then
        rm -- "$f"
        printf '%-32s %9s        removed (no case under tests/cases/, or a RED one)\n' "ladders/$f" ""
        moved=$((moved + 1))
    fi
done
for case_name in "${cases[@]}"; do
    src="$here/tests/cases/$case_name"
    read -ra flags < "$src/flags"
    keep "ladders/$case_name.iscene"
    # pack runs the start checks and the design check and
    # refuses (2) on a start-check event, so a case run with --no-check is
    # packed with it; the checks' report (stderr) is the case's, not the
    # record's, and a refusal still stops the script with its words
    pack_flags=()
    for f in "${flags[@]}"; do
        if [ "$f" = --no-check ]; then
            pack_flags+=(--no-check)
        fi
    done
    "$bin" pack "$src/scene.json" -o "$case_name.iscene" "${pack_flags[@]}" > /dev/null 2> "$before/pack.err" \
        || { cat "$before/pack.err" >&2; exit 1; }
    note "$case_name.iscene" "ladders/$case_name.iscene"
    keep "ladders/$case_name.isim"
    "$bin" run "$case_name.iscene" "${flags[@]}" --force > /dev/null
    note "$case_name.isim" "ladders/$case_name.isim"
    total=$((total + last))
    runs=$((runs + 1))
done
printf '%-32s %9s bytes  %s runs; %s of %s files new or moved\n' "total of the runs" "$total" "$runs" "$moved" "$count"
