//! Requests whose declared size the client controls (found in 1.0.0 and
//! reproduced by the `http` fuzz target): a body declared
//! larger than memory, and a head with no end.  Both fixes are the vendored
//! `tiny_http`'s (`vendor/README.md`).
//!
//! - `Content-Length: 99999999999` on a request the viewer answers without
//!   reading its body (every request: it serves GET and HEAD) made
//!   `tiny_http` 0.12.0 allocate the declared length to drain it, and the
//!   allocation failure aborted the whole server (status 134; no panic hook
//!   sees it).  The body is now drained through a fixed buffer.
//! - A request line or headers sent without end were all held in memory;
//!   past 1 MiB of head the request was answered 400 and closed.  The
//!   viewer now bounds a head more tightly and answers as HTTP says
//!   (`involve_viewer::config`): a request line past 16 KiB is 414, a
//!   header line past 16 KiB, more than 100 of them or more than 64 KiB of
//!   head 431.  The cases below are these two; `http_limits.rs` has the
//!   rest.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

/// A server on the smoke subset's T1 runs, on a free port.
fn serve() -> u16 {
    let root = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1");
    let s = involve_viewer::server::Server::bind("127.0.0.1", 0, &[root], None).unwrap();
    let port = s.port;
    std::thread::spawn(move || s.run());
    port
}

/// Sends `request`, closes the sending side, and returns the whole answer.
fn exchange(port: u16, request: &[u8]) -> String {
    let mut c = TcpStream::connect(("127.0.0.1", port)).unwrap();
    c.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
    // the server may close on its 400 before it has read everything sent
    let _ = c.write_all(request);
    let _ = c.shutdown(std::net::Shutdown::Write);
    let mut out = Vec::new();
    let _ = c.read_to_end(&mut out);
    String::from_utf8_lossy(&out).into_owned()
}

/// The server still answers a plain request on a new connection.
fn still_serving(port: u16, after: &str) {
    let text = exchange(port, b"GET /api/runs HTTP/1.0\r\n\r\n");
    assert!(
        text.starts_with("HTTP/1.1 200") || text.starts_with("HTTP/1.0 200"),
        "after {after}: {text:?}"
    );
}

#[test]
fn a_body_declared_huge_is_drained_not_allocated() {
    let port = serve();
    for (method, status) in [("GET", "200"), ("POST", "405"), ("HEAD", "200")] {
        let text = exchange(
            port,
            format!(
                "{method} /api/runs HTTP/1.1\r\nHost: x\r\nContent-Length: 99999999999\r\n\r\nabc"
            )
            .as_bytes(),
        );
        assert!(
            text.starts_with(&format!("HTTP/1.1 {status}")),
            "{method}: {text:?}"
        );
        still_serving(port, method);
    }
    // and a body that is sent, longer than the drain's buffer
    let mut rq = b"GET /api/runs HTTP/1.1\r\nHost: x\r\nContent-Length: 100000\r\n\r\n".to_vec();
    rq.extend(std::iter::repeat_n(b'x', 100_000));
    let text = exchange(port, &rq);
    assert!(text.starts_with("HTTP/1.1 200"), "{text:?}");
    still_serving(port, "a 100 kB body");
}

#[test]
fn a_head_past_its_bound_is_refused_414_or_431() {
    let port = serve();
    // a request line with no end
    let mut rq = b"GET /".to_vec();
    rq.extend(std::iter::repeat_n(b'a', 2 << 20));
    let text = exchange(port, &rq);
    assert!(
        text.starts_with("HTTP/1.1 414"),
        "request line: {:?}",
        &text[..text.len().min(80)]
    );
    still_serving(port, "a 2 MiB request line");
    // headers with no end
    let mut rq = b"GET /api/runs HTTP/1.1\r\n".to_vec();
    for i in 0..40_000 {
        rq.extend(format!("X-H{i}: {}\r\n", "v".repeat(20)).as_bytes());
    }
    let text = exchange(port, &rq);
    assert!(
        text.starts_with("HTTP/1.1 431"),
        "headers: {:?}",
        &text[..text.len().min(80)]
    );
    still_serving(port, "1.2 MB of headers");
    // the first fix's 0.5 MB header, now past the header line's bound
    let mut rq = b"GET /api/runs HTTP/1.1\r\nConnection: close\r\n".to_vec();
    rq.extend(format!("X-Big: {}\r\n\r\n", "v".repeat(500_000)).as_bytes());
    let text = exchange(port, &rq);
    assert!(
        text.starts_with("HTTP/1.1 431"),
        "a 0.5 MB header: {:?}",
        &text[..text.len().min(80)]
    );
    still_serving(port, "a 0.5 MB header");
    // a head just within the bounds is still served: three header lines
    // of 15 KiB (one under the line's bound, 45 KiB under the head's)
    let mut rq = b"GET /api/runs HTTP/1.1\r\nConnection: close\r\n".to_vec();
    for i in 0..3 {
        rq.extend(format!("X-Big{i}: {}\r\n", "v".repeat(15 << 10)).as_bytes());
    }
    rq.extend(b"\r\n");
    let text = exchange(port, &rq);
    assert!(
        text.starts_with("HTTP/1.1 200"),
        "a 45 KiB head: {:?}",
        &text[..text.len().min(80)]
    );
}
