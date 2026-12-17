//! `tests/budgets.toml`'s one parser and its types (rung AL.13), shared
//! by `budgets.rs` (the budgets themselves, `--features budgets`) and
//! `budgets_file.rs` (the fast tier): the file is parsed and its refusals
//! held on every CI run, not only on the full tier's, so a malformed
//! budgets file cannot pass the fast run and wait for the slow one to be
//! found.  A test module, as `staged/` is, rather than the testkit's: the
//! parser is the budgets test's, and one copy of it is what both read.

use std::collections::BTreeMap;

/// A value of `budgets.toml`: the subset of TOML the file uses.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// A number (every count, date-free value and ratio).
    Num(f64),
    /// A `"string"` without escapes.
    Str(String),
}

/// One `[kind.name]` section: its header's line (1-based) and its keys.
#[derive(Debug, Clone)]
pub struct Section {
    /// The header's line, 1-based, for a refusal that names it.
    pub line: usize,
    /// The section's keys and their values.
    pub keys: BTreeMap<String, Value>,
}

/// `tests/budgets.toml` as `kind.name -> section`.
pub type Budgets = BTreeMap<String, Section>;

/// The keys a section kind takes (rung AL.2): `(kind, required, optional)`.
/// A key outside both is refused by its line, as a misspelt baseline would
/// otherwise be read as absent and its budget never held; a section kind
/// outside the list is refused by its header's.  `[steps.*]` is
/// `invariants.rs`'s (it reads `[steps.invariants]` itself), listed so the
/// file is checked whole here.
pub const SCHEMA: &[(&str, &[&str], &[&str])] = &[
    (
        "instructions",
        &[
            "flags",
            "baseline",
            "baseline_date",
            "baseline_commit",
            "fail_over",
        ],
        // a run's: scene, duration; the previous baseline's record
        // (measured_v6, previous_baseline); guides': mesh, facets and
        // Q2's bound (check_one_guide x bound_factor)
        &[
            "scene",
            "duration",
            "mesh",
            "facets",
            "check_one_guide",
            "bound_factor",
            "measured_v6",
            "previous_baseline",
        ],
    ),
    (
        "heap",
        &["baseline", "baseline_date", "baseline_commit", "fail_over"],
        &[],
    ),
    (
        "allocations",
        &["baseline", "baseline_date", "baseline_commit", "fail_over"],
        &[],
    ),
    (
        "startup",
        &[
            "run",
            "baseline",
            "baseline_bytes_read",
            "baseline_date",
            "baseline_commit",
            "fail_over",
        ],
        &[],
    ),
    // `[scale.*]` is `scale.rs`'s (rung AL.4: the scale ladder's stress
    // test reads it itself), listed so the file is checked whole here
    (
        "scale",
        &[
            "n",
            "frames",
            "instructions",
            "heap",
            "cpu",
            "baseline_date",
            "baseline_commit",
            "fail_over",
        ],
        &[],
    ),
    (
        "steps",
        &[
            "nominal_steps",
            "measured_steps",
            "measured_date",
            "fail_at_steps",
        ],
        &[],
    ),
];

/// Parses `budgets.toml`'s text (`path` names it in a refusal).  The
/// parser takes `[kind.name]` headers, `key = value` lines (a number or a
/// `"string"` without escapes) and `#` comment lines; anything else, a key
/// [`SCHEMA`] does not give the section's kind, or a section without one
/// of its kind's required keys, is refused by line, so a budget written in
/// a form the test does not read is never silently lost.
pub fn parse(text: &str, path: &str) -> Result<Budgets, String> {
    let mut out = Budgets::new();
    let mut section: Option<(String, &[&str], &[&str])> = None;
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        let at = format!("{path}:{}: {raw:?}", i + 1);
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
            if name.is_empty() || out.contains_key(name) {
                return Err(format!("{at}: an empty or repeated section"));
            }
            let kind = name.split_once('.').map_or("", |(k, _)| k);
            let Some(&(_, req, opt)) = SCHEMA.iter().find(|(k, _, _)| *k == kind) else {
                return Err(format!(
                    "{at}: an unknown section kind {kind:?} (the kinds: {})",
                    SCHEMA.iter().map(|s| s.0).collect::<Vec<_>>().join(", ")
                ));
            };
            out.insert(
                name.to_string(),
                Section {
                    line: i + 1,
                    keys: BTreeMap::new(),
                },
            );
            section = Some((name.to_string(), req, opt));
            continue;
        }
        let Some((key, val)) = line.split_once('=') else {
            return Err(format!("{at}: not `key = value`"));
        };
        let (key, val) = (key.trim(), val.trim());
        let value = if let Some(inner) = val.strip_prefix('"').and_then(|r| r.strip_suffix('"')) {
            if inner.contains(['"', '\\']) {
                return Err(format!("{at}: a string with an escape"));
            }
            Value::Str(inner.to_string())
        } else {
            match val.parse::<f64>().ok().filter(|x| x.is_finite()) {
                Some(x) => Value::Num(x),
                None => return Err(format!("{at}: not a number or a plain string")),
            }
        };
        let Some((sec, req, opt)) = &section else {
            return Err(format!("{at}: a key before any section"));
        };
        if !req.contains(&key) && !opt.contains(&key) {
            return Err(format!(
                "{at}: an unknown key {key:?} in [{sec}] (its kind takes {})",
                req.iter()
                    .chain(opt.iter())
                    .copied()
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        let keys = &mut out
            .get_mut(sec)
            .ok_or_else(|| format!("{at}: lost section"))?
            .keys;
        if keys.insert(key.to_string(), value).is_some() {
            return Err(format!("{at}: a repeated key"));
        }
    }
    for (name, s) in &out {
        let kind = name.split_once('.').map_or("", |(k, _)| k);
        if let Some((_, req, _)) = SCHEMA.iter().find(|(k, _, _)| *k == kind)
            && let Some(missing) = req.iter().find(|k| !s.keys.contains_key(**k))
        {
            return Err(format!(
                "{path}:{}: [{name}] lacks its key {missing:?}",
                s.line
            ));
        }
    }
    Ok(out)
}

/// `tests/budgets.toml`, parsed; a refusal fails the test with its line.
#[allow(
    clippy::panic,
    reason = "test support: a budgets file the tests cannot read fails the test that read it"
)]
pub fn budgets() -> Budgets {
    let path = involve_testkit::repo_root().join("tests/budgets.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    parse(&text, "tests/budgets.toml").unwrap_or_else(|e| panic!("{e}"))
}

/// A number of a budget's section.
#[allow(
    clippy::panic,
    reason = "test support: a budgets file the tests cannot read fails the test that read it"
)]
pub fn num(b: &Section, k: &str) -> f64 {
    match b.keys.get(k) {
        Some(Value::Num(x)) => *x,
        other => panic!(
            "budgets.toml:{}: {k} should be a number, found {other:?}",
            b.line
        ),
    }
}

/// A string of a budget's section.
#[allow(
    clippy::panic,
    reason = "test support: a budgets file the tests cannot read fails the test that read it"
)]
pub fn st<'a>(b: &'a Section, k: &str) -> &'a str {
    match b.keys.get(k) {
        Some(Value::Str(s)) => s,
        other => panic!(
            "budgets.toml:{}: {k} should be a string, found {other:?}",
            b.line
        ),
    }
}

/// The sections of one kind, by name (`[heap.r4_stroke]` is `r4_stroke`).
pub fn of_kind<'a>(all: &'a Budgets, kind: &str) -> Vec<(String, &'a Section)> {
    all.iter()
        .filter_map(|(name, b)| {
            name.strip_prefix(kind)
                .and_then(|n| n.strip_prefix('.'))
                .map(|n| (n.to_string(), b))
        })
        .collect()
}
