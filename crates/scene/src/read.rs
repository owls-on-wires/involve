//! Typed reads of the scene document's fields, each naming its path in
//! the error it raises (crate-internal).
//!
//! Number fields take what Python's `float()` takes of a JSON value, with
//! two exceptions refused here because a scene never means them: a bool
//! (Python reads `true` as 1.0) and a number written as a string (Python
//! reads `"0.5"` as 0.5).  An integer field (`turns`, `iterations`) takes
//! an integer, or a float with no fraction, which Python's `int()` gives
//! the same value; Python would also truncate 2.7 to 2, which here is
//! refused as the slip it would be.

use crate::error::{Path, SceneError};
use crate::json::Json;

#[cfg(test)]
thread_local! {
    /// The field paths read on this thread while [`record`] runs.
    static RECORD: std::cell::RefCell<Option<std::collections::BTreeSet<String>>> =
        const { std::cell::RefCell::new(None) };
}

/// Runs `f` and returns, with its result, the path pattern of every field
/// the reader looked up meanwhile (present or not): the test of the
/// format's table (`crate::format`).
#[cfg(test)]
pub(crate) fn record<T>(f: impl FnOnce() -> T) -> (T, std::collections::BTreeSet<String>) {
    RECORD.with(|r| *r.borrow_mut() = Some(std::collections::BTreeSet::new()));
    let out = f();
    let set = RECORD.with(|r| r.borrow_mut().take()).unwrap_or_default();
    (out, set)
}

/// An object's fields, with the path to it.
pub(crate) struct Obj<'a> {
    pub kv: &'a [(String, Json)],
    pub path: Path,
}

impl<'a> Obj<'a> {
    /// `v` as an object, or the error that it is not.
    pub fn of(v: &'a Json, path: Path, what: &str) -> Result<Self, SceneError> {
        match v {
            Json::Object(kv) => Ok(Obj { kv, path }),
            _ => Err(SceneError::value(&path, v, format!("an object ({what})"))),
        }
    }

    /// The raw value of `key`, absent or present.  Every read of a field
    /// comes through here, so a test build records each field's path
    /// ([`record`]): the format's table is held to what the reader reads.
    pub fn get(&self, key: &str) -> Option<&'a Json> {
        #[cfg(test)]
        RECORD.with(|r| {
            if let Some(set) = r.borrow_mut().as_mut() {
                set.insert(self.at(key).pattern());
            }
        });
        self.kv.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    /// The raw value of `key`, `None` when absent or null (Python's
    /// `d.get(key)` tested against None).
    pub fn some(&self, key: &str) -> Option<&'a Json> {
        self.get(key).filter(|v| !matches!(v, Json::Null))
    }

    pub fn at(&self, key: &str) -> Path {
        self.path.key(key)
    }

    /// A required field, present and not null.
    pub fn req(&self, key: &str, expected: &str) -> Result<&'a Json, SceneError> {
        match self.get(key) {
            None => Err(SceneError::missing(&self.at(key), expected)),
            Some(Json::Null) => Err(SceneError::value(&self.at(key), &Json::Null, expected)),
            Some(v) => Ok(v),
        }
    }

    pub fn f64(&self, key: &str) -> Result<f64, SceneError> {
        num(self.req(key, "a number")?, &self.at(key))
    }

    pub fn f64_opt(&self, key: &str) -> Result<Option<f64>, SceneError> {
        self.some(key).map(|v| num(v, &self.at(key))).transpose()
    }

    /// A field Python reads as `d.get(key, default)` with a default that is
    /// not None: absent is the default, and null is refused, as Python's
    /// `float(None)` refuses it (null is not "the default" there; leaving
    /// the field out is).
    pub fn f64_or(&self, key: &str, default: f64) -> Result<f64, SceneError> {
        Ok(self
            .strict(key)?
            .map(|v| num(v, &self.at(key)))
            .transpose()?
            .unwrap_or(default))
    }

    /// An optional field Python reads as `d.get(key, default)` and then
    /// converts (`float(...)`, `int(...)`, `np.asarray(...)`): absent is
    /// `None` (the caller's default), present it is the value, and null is
    /// refused, naming the field.
    pub fn strict(&self, key: &str) -> Result<Option<&'a Json>, SceneError> {
        match self.get(key) {
            Some(Json::Null) => Err(SceneError::value(
                &self.at(key),
                &Json::Null,
                "a value, or the field left out for its default (Python converts it, and null does not convert)",
            )
            .adjusted(format!(
                "remove `{key}` to take its default, or write a value in place of null"
            ))),
            v => Ok(v),
        }
    }

    /// [`Obj::f64_or`] without a default: absent `None`, null refused.
    pub fn f64_strict(&self, key: &str) -> Result<Option<f64>, SceneError> {
        self.strict(key)?.map(|v| num(v, &self.at(key))).transpose()
    }

    /// [`Obj::strict`] for an integer field.
    pub fn int_strict(&self, key: &str) -> Result<Option<i64>, SceneError> {
        self.strict(key)?.map(|v| int(v, &self.at(key))).transpose()
    }

    /// [`Obj::strict`] for a string field.
    pub fn string_strict(&self, key: &str) -> Result<Option<String>, SceneError> {
        self.strict(key)?
            .map(|v| string(v, &self.at(key)))
            .transpose()
    }

    /// [`Obj::strict`] for a 3-vector field.
    pub fn vec3_strict(&self, key: &str) -> Result<Option<[f64; 3]>, SceneError> {
        self.strict(key)?
            .map(|v| vec3(v, &self.at(key)))
            .transpose()
    }

    /// [`Obj::strict`] for a boolean field (rung AB.2, 1.18.0: a cord's
    /// `closed`, a wrap's `teeth`): absent is `default`, null is refused as
    /// [`Obj::strict`] refuses it, and anything but `true` or `false` is
    /// refused naming the field (a 1 or a `"yes"` is not read as true).
    pub fn bool_or(&self, key: &str, default: bool) -> Result<bool, SceneError> {
        match self.strict(key)? {
            None => Ok(default),
            Some(Json::Bool(b)) => Ok(*b),
            Some(v) => Err(SceneError::value(&self.at(key), v, "true or false")),
        }
    }

    /// `key` as `true` or `false`, absent `None`, null refused as every
    /// optional field [`Obj::strict`] reads (rung AN.8: an element's `draw`).
    pub fn bool_strict(&self, key: &str) -> Result<Option<bool>, SceneError> {
        match self.strict(key)? {
            None => Ok(None),
            Some(Json::Bool(b)) => Ok(Some(*b)),
            Some(v) => Err(SceneError::value(&self.at(key), v, "true or false")),
        }
    }

    pub fn int_opt(&self, key: &str) -> Result<Option<i64>, SceneError> {
        self.some(key).map(|v| int(v, &self.at(key))).transpose()
    }

    pub fn string(&self, key: &str) -> Result<String, SceneError> {
        string(self.req(key, "a string")?, &self.at(key))
    }

    pub fn string_opt(&self, key: &str) -> Result<Option<String>, SceneError> {
        self.some(key).map(|v| string(v, &self.at(key))).transpose()
    }

    pub fn vec3(&self, key: &str) -> Result<[f64; 3], SceneError> {
        vec3(self.req(key, "three numbers [x, y, z]")?, &self.at(key))
    }

    pub fn vec3_opt(&self, key: &str) -> Result<Option<[f64; 3]>, SceneError> {
        self.some(key).map(|v| vec3(v, &self.at(key))).transpose()
    }

    /// A list (absent or null: empty), each item with its path.
    pub fn list(&self, key: &str, what: &str) -> Result<Vec<(Path, &'a Json)>, SceneError> {
        match self.get(key) {
            None | Some(Json::Null) => Ok(Vec::new()),
            Some(Json::Array(a)) => Ok(a
                .iter()
                .enumerate()
                .map(|(i, v)| (self.at(key).item(i, label(v)), v))
                .collect()),
            Some(v) => Err(SceneError::value(
                &self.at(key),
                v,
                format!("a list of {what}"),
            )),
        }
    }
}

/// Refuses the first key of `kv` that is not one of `names`, naming it
/// and the fields `what` has: `bodies[1](Weight).axs: expected one of
/// body's fields: name, kind, ...; found "axs": [0, 0, 1], a field the
/// format's body does not have`.  The dataclass sections refuse with it
/// as Python's `Body(**b)` does; the `tendons` section with it since rung
/// M.6 (the stranger's walk 1: a misspelled `slak` was read as no slack).
pub(crate) fn unlisted(
    kv: &[(String, Json)],
    path: &Path,
    names: &[&str],
    what: &str,
) -> Result<(), SceneError> {
    let Some((k, v)) = kv.iter().find(|(k, _)| !names.contains(&k.as_str())) else {
        return Ok(());
    };
    let whose = if what.ends_with('s') {
        format!("{what}'")
    } else {
        format!("{what}'s")
    };
    Err(SceneError::new(
        &path.key(k),
        format!(
            "{k:?}: {}, a field the format's {what} does not have",
            v.brief()
        ),
        format!("one of {whose} fields: {}", names.join(", ")),
        match crate::format::nearest(k, names) {
            Some(n) => format!("rename `{k}` to `{n}`, or remove it"),
            None => format!("remove `{k}`, or rename it to one of the fields listed"),
        },
    ))
}

/// The label an array item carries in a path: its `name`, else its `body`.
pub(crate) fn label(v: &Json) -> Option<&str> {
    v.get("name")
        .and_then(Json::as_str)
        .or_else(|| v.get("body").and_then(Json::as_str))
}

pub(crate) fn num(v: &Json, path: &Path) -> Result<f64, SceneError> {
    v.as_f64()
        .ok_or_else(|| SceneError::value(path, v, "a number"))
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "an integral float under 9e15: exact as i64"
)]
pub(crate) fn int(v: &Json, path: &Path) -> Result<i64, SceneError> {
    match v {
        Json::Int(i) => Ok(*i),
        Json::Float(x) if x.fract() == 0.0 && x.abs() < 9.0e15 => Ok(*x as i64),
        _ => Err(SceneError::value(path, v, "an integer")),
    }
}

pub(crate) fn string(v: &Json, path: &Path) -> Result<String, SceneError> {
    v.as_str()
        .map(str::to_string)
        .ok_or_else(|| SceneError::value(path, v, "a string"))
}

/// What a colour field expects, as a refusal says it (rung F.3, 1.7.0).
pub(crate) const COLOR_EXPECTED: &str =
    "a colour \"#rrggbb\": a # and six hexadecimal digits (red, green, blue)";

/// Whether `s` is a colour as the format writes it (rung F.3, 1.7.0):
/// `#` and six hexadecimal digits, either case (CSS reads both, and a
/// maker copies `#FF8800` from a colour picker as often as `#ff8800`).  No
/// alpha, no three-digit short form, no name: one spelling a colour, which
/// the viewer reads as it is written.
#[must_use]
pub fn is_color(s: &str) -> bool {
    s.strip_prefix('#')
        .is_some_and(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// A colour field's value (rung F.3): a string [`is_color`] takes, else
/// refused naming the field.
pub(crate) fn color(v: &Json, path: &Path) -> Result<String, SceneError> {
    match v.as_str() {
        Some(s) if is_color(s) => Ok(s.to_string()),
        _ => Err(SceneError::value(path, v, COLOR_EXPECTED)),
    }
}

pub(crate) fn vec3(v: &Json, path: &Path) -> Result<[f64; 3], SceneError> {
    let row = nums(v, path, Some(3), "three numbers [x, y, z]")?;
    Ok([row[0], row[1], row[2]])
}

/// An array of numbers, of length `n` when given.
pub(crate) fn nums(
    v: &Json,
    path: &Path,
    n: Option<usize>,
    expected: &str,
) -> Result<Vec<f64>, SceneError> {
    let Json::Array(a) = v else {
        return Err(SceneError::value(path, v, expected));
    };
    if n.is_some_and(|n| a.len() != n) {
        return Err(SceneError::value(path, v, expected));
    }
    a.iter()
        .enumerate()
        .map(|(i, x)| {
            x.as_f64()
                .ok_or_else(|| SceneError::value(&path.item(i, None), x, "a number"))
        })
        .collect()
}

/// A table [[c0, c1, ...], ...] of rows of `width` numbers (a drive's
/// angle, a load's force, a duty cap), at least one row.
pub(crate) fn table(
    v: &Json,
    path: &Path,
    width: usize,
    expected: &str,
) -> Result<Vec<Vec<f64>>, SceneError> {
    let Json::Array(rows) = v else {
        return Err(SceneError::value(path, v, expected));
    };
    if rows.is_empty() {
        return Err(SceneError::value(
            path,
            v,
            format!("{expected}, at least one row"),
        ));
    }
    rows.iter()
        .enumerate()
        .map(|(i, r)| nums(r, &path.item(i, None), Some(width), expected))
        .collect()
}

/// A unit vector's length: `np.linalg.norm` of a 3-vector, `sqrt(x.x)`.
pub(crate) fn norm(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}
