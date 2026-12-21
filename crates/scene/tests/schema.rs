//! The scene format's JSON Schema (rung AK.8 of 1.25.0): every field's type
//! words have a mapping and every limit a route; the validator reads the
//! subset it was written for and refuses any other keyword; and every
//! committed scene the reader takes, the schema takes (the scenes under
//! `docs/examples/`, `tests/cases/`, `tests/design/`, `tests/golden/`
//! and this crate's fixtures; the packed examples,
//! the release's examples asset, are `crates/involve/tests/schema.rs`'s,
//! which builds it and reads the containers).  The probes of each bound and each required field, refused
//! by both the schema and the reader, are `crate::format`'s unit tests
//! (they splice the every-field scene those tests build).
//!
//! Rung AN.7 regenerated the schema for version 19, the one version the
//! input commands read: a scene is held to it as it is written, and "the
//! reader" is the input commands' (`Scene::parse_input`'s gate refusing
//! versions 1 to 18 by name, then the reader and the input rules); through
//! AN.6 a version-19 scene was held to the old schema through its old written
//! form.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::{Path, PathBuf};

use involve_scene::format::FIELDS;
use involve_scene::json::{Json, loads};
use involve_scene::schema::{
    self, Alt, Base, KEYWORDS, Pattern, RELATIONAL, Route, parse_type, routes, validate,
};
use involve_scene::validate::LIMITS;
use involve_scene::{FORMAT_VERSION, Scene, SceneError};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `doc` read as an input command reads it (rung AN.7): a version of 1 to 18
/// refused by name (`Scene::parse_input`'s gate), then read and held to the
/// input rules.  (A scene of bodies alone, which the reader takes and the
/// commands refuse, is not one the schema can tell: it is taken here.)
fn input(doc: &Json, p: &Path) -> Result<(), SceneError> {
    involve_scene::migrate::refuse_earlier(doc, "s.json")?;
    Scene::from_json(doc, Some(p.to_path_buf()))?.validate()
}

fn the_schema() -> Json {
    schema::schema().unwrap_or_else(|e| panic!("the schema: {e}"))
}

/// Every row's type words parse, and an unknown phrase is an error that
/// names it (the pass line's "a test fails on any `ty` phrase without a
/// mapping").
#[test]
fn every_type_phrase_has_a_mapping() {
    let mut unmapped = Vec::new();
    for f in FIELDS {
        if let Err(e) = parse_type(f.ty) {
            unmapped.push(format!("{}: {e}", f.path));
        }
    }
    assert!(
        unmapped.is_empty(),
        "type words with no mapping:\n{}",
        unmapped.join("\n")
    );
    for words in [
        "a frobnicator",
        "number (m) or a frobnicator",
        "[[t, q]] (s)",
        "[x, y, z",
    ] {
        let e = parse_type(words).expect_err(words);
        assert!(e.contains("no mapping"), "{words}: {e}");
    }
    // a few phrases' readings, as the schema writes them
    assert_eq!(
        parse_type("number (N; a joint spring's N m on a hinge)").unwrap(),
        vec![Alt::Base(Base::Number)]
    );
    assert_eq!(
        parse_type("\"right\", \"left\" or null").unwrap(),
        vec![
            Alt::Literal(Json::Str("right".into())),
            Alt::Literal(Json::Str("left".into())),
            Alt::Literal(Json::Null)
        ]
    );
    assert_eq!(
        parse_type("3x3 (or 9 numbers) (kg m^2) or null").unwrap(),
        vec![Alt::Base(Base::Inertia), Alt::Literal(Json::Null)]
    );
    assert_eq!(
        parse_type("true, 1, -1 or null").unwrap(),
        vec![
            Alt::Literal(Json::Bool(true)),
            Alt::Literal(Json::Int(1)),
            Alt::Literal(Json::Int(-1)),
            Alt::Literal(Json::Null)
        ]
    );
}

/// Every limit a row names reaches the schema by one route, and every
/// limit of `LIMITS` is named by a row; the relational ones are the only
/// limits the schema does not hold, each named with its reason.
#[test]
fn every_limit_has_a_route() {
    let mut used = std::collections::BTreeSet::new();
    for f in FIELDS {
        let r = routes(f).unwrap_or_else(|e| panic!("{e}"));
        // each limit by one route at least (a table's limit may bound its
        // plain number and a column), and no route a limit the row does not name
        for n in f.limits {
            assert!(
                r.iter().any(|(x, _)| x == n),
                "{}: {n} has no route",
                f.path
            );
        }
        for (n, _) in &r {
            assert!(f.limits.contains(n), "{}: a route for {n}", f.path);
        }
        for (n, route) in r {
            if route != Route::Relational {
                used.insert(n);
            }
        }
    }
    // (rung AN.7: the particle solver's limits, which no field of version 19 names, are not the
    // schema's; `format::named`)
    for (n, _) in LIMITS
        .iter()
        .filter(|(n, _)| involve_scene::format::named(n))
    {
        let relational = RELATIONAL.iter().any(|(_, l, _)| l == n);
        assert!(
            used.contains(n) || relational,
            "{n}: no field takes it into the schema, and it is not relational"
        );
    }
    let only_relational: Vec<&str> = LIMITS
        .iter()
        .map(|(n, _)| *n)
        .filter(|n| !used.contains(n))
        .collect();
    println!("limits the schema does not hold (the reader's): {only_relational:?}");
}

/// The schema uses the subset's keywords only (the validator would refuse
/// any other), declares 2020-12, and its versions are the reader's.
#[test]
fn the_schema_is_in_the_subset_and_declares_its_dialect() {
    /// The keywords of the schema `v` (a name map's keys, `properties`'
    /// and `dependentRequired`'s, are names, and a `default` is data).
    fn keys(v: &Json, names: bool, out: &mut Vec<String>) {
        match v {
            Json::Object(kv) => {
                for (k, x) in kv {
                    if names {
                        keys(x, false, out);
                        continue;
                    }
                    out.push(k.clone());
                    match k.as_str() {
                        "default" | "enum" | "required" | "dependentRequired" => {}
                        "properties" => keys(x, true, out),
                        _ => keys(x, false, out),
                    }
                }
            }
            Json::Array(a) => a.iter().for_each(|x| keys(x, false, out)),
            _ => {}
        }
    }
    let s = the_schema();
    let mut all = Vec::new();
    keys(&s, false, &mut all);
    let outside: Vec<&String> = all
        .iter()
        .filter(|k| !KEYWORDS.contains(&k.as_str()))
        .collect();
    assert!(
        outside.is_empty(),
        "keywords outside the subset: {outside:?}"
    );
    assert_eq!(
        s.get("$schema").and_then(Json::as_str),
        Some(schema::DIALECT)
    );
    let v = s
        .get("properties")
        .and_then(|p| p.get("involve_scene"))
        .and_then(|p| p.get("enum"));
    // the one version the input commands read (rung AN.7; through 1.27.0 every version the
    // reader took, and `true`, read as 1)
    assert_eq!(v, Some(&Json::Array(vec![Json::Int(FORMAT_VERSION)])));
    // validating against itself breaches only where a scene's rules do,
    // never with an unknown keyword
    let r = validate(
        &s,
        &loads(&format!(
            r#"{{"involve_scene": {FORMAT_VERSION}, "bodies": []}}"#
        ))
        .unwrap(),
    );
    assert_eq!(r, Ok(()));
}

/// The validator's keywords, each on a value it takes and one it refuses.
#[test]
fn the_validator_reads_each_keyword() {
    let cases: &[(&str, &str, bool)] = &[
        (r#"{"type": "integer"}"#, "3.0", true),
        (r#"{"type": "integer"}"#, "3.5", false),
        (r#"{"type": "number"}"#, "true", false),
        (r#"{"type": ["number", "null"]}"#, "null", true),
        (r#"{"enum": [1, "a"]}"#, "1.0", true),
        (r#"{"enum": [1, "a"]}"#, "\"b\"", false),
        (r#"{"minimum": 0}"#, "0", true),
        (r#"{"exclusiveMinimum": 0}"#, "0", false),
        (r#"{"maximum": 1}"#, "1.5", false),
        (r#"{"exclusiveMaximum": 1}"#, "0.5", true),
        (r#"{"minimum": 0}"#, "\"not a number\"", true),
        (r#"{"minItems": 2}"#, "[1]", false),
        (r#"{"maxItems": 2}"#, "[1, 2, 3]", false),
        (r#"{"items": {"type": "number"}}"#, "[1, \"x\"]", false),
        (
            r#"{"prefixItems": [{"type": "string"}], "items": {"type": "number"}}"#,
            "[\"a\", 1]",
            true,
        ),
        (
            r#"{"prefixItems": [{"type": "string"}], "items": false}"#,
            "[\"a\", 1]",
            false,
        ),
        (r#"{"required": ["a"]}"#, "{\"b\": 1}", false),
        (
            r#"{"properties": {"a": {"type": "string"}}}"#,
            "{\"a\": 1}",
            false,
        ),
        (
            r#"{"properties": {"a": {}}, "additionalProperties": false}"#,
            "{\"a\": 1, \"b\": 2}",
            false,
        ),
        (r#"{"properties": {"a": {}}}"#, "{\"a\": 1, \"b\": 2}", true),
        (
            r#"{"anyOf": [{"type": "string"}, {"type": "number"}]}"#,
            "1",
            true,
        ),
        (
            r#"{"anyOf": [{"type": "string"}, {"type": "number"}]}"#,
            "null",
            false,
        ),
        (r#"{"pattern": "^#[0-9a-fA-F]{6}$"}"#, "\"#a0B1c2\"", true),
        (r#"{"pattern": "^#[0-9a-fA-F]{6}$"}"#, "\"#a0B1c\"", false),
        (r#"{"pattern": "^#[0-9a-fA-F]{6}$"}"#, "\"#a0B1c2d\"", false),
        (
            r#"{"description": "x", "default": 1, "title": "t", "$comment": "c"}"#,
            "2",
            true,
        ),
    ];
    for (s, v, ok) in cases {
        let r = validate(&loads(s).unwrap(), &loads(v).unwrap());
        assert_eq!(r.is_ok(), *ok, "{s} on {v}: {r:?}");
    }
    // a keyword outside the subset is refused, not ignored
    for s in [
        r#"{"oneOf": []}"#,
        r##"{"$ref": "#"}"##,
        r#"{"if": {}}"#,
        r#"{"pattern": "^a+$"}"#,
    ] {
        let r = validate(&loads(s).unwrap(), &loads("\"a\"").unwrap());
        assert!(r.is_err(), "{s}: {r:?}");
    }
    assert!(Pattern::parse("^#[0-9a-fA-F]{6}$").is_some());
    assert!(Pattern::parse("#[0-9]").is_none());
}

/// The committed scenes under `dirs`: every `.json` file that names
/// `involve_scene`.
fn scenes(dirs: &[PathBuf]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = dirs.to_vec();
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "json")
                && std::fs::read_to_string(&p).is_ok_and(|t| t.contains("\"involve_scene\""))
            {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

/// Every committed scene the reader takes (read and validated), the schema
/// takes; the count of each folder's, and of the scenes the reader refuses
/// (a ladder's waiting case, a fixture of a refusal) with the schema's
/// verdict on them, printed.  The reader is the input commands' ([`input`],
/// rung AN.7), so a scene of an earlier version (`tests/fixtures/format`'s
/// every-field scene, kept old on purpose) is one it refuses.
#[test]
fn every_committed_scene_the_reader_takes_validates() {
    let s = the_schema();
    let root = repo();
    let dirs = [
        "docs/examples",
        "tests/cases",
        "tests/design",
        "tests/golden",
        // (rung AN.7: not `tests/fixtures/format`, whose every-field scene is kept in the old
        // layout on purpose, the input commands refusing it; `format`'s tests read it moved into
        // version 19's)
        "crates/scene/tests/fixtures",
    ];
    let mut failures = Vec::new();
    for dir in dirs {
        let files = scenes(&[root.join(dir)]);
        assert!(!files.is_empty(), "{dir}: no scenes");
        let (mut taken, mut refused, mut both) = (0, 0, 0);
        for p in &files {
            let text = std::fs::read_to_string(p).unwrap();
            let Ok(doc) = loads(&text) else {
                refused += 1;
                continue;
            };
            let read = input(&doc, p);
            let verdict = validate(&s, &doc);
            if read.is_ok() {
                taken += 1;
                if let Err(b) = verdict {
                    failures.push(format!(
                        "{}: {}",
                        p.strip_prefix(&root).unwrap_or(p).display(),
                        b.iter()
                            .take(3)
                            .map(ToString::to_string)
                            .collect::<Vec<_>>()
                            .join("; ")
                    ));
                }
            } else {
                refused += 1;
                if verdict.is_err() {
                    both += 1;
                }
            }
        }
        println!(
            "{dir}: {} scenes, {taken} the reader takes (each validates), {refused} it refuses \
             ({both} of them the schema too)",
            files.len()
        );
        assert!(taken > 0, "{dir}: the reader takes none");
    }
    assert!(
        failures.is_empty(),
        "{} scenes the reader takes break the schema:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// The forms a key of a docs example is set to in
/// `no_form_the_reader_takes_in_a_docs_example_is_refused`: null, each
/// boolean, numbers small and large, strings, lists and an object (the
/// probe attempt 1 of rung AK.8's verifier ran in Python, here a test).
fn forms() -> Vec<Json> {
    [
        "null",
        "true",
        "false",
        "0",
        "1",
        "-1",
        "2",
        "0.5",
        "1e9",
        "-1e9",
        "\"\"",
        "\"x\"",
        "[]",
        "{}",
        "[0.5, 0.5, 0.5]",
        "[0.5]",
    ]
    .iter()
    .map(|t| loads(t).unwrap())
    .collect()
}

/// Every key at every depth of `v`, as the list of steps to it (a key, or
/// an index in a list).
fn key_paths(v: &Json, at: &mut Vec<Step>, out: &mut Vec<Vec<Step>>) {
    match v {
        Json::Object(kv) => {
            for (k, x) in kv {
                at.push(Step::Key(k.clone()));
                out.push(at.clone());
                key_paths(x, at, out);
                at.pop();
            }
        }
        Json::Array(a) => {
            for (i, x) in a.iter().enumerate() {
                at.push(Step::Item(i));
                key_paths(x, at, out);
                at.pop();
            }
        }
        _ => {}
    }
}

/// One step of a path into a document.
#[derive(Clone, Debug)]
enum Step {
    Key(String),
    Item(usize),
}

/// The value at `steps` in `doc`.
fn at_mut<'a>(doc: &'a mut Json, steps: &[Step]) -> &'a mut Json {
    steps.iter().fold(doc, |v, s| match (s, v) {
        (Step::Key(k), Json::Object(kv)) => {
            kv.iter_mut().find(|(x, _)| x == k).map(|(_, y)| y).unwrap()
        }
        (Step::Item(i), Json::Array(a)) => &mut a[*i],
        (s, _) => panic!("{s:?}: not in the document"),
    })
}

/// Whatever the schema refuses the reader refuses, on every docs example
/// with each key at every depth set to each of [`forms`] (attempt 2 of rung
/// AK.8: attempt 1's schema refused `"design_check": 1`, null lists and
/// `"involve_scene": true`, which the reader takes and `involve check`
/// runs).  The every-field scene's probe (`crate::format`'s
/// `the_schema_refuses_no_value_the_reader_takes`) reaches each field once;
/// this one reaches them in the contexts the examples give, each example as
/// written (version 19, the schema's since rung AN.7) and read as an input
/// command reads it ([`input`]).
#[test]
fn no_form_the_reader_takes_in_a_docs_example_is_refused() {
    let s = the_schema();
    let root = repo();
    let files = scenes(&[root.join("docs/examples")]);
    assert!(!files.is_empty(), "docs/examples: no scenes");
    let forms = forms();
    let (mut probes, mut taken, mut by_both, mut by_reader) = (0, 0, 0, 0);
    let mut stricter = Vec::new();
    for p in &files {
        let doc = loads(&std::fs::read_to_string(p).unwrap()).unwrap();
        let mut paths = Vec::new();
        key_paths(&doc, &mut Vec::new(), &mut paths);
        for steps in &paths {
            for f in &forms {
                let mut d = doc.clone();
                *at_mut(&mut d, steps) = f.clone();
                probes += 1;
                let reader = input(&d, p);
                let schema = validate(&s, &d);
                match (reader.is_ok(), schema.is_ok()) {
                    (true, false) => stricter.push(format!(
                        "{} {steps:?} = {}: {:?}",
                        p.strip_prefix(&root).unwrap_or(p).display(),
                        f.brief(),
                        schema
                            .err()
                            .unwrap_or_default()
                            .first()
                            .map(ToString::to_string)
                    )),
                    (true, true) => taken += 1,
                    (false, false) => by_both += 1,
                    (false, true) => by_reader += 1,
                }
            }
        }
    }
    assert!(
        stricter.is_empty(),
        "{} forms the reader takes and the schema refuses:\n{}",
        stricter.len(),
        stricter.join("\n")
    );
    println!(
        "{} docs examples, {probes} probes: {taken} taken by both, {by_both} refused by both, \
         {by_reader} by the reader alone (a rule between fields, a name, a bound's bottom), \
         none by the schema alone",
        files.len()
    );
}

/// Every number of every guide in `tests/fixtures/format/every_field.json` (each
/// guide field the format names has a slot there), set past `GUIDE` on
/// either side, is refused by the schema as by the reader (rung AK.13b,
/// AK.8's verifier's note 1: the schema held `GUIDE` on `point` alone,
/// and an editor took a guide's `radius` of 13674.3 that the reader
/// refuses); the fields reached are every guide field the table bounds by
/// `GUIDE`, and every numeric one.  `no_form_the_reader_takes_in_a_docs_example_is_refused`
/// and the format's own probe hold that the bound refuses nothing the
/// reader takes.
#[test]
fn every_guide_number_past_its_bound_is_refused_by_both() {
    use involve_scene::validate::GUIDE;
    let s = the_schema();
    let path = repo().join("tests/fixtures/format/every_field.json");
    let doc = loads(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let mut paths = Vec::new();
    key_paths(&doc, &mut Vec::new(), &mut paths);
    // a numeric leaf under bodies[i].guides[j], and its field's pattern
    let mut reached = std::collections::BTreeSet::new();
    let mut probes = 0;
    for steps in &paths {
        let in_guide = matches!(
            steps.as_slice(),
            [Step::Key(b), Step::Item(_), Step::Key(g), Step::Item(_), Step::Key(_), ..]
                if b == "bodies" && g == "guides"
        );
        if !in_guide {
            continue;
        }
        let mut leaves = Vec::new();
        let mut d = doc.clone();
        let v = at_mut(&mut d, steps).clone();
        match &v {
            Json::Int(_) | Json::Float(_) => leaves.push(steps.clone()),
            Json::Array(a) => {
                for (i, x) in a.iter().enumerate() {
                    if matches!(x, Json::Int(_) | Json::Float(_)) {
                        let mut s2 = steps.clone();
                        s2.push(Step::Item(i));
                        leaves.push(s2);
                    }
                }
            }
            _ => {}
        }
        let field = steps
            .iter()
            .map(|s| match s {
                Step::Key(k) => format!(".{k}"),
                Step::Item(_) => "[]".into(),
            })
            .collect::<String>();
        for leaf in &leaves {
            for x in [2.0 * GUIDE.hi, 2.0 * GUIDE.lo] {
                let mut d = doc.clone();
                *at_mut(&mut d, leaf) = Json::Float(x);
                probes += 1;
                let reader = Scene::from_json(&d, Some(path.clone())).and_then(|x| x.validate());
                assert!(reader.is_err(), "{leaf:?} = {x}: the reader takes it");
                assert!(
                    validate(&s, &d).is_err(),
                    "{leaf:?} = {x}: the schema takes what the reader refuses by GUIDE"
                );
            }
            reached.insert(field[1..].to_string());
        }
    }
    let bounded: Vec<&str> = FIELDS
        .iter()
        .filter(|f| f.path.starts_with("bodies[].guides[]."))
        .filter(|f| f.limits.contains(&"GUIDE"))
        .map(|f| f.path)
        .collect();
    let missing: Vec<&&str> = bounded.iter().filter(|p| !reached.contains(**p)).collect();
    assert!(missing.is_empty(), "guide fields not reached: {missing:?}");
    let unbounded: Vec<&String> = reached
        .iter()
        .filter(|p| !bounded.contains(&p.as_str()))
        .collect();
    assert!(
        unbounded.is_empty(),
        "guide numbers the table bounds by no GUIDE: {unbounded:?}"
    );
    println!(
        "{} guide fields bounded by GUIDE, {probes} probes past it, each refused by both",
        bounded.len()
    );
}
