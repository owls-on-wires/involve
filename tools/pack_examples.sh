#!/usr/bin/env bash
# The examples folder of the release, built from their sources (rung AN.2,
# 2.0.0's item 1: one hand-edited copy of each scene, everything derived
# from it built rather than committed).  Until 1.27.0 the examples were the
# committed folder examples/, packed copies of scenes kept beside the
# sources; now nothing packed is committed, and this script is the one
# writer of the folder.  From AN.2 to AN.15b it wrote a tarball of its own,
# a release asset; since AN.15b (2.0.0's item 6b) the release is one archive
# per platform, and tools/pack_release.sh puts this folder in it beside the
# binary and the docs:
#
#   OUT/examples/
#     README.md            docs/examples.md, the folder's page
#     <n>-<name>.iscene    each tutorial step of docs/examples/
#     cases/<case>.iscene  each case of tests/cases/ (but those on
#                          ladders.rs's RED, which wait for a capability
#                          and have no run)
#
# Each .iscene is `involve pack <source>/scene.json` by the binary BIN
# (pack's default name, the source's folder), with --no-check for a case
# whose `flags` give it (its start checks refuse it, as the harness runs it
# unchecked).  The scenes ship without runs: a run's summary.md records its
# wall time and route-check CPU, so a run made here would make two builds
# differ, and a reader runs a scene in seconds (docs/examples.md says how).
#
#   tools/pack_examples.sh OUT
#     OUT      default out/examples-folder; OUT/examples must not exist
#     BIN      env INVOLVE_BIN, default target/release/involve (a binary
#              this machine runs: it packs, it is not what ships)
#
# The size cap (moved here from crates/involve/tests/files.rs at AN.2, where
# it bounded the committed runs): the folder, as a tar (the members sorted,
# as the release archive orders them) gzipped with -n -9, is at most
# EXAMPLES_MAX_BYTES, else the build fails (exit 65) and writes no folder,
# printing the size and the cap; INVOLVE_EXAMPLES_MAX_BYTES overrides the
# cap, so a test can lower it and see the failure.  While the bound held
# the runs together (`examples/` and `examples/ladders/` .isim) it was the
# owner's, raised at each crossing: E.4's 10 * 1000 * 1000 (measured
# 122,647 bytes), AD.3's 12 * 1000 * 1000 (10,170,339), AI.6's
# 16 * 1000 * 1000 (12,141,039), AM.13's 17 * 1000 * 1000 (16,045,560); and
# each ladder run at most 2 * 1000 * 1000 (F.1's rule; the largest measured
# then 258,395 bytes), a run alone adding more than 500 kB lowering its
# output rate instead (AI.6's and AM.13's rulings).  The folder holds no
# run now, so it bounds another quantity: the scenes packed and gzipped,
# measured at AN.2 at 125,787 bytes (23 docs examples and 112 cases), when
# it was the tarball this script wrote.  The cap is 1000 * 1000, the room
# left 874,213 bytes (1000 * 1000 - 125_787), about seven times those
# scenes again; a change that crosses it asks the owner with its number,
# as each crossing of the runs' bound did, and if the runs ship again the
# bound is the runs' (17 * 1000 * 1000) again.
#
# Reproducible: the scenes packed by one binary are the same bytes (pack
# writes no time), so two builds give the same files; the script prints the
# folder's path, its gzipped size and the SHA-256 of that tar.gz, so the
# record can show two builds agreeing.  GNU tar and gzip.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
EXAMPLES_MAX_BYTES=$((1000 * 1000))
out="${1:-$here/out/examples-folder}"
bin="${INVOLVE_BIN:-$here/target/release/involve}"
cap="${INVOLVE_EXAMPLES_MAX_BYTES:-$EXAMPLES_MAX_BYTES}"
if [ ! -x "$bin" ]; then
    echo "tools/pack_examples.sh: no binary at $bin (cargo build --release first, or set INVOLVE_BIN)" >&2
    exit 66
fi
case "$cap" in
    '' | *[!0-9]*)
        echo "tools/pack_examples.sh: the cap $cap is not a number of bytes" >&2
        exit 64
        ;;
esac
# red_cases: the cases on crates/involve/tests/ladders.rs's RED, one a line: each
# waits for a capability, written in its proposed fields, which the reader refuses by name (the
# harness holds that it does), so it is not packed here.  RED's rows are one a line,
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
red="$(red_cases)"
stage="$(mktemp -d "${TMPDIR:-/tmp}/involve-examples.XXXXXX")"
trap 'rm -rf "$stage"' EXIT
mkdir -p "$stage/examples/cases"
cp "$here/docs/examples.md" "$stage/examples/README.md"
# pack SCENE FILE [--no-check]: the pack's report (stderr) is the scene's
# check, not the record's; a refused pack stops the build with its words
pack() {
    "$bin" pack "$1" -o "$2" "${@:3}" > /dev/null 2> "$stage/pack.err" \
        || { cat "$stage/pack.err" >&2; echo "tools/pack_examples.sh: involve pack $1 refused" >&2; exit 1; }
}
shopt -s nullglob
steps=0
for dir in "$here"/docs/examples/*/; do
    name="$(basename "$dir")"
    pack "$dir/scene.json" "$stage/examples/$name.iscene"
    steps=$((steps + 1))
done
cases=0
for dir in "$here"/tests/cases/*/; do
    name="$(basename "$dir")"
    grep -qxF "$name" <<< "$red" && continue
    read -ra flags < "$dir/flags"
    pack_flags=()
    for f in "${flags[@]}"; do
        if [ "$f" = --no-check ]; then
            pack_flags+=(--no-check)
        fi
    done
    pack "$dir/scene.json" "$stage/examples/cases/$name.iscene" "${pack_flags[@]}"
    cases=$((cases + 1))
done
if [ "$steps" -eq 0 ] || [ "$cases" -eq 0 ]; then
    echo "tools/pack_examples.sh: $steps docs examples and $cases cases: neither may be none" >&2
    exit 66
fi
rm -f "$stage/pack.err"
mkdir -p "$out"
dest="$(cd "$out" && pwd)/examples"
if [ -e "$dest" ]; then
    echo "tools/pack_examples.sh: $dest exists: give an OUT without an examples/ in it" >&2
    exit 73
fi
# the cap's quantity: the folder as the release archive orders and dates it
tar --sort=name --mtime='1980-01-01 00:00:00Z' --owner=0 --group=0 --numeric-owner \
    --mode='u=rwX,go=rX' --format=gnu -C "$stage" -cf - examples | gzip -n -9 > "$stage/measure.gz"
size="$(wc -c < "$stage/measure.gz")"
sum="$(sha256sum "$stage/measure.gz" | cut -d' ' -f1)"
if [ "$size" -gt "$cap" ]; then
    echo "tools/pack_examples.sh: the examples folder is $size bytes gzipped, over its cap of $cap: no folder written (the owner decides whether it ships, as at each earlier crossing)" >&2
    exit 65
fi
mv "$stage/examples" "$dest"
echo "$dest $size bytes gzipped (cap $cap), $steps docs examples and $cases cases, sha256 $sum"
