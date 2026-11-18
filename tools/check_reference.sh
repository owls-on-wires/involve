#!/usr/bin/env bash
# The golden check with coreutils (1.0.0's ground rule 1): the reference
# set (reference/, or the folder given) is exactly the files
# tests/reference_manifest.json lists, each with its sha256.  The same
# check as crates/involve/tests/reference_set.rs, for a machine without
# the Rust toolchain (or to check a fetched release asset before use).
# Exit 0 when it matches; 1 with what differs otherwise.
#
#   tools/check_reference.sh [--prune] [--from ASSETS] [DIR]
#
# --prune first deletes the files under DIR the manifest does not list (a
# set unpacked from an older, larger release asset: rung C.3 of
# goal-v1.4.0 removed the T1, T2 and L5 runs' outputs), then checks as
# without it: every listed file must be there with its sha256.
#
# --from ASSETS first unpacks the archive tools/pack_reference.sh wrote
# into the folder ASSETS (a release's reference assets, as
# tools/fetch_reference.sh downloads them): one involve-reference-<hex>.tar.zst,
# or its parts .part00, .part01, ... joined in their order (rung B.4 of
# 1.5.0: an archive over GitHub's 2 GiB asset limit is split).  The joined
# bytes are checked against the archive's .sha256 when it is there, and
# only reference/ is unpacked, into DIR: the archive's own manifest never
# replaces the committed one, which the check then holds the set to.
set -euo pipefail
prune=0
from=""
while [ $# -gt 0 ]; do
    case "$1" in
        --prune) prune=1; shift ;;
        --from)
            [ $# -ge 2 ] || { echo "--from needs the folder of the archive" >&2; exit 64; }
            from="$2"; shift 2 ;;
        *) break ;;
    esac
done
here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/.." && pwd)"
dir="${1:-${INVOLVE_REFERENCE:-$repo/reference}}"
manifest="$repo/tests/reference_manifest.json"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
if [ -n "$from" ]; then
    [ -d "$from" ] || { echo "no folder $from to unpack the reference set from" >&2; exit 1; }
    shopt -s nullglob
    wholes=("$from"/involve-reference-*.tar.zst)
    parts=("$from"/involve-reference-*.tar.zst.part[0-9][0-9])
    shopt -u nullglob
    if [ "${#wholes[@]}" -eq 1 ] && [ "${#parts[@]}" -eq 0 ]; then
        archive="${wholes[0]}"
        pieces=("$archive")
    elif [ "${#wholes[@]}" -eq 0 ] && [ "${#parts[@]}" -gt 0 ]; then
        archive="${parts[0]%.part00}"
        # the glob sorts .part00, .part01, ...: they must be one archive's,
        # numbered from 00 without a gap
        for i in "${!parts[@]}"; do
            want_part="$(printf '%s.part%02d' "$archive" "$i")"
            if [ "${parts[$i]}" != "$want_part" ]; then
                echo "the parts in $from are not one archive's numbered from 00: ${parts[$i]} where $want_part was expected" >&2
                exit 1
            fi
        done
        pieces=("${parts[@]}")
    else
        echo "$from holds ${#wholes[@]} involve-reference-*.tar.zst and ${#parts[@]} parts: one archive, whole or in parts, is expected" >&2
        exit 1
    fi
    name="$(basename "$archive")"
    if [ -f "$archive.sha256" ]; then
        want="$(cut -c1-64 "$archive.sha256")"
        have="$(cat "${pieces[@]}" | sha256sum | cut -c1-64)"
        if [ "$want" != "$have" ]; then
            echo "$name (${#pieces[@]} file(s)) joins to sha256 $have, not its .sha256's $want" >&2
            exit 1
        fi
        echo "$name: ${#pieces[@]} file(s), joined to its sha256"
    else
        echo "$name has no .sha256 beside it: only its files' own digests are checked (below)"
    fi
    packed="${name#involve-reference-}"
    packed="${packed%.tar.zst}"
    current="$(sha256sum "$manifest" | cut -c1-12)"
    [ "$packed" = "$current" ] ||
        echo "$name packs manifest $packed; the checkout's is $current (an older set: --prune drops what the manifest no longer lists)"
    mkdir -p "$dir"
    cat "${pieces[@]}" | zstd -dc | tar -xf - -C "$dir" --strip-components=1 reference
fi
[ -d "$dir" ] || { echo "no reference set at $dir" >&2; exit 1; }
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
