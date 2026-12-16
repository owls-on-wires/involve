//! The performance budgets (rung V.6, 1.0.0; `tests/budgets.toml` holds
//! each baseline with its date and commit), every one a count, none a
//! clock (the owner, 2026-12-12; rung AL.2 turned the last wall-clock
//! budget, the startup's, into one):
//!
//! - `[instructions.*]`: valgrind's callgrind count of one `involve run`
//!   (or `involve guides` on a mesh), `fail_over` over the baseline fails;
//! - `[heap.*]` and `[allocations.*]` (rung AL.2): DHAT's bytes live at
//!   t-gmax and its total blocks for the same command as the
//!   `[instructions.*]` section of the same name;
//! - `[startup.*]` (rung AL.2, the owner's Q1 (a)): callgrind's count from
//!   `involve serve`'s start to the last byte of the first IVF1 chunk, and
//!   the bytes the server read by then (`/proc/PID/io`'s `rchar`, from a
//!   native start).
//!
//! `[scale.*]` (rung AL.4) is `scale.rs`'s stress test's, which reads it
//! itself; this file's parser checks its keys with the rest.
//!
//! Only with the `budgets` feature, the release profile and `valgrind` on
//! `PATH`; each missing is a failure naming it, never a skip.  The scenes
//! are committed (the golden runs', `tests/golden/`; a ladder case's):
//!
//! ```text
//! cargo test --release -p involve --features budgets --test budgets
//! ```
//!
//! Every measured process runs in a fixed layout (rung AL.2, AL.1's
//! verifier's note 1; [`Stage`]): an empty environment, from a folder of
//! one length on any host (`/tmp/ib` and ten digits) holding a copy of the
//! binary and links to the repository and the reference set, every path
//! it is given relative.  The count moves with the environment's bytes and
//! the paths' lengths (the stack's start and the buffers' alignment move
//! with them): up to 2.5 M instructions (0.04 %) on r4's stroke at AL.2,
//! where two stages of this layout agree within 2 k.
//! Each test prints its numbers whether it passes or not (`--nocapture`
//! shows them), and the wall time beside them, never held.

#![cfg(feature = "budgets")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use involve_scene::json::{DumpOptions, Json, dumps, loads};

/// The binary measured: the one Cargo built for this test (the release
/// profile under `cargo test --release`).
const BIN: &str = env!("CARGO_BIN_EXE_involve");

/// A value of `budgets.toml`: the subset of TOML the file uses.
#[derive(Debug, Clone, PartialEq)]
enum Value {
    Num(f64),
    Str(String),
}

/// One `[kind.name]` section: its header's line (1-based) and its keys.
#[derive(Debug, Clone)]
struct Section {
    line: usize,
    keys: BTreeMap<String, Value>,
}

/// `tests/budgets.toml` as `kind.name -> section`.
type Budgets = BTreeMap<String, Section>;

/// The keys a section kind takes (rung AL.2): `(kind, required, optional)`.
/// A key outside both is refused by its line, as a misspelt baseline would
/// otherwise be read as absent and its budget never held; a section kind
/// outside the list is refused by its header's.  `[steps.*]` is
/// `invariants.rs`'s (it reads `[steps.invariants]` itself), listed so the
/// file is checked whole here.
const SCHEMA: &[(&str, &[&str], &[&str])] = &[
    (
        "instructions",
        &[
            "flags",
            "baseline",
            "baseline_date",
            "baseline_commit",
            "fail_over",
        ],
        // a run's: scene, duration; the previous baseline's record
        // (measured_v6, previous_baseline); guides': mesh, facets and
        // Q2's bound (check_one_guide x bound_factor)
        &[
            "scene",
            "duration",
            "mesh",
            "facets",
            "check_one_guide",
            "bound_factor",
            "measured_v6",
            "previous_baseline",
        ],
    ),
    (
        "heap",
        &["baseline", "baseline_date", "baseline_commit", "fail_over"],
        &[],
    ),
    (
        "allocations",
        &["baseline", "baseline_date", "baseline_commit", "fail_over"],
        &[],
    ),
    (
        "startup",
        &[
            "run",
            "baseline",
            "baseline_bytes_read",
            "baseline_date",
            "baseline_commit",
            "fail_over",
        ],
        &[],
    ),
    // `[scale.*]` is `scale.rs`'s (rung AL.4: the scale ladder's stress
    // test reads it itself), listed so the file is checked whole here
    (
        "scale",
        &[
            "n",
            "frames",
            "instructions",
            "heap",
            "cpu",
            "baseline_date",
            "baseline_commit",
            "fail_over",
        ],
        &[],
    ),
    (
        "steps",
        &[
            "nominal_steps",
            "measured_steps",
            "measured_date",
            "fail_at_steps",
        ],
        &[],
    ),
];

/// Parses `budgets.toml`'s text (`path` names it in a refusal).  The
/// parser takes `[kind.name]` headers, `key = value` lines (a number or a
/// `"string"` without escapes) and `#` comment lines; anything else, a key
/// [`SCHEMA`] does not give the section's kind, or a section without one
/// of its kind's required keys, is refused by line, so a budget written in
/// a form the test does not read is never silently lost.
fn parse(text: &str, path: &str) -> Result<Budgets, String> {
    let mut out = Budgets::new();
    let mut section: Option<(String, &[&str], &[&str])> = None;
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        let at = format!("{path}:{}: {raw:?}", i + 1);
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
            if name.is_empty() || out.contains_key(name) {
                return Err(format!("{at}: an empty or repeated section"));
            }
            let kind = name.split_once('.').map_or("", |(k, _)| k);
            let Some(&(_, req, opt)) = SCHEMA.iter().find(|(k, _, _)| *k == kind) else {
                return Err(format!(
                    "{at}: an unknown section kind {kind:?} (the kinds: {})",
                    SCHEMA.iter().map(|s| s.0).collect::<Vec<_>>().join(", ")
                ));
            };
            out.insert(
                name.to_string(),
                Section {
                    line: i + 1,
                    keys: BTreeMap::new(),
                },
            );
            section = Some((name.to_string(), req, opt));
            continue;
        }
        let Some((key, val)) = line.split_once('=') else {
            return Err(format!("{at}: not `key = value`"));
        };
        let (key, val) = (key.trim(), val.trim());
        let value = if let Some(inner) = val.strip_prefix('"').and_then(|r| r.strip_suffix('"')) {
            if inner.contains(['"', '\\']) {
                return Err(format!("{at}: a string with an escape"));
            }
            Value::Str(inner.to_string())
        } else {
            match val.parse::<f64>().ok().filter(|x| x.is_finite()) {
                Some(x) => Value::Num(x),
                None => return Err(format!("{at}: not a number or a plain string")),
            }
        };
        let Some((sec, req, opt)) = &section else {
            return Err(format!("{at}: a key before any section"));
        };
        if !req.contains(&key) && !opt.contains(&key) {
            return Err(format!(
                "{at}: an unknown key {key:?} in [{sec}] (its kind takes {})",
                req.iter()
                    .chain(opt.iter())
                    .copied()
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        let keys = &mut out
            .get_mut(sec)
            .ok_or_else(|| format!("{at}: lost section"))?
            .keys;
        if keys.insert(key.to_string(), value).is_some() {
            return Err(format!("{at}: a repeated key"));
        }
    }
    for (name, s) in &out {
        let kind = name.split_once('.').map_or("", |(k, _)| k);
        if let Some((_, req, _)) = SCHEMA.iter().find(|(k, _, _)| *k == kind)
            && let Some(missing) = req.iter().find(|k| !s.keys.contains_key(**k))
        {
            return Err(format!(
                "{path}:{}: [{name}] lacks its key {missing:?}",
                s.line
            ));
        }
    }
    Ok(out)
}

/// `tests/budgets.toml`, parsed; a refusal fails the test with its line.
fn budgets() -> Budgets {
    let path = involve_testkit::repo_root().join("tests/budgets.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    parse(&text, "tests/budgets.toml").unwrap_or_else(|e| panic!("{e}"))
}

/// A number of a budget's section.
fn num(b: &Section, k: &str) -> f64 {
    match b.keys.get(k) {
        Some(Value::Num(x)) => *x,
        other => panic!(
            "budgets.toml:{}: {k} should be a number, found {other:?}",
            b.line
        ),
    }
}

/// A string of a budget's section.
fn st<'a>(b: &'a Section, k: &str) -> &'a str {
    match b.keys.get(k) {
        Some(Value::Str(s)) => s,
        other => panic!(
            "budgets.toml:{}: {k} should be a string, found {other:?}",
            b.line
        ),
    }
}

/// The sections of one kind, by name (`[heap.r4_stroke]` is `r4_stroke`).
fn of_kind<'a>(all: &'a Budgets, kind: &str) -> Vec<(String, &'a Section)> {
    all.iter()
        .filter_map(|(name, b)| {
            name.strip_prefix(kind)
                .and_then(|n| n.strip_prefix('.'))
                .map(|n| (n.to_string(), b))
        })
        .collect()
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

/// A tool of valgrind's (`valgrind`, `vgdb`) by its absolute path, found
/// on this process's `PATH`: the measured command runs with an empty
/// environment, where no `PATH` would find it.  Absent, a failure naming
/// the fix, never a skip.
fn tool(name: &str) -> PathBuf {
    std::env::var_os("PATH")
        .iter()
        .flat_map(std::env::split_paths)
        .map(|d| d.join(name))
        .find(|p| p.is_file())
        .unwrap_or_else(|| {
            panic!("{name} is not on PATH (the budgets need valgrind: nix-shell -p valgrind)")
        })
}

/// A command in the budgets' fixed environment (rung AL.2): none at all
/// (the binary reads no variable on these paths but its hidden test
/// hooks, which must stay unset).  AL.2 measured the environment's bytes
/// moving r4's stroke by 1.9 M instructions at one working folder and 3 k
/// at another: the move is the stack's alignment, not a reading.
fn fixed(program: &Path) -> Command {
    let mut c = Command::new(program);
    c.env_clear();
    c
}

/// The stages made by this process, for their names.
static STAGES: AtomicU64 = AtomicU64::new(0);

/// A measured process's folder (rung AL.2): `/tmp/ib` and ten digits, one
/// length on every host and checkout, holding `involve` (a copy of the
/// binary, run as `./involve`), `repo` (a link to the repository) and
/// `ref` (to the reference set); the command is given paths under those
/// and `--out out`, and runs from here in the empty environment, so
/// nothing of the checkout's or the host's paths reaches the process.
/// `tools/profile.sh` stages its runs the same way, so its rows are these
/// counts.  Removed when dropped.
///
/// Two limits (AL.2's verifier's note 6, written here at AL.3).  The copy
/// is run from `/tmp`, so on a host whose `/tmp` is mounted `noexec` every
/// budget fails, by name (the spawn's error, "Permission denied" on
/// `./involve`), never silently.  The name is `pid * 1000 + k` for this
/// process's `k`-th stage, so a process that made 1000 stages or more
/// would reach the names of the process whose id is one higher; one test
/// process makes about 16, and an existing folder of the same name is
/// removed before it is made.
///
/// The binary is copied once a process, before any stage exists
/// ([`BINARY`], `involve_testkit::staged_binary`, in a `/tmp/ib` folder
/// of the same name length, the index 999), and each stage hard-links
/// that copy (rung AL.5, the owner's ruling on its first attempt): a copy
/// made per stage was open for writing while the other tests' threads
/// spawned, a child forked then held its write descriptor until its exec,
/// and the stage's own exec of the copy was refused with "Text file busy"
/// (`startup_to_the_first_frame_within_its_budget`, one gate in five).
/// So a process makes at most 999 stages before the names meet the copy's.
struct Stage(PathBuf);

/// The process's one copy of the binary the stages link (rung AL.5).
static BINARY: OnceLock<PathBuf> = OnceLock::new();

impl Stage {
    fn new() -> Stage {
        let k = STAGES.fetch_add(1, Ordering::SeqCst);
        assert!(k < 999, "stage {k}: the index 999 names the binary's copy");
        let n = u64::from(std::process::id()) * 1000 + k;
        let dir = PathBuf::from(format!("/tmp/ib{:010}", n % 10_000_000_000));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| {
            panic!(
                "{}: {e} (the budgets stage their runs in /tmp)",
                dir.display()
            )
        });
        let bin = BINARY.get_or_init(|| involve_testkit::staged_binary(Path::new(BIN), "ib"));
        std::fs::hard_link(bin, dir.join("involve")).unwrap();
        std::os::unix::fs::symlink(involve_testkit::repo_root(), dir.join("repo")).unwrap();
        std::os::unix::fs::symlink(involve_testkit::reference_dir(), dir.join("ref")).unwrap();
        Stage(dir)
    }

    /// The binary in the stage, run from it in the empty environment.
    fn involve(&self) -> Command {
        let mut c = fixed(&self.0.join("involve"));
        c.current_dir(&self.0);
        c
    }

    /// A valgrind tool on the stage's binary, from the stage.
    fn valgrind(&self) -> Command {
        let mut c = fixed(&tool("valgrind"));
        c.current_dir(&self.0);
        c
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The command a `[instructions.*]` section measures, as arguments of
/// the binary in `stage`: `run repo/SCENE FLAGS --out out` or `guides
/// ref/MESH FLAGS`.  A scene is a repository path (the golden runs', a
/// ladder case's), cut to `duration` when it is not 0 (`scene/scene.json`
/// in the stage, then); a mesh is the reference set's.
fn command_of(name: &str, b: &Section, stage: &Stage) -> Vec<OsString> {
    let flags = st(b, "flags");
    let mut args: Vec<OsString> = Vec::new();
    match (b.keys.get("scene"), b.keys.get("mesh")) {
        (Some(_), None) => {
            // R.8's definition is the run's cost: the folder run's pack of
            // DIR/NAME.isim (rung AG.2; 19 % of a budget at AG.0) is not
            // counted, so every run budget passes --no-pack
            assert!(
                flags.split_whitespace().any(|f| f == "--no-pack"),
                "budgets.toml:{}: {name}'s flags {flags:?} lack --no-pack (rung AG.2)",
                b.line
            );
            let scene = scene_for(st(b, "scene"), num(b, "duration"), &stage.0);
            args.extend(["run".into(), scene.into()]);
            args.extend(flags.split_whitespace().map(OsString::from));
            args.extend(["--out".into(), "out".into()]);
        }
        (None, Some(_)) => {
            let mesh = involve_testkit::reference_dir().join(st(b, "mesh"));
            assert!(
                mesh.is_file(),
                "{}: not there (the budget is measured on the reference set's largest mesh: \
                 tools/fetch_reference.sh, README.md 'The reference set')",
                mesh.display()
            );
            args.extend(["guides".into(), format!("ref/{}", st(b, "mesh")).into()]);
            args.extend(flags.split_whitespace().map(OsString::from));
        }
        _ => panic!(
            "budgets.toml:{}: [instructions.{name}] names a scene or a mesh, one of them",
            b.line
        ),
    }
    args
}

/// The scene a budget runs, as a path in the stage `work`: the committed
/// file itself (`repo/...`), or a copy with its scenario's `duration`
/// replaced, written beside a link to its meshes (the golden scenes name
/// them `../meshes/...`).
fn scene_for(rel: &str, duration: f64, work: &Path) -> String {
    let src = involve_testkit::repo_root().join(rel);
    assert!(
        src.is_file(),
        "{}: the budget's scene is not there",
        src.display()
    );
    if duration == 0.0 {
        return format!("repo/{rel}");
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
    if meshes.is_dir() {
        std::os::unix::fs::symlink(&meshes, work.join("meshes")).unwrap();
    }
    let dir = work.join("scene");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("scene.json"), dumps(&scene, &DumpOptions::scene())).unwrap();
    "scene/scene.json".to_string()
}

/// One process of the binary under a valgrind tool, in the fixed
/// environment: its stderr (valgrind's summary), the command's success
/// asserted.
fn under(stage: &Stage, tool_args: &[OsString], args: &[OsString], what: &str) -> String {
    let out = stage
        .valgrind()
        .args(tool_args)
        .arg("./involve")
        .args(args)
        .stdout(Stdio::null())
        .output()
        .unwrap_or_else(|e| panic!("valgrind: {e}"));
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        out.status.success(),
        "{what} under valgrind: {:?}\n{err}",
        out.status
    );
    err
}

/// valgrind's `Collected` count of one command.
fn callgrind(stage: &Stage, args: &[OsString], what: &str) -> u64 {
    let err = under(
        stage,
        &[
            "--tool=callgrind".into(),
            "--callgrind-out-file=callgrind.out".into(),
        ],
        args,
        what,
    );
    err.lines()
        .find_map(|l| l.split("Collected : ").nth(1))
        .and_then(|n| n.trim().parse().ok())
        .unwrap_or_else(|| panic!("{what}: no `Collected :` line in callgrind's output:\n{err}"))
}

/// DHAT's (bytes live at t-gmax, total blocks) of one command: its
/// summary's `At t-gmax: N bytes` and `Total: N bytes in M blocks`.
fn dhat(stage: &Stage, args: &[OsString], what: &str) -> (u64, u64) {
    let err = under(
        stage,
        &["--tool=dhat".into(), "--dhat-out-file=dhat.json".into()],
        args,
        what,
    );
    let number = |s: &str| -> Option<u64> { s.trim().replace(',', "").parse().ok() };
    let peak = err
        .lines()
        .find_map(|l| l.split("At t-gmax: ").nth(1))
        .and_then(|r| r.split(" bytes").next())
        .and_then(number);
    let blocks = err
        .lines()
        .find_map(|l| l.split("Total: ").nth(1))
        .and_then(|r| r.split(" bytes in ").nth(1))
        .and_then(|r| r.split(" blocks").next())
        .and_then(number);
    match (peak, blocks) {
        (Some(p), Some(b)) => (p, b),
        _ => panic!("{what}: no `At t-gmax` or `Total` line in DHAT's output:\n{err}"),
    }
}

/// A count against its section's baseline: the line printed, and the
/// line again when the count is over `baseline x (1 + fail_over)`.
fn judge(label: &str, n: u64, b: &Section, base_key: &str, unit: &str) -> (String, bool) {
    let base = num(b, base_key);
    let limit = base * (1.0 + num(b, "fail_over"));
    #[expect(
        clippy::cast_precision_loss,
        reason = "a count below 2^53 is exact in f64; these are below 1e12"
    )]
    let nf = n as f64;
    let line = format!(
        "{label}: {n} {unit}, {:+.3} % on the baseline {base:.0} ({} {}), limit {limit:.0}",
        (nf / base - 1.0) * 100.0,
        st(b, "baseline_date"),
        st(b, "baseline_commit"),
    );
    println!("budget: {line}");
    (line, nf > limit)
}

#[test]
fn instruction_counts_within_their_budgets() {
    release_profile();
    let all = budgets();
    // the counts do not depend on load, so the runs go side by side
    let runs: Vec<_> = of_kind(&all, "instructions")
        .into_iter()
        // the runs' budgets: a scene each (`guides_largest` is a mesh's,
        // `guides_instructions_within_their_budget` below)
        .filter(|(_, b)| b.keys.contains_key("scene"))
        .map(|(name, b)| {
            let stage = Stage::new();
            let args = command_of(&name, b, &stage);
            let what = format!("instructions.{name}");
            let h = std::thread::spawn(move || {
                let started = Instant::now();
                let n = callgrind(&stage, &args, &what);
                (n, started.elapsed())
            });
            (name, b, h)
        })
        .collect();
    assert!(runs.len() >= 2, "budgets.toml: no instruction budgets");
    let mut over = Vec::new();
    for (name, b, h) in runs {
        let (n, wall) = h.join().unwrap();
        let (line, is_over) = judge(&name, n, b, "baseline", "instructions");
        println!(
            "budget: {name}: {:.0} s under callgrind (recorded, not held)",
            wall.as_secs_f64()
        );
        if is_over {
            over.push(line);
        }
    }
    assert!(over.is_empty(), "over budget:\n{}", over.join("\n"));
}

/// `[heap.*]` and `[allocations.*]` (rung AL.2): DHAT's bytes live at
/// t-gmax and total blocks for the command of the `[instructions.*]`
/// section of the same name, each within its own `fail_over`.  One DHAT
/// run gives both; a name in one kind and not the other, or without its
/// instructions section, is refused by name.
#[test]
fn heap_and_allocations_within_their_budgets() {
    release_profile();
    let all = budgets();
    let heaps = of_kind(&all, "heap");
    let allocs = of_kind(&all, "allocations");
    let names: Vec<String> = heaps.iter().map(|(n, _)| n.clone()).collect();
    assert_eq!(
        names,
        allocs.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>(),
        "budgets.toml: [heap.*] and [allocations.*] name the same commands"
    );
    assert!(!names.is_empty(), "budgets.toml: no heap budgets");
    let runs: Vec<_> = names
        .iter()
        .map(|name| {
            let b = all.get(&format!("instructions.{name}")).unwrap_or_else(|| {
                panic!("budgets.toml: [heap.{name}] has no [instructions.{name}]")
            });
            let stage = Stage::new();
            let args = command_of(name, b, &stage);
            let what = format!("heap.{name}");
            let h = std::thread::spawn(move || {
                let started = Instant::now();
                let r = dhat(&stage, &args, &what);
                (r, started.elapsed())
            });
            (name.clone(), h)
        })
        .collect();
    let mut over = Vec::new();
    for (name, h) in runs {
        let ((peak, blocks), wall) = h.join().unwrap();
        let heap = &all[&format!("heap.{name}")];
        let alloc = &all[&format!("allocations.{name}")];
        for (line, is_over) in [
            judge(
                &format!("heap.{name}"),
                peak,
                heap,
                "baseline",
                "bytes at t-gmax",
            ),
            judge(
                &format!("allocations.{name}"),
                blocks,
                alloc,
                "baseline",
                "blocks",
            ),
        ] {
            if is_over {
                over.push(line);
            }
        }
        println!(
            "budget: {name}: {:.0} s under DHAT (recorded, not held)",
            wall.as_secs_f64()
        );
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
    let stage = Stage::new();
    let started = Instant::now();
    let args = command_of("guides_largest", b, &stage);
    let n = callgrind(&stage, &args, "instructions.guides_largest");
    let (_, is_over) = judge("guides_largest", n, b, "baseline", "instructions");
    let limit = num(b, "baseline") * (1.0 + num(b, "fail_over"));
    let bound = num(b, "check_one_guide") * num(b, "bound_factor");
    #[expect(
        clippy::cast_precision_loss,
        reason = "an instruction count below 2^53 is exact in f64; this is ~1e10"
    )]
    let nf = n as f64;
    println!(
        "budget: guides_largest: Q2's bound {bound:.4e} ({:.1} % of it); {:.0} s under callgrind",
        100.0 * nf / bound,
        started.elapsed().as_secs_f64()
    );
    assert!(
        limit <= bound,
        "budgets.toml: guides_largest's limit {limit:.4e} is past Q2's bound {bound:.4e}"
    );
    assert!(
        !is_over,
        "guides_largest over budget: {n} against {limit:.4e}"
    );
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
/// and the body, read to the connection's end.  The timeout allows for
/// a server under callgrind on a contended host (a first chunk took
/// about 3 s there at AL.2).
fn get(port: u16, target: &str) -> (u16, Vec<u8>) {
    let mut c = TcpStream::connect(("127.0.0.1", port)).unwrap();
    c.set_read_timeout(Some(Duration::from_secs(300))).unwrap();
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

/// The server's port from its first stdout line ("Involve UI:
/// http://127.0.0.1:P/  (roots: ...)").
fn port_of(child: &mut Child) -> u16 {
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let mut first = String::new();
    out.read_line(&mut first).unwrap();
    first
        .split("127.0.0.1:")
        .nth(1)
        .and_then(|r| r.split('/').next())
        .and_then(|p| p.parse().ok())
        .unwrap_or_else(|| panic!("no port in {first:?}"))
}

/// The viewer's path to the first frame: GET /api/runs, /api/run and
/// /api/frames with the server's own `chunk_frames` (R.8's bench); the
/// chunk's frames and bytes.
fn first_chunk(port: u16) -> (i64, usize) {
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
    assert_eq!(status, 200);
    assert!(chunk.starts_with(b"IVF1"), "the first chunk is not IVF1");
    (n, chunk.len())
}

/// The bytes a running process has read (`/proc/PID/io`'s `rchar`: files
/// and sockets through read(2), page-cache hits included, so the count
/// does not depend on the cache's state).
fn bytes_read(pid: u32) -> u64 {
    let io = std::fs::read_to_string(format!("/proc/{pid}/io"))
        .unwrap_or_else(|e| panic!("/proc/{pid}/io: {e} (the startup budget reads it: Linux)"));
    io.lines()
        .find_map(|l| l.strip_prefix("rchar:"))
        .and_then(|n| n.trim().parse().ok())
        .unwrap_or_else(|| panic!("/proc/{pid}/io: no rchar line:\n{io}"))
}

/// callgrind's count so far of a process under it: `vgdb --pid=PID dump`
/// (the callgrind monitor command `callgrind_control -d` sends) writes
/// `<out>.1`, whose `summary:` line is the total.
fn dump_now(pid: u32, out: &Path) -> u64 {
    let o = fixed(&tool("vgdb"))
        .arg(format!("--pid={pid}"))
        .arg("dump")
        .output()
        .unwrap_or_else(|e| panic!("vgdb: {e}"));
    assert!(
        o.status.success(),
        "vgdb --pid={pid} dump: {:?}\n{}",
        o.status,
        String::from_utf8_lossy(&o.stderr)
    );
    let mut name = out.as_os_str().to_owned();
    name.push(".1");
    let file = PathBuf::from(name);
    // vgdb returns once the command is taken; the file is whole when its
    // `totals:` line is written (callgrind writes it last)
    let until = Instant::now() + Duration::from_secs(120);
    loop {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        if text.lines().any(|l| l.starts_with("totals:")) {
            return text
                .lines()
                .find_map(|l| l.strip_prefix("summary:"))
                .and_then(|n| n.trim().parse().ok())
                .unwrap_or_else(|| panic!("{}: no summary line", file.display()));
        }
        assert!(
            Instant::now() < until,
            "{}: no dump within 120 s",
            file.display()
        );
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// `[startup.*]` (rung AL.2, the owner's Q1 (a); R.8's and V.6's wall
/// time before it, now a row of `tests/runtimes.csv`): `involve serve`
/// started cold on a root holding the L5 cycle's run (4,531 frames, the
/// binary's own, written first) and a link to its meshes; callgrind's
/// count from the process's start to the last byte of the first IVF1
/// chunk (a dump taken then; the process is killed after), and the bytes
/// the server read by then, from a native start (`rchar`; under valgrind
/// the process would count valgrind's own reads of the binary too).  The
/// idle workers' polls (100 ms) add a few thousand instructions a tick,
/// which is the dump's spread: 26,643 in 295 M between two starts at AL.2.
#[test]
fn startup_to_the_first_frame_within_its_budget() {
    release_profile();
    let all = budgets();
    let starts = of_kind(&all, "startup");
    assert!(!starts.is_empty(), "budgets.toml: no startup budget");
    let mut over = Vec::new();
    for (name, b) in starts {
        // a root with the run alone and a link to its meshes, as R.8's
        // bench; the run's outputs written there by the binary first
        // (rung C.3: the reference set no longer holds L5's outputs).  Each
        // start in a stage of its own (`viewer` and `meshes` in it), so
        // the server is given `--root viewer` from the stage, both alike
        let src = involve_testkit::repo_root().join(st(b, "run"));
        let staged = || {
            let stage = Stage::new();
            std::fs::create_dir_all(stage.0.join("viewer")).unwrap();
            std::fs::copy(src.join("scene.json"), stage.0.join("viewer/scene.json")).unwrap();
            std::os::unix::fs::symlink(
                src.parent().unwrap().join("meshes"),
                stage.0.join("meshes"),
            )
            .unwrap();
            let o = stage
                .involve()
                .args(["run", "viewer/scene.json", "--out", "viewer"])
                // the folder run alone, as R.8's root held it: no NAME.isim
                // beside it for the index to list too (rung AG.2)
                .args(["--force", "-q", "--no-pack"])
                .output()
                .unwrap();
            assert!(
                o.status.success(),
                "{}: {}",
                st(b, "run"),
                String::from_utf8_lossy(&o.stderr)
            );
            stage
        };
        let serve = |c: &mut Command| {
            c.args(["serve", "--port", "0", "--root", "viewer"])
                .stdout(Stdio::piped())
                .stderr(Stdio::null());
        };
        // the bytes read: a native start
        let stage = staged();
        let t0 = Instant::now();
        let mut c = stage.involve();
        serve(&mut c);
        let mut child = c.spawn().unwrap();
        let port = port_of(&mut child);
        let (frames, chunk) = first_chunk(port);
        let read = bytes_read(child.id());
        let native = t0.elapsed();
        drop(Server(child));
        drop(stage);
        // the instructions: a start under callgrind, dumped at the chunk
        let stage = staged();
        let t1 = Instant::now();
        let mut c = stage.valgrind();
        c.args([
            "--tool=callgrind",
            "--callgrind-out-file=callgrind.out",
            "./involve",
        ]);
        serve(&mut c);
        let mut child = c.spawn().unwrap();
        let port = port_of(&mut child);
        let _ = first_chunk(port);
        let n = dump_now(child.id(), &stage.0.join("callgrind.out"));
        let under = t1.elapsed();
        drop(Server(child));
        drop(stage);
        println!(
            "budget: {name}: the first chunk {frames} frames, {chunk} bytes; {:.3} s natively, \
             {:.1} s under callgrind (recorded, not held)",
            native.as_secs_f64(),
            under.as_secs_f64()
        );
        for (line, is_over) in [
            judge(&name, n, b, "baseline", "instructions to the first chunk"),
            judge(
                &name,
                read,
                b,
                "baseline_bytes_read",
                "bytes read to the first chunk",
            ),
        ] {
            if is_over {
                over.push(line);
            }
        }
    }
    assert!(over.is_empty(), "over budget:\n{}", over.join("\n"));
}

/// The file itself parses whole (every section's kind known, its keys
/// given and none unknown), and every memory budget names a command.
#[test]
fn the_budgets_file_parses_whole() {
    let all = budgets();
    for kind in ["heap", "allocations"] {
        for (name, b) in of_kind(&all, kind) {
            assert!(
                all.contains_key(&format!("instructions.{name}")),
                "budgets.toml:{}: [{kind}.{name}] has no [instructions.{name}] to run",
                b.line
            );
        }
    }
    for (name, b) in of_kind(&all, "instructions") {
        assert!(
            b.keys.contains_key("scene") != b.keys.contains_key("mesh"),
            "budgets.toml:{}: [instructions.{name}] names a scene or a mesh, one of them",
            b.line
        );
    }
    // no wall-clock key anywhere (the owner, 2026-12-12; Q1 (a))
    for (name, b) in &all {
        for k in b.keys.keys() {
            assert!(
                !k.ends_with("_s") && !k.contains("wall"),
                "budgets.toml:{}: [{name}] {k}: a wall-clock key",
                b.line
            );
        }
    }
}

/// A key the section's kind does not take is refused by its line, with
/// the key and the section named (rung AL.2).
#[test]
fn an_unknown_key_is_refused_by_its_line() {
    let text = "# a comment\n\n[heap.r4_stroke]\nbaseline = 1\nbaseline_date = \"d\"\n\
                baselin_commit = \"c\"\nfail_over = 0.05\n";
    let e = parse(text, "budgets.toml").unwrap_err();
    assert!(
        e.starts_with("budgets.toml:6: ")
            && e.contains("\"baselin_commit\"")
            && e.contains("[heap.r4_stroke]"),
        "{e}"
    );
    // a key every other kind takes is still unknown to this one
    let text = "[allocations.x]\nbaseline = 1\nscene = \"s\"\n";
    let e = parse(text, "b").unwrap_err();
    assert!(e.starts_with("b:3: ") && e.contains("\"scene\""), "{e}");
}

/// A section kind the test does not read, a required key missing, and a
/// malformed line are each refused by their line.
#[test]
fn an_unknown_kind_or_a_missing_key_is_refused_by_its_line() {
    let e = parse("\n[wall.startup]\nbaseline_s = 0.2\n", "b").unwrap_err();
    assert!(e.starts_with("b:2: ") && e.contains("\"wall\""), "{e}");
    let e = parse(
        "[heap.x]\nbaseline = 1\nbaseline_date = \"d\"\nfail_over = 0.05\n",
        "b",
    )
    .unwrap_err();
    assert!(
        e.starts_with("b:1: ") && e.contains("\"baseline_commit\""),
        "{e}"
    );
    let e = parse("[heap.x]\nbaseline 1\n", "b").unwrap_err();
    assert!(e.starts_with("b:2: "), "{e}");
    let e = parse("baseline = 1\n", "b").unwrap_err();
    assert!(
        e.starts_with("b:1: ") && e.contains("before any section"),
        "{e}"
    );
    let ok = parse(
        "[heap.x]\nbaseline = 1\nbaseline_date = \"d\"\nbaseline_commit = \"c\"\nfail_over = 0.05\n",
        "b",
    )
    .unwrap();
    assert_eq!(ok["heap.x"].keys["baseline"], Value::Num(1.0));
    assert_eq!(ok["heap.x"].line, 1);
}
