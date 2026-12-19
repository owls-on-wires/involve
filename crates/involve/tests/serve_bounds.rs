//! The viewer's server bounded (rung V.5, 1.0.0), against the binary:
//! the graceful shutdown on SIGTERM / SIGINT (the request in flight
//! answered, a new connection refused, a request on an open one answered
//! 503, exit 0; the grace running out, exit 1; a second signal, exit 130),
//! the disk cache of decimated meshes surviving a SIGKILL in the middle of
//! an entry's write and a corrupt entry, and `--decimate-jobs`'s refusals.
//! The hidden hooks: `INVOLVE_TEST_SLEEP` (a request that sleeps),
//! `INVOLVE_TEST_SHUTDOWN_GRACE_MS`, `INVOLVE_TEST_PAUSE_IN_CACHE_WRITE`.

#![cfg(unix)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::io::{BufRead, Read, Write};
use std::net::TcpStream;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_involve");

/// The mesh request on the smoke subset's T1 (its `faults` run, body A).
const MESH: &str = "/api/mesh?run=0%2Ffaults%2Ftrajectory.npz&body=A&faces=0";

/// A running `involve serve`: its process, port, and stderr's lines.
struct Served {
    child: Child,
    port: u16,
    lines: Receiver<String>,
    seen: Vec<String>,
}

impl Served {
    fn start(args: &[&str], envs: &[(&str, &str)]) -> Served {
        let root = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1");
        let mut c = Command::new(BIN);
        c.args(["serve", "--port", "0", "--root"])
            .arg(&root)
            .args(args);
        for (k, v) in envs {
            c.env(k, v);
        }
        let mut child = c
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut out = std::io::BufReader::new(child.stdout.take().unwrap());
        let mut first = String::new();
        out.read_line(&mut first).unwrap();
        // "Involve UI: http://127.0.0.1:P/  (roots: ...)"
        let port = first
            .split("127.0.0.1:")
            .nth(1)
            .and_then(|r| r.split('/').next())
            .and_then(|p| p.parse().ok())
            .unwrap_or_else(|| panic!("no port in {first:?}"));
        let (tx, lines) = channel();
        let err = child.stderr.take().unwrap();
        std::thread::spawn(move || {
            for l in std::io::BufReader::new(err).lines() {
                let Ok(l) = l else { break };
                if tx.send(l).is_err() {
                    break;
                }
            }
        });
        Served {
            child,
            port,
            lines,
            seen: Vec::new(),
        }
    }

    /// Waits (20 s at most) for a stderr line holding `key`.
    fn wait_for(&mut self, key: &str) {
        let t0 = Instant::now();
        while t0.elapsed() < Duration::from_secs(20) {
            if let Ok(l) = self.lines.recv_timeout(Duration::from_millis(100)) {
                let hit = l.contains(key);
                self.seen.push(l);
                if hit {
                    return;
                }
            }
        }
        panic!("no line {key:?} on stderr:\n{}", self.seen.join("\n"));
    }

    fn signal(&self, sig: &str) {
        let k = Command::new("kill")
            .args(["-s", sig, &self.child.id().to_string()])
            .status()
            .unwrap();
        assert!(k.success());
    }

    /// The exit status (or signal) and every stderr line, waiting 30 s at
    /// most.
    fn finish(mut self) -> (Option<i32>, Option<i32>, String, Duration) {
        let t0 = Instant::now();
        let st = loop {
            if let Some(st) = self.child.try_wait().unwrap() {
                break st;
            }
            if t0.elapsed() > Duration::from_secs(30) {
                let _ = self.child.kill();
                panic!("the server did not stop:\n{}", self.seen.join("\n"));
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        let took = t0.elapsed();
        // the stderr thread ends with the process
        while let Ok(l) = self.lines.recv_timeout(Duration::from_millis(500)) {
            self.seen.push(l);
        }
        (st.code(), st.signal(), self.seen.join("\n"), took)
    }
}

/// One request, `Connection: close`: (status, body).
fn get(port: u16, target: &str) -> (u16, Vec<u8>) {
    let mut c = TcpStream::connect(("127.0.0.1", port)).unwrap();
    c.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
    c.write_all(
        format!("GET {target} HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n").as_bytes(),
    )
    .unwrap();
    let mut b = Vec::new();
    let _ = c.read_to_end(&mut b);
    split(&b)
}

/// An answer's status and body.
fn split(b: &[u8]) -> (u16, Vec<u8>) {
    let at = b
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .unwrap_or_else(|| panic!("no head end: {:?}", String::from_utf8_lossy(b)));
    let status = String::from_utf8_lossy(&b[9..12]).parse().unwrap();
    (status, b[at + 4..].to_vec())
}

/// Reads one keep-alive answer (its head and `Content-Length` bytes).
fn read_answer(c: &mut TcpStream) -> (u16, String, Vec<u8>) {
    let mut b = Vec::new();
    let mut byte = [0u8; 1];
    while !b.ends_with(b"\r\n\r\n") {
        let n = c.read(&mut byte).unwrap();
        assert!(
            n == 1,
            "the connection ended in a head: {:?}",
            String::from_utf8_lossy(&b)
        );
        b.push(byte[0]);
    }
    let head = String::from_utf8_lossy(&b).into_owned();
    let len: usize = head
        .lines()
        .find_map(|l| {
            let (k, v) = l.split_once(':')?;
            k.eq_ignore_ascii_case("content-length")
                .then(|| v.trim().parse().ok())?
        })
        .unwrap_or(0);
    let mut body = vec![0u8; len];
    c.read_exact(&mut body).unwrap();
    (head[9..12].parse().unwrap(), head, body)
}

#[test]
fn a_signal_answers_the_requests_in_flight_then_exits_0() {
    for sig in ["TERM", "INT"] {
        let mut s = Served::start(&[], &[("INVOLVE_TEST_SLEEP", "1")]);
        let port = s.port;
        // a keep-alive connection, used once before the signal
        let mut kept = TcpStream::connect(("127.0.0.1", port)).unwrap();
        kept.set_read_timeout(Some(Duration::from_secs(20)))
            .unwrap();
        kept.write_all(b"GET /api/runs HTTP/1.1\r\nHost: x\r\n\r\n")
            .unwrap();
        assert_eq!(read_answer(&mut kept).0, 200);
        // a request in flight
        let slow = std::thread::spawn(move || get(port, "/api/__sleep_for_test?ms=1500"));
        s.wait_for("involve: test sleep 1500 ms");
        s.signal(sig);
        s.wait_for("involve serve: shutting down");
        // no new connection: the listening socket is closed
        let t0 = Instant::now();
        while TcpStream::connect(("127.0.0.1", port)).is_ok() {
            assert!(
                t0.elapsed() < Duration::from_secs(2),
                "SIG{sig}: still accepting"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
        // a request on the open connection: 503, Retry-After, closed
        kept.write_all(b"GET /api/runs HTTP/1.1\r\nHost: x\r\n\r\n")
            .unwrap();
        let (status, head, body) = read_answer(&mut kept);
        assert_eq!(status, 503, "SIG{sig}: {head}");
        assert!(
            head.to_ascii_lowercase().contains("retry-after: 1"),
            "{head}"
        );
        assert_eq!(body, b"the server is shutting down");
        // the request in flight is answered whole
        let (status, body) = slow.join().unwrap();
        assert_eq!(
            (status, body.as_slice()),
            (200, &b"{\"slept_ms\": 1500}"[..])
        );
        let (code, signal, err, _) = s.finish();
        assert_eq!((code, signal), (Some(0), None), "SIG{sig}: {err}");
        assert!(
            err.contains("involve serve: stopped: every request received was answered"),
            "{err}"
        );
    }
}

#[test]
fn the_grace_runs_out_or_a_second_signal_stops_at_once() {
    // a request of 20 s, a grace of 0.3 s: exit 1, naming it
    let mut s = Served::start(
        &[],
        &[
            ("INVOLVE_TEST_SLEEP", "1"),
            ("INVOLVE_TEST_SHUTDOWN_GRACE_MS", "300"),
        ],
    );
    let port = s.port;
    std::thread::spawn(move || {
        let _ = std::panic::catch_unwind(|| get(port, "/api/__sleep_for_test?ms=20000"));
    });
    s.wait_for("involve: test sleep 20000 ms");
    s.signal("TERM");
    let (code, signal, err, took) = s.finish();
    assert_eq!((code, signal), (Some(1), None), "{err}");
    assert!(
        err.contains("involve serve: stopped: 1 request(s) still being answered when the grace (300 ms) ran out"),
        "{err}"
    );
    assert!(took < Duration::from_secs(3), "{took:?}");
    // the default grace, a second signal: 130 at once
    let mut s = Served::start(&[], &[("INVOLVE_TEST_SLEEP", "1")]);
    let port = s.port;
    std::thread::spawn(move || {
        let _ = std::panic::catch_unwind(|| get(port, "/api/__sleep_for_test?ms=20000"));
    });
    s.wait_for("involve: test sleep 20000 ms");
    s.signal("TERM");
    s.wait_for("involve serve: shutting down");
    s.signal("INT");
    let (code, signal, err, took) = s.finish();
    assert_eq!((code, signal), (Some(130), None), "{err}");
    assert!(err.contains("involve serve: stopped at once"), "{err}");
    assert!(took < Duration::from_secs(3), "{took:?}");
}

/// The cache entries in `cache` (its `meshes-rs` folder), sorted.
fn entries(cache: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(cache.join("meshes-rs"))
        .map(|rd| {
            rd.map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

#[test]
fn the_mesh_cache_survives_a_kill_in_a_write_and_a_corrupt_entry() {
    let cache: PathBuf =
        involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "serve-bounds-cache");
    let cache_arg = cache.to_string_lossy().into_owned();
    // the bytes a server without a cache serves
    let s = Served::start(&[], &[]);
    let (status, want) = get(s.port, MESH);
    assert_eq!(status, 200);
    s.signal("TERM");
    assert_eq!(s.finish().0, Some(0));

    // SIGKILL half-way through the entry's write: only a .part is left
    let mut s = Served::start(
        &["--cache", &cache_arg],
        &[("INVOLVE_TEST_PAUSE_IN_CACHE_WRITE", "1")],
    );
    let port = s.port;
    std::thread::spawn(move || {
        let _ = std::panic::catch_unwind(|| get(port, MESH));
    });
    s.wait_for("involve: test pause in the cache write");
    s.signal("KILL");
    let (_, signal, err, _) = s.finish();
    assert_eq!(signal, Some(9), "{err}");
    let left = entries(&cache);
    assert_eq!(left.len(), 1, "{left:?}");
    assert!(left[0].ends_with(".ivc.part"), "{left:?}");

    // a server started on it serves the same bytes, and writes the entry
    let s = Served::start(&["--cache", &cache_arg], &[]);
    let (status, got) = get(s.port, MESH);
    assert_eq!((status, got == want), (200, true));
    let entry = entries(&cache)
        .into_iter()
        .find(|n| Path::new(n).extension().is_some_and(|e| e == "ivc"))
        .unwrap_or_else(|| panic!("no entry: {:?}", entries(&cache)));
    s.signal("TERM");
    assert_eq!(s.finish().0, Some(0));

    // a byte of the entry flipped (a disk's fault): removed, said so,
    // computed again, the same bytes served
    let path = cache.join("meshes-rs").join(&entry);
    let mut b = std::fs::read(&path).unwrap();
    let i = b.len() - 5;
    b[i] ^= 0x01;
    std::fs::write(&path, &b).unwrap();
    let mut s = Served::start(&["--cache", &cache_arg], &[]);
    let (status, got) = get(s.port, MESH);
    assert_eq!((status, got == want), (200, true));
    s.wait_for("a corrupt cache entry");
    let (_, status_body) = get(s.port, "/api/status");
    let text = String::from_utf8_lossy(&status_body);
    assert!(text.contains("\"corrupt_removed\":1"), "{text}");
    s.signal("TERM");
    let (code, _, err, _) = s.finish();
    assert_eq!(code, Some(0), "{err}");
    assert_ne!(
        std::fs::read(&path).unwrap(),
        b,
        "the corrupt entry was not rewritten"
    );
    let _ = std::fs::remove_dir_all(&cache);
}

#[test]
fn decimate_jobs_is_a_number_from_1_to_64() {
    for bad in ["0", "65", "x", "-1"] {
        let o = Command::new(BIN)
            .args(["serve", "--port", "0", "--decimate-jobs", bad])
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&o.stderr);
        // EXIT_USAGE
        assert_eq!(o.status.code(), Some(64), "{bad}: {err}");
        assert!(
            err.contains("--decimate-jobs") && err.contains("a number from 1 to 64"),
            "{err}"
        );
    }
    // a good one is reported by /api/status
    let s = Served::start(&["--decimate-jobs", "3"], &[]);
    let (status, body) = get(s.port, "/api/status");
    assert_eq!(status, 200);
    let text = String::from_utf8_lossy(&body);
    assert!(text.contains("\"jobs\":3"), "{text}");
    s.signal("TERM");
    assert_eq!(s.finish().0, Some(0));
}
