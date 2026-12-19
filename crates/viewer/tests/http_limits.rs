//! The viewer bounded (rung V.5, 1.0.0), over HTTP: a request's head past
//! each bound refused with its status, a client that sends nothing, sends a
//! head a byte at a time, declares a body it never sends or never reads
//! its answer holding no worker for longer than its bound, the connections
//! capped, an answer bounded in time, and `/api/status`.  The bounds are
//! `involve_viewer::config`'s; the time bounds are shortened here (a
//! [`Config`] of seconds) so the tests take seconds.
//!
//! **The time this file asserts** (rung B.4 of 1.5.0).  Every bound on a
//! measured time is computed from the server's configured times
//! ([`quick`]'s, [`config`]'s) and the number of connections, and sits
//! between what a correct server takes and what the fault the test exists
//! for would take, with the headroom for a shared runner stated beside it:
//! the tag's run of 1.4.1 (44239781516) took 16.4 s over a test that took
//! 2 s on main's run of the same commit a second later and never past
//! 2.4 s on the owner's machine pinned to 1, 2 or 4 cores.  A bound that is
//! no measurement but a give-up (a client's read timeout, a loop waiting
//! for what a correct server does at once) says so where it is set.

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
use involve_viewer::meshes::Decimation;
use involve_viewer::server::Server;

fn root() -> std::path::PathBuf {
    involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1")
}

/// A server on the smoke subset's T1 runs with `config`, on a free port.
fn serve(config: Config) -> u16 {
    serve_counted(config).0
}

/// [`serve`], and the worker threads it runs.
fn serve_counted(config: Config) -> (u16, usize) {
    let s = Server::bind_with("127.0.0.1", 0, &[root()], None, config).unwrap();
    let (port, workers) = (s.port, s.workers());
    std::thread::spawn(move || s.run());
    (port, workers)
}

/// Short time bounds: a second each.  One decimation slot, so the workers
/// ([`involve_viewer::server::WORKERS`] and the decimations' share) are as
/// many on every host: `Decimation::default()` gives half the cores, and a
/// test that must hold more requests than there are workers cannot depend
/// on the machine it runs on (rung B.4).
fn quick() -> Config {
    let mut c = Config::default();
    c.http.idle = Duration::from_secs(1);
    c.http.head = Duration::from_secs(1);
    c.http.drain = Duration::from_secs(1);
    c.http.write = Duration::from_secs(2);
    c.decimation.jobs = 1;
    c.decimation.queue = Decimation::queue_for(c.decimation.jobs);
    c
}

/// How long a client here waits for a read before it gives up: a give-up,
/// not a measurement, so a server that never closes a connection fails its
/// test instead of hanging it.  The bounds below that measure a close stay
/// under it, so a read that ended by this timeout fails them.
const CLIENT_READ: Duration = Duration::from_secs(20);

/// How long a loop waits for what a correct server does at once (a place
/// freed under the connection cap, the cap reached): a give-up, not a
/// measurement; nothing in the server's configuration is this long, so it
/// is as generous as a test's run time allows.
const GIVE_UP: Duration = Duration::from_secs(10);

fn connect(port: u16) -> TcpStream {
    let c = TcpStream::connect(("127.0.0.1", port)).unwrap();
    c.set_read_timeout(Some(CLIENT_READ)).unwrap();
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

/// The bound on a measured time that catches a fault taking `fault`:
/// three quarters of the way to it.  The fault fails the bound with a
/// quarter of its time to spare for the timers and the scheduler; a correct
/// server, which takes its configured time, has the rest as headroom for a
/// shared runner (each test states how much that is).
fn short_of(fault: Duration) -> Duration {
    fault * 3 / 4
}

/// The least a configured time may measure from the client: nine tenths of
/// it, since the client's clock starts on its own thread, a little after
/// or before the server arms its own (at the accept, at the first byte).
fn at_least(configured: Duration) -> Duration {
    configured * 9 / 10
}

#[test]
fn a_silent_client_is_closed_and_a_slow_head_answered_408() {
    let cfg = quick();
    let (idle, head_time) = (cfg.http.idle, cfg.http.head);
    let port = serve(cfg);
    // a connection that sends nothing: closed, unanswered, after `idle`.
    // The fault, a connection never closed (or closed after the default
    // `config::IDLE`, 30 s, not this server's), ends the read only by the
    // client's own timeout: `CLIENT_READ`, 20 s, 15 s the bound, 15 times
    // `idle` (1 s) of headroom.
    assert!(CLIENT_READ < config::IDLE);
    let mut c = connect(port);
    let t0 = Instant::now();
    let mut buf = Vec::new();
    let _ = c.read_to_end(&mut buf);
    let took = t0.elapsed();
    assert!(buf.is_empty(), "{}", String::from_utf8_lossy(&buf));
    assert!(
        took >= at_least(idle) && took < short_of(CLIENT_READ),
        "idle: {took:?}"
    );
    // a head a line every fifth of `head`, never ending: 408 after `head`
    // from its first byte.  The fault, a head's clock re-armed by each line
    // (the slow-head attack's way through), never answers while the lines
    // come: the client sends for ten times `head` (10 s) and stops at the
    // answer, so the bound is 7.5 s, 7.5 times `head` of headroom.
    let send_for = head_time * 10;
    let mut c = connect(port);
    let t0 = Instant::now();
    c.write_all(b"GET /api/runs HTTP/1.1\r\n").unwrap();
    let mut sent = 0;
    while t0.elapsed() < send_for {
        if c.write_all(format!("X-{sent}: v\r\n").as_bytes()).is_err() {
            break;
        }
        sent += 1;
        std::thread::sleep(head_time / 5);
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
    assert!(
        took >= at_least(head_time) && took < short_of(send_for),
        "slow head: {took:?}"
    );
    still_serving(port, "a slow head");
}

#[test]
fn bodies_declared_and_never_sent_hold_no_worker() {
    let cfg = quick();
    let (head_time, drain) = (cfg.http.head, cfg.http.drain);
    let (port, workers) = serve_counted(cfg);
    // a GET declaring a body and sending 10 bytes of it, on `per_kind`
    // connections each way:
    // - a body of at most 1 KiB is read with the head (tiny_http's own
    //   rule), so the request is answered 408 when the head's time runs
    //   out: it never reached a worker;
    // - a larger one is not read: the request is answered, then the
    //   connection closed when the drain's time runs out, on the
    //   connection's own thread (vendor/tiny_http's patch), not a worker.
    // Each connection has its thread, so all of them end about
    // max(head, drain) = 1 s after they were sent.
    let per_kind: u32 = 40;
    // the fault "a drain holds the worker that answered" (upstream's
    // behaviour) shows only with more drains than workers: with more than
    // twice as many (17 workers, `quick`'s one decimation slot), the
    // request below waits behind two waves of drains at the least
    assert!(
        usize::try_from(per_kind).unwrap() > 2 * workers,
        "{per_kind} connections a kind against {workers} workers"
    );
    let mut held = Vec::new();
    for (declared, status) in [(1000, "408"), (100_000, "200")] {
        for _ in 0..per_kind {
            let mut c = connect(port);
            let rq = format!(
                "GET /api/runs HTTP/1.1\r\nHost: x\r\nContent-Length: {declared}\r\n\r\n0123456789"
            );
            c.write_all(rq.as_bytes()).unwrap();
            held.push((c, status));
        }
    }
    // meanwhile the server answers others at once: within one `drain`,
    // where drains holding the workers would answer it two drains after
    // the first of them began (less the moments the connections took to
    // open); the 1.4.1 tag's slow runner answered within it
    let t0 = Instant::now();
    still_serving(port, "eighty bodies declared and not sent");
    assert!(t0.elapsed() < drain, "{:?}", t0.elapsed());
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
    // all of them closed in about max(head, drain), 1 s.  The fault,
    // connections served one at a time (a head or a drain holding the one
    // thread that serves them), takes at least `per_kind` times the shorter
    // of the two, 40 s; the bound is 30 s, 30 times the configured second
    // of headroom and 1.8 times the 16.4 s the 1.4.1 tag's runner took
    // (44239781516), where main's run of the same commit took 2 s
    let serial = head_time.min(drain) * per_kind;
    // the guard on that headroom: the runner took 16.4 times the
    // configured second, so a bound under 20 times it (fewer connections,
    // longer times) is one the runner would fail again
    assert!(
        short_of(serial) >= head_time.max(drain) * 20,
        "the bound {:?} leaves too little headroom",
        short_of(serial)
    );
    let took = t0.elapsed();
    assert!(
        took < short_of(serial),
        "{took:?}, the bound {:?}",
        short_of(serial)
    );
    still_serving(port, "the connections closed");
}

#[test]
fn a_client_that_never_reads_its_answer_is_cut_off() {
    // the HTTP layer alone, so the answer can be larger than any socket's
    // buffers (64 MiB): its write is bounded by `write`
    let write = Duration::from_secs(1);
    let limits = tiny_http::Limits {
        write,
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
    // the fault, the default `config::WRITE_TIME` (60 s) applied instead
    // of this server's `write`, takes 60 s: the bound is 45 s, 45 times
    // `write` of headroom (a write's own unbounded block is a hang, which
    // no bound here can catch)
    assert!(
        took >= at_least(write) && took < short_of(config::WRITE_TIME),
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
    // once the accept loop has taken the four, a fifth is answered 503.
    // Asked until it is (each asked before is answered and closed, its
    // place freed), never longer than `GIVE_UP`: a fixed wait for the
    // accept loop (200 ms until rung B.4) is a race a slow runner can
    // lose, a fifth taken as one of the four
    let t0 = Instant::now();
    let text = loop {
        let text = exchange(port, b"GET /api/runs HTTP/1.1\r\n\r\n");
        if text.starts_with("HTTP/1.1 503") {
            break text;
        }
        assert!(t0.elapsed() < GIVE_UP, "{}", head(&text));
        std::thread::sleep(Duration::from_millis(50));
    };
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
        assert!(t0.elapsed() < GIVE_UP, "{}", head(&text));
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
