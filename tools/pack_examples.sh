#!/usr/bin/env bash
# The examples as one release asset (rung V.9): examples/ (the five
# .iscene files and their README) as OUT/involve-<version>-examples.tar.gz,
# which unpacks to a folder `examples/`, as the README's quick start uses it.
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
mkdir -p "$out"
dest="$(cd "$out" && pwd)/involve-$version-examples.tar.gz"
tar --sort=name --mtime='1980-01-01 00:00:00Z' --owner=0 --group=0 --numeric-owner \
    --mode='u=rwX,go=rX' --format=gnu -C "$here" -cf - examples | gzip -n -9 > "$dest"
echo "$dest"
