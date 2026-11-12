//! The viewer bounded (GOAL.md, rung V.5), over HTTP: a request's head past
//! each bound refused with its status, a client that sends nothing, sends a
//! head a byte at a time, declares a body it never sends or never reads
//! its answer holding no worker for longer than its bound, the connections
//! capped, an answer bounded in time, and `/api/status`.  The bounds are
//! `involve_viewer::config`'s; the time bounds are shortened here (a
//! [`Config`] of seconds) so the tests take seconds.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

use involve_scene::json::{Json, loads};
use involve_viewer::app::App;
use involve_viewer::config::{self, Config};
use involve_viewer::server::Server;

fn root() -> std::path::PathBuf {
    involve_testkit::smoke_dir().join("T1")
}

/// A server on the smoke subset's T1 runs with `config`, on a free port.
fn serve(config: Config) -> u16 {
    let s = Server::bind_with("127.0.0.1", 0, &[root()], None, config).unwrap();
    let port = s.port;
    std::thread::spawn(move || s.run());
    port
}

/// Short time bounds: a second each.
fn quick() -> Config {
    let mut c = Config::default();
    c.http.idle = Duration::from_secs(1);
    c.http.head = Duration::from_secs(1);
    c.http.drain = Duration::from_secs(1);
    c.http.write = Duration::from_secs(2);
    c
}

fn connect(port: u16) -> TcpStream {
    let c = TcpStream::connect(("127.0.0.1", port)).unwrap();
    c.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
    c
}

/// Sends `request`, closes the sending side, returns the whole answer.
fn exchange(port: u16, request: &[u8]) -> String {
    let mut c = connect(port);
    let _ = c.write_all(request);
    let _ = c.shutdown(std::net::Shutdown::Write);
    let mut out = Vec::new();
    let _ = c.read_to_end(&mut out);
    String::from_utf8_lossy(&out).into_owned()
}

/// The answer's status line and the start of its body.
fn head(text: &str) -> &str {
    &text[..text.len().min(200)]
}

fn still_serving(port: u16, after: &str) {
    let text = exchange(port, b"GET /api/runs HTTP/1.0\r\n\r\n");
    // an HTTP/1.0 request is answered in HTTP/1.0
    assert!(
        text.starts_with("HTTP/1.0 200"),
        "after {after}: {}",
        head(&text)
    );
}

/// A GET of `target` with `headers` header lines, closing.
fn get(target: &str, headers: &[String]) -> Vec<u8> {
    let mut rq = format!("GET {target} HTTP/1.1\r\nConnection: close\r\n").into_bytes();
    for h in headers {
        rq.extend(h.as_bytes());
        rq.extend(b"\r\n");
    }
    rq.extend(b"\r\n");
    rq
}

#[test]
fn a_head_past_each_bound_gets_its_status() {
    let port = serve(Config::default());
    let line = |n: usize| format!("X-L: {}", "v".repeat(n));
    let cases: Vec<(&str, Vec<u8>, &str)> = vec![
        (
            "a request line past 16 KiB",
            get(&format!("/{}", "a".repeat(config::REQUEST_LINE_MAX)), &[]),
            "414",
        ),
        (
            "a header line past 16 KiB",
            get("/api/runs", &[line(config::HEADER_LINE_MAX)]),
            "431",
        ),
        (
            "101 header lines",
            get(
                "/api/runs",
                &(0..=config::HEADERS_MAX)
                    .map(|i| format!("X-{i}: v"))
                    .collect::<Vec<_>>(),
            ),
            "431",
        ),
        (
            "five lines of 15 KiB (75 KiB of head)",
            get("/api/runs", &vec![line(15 << 10); 5]),
            "431",
        ),
        (
            "a URL of 10 KiB (within the request line, past the URL's bound)",
            get(&format!("/api/run?run={}", "a".repeat(10 << 10)), &[]),
            "414",
        ),
        (
            "17 query parameters",
            get(
                &format!(
                    "/api/run?run=x{}",
                    (0..16).fold(String::new(), |q, i| q + &format!("&p{i}=1"))
                ),
                &[],
            ),
            "400",
        ),
        (
            "a run id of 3 KiB",
            get(&format!("/api/run?run={}", "r".repeat(3 << 10)), &[]),
            "400",
        ),
        (
            "a query value of 5 KiB",
            get(
                &format!("/api/frames?run=x&start={}", "1".repeat(5 << 10)),
                &[],
            ),
            "400",
        ),
        (
            "a head just within every bound",
            get("/api/runs", &vec![line(15 << 10); 3]),
            "200",
        ),
    ];
    for (what, rq, status) in cases {
        let text = exchange(port, &rq);
        assert!(
            text.starts_with(&format!("HTTP/1.1 {status}")),
            "{what}: {}",
            head(&text)
        );
        // the app's refusals say what was too large (the HTTP layer's
        // have no body: it has not read the request)
        if status != "200" && text.contains("application/json") {
            assert!(text.contains("at most"), "{what}: {}", head(&text));
        }
        still_serving(port, what);
    }
}

#[test]
fn a_silent_client_is_closed_and_a_slow_head_answered_408() {
    let port = serve(quick());
    // a connection that sends nothing: closed, unanswered, after `idle`
    let mut c = connect(port);
    let t0 = Instant::now();
    let mut buf = Vec::new();
    let _ = c.read_to_end(&mut buf);
    let took = t0.elapsed();
    assert!(buf.is_empty(), "{}", String::from_utf8_lossy(&buf));
    assert!(
        took >= Duration::from_millis(900) && took < Duration::from_secs(4),
        "idle: {took:?}"
    );
    // a head a line every 200 ms, never ending: 408 after `head`
    let mut c = connect(port);
    let t0 = Instant::now();
    c.write_all(b"GET /api/runs HTTP/1.1\r\n").unwrap();
    let mut sent = 0;
    while t0.elapsed() < Duration::from_secs(5) {
        if c.write_all(format!("X-{sent}: v\r\n").as_bytes()).is_err() {
            break;
        }
        sent += 1;
        std::thread::sleep(Duration::from_millis(200));
        c.set_nonblocking(true).unwrap();
        let mut probe = [0u8; 1];
        let closed = c.peek(&mut probe).is_ok();
        c.set_nonblocking(false).unwrap();
        if closed {
            break;
        }
    }
    let mut buf = Vec::new();
    let _ = c.read_to_end(&mut buf);
    let took = t0.elapsed();
    let text = String::from_utf8_lossy(&buf);
    assert!(
        text.starts_with("HTTP/1.1 408"),
        "slow head: {}",
        head(&text)
    );
    assert!(took < Duration::from_secs(3), "slow head: {took:?}");
    still_serving(port, "a slow head");
}

#[test]
fn bodies_declared_and_never_sent_hold_no_worker() {
    let port = serve(quick());
    // a GET declaring a body and sending 10 bytes of it, on forty
    // connections each way - more than the workers (8 and the decimations'
    // share):
    // - a body of at most 1 KiB is read with the head (tiny_http's own
    //   rule), so the request is answered 408 when the head's time runs
    //   out: it never reached a worker;
    // - a larger one is not read: the request is answered, then the
    //   connection closed when the drain's time runs out.
    let mut held = Vec::new();
    for (declared, status) in [(1000, "408"), (100_000, "200")] {
        for _ in 0..40 {
            let mut c = connect(port);
            let rq = format!(
                "GET /api/runs HTTP/1.1\r\nHost: x\r\nContent-Length: {declared}\r\n\r\n0123456789"
            );
            c.write_all(rq.as_bytes()).unwrap();
            held.push((c, status));
        }
    }
    // meanwhile the server answers others at once
    let t0 = Instant::now();
    still_serving(port, "eighty bodies declared and not sent");
    assert!(
        t0.elapsed() < Duration::from_millis(900),
        "{:?}",
        t0.elapsed()
    );
    for (c, status) in &mut held {
        let mut buf = Vec::new();
        let _ = c.read_to_end(&mut buf);
        let text = String::from_utf8_lossy(&buf);
        assert!(
            text.starts_with(&format!("HTTP/1.1 {status}")),
            "{}",
            head(&text)
        );
    }
    // a second each at most, many at once: a few seconds, not eighty
    let took = t0.elapsed();
    assert!(took < Duration::from_secs(8), "{took:?}");
    still_serving(port, "the connections closed");
}

#[test]
fn a_client_that_never_reads_its_answer_is_cut_off() {
    // the HTTP layer alone, so the answer can be larger than any socket's
    // buffers (64 MiB): its write is bounded by `write`
    let limits = tiny_http::Limits {
        write: Duration::from_secs(1),
        ..config::http_limits()
    };
    let server = tiny_http::Server::http_with("127.0.0.1:0", limits).unwrap();
    let port = server.server_addr().to_ip().unwrap().port();
    let writer = std::thread::spawn(move || {
        let rq = server.recv().unwrap();
        let t0 = Instant::now();
        let r = rq.respond(tiny_http::Response::from_data(vec![7u8; 64 << 20]));
        (r.is_err(), t0.elapsed())
    });
    let mut c = connect(port);
    c.write_all(b"GET / HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
    // the client reads nothing for the write's bound and more
    let (failed, took) = writer.join().unwrap();
    assert!(
        failed,
        "a 64 MiB answer was written to a client that reads nothing"
    );
    assert!(
        took >= Duration::from_millis(900) && took < Duration::from_secs(4),
        "{took:?}"
    );
    // the connection was shut: what the client reads now ends
    let mut sink = Vec::new();
    let _ = c.read_to_end(&mut sink);
    assert!(sink.len() < 64 << 20, "{} bytes", sink.len());
}

#[test]
fn connections_past_the_cap_are_answered_503() {
    let mut cfg = Config::default();
    cfg.http.connections = 4;
    let port = serve(cfg);
    let held: Vec<TcpStream> = (0..4).map(|_| connect(port)).collect();
    // give the accept loop the four
    std::thread::sleep(Duration::from_millis(200));
    let text = exchange(port, b"GET /api/runs HTTP/1.1\r\n\r\n");
    assert!(text.starts_with("HTTP/1.1 503"), "{}", head(&text));
    assert!(
        text.to_ascii_lowercase().contains("retry-after: 1"),
        "{}",
        head(&text)
    );
    drop(held);
    // closed by the client: their places free again
    let t0 = Instant::now();
    loop {
        let text = exchange(port, b"GET /api/runs HTTP/1.0\r\n\r\n");
        if text.starts_with("HTTP/1.0 200") {
            break;
        }
        assert!(t0.elapsed() < Duration::from_secs(5), "{}", head(&text));
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn an_answer_past_its_time_is_503_and_asking_again_goes_on() {
    let late = Config {
        response: Duration::ZERO,
        ..Config::default()
    };
    let app = App::with_config(&[root()], None, late);
    let r = app.answer("GET", "/api/run", "run=0%2Ffaults%2Ftrajectory.npz");
    assert_eq!(r.status, 503, "{}", String::from_utf8_lossy(&r.body));
    assert!(
        r.headers
            .iter()
            .any(|(k, v)| k == "retry-after" && v == "1")
    );
    assert!(String::from_utf8_lossy(&r.body).contains("asking again goes on"));
    // without the deadline (`handle`) the same app answers it
    let r = app.handle("GET", "/api/run", "run=0%2Ffaults%2Ftrajectory.npz");
    assert_eq!(r.status, 200, "{}", String::from_utf8_lossy(&r.body));
}

#[test]
fn the_status_reports_the_bounds_and_the_load() {
    let mut cfg = Config::default();
    cfg.decimation.jobs = 3;
    let app = App::with_config(&[root()], None, cfg);
    let r = app.answer("GET", "/api/status", "");
    assert_eq!(r.status, 200);
    assert!(
        r.headers
            .iter()
            .any(|(k, v)| k == "cache-control" && v == "no-store")
    );
    let j = loads(std::str::from_utf8(&r.body).unwrap()).unwrap();
    let int = |sect: &str, key: &str| match j.get(sect).and_then(|s| s.get(key)) {
        Some(Json::Int(n)) => *n,
        other => panic!("{sect}.{key}: {other:?}"),
    };
    // the version and the commit, for the app's title (rung N.7): a
    // server whose config names no commit says "unknown"
    assert_eq!(
        j.get("involve"),
        Some(&Json::Str(env!("CARGO_PKG_VERSION").into()))
    );
    assert_eq!(j.get("commit"), Some(&Json::Str("unknown".into())));
    // the status request itself is in flight
    assert_eq!(int("requests", "in_flight"), 1);
    assert_eq!(int("decimation", "jobs"), 3);
    assert_eq!(int("decimation", "running"), 0);
    assert_eq!(int("mesh_cache", "entries"), 0);
    for (key, want) in [
        ("request_line", config::REQUEST_LINE_MAX),
        ("header_line", config::HEADER_LINE_MAX),
        ("headers", config::HEADERS_MAX),
        ("head_bytes", config::HEAD_MAX),
        ("url", config::URL_MAX),
        ("run_id", config::RUN_ID_MAX),
        ("connections", config::CONNECTIONS_MAX),
    ] {
        assert_eq!(int("limits", key), i64::try_from(want).unwrap(), "{key}");
    }
    assert!(matches!(j.get("protocol"), Some(Json::Int(1))));
}
