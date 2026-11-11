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
# Unpacked at a checkout's root (`tar --zstd -xf FILE`), it gives
# reference/ beside the committed manifest; CI's scheduled job does exactly
# that and runs tools/check_reference.sh before the full tier.  The tar is
# reproducible: sorted names, fixed owner and times, so one set always
# packs to the same bytes.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/.." && pwd)"
out="${1:-$repo/out}"
"$here/check_reference.sh" "$repo/reference"
tag="$(sha256sum "$repo/tests/reference_manifest.json" | cut -c1-12)"
mkdir -p "$out"
file="$out/involve-reference-$tag.tar.zst"
zstd_cmd="zstd -T0 -19"
command -v zstd >/dev/null 2>&1 || zstd_cmd="nix-shell -p zstd --run 'zstd -T0 -19'"
(cd "$repo" && tar --sort=name --owner=0 --group=0 --numeric-owner --mtime='2026-01-01 00:00Z' \
    -cf - reference tests/reference_manifest.json) | eval "$zstd_cmd" >"$file"
(cd "$out" && sha256sum "$(basename "$file")" >"$(basename "$file").sha256")
ls -l "$file"
