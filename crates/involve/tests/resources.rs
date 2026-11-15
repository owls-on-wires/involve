//! Resource exhaustion that no other test reaches (rung V.6, `STABILITY.md`):
//! the process's file descriptors.  A run with only a handful of
//! descriptors either runs or stops with exit 74 naming the file it could
//! not open, never a panic; a server out of descriptors leaves the
//! connections it cannot accept waiting in the kernel's queue (`tiny_http`'s
//! accept loop waits 50 ms and goes on, vendor/README.md), answers or
//! resets them once descriptors are free, and goes on serving.  The limit is set with the shell's `ulimit
//! -n` before `exec`, so the binary itself starts under it.

#![cfg(unix)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_involve");

/// The descriptors every child here starts with: stdin, stdout, stderr.
const STANDARD: u32 = 3;
/// The descriptors `involve serve` holds before its first connection: its
/// listening socket (`ls /proc/<pid>/fd` of an idle server: 0, 1, 2 and
/// one socket).
const LISTENER: u32 = 1;

/// `involve ARGS` started under `ulimit -n` with `free` descriptors free
/// above the three standard ones.  The shell first closes every other
/// descriptor it inherited, so the limit is `STANDARD + free` whatever the
/// test harness left open.  Rung C.1: the limit was counted from the
/// highest descriptor the shell held, which assumed they were numbered
/// without a gap.  GitHub's runner hands its children a pipe pair numbered
/// 142 and 145 (CI run 43767628483's diagnostic), so the limit came out at
/// 170 for 24 spare: the server took all 64 connections and answered the
/// 64th within milliseconds in 26 of 30 tries (the other 4 missed the
/// 500 ms read by a slow first answer, which is why a push passed now and
/// then).  That was the failure on every push since v1.0.0; here it is
/// reproduced by starting the test after `exec 200</dev/null`.  A
/// descriptor numbered above the limit does not count against it, so
/// closing them is what makes the count exact.
fn limited(free: u32, args: &str) -> Command {
    let limit = STANDARD + free;
    let mut c = Command::new("bash");
    c.arg("-c")
        .arg(format!(
            "for f in /proc/$$/fd/*; do n=${{f##*/}}; \
               if [ \"$n\" -ge {STANDARD} ] && [ -e \"$f\" ]; then exec {{n}}>&-; fi; \
             done; ulimit -n {limit} && exec \"$0\" {args}"
        ))
        .arg(BIN);
    c
}

#[test]
fn a_run_with_few_descriptors_runs_or_names_what_it_could_not_open() {
    // T1/faults reads a mesh (Wall.stl) and writes four files: each open
    // is one descriptor at a time (each closed before the next), so it
    // runs with one free; the test asks that it never panics as the count
    // rises.  One is also the least it can start with: the dynamic loader
    // opens the test build's libraries one at a time, and with none the
    // shell's `exec` fails (127) before Involve runs.  (Until rung C.1 the
    // count was one above what `limited` was asked, so 0..=4 was these.)
    let scene = involve_testkit::smoke_dir().join("T1/faults/scene.json");
    let tmp = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "few-descriptors");
    for n in 1..=5 {
        let out = tmp.join(format!("o{n}"));
        let r = limited(
            n,
            &format!("run '{}' --out '{}'", scene.display(), out.display()),
        )
        .output()
        .unwrap();
        let err = String::from_utf8_lossy(&r.stderr);
        let code = r.status.code();
        assert!(
            code == Some(0) || (code == Some(74) && err.contains("os error 24")),
            "{n} free descriptors: {code:?}\n{err}"
        );
        assert!(
            !err.contains("panicked") && !err.contains("a bug in Involve"),
            "{err}"
        );
    }
}

/// A server killed when dropped.
struct Served(Child);

impl Drop for Served {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn a_server_out_of_descriptors_waits_and_answers_when_they_are_free() {
    // Both parities of the spare count (rung M.4a).  A connection takes two
    // descriptors (the accepted socket and its clone for the other half),
    // so with an odd count free one accept takes the last descriptor and
    // its clone has none.  The vendored tiny_http panicked there (its
    // `try_clone().unwrap()`), the server ended and the next connection
    // was refused: M.3's verifier saw it once under load 38 at 24 spare,
    // when another descriptor (the root's walk, a moment's file) was held
    // as the connections came and made the count odd.  Run at 23 and 25 it
    // failed every time; the patch (vendor/README.md) closes that
    // connection instead, and this runs both counts so the odd one is met
    // on every run, not by the host's timing.
    for spare in [24, 25] {
        server_out_of_descriptors(spare);
    }
}

fn server_out_of_descriptors(spare: u32) {
    let root = involve_testkit::smoke_dir().join("T1");
    let mut child = limited(
        LISTENER + spare,
        &format!("serve --port 0 --root '{}'", root.display()),
    )
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let mut err = child.stderr.take().unwrap();
    let mut served = Served(child);
    let mut first = String::new();
    out.read_line(&mut first).unwrap();
    let port: u16 = first
        .split("127.0.0.1:")
        .nth(1)
        .and_then(|r| r.split('/').next())
        .and_then(|p| p.parse().ok())
        .unwrap_or_else(|| panic!("no port in {first:?}"));
    // more connections than the process may have descriptors: the
    // kernel completes them all (the listen queue), the server accepts
    // what it can hold
    let mut held: Vec<TcpStream> = (0..64)
        .map(|_| TcpStream::connect(("127.0.0.1", port)).unwrap())
        .collect();
    let mut last = held.pop().unwrap();
    last.write_all(b"GET /api/runs HTTP/1.0\r\nHost: x\r\n\r\n")
        .unwrap();
    last.set_read_timeout(Some(Duration::from_millis(500)))
        .unwrap();
    let mut b = [0u8; 1];
    let early = last.read(&mut b);
    // the 64th waits in the queue (an even count) or behind the accepts
    // the server closes 50 ms apart (an odd one: some 50 connections ahead
    // of it, seconds of closes), so the read times out unanswered
    assert!(
        early.is_err(),
        "the 64th connection was answered ({early:?}): the test no longer exhausts the descriptors"
    );
    // free them.  The waiting connection is then answered, or, when the
    // server took it while out of descriptors (accepted, but its second
    // handle could not be made), reset: either within the 10 s, never a
    // hang (STABILITY.md says so)
    held.clear();
    let t0 = Instant::now();
    last.set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let mut answer = Vec::new();
    match last.read_to_end(&mut answer) {
        Ok(_) => assert!(
            answer.starts_with(b"HTTP/1.0 200") || answer.is_empty(),
            "{:?}",
            String::from_utf8_lossy(&answer[..answer.len().min(80)])
        ),
        Err(e) => assert!(
            matches!(
                e.kind(),
                std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::ConnectionAborted
            ),
            "the waiting connection: {e}"
        ),
    }
    println!(
        "{spare} spare: the waiting connection: {} bytes after {:.3} s",
        answer.len(),
        t0.elapsed().as_secs_f64()
    );
    // a new connection is answered: the server recovered
    let mut c = TcpStream::connect(("127.0.0.1", port)).unwrap();
    c.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    c.write_all(b"GET /api/runs HTTP/1.0\r\nHost: x\r\n\r\n")
        .unwrap();
    let mut fresh = Vec::new();
    c.read_to_end(&mut fresh).unwrap();
    assert!(
        fresh.starts_with(b"HTTP/1.0 200"),
        "{:?}",
        String::from_utf8_lossy(&fresh[..fresh.len().min(80)])
    );
    // and the server is still whole: a signal stops it with exit 0
    let k = Command::new("kill")
        .args(["-s", "TERM", &served.0.id().to_string()])
        .status()
        .unwrap();
    assert!(k.success());
    let st = served.0.wait().unwrap();
    let mut text = String::new();
    err.read_to_string(&mut text).unwrap();
    assert_eq!(st.code(), Some(0), "{text}");
    assert!(
        !text.contains("panicked") && !text.contains("a bug in Involve"),
        "{text}"
    );
}
