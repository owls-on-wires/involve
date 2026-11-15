#!/usr/bin/env python3
"""Freeze the V reference set's viewer responses again, from this binary
(GOAL.md v1.5 item 4, rung P.2).

    python3 tools/freeze_v_responses.py (--run NAME | --all) [--dry-run]
                                        [--bin B] [--reference DIR]
                                        [--jobs N] [-v]

`reference/V/api/` holds 150 responses of the viewer's server on the runs
under `reference/V/runs`, each body in a file and each request in a row of
`index.json` (request, status, content type, the `x-involve-*` headers,
file).  They were made by the Python implementation's
`tools/freeze_reference.py` (`freeze_v`) against its `ui/serve.py`.  That
implementation is outmoded and Involve no longer refers to it, so when a V
run changes (P.2 moves the fault run's fold cord end aside, as S.2 did to
T1's) its responses are asked again here, of `involve serve`, and written
back in the index's own format.

The requests are asked exactly as `crates/viewer/tests/v_reference.rs`
(`every_v_response`) asks them: the runs served from the canonical path of
`<reference>/V/runs`, no `--cache` (the test's `App::new(roots, None)`, an
empty in-memory cache), each row's request string sent byte for byte, its
path and query split at the first `?`.  A body is compared as the test
compares it, so a run left alone gives zero changes:

- `/api/runs` names the root it serves.  The test reads the index's
  frozen `root` as the root served now; this tool writes the served root
  back as the frozen one, so the frozen path stays in the file.
- The test compares only the `x-involve-*` headers a row stores.  A row
  keeps its keys; their values are taken from the reply, and a stored key
  the reply lacks is refused.  A reply's extra `x-involve-*` headers are
  listed with `-v` and not stored (the protocol only grows: a new header is
  a new row's matter, not a rewrite).
- A decimated mesh (an `.ivm` whose budget is under the mesh's faces) is
  Python's VTK decimation in the reference and this crate's own here; the
  test accepts any within the budget whose Hausdorff distance is no worse.
  Such a body is kept as frozen when the test's face checks pass and its
  full mesh (`faces=0`) is unchanged; if the full mesh changed, the tool
  refuses, since the frozen decimation would no longer be of that mesh.

How a row belongs to a run: its request's `run` parameter is a run id
`<root index>/<name>/trajectory.npz`, and `<name>` is the run; its file is
named `<name>.<what>` (`faults.mesh.A.0.ivm`).  The two must agree or the
tool refuses.  The one row with no `run` parameter, `/api/runs`
(`runs.json`), lists every run and belongs to none: `--all` rewrites it
freely, and `--run NAME` rewrites it only when NAME's own entry is all that
changed (a run's frame and event counts are in it).  `--run NAME` touches no
other run's row.

Before writing anything the tool also checks that the run's rows are still
the requests `freeze_v` would make of the new reply to `/api/run` (one
`/api/frames` per chunk, five `/api/mesh` levels per body with a mesh, then
`/api/events` and `/api/summary`), so a run that grew a chunk or a body is
refused by name rather than frozen short.

Refusals print `freeze_v_responses: <what>` to stderr and exit 1 (2 for a
usage error): a missing binary, a server that does not start, a status other
than 200 or a content type other than the row's, a reply the test would
reject, an index whose bytes are not its own round trip.  `--dry-run` lists
what would change, by file, and writes nothing.  The manifest
(`tests/reference_manifest.json`) is not touched: each changed file is
listed for it.

`INVOLVE_FREEZE_TELEMETRY=FILE` writes one JSON event per line (`t`, `name`,
`kind`, `value`): each request's time and bytes, the server's start.
"""
import argparse
import concurrent.futures
import http.client
import json
import os
import re
import struct
import subprocess
import sys
import tempfile
import threading
import time
import urllib.parse

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(HERE)
# the default level of detail (crates/viewer/src/meshes.rs, DISPLAY_FACES): the
# budget of a mesh request without `faces`, as the test takes it
DISPLAY_FACES = 50_000
# freeze_v's levels below the default, as fractions of a body's display_faces
# (involve-py tools/freeze_reference.py, DETAIL_FRACTIONS)
DETAIL_FRACTIONS = (1.0, 0.4, 0.1)
IVM_MAGIC = b"IVM1"
SERVER_START_S = 30.0
REQUEST_TIMEOUT_S = 600.0
# a 503 (the decimation queue full) is asked again after its Retry-After, at most this often
RETRIES_503 = 20


class Refusal(Exception):
    """A refusal by name: the message is printed and the tool exits 1."""


# -- telemetry ----------------------------------------------------------------------------------------
_TEL = os.environ.get("INVOLVE_FREEZE_TELEMETRY")
_TEL_LOCK = threading.Lock()
_T0 = time.monotonic()


def tel(name, kind, value):
    if not _TEL:
        return
    line = json.dumps({"t": round(time.monotonic() - _T0, 6), "name": name, "kind": kind, "value": value})
    with _TEL_LOCK, open(_TEL, "a") as f:
        f.write(line + "\n")


# -- the index ----------------------------------------------------------------------------------------
def dump_index(idx):
    """The index's bytes as freeze_v's write_json made them."""
    return (json.dumps(idx, indent=1, sort_keys=True, allow_nan=False) + "\n").encode()


def run_of(row):
    """The run a row belongs to, or None for /api/runs; refused if its
    request and its file disagree."""
    path, _, query = row["request"].partition("?")
    runs = urllib.parse.parse_qs(query, keep_blank_values=True).get("run")
    if not runs:
        if path == "/api/runs" and row["file"] == "runs.json":
            return None
        raise Refusal(f"row {row['request']!r} ({row['file']}): no run parameter, and not /api/runs")
    parts = runs[0].split("/")
    if len(runs) != 1 or len(parts) != 3 or parts[2] != "trajectory.npz":
        raise Refusal(f"row {row['request']!r}: run id {runs!r} is not <root>/<name>/trajectory.npz")
    name = parts[1]
    if not row["file"].startswith(name + "."):
        raise Refusal(f"row {row['request']!r}: file {row['file']} is not named after its run {name}")
    return name


def freeze_v_requests(name, rid, run_reply):
    """(request, file) of every row freeze_v made for one run, from its
    /api/run reply (involve-py tools/freeze_reference.py, freeze_v)."""
    def url(path, params):
        return path + ("?" + urllib.parse.urlencode(params) if params else "")
    s = json.loads(run_reply)
    out = [(url("/api/run", {"run": rid}), f"{name}.run.json")]
    nfr, chunk = s["time"]["frames"], s["frames"]["chunk_frames"]
    for k, start in enumerate(range(0, nfr, chunk)):
        out.append((url("/api/frames", {"run": rid, "start": start}), f"{name}.frames.{k:04d}.ivf"))
    for b in s["bodies"]:
        if not (b["mesh"] and "url" in b["mesh"]):
            continue
        d = b["mesh"]["display_faces"]
        out.append((url("/api/mesh", {"run": rid, "body": b["name"]}), f"{name}.mesh.{b['name']}.default.ivm"))
        out.append((url("/api/mesh", {"run": rid, "body": b["name"], "faces": 0}),
                    f"{name}.mesh.{b['name']}.0.ivm"))
        for fr in DETAIL_FRACTIONS:
            fc = int(round(d * fr))
            out.append((url("/api/mesh", {"run": rid, "body": b["name"], "faces": fc}),
                        f"{name}.mesh.{b['name']}.{fc}.ivm"))
    out.append((url("/api/events", {"run": rid}), f"{name}.events.json"))
    if s["summary_md"]:
        out.append((url("/api/summary", {"run": rid}), f"{name}.summary.txt"))
    return out


def ivm_faces(buf):
    """An IVM1 buffer's face count, or None (meshes::decode's size check)."""
    if len(buf) < 12 or buf[:4] != IVM_MAGIC:
        return None
    nv, nf = struct.unpack_from("<II", buf, 4)
    return nf if len(buf) == 12 + 12 * nv + 12 * nf else None


# -- the server ---------------------------------------------------------------------------------------
class Server:
    """`involve serve --root <runs> --port 0`, its address read from the
    line it prints; no --cache, as the test's App::new(roots, None)."""

    def __init__(self, binary, root, log):
        self.log = log
        t = time.monotonic()
        self.proc = subprocess.Popen([binary, "serve", "--root", root, "--port", "0"],
                                     stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        found = []

        def read():
            for line in self.proc.stdout:
                log.write(line)
                log.flush()
                m = re.search(r"http://127\.0\.0\.1:(\d+)/", line)
                if m and not found:
                    found.append(int(m.group(1)))
        threading.Thread(target=read, daemon=True).start()
        while not found:
            if self.proc.poll() is not None:
                raise Refusal(f"the server did not start: {binary} serve exited {self.proc.returncode} "
                              f"(log {log.name})")
            if time.monotonic() - t > SERVER_START_S:
                self.stop()
                raise Refusal(f"the server did not print its address within {SERVER_START_S:.0f} s (log {log.name})")
            time.sleep(0.05)
        self.port = found[0]
        tel("server.start", "seconds", time.monotonic() - t)

    def get(self, request):
        """(status, content type, {x-involve-* header: value}, body) of one
        request sent as written (http.client does not re-quote it)."""
        for _ in range(RETRIES_503 + 1):
            c = http.client.HTTPConnection("127.0.0.1", self.port, timeout=REQUEST_TIMEOUT_S)
            try:
                c.request("GET", request)
                r = c.getresponse()
                body = r.read()
                hs = r.getheaders()
            finally:
                c.close()
            if r.status == 503:
                time.sleep(float(r.getheader("retry-after") or 1))
                continue
            xh = {k.lower(): v for k, v in sorted(hs) if k.lower().startswith("x-involve")}
            return r.status, r.getheader("content-type"), xh, body
        raise Refusal(f"GET {request}: still 503 after {RETRIES_503} retries")

    def stop(self):
        self.proc.terminate()
        try:
            self.proc.wait(timeout=15)
        except subprocess.TimeoutExpired:
            self.proc.kill()


# -- the freeze ---------------------------------------------------------------------------------------
def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sel = ap.add_mutually_exclusive_group(required=True)
    sel.add_argument("--run", metavar="NAME", help="only this run's rows (and /api/runs if only its entry moved)")
    sel.add_argument("--all", action="store_true", help="every row")
    ap.add_argument("--dry-run", action="store_true", help="list what would change, write nothing")
    ap.add_argument("--bin", default=os.path.join(REPO, "target", "release", "involve"))
    ap.add_argument("--reference", default=os.environ.get("INVOLVE_REFERENCE", os.path.join(REPO, "reference")),
                    help="the reference set (default INVOLVE_REFERENCE, else reference/)")
    ap.add_argument("--jobs", type=int, default=4, help="requests in flight (default 4)")
    ap.add_argument("-v", "--verbose", action="store_true", help="each request's time, size and verdict")
    a = ap.parse_args()
    try:
        return freeze(a)
    except Refusal as e:
        print(f"freeze_v_responses: {e}", file=sys.stderr)
        return 1


def freeze(a):
    api = os.path.join(a.reference, "V", "api")
    index_path = os.path.join(api, "index.json")
    runs_dir = os.path.join(a.reference, "V", "runs")
    if not os.path.isfile(index_path) or not os.path.isdir(runs_dir):
        raise Refusal(f"no V reference set at {a.reference} (index.json and runs/ needed)")
    if not (os.path.isfile(a.bin) and os.access(a.bin, os.X_OK)):
        raise Refusal(f"no binary at {a.bin}: cargo build --release")
    raw = open(index_path, "rb").read()
    idx = json.loads(raw)
    if dump_index(idx) != raw:
        raise Refusal(f"{index_path}: not in freeze_v's format (indent 1, sorted keys); a rewrite would "
                      "move bytes no response moved")
    rows = idx["responses"]
    owner = [run_of(r) for r in rows]
    names = sorted({o for o in owner if o is not None})
    counts = {n: owner.count(n) for n in names}
    print(f"{len(rows)} rows: " + ", ".join(f"{n} {c}" for n, c in counts.items())
          + f", /api/runs {owner.count(None)}")
    if a.run is not None and a.run not in counts:
        raise Refusal(f"no run {a.run!r} in the index (runs: {', '.join(names)})")
    picked = [i for i, o in enumerate(owner) if a.all or o == a.run or o is None]
    frozen_root = idx["root"]
    root = os.path.realpath(runs_dir)

    log = open(os.path.join(tempfile.gettempdir(), f"freeze_v_responses.{os.getpid()}.log"), "w")
    srv = Server(a.bin, root, log)
    try:
        replies = {}

        def ask(i):
            t = time.monotonic()
            got = srv.get(rows[i]["request"])
            dt = time.monotonic() - t
            tel("request", "seconds", {"request": rows[i]["request"], "s": dt, "bytes": len(got[3])})
            if a.verbose:
                print(f"  {dt:7.3f} s {len(got[3]):>10} B  {rows[i]['request']}", flush=True)
            return i, got
        t = time.monotonic()
        with concurrent.futures.ThreadPoolExecutor(max(1, a.jobs)) as ex:
            for i, got in ex.map(ask, picked):
                replies[i] = got
        tel("requests", "seconds", time.monotonic() - t)
    finally:
        srv.stop()
        log.close()
    os.remove(log.name)  # kept only when the server failed, for its message

    new_rows = [dict(r, headers=dict(r["headers"])) for r in rows]
    bodies = {}  # file -> new bytes
    notes = []
    kept_decimations = []
    for i in picked:
        r = rows[i]
        st, ct, xh, body = replies[i]
        req, file = r["request"], r["file"]
        if st != 200:
            raise Refusal(f"GET {req}: status {st} (the frozen set holds 200s only): {body[:200]!r}")
        if ct != r["content_type"]:
            raise Refusal(f"GET {req}: content type {ct!r}, the row's {r['content_type']!r} (the protocol only grows)")
        missing = [k for k in r["headers"] if k not in xh]
        if missing:
            raise Refusal(f"GET {req}: no {', '.join(missing)} in the reply")
        extra = sorted(set(xh) - set(r["headers"]))
        if extra and a.verbose:
            notes.append(f"{file}: reply also has {', '.join(extra)} (not stored)")
        if req == "/api/runs":
            served = json.dumps(root).encode()
            body = body.replace(served, json.dumps(frozen_root).encode())
        want = open(os.path.join(api, file), "rb").read()
        if file.endswith(".ivm") and body != want:
            q = urllib.parse.parse_qs(req.partition("?")[2])
            budget = int(q["faces"][0]) if "faces" in q else DISPLAY_FACES
            gf, wf = ivm_faces(body), ivm_faces(want)
            # a decimation is a budget under the mesh's own faces (the frozen faces=0 body's)
            full = ivm_faces(open(os.path.join(api, file.rsplit(".", 2)[0] + ".0.ivm"), "rb").read())
            if gf is not None and wf is not None and full is not None and 0 < budget < full:
                # a decimation: the test's face checks, then kept as frozen
                if gf > budget or xh.get("x-involve-faces") != str(gf) or wf <= budget // 2:
                    raise Refusal(f"GET {req}: {gf} faces for a budget of {budget} (the test would fail it)")
                kept_decimations.append((i, file))
                continue
        for k in r["headers"]:
            new_rows[i]["headers"][k] = xh[k]
        if body != want:
            bodies[file] = body
    # a kept decimation stands only while the mesh it decimates is unchanged
    for i, file in kept_decimations:
        full = file.rsplit(".", 2)[0] + ".0.ivm"
        if full in bodies:
            raise Refusal(f"{full} changed, so the frozen decimation {file} is of another mesh; "
                          "a decimation cannot be frozen to the byte here (the test's Hausdorff rule)")
    # each picked run's rows are still the requests freeze_v would make
    for n in names if a.all else [a.run]:
        mine = [(rows[i]["request"], rows[i]["file"]) for i in range(len(rows)) if owner[i] == n]
        run_row = next(i for i in range(len(rows)) if owner[i] == n and rows[i]["file"] == f"{n}.run.json")
        rid = urllib.parse.parse_qs(rows[run_row]["request"].partition("?")[2])["run"][0]
        expect = freeze_v_requests(n, rid, replies[run_row][3])
        if expect != mine:
            gone = [f for q, f in mine if (q, f) not in expect]
            new = [f for q, f in expect if (q, f) not in mine]
            raise Refusal(f"run {n}: its rows are no longer freeze_v's requests (rows not asked now: {gone}; "
                          f"requests with no row: {new}); adding or removing rows is not this tool's")
    # /api/runs under --run: only that run's entry may have moved
    if a.run is not None and "runs.json" in bodies:
        old = json.loads(open(os.path.join(api, "runs.json"), "rb").read())
        new = json.loads(bodies["runs.json"])
        others = lambda d: ({k: v for k, v in d.items() if k != "runs"},  # noqa: E731
                            [e for e in d["runs"] if e.get("name") != a.run])
        if others(old) != others(new) or len(old["runs"]) != len(new["runs"]):
            raise Refusal("runs.json: entries other than " + a.run + "'s changed; that needs --all")
        for eo, en in zip(old["runs"], new["runs"]):
            if eo.get("name") == a.run:
                for k in sorted(set(eo) | set(en)):
                    if eo.get(k) != en.get(k):
                        notes.append(f"runs.json: {a.run}'s {k} {eo.get(k)!r} -> {en.get(k)!r}")

    row_changes = []
    for i in picked:
        for k in ("status", "content_type", "headers"):
            if new_rows[i][k] != rows[i][k]:
                row_changes.append(f"index.json row {rows[i]['file']}: {k} {rows[i][k]!r} -> {new_rows[i][k]!r}")
    new_idx = dict(idx, responses=new_rows)
    new_raw = dump_index(new_idx)
    for n in notes:
        print("  note: " + n)
    print(f"{len(picked)} rows asked; {len(kept_decimations)} decimations kept as frozen (the test's Hausdorff "
          f"rule); {len(bodies)} bodies and {len(row_changes)} row fields would change"
          if a.dry_run else
          f"{len(picked)} rows asked; {len(kept_decimations)} decimations kept as frozen; "
          f"{len(bodies)} bodies and {len(row_changes)} row fields changed")
    for f in sorted(bodies):
        old = os.path.getsize(os.path.join(api, f))
        print(f"  {f}: body {old} -> {len(bodies[f])} bytes")
    for c in row_changes:
        print("  " + c)
    if a.dry_run:
        return 0
    for f, b in bodies.items():
        write(os.path.join(api, f), b)
    if new_raw != raw:
        write(index_path, new_raw)
    changed = sorted(bodies) + (["index.json"] if new_raw != raw else [])
    if changed:
        print("tests/reference_manifest.json needs these files' size and sha256 (and a summary's content): "
              + ", ".join("V/api/" + f for f in changed))
    return 0


def write(path, data):
    """Write through a temporary file and a rename, so a failed run leaves the old file."""
    tmp = path + ".tmp"
    with open(tmp, "wb") as f:
        f.write(data)
    os.replace(tmp, path)


if __name__ == "__main__":
    sys.exit(main())
