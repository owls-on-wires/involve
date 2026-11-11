# Vendored crates

Crates Involve builds from this folder instead of crates.io, each with the
change it needs and why (GOAL.md ground rule 5: "pure Rust or vendored").
The root `Cargo.toml` (and `fuzz/Cargo.toml`) point at them with
`[patch.crates-io]`; the workspace excludes them, so the gate's fmt,
clippy and tests are Involve's own code's, as for any dependency.

## tiny_http 0.12.0

The HTTP server under `involve serve` (phase R's crate table), the
crates.io release's `src/`, `Cargo.toml`, licences, README and CHANGELOG,
with three changes, each marked "Involve's patch" at its site:

- **A request line naming HTTP/2.0 or HTTP/3.0 hung its connection**
  (found by the `http` fuzz target, rung V.3).  The connection's loop
  answers such a request with 505, asking its writer sink for the next
  writer while the request it just read still holds that writer: the
  sequential writer waits for the earlier one to be dropped, which never
  happens.  The connection's thread then blocks for ever, unanswered and
  open; each such request costs the server a thread.  The patch takes the
  request's own writer (`Request::into_writer`) for the 505, so the answer
  goes out and the loop reads on (EOF closes it).  Tested by
  `crates/viewer/tests/http_versions.rs`.
- **A declared Content-Length was allocated whole when the body went
  unread** (`src/util/equal_reader.rs`; found by the rung's verifier, then
  reproduced by the `http` target).  `EqualReader`'s drop drains a body
  the handler did not read, so the connection stays in step for its next
  request, and upstream drained it into `vec![0; remaining]`, the
  client's declared length.  The viewer never reads a body (it serves GET
  and HEAD), so one request with `Content-Length: 99999999999` and three
  bytes made the server allocate 100 GB after answering: the allocation
  failure aborted the whole process (status 134), which no panic hook
  sees.  The patch drains through a fixed 8 KiB buffer.
- **A request head was held in memory however long it was**
  (`src/client.rs`, `HEAD_MAX_BYTES`).  The request line and headers were
  read for as long as the client sent them before a blank line, so a
  connection's memory grew with what it was sent.  Past 1 MiB of head
  (a browser's is a few kilobytes) the request is answered 400 and the
  connection closed, as a malformed header already was.

  Both are tested by `crates/viewer/tests/http_body.rs`.

Upstream: <https://github.com/tiny-http/tiny-http> (MIT OR Apache-2.0, the
licence files kept beside the source).  To drop the copy, a release with
the fix replaces it and the `[patch.crates-io]` entries go.
