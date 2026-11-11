#!/usr/bin/env bash
# The golden check with coreutils (GOAL.md, ground rule 1): the reference
# set (reference/, or the folder given) is exactly the files
# tests/reference_manifest.json lists, each with its sha256.  The same
# check as crates/involve/tests/reference_set.rs, for a machine without
# the Rust toolchain (or to check a fetched release asset before use).
# Exit 0 when it matches; 1 with what differs otherwise.
#
#   tools/check_reference.sh [DIR]
set -euo pipefail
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
