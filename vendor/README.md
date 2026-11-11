# Vendored crates

Crates Involve builds from this folder instead of crates.io, each with the
change it needs and why (GOAL.md ground rule 5: "pure Rust or vendored").
The root `Cargo.toml` (and `fuzz/Cargo.toml`) point at them with
`[patch.crates-io]`; the workspace excludes them, so the gate's fmt,
clippy and tests are Involve's own code's, as for any dependency.

## tiny_http 0.12.0

The HTTP server under `involve serve` (phase R's crate table), the
crates.io release's `src/`, `Cargo.toml`, licences, README and CHANGELOG,
with one change, in `src/client.rs` (marked "Involve's patch"):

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

Upstream: <https://github.com/tiny-http/tiny-http> (MIT OR Apache-2.0, the
licence files kept beside the source).  To drop the copy, a release with
the fix replaces it and the `[patch.crates-io]` entries go.
