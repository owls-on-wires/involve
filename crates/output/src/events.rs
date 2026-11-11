//! events.csv and summary.md (the Python engine's `involve/monitors.py`'s
//! `write_events_csv` and `write_summary`), and a refused start's pair
//! (`check.write_refusal`).
//!
//! events.csv is Python's `csv.writer` with its defaults: fields joined by
//! commas, a field quoted (`"`, a quote doubled) when it holds a comma, a
//! quote, a carriage return or a newline, every row ended by `\r\n`.  Its
//! columns are `time` (`%.6f` s), `kind` (the monitor), `where` (cable and
//! body joined by `/`) and `value` (the detail as `key=value` pairs, a
//! float with `%.6g`).  summary.md lists every event, grouped by monitor in
//! the order each monitor first fired, in time order within each, below
//! the run's notes.

use std::path::Path;

use involve_monitors::Event;

/// One CSV field as `csv.writer` (`QUOTE_MINIMAL`, the `excel` dialect)
/// writes it.
fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\r', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// The text of events.csv for `events`.
#[must_use]
pub fn events_csv(events: &[Event]) -> String {
    let mut out = String::from("time,kind,where,value\r\n");
    for e in events {
        let row = [
            format!("{:.6}", e.t),
            e.monitor.clone(),
            e.place(),
            e.values(),
        ];
        out.push_str(
            &row.iter()
                .map(|f| csv_field(f))
                .collect::<Vec<_>>()
                .join(","),
        );
        out.push_str("\r\n");
    }
    out
}

/// Writes events.csv (`write_events_csv`).
///
/// # Errors
///
/// The file cannot be written.
pub fn write_events_csv(events: &[Event], path: &Path) -> std::io::Result<()> {
    whole(path, events_csv(events).as_bytes())
}

/// `bytes` to `path` whole or not at all (`involve_atomic::write_file`),
/// the error an I/O error naming the file.
fn whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    involve_atomic::write_file(path, bytes)
        .map_err(|e| std::io::Error::new(e.source.kind(), e.to_string()))
}

/// The text of summary.md (`write_summary`): the title, the notes (each a
/// `- ` line), then every event grouped by monitor.
#[must_use]
pub fn summary_text(events: &[Event], title: &str, notes: &[String]) -> String {
    let mut by: Vec<(&str, Vec<&Event>)> = Vec::new();
    for e in events {
        match by.iter_mut().find(|(k, _)| *k == e.monitor) {
            Some((_, v)) => v.push(e),
            None => by.push((&e.monitor, vec![e])),
        }
    }
    let mut lines = vec![format!("# {title}"), String::new()];
    for n in notes {
        lines.push(format!("- {n}"));
    }
    if !notes.is_empty() {
        lines.push(String::new());
    }
    if events.is_empty() {
        lines.push("No events.".into());
    } else {
        lines.push(format!(
            "{} event(s): {}",
            events.len(),
            by.iter()
                .map(|(k, v)| format!("{k} x {}", v.len()))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    for (k, v) in &by {
        lines.push(String::new());
        lines.push(format!("## {k}"));
        lines.push(String::new());
        for e in v {
            lines.push(format!("- t = {:.6} s, {}: {}", e.t, e.place(), e.values()));
        }
    }
    lines.join("\n") + "\n"
}

/// Writes summary.md (`write_summary`).
///
/// # Errors
///
/// The file cannot be written.
pub fn write_summary(
    events: &[Event],
    path: &Path,
    title: &str,
    notes: &[String],
) -> std::io::Result<()> {
    whole(path, summary_text(events, title, notes).as_bytes())
}

/// Who refused a start, as the summary's last note names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefusedBy {
    /// The start checks: the note the reference set's refusals carry, to
    /// the byte (`(check.py / design.py)`, the frozen format's words).
    StartChecks,
    /// Involve's own design check (rung V.7).
    DesignCheck,
}

/// A refused start's summary notes: `notes`, then "REFUSED TO START:
/// `<kinds>` at t = 0", the kinds sorted (`check.write_refusal`'s), and
/// who refused it.
///
/// The kinds are those of the events that refused. Every start-check event
/// refuses, so there all of them are named (the frozen format, to the
/// byte). The design check's events also carry its WARNs (each with a
/// `level` detail), and a WARN never refuses, so only its `REFUSE` events'
/// classes are named; the WARNs stay in events.csv.
#[must_use]
pub fn refusal_notes(events: &[Event], notes: &[String], by: RefusedBy) -> Vec<String> {
    let refused = |e: &&Event| match by {
        RefusedBy::StartChecks => true,
        RefusedBy::DesignCheck => {
            matches!(e.get("level"), Some(involve_monitors::Value::Str(l)) if l == "REFUSE")
        }
    };
    let mut kinds: Vec<&str> = events
        .iter()
        .filter(refused)
        .map(|e| e.monitor.as_str())
        .collect();
    kinds.sort_unstable();
    kinds.dedup();
    let mut notes = notes.to_vec();
    notes.push(format!(
        "REFUSED TO START: {} at t = 0 ({})",
        kinds.join(", "),
        match by {
            RefusedBy::StartChecks => "check.py / design.py",
            RefusedBy::DesignCheck => "the design check",
        }
    ));
    notes
}

/// A refused start's events.csv and summary.md in `out`
/// (`check.write_refusal`), the folder made if need be; the two files
/// written whole or not at all (`involve_atomic`: each to a `.part`,
/// fsynced, then both renamed, summary.md last).
///
/// # Errors
///
/// The folder cannot be made or a file cannot be written: the error names
/// the path.
pub fn write_refusal(
    events: &[Event],
    out: &Path,
    title: &str,
    notes: &[String],
    by: RefusedBy,
) -> Result<(), involve_atomic::WriteError> {
    std::fs::create_dir_all(out).map_err(|source| involve_atomic::WriteError {
        path: out.to_path_buf(),
        source,
    })?;
    let mut b = involve_atomic::Batch::new(out);
    b.write("events.csv", events_csv(events).as_bytes())?;
    let notes = refusal_notes(events, notes, by);
    b.write("summary.md", summary_text(events, title, &notes).as_bytes())?;
    b.commit()
}

#[cfg(test)]
mod tests {
    use super::*;
    use involve_monitors::Value;

    #[test]
    fn csv_quotes_as_python() {
        assert_eq!(csv_field("a b"), "a b");
        assert_eq!(csv_field("at=[1, 2]"), "\"at=[1, 2]\"");
        assert_eq!(csv_field("x\"y"), "\"x\"\"y\"");
        let e = Event {
            t: 0.05,
            monitor: "route_fold".into(),
            cable: Some("fold".into()),
            body: Some("Plate".into()),
            detail: vec![
                ("node".into(), Value::Int(1)),
                ("in_deg".into(), Value::Float(0.0)),
            ],
        };
        assert_eq!(
            events_csv(&[e]),
            "time,kind,where,value\r\n0.050000,route_fold,fold/Plate,node=1 in_deg=0\r\n"
        );
    }
    /// A design refusal names only the classes that refused: its WARN
    /// events go to events.csv, not into the "REFUSED TO START" line. A
    /// start-check refusal names every event's kind, as the frozen format.
    #[test]
    fn a_design_refusal_names_only_its_refusing_classes() {
        let ev = |class: &str, level: &str| Event {
            t: 0.0,
            monitor: class.into(),
            cable: None,
            body: None,
            detail: vec![("level".into(), Value::Str(level.into()))],
        };
        let events = [
            ev("cord_clearance", "REFUSE"),
            ev("plausible", "WARN"),
            ev("via_angle", "WARN"),
        ];
        let last = |by| refusal_notes(&events, &[], by).pop().unwrap();
        assert_eq!(
            last(RefusedBy::DesignCheck),
            "REFUSED TO START: cord_clearance at t = 0 (the design check)"
        );
        assert_eq!(
            last(RefusedBy::StartChecks),
            "REFUSED TO START: cord_clearance, plausible, via_angle at t = 0 \
             (check.py / design.py)"
        );
    }
}
