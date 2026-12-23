//! The few pieces of the first engine's text behaviour the server's
//! answers carry, which the frozen responses hold byte for byte: the quoted
//! form (`repr`) of a string and of a JSON value (the error details quote
//! the id the client sent, `no run '0/x'`), the integer and the float read
//! of a string (events.csv's values), and the integer a query parameter is
//! read as (FastAPI's pydantic validation).  Each is written to the rules
//! of the reader or writer it stands in for, with the edges the server can
//! meet; each function says where it stops short.

use involve_scene::json::{Json, py_float_repr};

/// Whether `c` stands as itself in the quoted form ([`str_repr`]), not escaped.
/// ASCII exactly; beyond it, the categories that are not printable (Cc,
/// Cf, Zs, Zl, Zp, Co, Cs, Cn) for the code points a run id or a CSV value
/// can plausibly hold - the C1 controls, the no-break and typographic
/// spaces, the format characters, private use and noncharacters.  An
/// unassigned code point elsewhere is taken as printable (the first engine
/// escaped it); no file name the index meets has one.
fn printable(c: char) -> bool {
    let u = c as u32;
    if u < 0x7f {
        return u >= 0x20;
    }
    !matches!(u,
        0x7f..=0xa0 | 0xad | 0x600..=0x605 | 0x61c | 0x6dd | 0x70f | 0x1680 | 0x180e
        | 0x2000..=0x200f | 0x2028..=0x202f | 0x205f..=0x2064 | 0x2066..=0x206f | 0x3000
        | 0xd800..=0xf8ff | 0xfdd0..=0xfdef | 0xfeff | 0xfff9..=0xfffb | 0xfffe..=0xffff
        | 0x110bd | 0x1bca0..=0x1bca3 | 0x1d173..=0x1d17a | 0xe0001..=0xe007f
        | 0xf0000..=0x0010_ffff)
        && (u & 0xfffe) != 0xfffe
}

/// `s` in the first engine's quoted form: single quotes unless the text holds a
/// single quote and no double one, `\\`, `\t`, `\n`, `\r`, `\xhh` for the
/// other controls, `\xhh` / `\uhhhh` / `\Uhhhhhhhh` for what is not printable.
#[must_use]
pub fn str_repr(s: &str) -> String {
    let quote = if s.contains('\'') && !s.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::with_capacity(s.len() + 2);
    out.push(quote);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if printable(c) => out.push(c),
            c => {
                use std::fmt::Write;
                let _ = match c as u32 {
                    u @ ..=0xff => write!(out, "\\x{u:02x}"),
                    u @ ..=0xffff => write!(out, "\\u{u:04x}"),
                    u => write!(out, "\\U{u:08x}"),
                };
            }
        }
    }
    out.push(quote);
    out
}

/// `v` in the first engine's quoted form, as it printed the value it read
/// (a list of names in the 409 detail): `None`, `True`, integers, a float
/// at its shortest round-trip decimal (`nan`, `inf`), `'str'`, `[a, b]`,
/// `{'k': v}`.
pub fn json_repr(v: &Json) -> String {
    match v {
        Json::Null => "None".into(),
        Json::Bool(true) => "True".into(),
        Json::Bool(false) => "False".into(),
        Json::Int(i) => i.to_string(),
        Json::BigInt(s) => s.clone(),
        Json::Float(x) => {
            if x.is_nan() {
                "nan".into()
            } else if x.is_infinite() {
                if *x > 0.0 {
                    "inf".into()
                } else {
                    "-inf".into()
                }
            } else {
                py_float_repr(*x)
            }
        }
        Json::Str(s) => str_repr(s),
        Json::Array(a) => format!(
            "[{}]",
            a.iter().map(json_repr).collect::<Vec<_>>().join(", ")
        ),
        Json::Object(o) => format!(
            "{{{}}}",
            o.iter()
                .map(|(k, x)| format!("{}: {}", str_repr(k), json_repr(x)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// Whether `c` is whitespace to the first engine's text reads (the
/// whitespace trimmed around a value before it is read as a number):
/// Unicode `White_Space` plus the four information separators 0x1c..0x1f,
/// which that engine counted and Rust's `char::is_whitespace` does not.
#[must_use]
pub fn is_space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

/// Digits with single underscores between them (the number reads' rule:
/// `1_000` is 1000), returned without the underscores; None
/// if empty, if an underscore leads, trails or doubles, or if anything else
/// is in it.
fn digits_with_underscores(s: &str) -> Option<String> {
    if s.is_empty() || s.starts_with('_') || s.ends_with('_') || s.contains("__") {
        return None;
    }
    if !s.chars().all(|c| c.is_ascii_digit() || c == '_') {
        return None;
    }
    Some(s.replace('_', ""))
}

/// A decimal digit string (no sign) as JSON: an `Int` when it fits i64,
/// else a `BigInt` of its digits, leading zeros dropped.
fn int_json(neg: bool, digits: &str) -> Json {
    let d = digits.trim_start_matches('0');
    let d = if d.is_empty() { "0" } else { d };
    let text = if neg && d != "0" {
        format!("-{d}")
    } else {
        d.to_string()
    };
    match text.parse::<i64>() {
        Ok(i) => Json::Int(i),
        Err(_) => Json::BigInt(text),
    }
}

/// `s` read as a base-10 integer, as JSON, to the rules of events.csv's
/// first reader: surrounding whitespace, a sign, ASCII digits with single
/// underscores between them.  None for anything else.  (That reader also
/// took the other scripts' decimal digits; a CSV value written by Involve
/// never has them.)
pub fn py_int(s: &str) -> Option<Json> {
    let t = s.trim_matches(is_space);
    let (neg, body) = match t.as_bytes().first() {
        Some(b'-') => (true, &t[1..]),
        Some(b'+') => (false, &t[1..]),
        _ => (false, t),
    };
    let d = digits_with_underscores(body)?;
    Some(int_json(neg, &d))
}

/// `s` read as a float, to the same reader's rules: surrounding
/// whitespace, a sign, `inf`, `infinity` and `nan` in any case, or a
/// decimal with optional fraction and exponent whose digit runs may hold
/// single underscores.  None for anything else.  The value is correctly
/// rounded (Rust's parser is).
pub fn py_float(s: &str) -> Option<f64> {
    let t = s.trim_matches(is_space);
    let (neg, body) = match t.as_bytes().first() {
        Some(b'-') => (true, &t[1..]),
        Some(b'+') => (false, &t[1..]),
        _ => (false, t),
    };
    let lower = body.to_ascii_lowercase();
    let v = if lower == "inf" || lower == "infinity" {
        f64::INFINITY
    } else if lower == "nan" {
        f64::NAN
    } else {
        // mantissa [e exponent]
        let (mant, exp) = match body.find(['e', 'E']) {
            Some(k) => (&body[..k], Some(&body[k + 1..])),
            None => (body, None),
        };
        let (ip, fp) = match mant.find('.') {
            Some(k) => (&mant[..k], Some(&mant[k + 1..])),
            None => (mant, None),
        };
        let ip = if ip.is_empty() {
            String::new()
        } else {
            digits_with_underscores(ip)?
        };
        let fp = match fp {
            Some("") | None => String::new(),
            Some(f) => digits_with_underscores(f)?,
        };
        if ip.is_empty() && fp.is_empty() {
            return None;
        }
        let mut text = format!(
            "{}.{}",
            if ip.is_empty() { "0" } else { &ip },
            if fp.is_empty() { "0" } else { &fp }
        );
        if let Some(e) = exp {
            let (en, eb) = match e.as_bytes().first() {
                Some(b'-') => ("-", &e[1..]),
                Some(b'+') => ("", &e[1..]),
                _ => ("", e),
            };
            let ed = digits_with_underscores(eb)?;
            text.push('e');
            text.push_str(en);
            // an exponent beyond any double's: the value is 0 or inf,
            // which Rust's parser gives by saturating
            text.push_str(&ed);
        }
        text.parse::<f64>().ok()?
    };
    Some(if neg { -v } else { v })
}

/// A query parameter as pydantic (v2, lax mode) reads an `int` from a
/// string: surrounding whitespace dropped, a sign, digits with single
/// underscores, and a fraction of zeros only (`"2.0"` is 2, `"1.5"` and
/// `"1e2"` are refused).  The value as JSON (`Int`, or `BigInt` beyond
/// i64, kept whole); None where pydantic reports `int_parsing`.
pub fn pydantic_int(s: &str) -> Option<Json> {
    let t = s.trim_matches(is_space);
    let (neg, body) = match t.as_bytes().first() {
        Some(b'-') => (true, &t[1..]),
        Some(b'+') => (false, &t[1..]),
        _ => (false, t),
    };
    let ip = match body.find('.') {
        Some(k) => {
            let frac = &body[k + 1..];
            if !frac.chars().all(|c| c == '0') {
                return None;
            }
            &body[..k]
        }
        None => body,
    };
    let d = digits_with_underscores(ip)?;
    Some(int_json(neg, &d))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reprs_as_python() {
        assert_eq!(str_repr("0/nope/trajectory.npz"), "'0/nope/trajectory.npz'");
        assert_eq!(str_repr("1/x'y"), "\"1/x'y\"");
        assert_eq!(str_repr("a'b\"c"), "'a\\'b\"c'");
        assert_eq!(str_repr("é/x"), "'é/x'");
        assert_eq!(str_repr("a\0b\nc\\"), "'a\\x00b\\nc\\\\'");
        assert_eq!(str_repr("\u{a0}\u{2028}"), "'\\xa0\\u2028'");
        let v = Json::Array(vec![
            Json::Str("A".into()),
            Json::Null,
            Json::Float(1.0),
            Json::Int(2),
        ]);
        assert_eq!(json_repr(&v), "['A', None, 1.0, 2]");
    }

    #[test]
    fn numbers_as_python() {
        assert_eq!(py_int("007"), Some(Json::Int(7)));
        assert_eq!(py_int("-0"), Some(Json::Int(0)));
        assert_eq!(py_int("1_000"), Some(Json::Int(1000)));
        assert_eq!(py_int("1__0"), None);
        assert_eq!(py_int("1.0"), None);
        assert_eq!(
            py_int("123456789012345678901234567890"),
            Some(Json::BigInt("123456789012345678901234567890".into()))
        );
        assert_eq!(py_float("1.5e3"), Some(1500.0));
        assert_eq!(py_float(".5"), Some(0.5));
        assert_eq!(py_float("5."), Some(5.0));
        assert_eq!(py_float("1_0.2_5"), Some(10.25));
        assert_eq!(py_float("-Infinity"), Some(f64::NEG_INFINITY));
        assert!(py_float("nan").unwrap().is_nan());
        assert_eq!(py_float("e5"), None);
        assert_eq!(py_float("."), None);
        assert_eq!(py_float("0x10"), None);
        assert_eq!(pydantic_int("2.0"), Some(Json::Int(2)));
        assert_eq!(pydantic_int(" +3 "), Some(Json::Int(3)));
        assert_eq!(pydantic_int("1.5"), None);
        assert_eq!(pydantic_int("1e2"), None);
        assert_eq!(pydantic_int(""), None);
        assert_eq!(pydantic_int("-0"), Some(Json::Int(0)));
    }
}
