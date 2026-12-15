//! The scene's errors: every refusal names the field, the path to it, what
//! was found there and what is expected, so the message says how to fix
//! the scene (rung R.1, 0.2.0: "Malformed scenes give messages
//! naming the field").

use std::fmt;

use crate::json::Json;
use crate::validate::Limit;

/// A scene refused, or a scene file that could not be read.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneError {
    /// The scene file, when the scene came from one.
    pub file: Option<String>,
    /// The path to the field in the document, e.g.
    /// `bodies[2](drum).guides[0](top).radius`: object keys joined by `.`,
    /// array items by `[index]`, and an item's `name` (or `body`) in
    /// parentheses after it, so a message points at the field a person
    /// would look for.  Empty for the document itself.
    pub field: String,
    /// What was found there: the value as JSON (shortened), "nothing" when
    /// the field is missing, or the fact that contradicts the rule.
    pub found: String,
    /// What the format expects there, in words.
    pub expected: String,
    /// What to change so the scene reads (rung AK.9): an imperative that
    /// names the field or the value, never empty.  The message appends it
    /// after `found` as `; adjust: ...`.
    pub adjust: String,
}

impl SceneError {
    /// A refusal of the field at `path` by a rule of its own, with the
    /// adjustment written for it (rung AK.9): what to change, an
    /// imperative naming the field or the value.
    pub fn new(
        path: &Path,
        found: impl Into<String>,
        expected: impl Into<String>,
        adjust: impl Into<String>,
    ) -> Self {
        SceneError {
            file: None,
            field: path.to_string(),
            found: found.into(),
            expected: expected.into(),
            adjust: adjust.into(),
        }
    }

    /// A refusal of the value `v` at `path` for its type or form: the
    /// adjustment, derived, is to write what is expected in its place.
    pub fn value(path: &Path, v: &Json, expected: impl Into<String>) -> Self {
        let expected = expected.into();
        let adjust = format!("replace {} with {expected}", Self::subject(path));
        Self::new(path, v.brief(), expected, adjust)
    }

    /// The field at `path` is missing: the adjustment, derived, is to add
    /// it.
    pub fn missing(path: &Path, expected: impl Into<String>) -> Self {
        let expected = expected.into();
        let name = path.name();
        let adjust = if name.is_empty() {
            format!("write {expected}")
        } else {
            format!("add the field `{name}`: {expected}")
        };
        Self::new(path, "nothing (the field is missing)", expected, adjust)
    }

    /// The number `x` at `path` outside the bound `l` (`found` the number
    /// as the message writes it): the adjustment, derived from the bound,
    /// is the side to move it to and, where they undo the slip, the value
    /// with its sign flipped or scaled by 1000 (millimetres written as
    /// metres, grams as kilograms: the slips `validate`'s bounds are
    /// drawn to catch).
    pub fn limit(path: &Path, x: f64, found: impl Into<String>, l: &Limit) -> Self {
        Self::new(path, found, l.expected(), l.adjustment(x))
    }

    /// The same error with its adjustment replaced by `adjust`: a site
    /// whose generic words would mislead (a form refused by a rule, not
    /// by its type) says its own.
    #[must_use]
    pub fn adjusted(mut self, adjust: impl Into<String>) -> Self {
        self.adjust = adjust.into();
        self
    }

    /// What a derived adjustment names: the field (`` `radius` ``), or
    /// the item or the document when the path ends at one.
    fn subject(path: &Path) -> String {
        let name = path.name();
        if name.is_empty() {
            "the value".to_string()
        } else {
            format!("`{name}`")
        }
    }

    /// The same error, said of the scene file `file`.
    #[must_use]
    pub fn in_file(mut self, file: impl Into<String>) -> Self {
        self.file = Some(file.into());
        self
    }

    /// The last part of the field's path: the field's own name.
    #[must_use]
    pub fn field_name(&self) -> &str {
        let last = self.field.rsplit('.').next().unwrap_or("");
        last.split(['[', '(']).next().unwrap_or(last)
    }
}

impl fmt::Display for SceneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(file) = &self.file {
            write!(f, "{file}: ")?;
        }
        let field = if self.field.is_empty() {
            "the scene"
        } else {
            &self.field
        };
        write!(
            f,
            "{field}: expected {}; found {}; adjust: {}",
            self.expected, self.found, self.adjust
        )
    }
}

impl std::error::Error for SceneError {}

/// A path into the scene document, built as the reader descends, for
/// [`SceneError::field`].
#[derive(Clone, Debug, Default)]
pub struct Path {
    parts: Vec<String>,
}

impl Path {
    /// The document itself.
    #[must_use]
    pub fn root() -> Self {
        Path::default()
    }

    /// The field `key` of the object at this path.
    #[must_use]
    pub fn key(&self, key: &str) -> Path {
        let mut p = self.clone();
        p.parts.push(format!(".{key}"));
        p
    }

    /// Item `i` of the array at this path, labelled with the item's name
    /// when it has one (`bodies[2](drum)`).
    #[must_use]
    pub fn item(&self, i: usize, label: Option<&str>) -> Path {
        let mut p = self.clone();
        match label {
            Some(l) => p.parts.push(format!("[{i}]({l})")),
            None => p.parts.push(format!("[{i}]")),
        }
        p
    }
}

impl Path {
    /// The last key of the path with an item's index kept
    /// (`guides[0]`'s field `radius` is `radius`; the item `bodies[2]`
    /// is `bodies[2]`), empty for the document itself: what a derived
    /// adjustment names.
    #[must_use]
    pub fn name(&self) -> String {
        let Some(i) = self.parts.iter().rposition(|p| p.starts_with('.')) else {
            return String::new();
        };
        let mut s: String = self.parts[i..].concat();
        s.remove(0);
        // an item's label is the path's, not the name's: `cables[1]`
        match s.find('(') {
            Some(j) if s.ends_with(')') => {
                s.truncate(j);
                s
            }
            _ => s,
        }
    }

    /// The path with every array index (and its label) written `[]`:
    /// `bodies[].guides[].radius`, the form the format's field table
    /// ([`crate::format::FIELDS`]) names a field by.
    #[must_use]
    pub fn pattern(&self) -> String {
        pattern_of(&self.to_string())
    }
}

/// A field path as an error names it (`bodies[2](drum).guides[0](top).radius`)
/// with every index and label written `[]` (`bodies[].guides[].radius`).
#[must_use]
pub fn pattern_of(field: &str) -> String {
    let mut out = String::with_capacity(field.len());
    let mut rest = field;
    while let Some(i) = rest.find('[') {
        out.push_str(&rest[..i]);
        out.push_str("[]");
        let after = &rest[i..];
        let close = after.find(']').map_or(after.len(), |c| c + 1);
        let mut tail = &after[close..];
        // an item's label, `(name)`: up to its closing parenthesis
        if tail.starts_with('(') {
            let end = tail.find(')').map_or(tail.len(), |c| c + 1);
            tail = &tail[end..];
        }
        rest = tail;
    }
    out.push_str(rest);
    out
}

impl fmt::Display for Path {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s: String = self.parts.concat();
        f.write_str(s.strip_prefix('.').unwrap_or(&s))
    }
}
