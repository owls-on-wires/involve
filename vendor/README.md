# Vendored crates

Crates Involve builds from this folder instead of crates.io, each with the
change it needs and why (1.0.0's ground rule 5: "pure Rust or vendored").
The root `Cargo.toml` (and `fuzz/Cargo.toml`) point at them with
`[patch.crates-io]`; the workspace excludes them, so the gate's fmt,
clippy and tests are Involve's own code's, as for any dependency.

## tiny_http 0.12.0

The HTTP server under `involve serve` (phase R's crate table), the
crates.io release's `src/`, `Cargo.toml`, licences, README and CHANGELOG,
with the changes below, each marked "Involve's patch" at its site (rung
V.3's three, then rung V.5's bounds):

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
  (`src/client.rs`).  The request line and headers were read for as long
  as the client sent them before a blank line, so a connection's memory
  grew with what it was sent.  V.3 answered past 1 MiB of head with 400;
  V.5 replaced that with the bounds of `Limits` (below).

  Both are tested by `crates/viewer/tests/http_body.rs`.

Rung V.5 (1.0.0: the viewer bounded) adds `Limits`
(`Server::http_with`, `Server::from_listener_with`; `Default` keeps
upstream's behaviour as near as a bound allows: hours, megabytes):

- **Time on every socket call** (`src/util/clock.rs`,
  `src/util/refined_tcp_stream.rs`).  Upstream's reads and writes blocked
  for as long as the peer kept them waiting: a client that sent nothing,
  sent a head a byte at a time, declared a body and never sent it, or
  never read its answer held its thread for ever.  Each half of a
  connection now has a clock, armed by whoever starts a phase of its life
  (the wait for a request: `idle`, closed unanswered; a head from its
  first byte: `head`, 408; an answer: `write`; an unread body: `drain`),
  and every socket call is given only the time left (`SO_RCVTIMEO` /
  `SO_SNDTIMEO` set before it).  A write past its time shuts the socket.
- **The head's sizes, answered as HTTP says** (`src/client.rs`): a request
  line past `request_line` is 414, a header line past `header_line`, more
  than `headers` lines or more than `head_bytes` in all 431.
- **An unread body drained by the connection's own thread, bounded**
  (`src/request.rs`'s `Unread`, `src/util/equal_reader.rs`).  Upstream
  drained it on the thread that answered, for as long as it took: forty
  connections declaring a body and sending it slowly held every worker.
  The request hands its unread body back with the notice that it is
  answered; the connection's thread drains it within `drain`, or closes the
  connection when it is larger than `drain_bytes`, does not arrive in time,
  or is chunked.  One request of a connection is in flight at a time, for
  HTTP as upstream did for HTTPS, so a client cannot queue requests
  without bound by pipelining them.
- **The connections capped** (`src/lib.rs`): past `connections` a new one
  is answered 503 (`Retry-After: 1`) and closed on the accept thread.  A
  failed `accept` (a reset connection, the process out of descriptors)
  waits 50 ms and goes on; upstream ended the server on it.
- **A graceful stop** (`Server::stop_accepting`): the listening socket is
  closed and a request that arrives on an open connection is answered 503
  and its connection closed; the requests received are still answered.
- **An error answer is written within `write`** too, and a request
  dropped by a connection whose thread ended is not a panic.

  Tested by `crates/viewer/tests/http_limits.rs` (and the shutdown by
  `crates/involve/tests/serve_bounds.rs`).

Rung M.4a:

- **A connection accepted with the last descriptor panicked the server**
  (`src/util/refined_tcp_stream.rs`, `src/lib.rs`).  Each connection is
  split into a read and a write half, the second a `try_clone` of the
  socket, which upstream unwrapped: when the accept took the process's
  last free descriptor the clone failed (EMFILE), the accept thread
  panicked, the server ended through Involve's panic hook and its
  listening socket with it (every later connection refused).
  `crates/involve/tests/resources.rs` met it once under load 38 (another
  descriptor held for a moment made the free count odd) and every time at
  23 or 25 spare.  The split is now fallible: the connection is closed,
  the loop waits 50 ms as for a failed accept and goes on.  Tested by
  `resources.rs` at 24 and 25 spare descriptors.

Upstream: <https://github.com/tiny-http/tiny-http> (MIT OR Apache-2.0, the
licence files kept beside the source).  To drop the copy, a release with
the fix replaces it and the `[patch.crates-io]` entries go.

# The viewer's vendored file

Not a crate, but the same rule (the copy, its changes and why, beside it):
`ui/src/vendor/OrbitControls.js` is three r160's OrbitControls
(`node_modules/three/examples/jsm/controls/OrbitControls.js`, MIT, the
licence in `ui/src/vendor/THREE-LICENSE`), each change marked "Involve's
patch" at its site and listed in its header:

- **The wheel's step** (1.2.0's record of 2026-11-13): r160 divided the
  wheel's delta by the device pixel ratio as an integer, so under a ratio
  of 1 one click zoomed to the bound; the step is read as notches
  (`ui/src/wheel.ts`).
- **The turn handed to `onOrbit`** (rung B.3), so the view turns about a
  pivot the user fixed rather than about the target.
- **Every zoom's step from `ui/src/camera.ts`'s `zoomStep`, and the grab**
  (rung F.2). r160 clamps the distance to `minDistance`, and its zoom
  toward the cursor moves the camera by the clamped distance's change:
  0 at the bound, so the wheel, a pinch and the middle-drag sat still
  there while only the keys carried the target ahead (U-8 of rung N.6a).
  Every zoom now takes its step from `zoomStep`, which at the inner bound
  carries the target ahead by what the zoom asked. And `onGrab`, asked at
  the start of a pan and at each zoom toward the pointer for the depth of
  the surface under it (the viewer's hover pick): a pan is measured at
  that depth instead of the target's distance (r160's), so the point
  grabbed stays under the pointer, and a zoom in closes on that surface by
  its step. The middle-drag (a dolly straight ahead, toward the target)
  asks `onGrab` at its start and closes on that depth at the drag's rate
  (`axisStep`), the target kept until the inner bound. Null from `onGrab` leaves r160's arithmetic. Tested on the
  file itself by `ui/src/camera.test.ts`, in the app by
  `ui/e2e/camera.spec.ts`.

To drop the copy, a three release with these hooks (or a camera of
Involve's own) replaces it.
