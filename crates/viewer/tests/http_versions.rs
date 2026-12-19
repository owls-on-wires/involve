//! A request line naming an HTTP version past 1.1 (rung V.3, found by the
//! `http` fuzz target): the server answers 505 and closes, where `tiny_http`
//! 0.12.0 deadlocked the connection (unanswered, never closed: a thread
//! lost per request).  The fix is the vendored `tiny_http`'s
//! (`vendor/README.md`).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

#[test]
fn a_version_past_1_1_is_answered_505_and_closed() {
    let root = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1");
    let s = involve_viewer::server::Server::bind("127.0.0.1", 0, &[root], None).unwrap();
    let port = s.port;
    std::thread::spawn(move || s.run());
    for version in ["HTTP/2.0", "HTTP/3.0"] {
        let t = Instant::now();
        let mut c = TcpStream::connect(("127.0.0.1", port)).unwrap();
        c.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
        c.write_all(format!("GET /api/runs {version}\r\nHost: x\r\n\r\n").as_bytes())
            .unwrap();
        c.shutdown(std::net::Shutdown::Write).unwrap();
        let mut out = Vec::new();
        // the old server never answered: the read timed out (an error)
        c.read_to_end(&mut out)
            .unwrap_or_else(|e| panic!("{version}: no answer and not closed ({e})"));
        let text = String::from_utf8_lossy(&out);
        assert!(text.starts_with("HTTP/1.1 505"), "{version}: {text:?}");
        assert!(
            t.elapsed() < Duration::from_secs(5),
            "{version}: {:?}",
            t.elapsed()
        );
    }
    // and the server goes on
    let mut c = TcpStream::connect(("127.0.0.1", port)).unwrap();
    c.write_all(b"GET /api/runs HTTP/1.0\r\n\r\n").unwrap();
    let mut out = Vec::new();
    c.read_to_end(&mut out).unwrap();
    assert!(
        String::from_utf8_lossy(&out).starts_with("HTTP/1.1 200")
            || String::from_utf8_lossy(&out).starts_with("HTTP/1.0 200")
    );
}
