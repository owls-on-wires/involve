//! `tests/budgets.toml` in the fast tier (rung AL.13): the budgets
//! themselves need valgrind and the release profile and run with the full
//! tier (`budgets.rs`, `--features budgets`), but the file they read is
//! parsed here on every CI run, by the budgets' own parser
//! (`budgets_file/mod.rs`, the one both tests include), and a malformed
//! copy of it is refused by its line.  So a budgets file the full tier
//! could not read fails the fast run, not a run hours later.
//!
//! README.md's budgets passage is held to the file here too: the kinds it
//! names (each as `` `[kind.*]` ``) are the file's section kinds, no more
//! and no fewer, so a kind added to or dropped from the file is a README
//! change in the same commit.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::collections::BTreeSet;

#[path = "budgets_file/mod.rs"]
mod budgets_file;

use budgets_file::{SCHEMA, Value, budgets, num, of_kind, parse, st};

/// The committed file's text and its path as the refusals name it.
fn text() -> (String, &'static str) {
    let path = involve_testkit::repo_root().join("tests/budgets.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    (text, "tests/budgets.toml")
}

/// The 1-based line of the first line of `text` that is `line` once
/// trimmed (the malformed copies' lines, found, never counted by hand).
fn line_of(text: &str, line: &str) -> usize {
    text.lines()
        .position(|l| l.trim() == line)
        .unwrap_or_else(|| panic!("budgets.toml has no line {line:?}"))
        + 1
}

/// `text` with its `n`-th line (1-based) replaced by `with`.
fn with_line(text: &str, n: usize, with: &str) -> String {
    text.lines()
        .enumerate()
        .map(|(i, l)| if i + 1 == n { with } else { l })
        .collect::<Vec<_>>()
        .join("\n")
}
/// The file itself parses whole (every section's kind known, its keys
/// given and none unknown), and every memory budget names a command.
#[test]
fn the_budgets_file_parses_whole() {
    let all = budgets();
    for kind in ["heap", "allocations"] {
        for (name, b) in of_kind(&all, kind) {
            assert!(
                all.contains_key(&format!("instructions.{name}")),
                "budgets.toml:{}: [{kind}.{name}] has no [instructions.{name}] to run",
                b.line
            );
        }
    }
    for (name, b) in of_kind(&all, "instructions") {
        assert!(
            b.keys.contains_key("scene") != b.keys.contains_key("mesh"),
            "budgets.toml:{}: [instructions.{name}] names a scene or a mesh, one of them",
            b.line
        );
    }
    // no wall-clock key anywhere (the owner, 2026-12-12; Q1 (a))
    for (name, b) in &all {
        for k in b.keys.keys() {
            assert!(
                !k.ends_with("_s") && !k.contains("wall"),
                "budgets.toml:{}: [{name}] {k}: a wall-clock key",
                b.line
            );
        }
    }
}

/// A key the section's kind does not take is refused by its line, with
/// the key and the section named (rung AL.2).
#[test]
fn an_unknown_key_is_refused_by_its_line() {
    let text = "# a comment\n\n[heap.r4_stroke]\nbaseline = 1\nbaseline_date = \"d\"\n\
                baselin_commit = \"c\"\nfail_over = 0.05\n";
    let e = parse(text, "budgets.toml").unwrap_err();
    assert!(
        e.starts_with("budgets.toml:6: ")
            && e.contains("\"baselin_commit\"")
            && e.contains("[heap.r4_stroke]"),
        "{e}"
    );
    // a key every other kind takes is still unknown to this one
    let text = "[allocations.x]\nbaseline = 1\nscene = \"s\"\n";
    let e = parse(text, "b").unwrap_err();
    assert!(e.starts_with("b:3: ") && e.contains("\"scene\""), "{e}");
}

/// A section kind the test does not read, a required key missing, and a
/// malformed line are each refused by their line.
#[test]
fn an_unknown_kind_or_a_missing_key_is_refused_by_its_line() {
    let e = parse("\n[wall.startup]\nbaseline_s = 0.2\n", "b").unwrap_err();
    assert!(e.starts_with("b:2: ") && e.contains("\"wall\""), "{e}");
    let e = parse(
        "[heap.x]\nbaseline = 1\nbaseline_date = \"d\"\nfail_over = 0.05\n",
        "b",
    )
    .unwrap_err();
    assert!(
        e.starts_with("b:1: ") && e.contains("\"baseline_commit\""),
        "{e}"
    );
    let e = parse("[heap.x]\nbaseline 1\n", "b").unwrap_err();
    assert!(e.starts_with("b:2: "), "{e}");
    let e = parse("baseline = 1\n", "b").unwrap_err();
    assert!(
        e.starts_with("b:1: ") && e.contains("before any section"),
        "{e}"
    );
    let ok = parse(
        "[heap.x]\nbaseline = 1\nbaseline_date = \"d\"\nbaseline_commit = \"c\"\nfail_over = 0.05\n",
        "b",
    )
    .unwrap();
    assert_eq!(ok["heap.x"].keys["baseline"], Value::Num(1.0));
    assert_eq!(ok["heap.x"].line, 1);
}

/// Every key's value has the type its budget reads: a section's
/// `fail_over` and baselines are numbers, its dates and commits strings
/// (the budgets read them with `num` and `st`, which would fail the full
/// tier on a quoted count; here the fast tier does).
#[test]
fn the_budgets_files_values_have_their_types() {
    let all = budgets();
    for (name, b) in &all {
        for (k, v) in &b.keys {
            let string = k.ends_with("_date")
                || k.ends_with("_commit")
                || ["scene", "mesh", "flags", "run", "cpu"].contains(&k.as_str());
            if string {
                let _ = st(b, k);
            } else {
                assert!(
                    num(b, k) >= 0.0,
                    "budgets.toml:{}: [{name}] {k} < 0",
                    b.line
                );
            }
            assert!(
                matches!(v, Value::Str(_)) == string,
                "budgets.toml:{}: [{name}] {k}: {v:?}",
                b.line
            );
        }
    }
}

/// A malformed copy of the committed file is refused by the line that
/// breaks it, the file's path and that line first in the refusal: a line
/// that is not `key = value`, a misspelt key, a section kind the tests do
/// not read, and a section that lost a required key (named at its
/// header's line).  The lines are found in the file, so the copy breaks
/// the file as it is.
#[test]
fn a_malformed_budgets_file_is_refused_by_its_line() {
    let (text, path) = text();
    parse(&text, path).unwrap_or_else(|e| panic!("the committed file: {e}"));
    let header = line_of(&text, "[heap.r4_stroke]");
    // the section's own `baseline` line, the first after its header
    let base = header
        + text
            .lines()
            .skip(header)
            .position(|l| l.trim_start().starts_with("baseline ="))
            .unwrap()
        + 1;
    let raw = text.lines().nth(base - 1).unwrap();
    let cases = [
        (base, raw.replace(" = ", " "), "not `key = value`"),
        (base, raw.replace("baseline", "baselin"), "\"baselin\""),
        (header, "[wall.startup]".to_string(), "\"wall\""),
        (header, "[heap.r4_stroke".to_string(), "not `key = value`"),
        (
            base,
            raw.replace('=', "= \""),
            "not a number or a plain string",
        ),
    ];
    for (n, line, says) in cases {
        let copy = with_line(&text, n, &line);
        let e = parse(&copy, path).expect_err(&line);
        println!("{e}");
        assert!(
            e.starts_with(&format!("{path}:{n}: ")) && e.contains(says),
            "line {n} as {line:?}: {e}"
        );
    }
    // the baseline's line removed: [heap.r4_stroke] refused at its header
    let copy = with_line(&text, base, "# removed");
    let e = parse(&copy, path).unwrap_err();
    println!("{e}");
    assert!(
        e.starts_with(&format!("{path}:{header}: ")) && e.contains("lacks its key \"baseline\""),
        "{e}"
    );
}

/// README.md's budgets passage (the paragraph that starts `**Budgets**`)
/// names each kind of budget as `` `[kind.*]` ``, and those kinds are the
/// file's section kinds, which are the parser's (every one of `SCHEMA`'s
/// kinds has a section): the README says what the budgets hold now, and a
/// kind added or dropped fails here until it does again (rung AL.13; the
/// passage said "0.2 s" for a startup that had been a count since AL.2).
#[test]
fn the_readme_names_the_budgets_files_kinds() {
    let all = budgets();
    let file: BTreeSet<&str> = all
        .keys()
        .map(|name| name.split_once('.').map_or(name.as_str(), |(k, _)| k))
        .collect();
    let schema: BTreeSet<&str> = SCHEMA.iter().map(|s| s.0).collect();
    assert_eq!(file, schema, "the file's kinds and the parser's");
    for kind in &file {
        assert!(!of_kind(&all, kind).is_empty(), "{kind}");
    }
    let readme =
        std::fs::read_to_string(involve_testkit::repo_root().join("CONTRIBUTING.md")).unwrap();
    let start = readme
        .find("\n**Budgets** (")
        .expect("CONTRIBUTING.md: no paragraph starting **Budgets**");
    let passage = &readme[start + 1..];
    let passage = &passage[..passage.find("\n\n").unwrap_or(passage.len())];
    let named: BTreeSet<&str> = passage
        .split('`')
        .skip(1)
        .step_by(2)
        .filter_map(|code| code.strip_prefix('[')?.strip_suffix(".*]"))
        .collect();
    println!("CONTRIBUTING.md names {named:?}; tests/budgets.toml has {file:?}");
    assert_eq!(
        named, file,
        "CONTRIBUTING.md's **Budgets** passage names the kinds (as `[kind.*]`) other than tests/budgets.toml's"
    );
}
