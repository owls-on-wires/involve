#!/usr/bin/env bash
# The golden check with coreutils (GOAL.md, ground rule 1): the reference
# set (reference/, or the folder given) is exactly the files
# tests/reference_manifest.json lists, each with its sha256.  The same
# check as crates/involve/tests/reference_set.rs, for a machine without
# the Rust toolchain (or to check a fetched release asset before use).
# Exit 0 when it matches; 1 with what differs otherwise.
#
#   tools/check_reference.sh [--prune] [DIR]
#
# --prune first deletes the files under DIR the manifest does not list (a
# set unpacked from an older, larger release asset: rung C.3 of
# goal-v1.4.0 removed the T1, T2 and L5 runs' outputs), then checks as
# without it: every listed file must be there with its sha256.
set -euo pipefail
prune=0
if [ "${1:-}" = "--prune" ]; then
    prune=1
    shift
fi
here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/.." && pwd)"
dir="${1:-${INVOLVE_REFERENCE:-$repo/reference}}"
manifest="$repo/tests/reference_manifest.json"
[ -d "$dir" ] || { echo "no reference set at $dir" >&2; exit 1; }
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
# The manifest writes one file per line under "files":
#   "T1/hang_down/events.csv": {"content": "...", "sha256": "<hex>", "size": 23},
sed -n 's/^  "\([^"]*\)": {.*"sha256": "\([0-9a-f]\{64\}\)".*$/\2  \1/p' "$manifest" | LC_ALL=C sort -k2 >"$tmp/want"
cut -c67- "$tmp/want" >"$tmp/want.names"
(cd "$dir" && find . -type f | sed 's|^\./||' | LC_ALL=C sort) >"$tmp/have.names"
if [ "$prune" = 1 ]; then
    LC_ALL=C comm -13 "$tmp/want.names" "$tmp/have.names" >"$tmp/extra.names"
    if [ -s "$tmp/extra.names" ]; then
        (cd "$dir" && while IFS= read -r f; do rm -f -- "$f"; done) <"$tmp/extra.names"
        find "$dir" -mindepth 1 -type d -empty -delete
        echo "pruned $(wc -l <"$tmp/extra.names") files the manifest does not list"
        (cd "$dir" && find . -type f | sed 's|^\./||' | LC_ALL=C sort) >"$tmp/have.names"
    fi
fi
n="$(wc -l <"$tmp/want")"
[ "$n" -gt 0 ] || { echo "no files read from $manifest" >&2; exit 1; }
if ! cmp -s "$tmp/want.names" "$tmp/have.names"; then
    echo "the files differ from the manifest's ('<' manifest only, '>' folder only):" >&2
    diff "$tmp/want.names" "$tmp/have.names" | grep '^[<>]' | head -20 >&2
    exit 1
fi
if ! (cd "$dir" && sha256sum --check --quiet --strict "$tmp/want"); then
    echo "files differ from the manifest's sha256 (above)" >&2
    exit 1
fi
echo "the reference set at $dir is the manifest's: $n files, every sha256 equal"
