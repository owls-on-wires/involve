//! The solver's telemetry (rung P.1, 1.3.1's
//! item 1): one JSONL file per process, one event per line, `{"t": wall
//! seconds since the first event, "name", "kind", "value"}`.  The
//! environment variable `INVOLVE_TELEMETRY` turns it on and names the file
//! (appended to); unset, [`on`] is one read of a cell set once, and no
//! event's value is formatted.  Telemetry never changes a run: a file that
//! cannot be opened, or a write that fails, is said once on stderr, naming
//! the file and the reason, and the run goes on without it (rung P.2, P.1's
//! verifier's fault 6: it failed silently).  A run opens the file before
//! its first step ([`open`]), so with the variable set an empty file means
//! no events and a missing one a file that could not be made.
//!
//! What writes to it: the solver's split of a step at a damped segment
//! coming taut (`solver.split`, one event a split: the step's start and
//! length, the cable and segment, the located instant, the strain there,
//! the solves spent locating it and the bracket's width), and each of the
//! locate's solves before it (`solver.locate`, rung P.2: the first part's
//! length and the strain at its end, both as shares of the step, and the
//! bracket after it), a crossing taken whole (`solver.unsplit`: its slack
//! point located within `SPLIT_LEAST` of an end, or none found within
//! `SPLIT_ITERS` solves), and at a run's end, where any node slid,
//! the nodes' energy terms (`solver.node_terms`, rung P.2: `node`, the drag's
//! work in it, the stored energy damped cords carried over their nodes
//! booked as `damp`, losses against the tension difference, terms left to
//! the balance; `involve_tendon::NodeTerms`), and each step the solver's
//! rescue was given at the halving's floor (`solver.rescue`, rung G.3: the
//! step's start and length, whether it was solved, the passes and the Newton
//! iterations it spent; `Solver::rescue`), and since rung H.3 each step it
//! was given above the floor while a rescue that solved had the run armed
//! (the same event, its length over the floor's: `RESCUE_ARMED`).

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

/// The sink's file: the path it was opened at, and the file until a write
/// to it fails (None after: said once, nothing more written).
struct Sink {
    path: PathBuf,
    file: Option<std::fs::File>,
}

/// The sink: the clock's origin and the file, or None when off.
static SINK: OnceLock<Option<(Instant, Mutex<Sink>)>> = OnceLock::new();

fn sink() -> Option<&'static (Instant, Mutex<Sink>)> {
    SINK.get_or_init(|| {
        let path = PathBuf::from(std::env::var_os("INVOLVE_TELEMETRY")?);
        match std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            Ok(file) => Some((
                Instant::now(),
                Mutex::new(Sink {
                    path,
                    file: Some(file),
                }),
            )),
            Err(e) => {
                eprintln!("{}", cannot("opened", &path, &e));
                None
            }
        }
    })
    .as_ref()
}

/// The line a file that cannot be opened or written gets on stderr.
fn cannot(what: &str, path: &std::path::Path, e: &std::io::Error) -> String {
    format!(
        "involve: INVOLVE_TELEMETRY: {} cannot be {what} ({e}); the run goes on without telemetry",
        path.display()
    )
}

/// Whether telemetry is on (`INVOLVE_TELEMETRY` set and its file opened).
#[must_use]
pub fn on() -> bool {
    sink().is_some()
}

/// Opens the file where `INVOLVE_TELEMETRY` names one (once a process; the
/// run calls it before its first step), so that a run with no events
/// leaves it empty, and a file that cannot be made is said at the start.
pub fn open() {
    let _ = sink();
}

/// A JSON value for an event's `value` object.
#[derive(Clone, Debug)]
pub enum Val<'a> {
    /// A number (NaN and the infinities are written `null`).
    Num(f64),
    /// A count.
    Int(usize),
    /// A string.
    Str(&'a str),
}

/// `s` as a JSON string, quoted and escaped.
fn quoted(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// One event: `name` and `kind` (an event, a count, a timing), and its value
/// an object of `fields`.  Nothing when telemetry is off.
pub fn event(name: &str, kind: &str, fields: &[(&str, Val<'_>)]) {
    let Some((t0, file)) = sink() else {
        return;
    };
    let mut value = String::from("{");
    for (i, (k, v)) in fields.iter().enumerate() {
        if i > 0 {
            value.push_str(", ");
        }
        value.push_str(&quoted(k));
        value.push_str(": ");
        match v {
            Val::Num(x) if x.is_finite() => {
                let _ = write!(value, "{x:e}");
            }
            Val::Num(_) => value.push_str("null"),
            Val::Int(n) => {
                let _ = write!(value, "{n}");
            }
            Val::Str(s) => value.push_str(&quoted(s)),
        }
    }
    value.push('}');
    let line = format!(
        "{{\"t\": {:e}, \"name\": {}, \"kind\": {}, \"value\": {value}}}\n",
        t0.elapsed().as_secs_f64(),
        quoted(name),
        quoted(kind)
    );
    if let Ok(mut sk) = file.lock()
        && let Some(f) = sk.file.as_mut()
        && let Err(e) = f.write_all(line.as_bytes())
    {
        eprintln!("{}", cannot("written", &sk.path, &e));
        sk.file = None;
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn strings_are_escaped() {
        assert_eq!(super::quoted("a\"b\\c\n"), "\"a\\\"b\\\\c\\u000a\"");
    }
}
