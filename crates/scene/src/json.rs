//! JSON as Python's `json` module reads and writes it, so that a scene this
//! crate writes is byte for byte the scene the Python engine's `Scene.save`
//! writes (`json.dump(d, f, indent=1)`), and the JSON documents later rungs
//! write (trajectory meta, the viewer's responses) can be made equal too.
//!
//! Why not `serde_json`: a byte-identical writer needs four things serde's
//! `Value` does not keep or do the way Python does, and each would be a
//! patch round it:
//!
//! - **Integers and floats apart.** Python's loader gives `1` an `int` and
//!   `1.0` a `float`, and its writer gives them back as `1` and `1.0`.  A
//!   scene that says `"turns": 2` must be written `2`, one that says
//!   `"mass": 1.0` must be written `1.0`.  [`Json::Int`] and [`Json::Float`]
//!   keep them apart; an integer beyond `i64` keeps its digits
//!   ([`Json::BigInt`]), as a Python `int` would.
//! - **Key order.** A Python `dict` keeps insertion order, and the nested
//!   free-form sections (`tendons`, `guides`, `loads`) are written in the
//!   order they were read.  [`Json::Object`] is a vector of pairs; a repeated
//!   key keeps its first place and takes the last value, as `dict` does.
//! - **Float text.** Python writes a float as `float.__repr__`: the shortest
//!   digits that read back to the same double, in fixed notation from
//!   1e-4 up to 1e16 (`0.0001`, `1000000000000000.0`) and exponent notation
//!   outside it with a sign and at least two exponent digits (`1e-05`,
//!   `1e+16`).  [`py_float_repr`] reproduces it.
//! - **NaN and Infinity.** Python reads and writes the bare words `NaN`,
//!   `Infinity` and `-Infinity` (not JSON, but what `json.dump` emits for a
//!   non-finite float by default); so does this module.
//!
//! The reader follows `json.loads`: the same number grammar (`-?(0|[1-9]\d*)
//! (\.\d+)?([eE][-+]?\d+)?`; an integer without fraction or exponent is an
//! int), the same escapes, control characters refused inside strings
//! (`strict=True`), whitespace `' \t\n\r'` only, nothing after the value.
//! One difference, refused rather than mimicked: a lone UTF-16 surrogate in
//! a `\u` escape, which Python keeps in its `str` and a Rust `String` cannot
//! hold.  No scene has one.

use std::fmt;

/// A JSON value as Python's `json` module models it (see the module docs).
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    /// `null` (Python `None`).
    Null,
    /// `true` / `false`.
    Bool(bool),
    /// An integer that fits in `i64` (Python `int`).
    Int(i64),
    /// An integer beyond `i64`, kept as its decimal digits (with a leading
    /// `-` if negative) so it is written back unchanged.
    BigInt(String),
    /// A number with a fraction or an exponent, or `NaN` / `Infinity`
    /// (Python `float`).
    Float(f64),
    /// A string.
    Str(String),
    /// An array (Python `list`).
    Array(Vec<Json>),
    /// An object (Python `dict`), its keys in insertion order.
    Object(Vec<(String, Json)>),
}

impl Json {
    /// The value under `key` if `self` is an object that has it.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(kv) => kv.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    /// Sets `key` to `value` in an object: in the key's own place when it
    /// is there (the order the scene was written in kept), appended when it
    /// is not, as a Python `dict`'s `d[key] = value` does.  False, and
    /// nothing changed, when `self` is not an object.  Rung AG.1: the scene
    /// recorded in an `.isim` gets a `--duration` written in this way, every
    /// other field (unknown ones too) where it was.
    pub fn set(&mut self, key: &str, value: Json) -> bool {
        let Json::Object(kv) = self else {
            return false;
        };
        match kv.iter_mut().find(|(k, _)| k == key) {
            Some((_, v)) => *v = value,
            None => kv.push((key.to_string(), value)),
        }
        true
    }

    /// The value as a number (`Int`, `BigInt` or `Float`), as Python's
    /// `float(x)` takes it; `None` for anything else (a bool included:
    /// Python would take `True` as 1.0, a scene never means that).
    #[must_use]
    #[expect(
        clippy::cast_precision_loss,
        reason = "Python's float(int): rounded to the nearest double, as the reference does"
    )]
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Json::Int(i) => Some(*i as f64),
            Json::BigInt(s) => s.parse::<f64>().ok(),
            Json::Float(x) => Some(*x),
            _ => None,
        }
    }

    /// The string, if this is one.
    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }

    /// Python's truth value of the object `json.loads` would make: `None`,
    /// `False`, `0`, `0.0`, `""`, `[]` and `{}` are false, everything else
    /// (NaN included) true.  The Python reads several optional fields as
    /// `if x:` (`tendon.validate`: `slack` and `pretension`), so the port
    /// asks the same question.
    #[must_use]
    pub fn truthy(&self) -> bool {
        match self {
            Json::Null => false,
            Json::Bool(b) => *b,
            Json::Int(i) => *i != 0,
            Json::BigInt(_) => true,
            Json::Float(x) => *x != 0.0,
            Json::Str(s) => !s.is_empty(),
            Json::Array(a) => !a.is_empty(),
            Json::Object(o) => !o.is_empty(),
        }
    }

    /// A short name of the value's JSON type, for error messages.
    #[must_use]
    pub fn type_name(&self) -> &'static str {
        match self {
            Json::Null => "null",
            Json::Bool(_) => "a boolean",
            Json::Int(_) | Json::BigInt(_) => "an integer",
            Json::Float(_) => "a number",
            Json::Str(_) => "a string",
            Json::Array(_) => "an array",
            Json::Object(_) => "an object",
        }
    }

    /// The value as a short piece of JSON for an error message: the whole
    /// value if it is short, else its start and its type.
    #[must_use]
    pub fn brief(&self) -> String {
        let s = dumps(self, &DumpOptions::compact());
        if s.chars().count() <= 60 {
            s
        } else {
            let head: String = s.chars().take(48).collect();
            format!("{head}... ({})", self.type_name())
        }
    }
}

// -- reading -------------------------------------------------------------------

/// Where and why a document is not JSON as Python reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct ParseError {
    /// What was wrong, in `json.JSONDecodeError`'s words where it has them.
    pub message: String,
    /// The 1-based line of the offending character.
    pub line: usize,
    /// The 1-based column (in characters) of the offending character.
    pub column: usize,
    /// The 0-based byte offset of the offending character.
    pub offset: usize,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: line {} column {} (char {})",
            self.message, self.line, self.column, self.offset
        )
    }
}

impl std::error::Error for ParseError {}

/// Parses `text` as Python's `json.loads` would (see the module docs).
///
/// # Errors
///
/// Text that is not JSON: the error gives the message and position Python's would.
pub fn loads(text: &str) -> Result<Json, ParseError> {
    let mut p = Parser {
        s: text.as_bytes(),
        i: 0,
        text,
    };
    p.ws();
    let v = p.value()?;
    p.ws();
    if p.i != p.s.len() {
        return Err(p.err("Extra data"));
    }
    Ok(v)
}

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
    text: &'a str,
}

/// Nesting deeper than this is refused (Python's limit is its recursion
/// limit, about a thousand; a scene nests six deep).
pub const MAX_DEPTH: usize = 512;

impl Parser<'_> {
    fn err(&self, message: &str) -> ParseError {
        let off = self.i.min(self.s.len());
        // byte offset to line and column on the text before it (a char boundary:
        // the parser only stops on ASCII bytes or at the end)
        let mut cut = off;
        while !self.text.is_char_boundary(cut) {
            cut -= 1;
        }
        let before = &self.text[..cut];
        let line = before.matches('\n').count() + 1;
        let column = before.rsplit('\n').next().map_or(0, |l| l.chars().count()) + 1;
        ParseError {
            message: message.to_string(),
            line,
            column,
            offset: off,
        }
    }

    fn ws(&mut self) {
        while self.i < self.s.len() && matches!(self.s[self.i], b' ' | b'\t' | b'\n' | b'\r') {
            self.i += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.s.get(self.i).copied()
    }

    fn lit(&mut self, word: &str) -> bool {
        if self.s[self.i..].starts_with(word.as_bytes()) {
            self.i += word.len();
            true
        } else {
            false
        }
    }

    fn value(&mut self) -> Result<Json, ParseError> {
        self.value_at(0)
    }

    fn value_at(&mut self, depth: usize) -> Result<Json, ParseError> {
        if depth > MAX_DEPTH {
            return Err(self.err("Nesting too deep"));
        }
        match self.peek() {
            Some(b'"') => Ok(Json::Str(self.string()?)),
            Some(b'{') => self.object(depth),
            Some(b'[') => self.array(depth),
            Some(b'n') if self.lit("null") => Ok(Json::Null),
            Some(b't') if self.lit("true") => Ok(Json::Bool(true)),
            Some(b'f') if self.lit("false") => Ok(Json::Bool(false)),
            Some(b'N') if self.lit("NaN") => Ok(Json::Float(f64::NAN)),
            Some(b'I') if self.lit("Infinity") => Ok(Json::Float(f64::INFINITY)),
            Some(b'-') if self.s[self.i..].starts_with(b"-Infinity") => {
                self.i += 9;
                Ok(Json::Float(f64::NEG_INFINITY))
            }
            Some(c) if c == b'-' || c.is_ascii_digit() => self.number(),
            _ => Err(self.err("Expecting value")),
        }
    }

    fn number(&mut self) -> Result<Json, ParseError> {
        // json.scanner's NUMBER_RE: (-?(?:0|[1-9]\d*))(\.\d+)?([eE][-+]?\d+)?
        let start = self.i;
        let digits = |p: &mut Self| {
            let a = p.i;
            while p.peek().is_some_and(|c| c.is_ascii_digit()) {
                p.i += 1;
            }
            p.i - a
        };
        if self.peek() == Some(b'-') {
            self.i += 1;
        }
        match self.peek() {
            Some(b'0') => self.i += 1,
            Some(c) if c.is_ascii_digit() => {
                digits(self);
            }
            _ => {
                self.i = start;
                return Err(self.err("Expecting value"));
            }
        }
        let mut float = false;
        if self.peek() == Some(b'.') {
            let dot = self.i;
            self.i += 1;
            if digits(self) == 0 {
                // the regex's optional group does not match: the number ends at the dot
                self.i = dot;
            } else {
                float = true;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            let e = self.i;
            self.i += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.i += 1;
            }
            if digits(self) == 0 {
                self.i = e;
            } else {
                float = true;
            }
        }
        let lex = &self.text[start..self.i];
        if float {
            // Rust's parse is correctly rounded, as Python's float() is ("1e400" is inf in both)
            Ok(Json::Float(
                lex.parse::<f64>().map_err(|_| self.err("Bad number"))?,
            ))
        } else {
            match lex.parse::<i64>() {
                Ok(i) => Ok(Json::Int(i)),
                Err(_) => Ok(Json::BigInt(lex.to_string())),
            }
        }
    }

    fn hex4(&mut self) -> Result<u32, ParseError> {
        let h = self
            .s
            .get(self.i..self.i + 4)
            .ok_or_else(|| self.err("Invalid \\uXXXX escape"))?;
        let h = std::str::from_utf8(h).map_err(|_| self.err("Invalid \\uXXXX escape"))?;
        if !h.bytes().all(|c| c.is_ascii_hexdigit()) {
            return Err(self.err("Invalid \\uXXXX escape"));
        }
        self.i += 4;
        u32::from_str_radix(h, 16).map_err(|_| self.err("Invalid \\uXXXX escape"))
    }

    fn string(&mut self) -> Result<String, ParseError> {
        self.i += 1; // the opening quote
        let mut out = String::new();
        loop {
            // copy the run of plain characters up to a quote, a backslash or a control character
            let a = self.i;
            while self.i < self.s.len() && !matches!(self.s[self.i], b'"' | b'\\' | 0..=0x1f) {
                self.i += 1;
            }
            out.push_str(&self.text[a..self.i]);
            match self.peek() {
                None => return Err(self.err("Unterminated string starting at")),
                Some(b'"') => {
                    self.i += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    self.i += 1;
                    let c = self
                        .peek()
                        .ok_or_else(|| self.err("Unterminated string starting at"))?;
                    self.i += 1;
                    match c {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let u = self.hex4()?;
                            let ch = if (0xd800..0xdc00).contains(&u) {
                                // a high surrogate: Python pairs it with a following \u low one
                                if self.s[self.i..].starts_with(b"\\u") {
                                    self.i += 2;
                                    let lo = self.hex4()?;
                                    if (0xdc00..0xe000).contains(&lo) {
                                        char::from_u32(
                                            0x10000 + ((u - 0xd800) << 10) + (lo - 0xdc00),
                                        )
                                    } else {
                                        None
                                    }
                                } else {
                                    None
                                }
                            } else {
                                char::from_u32(u)
                            };
                            out.push(ch.ok_or_else(|| {
                                self.err("Lone surrogate in \\u escape (not supported)")
                            })?);
                        }
                        _ => {
                            self.i -= 2;
                            return Err(self.err("Invalid \\escape"));
                        }
                    }
                }
                Some(_) => return Err(self.err("Invalid control character at")),
            }
        }
    }

    fn array(&mut self, depth: usize) -> Result<Json, ParseError> {
        self.i += 1;
        let mut out = Vec::new();
        self.ws();
        if self.peek() == Some(b']') {
            self.i += 1;
            return Ok(Json::Array(out));
        }
        loop {
            self.ws();
            out.push(self.value_at(depth + 1)?);
            self.ws();
            match self.peek() {
                Some(b',') => self.i += 1,
                Some(b']') => {
                    self.i += 1;
                    return Ok(Json::Array(out));
                }
                _ => return Err(self.err("Expecting ',' delimiter")),
            }
        }
    }

    fn object(&mut self, depth: usize) -> Result<Json, ParseError> {
        self.i += 1;
        let mut out: Vec<(String, Json)> = Vec::new();
        self.ws();
        if self.peek() == Some(b'}') {
            self.i += 1;
            return Ok(Json::Object(out));
        }
        loop {
            self.ws();
            if self.peek() != Some(b'"') {
                return Err(self.err("Expecting property name enclosed in double quotes"));
            }
            let k = self.string()?;
            self.ws();
            if self.peek() != Some(b':') {
                return Err(self.err("Expecting ':' delimiter"));
            }
            self.i += 1;
            self.ws();
            let v = self.value_at(depth + 1)?;
            // dict semantics: a repeated key keeps its first place, takes the last value
            match out.iter_mut().find(|(q, _)| *q == k) {
                Some(slot) => slot.1 = v,
                None => out.push((k, v)),
            }
            self.ws();
            match self.peek() {
                Some(b',') => self.i += 1,
                Some(b'}') => {
                    self.i += 1;
                    return Ok(Json::Object(out));
                }
                _ => return Err(self.err("Expecting ',' delimiter")),
            }
        }
    }
}

// -- writing -------------------------------------------------------------------

/// The options of Python's `json.dumps` this port uses, with its defaults
/// for `ensure_ascii` (true) and `allow_nan` (true).
#[derive(Clone, Debug)]
pub struct DumpOptions {
    /// `indent`: `None` writes everything on one line; `Some(n)` puts each
    /// item on its own line, indented `n` spaces a level.
    pub indent: Option<usize>,
    /// `sort_keys`: objects written in key order (Python's string order:
    /// by code point, which for UTF-8 is byte order).
    pub sort_keys: bool,
    /// The separator after an item (Python: `", "` without indent, `","`
    /// with it).
    pub item_sep: String,
    /// The separator between a key and its value (`": "`).
    pub key_sep: String,
    /// `ensure_ascii`: every character outside printable ASCII escaped as
    /// `\uxxxx` (Python's default, the scene writer's); false writes them
    /// as they are, escaping only `"`, `\` and the controls below 0x20
    /// (FastAPI's JSON responses, the viewer's).
    pub ensure_ascii: bool,
}

impl DumpOptions {
    /// `json.dump(d, f, indent=1)`: the scene writer's (`Scene.save`).
    #[must_use]
    pub fn scene() -> Self {
        DumpOptions {
            indent: Some(1),
            sort_keys: false,
            item_sep: ",".into(),
            key_sep: ": ".into(),
            ensure_ascii: true,
        }
    }

    /// `json.dumps(d)` with its defaults: one line, `", "` and `": "`.
    #[must_use]
    pub fn compact() -> Self {
        DumpOptions {
            indent: None,
            sort_keys: false,
            item_sep: ", ".into(),
            key_sep: ": ".into(),
            ensure_ascii: true,
        }
    }

    /// FastAPI's `JSONResponse.render`: `json.dumps(content,
    /// ensure_ascii=False, allow_nan=False, indent=None, separators=(",",
    /// ":"))` (the caller refuses a non-finite float, as `allow_nan=False`
    /// raises on one).
    #[must_use]
    pub fn fastapi() -> Self {
        DumpOptions {
            indent: None,
            sort_keys: false,
            item_sep: ",".into(),
            key_sep: ":".into(),
            ensure_ascii: false,
        }
    }
}

/// `v` as Python's `json.dumps(v, ...)` writes it under `opts`.
#[must_use]
pub fn dumps(v: &Json, opts: &DumpOptions) -> String {
    let mut out = String::new();
    write_value(v, opts, 0, &mut out);
    out
}

fn newline(opts: &DumpOptions, level: usize, out: &mut String) {
    if let Some(n) = opts.indent {
        out.push('\n');
        out.extend(std::iter::repeat_n(' ', n * level));
    }
}

fn write_value(v: &Json, opts: &DumpOptions, level: usize, out: &mut String) {
    match v {
        Json::Null => out.push_str("null"),
        Json::Bool(true) => out.push_str("true"),
        Json::Bool(false) => out.push_str("false"),
        Json::Int(i) => out.push_str(&i.to_string()),
        Json::BigInt(s) => out.push_str(s),
        Json::Float(x) => out.push_str(&py_float_json(*x)),
        Json::Str(s) => write_str(s, opts.ensure_ascii, out),
        Json::Array(a) => {
            if a.is_empty() {
                out.push_str("[]");
                return;
            }
            out.push('[');
            for (k, x) in a.iter().enumerate() {
                if k > 0 {
                    out.push_str(&opts.item_sep);
                }
                newline(opts, level + 1, out);
                write_value(x, opts, level + 1, out);
            }
            newline(opts, level, out);
            out.push(']');
        }
        Json::Object(o) => {
            if o.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push('{');
            let mut items: Vec<&(String, Json)> = o.iter().collect();
            if opts.sort_keys {
                items.sort_by(|a, b| a.0.cmp(&b.0));
            }
            for (k, (key, x)) in items.into_iter().enumerate() {
                if k > 0 {
                    out.push_str(&opts.item_sep);
                }
                newline(opts, level + 1, out);
                write_str(key, opts.ensure_ascii, out);
                out.push_str(&opts.key_sep);
                write_value(x, opts, level + 1, out);
            }
            newline(opts, level, out);
            out.push('}');
        }
    }
}

/// A string as `json.dumps` writes it with `ensure_ascii=True`
/// (`py_encode_basestring_ascii`): `"` and `\` escaped, the five short
/// control escapes, every other character outside `' '..='~'` as `\uxxxx`
/// (lowercase hex; a character beyond the BMP as its surrogate pair).
/// Without `ensure_ascii` (`py_encode_basestring`), only the controls below
/// 0x20 are `\u00xx`; every other character is written as it is.
fn write_str(s: &str, ensure_ascii: bool, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            ' '..='~' => out.push(c),
            c if !ensure_ascii && c >= ' ' => out.push(c),
            _ => {
                let mut buf = [0u16; 2];
                for u in c.encode_utf16(&mut buf) {
                    use std::fmt::Write;
                    let _ = write!(out, "\\u{u:04x}");
                }
            }
        }
    }
    out.push('"');
}

/// A float as `json.dumps` writes it: `float.__repr__`, and the words
/// `NaN`, `Infinity`, `-Infinity` for the non-finite.
#[must_use]
pub fn py_float_json(x: f64) -> String {
    if x.is_nan() {
        "NaN".into()
    } else if x == f64::INFINITY {
        "Infinity".into()
    } else if x == f64::NEG_INFINITY {
        "-Infinity".into()
    } else {
        py_float_repr(x)
    }
}

/// Python's `format(x, ".<p>g")` (and `"%.<p>g" % x`): `p` significant
/// digits (at least 1), fixed notation when the decimal exponent of the
/// rounded value is in [-4, p), else `d.ddde+XX`; trailing zeros and a
/// bare point dropped; `nan`, `inf`, `-inf`.  The summary's numbers
/// (`{:.6g}`) and the messages' (`{:.3g}`).  Both languages round the
/// exact binary value to the nearest decimal, a tie to even.
#[must_use]
#[expect(
    clippy::cast_sign_loss,
    reason = "a precision of at most 17 digits and an f64's decimal exponent (|e| < 400): fit i32"
)]
#[expect(
    clippy::cast_possible_wrap,
    reason = "a precision of at most 17 digits and an f64's decimal exponent (|e| < 400): fit i32"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a precision of at most 17 digits and an f64's decimal exponent (|e| < 400): fit i32"
)]
pub fn py_format_g(x: f64, p: usize) -> String {
    if x.is_nan() {
        return "nan".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf".into() } else { "-inf".into() };
    }
    let p = p.max(1);
    if x == 0.0 {
        return if x.is_sign_negative() {
            "-0".into()
        } else {
            "0".into()
        };
    }
    let sci = format!("{:.*e}", p - 1, x);
    let (mant, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    let strip = |s: &str| -> String {
        if s.contains('.') {
            s.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            s.to_string()
        }
    };
    if exp >= -4 && exp < p as i32 {
        strip(&format!("{:.*}", (p as i32 - 1 - exp) as usize, x))
    } else {
        format!(
            "{}e{}{:02}",
            strip(mant),
            if exp < 0 { '-' } else { '+' },
            exp.abs()
        )
    }
}

/// Python's `repr(x)` of a finite float (`float_repr_style` 'short',
/// `PyOS_double_to_string(x, 'r', 0, Py_DTSF_ADD_DOT_0)`).
///
/// The digits are the shortest that read back to `x`, and among those the
/// closest to `x` (David Gay's dtoa, mode 0).  Rust's `{:e}` with no
/// precision gives the same digits but in one case: when `x` lies exactly
/// halfway between two shortest candidates, Gay's dtoa takes the one whose
/// last digit is even and Rust's the upper one (found by the committed
/// fixture: 948594993710564.25 is `948594993710564.2` in Python, `.3` in
/// Rust).  `shortest_digits` (private) settles that case as Python does.  With the
/// value written
/// 0.d1d2...dn x 10^decpt, Python chooses exponent notation when decpt <=
/// -4 or decpt > 16, else fixed notation with at least one digit after the
/// point.  Exponent notation is `d1[.d2...dn]e<sign><at least two digits>`.
#[must_use]
#[expect(
    clippy::cast_sign_loss,
    reason = "a precision of at most 17 digits and an f64's decimal exponent (|e| < 400): fit i32"
)]
#[expect(
    clippy::cast_possible_wrap,
    reason = "a precision of at most 17 digits and an f64's decimal exponent (|e| < 400): fit i32"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a precision of at most 17 digits and an f64's decimal exponent (|e| < 400): fit i32"
)]
pub fn py_float_repr(x: f64) -> String {
    let (digits, exp) = shortest_digits(x.abs());
    let n = digits.len() as i32;
    let decpt = exp + 1;
    let mut out = String::new();
    if x.is_sign_negative() {
        out.push('-');
    }
    if decpt <= -4 || decpt > 16 {
        out.push_str(&digits[..1]);
        if n > 1 {
            out.push('.');
            out.push_str(&digits[1..]);
        }
        let e10 = decpt - 1;
        out.push('e');
        out.push(if e10 < 0 { '-' } else { '+' });
        {
            use std::fmt::Write;
            let _ = write!(out, "{:02}", e10.abs());
        }
    } else if decpt <= 0 {
        out.push_str("0.");
        out.extend(std::iter::repeat_n('0', (-decpt) as usize));
        out.push_str(&digits);
    } else if decpt >= n {
        out.push_str(&digits);
        out.extend(std::iter::repeat_n('0', (decpt - n) as usize));
        out.push_str(".0");
    } else {
        out.push_str(&digits[..decpt as usize]);
        out.push('.');
        out.push_str(&digits[decpt as usize..]);
    }
    out
}

/// The decimal digits and exponent of `{:e}`: "1.25e-3" -> ("125", -3).
#[expect(
    clippy::expect_used,
    reason = "`e` is Rust's own `{:e}` formatting of a finite f64: digits, `e`, an integer"
)]
fn split_exp(e: &str) -> (String, i32) {
    let (mant, exp) = e.split_once('e').expect("LowerExp writes an exponent");
    (
        mant.chars().filter(|c| *c != '.').collect(),
        exp.parse().expect("an integer exponent"),
    )
}

/// The value of digits d1d2...dn with the first digit at 10^exp.
#[expect(
    clippy::expect_used,
    reason = "`digits` are split_exp's decimal digits: always a float literal"
)]
#[expect(
    clippy::cast_possible_wrap,
    reason = "a precision of at most 17 digits and an f64's decimal exponent (|e| < 400): fit i32"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a precision of at most 17 digits and an f64's decimal exponent (|e| < 400): fit i32"
)]
fn parse_digits(digits: &str, exp: i32) -> f64 {
    format!("{digits}e{}", exp - digits.len() as i32 + 1)
        .parse()
        .expect("digits")
}

/// The shortest round-trip digits of a finite `x >= 0` and the exponent of
/// the first one, ties between two shortest candidates going to the even
/// last digit as in Gay's dtoa (see [`py_float_repr`]).
///
/// Rust's shortest digits D are the closest to `x` among the shortest
/// unless `x` is exactly halfway between D and a neighbour D - 1 (Rust
/// rounds a tie up).  So: if D - 1 (same length) also reads back to `x`,
/// and `x`'s exact decimal expansion (Rust's exact formatting, to 800
/// digits: every double's expansion is shorter) is D - 1 followed by a 5,
/// the even one of the two is Python's.  The neighbour D + 1 cannot be the
/// tie's other side, since Rust chose the upper one.
#[expect(
    clippy::similar_names,
    reason = "exp and eexp: the shortest digits' exponent and the exact expansion's"
)]
#[expect(
    clippy::float_cmp,
    reason = "a round trip either gives x back to the bit or it does not"
)]
fn shortest_digits(x: f64) -> (String, i32) {
    let (digits, exp) = split_exp(&format!("{x:e}"));
    let last = digits.bytes().last().unwrap_or(b'0');
    if last == b'0' || x == 0.0 {
        // the shortest digits never end in 0 (but 0 itself): no lower neighbour of the same length
        return (digits, exp);
    }
    // the same digits, the last one less by one (it is 1-9 here)
    let mut lower = digits.clone();
    lower.pop();
    lower.push(char::from(last - 1));
    if parse_digits(&lower, exp) != x {
        return (digits, exp);
    }
    let (exact, eexp) = split_exp(&format!("{x:.800e}"));
    let exact = exact.trim_end_matches('0');
    if eexp == exp
        && exact.len() == digits.len() + 1
        && exact.starts_with(&lower)
        && exact.ends_with('5')
    {
        // a tie: the even last digit
        if (last - b'0') % 2 == 1 {
            return (lower, exp);
        }
    }
    (digits, exp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_keeps_the_place_and_appends_a_new_key() {
        let mut v = loads(r#"{"a": 1, "b": {"x": 2}, "zz_unknown": "k"}"#).unwrap();
        assert!(v.set("b", Json::Float(0.25)));
        assert!(v.set("c", Json::Null));
        assert_eq!(
            dumps(&v, &DumpOptions::compact()),
            r#"{"a": 1, "b": 0.25, "zz_unknown": "k", "c": null}"#
        );
        let mut n = Json::Int(3);
        assert!(!n.set("a", Json::Null));
        assert_eq!(n, Json::Int(3));
    }

    // 948594993710564.25 is exact in binary (the tie case below); clippy reads the
    // .25 as more digits than an f64 holds
    #[expect(
        clippy::excessive_precision,
        reason = "948594993710564.25 is exact in binary"
    )]
    #[test]
    fn float_repr_as_python() {
        // each pair checked against CPython 3.11's repr()
        for (x, s) in [
            (0.0, "0.0"),
            (-0.0, "-0.0"),
            (1.0, "1.0"),
            (0.1, "0.1"),
            (1e-4, "0.0001"),
            (1e-5, "1e-05"),
            (1.5e-5, "1.5e-05"),
            (3e-4, "0.0003"),
            (1e-6, "1e-06"),
            (-9.81, "-9.81"),
            (1e15, "1000000000000000.0"),
            (1e16, "1e+16"),
            (1.2345e16, "1.2345e+16"),
            (123_456_789_012_345_680.0, "1.2345678901234568e+17"),
            (5e-324, "5e-324"),
            (1.7976931348623157e308, "1.7976931348623157e+308"),
            (0.30000000000000004, "0.30000000000000004"),
            (2.5, "2.5"),
            (100.0, "100.0"),
            (1e100, "1e+100"),
            // a tie between two shortest candidates: the even digit, as Gay's dtoa
            (948_594_993_710_564.25, "948594993710564.2"),
            (0.125, "0.125"),
        ] {
            assert_eq!(py_float_repr(x), s, "{x:e}");
        }
    }

    #[test]
    fn dumps_indent_one_as_python() {
        // json.dumps({"a": [1, 2.0, {}], "b": {"c": None, "d": []}, "e": "\u00e9\n"}, indent=1)
        let v =
            loads(r#"{"a": [1, 2.0, {}], "b": {"c": null, "d": []}, "e": "\u00e9\n"}"#).unwrap();
        let want = "{\n \"a\": [\n  1,\n  2.0,\n  {}\n ],\n \"b\": {\n  \"c\": null,\n  \"d\": []\n },\n \"e\": \"\\u00e9\\n\"\n}";
        assert_eq!(dumps(&v, &DumpOptions::scene()), want);
        assert_eq!(
            dumps(&v, &DumpOptions::compact()),
            "{\"a\": [1, 2.0, {}], \"b\": {\"c\": null, \"d\": []}, \"e\": \"\\u00e9\\n\"}"
        );
    }

    #[test]
    fn loads_keeps_python_semantics() {
        assert_eq!(loads("1").unwrap(), Json::Int(1));
        assert_eq!(loads("1.0").unwrap(), Json::Float(1.0));
        assert_eq!(loads("-1e2").unwrap(), Json::Float(-100.0));
        assert_eq!(loads("1e400").unwrap(), Json::Float(f64::INFINITY));
        assert_eq!(
            loads("123456789012345678901").unwrap(),
            Json::BigInt("123456789012345678901".into())
        );
        assert!(matches!(loads("NaN").unwrap(), Json::Float(x) if x.is_nan()));
        assert_eq!(loads("-Infinity").unwrap(), Json::Float(f64::NEG_INFINITY));
        // a repeated key: the first place, the last value
        assert_eq!(
            loads(r#"{"a": 1, "b": 2, "a": 3}"#).unwrap(),
            Json::Object(vec![("a".into(), Json::Int(3)), ("b".into(), Json::Int(2))])
        );
        assert_eq!(
            loads(r#""\ud83d\ude00""#).unwrap(),
            Json::Str("\u{1f600}".into())
        );
        // what json.loads refuses
        for bad in [
            "01",
            "1.",
            "[1,]",
            "{\"a\" 1}",
            "\"a\nb\"",
            "\"\\x\"",
            "[1] 2",
            "",
            "tru",
            "{'a': 1}",
            "\"\\ud83d\"",
        ] {
            assert!(loads(bad).is_err(), "{bad:?} should not parse");
        }
        let e = loads("{\n \"a\": [1,\n  2,,]\n}").unwrap_err();
        assert_eq!((e.line, e.column), (3, 5), "{e}");
    }

    #[test]
    fn string_escapes_as_python() {
        let v = Json::Str("q\"b\\\u{7f}\u{1}\u{1f600}/".into());
        assert_eq!(
            dumps(&v, &DumpOptions::compact()),
            r#""q\"b\\\u007f\u0001\ud83d\ude00/""#
        );
    }

    #[test]
    fn format_g_as_python() {
        for (x, p, want) in [
            (0.0001, 6, "0.0001"),
            (5e-05, 6, "5e-05"),
            (0.0002, 6, "0.0002"),
            (1_234_567.0, 6, "1.23457e+06"),
            (0.000769889123, 6, "0.000769889"),
            (5.10986e-23, 6, "5.10986e-23"),
            (-3.25, 3, "-3.25"),
            (100.0, 3, "100"),
            (1000.0, 3, "1e+03"),
            (9.9996, 4, "10"),
            (0.0, 6, "0"),
            (1.5e-7, 3, "1.5e-07"),
        ] {
            assert_eq!(py_format_g(x, p), want, "{x} .{p}g");
        }
    }
}
