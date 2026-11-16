#!/usr/bin/env bash
# The viewer's load test (GOAL.md, rung V.5): twenty clients at once, on a
# cold cache, against `involve serve` on the reference set's 5.2 motor
# cycle (tests/golden/L5/cycle and its meshes, copied to a scratch root
# and run there by the binary: rung C.3 left the reference set its scenes):
# each asks /api/run, every /api/frames chunk and every body's mesh at the
# app's three levels of detail (crates/viewer/examples/load.rs).  It
# prints the client's report, the server's peak resident memory (VmHWM)
# and its /api/status at the end.
#
#     tools/load.sh [BINARY] [CLIENTS]      (default target/release/involve, 20)
#
# Needs cargo.
set -euo pipefail
cd "$(dirname "$0")/.."
bin=${1:-target/release/involve}
clients=${2:-20}
work=${LOAD_DIR:-out/load}
[ -x "$bin" ] || { echo "load.sh: no binary $bin (cargo build --release)"; exit 2; }
[ -d tests/golden/L5/cycle ] || { echo "load.sh: no tests/golden/L5/cycle"; exit 2; }
rm -rf "$work"
mkdir -p "$work/root" "$work/cache"
cp -r tests/golden/L5/cycle tests/golden/L5/meshes "$work/root/"
"$bin" run "$work/root/cycle/scene.json" --out "$work/root/cycle" --force -q >/dev/null
cargo build --release -q -p involve-viewer --example load
"$bin" serve --port 0 --root "$work/root" --cache "$work/cache" \
    >"$work/serve.out" 2>"$work/serve.err" &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
for _ in $(seq 100); do
    grep -q "Involve UI" "$work/serve.out" 2>/dev/null && break
    sleep 0.1
done
port=$(sed -n 's|.*127\.0\.0\.1:\([0-9]*\)/.*|\1|p' "$work/serve.out" | head -1)
echo "load.sh: $bin on port $port, pid $pid, $clients clients, root $work/root"
start=$(date +%s.%N)
status=0
target/release/examples/load "$port" "0%2Fcycle%2Ftrajectory.npz" "$clients" || status=$?
end=$(date +%s.%N)
echo "load.sh: $(awk "BEGIN { printf \"%.1f\", $end - $start }") s; server peak $(grep VmHWM /proc/$pid/status | tr -s ' ')"
curl -s "http://127.0.0.1:$port/api/status"; echo
kill -TERM "$pid"
wait "$pid" || true
cat "$work/serve.err"
exit $status
