#!/usr/bin/env bash
# The release of one platform as one archive (since 2.0.0, decided on
# 2026-12-20): a maker downloads one file, unpacks it
# and has the binary, the manual and the examples side by side.  Until
# 2.0.0 a release was four downloads (the binary named for its target, the
# docs tarball, the examples tarball, SHA256SUMS); this script is now the
# one place the assets' names and the folder's layout live, and
# tools/release.sh (the Linux targets) and CI's `publish` and `attach` jobs
# (.github/workflows/ci.yml) call it.
#
#   tools/pack_release.sh BIN TARGET VERSION OUT
#       writes OUT/<asset> for TARGET from the binary BIN and this tree's
#       sources, and prints its path, its size and its SHA-256
#   tools/pack_release.sh --names
#       prints the four assets' names, one a line, and nothing else
#   tools/pack_release.sh --name TARGET
#       prints TARGET's asset name
#
#     BIN      the binary that ships, built for TARGET
#     TARGET   x86_64-unknown-linux-gnu, aarch64-unknown-linux-gnu,
#              aarch64-apple-darwin or x86_64-pc-windows-msvc
#     VERSION  the release's; the folder inside is involve-VERSION/
#     env INVOLVE_BIN  the binary that packs the examples (it must run
#              here; default BIN): tools/pack_examples.sh's
#
# The asset is named for the platform and not the version, so a link to
# releases/latest/download/<asset> never goes stale; the folder inside
# carries the version, so two releases unpacked side by side do not
# collide.  It unpacks to:
#
#   involve-VERSION/
#     involve          the binary (involve.exe on Windows)
#     README.md CHANGELOG.md LICENSE NOTICE    this tree's own
#     docs/            the folder docs/, file for file (its first page
#                      docs/README.md; until 2.0.0 tools/pack_docs.sh's
#                      tarball)
#     examples/        what tools/pack_examples.sh writes
#
# and nothing else: crates/involve/tests/docs.rs's
# `the_release_archive_is_one_folder` runs this script and holds the
# listing to that rule (a file added to the folder's root fails it).
#
# Reproducible, as reproducible-builds.org's archive notes ask: the tar's
# members sorted by name, dated 1980-01-01, owned by 0:0 with fixed modes
# (u=rwX,go=rX: the binary 0755, every other file 0644), gzip without a
# name or a time (-n); the zip written by Python's zipfile with one ZipInfo
# per member, sorted as the tar's, dated 1980-01-01 00:00:00 (DOS time, so no time zone
# enters), made on Unix with the same modes, deflated at level 9, with no
# extra field and no comment.  So one binary and one tree give the same
# bytes, on any machine with GNU tar, gzip and Python 3.  The compressed
# bytes are the compressor's (gzip's, and the zlib Python links for the
# zip): another version of either can deflate the same members to other
# bytes, so the archives are compared on one machine (tools/release.sh run
# twice) and across machines by their members, unpacked: two machines'
# zlib were seen to deflate the same members to different bytes.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TARGETS_ALL="x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu aarch64-apple-darwin x86_64-pc-windows-msvc"
usage="usage: tools/pack_release.sh BIN TARGET VERSION OUT | --names | --name TARGET"

# asset TARGET: the asset's name, or a refusal by name (exit 64)
asset() {
    case "$1" in
        x86_64-unknown-linux-gnu) echo involve-linux-x86_64.tar.gz ;;
        aarch64-unknown-linux-gnu) echo involve-linux-arm64.tar.gz ;;
        aarch64-apple-darwin) echo involve-macos-arm64.tar.gz ;;
        x86_64-pc-windows-msvc) echo involve-windows-x86_64.zip ;;
        *)
            echo "tools/pack_release.sh: no asset for the target '$1' (one of: $TARGETS_ALL)" >&2
            return 64
            ;;
    esac
}

case "${1:-}" in
    --names)
        [ "$#" -eq 1 ] || { echo "$usage" >&2; exit 64; }
        for t in $TARGETS_ALL; do asset "$t"; done
        exit 0
        ;;
    --name)
        [ "$#" -eq 2 ] || { echo "$usage" >&2; exit 64; }
        asset "$2"
        exit 0
        ;;
esac
[ "$#" -eq 4 ] || { echo "$usage" >&2; exit 64; }
bin="$1" target="$2" version="$3" out="$4"
name="$(asset "$target")"
case "$version" in
    '' | */* | .*)
        echo "tools/pack_release.sh: the version '$version' cannot name a folder" >&2
        exit 64
        ;;
esac
if [ ! -f "$bin" ]; then
    echo "tools/pack_release.sh: no binary at $bin" >&2
    exit 66
fi
exe=involve
case "$target" in *-windows-*) exe=involve.exe ;; esac

stage="$(mktemp -d "${TMPDIR:-/tmp}/involve-pack-release.XXXXXX")"
trap 'rm -rf "$stage"' EXIT
folder="involve-$version"
root="$stage/$folder"
mkdir -p "$root"
cp "$bin" "$root/$exe"
chmod 0755 "$root/$exe"
for f in README.md CHANGELOG.md LICENSE NOTICE; do
    cp "$here/$f" "$root/$f"
done
cp -R "$here/docs" "$root/docs"
# the examples, by a binary that runs here (the shipped one when it does);
# pack_examples.sh's words go to stderr, the build log's, not this script's line
INVOLVE_BIN="${INVOLVE_BIN:-$bin}" "$here/tools/pack_examples.sh" "$root" >&2
# fixed modes on disk too, so the zip (which takes them from the files) and
# the tar (which masks them) agree
find "$root" -type d -exec chmod 0755 {} +
find "$root" -type f ! -path "$root/$exe" -exec chmod 0644 {} +

mkdir -p "$out"
dest="$(cd "$out" && pwd)/$name"
case "$name" in
    *.tar.gz)
        tar --sort=name --mtime='1980-01-01 00:00:00Z' --owner=0 --group=0 --numeric-owner \
            --mode='u=rwX,go=rX' --format=gnu -C "$stage" -cf - "$folder" | gzip -n -9 > "$stage/asset"
        ;;
    *.zip)
        python3 -I - "$stage" "$folder" "$stage/asset" <<'PY'
import os, sys, zipfile
base, folder, dest = sys.argv[1], sys.argv[2], sys.argv[3]
names = []
for d, subdirs, files in os.walk(os.path.join(base, folder)):
    subdirs.sort()
    for f in files:
        names.append(os.path.relpath(os.path.join(d, f), base).replace(os.sep, "/"))
# name by name down the folders, as tar's --sort=name orders them (a
# folder's files before a sibling whose name extends the folder's)
names.sort(key=lambda n: n.split("/"))
with zipfile.ZipFile(dest, "w") as z:
    for n in names:
        info = zipfile.ZipInfo(n, date_time=(1980, 1, 1, 0, 0, 0))
        info.create_system = 3
        mode = os.stat(os.path.join(base, n)).st_mode & 0o777
        info.external_attr = (0o100000 | mode) << 16
        info.compress_type = zipfile.ZIP_DEFLATED
        with open(os.path.join(base, n), "rb") as fh:
            z.writestr(info, fh.read(), compress_type=zipfile.ZIP_DEFLATED, compresslevel=9)
PY
        ;;
esac
mv "$stage/asset" "$dest"
size="$(wc -c < "$dest")"
sum="$(sha256sum "$dest" | cut -d' ' -f1)"
echo "$dest $size bytes, $folder/ for $target, sha256 $sum"
