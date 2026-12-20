#!/usr/bin/env bash
# Runs Involve's fuzz targets (fuzz/README.md), one at a time,
# each for SECONDS (default 600), with libFuzzer's crash rules: a timeout
# over 10 s and a resident set over 2 GB count as crashes, as a panic does.
#
#   tools/fuzz.sh [SECONDS] [TARGET...]      (no TARGET: every target)
#   tools/fuzz.sh --cmin [TARGET...]         (minimise the committed corpus)
#
# Needs cargo-fuzz and a nightly toolchain (FUZZ_TOOLCHAIN, default the
# one fuzz/README.md names); on a Nix machine:
#   nix-shell -p rustup cargo-fuzz --run 'tools/fuzz.sh 60'
# Each target's log is out/fuzz/<target>.log; the script's status is 1 if
# any target failed (its crash input is under fuzz/artifacts/<target>/).
# New corpus entries land in fuzz/corpus/<target>/; minimise them with
# --cmin before committing (fuzz/README.md, "The corpus").
#
# --cmin (rung AN.3, 2.0.0): for each target, the corpus's file count and
# bytes and the lines of Involve's own sources (the workspace's and
# vendor/'s, not the registry's or std's) that `cargo fuzz coverage`
# covers over it (llvm-cov, from the nightly's llvm-tools component), then
# `cargo fuzz cmin`, then the same again.  libFuzzer's merge keeps the
# inputs that hold the fuzzing build's features, which are not always the
# coverage build's lines (a branch folded to a select has no edge of its
# own), so a line the minimised corpus no longer covers is topped up: the
# inputs the merge dropped are bisected for one that covers it, and that
# input goes back.  A target that still covers less, line for line, gets
# its corpus back as it was (copied to out/fuzz/cmin/<target>/ first) and
# the script's status is 1.  The registry and std are left out of the
# measure because their lines vary from run to run of an unchanged corpus
# (HashMap's random seed takes hashbrown's table down other paths: its
# raw.rs:2036 was covered in one of two runs of the container corpus).
# The table is printed and written to out/fuzz/cmin.md.  Neither the
# minimisation nor the coverage is fuzzing, so their per-input timeout is
# CMIN_TIMEOUT (default 600 s), not the fuzzing's 10 s crash rule: the api
# and http targets build the runs they serve inside their first input,
# which takes longer than 10 s under the coverage build.  The scene
# reader's corpus holds seeds the scene crate's tests name by their digest
# (looks.rs, refusals.rs, shapes.rs, strict.rs); after its minimisation
# those tests write back any it dropped (INVOLVE_WRITE_CORPUS=1), before
# the coverage after.
set -u
# No `set -e` (a failing target must not stop the others), so the cd is
# checked by hand: a failed cd would fuzz from the wrong folder (SC2164).
cd "$(dirname "$0")/.." || exit 1
tc=${FUZZ_TOOLCHAIN:-nightly-2025-12-04}
cmin_timeout=${CMIN_TIMEOUT:-600}

# The lines of Involve's own sources the coverage build of target $1
# covers over the inputs $3... (folders or files), one `file:line` a line,
# sorted, into the file $2.  Fails when the coverage cannot be made or read.
covered() {
  local t=$1 out=$2 sysroot llvm_cov bin
  shift 2
  sysroot=$(rustc "+$tc" --print sysroot) || return 1
  llvm_cov="$sysroot/lib/rustlib/x86_64-unknown-linux-gnu/bin/llvm-cov"
  if [ ! -x "$llvm_cov" ]; then
    echo "no llvm-cov in $tc: rustup component add llvm-tools-preview --toolchain $tc" >&2
    return 1
  fi
  rm -rf "fuzz/coverage/$t"
  cargo "+$tc" fuzz coverage "$t" "$@" -- -timeout="$cmin_timeout" -rss_limit_mb=2048 \
    >> "out/fuzz/$t.cmin.log" 2>&1 || return 1
  bin="target/x86_64-unknown-linux-gnu/coverage/x86_64-unknown-linux-gnu/release/$t"
  "$llvm_cov" export -format=lcov -ignore-filename-regex='/\.cargo/registry/|/rustc/|/\.rustup/' \
    -instr-profile="fuzz/coverage/$t/coverage.profdata" "$bin" 2>> "out/fuzz/$t.cmin.log" |
    awk -F'[:,]' '/^SF:/ {f = substr($0, 4)} /^DA:/ && $3 > 0 {print f ":" $2}' |
    LC_ALL=C sort -u > "$out"
}

# Whether the inputs $3... (files) cover the line $2 for target $1: the
# files copied into a folder of their own (`cargo fuzz coverage` takes a
# corpus folder, and refuses loose inputs as "no program-input files").
covers() {
  local t=$1 line=$2 dir=out/fuzz/cmin/$1.probe.d
  shift 2
  rm -rf "$dir"; mkdir -p "$dir"; cp "$@" "$dir/"
  covered "$t" "out/fuzz/cmin/$t.probe" "$dir" && grep -qxF "$line" "out/fuzz/cmin/$t.probe"
}

# One input of $3... (files) whose coverage holds the line $2 for target
# $1, found by halving; fails when none of them covers it.
covering_input() {
  local t=$1 line=$2
  shift 2
  local s=("$@")
  covers "$t" "$line" "${s[@]}" || return 1
  while [ "${#s[@]}" -gt 1 ]; do
    local half=$(( ${#s[@]} / 2 ))
    if covers "$t" "$line" "${s[@]:0:half}"; then
      s=("${s[@]:0:half}")
    else
      s=("${s[@]:half}")
    fi
  done
  echo "${s[0]}"
}

files_of() { find "$1" -type f | wc -l; }
bytes_of() { find "$1" -type f -printf '%s\n' | awk '{s += $1} END {print s + 0}'; }

if [ "${1:-}" = --cmin ]; then
  shift
  if [ $# -gt 0 ]; then
    targets=("$@")
  else
    mapfile -t targets < <(cargo "+$tc" fuzz list)
  fi
  mkdir -p out/fuzz/cmin
  table=out/fuzz/cmin.md
  {
    echo "| Target | Files before | Files after | Bytes before | Bytes after | Lines covered before | Lines covered after | Kept |"
    echo "|---|---:|---:|---:|---:|---:|---:|---|"
  } > "$table"
  status=0
  for t in "${targets[@]}"; do
    c="fuzz/corpus/$t"
    : > "out/fuzz/$t.cmin.log"
    echo "== $t: cmin -> out/fuzz/$t.cmin.log"
    fb=$(files_of "$c"); bb=$(bytes_of "$c")
    before="out/fuzz/cmin/$t.before" after="out/fuzz/cmin/$t.after"
    if ! covered "$t" "$before" "$c"; then
      echo "== $t: the coverage before could not be made"; status=1; continue
    fi
    lb=$(wc -l < "$before")
    rm -rf "out/fuzz/cmin/$t"
    cp -a "$c" "out/fuzz/cmin/$t"
    if ! cargo "+$tc" fuzz cmin "$t" "$c" -- -timeout="$cmin_timeout" -rss_limit_mb=2048 \
      >> "out/fuzz/$t.cmin.log" 2>&1; then
      echo "== $t: cmin failed; the corpus is put back"
      rm -rf "$c"; cp -a "out/fuzz/cmin/$t" "$c"; status=1; continue
    fi
    if [ "$t" = scene_json ] && ! INVOLVE_WRITE_CORPUS=1 cargo test -p involve-scene \
      --test looks --test refusals --test shapes --test strict corpus \
      >> "out/fuzz/$t.cmin.log" 2>&1; then
      echo "== $t: the pinned seeds could not be written back; the corpus is put back"
      rm -rf "$c"; cp -a "out/fuzz/cmin/$t" "$c"; status=1; continue
    fi
    topped=0 la=""
    while covered "$t" "$after" "$c"; do
      la=$(wc -l < "$after")
      lost=$(LC_ALL=C comm -23 "$before" "$after" | head -1)
      [ -n "$lost" ] || break
      mapfile -t dropped < <(LC_ALL=C comm -23 <(find "out/fuzz/cmin/$t" -type f -printf '%f\n' | LC_ALL=C sort) \
        <(find "$c" -type f -printf '%f\n' | LC_ALL=C sort) | sed "s|^|out/fuzz/cmin/$t/|")
      if [ "${#dropped[@]}" -eq 0 ] || ! input=$(covering_input "$t" "$lost" "${dropped[@]}"); then
        echo "== $t: no dropped input covers $lost"
        la=""; break
      fi
      echo "== $t: $lost, put back $(basename "$input")"
      cp "$input" "$c/"
      topped=$((topped + 1)); la=""
    done
    fa=$(files_of "$c"); ba=$(bytes_of "$c")
    kept="yes"
    [ "$topped" -eq 0 ] || kept="yes, $topped dropped input(s) put back for their lines"
    if [ -z "$la" ] || [ -n "$(LC_ALL=C comm -23 "$before" "$after")" ]; then
      kept="no: a line is lost, the corpus is put back"
      rm -rf "$c"; cp -a "out/fuzz/cmin/$t" "$c"; status=1
    fi
    row="| \`$t\` | $fb | $fa | $bb | $ba | $lb | ${la:-none} | $kept |"
    echo "$row" >> "$table"
    echo "$row"
  done
  echo "== the table: $table"
  exit "$status"
fi

secs=${1:-600}
shift || true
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
