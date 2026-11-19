#!/usr/bin/env bash
# The examples as one release asset (rung V.9): examples/ (the .iscene
# files, each with its run beside it, and their README) as
# OUT/involve-<version>-examples.tar.gz, which unpacks to a folder
# `examples/`, as the README's quick start uses it.  From rung E.4 (1.6.0)
# the folder holds scenes and simulations: each <name>.iscene's run
# <name>.isim, written by tools/run_examples.sh and held to the binary by
# crates/involve/tests/files.rs; a scene without its run is refused here
# (exit 66) rather than shipped without it.  The asset's size with the
# runs is in rung E.4's record; the runs' own bound is the test's
# (EXAMPLE_RUNS_MAX_BYTES).
#
#   tools/pack_examples.sh OUT [VERSION]     VERSION: default Cargo.toml's
#
# Reproducible: the members sorted by name, dated 1980-01-01, owned by 0:0
# with fixed modes, and gzip without a name or a time (-n), so the same
# examples give the same bytes (tools/release.sh runs it in the clean tree
# of the tag, CI's publish job likewise).  GNU tar and gzip.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${1:?usage: tools/pack_examples.sh OUT [VERSION]}"
version="${2:-$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/Cargo.toml" | head -1)}"
missing=()
for scene in "$here"/examples/*.iscene; do
    [ -f "${scene%.iscene}.isim" ] || missing+=("examples/$(basename "${scene%.iscene}").isim")
done
if [ "${#missing[@]}" -gt 0 ]; then
    echo "tools/pack_examples.sh: no run beside its scene: ${missing[*]} (tools/run_examples.sh writes them)" >&2
    exit 66
fi
mkdir -p "$out"
dest="$(cd "$out" && pwd)/involve-$version-examples.tar.gz"
tar --sort=name --mtime='1980-01-01 00:00:00Z' --owner=0 --group=0 --numeric-owner \
    --mode='u=rwX,go=rX' --format=gnu -C "$here" -cf - examples | gzip -n -9 > "$dest"
echo "$dest"
