//! events.csv as JSON.  `involve_output::events::write_events_csv`
//! writes four columns: time, kind (the monitor), where (`cable/body`,
//! either part absent), value (the detail as space-separated `key=value`
//! pairs, floats at 6 significant digits).  `where` is split back into
//! cable and body by the scene's names (a part naming neither is kept in
//! `where` only).  A value is an int if it reads as a base-10 integer
//! ([`py_int`]), else a float if it reads as a finite number ([`py_float`]),
//! else the text: JSON has no inf or nan
//! (`route_through_body` writes `depth=inf` for a segment wholly inside a
//! part), so those are kept as written.
//!
//! The CSV is read in the excel dialect, its header naming the fields:
//! quoted fields with doubled quotes and embedded line breaks,
//! `\r\n`, `\n` or `\r` ending a row, blank rows skipped, a short row's
//! missing columns absent.

use involve_scene::json::Json;

use crate::py::{is_space, py_float, py_int};

/// The rows of a CSV text, in the excel dialect (not strict).
#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one procedure, a state machine in one place; split, its parts would pass most of its locals between them"
)]
pub fn csv_rows(text: &str) -> Vec<Vec<String>> {
    #[derive(PartialEq)]
    enum S {
        StartRecord,
        StartField,
        InField,
        InQuoted,
        QuoteInQuoted,
        EatCrnl,
    }
    let mut rows = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut st = S::StartRecord;
    let mut chars = text.chars().peekable();
    let end_row = |row: &mut Vec<String>, rows: &mut Vec<Vec<String>>| {
        rows.push(std::mem::take(row));
    };
    while let Some(c) = chars.next() {
        match st {
            S::StartRecord | S::StartField => {
                if st == S::StartRecord && (c == '\n' || c == '\r') {
                    // a blank line: csv yields [] for it
                    rows.push(Vec::new());
                    if c == '\r' && chars.peek() == Some(&'\n') {
                        chars.next();
                    }
                    continue;
                }
                match c {
                    '"' => st = S::InQuoted,
                    ',' => {
                        row.push(String::new());
                        st = S::StartField;
                    }
                    '\n' | '\r' => {
                        row.push(String::new());
                        end_row(&mut row, &mut rows);
                        st = if c == '\r' {
                            S::EatCrnl
                        } else {
                            S::StartRecord
                        };
                    }
                    _ => {
                        field.push(c);
                        st = S::InField;
                    }
                }
            }
            S::InField => match c {
                ',' => {
                    row.push(std::mem::take(&mut field));
                    st = S::StartField;
                }
                '\n' | '\r' => {
                    row.push(std::mem::take(&mut field));
                    end_row(&mut row, &mut rows);
                    st = if c == '\r' {
                        S::EatCrnl
                    } else {
                        S::StartRecord
                    };
                }
                _ => field.push(c),
            },
            S::InQuoted => match c {
                '"' => st = S::QuoteInQuoted,
                _ => field.push(c),
            },
            S::QuoteInQuoted => match c {
                '"' => {
                    field.push('"');
                    st = S::InQuoted;
                }
                ',' => {
                    row.push(std::mem::take(&mut field));
                    st = S::StartField;
                }
                '\n' | '\r' => {
                    row.push(std::mem::take(&mut field));
                    end_row(&mut row, &mut rows);
                    st = if c == '\r' {
                        S::EatCrnl
                    } else {
                        S::StartRecord
                    };
                }
                _ => {
                    field.push(c);
                    st = S::InField;
                }
            },
            S::EatCrnl => {
                if c == '\n' {
                    st = S::StartRecord;
                } else {
                    // a lone \r ended the row; this character starts the next
                    match c {
                        '"' => st = S::InQuoted,
                        ',' => {
                            row.push(String::new());
                            st = S::StartField;
                        }
                        '\r' => {
                            rows.push(Vec::new());
                            st = S::EatCrnl;
                        }
                        _ => {
                            field.push(c);
                            st = S::InField;
                        }
                    }
                }
            }
        }
    }
    // the end of the data: a field or row in progress is kept
    match st {
        S::StartRecord | S::EatCrnl => {}
        S::StartField => {
            row.push(String::new());
            rows.push(row);
        }
        _ => {
            row.push(field);
            rows.push(row);
        }
    }
    rows
}

/// A value: an int if it reads as a base-10 integer ([`py_int`]), else a
/// finite float if it reads as a number ([`py_float`]), else the text.
fn num(v: &str) -> Json {
    if let Some(i) = py_int(v) {
        return i;
    }
    match py_float(v) {
        Some(x) if x.is_finite() => Json::Float(x),
        _ => Json::Str(v.to_string()),
    }
}

/// The `key=value` pairs of a value text, as the pattern `(\w+)=(\S+)`
/// finds them: each word run followed by `=` and at least one non-space,
/// left to right, not overlapping.
fn pairs(s: &str) -> Vec<(String, String)> {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let cs: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        // \w+ is greedy and only '=' may follow it, so the match starting
        // here, if any, takes the whole word run
        let mut j = i;
        while j < cs.len() && word(cs[j]) {
            j += 1;
        }
        if j > i && j < cs.len() && cs[j] == '=' && j + 1 < cs.len() && !is_space(cs[j + 1]) {
            let mut k = j + 1;
            while k < cs.len() && !is_space(cs[k]) {
                k += 1;
            }
            out.push((cs[i..j].iter().collect(), cs[j + 1..k].iter().collect()));
            i = k;
        } else {
            i += 1;
        }
    }
    out
}

/// Why events.csv could not be read: a 422 naming the row (the first engine's
/// server failed with a 500).
#[derive(Clone, Debug)]
pub struct EventsError(pub String);

/// `read_events`: the rows of events.csv as the `/api/events` list.
///
/// `cords` (1.2.0, `/api/events?cords=1`): the scene's tendon cords'
/// names.  Given, each event gains a last field, `cord`: the first part of
/// `where` that names one of them, or null.  A tendon run's cords are not
/// the scene's top-level `cables`, so its events' `cable` is null (the
/// frozen responses' answer, kept byte for byte without the parameter) and
/// the cord's name was left in `where` for the app to find.
///
/// # Errors
///
/// A row that does not read as events.csv (the row and the field named;
/// rows are counted with the header as row 1).
pub fn read_events(
    text: &str,
    cables: &[String],
    bodies: &[String],
    cords: Option<&[String]>,
) -> Result<Json, EventsError> {
    let rows = csv_rows(text);
    let mut it = rows.into_iter();
    let Some(header) = it.next() else {
        return Ok(Json::Array(Vec::new()));
    };
    let mut out = Vec::new();
    // rows counted as a spreadsheet shows them: the header is row 1 (a
    // quoted field may span lines, so this is not always the line)
    for (n, row) in it.enumerate().map(|(i, r)| (i + 2, r)) {
        if row.is_empty() {
            continue;
        }
        let get = |k: &str| {
            header
                .iter()
                .position(|h| h == k)
                .and_then(|i| row.get(i))
                .map(String::as_str)
        };
        let time = get("time").ok_or_else(|| {
            EventsError(format!(
                "row {n}: no `time` field (KeyError: 'time'; the header is {})",
                crate::py::str_repr(&header.join(","))
            ))
        })?;
        let t = py_float(time).filter(|x| x.is_finite()).ok_or_else(|| {
            EventsError(format!(
                "row {n}: the time {} is not a finite number (could not convert string to float: {})",
                crate::py::str_repr(time),
                crate::py::str_repr(time)
            ))
        })?;
        let kind = get("kind").ok_or_else(|| {
            EventsError(format!(
                "row {n}: no `kind` field (KeyError: 'kind'; the header is {})",
                crate::py::str_repr(&header.join(","))
            ))
        })?;
        let wh = get("where").unwrap_or("").to_string();
        let mut values: Vec<(String, Json)> = Vec::new();
        for (k, v) in pairs(get("value").unwrap_or("")) {
            let x = num(&v);
            match values.iter_mut().find(|(kk, _)| *kk == k) {
                Some(e) => e.1 = x,
                None => values.push((k, x)),
            }
        }
        let (mut cable, mut body) = (Json::Null, Json::Null);
        for part in wh.split('/').filter(|p| !p.is_empty()) {
            if cables.iter().any(|c| c == part) && cable == Json::Null {
                cable = Json::Str(part.into());
            } else if bodies.iter().any(|b| b == part) && body == Json::Null {
                body = Json::Str(part.into());
            }
        }
        let cord = cords.map(|names| {
            wh.split('/')
                .find(|p| !p.is_empty() && names.iter().any(|c| c == p))
                .map_or(Json::Null, |p| Json::Str(p.into()))
        });
        let mut ev = vec![
            ("t".into(), Json::Float(t)),
            ("kind".into(), Json::Str(kind.into())),
            ("cable".into(), cable),
            ("body".into(), body),
            ("where".into(), Json::Str(wh)),
            ("values".into(), Json::Object(values)),
        ];
        if let Some(cord) = cord {
            ev.push(("cord".into(), cord));
        }
        out.push(Json::Object(ev));
    }
    Ok(Json::Array(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_as_python() {
        assert_eq!(
            csv_rows("a,b\r\n1,\"x,\"\"y\"\"\nz\"\n\n2,3"),
            vec![
                vec!["a".to_string(), "b".into()],
                vec!["1".into(), "x,\"y\"\nz".into()],
                vec![],
                vec!["2".into(), "3".into()],
            ]
        );
        assert_eq!(csv_rows("a,\n"), vec![vec!["a".to_string(), String::new()]]);
    }

    #[test]
    fn values_as_python() {
        let csv = "time,kind,where,value\n0.25,route_through_body,tether/A,depth=inf seg=3 f=1.5 n=1_0 x=a=b q=nan\n";
        let ev = read_events(csv, &["tether".into()], &["A".into()], None).unwrap();
        let s = involve_scene::json::dumps(&ev, &involve_scene::json::DumpOptions::compact());
        assert_eq!(
            s,
            "[{\"t\": 0.25, \"kind\": \"route_through_body\", \"cable\": \"tether\", \"body\": \"A\", \
             \"where\": \"tether/A\", \"values\": {\"depth\": \"inf\", \"seg\": 3, \"f\": 1.5, \"n\": 10, \
             \"x\": \"a=b\", \"q\": \"nan\"}}]"
        );
    }

    /// 1.0.0: a bad row is refused naming the row and the field.
    #[test]
    fn a_bad_row_is_refused_by_row() {
        let cases = [
            (
                "time,kind,where,value\n0.1,a,,\nx,b,,\n",
                "row 3: the time 'x' is not a finite number",
            ),
            (
                "time,kind,where,value\n0.1,a,,\nnan,b,,\n",
                "row 3: the time 'nan' is not a finite number",
            ),
            (
                "time,kind,where,value\n1e999,a,,\n",
                "row 2: the time '1e999' is not a finite number",
            ),
            ("when,kind\n0.1,a\n", "row 2: no `time` field"),
            ("time,what\n0.1,a\n", "row 2: no `kind` field"),
            // a short row: its kind is not there
            ("time,kind,where,value\n0.1\n", "row 2: no `kind` field"),
        ];
        for (csv, says) in cases {
            let e = read_events(csv, &[], &[], None).expect_err(csv);
            assert!(e.0.contains(says), "{:?} does not say {says:?}", e.0);
        }
    }

    /// 1.2.0: `cords` adds each event's tendon cord as the last field,
    /// found among `where`'s parts; the fields before it are the answer
    /// without it, byte for byte.
    #[test]
    fn a_tendon_events_cord_is_named() {
        let csv = "time,kind,where,value
\
                   0.5,route_through_body,fold/Plate,segment=0 depth=inf
\
                   0.6,joint_past_stop,/Car,gap=-1e-06
\
                   0.7,cable_overload,ghost/Plate,segment=1
";
        let bodies = ["Plate".to_string(), "Car".into()];
        let cords = ["fold".to_string()];
        let opts = involve_scene::json::DumpOptions::compact();
        let plain =
            involve_scene::json::dumps(&read_events(csv, &[], &bodies, None).unwrap(), &opts);
        let with = read_events(csv, &[], &bodies, Some(&cords)).unwrap();
        let Json::Array(evs) = &with else {
            panic!("{with:?}")
        };
        let cord: Vec<Json> = evs
            .iter()
            .map(|e| match e {
                Json::Object(kv) => {
                    assert_eq!(kv.last().map(|(k, _)| k.as_str()), Some("cord"));
                    assert_eq!(kv[2], ("cable".into(), Json::Null), "cable stays as it was");
                    kv.last().unwrap().1.clone()
                }
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(
            cord,
            [Json::Str("fold".into()), Json::Null, Json::Null],
            "a cord the scene has; none; a name that is not the scene's"
        );
        // without the cord fields, the answer with them is the answer without
        let stripped = Json::Array(
            evs.iter()
                .map(|e| match e {
                    Json::Object(kv) => Json::Object(kv[..kv.len() - 1].to_vec()),
                    other => other.clone(),
                })
                .collect(),
        );
        assert_eq!(involve_scene::json::dumps(&stripped, &opts), plain);
    }
}
