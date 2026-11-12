//! The load test of rung V.5 (GOAL.md; `tools/load.sh` runs it): `N`
//! clients at once against a running `involve serve`, each asking what the
//! web app asks for a run - `/api/run`, every chunk of `/api/frames` from
//! frame 0 with its chunk of `/api/turns` (rung N.3: the run must be a
//! tendon run, as the load test's is), and every body's `/api/mesh` at the app's three levels of
//! detail (the display default, 20,000 and 5,000 faces) - on a cold cache.
//!
//! ```text
//! cargo run --release -p involve-viewer --example load -- PORT RUN_ID [CLIENTS]
//! ```
//!
//! A 503 is retried after its `Retry-After` (at most 20 times), as a
//! patient client would; the report counts them.  It prints one line per
//! endpoint (requests, statuses, the slowest and the median answer, bytes)
//! and ends `load: ok` when every request was finally answered 200, or
//! `load: FAILED` (exit 1).  Plain std HTTP/1.1, one request a connection.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a measuring tool run by hand: a broken server or argument is a panic"
)]

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::{Arc, Barrier, Mutex};
use std::time::{Duration, Instant};

use involve_scene::json::{Json, loads};

/// One answer: status, `Retry-After`, body.
struct Answer {
    status: u16,
    retry_after: Option<u64>,
    body: Vec<u8>,
}

fn get(port: u16, target: &str) -> Answer {
    let mut c = TcpStream::connect(("127.0.0.1", port)).unwrap();
    c.set_read_timeout(Some(Duration::from_secs(600))).unwrap();
    c.write_all(
        format!("GET {target} HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n").as_bytes(),
    )
    .unwrap();
    let mut b = Vec::new();
    c.read_to_end(&mut b).unwrap();
    let at = b
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .unwrap_or_else(|| panic!("{target}: no answer ({} bytes)", b.len()));
    let head = String::from_utf8_lossy(&b[..at]).into_owned();
    let status = head[9..12].parse().unwrap();
    let retry_after = head.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        k.eq_ignore_ascii_case("retry-after")
            .then(|| v.trim().parse().ok())?
    });
    let raw = &b[at + 4..];
    // tiny_http sends an answer over 32 kB chunked (HTTP/1.1)
    let chunked = head
        .to_ascii_lowercase()
        .contains("transfer-encoding: chunked");
    Answer {
        status,
        retry_after,
        body: if chunked { dechunk(raw) } else { raw.to_vec() },
    }
}

/// A chunked body's bytes.
fn dechunk(mut raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let eol = raw
            .windows(2)
            .position(|w| w == b"\r\n")
            .expect("a chunk size line");
        let line = String::from_utf8_lossy(&raw[..eol]);
        let size = usize::from_str_radix(line.split(';').next().unwrap().trim(), 16).unwrap();
        raw = &raw[eol + 2..];
        if size == 0 {
            return out;
        }
        out.extend_from_slice(&raw[..size]);
        raw = &raw[size + 2..];
    }
}

/// Per endpoint: (status of each try, the time to the final answer, bytes).
#[derive(Default)]
struct Tally {
    statuses: BTreeMap<u16, usize>,
    times: Vec<Duration>,
    bytes: u64,
    failed: usize,
}

/// Asks `target` until it is not a 503 (20 tries), tallying under `what`.
fn ask(port: u16, target: &str, what: &str, tally: &Mutex<BTreeMap<String, Tally>>) -> Answer {
    let t0 = Instant::now();
    let mut tries = 0;
    loop {
        let a = get(port, target);
        tries += 1;
        let mut t = tally.lock().unwrap();
        let e = t.entry(what.to_string()).or_default();
        *e.statuses.entry(a.status).or_default() += 1;
        if a.status != 503 || tries == 20 {
            e.times.push(t0.elapsed());
            e.bytes += a.body.len() as u64;
            if a.status != 200 {
                e.failed += 1;
                eprintln!(
                    "load: {target}: {} {}",
                    a.status,
                    String::from_utf8_lossy(&a.body[..a.body.len().min(300)])
                );
            }
            return a;
        }
        drop(t);
        std::thread::sleep(Duration::from_secs(a.retry_after.unwrap_or(1)));
    }
}

/// What one client asks, in the app's order.
fn client(port: u16, run: &str, tally: &Mutex<BTreeMap<String, Tally>>) {
    let a = ask(port, &format!("/api/run?run={run}"), "run", tally);
    let summary = loads(std::str::from_utf8(&a.body).unwrap()).unwrap();
    let frames = match summary.get("time").and_then(|t| t.get("frames")) {
        Some(Json::Int(n)) => usize::try_from(*n).unwrap(),
        other => panic!("time.frames: {other:?}"),
    };
    let chunk = match summary.get("frames").and_then(|t| t.get("chunk_frames")) {
        Some(Json::Int(n)) => usize::try_from(*n).unwrap(),
        other => panic!("frames.chunk_frames: {other:?}"),
    };
    let mut start = 0;
    while start < frames {
        ask(
            port,
            &format!("/api/frames?run={run}&start={start}&count={chunk}"),
            "frames",
            tally,
        );
        // and its turns, as the app asks for a tendon run's (rung N.3)
        ask(
            port,
            &format!("/api/turns?run={run}&start={start}&count={chunk}"),
            "turns",
            tally,
        );
        start += chunk;
    }
    let Some(Json::Array(bodies)) = summary.get("bodies") else {
        panic!("no bodies");
    };
    for level in ["", "&faces=20000", "&faces=5000"] {
        for b in bodies {
            // a body with no mesh, or one that could not be read
            if !matches!(b.get("mesh").and_then(|m| m.get("url")), Some(Json::Str(_))) {
                continue;
            }
            let Some(Json::Str(name)) = b.get("name") else {
                continue;
            };
            let what = format!("mesh{}", if level.is_empty() { "" } else { &level[6..] });
            ask(
                port,
                &format!("/api/mesh?run={run}&body={}{level}", escape(name)),
                &format!("{what} faces"),
                tally,
            );
        }
    }
}

/// A query value's escaping (names are plain; spaces and the few others).
fn escape(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (Some(port), Some(run)) = (args.get(1), args.get(2)) else {
        eprintln!("usage: load PORT RUN_ID [CLIENTS]");
        std::process::exit(2);
    };
    let port: u16 = port.parse().unwrap();
    let clients: usize = args.get(3).map_or(20, |n| n.parse().unwrap());
    let tally = Arc::new(Mutex::new(BTreeMap::new()));
    let barrier = Arc::new(Barrier::new(clients));
    let t0 = Instant::now();
    let hs: Vec<_> = (0..clients)
        .map(|_| {
            let (tally, barrier, run) = (tally.clone(), barrier.clone(), run.clone());
            std::thread::spawn(move || {
                barrier.wait();
                client(port, &run, &tally);
            })
        })
        .collect();
    for h in hs {
        h.join().unwrap();
    }
    let wall = t0.elapsed();
    let t = tally.lock().unwrap();
    let mut failed = 0;
    for (what, e) in t.iter() {
        let mut times = e.times.clone();
        times.sort();
        let median = times.get(times.len() / 2).copied().unwrap_or_default();
        let max = times.last().copied().unwrap_or_default();
        println!(
            "load: {what:<16} {:>5} answers  statuses {:?}  median {:.3} s  max {:.3} s  {} kB",
            times.len(),
            e.statuses,
            median.as_secs_f64(),
            max.as_secs_f64(),
            e.bytes / 1000
        );
        failed += e.failed;
    }
    println!("load: {clients} clients, {:.1} s wall", wall.as_secs_f64());
    if failed == 0 {
        println!("load: ok");
    } else {
        println!("load: FAILED ({failed} requests not answered 200)");
        std::process::exit(1);
    }
}
