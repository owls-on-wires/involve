#!/usr/bin/env bash
# The documentation as one release asset (rung D.1 of GOAL.md v1.3): the
# folder docs/ (its pages, and its runnable examples under docs/examples/,
# rung D.4: each step's scene, meshes and claims) as
# OUT/involve-<version>-docs.tar.gz, which
# unpacks to a folder `docs/` whose first page is docs/README.md.
#
#   tools/pack_docs.sh OUT [VERSION]     VERSION: default Cargo.toml's
#
# The folder holds pages and examples and nothing else: a fast-tier test
# (crates/involve/tests/docs.rs) runs this script and holds the tarball's
# listing to the folder's files, and the folder's files to that rule.
# Reproducible as tools/pack_examples.sh is: the members sorted by name,
# dated 1980-01-01, owned by 0:0 with fixed modes, and gzip without a name
# or a time (-n), so the same folder gives the same bytes (tools/release.sh
# runs it in the clean tree of the tag).  GNU tar and gzip.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${1:?usage: tools/pack_docs.sh OUT [VERSION]}"
version="${2:-$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/Cargo.toml" | head -1)}"
mkdir -p "$out"
dest="$(cd "$out" && pwd)/involve-$version-docs.tar.gz"
tar --sort=name --mtime='1980-01-01 00:00:00Z' --owner=0 --group=0 --numeric-owner \
    --mode='u=rwX,go=rX' --format=gnu -C "$here" -cf - docs | gzip -n -9 > "$dest"
echo "$dest"
