//! Runs that fail well (rung V.4, 1.0.0), against the binary: the
//! outputs written whole or not at all under a full disk (the byte-budget
//! double; a real filled tmpfs, /dev/shm, was run by hand by V.4's
//! verifier: 1.0.0's V.4 record, corrected), a
//! read-only target, a target that is a file or cannot be made; SIGINT
//! and SIGTERM at a fixed step (the hidden pause hook holds the run there
//! until the signal arrives), a second signal in the write, SIGKILL in the
//! write; the output policy and `--force`; the caps; the frame and memory
//! refusals and `--dry-run`; the progress line.  Every message the rung
//! adds is asserted here.  The smoke subset's `T1/stop` (2000 steps of 0.1
//! ms, 41 frames at 200 a second) is the scene; the fast tier, but for the
//! last two tests (the reference set's L5: the estimate against the
//! measured peak, and the start checks' dense resampling cap).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::io::BufRead;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

// the reference scenes given to the binary as their in-memory migration (rung AN.6:
// `common::current`, the run commands refusing the reference set's versions 1 to 18)
mod common;

const BIN: &str = env!("CARGO_BIN_EXE_involve");

fn tmp(name: &str) -> PathBuf {
    involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name)
}

fn stop_scene() -> PathBuf {
    involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/stop/scene.json")
}

fn run(args: &[&dyn AsRef<std::ffi::OsStr>], envs: &[(&str, &str)]) -> Output {
    let mut c = Command::new(BIN);
    for a in args {
        c.arg(a);
    }
    for (k, v) in envs {
        c.env(k, v);
    }
    c.output().expect("the binary runs")
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

/// The names in `d`, sorted (none when it is not there).
fn names(d: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(d)
        .map(|rd| {
            rd.map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

const FOUR: [&str; 4] = ["events.csv", "summary.md", "tendon.npz", "trajectory.npz"];

/// `files` and the `.isim`s beside them, sorted as [`names`] lists a folder:
/// a run into `--out DIR` also leaves `DIR/NAME.isim` (rung AG.2).
fn and(files: &[&str], isims: &[&str]) -> Vec<String> {
    let mut v: Vec<String> = files
        .iter()
        .chain(isims)
        .map(|f| (*f).to_string())
        .collect();
    v.sort();
    v
}

/// Every member of an npz as f64 rows (its first axis), by name; `meta`
/// and the version left out.
#[expect(
    clippy::cast_precision_loss,
    reason = "the int32 members are 0 and -1 (ctype, cbody): exact in f64"
)]
fn npz_rows(p: &Path) -> Vec<(String, Vec<usize>, Vec<f64>)> {
    let mut z = involve_viewer::npz::Npz::open(p).unwrap();
    let mut out = Vec::new();
    for f in z.files() {
        let name = f.trim_end_matches(".npy").to_string();
        if name == "meta" || name == "involve_trajectory" {
            continue;
        }
        let a = z.array(&name).unwrap();
        let v = a
            .to_f64()
            .or_else(|| a.to_i64().map(|i| i.iter().map(|&x| x as f64).collect()))
            .unwrap();
        out.push((name, a.shape.clone(), v));
    }
    out
}

/// The interrupted run's arrays are the whole run's first `frames` rows,
/// bit for bit (the steps are the same; only the end differs).
fn is_prefix(part: &Path, whole: &Path, frames: usize) {
    for f in ["trajectory.npz", "tendon.npz"] {
        let (p, w) = (npz_rows(&part.join(f)), npz_rows(&whole.join(f)));
        assert_eq!(p.len(), w.len(), "{f}");
        for ((name, ps, pv), (_, ws, wv)) in p.iter().zip(&w) {
            assert_eq!(ps[0], frames, "{f} {name}: {ps:?}");
            assert_eq!(&ps[1..], &ws[1..], "{f} {name}");
            let n = pv.len();
            let same = pv
                .iter()
                .zip(&wv[..n])
                .all(|(a, b)| a.to_bits() == b.to_bits());
            assert!(
                same,
                "{f} {name}: not the whole run's first {frames} frames"
            );
        }
    }
}

/// `involve run args` with `envs`, sending each `(line, signal)` of
/// `signals` in turn when stderr shows a line holding `line` (the pause
/// hook's announcement); the exit status, the signal that ended it, and
/// stderr.
#[cfg(unix)]
fn run_signalled(
    args: &[&dyn AsRef<std::ffi::OsStr>],
    envs: &[(&str, &str)],
    signals: &[(&str, &str)],
) -> (Option<i32>, Option<i32>, String) {
    use std::os::unix::process::ExitStatusExt;
    let mut c = Command::new(BIN);
    for a in args {
        c.arg(a);
    }
    for (k, v) in envs {
        c.env(k, v);
    }
    let mut child = c
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let pid = child.id().to_string();
    let reader = std::io::BufReader::new(child.stderr.take().unwrap());
    let mut text = String::new();
    let mut next = 0;
    for line in reader.lines() {
        let line = line.unwrap();
        text.push_str(&line);
        text.push('\n');
        if let Some((key, sig)) = signals.get(next)
            && line.contains(key)
        {
            let k = Command::new("kill")
                .args(["-s", sig, &pid])
                .status()
                .unwrap();
            assert!(k.success(), "kill -s {sig} {pid}");
            next += 1;
        }
    }
    let st = child.wait().unwrap();
    assert_eq!(next, signals.len(), "not every signal was sent:\n{text}");
    (st.code(), st.signal(), text)
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "a full disk at every point of one run's writes: the files, the folder's pack \
              (rung AG.2), an .isim"
)]
fn a_full_disk_leaves_no_file_under_a_final_name() {
    let d = tmp("v4-full");
    let sc = stop_scene();
    // the bytes the outputs take when the disk has room: every budget below
    // fails, every one above writes the four files
    // the four files' own write: --no-pack (rung AG.2; the pack's write
    // has its case below)
    let whole = d.join("whole");
    let o = run(&[&"run", &sc, &"--out", &whole, &"--no-pack"], &[]);
    assert!(o.status.success(), "{}", stderr(&o));
    let total: u64 = FOUR
        .iter()
        .map(|f| std::fs::metadata(whole.join(f)).unwrap().len())
        .sum();
    let (mut failed, mut named) = (0, std::collections::BTreeSet::new());
    for k in 0..=40u64 {
        // past the files' own size: the zip writer rewrites each member's
        // header, so a run writes a little more than its files hold
        let budget = k * (total + total / 4) / 40;
        let out = d.join(format!("b{budget}"));
        let o = run(
            &[&"run", &sc, &"--out", &out, &"--no-pack"],
            &[("INVOLVE_TEST_DISK_BYTES", &budget.to_string())],
        );
        let e = stderr(&o);
        if o.status.success() {
            assert_eq!(names(&out), FOUR, "{budget}: {e}");
            for f in ["trajectory.npz", "tendon.npz", "events.csv"] {
                assert_eq!(
                    std::fs::read(out.join(f)).unwrap(),
                    std::fs::read(whole.join(f)).unwrap(),
                    "{budget}: {f}"
                );
            }
            continue;
        }
        failed += 1;
        assert_eq!(o.status.code(), Some(74), "{budget}: {e}");
        // the message: the .part's path and the system's error, alone
        let line = e.trim_end();
        let part = line
            .strip_prefix("involve run: ")
            .and_then(|l| l.strip_suffix(": No space left on device (os error 28)"))
            .unwrap_or_else(|| panic!("{budget}: {e}"));
        assert!(
            Path::new(part).extension().is_some_and(|x| x == "part"),
            "{budget}: {e}"
        );
        named.insert(
            Path::new(part)
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned(),
        );
        // nothing left: no final name, and the .part removed
        assert!(names(&out).is_empty(), "{budget}: {:?}", names(&out));
    }
    assert!(failed >= 10, "{failed} budgets failed");
    // the npz files are where the bytes are; each fails somewhere
    assert!(named.contains("trajectory.npz.part"), "{named:?}");
    assert!(named.contains("tendon.npz.part"), "{named:?}");

    // rung AG.2: the pack into DIR/stop.isim is the last write; a disk full
    // in it (room for the four files and the header rewrites, not for the
    // .isim too, which holds them again) leaves the four files whole and
    // no stop.isim and no .part, exit 74 naming the .isim's .part
    let out = d.join("packing");
    let budget = total + total / 4;
    let o = run(
        &[&"run", &sc, &"--out", &out],
        &[("INVOLVE_TEST_DISK_BYTES", &budget.to_string())],
    );
    let e = stderr(&o);
    assert_eq!(o.status.code(), Some(74), "{e}");
    assert!(
        e.contains(&format!(
            "{}: No space left on device",
            out.join("stop.isim.part").display()
        )),
        "{e}"
    );
    assert_eq!(names(&out), FOUR, "{e}");

    // an .isim: the run's files in the hidden folder, then the container;
    // a full disk at any point leaves no stop.isim
    let iscene = d.join("stop.iscene");
    let o = run(
        &[
            &"pack",
            &involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/stop"),
            &"-o",
            &iscene,
        ],
        &[],
    );
    assert!(o.status.success(), "{}", stderr(&o));
    let mut named = std::collections::BTreeSet::new();
    let mut done = false;
    for k in 0..=60u64 {
        let budget = k * total / 20;
        let sim = d.join("stop.isim");
        let _ = std::fs::remove_file(&sim);
        let o = run(
            &[&"run", &iscene],
            &[("INVOLVE_TEST_DISK_BYTES", &budget.to_string())],
        );
        let e = stderr(&o);
        let left: Vec<String> = names(&d)
            .into_iter()
            .filter(|n| {
                n.starts_with(".stop.isim") || Path::new(n).extension().is_some_and(|x| x == "part")
            })
            .collect();
        assert!(left.is_empty(), "{budget}: {left:?}");
        if o.status.success() {
            involve_container::Container::open(&sim).unwrap();
            done = true;
            break;
        }
        assert_eq!(o.status.code(), Some(74), "{budget}: {e}");
        assert!(!sim.exists(), "{budget}");
        assert!(
            e.contains(": No space left on device (os error 28)"),
            "{budget}: {e}"
        );
        let part = e.lines().last().unwrap();
        named.insert(part.contains("stop.isim.part"));
    }
    assert!(done, "no budget wrote the .isim");
    assert!(
        named.contains(&true),
        "the container's own .part never failed"
    );
}

#[test]
fn a_target_not_writable_is_named_with_the_system_error() {
    let d = tmp("v4-target");
    let sc = stop_scene();
    // a target that is a file, a path through a file
    let file = d.join("a-file");
    std::fs::write(&file, "x").unwrap();
    let o = run(&[&"run", &sc, &"--out", &file], &[]);
    assert_eq!(o.status.code(), Some(74));
    assert_eq!(
        stderr(&o),
        format!(
            "involve run: {}: File exists (os error 17)\n",
            file.display()
        )
    );
    let o = run(&[&"run", &sc, &"--out", &file.join("x")], &[]);
    assert_eq!(o.status.code(), Some(74));
    assert_eq!(
        stderr(&o),
        format!(
            "involve run: {}: Not a directory (os error 20)\n",
            file.join("x").display()
        )
    );
    // a read-only file system (/sys here: as root, a folder's mode does not
    // stop a write, a read-only mount does)
    let ro = Path::new("/sys/involve-v4-test");
    if std::fs::create_dir(ro).is_err_and(|e| e.raw_os_error() == Some(30)) {
        let o = run(&[&"run", &sc, &"--out", &ro], &[]);
        assert_eq!(o.status.code(), Some(74));
        assert_eq!(
            stderr(&o),
            "involve run: /sys/involve-v4-test: Read-only file system (os error 30)\n"
        );
        let o = run(&[&"run", &sc, &"--out", &"/sys/involve-v4-test.isim"], &[]);
        assert_eq!(o.status.code(), Some(74));
        assert_eq!(
            stderr(&o),
            "involve run: /sys/involve-v4-test.isim.part: Read-only file system (os error 30)\n"
        );
    } else {
        eprintln!("a_target_not_writable: /sys is not a read-only mount here; that case skipped");
    }
    // a folder whose mode refuses writing, where that binds (not root)
    let locked = d.join("locked");
    std::fs::create_dir(&locked).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o555)).unwrap();
        if std::fs::write(locked.join("probe"), "x").is_err() {
            let o = run(&[&"run", &sc, &"--out", &locked], &[]);
            assert_eq!(o.status.code(), Some(74));
            assert_eq!(
                stderr(&o),
                format!(
                    "involve run: {}: Permission denied (os error 13)\n",
                    locked.join("summary.md.part").display()
                )
            );
        } else {
            let _ = std::fs::remove_file(locked.join("probe"));
        }
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the output policy case by case, each with its message: one story of one folder"
)]
fn a_target_in_use_is_refused_unless_forced() {
    let d = tmp("v4-force");
    let sc = stop_scene();
    let out = d.join("out");
    assert!(run(&[&"run", &sc, &"--out", &out], &[]).status.success());
    // not empty: refused, naming what is there and what --force does
    let o = run(&[&"run", &sc, &"--out", &out], &[]);
    assert_eq!(o.status.code(), Some(74));
    assert_eq!(
        stderr(&o),
        format!(
            "involve run: {}: not empty (events.csv, stop.isim, summary.md, tendon.npz, \
             trajectory.npz); \
             --force replaces what involve run writes there (trajectory.npz, tendon.npz, \
             events.csv, summary.md, stop.isim and their .part files) and leaves the rest\n",
            out.display()
        )
    );
    // a .part a run left, and a file of the owner's
    std::fs::write(out.join("tendon.npz.part"), "half").unwrap();
    std::fs::write(out.join("notes.txt"), "mine").unwrap();
    let o = run(&[&"run", &sc, &"--out", &out], &[]);
    assert_eq!(o.status.code(), Some(74));
    assert!(
        stderr(&o).contains(&format!(
            "; a run that did not finish left {}; --force",
            out.join("tendon.npz.part").display()
        )),
        "{}",
        stderr(&o)
    );
    let o = run(&[&"run", &sc, &"--out", &out, &"--force"], &[]);
    assert!(o.status.success(), "{}", stderr(&o));
    assert_eq!(
        stderr(&o),
        format!(
            "involve run: removed {}, left by a run that did not finish\n",
            out.join("tendon.npz.part").display()
        )
    );
    assert_eq!(names(&out), and(&FOUR, &["notes.txt", "stop.isim"]));
    assert_eq!(std::fs::read(out.join("notes.txt")).unwrap(), b"mine");
    // a refusal over a run, forced: the old npz files go with it, the
    // owner's file stays (the folder holds one result).  r4_broken (its
    // meshes) runs; with a face guide half a metre off A it is refused.
    let broken = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T2/r4_broken");
    let out = d.join("r4");
    let o = run(&[&"run", &broken.join("scene.json"), &"--out", &out], &[]);
    assert!(o.status.success(), "{}", stderr(&o));
    std::fs::write(out.join("notes.txt"), "mine").unwrap();
    let text = std::fs::read_to_string(broken.join("scene.json")).unwrap();
    let meshes = broken.parent().unwrap().join("meshes");
    let text = text.replace("\"../meshes/", &format!("\"{}/", meshes.display()));
    let at = text.find("\"guides\": [").unwrap() + "\"guides\": [".len();
    let far = "{\"kind\": \"face\", \"name\": \"nowhere\", \"point\": [0.5, 0.5, 0.5], \
               \"normal\": [0, 0, 1], \"ref\": [1, 0, 0], \"radius_in\": 0.0, \"radius_out\": \
               0.002, \"a0\": 0.0, \"a1\": 6.283185307179586},";
    let refused = d.join("refused.json");
    std::fs::write(&refused, format!("{}{far}{}", &text[..at], &text[at..])).unwrap();
    let o = run(&[&"run", &refused, &"--out", &out, &"--force"], &[]);
    assert_eq!(o.status.code(), Some(2), "{}", stderr(&o));
    // rung AG.2: the refusal's .isim, refused.isim, holds its two files;
    // the earlier run's r4_broken.isim, another name, is named and left
    assert_eq!(
        names(&out),
        and(
            &["events.csv", "notes.txt", "summary.md"],
            &["r4_broken.isim", "refused.isim"]
        )
    );
    assert!(
        stderr(&o).contains(&format!(
            "involve run: note: {} is left as it is; this run packs {}\n",
            out.join("r4_broken.isim").display(),
            out.join("refused.isim").display()
        )),
        "{}",
        stderr(&o)
    );
    let c = involve_container::Container::open(out.join("refused.isim")).unwrap();
    assert!(c.manifest().refused);
    for f in ["events.csv", "summary.md"] {
        assert!(
            c.read(f).unwrap() == std::fs::read(out.join(f)).unwrap(),
            "{f}"
        );
    }
    assert!(!c.has("trajectory.npz"));
    assert!(
        std::fs::read_to_string(out.join("summary.md"))
            .unwrap()
            .contains("REFUSED TO START: guide_off_mesh")
    );

    // an .isim: an existing one refused, forced replaced; what a run that
    // did not finish left beside it named and removed
    let iscene = d.join("stop.iscene");
    assert!(
        run(
            &[
                &"pack",
                &involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/stop"),
                &"-o",
                &iscene
            ],
            &[]
        )
        .status
        .success()
    );
    let sim = d.join("stop.isim");
    assert!(run(&[&"run", &iscene], &[]).status.success());
    let o = run(&[&"run", &iscene], &[]);
    assert_eq!(o.status.code(), Some(74));
    assert_eq!(
        stderr(&o),
        format!(
            "involve run: {}: exists; --force replaces it\n",
            sim.display()
        )
    );
    std::fs::remove_file(&sim).unwrap();
    std::fs::write(d.join("stop.isim.part"), "half").unwrap();
    std::fs::create_dir(d.join(".stop.isim.99999.run")).unwrap();
    let o = run(&[&"run", &iscene], &[]);
    assert_eq!(o.status.code(), Some(74));
    assert_eq!(
        stderr(&o),
        format!(
            "involve run: {}: a run that did not finish left {}, {}; --force removes it\n",
            sim.display(),
            d.join(".stop.isim.99999.run").display(),
            d.join("stop.isim.part").display()
        )
    );
    let o = run(&[&"run", &iscene, &"--force"], &[]);
    assert!(o.status.success(), "{}", stderr(&o));
    assert_eq!(
        stderr(&o),
        format!(
            "involve run: removed {}, left by a run that did not finish\n\
             involve run: removed {}, left by a run that did not finish\n",
            d.join(".stop.isim.99999.run").display(),
            d.join("stop.isim.part").display()
        )
    );
    assert!(!d.join("stop.isim.part").exists());
    involve_container::Container::open(&sim).unwrap();

    // an .isim that is a folder; a folder of many entries (five named)
    let dir_sim = d.join("dir.isim");
    std::fs::create_dir(&dir_sim).unwrap();
    let o = run(&[&"run", &sc, &"--out", &dir_sim], &[]);
    assert_eq!(o.status.code(), Some(74));
    assert_eq!(
        stderr(&o),
        format!(
            "involve run: {}: a folder, not an .isim (give --out DIR for a folder)\n",
            dir_sim.display()
        )
    );
    let many = d.join("many");
    std::fs::create_dir(&many).unwrap();
    for k in 0..7 {
        std::fs::write(many.join(format!("f{k}")), "").unwrap();
    }
    let o = run(&[&"run", &sc, &"--out", &many], &[]);
    assert_eq!(o.status.code(), Some(74));
    assert!(
        stderr(&o).starts_with(&format!(
            "involve run: {}: not empty (f0, f1, f2, f3, f4 and 2 more); --force",
            many.display()
        )),
        "{}",
        stderr(&o)
    );
}

#[cfg(unix)]
#[test]
fn an_interrupt_at_a_fixed_step_writes_every_file_marked_stopped() {
    let d = tmp("v4-sigint");
    let sc = stop_scene();
    let whole = d.join("whole");
    assert!(run(&[&"run", &sc, &"--out", &whole], &[]).status.success());
    // (step, signal, frames written, stopped at, frames end at): a step
    // between two frames (the partial interval is not a frame), a step on
    // a frame (that frame is kept), SIGTERM as SIGINT
    for (step, sig, frames, at, end) in [
        ("523", "INT", 11, "0.052300", "0.050000"),
        ("500", "INT", 11, "0.050000", "0.050000"),
        ("1234", "TERM", 25, "0.123400", "0.120000"),
    ] {
        let out = d.join(format!("s{step}"));
        let (code, signal, e) = run_signalled(
            &[&"run", &sc, &"--out", &out],
            &[("INVOLVE_TEST_PAUSE_AT_STEP", step)],
            &[("test pause at step", sig)],
        );
        assert_eq!((code, signal), (Some(1), None), "{e}");
        assert_eq!(
            e,
            format!(
                "involve: test pause at step {step}\n\ninvolve run: interrupted: finishing the \
                 step in progress, then writing every file (interrupt again to stop at once)\n\
                 involve run: {}: stopped: interrupted at t = {at} s; every file is written, its \
                 frames to t = {end} s ({frames} frames, {step} steps); see {}\n",
                sc.display(),
                out.join("summary.md").display()
            )
        );
        assert_eq!(names(&out), and(&FOUR, &["stop.isim"]));
        let summary = std::fs::read_to_string(out.join("summary.md")).unwrap();
        assert!(
            summary.contains(&format!(
                "\n- stopped: interrupted at t = {at} s; the frames end at t = {end} s\n"
            )),
            "{summary}"
        );
        assert!(
            summary.contains(&format!("mode tendon: {step} steps of 0.0001 s")),
            "{summary}"
        );
        // whole files, read back; the whole run's first frames to the bit
        is_prefix(&out, &whole, frames);
        assert_eq!(
            std::fs::read(out.join("events.csv")).unwrap(),
            std::fs::read(whole.join("events.csv")).unwrap()
        );
    }
}

/// Several runs (`--jobs 1`): an interrupt stops the one stepping and the
/// ones not yet started do not start.
#[cfg(unix)]
#[test]
fn an_interrupt_stops_several_runs_and_starts_no_more() {
    let d = tmp("v4-jobs");
    let a = stop_scene();
    let b =
        involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/hang_down/scene.json");
    let out = d.join("out");
    let (code, signal, e) = run_signalled(
        &[&"run", &a, &b, &"--out", &out, &"--jobs", &"1"],
        &[("INVOLVE_TEST_PAUSE_AT_STEP", "523")],
        &[("test pause at step", "INT")],
    );
    assert_eq!((code, signal), (Some(1), None), "{e}");
    assert!(
        e.contains(&format!(
            "involve run: {}: stopped: interrupted at t = 0.052300 s;",
            a.display()
        )),
        "{e}"
    );
    assert!(
        e.contains(&format!(
            "involve run: {}: not started: interrupted\n",
            b.display()
        )),
        "{e}"
    );
    // each scene's folder its own .isim (rung AG.2); none for one not started
    assert_eq!(names(&out.join("stop")), and(&FOUR, &["stop.isim"]));
    assert!(!out.join("hang_down").exists());
}

#[cfg(unix)]
#[test]
fn a_second_signal_or_a_kill_in_the_write_leaves_only_part_files() {
    let d = tmp("v4-second");
    let sc = stop_scene();
    // a second SIGINT while the files are written: stopped at once, 130,
    // the file being written left as .part, nothing under a final name
    let out = d.join("second");
    let (code, signal, e) = run_signalled(
        &[&"run", &sc, &"--out", &out],
        &[
            ("INVOLVE_TEST_PAUSE_AT_STEP", "700"),
            ("INVOLVE_TEST_PAUSE_IN_WRITE", "1"),
        ],
        &[
            ("test pause at step", "INT"),
            ("test pause in the write", "INT"),
        ],
    );
    assert_eq!((code, signal), (Some(130), None), "{e}");
    assert!(
        e.ends_with(
            "involve: test pause in the write\n\ninvolve run: interrupted again: stopped at \
             once; a file not yet renamed is left as .part (involve run --force removes it)\n"
        ),
        "{e}"
    );
    assert_eq!(names(&out), ["trajectory.npz.part"]);
    // the next run names it; with --force removes it and runs
    let o = run(&[&"run", &sc, &"--out", &out], &[]);
    assert_eq!(o.status.code(), Some(74));
    assert!(
        stderr(&o).contains("a run that did not finish left"),
        "{}",
        stderr(&o)
    );
    let o = run(&[&"run", &sc, &"--out", &out, &"--force"], &[]);
    assert!(o.status.success(), "{}", stderr(&o));
    assert_eq!(names(&out), and(&FOUR, &["stop.isim"]));

    // SIGKILL in the write (no handler runs): no final name at all, in a
    // folder and for an .isim (its hidden run folder left, named next time)
    let out = d.join("killed");
    let (code, signal, e) = run_signalled(
        &[&"run", &sc, &"--out", &out],
        &[("INVOLVE_TEST_PAUSE_IN_WRITE", "1")],
        &[("test pause in the write", "KILL")],
    );
    assert_eq!((code, signal), (None, Some(9)), "{e}");
    for f in FOUR {
        assert!(!out.join(f).exists(), "{f} under its final name");
    }
    assert_eq!(names(&out), ["trajectory.npz.part"]);
    let sim = d.join("killed.isim");
    let (code, signal, e) = run_signalled(
        &[&"run", &sc, &"--out", &sim],
        &[("INVOLVE_TEST_PAUSE_IN_WRITE", "1")],
        &[("test pause in the write", "KILL")],
    );
    assert_eq!((code, signal), (None, Some(9)), "{e}");
    assert!(!sim.exists());
    let left: Vec<String> = names(&d)
        .into_iter()
        .filter(|n| n.starts_with(".killed.isim."))
        .collect();
    assert_eq!(left.len(), 1, "{:?}", names(&d));
    let o = run(&[&"run", &sc, &"--out", &sim, &"--force"], &[]);
    assert!(o.status.success(), "{}", stderr(&o));
    assert!(stderr(&o).contains(&format!("removed {}", d.join(&left[0]).display())));
    involve_container::Container::open(&sim).unwrap();
}

#[test]
fn caps_stop_a_run_as_an_interrupt_does() {
    let d = tmp("v4-caps");
    let sc = stop_scene();
    let out = d.join("steps");
    let o = run(&[&"run", &sc, &"--out", &out, &"--max-steps", &"523"], &[]);
    assert_eq!(o.status.code(), Some(1));
    assert_eq!(
        stderr(&o),
        format!(
            "involve run: {}: stopped: --max-steps 523 reached at t = 0.052300 s; every file is \
             written, its frames to t = 0.050000 s (11 frames, 523 steps); see {}\n",
            sc.display(),
            out.join("summary.md").display()
        )
    );
    let summary = std::fs::read_to_string(out.join("summary.md")).unwrap();
    assert!(
        summary.contains(
            "\n- stopped: --max-steps 523 reached at t = 0.052300 s; the frames end at t = \
             0.050000 s\n"
        ),
        "{summary}"
    );
    // the wall cap, reached at the first step
    let out = d.join("wall");
    let o = run(&[&"run", &sc, &"--out", &out, &"--max-wall", &"1e-9"], &[]);
    assert_eq!(o.status.code(), Some(1));
    assert!(
        stderr(&o).contains(": stopped: --max-wall 1e-9 s reached at t = 0.000100 s;"),
        "{}",
        stderr(&o)
    );
    let summary = std::fs::read_to_string(out.join("summary.md")).unwrap();
    assert!(
        summary.contains("- stopped: --max-wall 1e-9 s reached at t = 0.000100 s"),
        "{summary}"
    );
    // a cap the run does not reach: no mark, exit 0
    let out = d.join("free");
    let o = run(&[&"run", &sc, &"--out", &out, &"--max-steps", &"2000"], &[]);
    assert!(o.status.success(), "{}", stderr(&o));
    assert!(
        !std::fs::read_to_string(out.join("summary.md"))
            .unwrap()
            .contains("stopped")
    );
    // the flags' own usage
    for (args, msg) in [
        (
            vec!["--max-steps", "0"],
            "--max-steps needs a number of steps, 1 or more",
        ),
        (
            vec!["--max-steps", "x"],
            "--max-steps needs a number of steps, 1 or more",
        ),
        (
            vec!["--max-wall", "-1"],
            "--max-wall needs a time in seconds, > 0 and <= 1000000000",
        ),
        (
            vec!["--max-wall", "inf"],
            "--max-wall needs a time in seconds, > 0 and <= 1000000000",
        ),
        (
            // past its cap (rung M.4b: the refusal names it, as `involve limits` does)
            vec!["--max-wall", "2e9"],
            "--max-wall needs a time in seconds, > 0 and <= 1000000000",
        ),
        (
            vec!["--max-memory", "lots"],
            "--max-memory \"lots\": a size such as 4G, 512M or 1073741824 (bytes)",
        ),
        (
            vec!["--max-memory"],
            "--max-memory needs a size such as 4G or 512M",
        ),
        (
            vec!["-q", "--progress"],
            "--quiet and --progress ask for opposite things",
        ),
    ] {
        let mut a: Vec<&dyn AsRef<std::ffi::OsStr>> = vec![&"run", &sc, &"--out", &out];
        for x in &args {
            a.push(x);
        }
        let o = run(&a, &[]);
        assert_eq!(o.status.code(), Some(64), "{args:?}");
        assert!(
            stderr(&o).starts_with(&format!("involve run: {msg}\nusage: involve run ")),
            "{args:?}: {}",
            stderr(&o)
        );
    }
}

/// The frame cap is a flag (rung V.9; the owner's ruling during V.7).
#[test]
fn the_frame_cap_is_a_flag() {
    let d = tmp("v9-max-frames");
    let sc = stop_scene();
    let fast = d.join("fast.json");
    let text = std::fs::read_to_string(&sc).unwrap();
    std::fs::write(
        &fast,
        text.replace("\"output_rate\": 200.0", "\"output_rate\": 1000000.0"),
    )
    .unwrap();
    let out = d.join("out");
    // raised past the count, the frame cap
    // passes and the memory limit refuses the same run by its numbers;
    // lowered under a run's count, it refuses a run the default lets go
    let o = run(
        &[
            &"run",
            &fast,
            &"--out",
            &out,
            &"--duration",
            &"3600",
            &"--max-frames",
            &"4000000000",
            // fast.json's meshes are not beside it: no start checks
            &"--no-check",
        ],
        &[],
    );
    assert_eq!(o.status.code(), Some(2));
    assert!(
        stderr(&o).contains("refused: the frames would take more than the limit"),
        "{}",
        stderr(&o)
    );
    assert!(!out.exists() || names(&out).is_empty());
    let o = run(&[&"run", &sc, &"--out", &out, &"--max-frames", &"40"], &[]);
    assert_eq!(o.status.code(), Some(2));
    assert_eq!(
        stderr(&o),
        format!(
            "involve run: {}: 0.2 s at 200 frames/s is 41 frames, more than --max-frames 40 \
             allows; lower scenario.duration (or --duration) or scenario.output_rate, or raise \
             --max-frames (at most 4294967295)\n",
            sc.display()
        )
    );
    assert!(!out.exists() || names(&out).is_empty());
    let o = run(&[&"run", &sc, &"--out", &out, &"--max-frames", &"41"], &[]);
    assert!(o.status.success(), "{}", stderr(&o));
    std::fs::remove_dir_all(&out).unwrap();
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "every cap of the frames and the dry run's lines (the meshes', rung AL.11, and the \
              address space's, rung AL.12) in one place"
)]
fn frames_past_the_caps_are_refused_before_the_run() {
    let d = tmp("v4-frames");
    let sc = stop_scene();
    // 3600 s at 10^6 frames a second: 3.6e9 frames, refused from the scene
    // alone, nothing made
    let fast = d.join("fast.json");
    let text = std::fs::read_to_string(&sc).unwrap();
    std::fs::write(
        &fast,
        text.replace("\"output_rate\": 200.0", "\"output_rate\": 1000000.0"),
    )
    .unwrap();
    let out = d.join("out");
    let o = run(
        &[&"run", &fast, &"--out", &out, &"--duration", &"3600"],
        &[],
    );
    assert_eq!(o.status.code(), Some(2));
    assert_eq!(
        stderr(&o),
        format!(
            "involve run: {}: 3600 s at 1000000 frames/s is 3600000001 frames, more than \
             --max-frames 100000000 allows; lower scenario.duration (or --duration) or \
             scenario.output_rate, or raise --max-frames (at most 4294967295)\n",
            fast.display()
        )
    );
    assert!(!out.exists());
    // the memory limit: refused with the numbers and the flag, nothing
    // written.  A frame's tendon arrays are 824 B since rung E.3: the springs'
    // force and length, two lists empty on this run, 2 x 24 B (the size of a
    // Vec<f64>, asserted below) over the 776 B before, and the buffers 41 x 48 B
    // = 2.0 kB more (65.9 to 67.9 kB, the total 73.8 to 75.8 kB)
    assert_eq!(std::mem::size_of::<Vec<f64>>(), 24);
    let o = run(&[&"run", &sc, &"--out", &out, &"--max-memory", &"1K"], &[]);
    assert_eq!(o.status.code(), Some(2));
    assert_eq!(
        stderr(&o),
        format!(
            "involve run: {}: refused: the frames would take more than the limit: frame buffers \
             67.9 kB (41 frames x (832 B trajectory + 824 B tendon arrays)), writing 7.9 kB \
             (the largest array, 3.9 kB, gathered and encoded): 75.8 kB against --max-memory 1.0 \
             kB; raise it with --max-memory SIZE, or lower the duration or the output rate\n",
            sc.display()
        )
    );
    assert!(names(&out).is_empty(), "{:?}", names(&out));
    // --dry-run: the same numbers on stdout, nothing written, no --out needed
    let o = run(&[&"run", &sc, &"--dry-run"], &[]);
    assert!(o.status.success(), "{}", stderr(&o));
    let text = String::from_utf8_lossy(&o.stdout).into_owned();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines[0],
        format!(
            "{}: frame buffers 67.9 kB (41 frames x (832 B trajectory + 824 B tendon arrays)), \
             writing 7.9 kB (the largest array, 3.9 kB, gathered and encoded): 75.8 kB against \
             --max-memory 4.3 GB",
            sc.display()
        )
    );
    // the meshes' total beside it (rung AL.11): A and B, 12 facets each
    assert_eq!(
        lines[1],
        format!(
            "{}: meshes 10.3 kB ({} B: 2 meshes, 24 facets x {} B, each facet with its tree) \
             against the cap 4.3 GB ({} B, involve limits: mesh.memory_most)",
            sc.display(),
            24 * involve_scene::stl::FACET_BYTES,
            involve_scene::stl::FACET_BYTES,
            involve_scene::stl::MESHES_MOST
        )
    );
    // the address space against `ulimit -v` (rung AL.12; its arithmetic held in resources.rs)
    let address = format!("{}: address space ", sc.display());
    // the facets, and with the start checks the largest guide's samples (the face `land`, flat:
    // its first pass alone, attempt 3 of the rung)
    let counted = " B, 24 facets x ";
    assert!(
        lines[2].starts_with(&address)
            && lines[2].contains(counted)
            && lines[2].contains(" B and the largest guide's ")
            && lines[2].contains(" samples x "),
        "{}",
        lines[2]
    );
    #[cfg(target_os = "linux")]
    assert!(
        lines[3].starts_with(&format!("{}: the model, built, holds ", sc.display()))
            && lines[3].contains(" now: the run's peak is about "),
        "{}",
        lines[3]
    );
    let o = run(&[&"run", &sc, &"--dry-run", &"--max-memory", &"1K"], &[]);
    assert_eq!(o.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&o.stdout)
            .ends_with(": a run would be refused: raise --max-memory to run it\n")
    );
    // a dry run makes the start checks as the run would: a guide off its
    // mesh refuses it (2), nothing written
    let broken = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T2/r4_broken");
    let text = std::fs::read_to_string(broken.join("scene.json")).unwrap();
    let meshes = broken.parent().unwrap().join("meshes");
    let text = text.replace("\"../meshes/", &format!("\"{}/", meshes.display()));
    let at = text.find("\"guides\": [").unwrap() + "\"guides\": [".len();
    let far = "{\"kind\": \"face\", \"name\": \"nowhere\", \"point\": [0.5, 0.5, 0.5], \
               \"normal\": [0, 0, 1], \"ref\": [1, 0, 0], \"radius_in\": 0.0, \"radius_out\": \
               0.002, \"a0\": 0.0, \"a1\": 6.283185307179586},";
    let refused = d.join("refused.json");
    std::fs::write(&refused, format!("{}{far}{}", &text[..at], &text[at..])).unwrap();
    let o = run(&[&"run", &refused, &"--dry-run"], &[]);
    assert_eq!(o.status.code(), Some(2));
    assert!(
        stderr(&o).ends_with(&format!(
            "involve run: {}: the start checks refuse it\n",
            refused.display()
        )),
        "{}",
        stderr(&o)
    );
    assert_eq!(o.stdout, b"");
}

#[test]
fn the_progress_line_is_drawn_only_when_asked_or_on_a_terminal() {
    let d = tmp("v4-progress");
    let sc = stop_scene();
    // stderr is a pipe here: no line unless --progress
    let o = run(&[&"run", &sc, &"--out", &d.join("a")], &[]);
    assert!(o.status.success());
    assert_eq!(stderr(&o), "");
    let o = run(&[&"run", &sc, &"--out", &d.join("b"), &"--progress"], &[]);
    assert!(o.status.success());
    let e = stderr(&o);
    // drawn at the first step at least, then cleared before the result
    assert!(e.starts_with("\rt 0.000 / 0.200 s | 1 steps | "), "{e:?}");
    assert!(
        e.contains(" Newton iterations | ") && e.contains(" steps/s | ETA "),
        "{e:?}"
    );
    assert!(e.ends_with('\r') && !e.contains('\n'), "{e:?}");
    let o = run(&[&"run", &sc, &"--out", &d.join("c"), &"-q"], &[]);
    assert!(o.status.success());
    assert_eq!(stderr(&o), "");
}

/// The dry run's meshes line for a scene and for the same scene packed
/// (rung AL.11): an `.iscene`'s meshes are members, counted from their
/// bytes, a loose scene's from its files; the same total either way.
#[test]
fn the_dry_runs_meshes_line_is_the_same_packed() {
    let d = tmp("al11-packed");
    std::fs::create_dir_all(&d).unwrap();
    let sc = stop_scene();
    let packed = d.join("stop.iscene");
    let o = run(&[&"pack", &sc, &"-o", &packed], &[]);
    assert!(o.status.success(), "{}", stderr(&o));
    let line = |scene: &Path| {
        let o = run(&[&"run", &scene, &"--dry-run"], &[]);
        assert!(o.status.success(), "{}", stderr(&o));
        let text = String::from_utf8_lossy(&o.stdout).into_owned();
        text.lines()
            .find_map(|l| l.split_once(": meshes ").map(|(_, t)| t.to_string()))
            .unwrap_or_else(|| panic!("no meshes line: {text}"))
    };
    let loose = line(&sc);
    // T1/stop's A and B, 12 facets each
    let bytes = 24 * involve_scene::stl::FACET_BYTES;
    assert!(
        loose.starts_with(&format!("10.3 kB ({bytes} B: 2 meshes, 24 facets x ")),
        "{loose}"
    );
    assert_eq!(line(&packed), loose);
}

/// A binary STL of `n` facets at `p` as a sparse file: its header and a
/// first record whose x is NaN, the rest never written.  The reader would
/// refuse it (65) at its first record; the mesh cap sizes it from the
/// header and the length alone.
fn sparse_stl(p: &Path, n: u64) {
    use std::io::Write;
    let f = std::fs::File::create(p).unwrap();
    f.set_len(84 + 50 * n).unwrap();
    let mut head = vec![0u8; 84 + 50];
    head[80..84].copy_from_slice(&u32::try_from(n).unwrap().to_le_bytes());
    head[84 + 12..84 + 16].copy_from_slice(&f32::NAN.to_le_bytes());
    let mut f = std::fs::OpenOptions::new().write(true).open(p).unwrap();
    f.write_all(&head).unwrap();
}

/// A scene whose meshes would take more than `mesh.memory_most` (rung
/// AL.11, 1.26.0's item 4): refused before any mesh is read (its meshes'
/// first records are NaN, which the reader refuses with 65), with the
/// total, the cap and the largest mesh named, by `run`, its `--dry-run`
/// and `check`, and since rung AL.13 (AL.11's verifier's note 2) by `pack`,
/// with its checks and with `--no-check`, in the same words and status;
/// nothing written.  `involve guides` refuses one such mesh given alone,
/// its line saying "1 mesh".
#[test]
fn a_scene_whose_meshes_pass_their_cap_is_refused_before_they_are_read() {
    use involve_scene::stl::{FACET_BYTES, MESHES_MOST};
    let d = tmp("al11-meshes");
    std::fs::create_dir_all(&d).unwrap();
    let text = std::fs::read_to_string(stop_scene()).unwrap();
    let sc = d.join("scene.json");
    std::fs::write(
        &sc,
        text.replace("\"mesh\": \"B.stl\"", "\"mesh\": \"C.stl\""),
    )
    .unwrap();
    // half the cap's facets and one more each, A one more again: A is the largest
    let half = MESHES_MOST / FACET_BYTES / 2 + 1;
    sparse_stl(&d.join("A.stl"), half + 1);
    sparse_stl(&d.join("C.stl"), half);
    let (facets, total) = (2 * half + 1, (2 * half + 1) * FACET_BYTES);
    assert!(total > MESHES_MOST && total < 10 * MESHES_MOST);
    // as `estimate::human` writes a size of gigabytes: a decimal to one place
    let gb = |b: u64| {
        format!(
            "{:.1} GB",
            f64::from(u32::try_from(b / 1_000_000).unwrap()) / 1e3
        )
    };
    let why = format!(
        "refused: its meshes would take more than the cap: meshes {} ({total} B: 2 meshes, \
         {facets} facets x {FACET_BYTES} B, each facet with its tree) against the cap {} \
         ({MESHES_MOST} B, involve limits: mesh.memory_most); the largest, bodies[0](A).mesh \
         {}, {} facets; decimate the largest meshes (fewer facets), or leave a mesh out of a \
         body the run does not need it on\n",
        gb(total),
        gb(MESHES_MOST),
        d.join("A.stl").display(),
        half + 1
    );
    let out = d.join("out");
    let packed = d.join("packed.iscene");
    for (cmd, args) in [
        (
            "run",
            vec![&sc as &dyn AsRef<std::ffi::OsStr>, &"--out", &out],
        ),
        ("run", vec![&sc, &"--dry-run"]),
        ("check", vec![&sc]),
        ("pack", vec![&sc, &"-o", &packed]),
        ("pack", vec![&sc, &"-o", &packed, &"--no-check"]),
    ] {
        let mut a: Vec<&dyn AsRef<std::ffi::OsStr>> = vec![&cmd];
        a.extend(args);
        let o = run(&a, &[]);
        assert_eq!(o.status.code(), Some(2), "{cmd}: {}", stderr(&o));
        assert_eq!(
            stderr(&o),
            format!("involve {cmd}: {}: {why}", sc.display())
        );
        assert_eq!(o.stdout, b"", "{cmd}");
    }
    assert!(!out.exists(), "a refused run made its folder");
    assert!(!packed.exists(), "a refused pack wrote its file");
    // one mesh past the cap given to the fitter alone: refused before it is read, "1 mesh"
    let one = MESHES_MOST / FACET_BYTES + 1;
    let alone = d.join("G.stl");
    sparse_stl(&alone, one);
    let o = run(&[&"guides", &alone], &[]);
    assert_eq!(o.status.code(), Some(2), "{}", stderr(&o));
    assert_eq!(
        stderr(&o),
        format!(
            "involve guides: {}: refused: its meshes would take more than the cap: meshes {} \
             ({} B: 1 mesh, {one} facets x {FACET_BYTES} B, each facet with its tree) against \
             the cap {} ({MESHES_MOST} B, involve limits: mesh.memory_most); decimate the mesh \
             (fewer facets)\n",
            alone.display(),
            gb(one * FACET_BYTES),
            one * FACET_BYTES,
            gb(MESHES_MOST)
        )
    );
    assert_eq!(o.stdout, b"");
}

/// `involve export` reads no mesh (rung AL.13, AL.11's verifier's note 2
/// named it among the readers of meshes the cap did not hold): a run's
/// tables are its npz members, and a container opens with its manifest and
/// its scene alone, so the mesh cap has nothing to bound there.  Shown on
/// 8-mesh's run packed again with its mesh member replaced by a file the
/// mesh reader refuses (65): export writes its table all the same, and
/// pack's line says "1 mesh".
#[test]
fn export_reads_no_mesh_so_the_cap_has_nothing_to_hold_there() {
    let d = tmp("al13-export");
    std::fs::create_dir_all(&d).unwrap();
    let sc = involve_testkit::repo_root().join("docs/examples/8-mesh/scene.json");
    let r = d.join("r");
    let o = run(&[&"run", &sc, &"--out", &r], &[]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    let u = d.join("u");
    let o = run(&[&"unpack", &r.join("8-mesh.isim"), &"-o", &u], &[]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    std::fs::write(u.join("meshes/post.stl"), "solid x\nnot an stl\n").unwrap();
    let packed = d.join("p.isim");
    let o = run(&[&"pack", &u, &"-o", &packed, &"--no-check"], &[]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    let said = String::from_utf8_lossy(&o.stdout).into_owned();
    assert!(said.contains(" members (1 mesh), "), "{said}");
    let o = run(&[&"check", &packed], &[]);
    assert_eq!(
        o.status.code(),
        Some(65),
        "the mesh is refused where read: {}",
        stderr(&o)
    );
    let csv = d.join("t.csv");
    let o = run(&[&"export", &packed, &"-o", &csv], &[]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    assert!(
        std::fs::read_to_string(&csv)
            .unwrap()
            .starts_with("t (s),frame,")
    );
}

/// A scene of one mesh is said to have "1 mesh" by `run --dry-run` (rung
/// AL.13, AL.11's verifier's note 4: it said "1 meshes"): 8-mesh's post.
#[test]
fn a_scene_of_one_mesh_is_said_to_have_one_mesh() {
    let sc = involve_testkit::repo_root().join("docs/examples/8-mesh/scene.json");
    let o = run(&[&"run", &sc, &"--dry-run"], &[]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    let text = String::from_utf8_lossy(&o.stdout);
    let line = text
        .lines()
        .find(|l| l.contains(": meshes "))
        .unwrap_or_else(|| panic!("the meshes' line: {text}"));
    println!("{line}");
    assert!(
        line.contains(" B: 1 mesh, ") && !line.contains("meshes, "),
        "{line}"
    );
}

/// The meshes' total `--dry-run` prints for mk2's cycle (the reference
/// set's L5, nine meshes of 235,602 facets) against the heap's peak of the
/// same dry run (rung AL.11's acceptance: within a fifth), the peak counted
/// by AL.3's `tests/fixtures/scale/counters/peakheap.c` (preloaded; DHAT's t-gmax to
/// the byte, `tests/fixtures/scale/at4gb.csv`'s pairs), so the test needs `cc`, as the
/// budgets' stress test does.  The meshes are the peak's most: the rest is
/// the model, its frames not yet made.
#[cfg(target_os = "linux")]
#[test]
fn the_meshes_estimate_is_within_a_fifth_of_the_heaps_peak_on_mk2() {
    let Some(root) = involve_testkit::reference("the meshes' estimate on L5/cycle") else {
        return;
    };
    let d = tmp("al11-mk2");
    std::fs::create_dir_all(&d).unwrap();
    let so = d.join("peakheap.so");
    let cc = Command::new("cc")
        .args(["-O2", "-Wall", "-Werror", "-shared", "-fPIC", "-o"])
        .arg(&so)
        .arg(involve_testkit::repo_root().join("tests/fixtures/scale/counters/peakheap.c"))
        .output()
        .expect("cc runs (the test compiles tests/fixtures/scale/counters/peakheap.c)");
    assert!(
        cc.status.success(),
        "cc: {}",
        String::from_utf8_lossy(&cc.stderr)
    );
    let sc = common::current(&root.join("L5/cycle/scene.json"));
    let o = run(
        &[&"run", &sc, &"--dry-run"],
        &[("LD_PRELOAD", so.to_str().unwrap())],
    );
    assert!(o.status.success(), "{}", stderr(&o));
    let text = String::from_utf8_lossy(&o.stdout).into_owned();
    let estimate: f64 = text
        .split(" B: ")
        .next()
        .and_then(|t| t.rsplit('(').next())
        .and_then(|t| t.parse().ok())
        .unwrap_or_else(|| panic!("{text}"));
    let e = stderr(&o);
    let peak: f64 = e
        .lines()
        .find_map(|l| l.strip_prefix("peakheap: t-gmax "))
        .and_then(|l| l.split(' ').next())
        .and_then(|l| l.parse().ok())
        .unwrap_or_else(|| panic!("{e}"));
    let off = (estimate - peak) / peak;
    eprintln!(
        "mk2's cycle: the meshes' estimate {estimate:.0} B, the dry run's heap peak {peak:.0} B, \
         {:+.2} %",
        off * 100.0
    );
    assert!(
        off.abs() <= 0.2,
        "estimate {estimate} against peak {peak}: {off}"
    );
}

/// The estimate `--dry-run` prints for L5's three cycles against the peak
/// the run itself measures (`VmHWM`): within 20 % (the rung's acceptance).
#[cfg(target_os = "linux")]
#[test]
fn the_estimate_is_within_a_fifth_of_the_peak_on_cycles3() {
    let Some(root) = involve_testkit::reference("the estimate on L5/cycles3") else {
        return;
    };
    let sc = common::current(&root.join("L5/cycles3/scene.json"));
    let o = run(&[&"run", &sc, &"--dry-run"], &[]);
    assert!(o.status.success(), "{}", stderr(&o));
    let text = String::from_utf8_lossy(&o.stdout).into_owned();
    let mb = text
        .split("the run's peak is about ")
        .nth(1)
        .and_then(|t| t.strip_suffix(" MB\n"))
        .and_then(|t| t.parse::<f64>().ok())
        .unwrap_or_else(|| panic!("{text}"));
    let out = tmp("v4-cycles3");
    let o = run(
        &[&"run", &sc, &"--out", &out.join("run")],
        &[("INVOLVE_TEST_REPORT_PEAK", "1")],
    );
    assert!(o.status.success(), "{}", stderr(&o));
    let e = stderr(&o);
    let peak: f64 = e
        .lines()
        .find_map(|l| l.strip_prefix("involve: peak resident "))
        .and_then(|l| l.strip_suffix(" bytes"))
        .and_then(|l| l.parse().ok())
        .unwrap_or_else(|| panic!("{e}"));
    let est = mb * 1e6;
    let off = (est - peak) / peak;
    eprintln!(
        "cycles3: estimate {est:.0} B, peak {peak:.0} B, {:+.1} %",
        off * 100.0
    );
    assert!(
        off.abs() <= 0.2,
        "estimate {est} against peak {peak}: {off}"
    );
}

/// The start checks' dense resampling past its cap (V.F's finding): a
/// cylinder guide 0.1 mm off a coarse mesh is refused in a fraction of a
/// second with the warning naming the count, not resampled at 20.6 million
/// points (2.7 GB, 10 s).
#[test]
fn a_guide_far_off_a_coarse_mesh_is_not_resampled_past_the_cap() {
    let Some(root) = involve_testkit::reference("the dense resampling cap on L5/cycle") else {
        return;
    };
    let d = tmp("v4-dense");
    let text = std::fs::read_to_string(root.join("L5/cycle/scene.json")).unwrap();
    let meshes = root.join("L5/meshes");
    let text = text.replace("\"../meshes/", &format!("\"{}/", meshes.display()));
    let guide = "{\"kind\": \"cylinder\", \"name\": \"far\", \"point\": [0, 0, 0], \"axis\": \
                 [0, 0, 1], \"ref\": [1, 0, 0], \"radius\": 0.0091, \"z0\": 0.0, \"z1\": 0.197, \
                 \"a0\": 0.0, \"a1\": 6.283185307179586}";
    // A is the scene's first body; its guides' list opens after its name
    let at = text.find("\"guides\": [").unwrap() + "\"guides\": [".len();
    let edited = format!("{}{guide},{}", &text[..at], &text[at..]);
    // the edited reference scene written as version 19 (rung AN.6: the check command refuses
    // the reference set's version; `Scene::to_json` keeps every element, the guide too)
    let edited = involve_scene::Scene::parse(&edited, None)
        .unwrap()
        .to_json();
    let sc = d.join("scene.json");
    std::fs::write(&sc, edited).unwrap();
    let t0 = std::time::Instant::now();
    let o = run(&[&"check", &sc], &[]);
    let secs = t0.elapsed().as_secs_f64();
    let e = stderr(&o);
    assert_eq!(o.status.code(), Some(2), "{e}");
    assert!(
        e.contains(
            "WARN guide_not_resampled: None / A: guide=0 name=far kind=cylinder \
             samples=20634192 most=4194304\n"
        ),
        "{e}"
    );
    assert!(
        e.contains("guide_off_mesh: None / A: guide=0 name=far kind=cylinder"),
        "{e}"
    );
    assert!(secs < 10.0, "{secs} s");
}

/// Rung P.2 (P.1's verifier's fault 6): a telemetry file that cannot be opened (a directory that is
/// not there) or written (`/dev/full`) is said once on stderr, naming it and why, and the run goes
/// on: exit 0, its four files written.  The scene is a weight caught on a heavily damped cord,
/// whose step is split (one `solver.split` event and the locate's), so `/dev/full` meets a write.
/// A run with no events (`T1/stop`) leaves the file there and empty.
#[test]
fn a_telemetry_file_that_cannot_be_written_is_said_and_the_run_goes_on() {
    let d = tmp("telemetry");
    std::fs::create_dir_all(&d).unwrap();
    let scene = d.join("scene.json");
    std::fs::write(
        &scene,
        r#"{"involve_scene": 19,
 "bodies": [{"name": "Hook", "kind": "fixed"},
  {"name": "Weight", "kind": "slide", "position": [0, 0, -0.1], "axis": [0, 0, -1], "mass": 0.2}],
 "cords": [{"name": "cord", "EA": 20000, "diameter": 0.001, "damping": 0.02, "slack": 0.005,
  "nodes": [{"type": "end", "body": "Hook", "point": [0, 0, 0]},
            {"type": "end", "body": "Weight", "point": [0, 0, 0]}]}],
 "scenario": {"duration": 0.05, "output_rate": 1000}}"#,
    )
    .unwrap();
    for (path, what) in [
        ("/nonexistent/involve-p2/t.jsonl", "opened"),
        ("/dev/full", "written"),
    ] {
        let out = d.join(format!("o_{what}"));
        let o = run(
            &[&"run", &scene, &"--out", &out, &"-q", &"--force"],
            &[("INVOLVE_TELEMETRY", path)],
        );
        let e = stderr(&o);
        assert!(o.status.success(), "{path}: {e}");
        assert_eq!(e.matches("INVOLVE_TELEMETRY").count(), 1, "{path}: {e}");
        assert!(
            e.contains(&format!("{path} cannot be {what}")),
            "{path}: {e}"
        );
        let isim = format!("{}.isim", involve_container::default_name(&scene));
        assert_eq!(names(&out), and(&FOUR, &[&isim]));
    }
    let t = d.join("none.jsonl");
    let _ = std::fs::remove_file(&t);
    let o = run(
        &[
            &"run",
            &stop_scene(),
            &"--out",
            &d.join("o_stop"),
            &"-q",
            &"--force",
        ],
        &[("INVOLVE_TELEMETRY", t.to_str().unwrap())],
    );
    assert!(o.status.success(), "{}", stderr(&o));
    assert!(!stderr(&o).contains("INVOLVE_TELEMETRY"));
    assert_eq!(std::fs::metadata(&t).unwrap().len(), 0);
}

/// The stop names its row (rung AJ.1, goal-v1.23.1's item 1), and since rung AI.2 (1.24.0's
/// item 1) both attempts: the rigid step's at the halving's floor, and its regularized
/// fallback's, tried there after the rescue (`Solver::regularize`), each its worst row in the
/// same words: its kind and element by the scene's names, its residual, and its ratio to
/// float64's floor, which a residual that is real (not roundoff) leaves above 1; since rung
/// AM.11 the rigid step's row, a coupling's loss row stalled at its box's corner, says the
/// corner in place of the ratio.
///
/// The scene is GitHub #10's worm turntable (`tests/stall/worm_overhauled.json`, exhibit
/// 0014's full scene written fresh from its numbers, its meshes left out: no body has a
/// guide): a self-locking worm (efficiency 0.3) whose table, carrying a slug off its axle
/// and a drag, overhauls it and runs into the band's far edge.  The owner's ruling on AI.7
/// accepts it as a configuration with no rigid answer below a step of about 6e-5 s (a
/// negative effective inertia), which the regularized fallback does not take either (the
/// smooth law reaches the coupling's loss row too, and the regularized step still fails, on
/// the table's drag), so the run stops at 1.343513 s
/// and the message names both attempts: the rigid step's on the coupling's loss row, the
/// regularized step's on the table's drag.  Until rung AI.2 this test ran #15's latch
/// (triage 0019), in AI.2's first form #19's jam (triage 0023), and from AI.5 to AI.7 #23's
/// tote on four coplanar pads (`tests/design/contact/coplanar_four`), each of which the
/// step now finishes (the tote since rung AI.8, its pads one patch).
#[test]
fn a_stop_that_does_not_converge_names_its_worst_row() {
    let scene = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/stall/worm_overhauled.json");
    let out = tmp("stall_row").join("run.isim");
    let o = run(&[&"run", &scene, &"--out", &out, &"-q", &"--force"], &[]);
    let e = stderr(&o);
    assert_eq!(o.status.code(), Some(1), "{e}");
    let prefix = "TendonError: t = 1.34351 s: the step does not converge at h = 3.91e-07 s: ";
    let at = e
        .find(prefix)
        .unwrap_or_else(|| panic!("1.23.0's words: {e}"));
    let tail = e[at + prefix.len()..].trim_end();
    // the two attempts (rung AI.2): the rigid step's, then its regularized step's
    let second = "; nor does its regularized step (every friction row on the smooth law): ";
    let (tail, soft) = tail
        .split_once(second)
        .unwrap_or_else(|| panic!("the regularized step's attempt: {tail}"));
    let soft_row = "its worst row is the friction row of body \"Table\", residual ";
    let soft_rest = soft
        .strip_prefix(soft_row)
        .unwrap_or_else(|| panic!("the regularized step's row: {soft}"));
    let (soft_resid, soft_floor) = soft_rest
        .split_once(", ")
        .unwrap_or_else(|| panic!("{soft}"));
    let soft_resid: f64 = soft_resid
        .parse()
        .unwrap_or_else(|_| panic!("the regularized step's residual: {soft}"));
    assert!(soft_resid > 0.0 && soft_resid.is_finite(), "{soft}");
    assert!(
        soft_floor.starts_with("not at float64's floor (") && soft_floor.ends_with(" times it)"),
        "the regularized step's floor: {soft}"
    );
    let row = "its worst row is the coupling loss row of coupling \"worm\", residual ";
    let rest = tail
        .strip_prefix(row)
        .unwrap_or_else(|| panic!("the row: {tail}"));
    let (resid, floor) = rest.split_once(", ").unwrap_or_else(|| panic!("{tail}"));
    let resid: f64 = resid
        .parse()
        .unwrap_or_else(|_| panic!("the residual: {tail}"));
    assert!(resid > 0.0 && resid.is_finite(), "{tail}");
    // (rung AM.11) the loss row stalls at its box's corner, the worm still turning: the corner's
    // words in place of the floor ratio, 2.17e15 there, which said nothing (rung AM.5's record)
    assert_eq!(
        floor,
        "at its friction's corner (its stick and its slip leave the same residual, body \"Worm\" \
         turning): a self-locking mesh driven past its hold, which neither newton_tol nor a \
         smaller step settles (docs/model.md, \"A self-locking mesh driven past its hold\")",
        "the rigid step's words: {tail}"
    );
    // docs/model.md ("The step") quotes this run's row, its words between "its worst row is "
    // and ", residual", in a code span broken across lines: the page holds them as the run
    // prints them (ground rule 9)
    let page =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/model.md"))
            .unwrap();
    let flat = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
    let said = &row["its worst row is ".len()..row.len() - ", residual ".len()];
    assert!(
        flat(&page).contains(&format!("`{}`", flat(said))),
        "docs/model.md does not quote the run's `{said}`"
    );
}

/// Rung AN.6 (2.0.0's item 2, decision 9): a scene written for an earlier
/// version of the format is refused by every input command (`run`, `check`,
/// `pack`, loose or packed) before anything is read or written: exit 65, the
/// field `involve_scene` and the value found, every earlier version by
/// number, and the one remedy, `involve migrate` with the file's own path;
/// and that remedy, run, gives a scene the same commands take.  The scene is
/// the smoke subset's `T1/stop` as the old writer wrote it (its old written
/// form, `Scene::legacy_doc`), saying the last earlier version
/// (`STRICT_SCENE_VERSION`, 18).
#[test]
fn a_scene_of_an_earlier_version_is_refused_naming_involve_migrate() {
    let d = tmp("earlier");
    std::fs::create_dir_all(&d).unwrap();
    let src = stop_scene();
    for e in std::fs::read_dir(src.parent().unwrap()).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "stl") {
            std::fs::copy(&p, d.join(p.file_name().unwrap())).unwrap();
        }
    }
    let sc = involve_scene::Scene::load(&src).unwrap();
    let mut old = sc.legacy_doc().into_owned();
    let involve_scene::json::Json::Object(top) = &mut old else {
        panic!("a scene is an object")
    };
    let last = involve_scene::STRICT_SCENE_VERSION;
    assert_eq!(
        last + 1,
        involve_scene::FORMAT_VERSION,
        "18 is the last earlier version"
    );
    top[0] = ("involve_scene".into(), involve_scene::json::Json::Int(last));
    let scene = d.join("scene.json");
    std::fs::write(
        &scene,
        involve_scene::json::dumps(&old, &involve_scene::json::DumpOptions::scene()),
    )
    .unwrap();
    let shown = scene.display().to_string();
    let every: Vec<String> = involve_scene::READ_VERSIONS
        .iter()
        .map(ToString::to_string)
        .collect();
    let refused = |o: &Output, what: &str| {
        let e = stderr(o);
        assert_eq!(o.status.code(), Some(65), "{what}: {e}");
        for want in [
            "involve_scene: expected the scene format's version 19",
            &format!("versions {} are an earlier format", every.join(", ")),
            &format!("found {last}"),
            "which `involve migrate` rewrites",
            &format!("adjust: run `involve migrate {shown}`"),
        ] {
            assert!(e.contains(want), "{what}: {want:?} not in {e}");
        }
        e
    };
    let out = d.join("out");
    let e = refused(&run(&[&"run", &scene, &"--out", &out], &[]), "run");
    assert!(e.starts_with("involve run: "), "{e}");
    assert!(
        !out.exists(),
        "a refused run writes nothing: {:?}",
        names(&out)
    );
    refused(&run(&[&"check", &scene], &[]), "check");
    let packed = d.join("x.iscene");
    refused(&run(&[&"pack", &scene, &"-o", &packed], &[]), "pack");
    refused(
        &run(&[&"pack", &scene, &"-o", &packed, &"--no-check"], &[]),
        "pack --no-check",
    );
    assert!(!packed.exists(), "a refused pack writes nothing");
    // packed by the library, which reads every version (as a run's reader does): the
    // container's scene is refused by run and check, naming the container
    involve_container::pack(&scene, &packed, None).unwrap();
    let o = run(&[&"run", &packed, &"--out", &d.join("p.isim")], &[]);
    let e = stderr(&o);
    assert_eq!(o.status.code(), Some(65), "{e}");
    assert!(
        e.contains("involve_scene") && e.contains(&format!("involve migrate {}", packed.display())),
        "{e}"
    );
    // the remedy: migrated in place, the scene runs
    let m = run(&[&"migrate", &scene], &[]);
    assert_eq!(m.status.code(), Some(0), "{}", stderr(&m));
    let o = run(&[&"run", &scene, &"--out", &out, &"-q"], &[]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    let _ = std::fs::remove_dir_all(&d);
}
