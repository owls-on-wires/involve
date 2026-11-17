#!/usr/bin/env bash
# Runs Involve's fuzz targets (rung V.3; fuzz/README.md), one at a time,
# each for SECONDS (default 600), with libFuzzer's crash rules: a timeout
# over 10 s and a resident set over 2 GB count as crashes, as a panic does.
#
#   tools/fuzz.sh [SECONDS] [TARGET...]      (no TARGET: every target)
#
# Needs cargo-fuzz and a nightly toolchain (FUZZ_TOOLCHAIN, default the
# one fuzz/README.md names); on this workspace's machine:
#   nix-shell -p rustup cargo-fuzz --run 'tools/fuzz.sh 60'
# Each target's log is out/fuzz/<target>.log; the script's status is 1 if
# any target failed (its crash input is under fuzz/artifacts/<target>/).
# New corpus entries land in fuzz/corpus/<target>/; minimise them with
# `cargo fuzz cmin` before committing (fuzz/README.md).
set -u
# No `set -e` (a failing target must not stop the others), so the cd is
# checked by hand: a failed cd would fuzz from the wrong folder (SC2164).
cd "$(dirname "$0")/.." || exit 1
secs=${1:-600}
shift || true
tc=${FUZZ_TOOLCHAIN:-nightly-2025-12-04}
if [ $# -gt 0 ]; then
  targets=("$@")
else
  mapfile -t targets < <(cargo "+$tc" fuzz list)
fi
mkdir -p out/fuzz
cargo "+$tc" fuzz build || exit 1
status=0
for t in "${targets[@]}"; do
  mkdir -p "fuzz/corpus/$t"
  log="out/fuzz/$t.log"
  echo "== $t ($secs s) -> $log"
  # the structure-aware targets read an `arbitrary` value: at libFuzzer's
  # growing length limit their first minutes are inputs too short to hold
  # an edit or a parameter
  extra=()
  case "$t" in
    scene_mutate | api) extra=(-len_control=0 -max_len=1024) ;;
    # header names and values that steer tiny_http's body framing
    http) extra=(-dict=fuzz/http.dict) ;;
  esac
  cargo "+$tc" fuzz run "$t" "fuzz/corpus/$t" -- \
    -max_total_time="$secs" -timeout=10 -rss_limit_mb=2048 \
    -print_final_stats=1 "${extra[@]}" > "$log" 2>&1
  code=$?
  # libFuzzer's own summary: the last status line and the final stats
  grep -E '^#[0-9]+ +(DONE|pulse)|^Done [0-9]+ runs|stat::number_of_executed_units|stat::peak_rss_mb|ERROR|SUMMARY|crash-|timeout-|oom-' "$log" | tail -6
  echo "== $t exit $code"
  [ "$code" -eq 0 ] || status=1
done
exit "$status"
