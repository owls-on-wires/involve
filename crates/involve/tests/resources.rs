//! Resource exhaustion that no other test reaches:
//! the process's file descriptors.  A run with only a handful of
//! descriptors either runs or stops with exit 74 naming the file it could
//! not open, never a panic; a server out of descriptors leaves the
//! connections it cannot accept waiting in the kernel's queue (`tiny_http`'s
//! accept loop waits 50 ms and goes on, vendor/README.md), answers or
//! resets them once descriptors are free, and goes on serving.  The limit is set with the shell's `ulimit
//! -n` before `exec`, so the binary itself starts under it.
//!
//! 1.26.0 adds the drills the tree lacked, in the full tier:
//!
//! - the process killed (SIGKILL, no handler runs) mid-solve, at the pause
//!   hook's step: nothing under a final name, no `.part`, and the next run
//!   into the folder needs no `--force`;
//! - the address space taken from it (`ulimit -v`): a limit under what the
//!   binary reckons (`involve_output::address`, which reads the limit on
//!   Linux; elsewhere the limit is not known) refused
//!   before it starts, by name (2), and the limit at the reckoning passing;
//! - a scene at the format's bounds, every count and size limit at its most
//!   at once, read, checked and run or refused by name.
//!
//! None ends 70 (a bug), 101 (a panic) or 134 (an abort).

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
/// test harness left open.  Before 1.4.0 the limit was counted from the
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
    // shell's `exec` fails (127) before Involve runs.  (Until 1.4.0 the
    // count was one above what `limited` was asked, so 0..=4 was these.)
    let scene =
        involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/faults/scene.json");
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
    // Both parities of the spare count (1.2.0).  A connection takes two
    // descriptors (the accepted socket and its clone for the other half),
    // so with an odd count free one accept takes the last descriptor and
    // its clone has none.  The vendored tiny_http panicked there (its
    // `try_clone().unwrap()`), the server ended and the next connection
    // was refused: it was seen once (1.2.0) under load 38 at 24 spare,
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
    let root = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1");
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
    // hang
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

/// The statuses no drill may end with: the panic hook's (a bug), a panic
/// past it, an abort (an allocation that failed).
const NEVER: [i32; 3] = [70, 101, 134];

/// `Some` in the full tier; in the fast tier SKIPPED, said, and `None` (the
/// `let Some(..) else { return }` form `docs_model.rs` reads as a full-tier
/// test).
fn full_tier_only() -> Option<()> {
    if involve_testkit::full_tier() {
        Some(())
    } else {
        println!(
            "SKIPPED: the resource drills (1.26.0) are the full tier's (`--features reference`)"
        );
        None
    }
}

/// `involve ARGS` run to its end; its status code, stdout and stderr, held
/// to [`NEVER`] and to no panic's words.
fn involve(cmd: &mut Command) -> (Option<i32>, String, String) {
    let o = cmd.output().unwrap();
    let (out, err) = (
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    );
    let code = o.status.code();
    assert!(
        code.is_some_and(|c| !NEVER.contains(&c)),
        "{code:?} ({:?})\n{err}",
        o.status
    );
    assert!(
        !err.contains("panicked") && !err.contains("a bug in Involve"),
        "{err}"
    );
    (code, out, err)
}

/// `involve` with `args`.
fn bin(args: &[&dyn AsRef<std::ffi::OsStr>]) -> Command {
    let mut c = Command::new(BIN);
    for a in args {
        c.arg(a);
    }
    c
}

/// The names in `d`, sorted (none when it is not there).
fn names(d: &std::path::Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(d)
        .map(|rd| {
            rd.map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

/// A run's four files and the `.isim` a folder run packs beside them
/// (since 1.22.0), sorted as [`names`] lists them.
fn run_files(isim: &str) -> Vec<String> {
    let mut v: Vec<String> = [
        "events.csv",
        "summary.md",
        "tendon.npz",
        "trajectory.npz",
        isim,
    ]
    .iter()
    .map(|f| (*f).to_string())
    .collect();
    v.sort();
    v
}

/// `involve ARGS` with `INVOLVE_TEST_PAUSE_AT_STEP=step`, killed (SIGKILL:
/// no handler runs, nothing is flushed) once stderr announces the pause;
/// the signal that ended it and stderr.
fn killed_at_step(args: &[&dyn AsRef<std::ffi::OsStr>], step: usize) -> (Option<i32>, String) {
    use std::os::unix::process::ExitStatusExt;
    let mut child = bin(args)
        .env("INVOLVE_TEST_PAUSE_AT_STEP", step.to_string())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let reader = BufReader::new(child.stderr.take().unwrap());
    let mut text = String::new();
    let mut sent = false;
    for line in reader.lines() {
        let line = line.unwrap();
        text.push_str(&line);
        text.push('\n');
        if !sent && line.contains(&format!("test pause at step {step}")) {
            child.kill().unwrap();
            sent = true;
        }
    }
    let st = child.wait().unwrap();
    assert!(sent, "the run never paused at step {step}:\n{text}");
    (st.signal(), text)
}

/// The process killed mid-solve (1.26.0's first drill): SIGKILL at the
/// pause hook's step, between two frames of T1/stop, when the frames are in
/// memory and no file is open for writing.  The folder is left as the
/// output policy claimed it (made, and empty): no final name, no `.part`,
/// so the next run into it needs no `--force`.  An `.isim` run is made in a
/// hidden folder beside the file; killed, that folder stays (empty), and
/// the next run names it and `--force` removes it, as a kill in the write
/// does (`fail_well.rs`, `a_second_signal_or_a_kill_in_the_write_leaves_only_part_files`).
#[test]
fn a_kill_mid_solve_leaves_no_file_and_the_next_run_needs_no_force() {
    let Some(()) = full_tier_only() else {
        return;
    };
    let sc = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/stop/scene.json");
    let d = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "al12-kill");
    // a step between two frames, as the interrupt's test takes (fail_well.rs)
    let step = 523;
    let out = d.join("folder");
    let (signal, e) = killed_at_step(&[&"run", &sc, &"--out", &out], step);
    assert_eq!(signal, Some(9), "{e}");
    assert!(out.is_dir(), "the claimed folder is not there");
    assert_eq!(names(&out), Vec::<String>::new(), "a file left mid-solve");
    let (code, _, e) = involve(bin(&[&"run", &sc, &"--out", &out]).stdout(Stdio::null()));
    assert_eq!(code, Some(0), "the next run, without --force: {e}");
    assert_eq!(names(&out), run_files("stop.isim"));
    println!("killed at step {step}: the folder empty; the next run, without --force: 0");

    let sim = d.join("killed.isim");
    let (signal, e) = killed_at_step(&[&"run", &sc, &"--out", &sim], step);
    assert_eq!(signal, Some(9), "{e}");
    assert!(!sim.exists(), "an .isim under its final name");
    let left: Vec<String> = names(&d)
        .into_iter()
        .filter(|n| n.starts_with(".killed.isim."))
        .collect();
    assert_eq!(left.len(), 1, "{:?}", names(&d));
    assert_eq!(names(&d.join(&left[0])), Vec::<String>::new());
    assert!(!names(&d).iter().any(|n| {
        std::path::Path::new(n)
            .extension()
            .is_some_and(|x| x == "part")
    }));
    let (code, _, e) = involve(&mut bin(&[&"run", &sc, &"--out", &sim]));
    assert_eq!(code, Some(74), "{e}");
    assert!(
        e.contains(&format!(
            "a run that did not finish left {}",
            d.join(&left[0]).display()
        )),
        "{e}"
    );
    let (code, _, e) = involve(&mut bin(&[&"run", &sc, &"--out", &sim, &"--force"]));
    assert_eq!(code, Some(0), "{e}");
    assert!(sim.is_file());
}

/// `involve ARGS` under `ulimit -v kib` (the shell sets it, then `exec`s,
/// so the binary starts under it).
#[cfg(target_os = "linux")]
fn under_ulimit_v(kib: u64, args: &str) -> Command {
    let mut c = Command::new("bash");
    c.arg("-c")
        .arg(format!("ulimit -v {kib} && exec \"$0\" {args}"))
        .arg(BIN);
    c
}

/// A key of `involve limits --json`: `section.key`'s value.
fn limit_key(section: &str, key: &str) -> f64 {
    let (code, doc, e) = involve(&mut bin(&[&"limits", &"--json"]));
    assert_eq!(code, Some(0), "{e}");
    involve_scene::json::loads(&doc)
        .unwrap()
        .get(section)
        .and_then(|s| s.get(key))
        .and_then(|k| k.get("value"))
        .and_then(involve_scene::json::Json::as_f64)
        .unwrap_or_else(|| panic!("no {section}.{key}"))
}

/// An address-space reckoning as the binary states it (`--dry-run`'s line,
/// or a refusal's): its bytes, the floor, the facets and their figure, and
/// with the start checks the largest guide's samples and theirs, held to
/// their sum.
#[cfg(target_os = "linux")]
#[derive(Debug)]
struct Reckoning {
    need: u64,
    floor: u64,
    facets: u64,
    per: u64,
    samples: u64,
    per_sample: u64,
    line: String,
}

#[cfg(target_os = "linux")]
impl Reckoning {
    /// The reckoning in `text`, from its `address space ` on: "277.1 MB
    /// (277086208 B: the floor 154140672 B, 65536 facets x 1876 B and the
    /// largest guide's 42420 samples x 165 B, with the start checks) ..." or,
    /// without the checks, "... the floor F B and N facets x P B, without
    /// ...".
    fn read(text: &str) -> Self {
        let line = text.split_once("address space ").map_or_else(
            || panic!("no address space reckoning:\n{text}"),
            |(_, r)| r.lines().next().unwrap_or_default().to_string(),
        );
        let after = |key: &str| -> Option<u64> {
            let r = line.split(key).nth(1)?;
            r.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
        };
        // the number just before `word`
        let before = |word: &str| -> Option<u64> {
            let l = line.split(word).next()?;
            let digits: String = l
                .chars()
                .rev()
                .take_while(char::is_ascii_digit)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            digits.parse().ok()
        };
        let need = after("(").unwrap_or_else(|| panic!("{line}"));
        let floor = after("the floor ").unwrap_or_else(|| panic!("{line}"));
        let facets = before(" facets x ").unwrap_or_else(|| panic!("{line}"));
        let per = after(" facets x ").unwrap_or_else(|| panic!("{line}"));
        let (samples, per_sample) = if line.contains(" samples x ") {
            (
                before(" samples x ").unwrap_or_else(|| panic!("{line}")),
                after(" samples x ").unwrap_or_else(|| panic!("{line}")),
            )
        } else {
            (0, 0)
        };
        assert_eq!(need, floor + facets * per + samples * per_sample, "{line}");
        Self {
            need,
            floor,
            facets,
            per,
            samples,
            per_sample,
            line,
        }
    }
}

/// The address space the dry run of `scene` reckons (with `flags`).
#[cfg(target_os = "linux")]
fn reckoned(scene: &std::path::Path, flags: &[&str]) -> Reckoning {
    let mut c = bin(&[&"run", &scene, &"--dry-run"]);
    c.args(flags);
    let (code, out, e) = involve(&mut c);
    assert_eq!(code, Some(0), "{e}");
    let line = out
        .lines()
        .find(|l| l.contains(": address space "))
        .unwrap_or_else(|| panic!("no address space line:\n{out}"));
    Reckoning::read(line)
}

/// The address space taken from the process (1.26.0's second drill,
/// Linux, where the binary reads the limit): `ulimit -v` set under and at
/// what the binary reckons for the scale ladder's mesh family at 65,536
/// facets (one cylinder guide on the mesh, so the start checks' guide
/// judgment runs).  The reckoning is the floor (the `VmPeak` at the first
/// step, measured in 1.26.0) and each facet at the checks' figure, the
/// larger: the start checks' guide judgment holds up to
/// `mesh.facet_bytes_checks` a facet of heap, against the run's
/// `mesh.facet_bytes`, so a scene under the mesh cap can peak during
/// `check` near `facet_bytes_checks / facet_bytes` (1462 / 429) times what
/// the run's figure reckons; the floor and both
/// figures are the `involve limits` keys the line is held to.  One
/// KiB under it, `run` and `check` are refused before a mesh is read, by
/// name, 2, the refusal offering `--no-check` (its need fits); at it, the
/// run passes.  The same pair `--no-check`, whose reckoning counts the
/// run's figure alone, says so; one KiB under that, the run with the checks
/// is refused and `--no-check` is not offered, since it would not fit
/// either (1.26.0).  The printed line names the reckoning's three
/// terms, each with its count.
#[cfg(target_os = "linux")]
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one drill: the reckoning held to its keys, then refused under it and run at it, \
              with the checks and without"
)]
fn a_run_under_ulimit_v_is_refused_by_name_or_runs_as_its_reckoning_says() {
    let Some(()) = full_tier_only() else {
        return;
    };
    let d = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "al12-ulimit");
    let n = 65_536;
    let sc = involve_testkit::scalegen::Family::Mesh
        .scene(n, involve_testkit::scalegen::DURATIONS[0])
        .unwrap()
        .write(&d)
        .unwrap();
    let facets = u64::try_from(n).unwrap();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the keys are whole numbers of bytes far below 2^53, exact in f64"
    )]
    let key = |section: &str, k: &str| limit_key(section, k) as u64;
    for (flags, checks) in [(&[][..], true), (&["--no-check"][..], false)] {
        let Reckoning {
            need,
            floor,
            facets: counted,
            per,
            samples,
            per_sample,
            line,
        } = reckoned(&sc, flags);
        assert_eq!(counted, facets, "{line}");
        // the drum's barrel, the one guide, with the checks: its first pass and the dense pass's
        // cap beside it (it is curved and its dense count is within the cap)
        let dense = key("start", "guide_dense_most");
        assert!(
            if checks {
                samples > dense
                    && samples < 2 * dense
                    && per_sample == key("start", "guide_sample_address")
            } else {
                samples == 0 && !line.contains("samples")
            },
            "{line}"
        );
        assert_eq!(floor, key("run", "address_floor"), "{line}");
        assert!(
            if checks {
                per == key("mesh", "facet_address_checks")
                    && per > key("mesh", "facet_bytes_checks")
                    && line.contains("with the start checks")
            } else {
                per == key("mesh", "facet_address_run")
                    && per > key("mesh", "facet_bytes")
                    && line.contains("without the start checks")
            },
            "{line}"
        );
        let flag = flags.join(" ");
        // one KiB under the reckoning: refused before it starts, by name
        let under = need.div_ceil(1024) - 1;
        let out = d.join(format!("under{}", flags.len()));
        let (code, o, e) = involve(&mut under_ulimit_v(
            under,
            &format!("run '{}' --out '{}' {flag}", sc.display(), out.display()),
        ));
        let want = format!(
            "involve run: {}: refused: the process's address space is limited and the run \
             would need more: address space ",
            sc.display()
        );
        assert_eq!(code, Some(2), "{flag}: {e}");
        assert!(e.starts_with(&want), "{flag}: {e}");
        assert!(
            e.contains("against the limit ")
                && e.contains(&format!("({} B, ulimit -v)", under * 1024)),
            "{flag}: {e}"
        );
        assert!(e.contains(&format!("the floor {floor} B")), "{e}");
        assert_eq!(o, "");
        assert!(!out.exists(), "a refused run made its folder");
        if checks {
            assert!(e.contains("or run with --no-check"), "{e}");
            let (code, _, e) = involve(&mut under_ulimit_v(
                under,
                &format!("check '{}'", sc.display()),
            ));
            assert_eq!(code, Some(2), "check: {e}");
            assert!(
                e.starts_with(&format!(
                    "involve check: {}: refused: the process's address space",
                    sc.display()
                )),
                "{e}"
            );
        } else {
            // under what the run needs without the checks, the same run with them is
            // refused and --no-check is not offered: it would not fit either (1.26.0)
            let (code, _, e) = involve(&mut under_ulimit_v(
                under,
                &format!("run '{}' --out '{}'", sc.display(), out.display()),
            ));
            assert_eq!(code, Some(2), "{e}");
            assert!(
                e.contains("refused: the process's address space") && !e.contains("--no-check"),
                "{e}"
            );
        }
        // at the reckoning: it runs
        let at = need.div_ceil(1024);
        let out = d.join(format!("at{}", flags.len()));
        let (code, _, e) = involve(&mut under_ulimit_v(
            at,
            &format!("run '{}' --out '{}' {flag}", sc.display(), out.display()),
        ));
        assert_eq!(code, Some(0), "{flag} at {at} KiB: {e}");
        assert_eq!(names(&out), run_files("scene.isim"));
        // the reckoning's three terms named, each with its count (1.26.0: the samples'
        // term, most of the total with the checks, was once named only after the outcome)
        println!(
            "{n} facets{}: reckoned {need} B = the floor {floor} B + {n} facets x {per} B + {}: \
             ulimit -v {under} KiB refused 2 by name{}, {at} KiB ran 0",
            if checks {
                ", with the start checks"
            } else {
                ", --no-check"
            },
            if checks {
                format!("the largest guide's {samples} samples x {per_sample} B")
            } else {
                "no guide's samples (no checks judge one)".to_string()
            },
            if checks {
                " (--no-check offered)"
            } else {
                " (a run with the checks there: --no-check not offered)"
            }
        );
    }
}

/// A small mesh under a large guide (a case found in 1.26.0, Linux):
/// `tests/golden/T1/stop` with a cylinder guide of radius 0.15 m
/// over -0.5 to 0.5 m added, off its meshes (24 facets), 10,481,905 samples (under
/// `start.guide_samples_most`).  Counted by its facets alone the reckoning
/// was 154 MB, and `involve check` aborted (134) under `ulimit -v 400000`;
/// the guide's samples are now counted at `start.guide_sample_address`,
/// so one KiB under the reckoning it is refused by name before any mesh is
/// read (2, offering `--no-check`), and at it the checks judge the guide to
/// the end and refuse it for being off its mesh (2, `guide_off_mesh`):
/// never 134.
#[cfg(target_os = "linux")]
#[test]
fn a_large_guide_on_a_small_mesh_is_reckoned_by_its_samples() {
    let Some(()) = full_tier_only() else {
        return;
    };
    let d = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "al12-samples");
    for f in ["scene.json", "A.stl", "B.stl"] {
        let from = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR"))
            .join("T1/stop")
            .join(f);
        if from.exists() {
            std::fs::copy(&from, d.join(f)).unwrap();
        }
    }
    let text = std::fs::read_to_string(d.join("scene.json")).unwrap();
    let guide = r#"{"kind": "cylinder", "name": "big", "point": [0, 0, 0], "axis": [0, 0, 1], "ref": [1, 0, 0], "radius": 0.15, "z0": -0.5, "z1": 0.5}"#;
    // T1/stop's first body's guides: the face `land`, then the cylinder
    let text = text.replacen("\"guides\": [", &format!("\"guides\": [{guide}, "), 1);
    let sc = d.join("big.json");
    std::fs::write(&sc, text).unwrap();
    // the reckoning as the refusal states it, under a limit far below it (the binary starts)
    let probe = 1 << 18;
    let (code, _, e) = involve(&mut under_ulimit_v(
        probe,
        &format!("check '{}'", sc.display()),
    ));
    assert_eq!(code, Some(2), "{e}");
    let r = Reckoning::read(&e);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the keys are whole numbers far below 2^53, exact in f64"
    )]
    let key = |section: &str, k: &str| limit_key(section, k) as u64;
    assert_eq!(r.samples, 10_481_905, "{}", r.line);
    assert!(
        r.samples <= key("start", "guide_samples_most"),
        "{}",
        r.line
    );
    assert_eq!(
        r.per_sample,
        key("start", "guide_sample_address"),
        "{}",
        r.line
    );
    assert_eq!(r.floor, key("run", "address_floor"), "{}", r.line);
    let under = r.need.div_ceil(1024) - 1;
    let (code, o, e) = involve(&mut under_ulimit_v(
        under,
        &format!("check '{}'", sc.display()),
    ));
    assert_eq!(code, Some(2), "{e}");
    assert!(
        e.starts_with(&format!(
            "involve check: {}: refused: the process's address space is limited",
            sc.display()
        )) && e.contains("or run with --no-check"),
        "{e}"
    );
    assert_eq!(o, "");
    let at = r.need.div_ceil(1024);
    let (code, o, e) = involve(&mut under_ulimit_v(
        at,
        &format!("check '{}'", sc.display()),
    ));
    assert_eq!(code, Some(2), "{o}{e}");
    assert!(
        format!("{o}{e}").contains("guide_off_mesh: ")
            && format!("{o}{e}").contains("samples=10481905")
            && !e.contains("address space is limited"),
        "{o}{e}"
    );
    println!(
        "a guide of {} samples on {} facets: reckoned {} B ({} B a sample): ulimit -v {under} KiB \
         refused 2 by name, {at} KiB judged to the end (2, guide_off_mesh)",
        r.samples, r.facets, r.need, r.per_sample
    );
}

/// Which bound [`at_bounds`] sets one past its most (the scene is then
/// refused, 65, naming it), or none.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Past {
    None,
    Chain,
    Pins,
    LawRows,
    ForceRows,
    Guide,
}

/// A limit's most, as a count.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the count limits' bounds are small whole numbers, exact in f64"
)]
fn most(l: &involve_scene::validate::Limit) -> usize {
    l.hi as usize
}

/// The scene at the format's bounds (1.26.0's third drill): every count
/// and size limit at its most at once, each bound from its constant.
///
/// - `CHAIN`: a serial chain of hinges, the last body `CHAIN` parents deep;
/// - `PINS`: that many four-bars (`docs/examples/15-linkage`'s, side by
///   side), each closed by a pin;
/// - `LAW_ROWS`: a law between the chain's first two links whose table has
///   that many rows (its floor far below, so it never acts);
/// - `FORCE_TABLE_ROWS`: a magnet on the chain's last link read from a table
///   of that many rows;
/// - `GUIDE`: a cylinder guide on a fixed body's mesh whose every field
///   `GUIDE` bounds is at its most (`GUIDE.hi`, either sign): its point,
///   axis, reference, angles, radius and axial range.  At the default
///   spacing it asks for some 10^14 samples, which the start checks refuse
///   by name with the count and `start.guide_samples_most` (65) before a
///   sample is made: before that bound on the product of the
///   directions' counts (1.26.0, `start.guide_samples_most`),
///   `involve check` was killed by the host (143), or aborted (134) under
///   `ulimit -v`;
/// - `faces_most`: `big` names meshes for bodies of their own (the caller
///   writes them at `faces_most` facets).
///
/// `past` sets one of them one past its most.
fn at_bounds(mesh: &std::path::Path, big: &[std::path::PathBuf], past: Past) -> String {
    use involve_scene::validate::{CHAIN, FORCE_TABLE_ROWS, GUIDE, LAW_ROWS, PINS};
    let one = |p: Past| usize::from(past == p);
    let depth = most(&CHAIN) + one(Past::Chain);
    let loops = most(&PINS) + one(Past::Pins);
    let law_rows = most(&LAW_ROWS) + one(Past::LawRows);
    let force_rows = most(&FORCE_TABLE_ROWS) + one(Past::ForceRows);
    let g = if past == Past::Guide {
        GUIDE.hi * (1.0 + 1e-9)
    } else {
        GUIDE.hi
    };
    let inertia = "[[1e-6, 0, 0], [0, 1e-6, 0], [0, 0, 1e-6]]";
    let mut bodies = vec![r#"{"name": "Frame", "kind": "fixed"}"#.to_string()];
    // the chain: Link1 on the world, each next on the last, `depth` parents above the last
    for k in 0..=depth {
        let parent = if k == 0 {
            String::new()
        } else {
            format!(r#", "parent": "Link{k}""#)
        };
        bodies.push(format!(
            r#"{{"name": "Link{}", "kind": "hinge"{parent}, "position": [0, 0, {}], "axis": [0, 1, 0], "mass": 0.1, "com": [0.03, 0, -0.1], "inertia": {inertia}}}"#,
            k + 1,
            -0.1 * f64::from(u32::try_from(k).unwrap())
        ));
    }
    // the four-bars (15-linkage's, along y)
    let mut pins = Vec::new();
    for k in 0..loops {
        let y = 0.5 + 0.2 * f64::from(u32::try_from(k).unwrap());
        bodies.push(format!(
            r#"{{"name": "Crank{k}", "kind": "hinge", "position": [0, {y}, 0], "axis": [0, 0, 1], "mass": 0.01, "com": [0.015, 0, 0], "inertia": {inertia}}}"#
        ));
        bodies.push(format!(
            r#"{{"name": "Coupler{k}", "kind": "hinge", "parent": "Crank{k}", "position": [0.03, {y}, 0], "axis": [0, 0, 1], "mass": 0.02, "com": [0.03357142857142857, 0.02996596709057576, 0], "inertia": [[1.35e-5, 0, 0], [0, 1.35e-5, 0], [0, 0, 1.35e-5]]}}"#
        ));
        bodies.push(format!(
            r#"{{"name": "Rocker{k}", "kind": "hinge", "position": [0.1, {y}, 0], "axis": [0, 0, 1], "mass": 0.015, "com": [-0.0014285714285714284, 0.02996596709057576, 0], "inertia": [[4.5e-6, 0, 0], [0, 4.5e-6, 0], [0, 0, 4.5e-6]]}}"#
        ));
        pins.push(format!(
            r#"{{"name": "pin{k}", "body_a": "Coupler{k}", "point_a": [0.06714285714285714, 0.05993193418115152, 0], "body_b": "Rocker{k}", "point_b": [-0.002857142857142857, 0.05993193418115152, 0], "axis": [0, 0, 1]}}"#
        ));
    }
    bodies.push(format!(
        r#"{{"name": "Post", "kind": "fixed", "mesh": {:?}, "position": [2, 0, 0], "guides": [{{"kind": "cylinder", "name": "far", "point": [{g}, {}, {g}], "axis": [0, 0, {g}], "ref": [{g}, 0, 0], "radius": {g}, "z0": {}, "z1": {g}, "a0": {}, "a1": {g}}}]}}"#,
        mesh.display().to_string(),
        -g,
        -g,
        -g
    ));
    for (k, m) in big.iter().enumerate() {
        bodies.push(format!(
            r#"{{"name": "Big{k}", "kind": "fixed", "mesh": {:?}}}"#,
            m.display().to_string()
        ));
    }
    let rows = |n: usize, row: &dyn Fn(f64) -> String| -> String {
        let last = f64::from(u32::try_from(n - 1).unwrap());
        (0..n)
            .map(|i| row(f64::from(u32::try_from(i).unwrap()) / last))
            .collect::<Vec<_>>()
            .join(", ")
    };
    // q_a over a little more than a turn either way, the floor 3 rad below
    let profile = rows(law_rows, &|x| format!("[{}, -3]", -3.2 + 6.4 * x));
    // the gap from 0 by 1 mm a row, the pull falling straight to 0 at the last
    let last_gap = 1e-3 * f64::from(u32::try_from(force_rows - 1).unwrap());
    let table = rows(force_rows, &|x| format!("[{}, {}]", last_gap * x, 1.0 - x));
    format!(
        r#"{{
 "involve_scene": 19,
 "mesh_deflection": 1e-6,
 "bodies": [{}],
 "cords": [{{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05, "nodes": [{{"type": "end", "body": "Frame", "point": [0.5, -0.1, 0.1]}}, {{"type": "end", "body": "Frame", "point": [0.5, 0.1, 0.1]}}]}}],
 "pins": [{}],
 "laws": [{{"name": "floor", "body_a": "Link1", "body_b": "Link2", "sense": ">=", "profile": [{profile}]}}],
 "forces": [{{"kind": "magnet", "name": "catch", "body_a": "Link{}", "point_a": [0, 0, -0.1], "point_b": [0, 0, -1.75], "table": [{table}]}}],
 "scenario": {{"gravity": [0, 0, -9.81], "duration": 0.03, "output_rate": 100}}
}}
"#,
        bodies.join(",\n  "),
        pins.join(", "),
        depth + 1
    )
}

/// A binary STL of `n` facets at `p` as a sparse file (its records never
/// written: zeros), sized by the mesh cap from its header and length alone.
fn sparse_stl(p: &std::path::Path, n: usize) {
    let f = std::fs::File::create(p).unwrap();
    let n64 = u64::try_from(n).unwrap();
    f.set_len(84 + 50 * n64).unwrap();
    let mut head = vec![0u8; 84];
    head[80..84].copy_from_slice(&u32::try_from(n).unwrap().to_le_bytes());
    let mut f = std::fs::OpenOptions::new().write(true).open(p).unwrap();
    f.write_all(&head).unwrap();
}

/// The scene at the format's bounds (1.26.0's third drill, [`at_bounds`]):
/// read, checked and run, or refused by name, never 70, 101 or 134.
///
/// - At its bounds it is read; `check`, `run --dry-run` and `run` refuse it
///   (65), the start checks naming the guide `far`'s path, its count of
///   samples and the cap `start.guide_samples_most`, nothing written;
///   `run --no-check` runs it to its end (0), its four files written.
/// - One past any one bound, it is refused (65) naming that bound, so the
///   scene is at each most, not under it.
/// - With two meshes of `faces_most` facets each beside it, every command
///   refuses it before reading a mesh (2), naming `mesh.memory_most` (one
///   such mesh is under the cap; read and checked it took 197 s and 5.9 GB
///   on the development machine, and was refused by name, 2: measured
///   once in 1.26.0, and no test pays for it).
#[test]
fn a_scene_at_every_bound_at_once_is_run_or_refused_by_name() {
    use involve_scene::validate::{CHAIN, FORCE_TABLE_ROWS, GUIDE, LAW_ROWS, PINS};
    let Some(()) = full_tier_only() else {
        return;
    };
    let d = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "al12-bounds");
    let mesh = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/stop/A.stl");
    let sc = d.join("bounds.json");
    std::fs::write(&sc, at_bounds(&mesh, &[], Past::None)).unwrap();
    // the guide at GUIDE's every bound: refused by name with its count and the cap (65)
    // the cap as `involve limits --json` states it (this crate does not link the monitors)
    let most = limit_key("start", "guide_samples_most");
    let cap =
        format!("samples in all (more than {most}, involve limits: start.guide_samples_most)");
    let named = |e: &str| {
        assert!(
            e.contains("bodies[") && e.contains("(Post).guides[0](far)") && e.contains(&cap),
            "{e}"
        );
    };
    let (code, out, e) = involve(&mut bin(&[&"check", &sc]));
    assert_eq!(code, Some(65), "{out}{e}");
    named(&format!("{out}{e}"));
    let (code, _, e) = involve(&mut bin(&[&"run", &sc, &"--dry-run"]));
    assert_eq!(code, Some(65), "{e}");
    named(&e);
    let out = d.join("checked");
    let (code, _, e) = involve(bin(&[&"run", &sc, &"--out", &out]).stdout(Stdio::null()));
    assert_eq!(code, Some(65), "{e}");
    named(&e);
    // refused as the scene's data before a step: no file under the folder
    assert!(!out.exists() || names(&out).is_empty(), "{:?}", names(&out));
    let first = e.lines().next().unwrap_or_default().to_string();
    println!("{first}");
    let out = d.join("run");
    let (code, _, e) =
        involve(bin(&[&"run", &sc, &"--out", &out, &"--no-check"]).stdout(Stdio::null()));
    assert_eq!(code, Some(0), "{e}");
    assert_eq!(names(&out), run_files("bounds.isim"));
    println!(
        "at the bounds (CHAIN {}, PINS {}, LAW_ROWS {}, FORCE_TABLE_ROWS {}, GUIDE {} in every \
         field): check, run --dry-run and run 65 by name (the guide's samples past the cap), run \
         --no-check 0",
        CHAIN.hi, PINS.hi, LAW_ROWS.hi, FORCE_TABLE_ROWS.hi, GUIDE.hi
    );

    // one past each: refused by the reader, naming the bound
    for (p, l) in [
        (Past::Chain, &CHAIN),
        (Past::Pins, &PINS),
        (Past::LawRows, &LAW_ROWS),
        (Past::ForceRows, &FORCE_TABLE_ROWS),
        (Past::Guide, &GUIDE),
    ] {
        let f = d.join(format!("past-{p:?}.json"));
        std::fs::write(&f, at_bounds(&mesh, &[], p)).unwrap();
        for cmd in ["check", "run"] {
            let mut args: Vec<&dyn AsRef<std::ffi::OsStr>> = vec![&cmd, &f];
            if cmd == "run" {
                args.push(&"--dry-run");
            }
            let (code, _, e) = involve(&mut bin(&args));
            assert_eq!(code, Some(65), "{cmd} one past {p:?}: {e}");
            assert!(
                e.contains(l.what),
                "{cmd} one past {p:?} does not name {:?}: {e}",
                l.what
            );
        }
    }

    // two meshes at faces_most: past the mesh cap, refused before either is read
    let most_faces = involve_scene::stl::MAX_FACES;
    let big: Vec<std::path::PathBuf> = (0..2).map(|k| d.join(format!("big{k}.stl"))).collect();
    for b in &big {
        sparse_stl(b, most_faces);
    }
    let f = d.join("big.json");
    std::fs::write(&f, at_bounds(&mesh, &big, Past::None)).unwrap();
    let out = d.join("big");
    for args in [
        vec![&"check" as &dyn AsRef<std::ffi::OsStr>, &f],
        vec![&"run", &f, &"--dry-run"],
        vec![&"run", &f, &"--out", &out],
    ] {
        let (code, o, e) = involve(&mut bin(&args));
        assert_eq!(code, Some(2), "{e}");
        assert!(
            e.contains("refused: its meshes would take more than the cap")
                && e.contains("involve limits: mesh.memory_most"),
            "{e}"
        );
        assert_eq!(o, "");
    }
    assert!(!out.exists());
    println!(
        "with two meshes of {most_faces} facets: check, run --dry-run and run refused 2 by the mesh cap"
    );
}
