//! Runs that fail well (rung V.4): where a run may write (the output
//! policy), the interrupt handler, the progress line, the caps and the
//! memory reckoning of `involve run`.  How the files themselves are
//! written whole or not at all is `involve_atomic`'s.
//!
//! - **The output policy** ([`claim`]): a run writes into a folder that is
//!   new or empty, or a new `.isim`; anything else is refused (74) unless
//!   `--force`, which removes only what `involve run` writes - the four
//!   files, a refusal's two, their `.part` files, the hidden folder an
//!   `.isim` is run in - and never the folder or anything else in it.  A
//!   `.part` left by a run that did not finish is named in the refusal and
//!   in what `--force` removes.  A folder run that packs (rung AG.2) also
//!   writes `DIR/NAME.isim`: `--force` replaces that one file (and its
//!   `.part`), and an `.isim` of another name in DIR is named in a note and
//!   left as it is.
//! - **Interruption** ([`install_interrupt_handler`]): the first SIGINT,
//!   SIGTERM or SIGHUP (Windows: Ctrl-C, Ctrl-Break, closing the console)
//!   sets a flag the run reads after every step; the step in progress
//!   finishes, every file is written and summary.md says `stopped:
//!   interrupted at t = ...`, exit 1.  A second one ends the process at
//!   once with [`EXIT_KILLED`]: whatever was being written stays a `.part`.
//!   The `ctrlc` crate (1.0.0's V.4 record) does both platforms' work
//!   without `unsafe` here.
//! - **Progress** ([`Progress`]): one line on stderr, rewritten in place
//!   four times a second - simulated time, steps, Newton iterations,
//!   steps a second, the time left - when stderr is a terminal and
//!   `--quiet` is not given, or always with `--progress`.
//! - **Caps**: `--max-steps N`, `--max-wall SECONDS` stop a run as an
//!   interruption does, summary.md naming the cap; more than `--max-frames`
//!   ([`DEFAULT_MAX_FRAMES`]) frames, or frames whose memory passes `--max-memory`
//!   ([`DEFAULT_MAX_MEMORY`]), are refused before the first frame.
//!
//! **Hidden test hooks** (environment variables, as `INVOLVE_TEST_PANIC`
//! is the viewer's): `INVOLVE_TEST_PAUSE_AT_STEP=N` holds the run after
//! its step N until an interrupt arrives (a test's harness then sends
//! SIGINT at a known step); `INVOLVE_TEST_PAUSE_IN_WRITE=1` holds the
//! writing after its first file until the process is signalled;
//! `INVOLVE_TEST_DISK_BYTES=N` lets the outputs write N bytes and then
//! fails them as a full disk does (`involve_atomic::set_byte_budget`);
//! `INVOLVE_TEST_REPORT_PEAK=1` prints the process's peak resident memory
//! after the run (Linux); `INVOLVE_TEST_NO_POSITIONS_REACH=1` (read by the solver itself) leaves
//! the body positions' reach out of the float floor's acceptance (rung
//! S.4: a test shows a run that needs it).  Each pause gives up after two
//! minutes.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use crate::{Failure, Target};

/// Exit status of a run ended by a second interrupt (128 + SIGINT, the
/// shell's own for a process a Ctrl-C ended): the files under their final
/// names are whole; one being written is left as `.part`.
pub const EXIT_KILLED: i32 = 130;

/// `--max-frames`' default, the most frames a run keeps (10^8, rung V.4;
/// a flag from rung V.9, the owner's ruling during V.7): a duration and
/// an output rate past it are refused before anything is built.  At a few
/// hundred bytes a frame 10^8 is tens of gigabytes, so `--max-memory`
/// refuses most such runs anyway; this cap is on the count, and a count
/// past it is nearly always a slip in the duration or the rate.
pub const DEFAULT_MAX_FRAMES: usize = 100_000_000;

/// The largest `--max-frames` takes: 2^32 - 1.  The viewer's frame chunks
/// (IVF1, `involve_viewer::frames`) number each frame with a `u32`, so a
/// run of more frames could be written but not shown; every frame index
/// below it is also exact in the f64 a frame's time is computed in.
pub const MAX_FRAMES_LIMIT: usize = u32::MAX as usize;

/// `--max-memory`'s default: 4 GiB for the frame buffers and their
/// writing.  The golden set's largest run (three cycles, 16,252
/// frames of 11.9 kB) takes 0.28 GB; an hour of the same at 1 kHz would
/// take 43 GB.  A fixed number, not a share of the machine's memory: the
/// same scene and flags are refused or run alike everywhere.
pub const DEFAULT_MAX_MEMORY: u64 = 4 << 30;

/// The longest `--max-wall` takes: 1e9 s (31 years).  Past it a
/// `Duration::from_secs_f64` of the flag still holds, but the cap could
/// never be reached, so a number that large is a slip (a unit, a missing
/// decimal point) and is refused (64) with this bound (rung M.4b, M.4a's
/// verifier's fault 3: it was a literal in the flag's parser, not in
/// `involve limits`).
pub const MAX_WALL_MOST: f64 = 1e9;

/// The least size `--max-memory` takes: one byte.
pub const MAX_MEMORY_LEAST: f64 = 1.0;

/// `--max-memory` takes a size below this (bytes): 9.2e18, under 2^63, so
/// the size is a whole number of bytes a `u64` holds and an `f64` reaches
/// exactly enough (the parser's range, [`MAX_MEMORY_LEAST`], this).
pub const MAX_MEMORY_BELOW: f64 = 9.2e18;

/// What a run that does not finish leaves: our final names, each with
/// `.part` (and, for an `.isim`, the hidden folder it is run in).
pub const OURS: [&str; 4] = involve_container::RUN_FILES;

/// Interrupts received since the process started.
static INTERRUPTS: AtomicUsize = AtomicUsize::new(0);

/// Whether an interrupt (SIGINT, SIGTERM, SIGHUP; Ctrl-C) has arrived.
#[must_use]
pub fn interrupted() -> bool {
    INTERRUPTS.load(Ordering::SeqCst) > 0
}

/// Installs the interrupt handler (the module docs), once per process.
///
/// # Errors
///
/// The platform refused the handler (another one is installed): the run
/// then goes on without it, and the caller says so.
pub fn install_interrupt_handler() -> Result<(), String> {
    static INSTALLED: std::sync::OnceLock<Result<(), String>> = std::sync::OnceLock::new();
    INSTALLED
        .get_or_init(|| {
            ctrlc::set_handler(|| {
                let n = INTERRUPTS.fetch_add(1, Ordering::SeqCst) + 1;
                let mut e = std::io::stderr();
                if n == 1 {
                    let _ = writeln!(
                        e,
                        "\ninvolve run: interrupted: finishing the step in progress, then writing \
                         every file (interrupt again to stop at once)"
                    );
                } else {
                    let _ = writeln!(
                        e,
                        "\ninvolve run: interrupted again: stopped at once; a file not yet \
                         renamed is left as .part (involve run --force removes it)"
                    );
                    let _ = e.flush();
                    std::process::exit(EXIT_KILLED);
                }
            })
            .map_err(|e| e.to_string())
        })
        .clone()
}

/// A hidden test hook's number (the module docs), if set and a number.
fn test_hook(name: &str) -> Option<u64> {
    std::env::var(name).ok().and_then(|v| v.parse().ok())
}

/// The step `INVOLVE_TEST_PAUSE_AT_STEP` holds the run after, if set.
#[must_use]
pub fn test_pause_step() -> Option<usize> {
    test_hook("INVOLVE_TEST_PAUSE_AT_STEP").and_then(|n| usize::try_from(n).ok())
}

/// Sets the outputs' byte budget from `INVOLVE_TEST_DISK_BYTES`, if set.
pub fn test_disk_budget() {
    if let Some(n) = test_hook("INVOLVE_TEST_DISK_BYTES") {
        involve_atomic::set_byte_budget(n);
    }
}

/// Waits until `done()` or two minutes, announcing `what` on the process's
/// stderr first (the test's harness waits for that line before it
/// signals; a run among several writes its own messages into a buffer
/// printed at the end, so the announcement bypasses it).
fn pause(what: &str, done: &dyn Fn() -> bool) {
    let mut err = std::io::stderr();
    let _ = writeln!(err, "involve: test pause {what}");
    let _ = err.flush();
    let t0 = Instant::now();
    while !done() && t0.elapsed() < Duration::from_secs(120) {
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// `INVOLVE_TEST_PAUSE_AT_STEP`: holds the run after its step `steps`
/// until an interrupt arrives.
pub fn pause_at_step(at: Option<usize>, steps: usize) {
    if at == Some(steps) {
        pause(&format!("at step {steps}"), &interrupted);
    }
}

/// `INVOLVE_TEST_PAUSE_IN_WRITE`: holds the writing after its first file
/// until the process is ended (a second interrupt, a kill).
pub fn pause_in_write() {
    if test_hook("INVOLVE_TEST_PAUSE_IN_WRITE") == Some(1) {
        pause("in the write", &|| false);
    }
}

/// The process's resident memory now and at its peak (bytes), from
/// `/proc/self/status` (`VmRSS`, `VmHWM`); `None` where there is no such
/// file (not Linux).
#[must_use]
pub fn resident() -> Option<(u64, u64)> {
    let s = std::fs::read_to_string("/proc/self/status").ok()?;
    let kb = |key: &str| -> Option<u64> {
        s.lines()
            .find_map(|l| l.strip_prefix(key))?
            .split_whitespace()
            .next()?
            .parse::<u64>()
            .ok()
            .map(|k| k * 1024)
    };
    Some((kb("VmRSS:")?, kb("VmHWM:")?))
}

/// `INVOLVE_TEST_REPORT_PEAK`: the peak resident memory on stderr.
pub fn report_peak(err: &mut dyn Write) {
    if test_hook("INVOLVE_TEST_REPORT_PEAK") == Some(1)
        && let Some((_, peak)) = resident()
    {
        let _ = writeln!(err, "involve: peak resident {peak} bytes");
    }
}

/// A size as `--max-memory` takes it: bytes, or a number with `K`, `M`,
/// `G` or `T` (powers of 1024; `KiB`, `MB` and the like read the same),
/// `512M`, `1.5G`, `16GiB`.
///
/// # Errors
///
/// Not a positive size.
pub fn parse_size(text: &str) -> Result<u64, String> {
    let bad = || format!("--max-memory {text:?}: a size such as 4G, 512M or 1073741824 (bytes)");
    let trimmed = text.trim();
    let digits = trimmed
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(trimmed.len());
    let (num, unit) = trimmed.split_at(digits);
    let number: f64 = num.parse().map_err(|_| bad())?;
    let shift = match unit.trim().to_ascii_uppercase().as_str() {
        "" | "B" => 0,
        "K" | "KB" | "KIB" => 10,
        "M" | "MB" | "MIB" => 20,
        "G" | "GB" | "GIB" => 30,
        "T" | "TB" | "TIB" => 40,
        _ => return Err(bad()),
    };
    let size = number * f64::from(1u32 << (shift / 2)) * f64::from(1u32 << (shift - shift / 2));
    // a size of at least a byte and below 2^63 (a u64 that f64 holds); NaN
    // cannot come from the digits and dots above, and is outside the range
    if !(MAX_MEMORY_LEAST..MAX_MEMORY_BELOW).contains(&size) {
        return Err(bad());
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "size is in [1, 9.2e18): a whole number of bytes below 2^63 after floor"
    )]
    let b = size.floor() as u64;
    Ok(b)
}

/// The progress line (the module docs).
pub struct Progress {
    on: bool,
    t_end: f64,
    start: Instant,
    last: Option<Instant>,
    width: usize,
}

impl Progress {
    /// A progress line for a run to `t_end` (s), shown when `on`.
    #[must_use]
    pub fn new(on: bool, t_end: f64) -> Progress {
        Progress {
            on,
            t_end,
            start: Instant::now(),
            last: None,
            width: 0,
        }
    }

    /// After a step: the line rewritten if a quarter second has passed.
    #[expect(
        clippy::cast_precision_loss,
        reason = "step counts far below 2^53, shown to a whole number"
    )]
    pub fn tick(&mut self, sol: &involve_tendon::Solver, err: &mut dyn Write) {
        if !self.on
            || self
                .last
                .is_some_and(|l| l.elapsed() < Duration::from_millis(250))
        {
            return;
        }
        self.last = Some(Instant::now());
        let c = sol.counters;
        let secs = self.start.elapsed().as_secs_f64();
        let rate = if secs > 0.0 {
            c.steps as f64 / secs
        } else {
            0.0
        };
        let eta = if sol.t > 0.0 && secs > 0.0 {
            format!("{:.0} s", (self.t_end - sol.t).max(0.0) * secs / sol.t)
        } else {
            "?".into()
        };
        let line = progress_line(sol.t, self.t_end, c.steps, c.newton_iters, rate, &eta);
        let pad = self.width.saturating_sub(line.len());
        self.width = line.len();
        let _ = write!(err, "\r{line}{}", " ".repeat(pad));
        let _ = err.flush();
    }

    /// The line cleared, so what is printed next starts a clean line.
    pub fn clear(&mut self, err: &mut dyn Write) {
        if self.on && self.width > 0 {
            let _ = write!(err, "\r{}\r", " ".repeat(self.width));
            let _ = err.flush();
            self.width = 0;
        }
    }
}

/// The `.part` files of ours (and, for an `.isim`, its hidden run
/// folders) in `dir`, for the target `fname` (an `.isim`'s name) or the
/// four outputs (a folder target), and `packed`'s, the `NAME.isim` a
/// folder run packs into (rung AG.2).
fn leftovers(dir: &Path, sim: Option<&str>, packed: Option<&str>) -> Vec<PathBuf> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut v: Vec<PathBuf> = rd
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| match sim {
            Some(f) => {
                *n == involve_atomic::part_name(f)
                    || (n.starts_with(&format!(".{f}."))
                        && Path::new(n).extension().is_some_and(|e| e == "run"))
            }
            None => OURS
                .iter()
                .copied()
                .chain(packed)
                .any(|o| *n == involve_atomic::part_name(o)),
        })
        .map(|n| dir.join(n))
        .collect();
    v.sort();
    v
}

/// Removes `p`, a file or one of our run folders.
fn remove(p: &Path) -> std::io::Result<()> {
    if p.is_dir() {
        std::fs::remove_dir_all(p)
    } else {
        std::fs::remove_file(p)
    }
}

/// Makes sure `dir` exists and a file can be made in it, by making and
/// removing `probe` there (a read-only folder is found before the run,
/// not after it).
fn writable(dir: &Path, probe: &str) -> Result<(), Failure> {
    std::fs::create_dir_all(dir).map_err(|e| Failure::io(format!("{}: {e}", dir.display())))?;
    let p = dir.join(involve_atomic::part_name(probe));
    std::fs::File::create(&p).map_err(|e| Failure::io(format!("{}: {e}", p.display())))?;
    let _ = std::fs::remove_file(&p);
    Ok(())
}

/// Claims `target` for a run under the output policy (the module docs):
/// refused when it holds anything and `force` is not given; with `force`,
/// the `.part` files and run folders a run that did not finish left are
/// removed, each named on `err`.  The folder is made, and checked to take
/// a file.  `packed` is the `NAME.isim` a folder run also writes (rung
/// AG.2; `None` under `--no-pack` or for an `.isim` target): its `.part`
/// is ours too, and with `force` every other `.isim` in the folder is
/// named on `err` as left alone; under `--no-pack` (a folder, `packed`
/// `None`) every `.isim` there, `NAME.isim` included, is named so, since
/// none of them holds this run's files.
///
/// # Errors
///
/// [`crate::EXIT_IO`]: the target is not empty (or the `.isim` exists)
/// without `force`, it is not a folder (or is one, for an `.isim`), or it
/// cannot be made, read or written; the message names the path and the
/// system's error.
pub fn claim(
    target: &Target,
    packed: Option<&str>,
    force: bool,
    err: &mut dyn Write,
) -> Result<(), Failure> {
    let (dir, sim) = match target {
        Target::Folder(d) => (d.clone(), None),
        Target::Sim(f) => {
            let parent = f
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
            let fname = f
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            (parent, Some(fname))
        }
    };
    let shown = target.to_string();
    let packed = packed.filter(|_| sim.is_none());
    let left = leftovers(&dir, sim.as_deref(), packed);
    let names = |v: &[PathBuf]| {
        v.iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join(", ")
    };
    let note = if left.is_empty() {
        String::new()
    } else {
        format!("; a run that did not finish left {}", names(&left))
    };
    if sim.is_none() {
        if dir.exists() && !dir.is_dir() {
            // the system's own words for it, as for any path not made
            let e = std::fs::create_dir_all(&dir)
                .err()
                .map_or_else(|| "not a folder".into(), |e| e.to_string());
            return Err(Failure::io(format!("{shown}: {e}")));
        }
        if dir.is_dir() {
            let entries: Vec<String> = std::fs::read_dir(&dir)
                .map_err(|e| Failure::io(format!("{shown}: {e}")))?
                .filter_map(Result::ok)
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect();
            if !entries.is_empty() && !force {
                let mut sorted = entries.clone();
                sorted.sort();
                let more = sorted.len().saturating_sub(5);
                sorted.truncate(5);
                let list = if more > 0 {
                    format!("{} and {more} more", sorted.join(", "))
                } else {
                    sorted.join(", ")
                };
                let ours: Vec<&str> = OURS.iter().copied().chain(packed).collect();
                return Err(Failure::io(format!(
                    "{shown}: not empty ({list}){note}; --force replaces what involve run \
                     writes there ({} and their .part files) and leaves the rest",
                    ours.join(", ")
                )));
            }
            if force {
                note_other_isims(&dir, &entries, packed, err);
            }
        }
    } else {
        let f = PathBuf::from(&shown);
        if f.is_dir() {
            return Err(Failure::io(format!(
                "{shown}: a folder, not an .isim (give --out DIR for a folder)"
            )));
        }
        if f.exists() && !force {
            return Err(Failure::io(format!(
                "{shown}: exists{note}; --force replaces it"
            )));
        }
        if !left.is_empty() && !force {
            return Err(Failure::io(format!(
                "{shown}: a run that did not finish left {}; --force removes it",
                names(&left)
            )));
        }
    }
    for p in &left {
        match remove(p) {
            Ok(()) => {
                let _ = writeln!(
                    err,
                    "involve run: removed {}, left by a run that did not finish",
                    p.display()
                );
            }
            Err(e) => return Err(Failure::io(format!("{}: {e}", p.display()))),
        }
    }
    writable(&dir, sim.as_deref().unwrap_or(OURS[3]))
}

/// Names on `err` each `.isim` among `entries` (a folder run's `dir`)
/// that is not `packed`, the one this run packs (rung AG.2): an earlier
/// run's under another scene name, or a file put there, is never removed.
/// With `packed` `None` (`--no-pack`) every `.isim` is named, the one an
/// earlier packed run left under this scene's name too: the run replaces
/// the four files and not that `.isim`, which then holds the earlier run
/// (AG.2 attempt 3, the verifier's defect 1).
fn note_other_isims(dir: &Path, entries: &[String], packed: Option<&str>, err: &mut dyn Write) {
    let mut others: Vec<&String> = entries
        .iter()
        .filter(|n| {
            Some(n.as_str()) != packed && Path::new(n).extension().is_some_and(|e| e == "isim")
        })
        .collect();
    others.sort();
    for o in others {
        let why = packed.map_or_else(
            || "--no-pack packs none, so it does not hold this run's files".to_string(),
            |p| format!("this run packs {}", dir.join(p).display()),
        );
        let _ = writeln!(
            err,
            "involve run: note: {} is left as it is; {why}",
            dir.join(o).display()
        );
    }
}

/// After a run's files are renamed into `dir`: the files of ours a run
/// leaves that this one did not write (a refusal after a run: the old
/// npz files), removed, so the folder holds one result.  Only reached
/// with `--force`: without it the folder was empty.
pub fn remove_stale(dir: &Path, written: &[&str]) {
    for o in OURS {
        if !written.contains(&o) {
            let _ = std::fs::remove_file(dir.join(o));
        }
    }
}

/// The progress line's words: the simulated time, steps, Newton
/// iterations, steps a second and the time left (`involve help run`
/// names each, in this order; rung M.6, the stranger's walk 3, finding
/// 12: the help left out the Newton iterations).
fn progress_line(t: f64, t_end: f64, steps: usize, newton: usize, rate: f64, eta: &str) -> String {
    format!(
        "t {t:.3} / {t_end:.3} s | {steps} steps | {newton} Newton iterations | {rate:.0} steps/s | ETA {eta}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_as_written() {
        assert_eq!(parse_size("1024"), Ok(1024));
        assert_eq!(parse_size("4G"), Ok(4 << 30));
        assert_eq!(parse_size("512M"), Ok(512 << 20));
        assert_eq!(parse_size("1.5GiB"), Ok(3 << 29));
        assert_eq!(parse_size("2t"), Ok(2 << 40));
        for bad in ["", "G", "-1G", "0", "0.1", "1Q", "nan", "1e3", "99999999T"] {
            let e = parse_size(bad).unwrap_err();
            assert!(e.contains("a size such as 4G"), "{bad}: {e}");
        }
    }

    /// `involve help run` names each part of the progress line, in its
    /// order (rung M.6, the stranger's walk 3, finding 12).
    #[test]
    fn the_help_names_each_part_of_the_progress_line() {
        let line = progress_line(0.25, 1.0, 120, 360, 480.0, "2 s");
        let parts: Vec<&str> = line.split(" | ").collect();
        let named = [
            ("t 0.250 / 1.000 s", "simulated time"),
            ("120 steps", "steps"),
            ("360 Newton iterations", "Newton iterations"),
            ("480 steps/s", "steps a second"),
            ("ETA 2 s", "time left"),
        ];
        assert_eq!(parts, named.map(|(p, _)| p), "{line}");
        let help = crate::help::RUN
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let words = named.map(|(_, w)| w).join(", ");
        assert!(help.contains(&format!("one line ({words})")), "{help}");
    }
}
