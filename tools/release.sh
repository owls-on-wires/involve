#!/usr/bin/env bash
# The release binaries, built from a git ref (a tag) in a clean tree of
# their own.
#
#   tools/release.sh [REF] [OUT]          REF: a tag or commit (default HEAD)
#
# What it does, for each target this machine can build (TARGETS, default
# the two Linux ones):
#   1. `git archive REF` of this repository's folder: the committed sources
#      and nothing else (no target/, no node_modules/, no stray file) into a
#      fresh folder;
#   2. the web app built there (ui/: `npm ci && npm run build`, the lock file
#      decides every package), which the viewer crate compiles in;
#   3. `cargo build --release --locked -p involve --no-default-features`
#      for the target, statically linked (+crt-static against glibc's
#      static archives; nix/static-<arch>.nix gives the toolchain), with
#      INVOLVE_GIT_COMMIT = REF's commit, so `involve version` names it
#      (the archive has no .git);
#   4. the binary checked: `file` says static, glibc's ldd says
#      "statically linked", `involve version` runs (arm64 under qemu's
#      user-mode emulator) and names the commit, the target and
#      `gpu: none (static build, no probe)`; (tools/platform-check.sh then
#      runs a binary on the smoke subset against the tolerances);
#   5. packed, with the tag's README.md, CHANGELOG.md, LICENSE, NOTICE,
#      docs/ and examples/ (the tag's scenes packed by the x86-64 binary),
#      as the one archive of its platform, OUT/involve-linux-x86_64.tar.gz
#      or OUT/involve-linux-arm64.tar.gz, unpacking to involve-<version>/
#      (tools/pack_release.sh, the one place of the names and the folder's
#      layout, since rung AN.15b; until then the binaries, the docs and
#      the examples were separate assets); and OUT/SHA256SUMS written over
#      the archives, and nothing else is in OUT.
#
# Reproducible: the build's absolute paths are remapped
# (--remap-path-prefix: the source folder to /involve-src, CARGO_HOME to
# /cargo), the release profile has one codegen unit, nothing reads the clock,
# and the app's bundle and the binary's embedded copy of it are made in a
# fixed order; so two runs of this script on one REF, in two folders, give
# the same bytes (measured by running it twice and comparing). The compiler is
# rustup's pinned 1.93 (rust-toolchain.toml; nix/static-x86_64.nix says why
# nixpkgs' is not used since v1.2), the linker, gcc and the static glibc
# nixpkgs'; another toolchain can give other bytes, never other numbers
# than its libm's.
#
# What it cannot build here, and CI does (.github/workflows/ci.yml):
# macOS arm64 (Apple's linker and SDK) and Windows x86-64 (MSVC's linker
# and static CRT).  Both are type-checked here by `cargo check --target`
# with rustup's std for them.
set -euo pipefail
# The last line of every run, whatever ends it (a refused ref, a failed
# build, a check, or the end): "release.sh: exit N". The release is run
# twice and the two logs compared, and 1.26.0's second log had no line
# saying how its run ended; the trap is set before anything can fail, so
# both logs end with it, and with the status the run returned.
work=""
on_exit() {
    local code=$?
    [ -z "$work" ] || rm -rf "$work"
    echo "release.sh: exit $code"
    exit "$code"
}
trap on_exit EXIT
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"          # involve/
repo="$(git -c safe.directory='*' -C "$here" rev-parse --show-toplevel)"
ref="${1:-HEAD}"
commit="$(git -c safe.directory='*' -C "$repo" rev-parse --short=12 "$ref^{commit}")"
# this folder's place in its repository ("" at a repository's root,
# "involve/" when it sits inside a parent repository)
prefix="$(git -c safe.directory='*' -C "$here" rev-parse --show-prefix)"
out="${2:-$here/out/release/$commit}"
targets="${TARGETS:-x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu}"
# the examples are packed by the x86-64 binary (below): refused before any build
case " $targets " in
    *" x86_64-unknown-linux-gnu "*) ;;
    *) echo "release.sh: the examples are packed by the x86-64 binary: TARGETS must include x86_64-unknown-linux-gnu" >&2; exit 64 ;;
esac
work="$(mktemp -d "${TMPDIR:-/tmp}/involve-release.XXXXXX")"
src="$work/src"
mkdir -p "$src" "$out"
# absolute: the builds below run from the archive's folder (a relative OUT
# failed there at the copy)
out="$(cd "$out" && pwd)"
echo "release of $ref ($commit) in $src"
git -c safe.directory='*' -C "$repo" archive "$ref" "${prefix:-.}" | tar -x -C "$src"
root="$src/${prefix%/}"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -1)"

# the web app (node from the caller's PATH, else nixpkgs')
if command -v npm >/dev/null 2>&1; then
    (cd "$root/ui" && npm ci --no-audit --no-fund --loglevel=error && npm run build >/dev/null)
else
    nix-shell -p nodejs --run "cd '$root/ui' && npm ci --no-audit --no-fund --loglevel=error && npm run build >/dev/null"
fi

cargo_home="${CARGO_HOME:-$HOME/.cargo}"
for target in $targets; do
    case "$target" in
        x86_64-unknown-linux-gnu) shell=nix/static-x86_64.nix; run="" ;;
        aarch64-unknown-linux-gnu) shell=nix/static-aarch64.nix; run="qemu-aarch64" ;;
        *) echo "release.sh: $target is CI's to build (.github/workflows/ci.yml)" >&2; exit 64 ;;
    esac
    tv="${target//-/_}"
    # the target's rustflags, added to .cargo/config.toml's (cargo joins the arrays)
    # (TOML literal strings, in single quotes: they pass the two shells' quoting)
    flags="['-C','target-feature=+crt-static','-L','native=\$GLIBC_STATIC','--remap-path-prefix=$src=/involve-src','--remap-path-prefix=$cargo_home=/cargo']"
    nix-shell "$root/$shell" --run "
        set -euo pipefail
        cd '$root'
        INVOLVE_GIT_COMMIT=$commit cargo build --release --locked -p involve --no-default-features \
            --target $target --config \"target.$target.rustflags=$flags\"
        b=target/$target/release/involve
        test -x \$b
        file \$b
        file \$b | grep -Eq 'static-pie linked|statically linked'
        # glibc's ldd as a second witness, for a binary of this machine's
        # own architecture only: in the cross shell the ldd on the PATH is
        # the target glibc's, which cannot run here (on NixOS),
        # and for the cross binary \`file\`'s words above and qemu's run
        # below are the check (ldd exits 1 on a static binary: its words
        # are the check, not its status)
        host=\$(uname -m | sed s/x86_64/x86-64/)
        if file \$b | grep -q \$host; then
            { ldd \$b 2>&1 || true; } | grep -Eq 'statically linked|not a dynamic executable'
        fi
        $run \$b version | tee '$work/version.$tv'
        grep -q '^commit $commit\$' '$work/version.$tv'
        grep -q '^target $target\$' '$work/version.$tv'
        # a static build says it has no GPU probe, in these words
        grep -q '^gpu: none (static build, no probe)\$' '$work/version.$tv'
        mkdir -p '$work/bin/$target'
        cp \$b '$work/bin/$target/involve'
    "
done
# each target's archive (tools/pack_release.sh), with the examples packed
# from the tag's docs/examples/ and tests/cases/ (rung AN.2: nothing packed
# is committed) by the x86-64 binary just built, the one this machine runs,
# for both archives (TARGETS holds it, checked above); pack_examples.sh
# fails over its size cap
assets=()
for target in $targets; do
    INVOLVE_BIN="$work/bin/x86_64-unknown-linux-gnu/involve" \
        "$root/tools/pack_release.sh" "$work/bin/$target/involve" "$target" "$version" "$out"
    assets+=("$("$root/tools/pack_release.sh" --name "$target")")
done
# the checksums cover the archives alone
(cd "$out" && sha256sum "${assets[@]}" > SHA256SUMS && cat SHA256SUMS)
echo "release: $out"
