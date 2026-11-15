//! The solver's telemetry (CLAUDE.md, Telemetry; rung P.1, GOAL.md v1.5
//! item 1): one JSONL file per process, one event per line, `{"t": wall
//! seconds since the first event, "name", "kind", "value"}`.  The
//! environment variable `INVOLVE_TELEMETRY` turns it on and names the file
//! (appended to); unset, [`on`] is one read of a cell set once, and no
//! event's value is formatted.  A write that fails is dropped: telemetry
//! never changes a run.
//!
//! What writes to it: the solver's split of a step at a damped segment
//! coming taut (`solver.split`, one event a split: the step's start and
//! length, the cable and segment, the located instant, the strain there,
//! the solves spent locating it and the bracket's width), and each of the
//! locate's solves before it (`solver.locate`, rung P.2: the first part's
//! length and the strain at its end, both as shares of the step, and the
//! bracket after it).

use std::fmt::Write as _;
use std::io::Write as _;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

/// The sink: the clock's origin and the file, or None when off.
static SINK: OnceLock<Option<(Instant, Mutex<std::fs::File>)>> = OnceLock::new();

fn sink() -> Option<&'static (Instant, Mutex<std::fs::File>)> {
    SINK.get_or_init(|| {
        let path = std::env::var_os("INVOLVE_TELEMETRY")?;
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .ok()?;
        Some((Instant::now(), Mutex::new(file)))
    })
    .as_ref()
}

/// Whether telemetry is on (`INVOLVE_TELEMETRY` set and its file opened).
#[must_use]
pub fn on() -> bool {
    sink().is_some()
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
    if let Ok(mut f) = file.lock() {
        let _ = f.write_all(line.as_bytes());
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn strings_are_escaped() {
        assert_eq!(super::quoted("a\"b\\c\n"), "\"a\\\"b\\\\c\\u000a\"");
    }
}
