//! The scene's errors: every refusal names the field, the path to it, what
//! was found there and what is expected, so the message says how to fix
//! the scene (RUST-GOAL.md, rung R.1: "Malformed scenes give messages
//! naming the field").

use std::fmt;

use crate::json::Json;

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
}

impl SceneError {
    /// A refusal of the field at `path`.
    pub fn new(path: &Path, found: impl Into<String>, expected: impl Into<String>) -> Self {
        SceneError {
            file: None,
            field: path.to_string(),
            found: found.into(),
            expected: expected.into(),
        }
    }

    /// A refusal of the value `v` at `path`.
    pub fn value(path: &Path, v: &Json, expected: impl Into<String>) -> Self {
        Self::new(path, v.brief(), expected)
    }

    /// The field at `path` is missing.
    pub fn missing(path: &Path, expected: impl Into<String>) -> Self {
        Self::new(path, "nothing (the field is missing)", expected)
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
            "{field}: expected {}; found {}",
            self.expected, self.found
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
