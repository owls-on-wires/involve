#!/usr/bin/env bash
# The examples' runs (rung E.4, 1.6.0): the one writer of examples/*.isim.
# Every scene in examples/ has its run beside it, <name>.isim, as
# `involve run <name>.iscene` writes it by default, so a reader opens a
# run in the viewer without running anything (examples/README.md).
#
#   tools/run_examples.sh [BIN]     BIN: default target/release/involve
#
# Build the binary from the tree first (`cargo build --release`).  Each
# scene is run from inside examples/ as `involve run <name>.iscene`: the
# scene path a run records (summary.md's `- scene:`, the npz metas'
# `scene`) is the path as given, so it is `<name>.iscene` here, in the
# test that holds the runs, and in a user's run from the unpacked folder.
# `--force` replaces the run already there (byte-identical to a fresh run,
# measured at E.4).
#
# The runs are Involve's output and follow the goldens' rules: a run moves
# only in a named change by this command, and
# crates/involve/tests/files.rs
# (every_example_has_its_run_beside_it_as_this_binary_writes_it) fails
# when a committed run is not what the binary writes from its scene, the
# writer's version and the run's timing aside.  The script prints each
# run's size and whether its bytes moved, for the change's record.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
bin="${1:-$here/target/release/involve}"
if [ ! -x "$bin" ]; then
    echo "tools/run_examples.sh: no binary at $bin (cargo build --release first)" >&2
    exit 66
fi
bin="$(cd "$(dirname "$bin")" && pwd)/$(basename "$bin")"
"$bin" version | head -2
cd "$here/examples"
shopt -s nullglob
scenes=(*.iscene)
if [ "${#scenes[@]}" -eq 0 ]; then
    echo "tools/run_examples.sh: examples/ holds no .iscene" >&2
    exit 66
fi
before="$(mktemp -d)"
trap 'rm -rf "$before"' EXIT
total=0
moved=0
for scene in "${scenes[@]}"; do
    name="${scene%.iscene}"
    [ -f "$name.isim" ] && cp "$name.isim" "$before/$name.isim"
    "$bin" run "$scene" -q --force > /dev/null
    size="$(wc -c < "$name.isim")"
    total=$((total + size))
    if [ ! -f "$before/$name.isim" ]; then
        state="new"
        moved=$((moved + 1))
    elif cmp -s "$before/$name.isim" "$name.isim"; then
        state="unchanged"
    else
        state="moved"
        moved=$((moved + 1))
    fi
    printf '%-12s %9s bytes  %s\n' "$name.isim" "$size" "$state"
done
printf '%-12s %9s bytes  %s of %s new or moved\n' "total" "$total" "$moved" "${#scenes[@]}"
