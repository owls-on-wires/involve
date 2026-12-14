//! The performance budgets (rung V.6, 1.0.0; `tests/budgets.toml` holds
//! each baseline with its date and commit): valgrind's instruction count of
//! `involve run` on r4's stroke and mk2's cycle (R.8's counts, +5 % fails),
//! the release binary's size (+10 % fails), and the time from starting
//! `involve serve` to the first frame chunk of the mk2 cycle (0.2 s fails,
//! the least of three runs).
//!
//! Only with the `budgets` feature, the release profile and `valgrind` on
//! `PATH`; each missing is a failure naming it, never a skip.  The scenes
//! are the golden runs' (`tests/golden/`, committed from rung C.3; the
//! reference set before):
//!
//! ```text
//! cargo test --release -p involve --features budgets --test budgets
//! ```
//!
//! An instruction count, unlike a CPU time, does not depend on what else
//! the machine is doing, so it is the regression measure; the CPU time is
//! printed beside it.  Each test prints its numbers whether it passes or
//! not (`--nocapture` shows them).

#![cfg(feature = "budgets")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use involve_scene::json::{DumpOptions, Json, dumps, loads};

/// The binary measured: the one Cargo built for this test (the release
/// profile under `cargo test --release`).
const BIN: &str = env!("CARGO_BIN_EXE_involve");

/// The measurements one at a time: the startup's wall time must not share
/// the machine with three valgrinds of this same test binary.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// A value of `budgets.toml`: the subset of TOML the file uses.
#[derive(Debug, Clone)]
enum Value {
    Num(f64),
    Str(String),
}

/// `tests/budgets.toml` as `section -> key -> value`.  The parser takes
/// `[a.b]` headers, `key = value` lines (a number or a `"string"` without
/// escapes) and `#` comment lines, and refuses anything else by line, so a
/// budget written in TOML the parser does not read is never silently lost.
fn budgets() -> BTreeMap<String, BTreeMap<String, Value>> {
    let path = involve_testkit::repo_root().join("tests/budgets.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut out: BTreeMap<String, BTreeMap<String, Value>> = BTreeMap::new();
    let mut section: Option<String> = None;
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        let at = || format!("{}:{}: {raw:?}", path.display(), i + 1);
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
            assert!(
                !name.is_empty() && !out.contains_key(name),
                "{}: an empty or repeated section",
                at()
            );
            out.insert(name.to_string(), BTreeMap::new());
            section = Some(name.to_string());
            continue;
        }
        let (key, val) = line
            .split_once('=')
            .unwrap_or_else(|| panic!("{}: not `key = value`", at()));
        let (key, val) = (key.trim(), val.trim());
        let value = if let Some(inner) = val.strip_prefix('"').and_then(|r| r.strip_suffix('"')) {
            assert!(
                !inner.contains(['"', '\\']),
                "{}: a string with an escape",
                at()
            );
            Value::Str(inner.to_string())
        } else {
            Value::Num(
                val.parse::<f64>()
                    .ok()
                    .filter(|x| x.is_finite())
                    .unwrap_or_else(|| panic!("{}: not a number or a plain string", at())),
            )
        };
        let sec = section
            .as_ref()
            .unwrap_or_else(|| panic!("{}: a key before any section", at()));
        let prev = out.get_mut(sec).unwrap().insert(key.to_string(), value);
        assert!(prev.is_none(), "{}: a repeated key", at());
    }
    out
}

/// A number of a budget's section.
fn num(b: &BTreeMap<String, Value>, k: &str) -> f64 {
    match b.get(k) {
        Some(Value::Num(x)) => *x,
        other => panic!("budgets.toml: {k} should be a number, found {other:?}"),
    }
}

/// A string of a budget's section.
fn st<'a>(b: &'a BTreeMap<String, Value>, k: &str) -> &'a str {
    match b.get(k) {
        Some(Value::Str(s)) => s,
        other => panic!("budgets.toml: {k} should be a string, found {other:?}"),
    }
}

/// The budgets measure the release binary: a build with debug assertions
/// fails, naming the command (a budget that silently measured the dev
/// profile would be meaningless either way).
#[cfg(debug_assertions)]
fn release_profile() {
    panic!(
        "the budgets measure the release binary: cargo test --release -p involve --features \
         budgets --test budgets"
    );
}

/// The release profile: nothing to refuse.
#[cfg(not(debug_assertions))]
fn release_profile() {}

/// The preconditions every budget shares: the release profile, and the
/// golden runs' scenes and meshes (`tests/golden/`, committed; rung C.3,
/// where they were the reference set's).  A failure, not a skip: a budget
/// that silently skipped would pass every regression.
fn reference_root() -> PathBuf {
    release_profile();
    let root = involve_golden::golden_dir();
    assert!(
        root.join("T1").is_dir(),
        "the budgets need the golden scenes at {}: its scenes are measured",
        root.display()
    );
    root
}

/// A fresh scratch folder for this process.
fn scratch(name: &str) -> PathBuf {
    involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name)
}

/// The scene a budget runs: the golden run's own file, or a copy with its
/// scenario's `duration` replaced, written beside a link to its meshes
/// (the scene names them `../meshes/...`).
fn scene_for(root: &Path, rel: &str, duration: f64, work: &Path) -> PathBuf {
    let src = root.join(rel);
    if duration == 0.0 {
        return src;
    }
    let text = std::fs::read_to_string(&src).unwrap();
    let mut scene = loads(&text).unwrap();
    let Json::Object(top) = &mut scene else {
        panic!("{}: not an object", src.display())
    };
    let (_, scenario) = top
        .iter_mut()
        .find(|(k, _)| k == "scenario")
        .unwrap_or_else(|| panic!("{}: no scenario", src.display()));
    let Json::Object(sc) = scenario else {
        panic!("{}: scenario not an object", src.display())
    };
    let (_, d) = sc
        .iter_mut()
        .find(|(k, _)| k == "duration")
        .unwrap_or_else(|| panic!("{}: no scenario.duration", src.display()));
    *d = Json::Float(duration);
    let meshes = src.parent().unwrap().parent().unwrap().join("meshes");
    std::os::unix::fs::symlink(&meshes, work.join("meshes")).unwrap();
    let dir = work.join("scene");
    std::fs::create_dir_all(&dir).unwrap();
    let out = dir.join("scene.json");
    std::fs::write(&out, dumps(&scene, &DumpOptions::scene())).unwrap();
    out
}

/// valgrind's `Collected` count of one `involve run`, and the run's own
/// summary line for the record.
fn callgrind(scene: &Path, flags: &str, work: &Path) -> u64 {
    let mut c = Command::new("valgrind");
    let mut file = std::ffi::OsString::from("--callgrind-out-file=");
    file.push(work.join("callgrind.out"));
    c.arg("--tool=callgrind")
        .arg(file)
        .arg(BIN)
        .arg("run")
        .arg(scene)
        .args(flags.split_whitespace())
        .arg("--out")
        .arg(work.join("out"));
    let out = c.output().unwrap_or_else(|e| {
        panic!("valgrind: {e} (the budgets need valgrind on PATH: nix-shell -p valgrind)")
    });
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "involve run {} {flags} under callgrind: {:?}\n{err}",
        scene.display(),
        out.status
    );
    err.lines()
        .find_map(|l| l.split("Collected : ").nth(1))
        .and_then(|n| n.trim().parse().ok())
        .unwrap_or_else(|| panic!("no `Collected :` line in callgrind's output:\n{err}"))
}

#[test]
fn instruction_counts_within_their_budgets() {
    let root = reference_root();
    let all = budgets();
    let _one = ONE_AT_A_TIME
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    // the counts do not depend on load, so the runs go side by side
    let runs: Vec<_> = all
        .iter()
        .filter_map(|(name, b)| {
            name.strip_prefix("instructions.")
                .map(|n| (n.to_string(), b))
        })
        // the runs' budgets: a scene each (`guides_largest` is a mesh's,
        // `guides_instructions_within_their_budget` below)
        .filter(|(_, b)| b.contains_key("scene"))
        .map(|(name, b)| {
            let work = scratch(&format!("budget-{name}"));
            let scene = scene_for(&root, st(b, "scene"), num(b, "duration"), &work);
            let flags = st(b, "flags").to_string();
            // R.8's definition is the run's cost: the folder run's pack of
            // DIR/NAME.isim (rung AG.2; 19 % of a budget at AG.0) is not
            // counted, so every instruction budget passes --no-pack
            assert!(
                flags.split_whitespace().any(|f| f == "--no-pack"),
                "budgets.toml: {name}'s flags {flags:?} lack --no-pack (rung AG.2)"
            );
            let h = std::thread::spawn(move || callgrind(&scene, &flags, &work));
            (name, b, h)
        })
        .collect();
    assert!(runs.len() >= 2, "budgets.toml: no instruction budgets");
    let mut over = Vec::new();
    for (name, b, h) in runs {
        let n = h.join().unwrap();
        let base = num(b, "baseline");
        let limit = base * (1.0 + num(b, "fail_over"));
        #[expect(
            clippy::cast_precision_loss,
            reason = "an instruction count below 2^53 is exact in f64; these are ~1e10"
        )]
        let nf = n as f64;
        let line = format!(
            "{name}: {n} instructions, {:+.2} % on the baseline {base:.4e} ({} {}), limit {limit:.4e}",
            (nf / base - 1.0) * 100.0,
            st(b, "baseline_date"),
            st(b, "baseline_commit"),
        );
        println!("budget: {line}");
        if nf > limit {
            over.push(line);
        }
    }
    assert!(over.is_empty(), "over budget:\n{}", over.join("\n"));
}

/// `involve guides` on the largest mesh of the reference set under
/// callgrind (rung AK.4 of 1.25.0, the owner's Q2 (b)): its `Collected`
/// count within `fail_over` of the baseline, and under Q2's bound, four
/// times `involve check`'s cost of reading that mesh with one guide (the
/// plan's measurement, `check_one_guide` times `bound_factor`); the
/// mesh's facet count held to the one measured, so a changed reference
/// set is said rather than measured against the wrong baseline.  Wall time
/// is printed, not budgeted (the batch's decision: nothing depends on
/// it; `tests/runtimes.csv` records it).
#[test]
fn guides_instructions_within_their_budget() {
    release_profile();
    let all = budgets();
    let b = all
        .get("instructions.guides_largest")
        .expect("budgets.toml: no [instructions.guides_largest]");
    let mesh = involve_testkit::reference_dir().join(st(b, "mesh"));
    let bytes = std::fs::read(&mesh).unwrap_or_else(|e| {
        panic!(
            "{}: {e} (the budget is measured on the reference set's largest mesh: \
             tools/fetch_reference.sh, README.md 'The reference set')",
            mesh.display()
        )
    });
    let facets = bytes
        .get(80..84)
        .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .unwrap_or_default();
    // a count below 2^32, exact in f64: equal or not the same mesh
    assert!(
        (f64::from(facets) - num(b, "facets")).abs() < 0.5,
        "{}: {facets} facets, not the mesh the baseline measured",
        mesh.display()
    );
    let _one = ONE_AT_A_TIME
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let work = scratch("budget-guides");
    let mut c = Command::new("valgrind");
    let mut file = std::ffi::OsString::from("--callgrind-out-file=");
    file.push(work.join("callgrind.out"));
    c.arg("--tool=callgrind")
        .arg(file)
        .arg(BIN)
        .arg("guides")
        .arg(&mesh)
        .args(st(b, "flags").split_whitespace())
        .stdout(Stdio::null());
    let started = Instant::now();
    let out = c.output().unwrap_or_else(|e| {
        panic!("valgrind: {e} (the budgets need valgrind on PATH: nix-shell -p valgrind)")
    });
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "involve guides {} under callgrind: {:?}\n{err}",
        mesh.display(),
        out.status
    );
    let n: u64 = err
        .lines()
        .find_map(|l| l.split("Collected : ").nth(1))
        .and_then(|n| n.trim().parse().ok())
        .unwrap_or_else(|| panic!("no `Collected :` line in callgrind's output:\n{err}"));
    let base = num(b, "baseline");
    let limit = base * (1.0 + num(b, "fail_over"));
    let bound = num(b, "check_one_guide") * num(b, "bound_factor");
    #[expect(
        clippy::cast_precision_loss,
        reason = "an instruction count below 2^53 is exact in f64; this is ~1e10"
    )]
    let nf = n as f64;
    println!(
        "budget: guides_largest: {n} instructions, {:+.2} % on the baseline {base:.4e} ({} {}), \
         limit {limit:.4e}, Q2's bound {bound:.4e} ({:.1} % of it); {:.0} s under callgrind",
        (nf / base - 1.0) * 100.0,
        st(b, "baseline_date"),
        st(b, "baseline_commit"),
        100.0 * nf / bound,
        started.elapsed().as_secs_f64()
    );
    assert!(
        limit <= bound,
        "budgets.toml: guides_largest's limit {limit:.4e} is past Q2's bound {bound:.4e}"
    );
    assert!(
        nf <= limit,
        "guides_largest over budget: {n} against {limit:.4e}"
    );
    let _ = std::fs::remove_dir_all(&work);
}

/// A running `involve serve`, killed when dropped (a failed test leaves no
/// server behind).
struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// One `GET` over HTTP/1.0 (so the answer is never chunked): the status
/// and the body, read to the connection's end.
fn get(port: u16, target: &str) -> (u16, Vec<u8>) {
    let mut c = TcpStream::connect(("127.0.0.1", port)).unwrap();
    c.set_read_timeout(Some(Duration::from_secs(30))).unwrap();
    c.write_all(format!("GET {target} HTTP/1.0\r\nHost: x\r\n\r\n").as_bytes())
        .unwrap();
    let mut b = Vec::new();
    c.read_to_end(&mut b).unwrap();
    let at = b
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .unwrap_or_else(|| panic!("{target}: no head end"));
    let status = String::from_utf8_lossy(&b[9..12]).parse().unwrap();
    (status, b[at + 4..].to_vec())
}

/// A JSON answer.
fn json(port: u16, target: &str) -> Json {
    let (status, body) = get(port, target);
    assert_eq!(status, 200, "{target}: {}", String::from_utf8_lossy(&body));
    loads(std::str::from_utf8(&body).unwrap()).unwrap()
}

/// `%`-encodes a run id for a query.
fn quote(s: &str) -> String {
    s.bytes()
        .map(|c| {
            if c.is_ascii_alphanumeric() || b"-_.~".contains(&c) {
                (c as char).to_string()
            } else {
                format!("%{c:02X}")
            }
        })
        .collect()
}

/// One cold start: (spawn to the chunk's last byte, first request to it,
/// the chunk's frames and bytes).
fn first_chunk(root: &Path) -> (Duration, Duration, i64, usize) {
    let t0 = Instant::now();
    let mut child = Command::new(BIN)
        .args(["serve", "--port", "0", "--root"])
        .arg(root)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let _server = Server(child);
    let mut first = String::new();
    out.read_line(&mut first).unwrap();
    // "Involve UI: http://127.0.0.1:P/  (roots: ...)"
    let port: u16 = first
        .split("127.0.0.1:")
        .nth(1)
        .and_then(|r| r.split('/').next())
        .and_then(|p| p.parse().ok())
        .unwrap_or_else(|| panic!("no port in {first:?}"));
    let t1 = Instant::now();
    let runs = json(port, "/api/runs");
    let id = runs
        .get("runs")
        .and_then(|r| match r {
            Json::Array(a) => a.first(),
            _ => None,
        })
        .and_then(|r| r.get("id"))
        .and_then(Json::as_str)
        .unwrap_or_else(|| panic!("no run in /api/runs"))
        .to_string();
    let q = quote(&id);
    let run = json(port, &format!("/api/run?run={q}"));
    let n = match run.get("frames").and_then(|f| f.get("chunk_frames")) {
        Some(Json::Int(n)) => *n,
        other => panic!("/api/run: frames.chunk_frames {other:?}"),
    };
    let (status, chunk) = get(port, &format!("/api/frames?run={q}&start=0&count={n}"));
    let done = Instant::now();
    assert_eq!(status, 200);
    assert!(chunk.starts_with(b"IVF1"), "the first chunk is not IVF1");
    (done - t0, done - t1, n, chunk.len())
}

#[test]
fn startup_to_the_first_frame_within_its_budget() {
    let root = reference_root();
    let all = budgets();
    let b = &all["startup.mk2_cycle_first_chunk"];
    let _one = ONE_AT_A_TIME
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    // a root with the run alone and a link to its meshes, as R.8's bench;
    // the run's outputs written there by the binary first (rung C.3: the
    // reference set no longer holds L5's outputs)
    let work = scratch("budget-startup");
    let src = root.join(st(b, "run"));
    let run = work.join("viewer");
    std::fs::create_dir_all(&run).unwrap();
    std::fs::copy(src.join("scene.json"), run.join("scene.json")).unwrap();
    std::os::unix::fs::symlink(src.parent().unwrap().join("meshes"), work.join("meshes")).unwrap();
    let o = Command::new(BIN)
        .arg("run")
        .arg(run.join("scene.json"))
        .arg("--out")
        .arg(&run)
        // the folder run alone, as R.8's root held it: no NAME.isim beside
        // it for the index to list too (rung AG.2)
        .args(["--force", "-q", "--no-pack"])
        .output()
        .unwrap();
    assert!(
        o.status.success(),
        "{}: {}",
        st(b, "run"),
        String::from_utf8_lossy(&o.stderr)
    );
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "budgets.toml's run count is a small whole number"
    )]
    let runs = num(b, "runs") as usize;
    let mut best: Option<(Duration, Duration, i64, usize)> = None;
    for i in 0..runs {
        let r = first_chunk(&run);
        println!(
            "budget: startup run {}: {:.4} s from spawn, {:.4} s from the first request ({} frames, {} bytes)",
            i + 1,
            r.0.as_secs_f64(),
            r.1.as_secs_f64(),
            r.2,
            r.3
        );
        if best.is_none_or(|b| r.0 < b.0) {
            best = Some(r);
        }
    }
    let best = best.unwrap();
    let limit = num(b, "fail_at_s");
    println!(
        "budget: startup to the first chunk {:.4} s (the least of {runs}; R.8's {} s from the first \
         request, {} {}), limit {limit} s",
        best.0.as_secs_f64(),
        num(b, "baseline_s"),
        st(b, "baseline_date"),
        st(b, "baseline_commit"),
    );
    assert!(
        best.0.as_secs_f64() <= limit,
        "startup to the first chunk {:.4} s, over its budget of {limit} s",
        best.0.as_secs_f64()
    );
}
