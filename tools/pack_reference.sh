#!/usr/bin/env bash
# Packs the reference set into one archive for a release asset (README,
# "The reference set"): reference/ checked against the committed manifest
# first (tools/check_reference.sh), then reference/ and the manifest in one
# tar compressed with zstd, named by the manifest's own digest so an
# archive names the set it holds:
#
#   tools/pack_reference.sh [OUT_DIR]     -> OUT_DIR/involve-reference-<12 hex>.tar.zst
#                                            (default out/), and its .sha256
#
# GitHub refuses a release asset of 2 GiB or more.  An archive larger than
# PART_BYTES (below) is split into numbered parts, .part00, .part01, ...,
# each at most PART_BYTES, the whole archive's .sha256 beside them; the
# parts joined in their order (`cat`) are the archive, and the script
# checks that they are before it ends.  tools/check_reference.sh --from
# joins them (or takes the one archive), checks the digest and unpacks;
# tools/fetch_reference.sh downloads them from a release (rung B.4 of
# 1.5.0, measured then: 550,878,841 bytes for the 1,821 files of 2.85 GB,
# a quarter of the limit, so one file).
#
# How the asset reaches a release: the owner runs this, then uploads every
# file it wrote (`gh release upload <tag> OUT_DIR/involve-reference-<hex>*`)
# to the release of the version whose manifest it packs; CI's publish job
# then carries the newest release's reference assets to each later release.
#
# INVOLVE_REFERENCE_PART_BYTES sets a smaller part size, to exercise the
# split on a set that fits in one file.
#
# Unpacked at a checkout's root (`tar --zstd -xf FILE`), it gives
# reference/ beside the committed manifest; CI's scheduled job unpacks it
# with tools/check_reference.sh --from before the full tier.  The tar is
# reproducible: sorted names, fixed owner and times, so one set always
# packs to the same bytes.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/.." && pwd)"
out="${1:-$repo/out}"
# Under GitHub's 2 GiB, not at it: the limit is "under 2 GiB", and a MiB
# below leaves no doubt about how GitHub counts it.
limit=$((2 << 30))
part_bytes="${INVOLVE_REFERENCE_PART_BYTES:-$((limit - (1 << 20)))}"
if ! [[ "$part_bytes" =~ ^[0-9]+$ ]] || [ "$part_bytes" -le 0 ] || [ "$part_bytes" -ge "$limit" ]; then
    echo "INVOLVE_REFERENCE_PART_BYTES=$part_bytes: a part must be 1 to $((limit - 1)) bytes" >&2
    exit 64
fi
"$here/check_reference.sh" "$repo/reference"
tag="$(sha256sum "$repo/tests/reference_manifest.json" | cut -c1-12)"
mkdir -p "$out"
name="involve-reference-$tag.tar.zst"
file="$out/$name"
# a previous pack of the same set, whole or in parts, goes first: the parts
# of an older split would otherwise be joined with this one's
rm -f -- "$file" "$file".part[0-9][0-9] "$file.sha256"
zstd_cmd="zstd -T0 -19"
command -v zstd >/dev/null 2>&1 || zstd_cmd="nix-shell -p zstd --run 'zstd -T0 -19'"
(cd "$repo" && tar --sort=name --owner=0 --group=0 --numeric-owner --mtime='2026-01-01 00:00Z' \
    -cf - reference tests/reference_manifest.json) | eval "$zstd_cmd" >"$file"
(cd "$out" && sha256sum "$name" >"$name.sha256")
size="$(stat -c %s "$file")"
if [ "$size" -gt "$part_bytes" ]; then
    # two digits: up to 100 parts, 200 GiB of archive
    split -b "$part_bytes" -d -a 2 "$file" "$file.part"
    rm -f -- "$file"
    want="$(cut -c1-64 "$file.sha256")"
    have="$(cat "$file".part[0-9][0-9] | sha256sum | cut -c1-64)"
    if [ "$want" != "$have" ]; then
        echo "the parts of $name do not join to its sha256 ($have, not $want)" >&2
        exit 1
    fi
    echo "$name is $size bytes, over $part_bytes: split into $(find "$out" -maxdepth 1 -name "$name.part*" | wc -l) parts"
fi
ls -l "$file"*
