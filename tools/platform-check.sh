#!/usr/bin/env bash
# One platform's binary, checked where it runs (rung V.8; GOAL.md's ladder):
#
#   tools/platform-check.sh BINARY [RUNNER]
#
# RUNNER is put in front of the binary (`qemu-aarch64` runs the arm64 Linux
# binary on an x86-64 machine); CI runs each target's binary natively, on
# its own runner (.github/workflows/ci.yml, job `release`).  Three checks:
#
#   1. `involve version` names its target; a static Linux build says
#      `gpu: none (static build, no probe)`.
#   2. A clean machine: an empty folder holding the binary and one smoke
#      scene (T1/stop: a scene, its two meshes), the environment emptied
#      (Windows keeps SYSTEMROOT, without which no Windows program starts),
#      `involve run` there writes the four files; run again with --force
#      over them (the rename over an existing file, Windows' MoveFileEx
#      included), the same bytes again.  Linux CI also runs it in an empty
#      container image (the job's `static (Linux)` step); here R.8's chroot
#      is the stricter form (GOAL.md's record, V.8).
#   3. The tolerance comparison: crates/involve/tests/platform.rs on the
#      smoke subset (seven runs: T1's hang, capstan, drum, stop and faults,
#      r4's stroke and its broken route) with this binary - within
#      RUST-GOAL.md's tolerances everywhere, to the bit on x86-64 Linux.
#      Cargo builds the test for the machine it runs on; set
#      PLATFORM_CHECK_FULL=1 to add the full tier's 38 reference runs
#      (needs reference/).
#
# Exit 0 when all three pass.  Needs cargo (rust-toolchain.toml's) and, for
# a release test build, ui/dist (tools/build-app.sh, or CI's artefact).
set -euo pipefail
# (macOS has bash 3.2, where an empty array under `set -u` is an error:
# hence ${a[@]+"${a[@]}"})
if [ $# -lt 1 ] || [ $# -gt 2 ]; then
    echo "usage: tools/platform-check.sh BINARY [RUNNER]" >&2
    exit 64
fi
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # the repository's root
bin="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
runner=()
if [ -n "${2:-}" ]; then
    # an absolute path: the clean run has no PATH
    runner=("$(command -v "$2")")
fi
work="$(mktemp -d "${TMPDIR:-/tmp}/involve-platform.XXXXXX")"
trap 'rm -rf "$work"' EXIT

echo "== 1. involve version"
${runner[@]+"${runner[@]}"} "$bin" version | tee "$work/version.txt"
target="$(sed -n 's/^target //p' "$work/version.txt" | tr -d '\r')"
[ -n "$target" ] || { echo "no target line" >&2; exit 1; }
case "$target" in
    *-linux-*)
        # the Linux release binaries are static, without the probe
        if ! grep -q '^gpu: none (static build, no probe)' "$work/version.txt"; then
            echo "a Linux release binary must be the static build (gpu: none (static build, no probe))" >&2
            exit 1
        fi
        ;;
esac

echo "== 2. a clean machine: the binary alone with a smoke scene in an empty folder, an empty environment"
clean="$work/clean"
mkdir "$clean"
exe=involve
case "$target" in *-windows-*) exe=involve.exe ;; esac
cp "$bin" "$clean/$exe"
cp "$here/tests/smoke/T1/stop/scene.json" "$here/tests/smoke/T1/stop/A.stl" "$here/tests/smoke/T1/stop/B.stl" "$clean/"
envv=()
case "$target" in *-windows-*) envv=("SYSTEMROOT=${SYSTEMROOT:-C:\\Windows}") ;; esac
(cd "$clean" && env -i ${envv[@]+"${envv[@]}"} ${runner[@]+"${runner[@]}"} "./$exe" run scene.json --out run)
for f in events.csv summary.md tendon.npz trajectory.npz; do
    [ -s "$clean/run/$f" ] || { echo "the clean run wrote no $f" >&2; exit 1; }
done
cmp "$clean/run/events.csv" "$here/tests/smoke/T1/stop/events.csv"
mkdir "$clean/first"
cp "$clean/run/"* "$clean/first/"
(cd "$clean" && env -i ${envv[@]+"${envv[@]}"} ${runner[@]+"${runner[@]}"} "./$exe" run scene.json --out run --force)
for f in events.csv tendon.npz trajectory.npz; do
    cmp "$clean/run/$f" "$clean/first/$f"
done
ls -l "$clean" "$clean/run"
echo "clean run: four files; again with --force over them: the same bytes"

echo "== 3. the smoke subset within the tolerances ($target)"
cd "$here"
filter=the_smoke_runs_within_the_tolerances
features=""
if [ -n "${PLATFORM_CHECK_FULL:-}" ]; then
    # the 38 golden runs against this build's outputs (rung C.3: no
    # reference set needed, the scenes are committed under tests/golden/)
    filter=within_the_tolerances
fi
INVOLVE_PLATFORM_BIN="$bin" INVOLVE_PLATFORM_RUNNER="${runner[*]+${runner[*]}}" \
    cargo test --release --locked -p involve --features "$features" --test platform -- --nocapture "$filter"
echo "platform check: $target passed"
