//! `docs/model.md`, the model's behaviours (rung D.3 of 1.2.1), held
//! to the code in the fast tier.  The page is written by hand; what can go
//! stale on it is held here:
//!
//! - its numbers: the table under "## Numbers" names each by its key in
//!   `involve limits --json` (`solver.halvings`, `scene_bounds.CHAIN.high`,
//!   `exit_statuses.2`) and each value and unit must be the binary's; every
//!   key of the document the prose names is a row of the table and is
//!   written with its value beside it (`solver.halvings` (8)), the same
//!   value; and every number in the prose that equals a value of the
//!   document is a value of the table (a number typed in without its key
//!   fails here, as the page's rule asks), and is written beside its key,
//!   as an exit status, or in a phrase `UNKEYED` names (a quoted constant
//!   held to its key);
//! - its proofs: each section ends with a "Proved by:" paragraph, and
//!   every name in one is a test function of the workspace (`fn name(`
//!   under `crates/`) or a path of the repository (a fixture, an example),
//!   so a renamed test or a moved fixture fails here; a test that needs
//!   the reference set is marked "(full tier)", and each section has a
//!   proof in the fast tier;
//! - its statements that no other test holds, each on a small scene run
//!   by the binary.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp,
    reason = "a test crate: a failed test is a panic, and a value read back from the binary must equal the page's to the bit"
)]

use std::path::{Path, PathBuf};
use std::process::Command;

use involve_scene::json::{Json, loads};

const BIN: &str = env!("CARGO_BIN_EXE_involve");

/// The page's heading for its table of numbers.
const NUMBERS: &str = "## Numbers";

fn root() -> PathBuf {
    involve_testkit::repo_root()
}

fn page() -> String {
    std::fs::read_to_string(root().join("docs/model.md")).unwrap()
}

/// The ladder cases on `RED` (`crates/involve/tests/ladders.rs`, one row a
/// line, the case its first string), read as `fixtures.rs`'s
/// `red_ladder_cases` reads them (rung AF.1, 1.21.1).  A case on `RED`
/// holds the defect its fix will mend, so a section's Proved by names it
/// only once it leaves the list: the family walks below take the folders
/// less these, and hold that none of these is named.
fn red_cases() -> Vec<String> {
    let harness = std::fs::read_to_string(root().join("crates/involve/tests/ladders.rs")).unwrap();
    let at = harness
        .find("const RED: &[(&str, &str, &str)] = &[")
        .expect("ladders.rs's RED, of three columns");
    let list = &harness[at..at + harness[at..].find("\n];").unwrap()];
    list.lines()
        .skip(1)
        .filter_map(|l| l.trim().strip_prefix("(\""))
        .map(|l| l[..l.find('"').unwrap()].to_string())
        .collect()
}

/// A family's ladder folders split into the live ones and those on `RED`
/// (rung AF.1): `proved` names every live one (`named` its form there) and
/// none on `RED`, and the live count is the page's own, the number of the
/// family's folders it names (`prefix`, a name's start shared by the
/// family's and no other folder's, or None where the family is not one
/// prefix), so no count is typed.
fn live_family(
    all: Vec<String>,
    proved: &str,
    named: impl Fn(&str) -> String,
    prefix: Option<&str>,
    what: &str,
) -> Vec<String> {
    let red = red_cases();
    let (live, waiting): (Vec<String>, Vec<String>) =
        all.into_iter().partition(|c| !red.contains(c));
    assert!(!live.is_empty(), "{what}: no live case");
    for w in &waiting {
        assert!(
            !proved.contains(&named(w)),
            "{what}: {w} is on RED, and a Proved by names it: it proves the defect, not the rule"
        );
    }
    if let Some(prefix) = prefix {
        assert_eq!(
            proved.matches(prefix).count(),
            live.len(),
            "{what}: the Proved by names {} of the family, {} live and {} on RED: {live:?}, \
             {waiting:?}",
            proved.matches(prefix).count(),
            live.len(),
            waiting.len()
        );
    }
    println!("{what}: {} live, named; on RED: {waiting:?}", live.len());
    live
}

/// `involve limits --json`, read.
fn limits_doc() -> Json {
    let o = Command::new(BIN)
        .args(["limits", "--json"])
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0), "involve limits --json");
    loads(&String::from_utf8(o.stdout).unwrap()).unwrap()
}

/// The value and unit a key of the page's table names in the document:
/// `section.key` a constant's `value` and `unit`, `scene_bounds.NAME.low`
/// or `.high` a bound's end (its `unit`), `exit_statuses.N` the status N
/// itself (when the document has it).  None when the document has no
/// such key.
fn resolve(doc: &Json, key: &str) -> Option<(f64, String)> {
    let parts: Vec<&str> = key.split('.').collect();
    let unit = |e: &Json| {
        e.get("unit")
            .and_then(Json::as_str)
            .unwrap_or("")
            .to_string()
    };
    match parts.as_slice() {
        ["exit_statuses", n] => {
            doc.get("exit_statuses")?.get(n)?;
            Some((n.parse().ok()?, String::new()))
        }
        ["scene_bounds", name, end @ ("low" | "high")] => {
            let b = doc.get("scene_bounds")?.get(name)?;
            Some((b.get(end)?.as_f64()?, unit(b)))
        }
        [sec, k] => {
            let e = doc.get(sec)?.get(k)?;
            Some((e.get("value")?.as_f64()?, unit(e)))
        }
        _ => None,
    }
}

/// Every number the document holds: each constant's value, each bound's
/// ends, each exit status.
fn document_values(doc: &Json) -> Vec<f64> {
    fn walk(v: &Json, out: &mut Vec<f64>) {
        match v {
            Json::Object(kv) => {
                for (k, x) in kv {
                    if !["what", "why", "expected", "unit", "source", "fields"]
                        .contains(&k.as_str())
                    {
                        walk(x, out);
                    }
                }
            }
            Json::Array(xs) => xs.iter().for_each(|x| walk(x, out)),
            Json::Int(_) | Json::Float(_) => out.extend(v.as_f64()),
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(doc, &mut out);
    if let Some(Json::Object(kv)) = doc.get("exit_statuses") {
        out.extend(kv.iter().filter_map(|(k, _)| k.parse::<f64>().ok()));
    }
    out
}

/// One row of the page's table: the key, the value as written, the unit.
struct Row {
    key: String,
    written: String,
    unit: String,
}

/// The rows of the table under [`NUMBERS`].
fn rows(page: &str) -> Vec<Row> {
    let table = &page[page.find(NUMBERS).expect("the page's table of numbers")..];
    table
        .lines()
        .filter_map(|l| {
            let rest = l.strip_prefix("| `")?;
            let (key, rest) = rest.split_once('`')?;
            let cells: Vec<&str> = rest.split('|').map(str::trim).collect();
            // ["", value, unit, what, ""]
            Some(Row {
                key: key.to_string(),
                written: cells[1].to_string(),
                unit: cells[2].to_string(),
            })
        })
        .collect()
}

/// The page above its table.
fn prose(page: &str) -> &str {
    &page[..page.find(NUMBERS).unwrap()]
}

/// `text` with every code span (`` `...` ``) blanked: what is in one is a
/// name or a field's literal value (`noback` `-1`), not a number the page
/// states.
fn outside_code(text: &str) -> String {
    text.split('`')
        .enumerate()
        .map(|(i, part)| {
            if i % 2 == 1 {
                " ".repeat(part.len() + 2)
            } else {
                part.to_string()
            }
        })
        .collect()
}

/// The numbers written in `text`, as written and as read: a run of digits
/// (with a fraction and an exponent, and a minus sign written against it)
/// that is not part of a word, a name or a unit (`T1`, `t_1_stop`,
/// `exit_statuses.65`, `1.2.0` and the 2 of `m/s^2` are not numbers here).
fn numbers_in(text: &str) -> Vec<(String, f64)> {
    numbers_at(text)
        .into_iter()
        .map(|(_, s, x)| (s, x))
        .collect()
}

/// [`numbers_in`] with each number's byte offset in `text`.
fn numbers_at(text: &str) -> Vec<(usize, String, f64)> {
    let b = text.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        // a unit's power (`kg/m^3`) is not a number the page states, nor (rung AN.5: version
        // 19 made 19 a value of the limits) a GitHub issue's number (`#19`)
        if !b[i].is_ascii_digit() || (i > 0 && (word(b[i - 1]) || b"._^#".contains(&b[i - 1]))) {
            i += 1;
            continue;
        }
        let start = if i > 0 && b[i - 1] == b'-' && (i < 2 || !word(b[i - 2])) {
            i - 1
        } else {
            i
        };
        let mut j = i;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        if j + 1 < b.len() && b[j] == b'.' && b[j + 1].is_ascii_digit() {
            j += 1;
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
        }
        if j < b.len() && (b[j] == b'e' || b[j] == b'E') {
            let mut k = j + 1;
            if k < b.len() && (b[k] == b'-' || b[k] == b'+') {
                k += 1;
            }
            if k < b.len() && b[k].is_ascii_digit() {
                while k < b.len() && b[k].is_ascii_digit() {
                    k += 1;
                }
                j = k;
            }
        }
        // a number running into a word or another dot-separated part is a name, as is one
        // joined to a word by a hyphen (a docs example's folder, `19-arm`; rung AN.5)
        let ends_a_name = j < b.len()
            && (word(b[j])
                || (b[j] == b'.' && j + 1 < b.len() && b[j + 1].is_ascii_digit())
                || (b[j] == b'-' && j + 1 < b.len() && b[j + 1].is_ascii_alphabetic()));
        if !ends_a_name {
            let s = &text[start..j];
            out.push((start, s.to_string(), s.parse().unwrap()));
        }
        i = j;
    }
    out
}

#[test]
fn the_number_scanner_reads_numbers_and_skips_names() {
    let got: Vec<String> = numbers_in(
        "`solver.halvings` (8), -0.999 and 1e-13 m, n - 1, T1, t_1_stop, cable:0, \
         `exit_statuses.65`, 1.2.0, 4194304 samples, 9.81 m/s^2",
    )
    .into_iter()
    .map(|(s, _)| s)
    .collect();
    assert_eq!(
        got,
        ["8", "-0.999", "1e-13", "1", "0", "4194304", "9.81"],
        "{got:?}"
    );
}

/// Every value and unit in the page's table is the binary's: a page that
/// quotes a constant cannot go stale on it.
#[test]
fn the_model_pages_numbers_are_the_binarys() {
    let doc = limits_doc();
    let page = page();
    let rows = rows(&page);
    assert!(rows.len() >= 20, "{} rows", rows.len());
    for r in &rows {
        let Some((value, unit)) = resolve(&doc, &r.key) else {
            panic!(
                "docs/model.md's table names {}, which involve limits --json does not have",
                r.key
            )
        };
        let written: f64 = r
            .written
            .parse()
            .unwrap_or_else(|e| panic!("{}: {:?} is not a number ({e})", r.key, r.written));
        assert_eq!(
            written, value,
            "docs/model.md: {} is {value}, not {}",
            r.key, r.written
        );
        assert_eq!(r.unit, unit, "docs/model.md: {}'s unit", r.key);
    }
    let mut keys: Vec<&str> = rows.iter().map(|r| r.key.as_str()).collect();
    keys.sort_unstable();
    let n = keys.len();
    keys.dedup();
    assert_eq!(keys.len(), n, "docs/model.md's table names a key twice");
    println!("docs/model.md: {n} numbers, each the binary's");
}

/// The prose names each key of `involve limits --json` it quotes with its
/// value beside it, the table's value; every row is quoted; and no number
/// equal to a value of the document is written without its key.
#[test]
fn the_model_pages_prose_quotes_only_the_tables_numbers() {
    let doc = limits_doc();
    let page = page();
    let rows = rows(&page);
    let text = prose(&page);
    let value_of = |key: &str| {
        rows.iter()
            .find(|r| r.key == key)
            .map(|r| r.written.clone())
    };
    // every `a.b` or `a.b.c` the document has: a row, with its value beside it
    let mut quoted = Vec::new();
    for (i, _) in text.match_indices('`') {
        let rest = &text[i + 1..];
        let Some(end) = rest.find('`') else { break };
        let name = &rest[..end];
        if !name.contains('.') || name.contains(' ') || resolve(&doc, name).is_none() {
            continue;
        }
        if name.starts_with("exit_statuses.") {
            continue;
        }
        let Some(want) = value_of(name) else {
            panic!("docs/model.md names `{name}` of involve limits --json; it is not in the table")
        };
        let after = &rest[end + 1..];
        // its value in brackets after a space (or a line's end and indent)
        let spaced = after.trim_start();
        let got = (spaced.len() < after.len())
            .then_some(spaced)
            .and_then(|a| a.strip_prefix('('))
            .and_then(|a| a.split_once(')'))
            .map(|(v, _)| v.to_string());
        assert_eq!(
            got.as_deref(),
            Some(want.as_str()),
            "docs/model.md: `{name}` must be written with its value beside it, `{name}` ({want})"
        );
        quoted.push(name.to_string());
    }
    let plain = outside_code(text);
    for r in &rows {
        if let Some(n) = r.key.strip_prefix("exit_statuses.") {
            assert!(
                numbers_in(&plain).iter().any(|(s, _)| s == n),
                "docs/model.md's table lists exit status {n}, which the page never names"
            );
        } else {
            assert!(
                quoted.contains(&r.key),
                "docs/model.md's table lists {}, which the page never quotes",
                r.key
            );
        }
    }
    // a number typed in without its key
    let values = document_values(&doc);
    let table: Vec<f64> = rows.iter().map(|r| r.written.parse().unwrap()).collect();
    for (at, s, x) in numbers_at(&plain) {
        // a phrase of UNKEYED says what its number is when it is not the
        // limit's (rung W.2: LOOP_SCENE_VERSION made 9 a value, and the
        // damped catch's "9 to 29 % low" is a percentage)
        if values.contains(&x) && !unkeyed_at(text, at) {
            assert!(
                table.contains(&x),
                "docs/model.md writes {s}, a value of involve limits --json, which its table of \
                 numbers does not hold: write it with its key"
            );
        }
    }
}

/// Every number of the prose that equals a value of `involve limits
/// --json` is written beside its key, is an exit status written as one,
/// or is in a phrase of [`UNKEYED`]; a phrase naming a key holds its
/// number to the key's value (the fix round's F11: the floor sentence's 4
/// is `solver.floor_ulps`, which a value-only test would not see go
/// stale).
#[test]
fn every_number_equal_to_a_limit_is_keyed_or_named() {
    let doc = limits_doc();
    let page = page();
    let text = prose(&page);
    let plain = outside_code(text);
    let values = document_values(&doc);
    for (phrase, key) in UNKEYED {
        assert!(
            text.contains(phrase),
            "UNKEYED's {phrase:?} is no longer on docs/model.md: drop it"
        );
        if let Some(k) = key {
            let (want, _) = resolve(&doc, k).unwrap();
            let got: Vec<f64> = numbers_in(phrase).into_iter().map(|(_, x)| x).collect();
            assert_eq!(
                got,
                [want],
                "docs/model.md's {phrase:?} quotes {k}, which is {want}"
            );
        }
    }
    let statuses: Vec<f64> = match doc.get("exit_statuses") {
        Some(Json::Object(kv)) => kv.iter().filter_map(|(k, _)| k.parse().ok()).collect(),
        _ => panic!("no exit_statuses"),
    };
    for (at, s, x) in numbers_at(&plain) {
        if !values.contains(&x) {
            continue;
        }
        let before = text[..at].trim_end();
        let end = at + s.len();
        let keyed = before.strip_suffix('(').is_some_and(|b| {
            let b = b.trim_end();
            b.strip_suffix('`').is_some_and(|b| {
                b.rfind('`')
                    .is_some_and(|o| resolve(&doc, &b[o + 1..]).is_some())
            })
        });
        let status = statuses.contains(&x)
            && ((before.ends_with('(') && text[end..].starts_with([')', ',']))
                || before.ends_with("exit")
                || before.ends_with("exits"));
        assert!(
            keyed || status || unkeyed_at(text, at),
            "docs/model.md writes {s} (a value of involve limits --json) without its key at \
             {:?}: write it as `key` ({s}), or add the phrase to UNKEYED saying what it is",
            &text[at.saturating_sub(40)..(end + 20).min(text.len())]
        );
    }
}

/// Whether the byte at `at` of the page's prose lies in a phrase of
/// [`UNKEYED`].
fn unkeyed_at(text: &str, at: usize) -> bool {
    UNKEYED.iter().any(|(phrase, _)| {
        text.match_indices(phrase)
            .any(|(i, _)| i <= at && at < i + phrase.len())
    })
}

/// Phrases of `docs/model.md` holding a number that equals a value of
/// `involve limits --json` but is not that key's: (the phrase, the key it
/// quotes when it does).  A phrase that quotes a key has its number held to
/// the key's value; the others say what their number is.
const UNKEYED: [(&str, Option<&str>); 22] = [
    // a quoted summary line: FLOOR_ULPS
    ("within 4 times one double's", Some("solver.floor_ulps")),
    // counting: a route's segments and nodes, the stretch ratio, strain
    ("n - 1 segments", None),
    ("node k + 1", None),
    ("over 1 + T", None),
    ("L / L0 - 1", None),
    // the halving's base: the step over a power of two
    ("the step over 2 to the", None),
    // time zero in a quoted event and a refusal's words
    ("at t = 0 (", None),
    // the damped catch's formulas (rung S.2): the damping ratio, the energy argument's peak
    ("c / (2 sqrt(k", None),
    ("^2 + 2 m g k s", None),
    // the twisted segment's parallel-axis bound (rung J.8): involve_geom's
    // TWIST_PARALLEL, not a key of the limits, held to it by
    // `the_twisted_segments_section_states_its_rules`
    ("hinge more than 1e-6 rad off", None),
    // a percentage the damped catch came out low by before 1.3.1, not the
    // scene format's version (rung W.2: LOOP_SCENE_VERSION is 9)
    ("lower: 9 to 29 % low", None),
    // a docs example's folder name, not the scene format's version (rung AA.2:
    // PIN_SCENE_VERSION made 13 a value of `scene_read`)
    ("(13-sheath-core's", None),
    // a count of the stick-slip sweep's cords, not the scene format's version (rung AN.5:
    // FORMAT_VERSION made 19 a value of `scene_read` and `scene_written`)
    ("resolution: 19 cords of that sweep", None),
    // the magnet WARN's relative tolerance (rung AJ.6): involve_design's MAGNET_HOLD_RTOL, not a
    // key of the limits (design.mesh_size_least is 1e-4 too), held to it by design.rs's
    // `the_magnet_and_free_body_warns_say_what_they_do_not_count`
    ("`MAGNET_HOLD_RTOL` (1e-4 of F(L)", None),
    // the coplanar contacts' angle (rung AJ.7): involve_design's COPLANAR_ANGLE (its FACING),
    // not a key of the limits (solver.stop_past is 1e-6 too), held to it by contacts.rs's
    // `the_contacts_limits_quote_the_coplanar_constants`
    ("`COPLANAR_ANGLE` (1e-6 rad", None),
    // the triage's handover workaround (rung AJ.7, GitHub #29): the plate's tilt, not a key of
    // the limits (design.mesh_size_least is 1e-4 too), held to the fixture
    // `tests/design/contact/handover_tilted` by contacts.rs's
    // `each_clean_twin_is_its_warned_scene_with_the_triages_one_change`
    ("plate turned 1e-4 rad to cross", None),
    // the start checks' quoted hint (rung AK.5): 8-mesh's guide a millimetre off its post, the
    // line `involve check` prints, held to it by guides.rs's
    // `a_guide_off_its_mesh_names_the_cylinder_fitted_there`
    ("guide `bar` is 1.0e-3 m off", None),
    ("radius 0.015 about (0, 1, 0)", None),
    // a self-locking mesh's slug masses (rung AM.11, GitHub #10): the variants of
    // coupling_lossy_drag_reversal a test runs, not a key of the limits (a step's 0.05 is one too),
    // held to the runs by ladders.rs's
    // `a_self_locking_mesh_stops_where_its_bound_ends_the_stuck_answer`
    ("a slug of 0.05 kg", None),
    ("the slug at 0.05 to", None),
    // the handover's gap that stops (rung AM.12, GitHub #29): ten times solver.stop_past in
    // micrometres, a variant of contact_handover_hinged a test runs, not a key of the limits
    // (a count's 10 is one), held to the run by ladders.rs's
    // `a_hinged_handover_runs_where_its_faces_meet_and_stops_across_a_gap`
    ("a gap of 10 micrometres", None),
    // the handover's measured line (rung AM.12's attempt 2): the widest gap of
    // contact_handover_hinged's that runs and the narrowest that stops, in micrometres, held to
    // the runs by the same test
    ("ran with gaps up to 6 micrometres and stopped from 7", None),
];

/// The source files of the workspace's crates, read once.
fn sources() -> Vec<String> {
    fn walk(d: &Path, out: &mut Vec<String>) {
        for e in std::fs::read_dir(d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(std::fs::read_to_string(&p).unwrap());
            }
        }
    }
    let mut out = Vec::new();
    walk(&root().join("crates"), &mut out);
    out
}

/// A test's body (after its opening brace) skips when the reference set
/// is absent: its first statement is a `let Some(...) = ... else { return }`
/// (the reference comparisons); a file whose module docs say it is
/// skipped in the fast tier is the full tier's whole (`level_t.rs`'s `t_1_*`, whose helpers
/// skip).
fn full_tier(body: &str) -> bool {
    let b = body.trim_start();
    b.starts_with("let Some(")
        && b.find("return").is_some_and(|r| {
            let head = &b[..r];
            head.contains(" else") && !head.contains(';')
        })
}

/// Each section ends with what proves it, every name there is a test of
/// the workspace or a path of the repository, a test that needs the
/// reference set is marked "(full tier)" and no other is, and each section
/// has a proof in the fast tier (the fix round's F16).
#[test]
fn every_section_names_the_tests_that_prove_it() {
    let page = page();
    let text = prose(&page);
    let srcs = sources();
    let mut sections = 0;
    let mut names = 0;
    for sec in text.split("\n## ").skip(1) {
        let title = sec.lines().next().unwrap();
        let Some(at) = sec.find("\nProved by:") else {
            panic!("docs/model.md's section {title:?} names nothing that proves it")
        };
        let para = sec[at..].split("\n\n").next().unwrap();
        let flat = para.split_whitespace().collect::<Vec<_>>().join(" ");
        let (mut here, mut fast) = (0, 0);
        for (k, name) in flat.split('`').enumerate().skip(1).step_by(2) {
            let after = flat.split('`').nth(k + 1).unwrap_or("");
            let marked = after.starts_with(" (full tier");
            if name.contains('/') {
                assert!(
                    root().join(name).exists(),
                    "docs/model.md ({title}): {name} is not in the repository"
                );
                assert!(
                    !marked,
                    "docs/model.md ({title}): {name} is a file, not a test"
                );
                fast += 1;
            } else {
                let f = format!("fn {name}(");
                let src = srcs
                    .iter()
                    .find(|s| s.contains(&f))
                    .unwrap_or_else(|| panic!("docs/model.md ({title}): no test is named {name}"));
                let body = &src[src.find(&f).unwrap()..];
                let full = src
                    .lines()
                    .any(|l| l.starts_with("//!") && l.contains("Skipped in the fast tier"))
                    || full_tier(&body[body.find('{').unwrap() + 1..]);
                assert_eq!(
                    marked,
                    full,
                    "docs/model.md ({title}): {name} {} the reference set, so it is {} \
                     \"(full tier)\"",
                    if full {
                        "skips without"
                    } else {
                        "does not need"
                    },
                    if full { "marked" } else { "not marked" }
                );
                fast += usize::from(!full);
            }
            here += 1;
        }
        assert!(here > 0, "docs/model.md ({title}): Proved by names nothing");
        assert!(
            fast > 0,
            "docs/model.md ({title}): nothing that proves it runs in the fast tier"
        );
        sections += 1;
        names += here;
    }
    assert!(sections >= 14, "{sections} sections");
    println!("docs/model.md: {sections} sections, {names} proofs named, each found");
}

/// A run of `scene` (its JSON) in a scratch folder named `name`: tendon.npz's
/// arrays by name (as f64, row-major) with their shapes, its meta, and
/// events.csv.
struct Ran {
    arrays: Vec<(String, Vec<usize>, Vec<f64>)>,
    meta: Json,
    events: String,
}

impl Ran {
    /// Array `name`'s last row.
    fn last(&self, name: &str) -> Vec<f64> {
        self.row(name, usize::MAX)
    }

    /// Array `name`'s row `f` (the last for `usize::MAX`).
    fn row(&self, name: &str, f: usize) -> Vec<f64> {
        let (_, shape, data) = self.arrays.iter().find(|(n, _, _)| n == name).unwrap();
        // a row a frame, its trailing axes flattened (rung Y.6: F x contacts x 3)
        let w: usize = shape[1..].iter().product();
        let f = f.min(shape[0] - 1);
        data[f * w..(f + 1) * w].to_vec()
    }

    /// The meta list `key`'s entries.
    fn names(&self, key: &str) -> Vec<String> {
        match self.meta.get(key) {
            Some(Json::Array(xs)) => xs.iter().map(|x| x.as_str().unwrap().to_string()).collect(),
            _ => panic!("tendon.npz's meta has no {key}"),
        }
    }
}

/// The text the binary is given for `scene` (rung AN.6): a scene of
/// versions 1 to 18, which the input commands refuse, as the library's
/// legacy reader reads it written as version 19 by `Scene::to_json` (which
/// drops nothing but the particle solver's fields, a stay kept, so the run's
/// cords are the old run's, index for index); a version 19 scene, or text
/// the reader refuses (the refusal a test may be after), as it is.
fn written(scene: &str) -> String {
    let Ok(doc) = loads(scene) else {
        return scene.to_string();
    };
    if involve_scene::migrate::is_current(&doc) || !involve_scene::legacy::reads_version(&doc) {
        return scene.to_string();
    }
    involve_scene::Scene::parse(scene, None).map_or_else(|_| scene.to_string(), |sc| sc.to_json())
}

/// The repository's scene at `rel` written on one line (`json.dumps`'
/// defaults), where an edit reads as the fields do (rung AN.6: the file is
/// version 19 in the writer's form, an item a line).
fn one_line(rel: &str) -> String {
    let p = root().join(rel);
    let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    involve_scene::json::dumps(
        &loads(&text).unwrap(),
        &involve_scene::json::DumpOptions::compact(),
    )
}

/// The scene `sc`'s body named `name` (rung AN.6: a stay `involve migrate`
/// dropped moved the bodies after it in the list).
fn body<'a>(sc: &'a Json, name: &str) -> &'a Json {
    let Some(Json::Array(bs)) = sc.get("bodies") else {
        panic!("no bodies")
    };
    bs.iter()
        .find(|b| b.get("name").and_then(Json::as_str) == Some(name))
        .unwrap_or_else(|| panic!("no body {name}"))
}

/// `text` with its one `from` replaced by `to` (rung AN.6: an edit that
/// matched nothing would test nothing).
fn swapped(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "{from}");
    text.replace(from, to)
}

/// `involve run -q` on `scene` (its JSON) in a scratch folder named
/// `name`: the exit status, stderr, and the output folder.
fn launch(name: &str, scene: &str) -> (Option<i32>, String, PathBuf) {
    launch_with(name, scene, &[])
}

/// [`launch`] with `involve run`'s further arguments `args` (rung AJ.13:
/// `--no-check` for a guide drawn on no mesh).
fn launch_with(name: &str, scene: &str, args: &[&str]) -> (Option<i32>, String, PathBuf) {
    let d = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name);
    std::fs::create_dir_all(&d).unwrap();
    let sc = d.join("scene.json");
    std::fs::write(&sc, written(scene)).unwrap();
    let out = d.join("out");
    let o = Command::new(BIN)
        .arg("run")
        .arg(&sc)
        .arg("--out")
        .arg(&out)
        .arg("-q")
        .args(args)
        .output()
        .unwrap();
    (
        o.status.code(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
        out,
    )
}

fn run_scene(name: &str, scene: &str) -> Ran {
    run_scene_with(name, scene, &[])
}

/// [`run_scene`] with `involve run`'s further arguments `args`.
fn run_scene_with(name: &str, scene: &str, args: &[&str]) -> Ran {
    let (code, err, out) = launch_with(name, scene, args);
    assert_eq!(code, Some(0), "{name}: {err}");
    let mut z = involve_viewer::npz::Npz::open(&out.join("tendon.npz")).unwrap();
    let meta = loads(&z.array("meta").unwrap().to_str().unwrap()).unwrap();
    let arrays = z
        .files()
        .into_iter()
        .filter(|n| n != "meta")
        .map(|n| {
            let a = z.array(&n).unwrap();
            let data = a.to_f64().unwrap();
            (n, a.shape, data)
        })
        .collect();
    Ran {
        arrays,
        meta,
        events: std::fs::read_to_string(out.join("events.csv")).unwrap(),
    }
}

/// Two masses on a cord over one node on a fixed post (`node` the node's
/// JSON), the cord against the post at `mu`: M1 (0.2 kg, the route's first
/// node) to the left, M2 (0.1 kg) to the right, both on vertical slides.
fn over_a_post(node: &str, mu: f64) -> String {
    format!(
        r#"{{"involve_scene": 3, "friction": [["cord", "post", {mu}]],
 "bodies": [{{"name": "Post", "kind": "fixed", "material": "post"}},
  {{"name": "M1", "kind": "slide", "position": [-0.01, 0, -0.2], "mass": 0.2, "axis": [0, 0, -1]}},
  {{"name": "M2", "kind": "slide", "position": [0.01, 0, -0.2], "mass": 0.1, "axis": [0, 0, -1]}}],
 "scenario": {{"duration": 0.05, "output_rate": 100}}, "solver": {{"mode": "tendon"}},
 "tendons": {{"cables": [{{"name": "rope", "EA": 2000.0, "diameter": 0.0005, "material": "cord",
  "damping": 0.005, "nodes": [{{"type": "end", "body": "M1", "point": [0, 0, 0]}}, {node},
  {{"type": "end", "body": "M2", "point": [0, 0, 0]}}]}}]}}}}"#
    )
}

/// A drum (radius 10 mm, pitch 2 mm, its axis +y) turned at `rate` rad/s
/// paying a cord down to a hanging 0.1 kg, `wound` rad on it at the start.
fn drum(rate: f64, wound: f64) -> String {
    format!(
        r#"{{"involve_scene": 3,
 "bodies": [{{"name": "Drum", "kind": "driven", "axis": [0, 1, 0], "mass": 0.05}},
  {{"name": "M", "kind": "slide", "position": [0.01, 0, -0.2], "mass": 0.1, "axis": [0, 0, -1]}}],
 "drives": [{{"body": "Drum", "type": "velocity", "velocity": {rate}}}],
 "scenario": {{"duration": 0.1, "output_rate": 10}}, "solver": {{"mode": "tendon"}},
 "tendons": {{"cables": [{{"name": "c", "EA": 2000.0, "diameter": 0.0005, "damping": 0.005,
  "nodes": [{{"type": "drum", "body": "Drum", "point": [0, 0, 0], "axis": [0, 1, 0],
              "radius": 0.01, "pitch": 0.002, "wound": {wound}}},
            {{"type": "end", "body": "M", "point": [0, 0, 0]}}]}}]}}}}"#
    )
}

/// A 0.2 kg block on a level slide along x pushed by 1 N, with the joint
/// entries `joints` and the friction table `friction`; a slack cord, since
/// a tendon scene had one before 2.0.0 (rung AN.4).
fn block(joints: &str, friction: &str) -> String {
    format!(
        r#"{{"involve_scene": 3, "friction": {friction},
 "bodies": [{{"name": "Top", "kind": "fixed"}}, {{"name": "Rail", "kind": "fixed", "material": "steel"}},
  {{"name": "Block", "kind": "slide", "material": "steel", "mass": 0.2, "axis": [1, 0, 0]}}],
 "scenario": {{"duration": 0.1, "output_rate": 10,
  "loads": [{{"body": "Block", "force": [[0, 1, 0, 0], [1, 1, 0, 0]]}}]}},
 "solver": {{"mode": "tendon"}},
 "tendons": {{"cables": [{{"name": "loose", "EA": 2000.0, "diameter": 0.0005, "slack": 0.5,
  "nodes": [{{"type": "end", "body": "Top", "point": [0, 0, 0.1]}},
            {{"type": "end", "body": "Block", "point": [0, 0, 0]}}]}}],
  "joints": {joints}}}}}"#
    )
}

/// M2 (0.2 kg) on a vertical slide hung from M1 (`m1`, its body's JSON)
/// on a cord over `node` (a node's JSON and a comma, or nothing) on a
/// fixed post; `cord` the cord's fields after its diameter, `loads` the
/// scenario's.
fn caught(m1: &str, node: &str, cord: &str, loads: &str) -> String {
    format!(
        r#"{{"involve_scene": 3,
 "bodies": [{{"name": "Post", "kind": "fixed"}}, {m1},
  {{"name": "M2", "kind": "slide", "position": [0.01, 0, -0.2], "mass": 0.2, "axis": [0, 0, -1]}}],
 "scenario": {{"duration": 0.3, "output_rate": 100, "loads": {loads}}}, "solver": {{"mode": "tendon"}},
 "tendons": {{"cables": [{{"name": "rope", "EA": 2000.0, "diameter": 0.0005, {cord}
  "nodes": [{{"type": "end", "body": "M1", "point": [0, 0, 0]}}, {node}
            {{"type": "end", "body": "M2", "point": [0, 0, 0]}}]}}]}}}}"#
    )
}

/// A fixed drum body and a 0.1 kg weight on a vertical slide at `pos`,
/// hung from a drum node with the `axis` and `ref` given (JSON, `ref`
/// left out when empty), 3 rad wound: the run's first `wound`, or the exit
/// status and stderr of a refusal.
fn drum_ref(name: &str, axis: &str, reference: &str, pos: &str) -> Result<f64, String> {
    let r = if reference.is_empty() {
        String::new()
    } else {
        format!(r#", "ref": {reference}"#)
    };
    let scene = format!(
        r#"{{"involve_scene": 3,
 "bodies": [{{"name": "Drum", "kind": "fixed"}},
  {{"name": "W", "kind": "slide", "position": {pos}, "axis": [0, 0, -1], "mass": 0.1}}],
 "scenario": {{"duration": 0.01, "output_rate": 100}}, "solver": {{"mode": "tendon"}},
 "tendons": {{"cables": [{{"name": "c", "EA": 2000.0, "diameter": 0.001,
  "nodes": [{{"type": "drum", "body": "Drum", "point": [0, 0, 0], "axis": {axis},
              "radius": 0.01, "wound": 3.0{r}}},
            {{"type": "end", "body": "W", "point": [0, 0, 0]}}]}}]}}}}"#
    );
    let (code, err, _) = launch(name, &scene);
    if code != Some(0) {
        return Err(format!("{code:?} {err}"));
    }
    Ok(run_scene(name, &scene).row("wound", 0)[0])
}

/// docs/model.md's "wrap" and "drum" (the fix round's F12 and F15): a wrap
/// whose axis is reversed takes the cord round the far side, crossing,
/// with a larger `theta` and nothing to say so; a node's `ref` left out is
/// its body frame's x made perpendicular to the axis, or its y for an axis
/// along x; a `ref` along the axis is refused.
#[test]
fn a_wraps_side_and_a_nodes_ref_are_as_the_page_says() {
    let wrap = |y: i64| {
        format!(
            r#"{{"type": "wrap", "body": "Post", "point": [0, 0, 0], "axis": [0, {y}, 0], "radius": 0.01}}"#
        )
    };
    let right = run_scene("model_side_right", &over_a_post(&wrap(1), 0.3));
    let wrong = run_scene("model_side_wrong", &over_a_post(&wrap(-1), 0.3));
    let (tr, tw) = (right.row("theta", 0)[1], wrong.row("theta", 0)[1]);
    assert!((tr - std::f64::consts::PI).abs() < 1e-9, "{tr}");
    // the page's 3.3414 rad: the far side and the crossing
    assert!((tw - 3.3414).abs() < 5e-5, "{tw}");
    assert_eq!(wrong.events.lines().count(), 1, "{}", wrong.events);
    // a drum about x: its ref left out is y; about y, x
    let below_x = "[0, -0.01, -0.2]";
    let x = drum_ref("model_ref_x", "[1, 0, 0]", "", below_x).unwrap();
    assert_eq!(
        x,
        drum_ref("model_ref_x_y", "[1, 0, 0]", "[0, 1, 0]", below_x).unwrap()
    );
    assert_ne!(
        x,
        drum_ref("model_ref_x_z", "[1, 0, 0]", "[0, 0, 1]", below_x).unwrap()
    );
    let below_y = "[0.01, 0, -0.2]";
    let y = drum_ref("model_ref_y", "[0, 1, 0]", "", below_y).unwrap();
    assert_eq!(
        y,
        drum_ref("model_ref_y_x", "[0, 1, 0]", "[1, 0, 0]", below_y).unwrap()
    );
    assert_ne!(
        y,
        drum_ref("model_ref_y_z", "[0, 1, 0]", "[0, 0, 1]", below_y).unwrap()
    );
    let along = drum_ref("model_ref_along", "[1, 0, 0]", "[1, 0, 0]", below_x).unwrap_err();
    assert!(
        along.starts_with("Some(65)")
            && along
                .contains("cords[0](c).nodes[0](Drum).ref: expected a ref across the node's axis")
            && along.contains("; adjust: set `ref` to a direction not along `axis`"),
        "{along}"
    );
}

/// docs/model.md's "wrap" (the fix round's F9): a wrap comes off when its
/// angle, its arc and its whole turns together, goes below zero: a cord
/// straightened past a post raises `route_unwrap` with no `turns`, and
/// none with one.
#[test]
fn a_wrap_comes_off_with_its_turns_unwound() {
    let scene = |turns: i64| {
        format!(
            r#"{{"involve_scene": 3,
 "bodies": [{{"name": "Post", "kind": "fixed"}},
  {{"name": "B", "kind": "slide", "position": [0.2, 0, 0], "axis": [0, 0, 1], "mass": 0.1}}],
 "drives": [{{"body": "B", "type": "velocity", "velocity": 0.1}}],
 "scenario": {{"duration": 0.5, "output_rate": 100, "gravity": [0, 0, 0]}},
 "solver": {{"mode": "tendon"}},
 "tendons": {{"cables": [{{"name": "c", "EA": 2000, "diameter": 0.001, "slack": 0.05,
  "nodes": [{{"type": "end", "body": "Post", "point": [-0.2, 0, 0]}},
            {{"type": "wrap", "body": "Post", "point": [0, 0, 0], "axis": [0, 1, 0],
              "radius": 0.01, "turns": {turns}}},
            {{"type": "end", "body": "B", "point": [0, 0, 0]}}]}}]}}}}"#
        )
    };
    let bare = run_scene("model_unwrap_bare", &scene(0));
    assert!(bare.last("theta")[1] < 0.0);
    assert!(
        bare.events.contains("route_unwrap,c/Post,node=1"),
        "{}",
        bare.events
    );
    let turned = run_scene("model_unwrap_turned", &scene(1));
    let tau = std::f64::consts::TAU;
    assert!(turned.last("theta")[1] < tau && turned.last("theta")[1] > 0.0);
    assert_eq!(turned.events.lines().count(), 1, "{}", turned.events);
}

/// docs/model.md's "Parents and chains" and "Friction at a joint" (the fix
/// round's F7 and F8): a drag on a chained joint is taken, its row `body|`
/// whether or not the entry names the joint's parent; a body on the world
/// sliding on a chained body is refused even with a drag alone.
#[test]
fn a_chained_joints_drag_is_taken_and_a_slide_on_it_refused() {
    let scene = |joints: &str| {
        format!(
            r#"{{"involve_scene": 3,
 "bodies": [{{"name": "Hook", "kind": "fixed"}},
  {{"name": "Arm", "kind": "driven", "axis": [0, 1, 0], "mass": 1, "com": [0.1, 0, 0]}},
  {{"name": "Car", "kind": "slide", "parent": "Arm", "axis": [1, 0, 0], "mass": 0.2}},
  {{"name": "S", "kind": "slide", "axis": [1, 0, 0], "mass": 0.2, "position": [0, 0.1, 0]}}],
 "drives": [{{"body": "Arm", "type": "velocity", "velocity": 0.0}}],
 "scenario": {{"duration": 0.05, "output_rate": 100}}, "solver": {{"mode": "tendon"}},
 "tendons": {{"cables": [{{"name": "c", "EA": 2000, "diameter": 0.001, "slack": 0.1,
  "nodes": [{{"type": "end", "body": "Hook", "point": [0, 0, 0.2]}},
            {{"type": "end", "body": "S", "point": [0, 0, 0]}}]}}],
  "joints": {joints}}}}}"#
        )
    };
    for j in [
        r#"[{"body": "Car", "drag": 0.1}]"#,
        r#"[{"body": "Car", "parent": "Arm", "drag": 0.1}]"#,
    ] {
        let r = run_scene("model_chain_drag", &scene(j));
        assert_eq!(r.names("friction"), ["Car|"], "{j}");
    }
    let (code, err, _) = launch(
        "model_chain_slide",
        &scene(r#"[{"body": "S", "parent": "Car", "drag": 0.1}]"#),
    );
    assert_eq!(code, Some(65), "{err}");
    assert!(
        err.contains("friction against a chained body is not in this engine"),
        "{err}"
    );
}

/// docs/model.md's "Friction at a joint" (rung S.3, 1.3.0's item 5):
/// a slide on the world whose entry names a hinge on the world as the body
/// it slides on is refused by `involve check` and `involve run` alike (65),
/// by name: before S.3 the joint took the hinge's material and nothing
/// else, its friction reading the slide's own rate and no reaction reaching
/// the hinge.  The same entry naming a slide on the world runs, its row
/// `S|Rail`, and so does one naming a fixed body.
#[test]
fn a_slide_naming_a_hinge_on_the_world_as_its_parent_is_refused() {
    let scene = |parent: &str| {
        format!(
            r#"{{"involve_scene": 3,
 "bodies": [{{"name": "Hook", "kind": "fixed"}},
  {{"name": "Plate", "kind": "hinge", "axis": [0, 1, 0], "mass": 1, "com": [0.1, 0, 0]}},
  {{"name": "Rail", "kind": "slide", "axis": [0, 0, 1], "mass": 1, "position": [0, 0.2, 0]}},
  {{"name": "S", "kind": "slide", "axis": [1, 0, 0], "mass": 0.2, "position": [0, 0.1, 0]}}],
 "scenario": {{"duration": 0.05, "output_rate": 100}}, "solver": {{"mode": "tendon"}},
 "tendons": {{"cables": [{{"name": "c", "EA": 2000, "diameter": 0.001, "slack": 0.1,
  "nodes": [{{"type": "end", "body": "Hook", "point": [0, 0, 0.2]}},
            {{"type": "end", "body": "S", "point": [0, 0, 0]}}]}}],
  "joints": [{{"body": "S", "parent": "{parent}", "mu": 0.3}}]}}}}"#
        )
    };
    // rung AK.10: the field's path as the reader writes it, then the words
    let words = "joints[0](S).parent: expected the body the slide slides on for its \
                 friction (a fixed body, a slide on the world, or its own bodies[].parent); \
                 found slide friction on S: its entry names the parent Plate, a hinge on the \
                 world that does not carry S; adjust: ";
    let (code, err, out) = launch("model_slide_on_hinge", &scene("Plate"));
    assert_eq!(code, Some(65), "{err}");
    assert!(err.contains(words), "{err}");
    assert!(!out.join("tendon.npz").exists(), "refused before the run");
    let sc = out.parent().unwrap().join("scene.json");
    let o = Command::new(BIN).arg("check").arg(&sc).output().unwrap();
    let cerr = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(65), "{cerr}");
    assert!(cerr.contains(words), "{cerr}");
    let r = run_scene("model_slide_on_rail", &scene("Rail"));
    assert_eq!(r.names("friction"), ["S|Rail"]);
    let r = run_scene("model_slide_on_hook", &scene("Hook"));
    assert_eq!(r.names("friction"), ["S|Hook"]);
}

/// docs/model.md's "Drives" and "The events" (rung S.3, 1.3.0's item
/// 6): a motor's current line and its two monitors.  A motor on a hinge
/// whose arm a cord holds to a hook, its duty 0 to 0.1 s and 1 from 0.11
/// s: it winds the cord taut and stalls against it.  `trajectory.npz`'s
/// `motor_current` is the line's at every frame (`i0` only while the duty
/// is not 0, `i_stall` at the stall, where the torque is the stall torque),
/// NaN for the hook; `motor_current` fires once as the current passes its
/// limit and `motor_stall` once, at the first frame a `stall_window` after
/// the spell's first stalled frame.  Without the line and the window, no
/// event and every `motor_current` NaN, as before S.3 for every run.
#[test]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a frame index from a frame's time times the rate, rounded: small and positive"
)]
fn a_motors_current_and_stall_are_its_monitors() {
    let scene = |extra: &str| {
        format!(
            r#"{{"involve_scene": 3,
 "bodies": [{{"name": "Hook", "kind": "fixed"}},
  {{"name": "Arm", "kind": "hinge", "axis": [0, 1, 0], "mass": 0.1, "com": [0.1, 0, 0],
    "inertia": [[1e-5, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]]}}],
 "drives": [{{"body": "Arm", "type": "motor", "stall_torque": 0.5, "noload_speed": 10,
   "duty": [[0, 0], [0.1, 0], [0.11, 1]]{extra}}}],
 "scenario": {{"duration": 0.5, "output_rate": 100, "gravity": [0, 0, 0]}},
 "solver": {{"mode": "tendon"}},
 "tendons": {{"cables": [{{"name": "c", "EA": 2000, "diameter": 0.001, "slack": 0.002,
  "nodes": [{{"type": "end", "body": "Arm", "point": [0.1, 0, 0]}},
            {{"type": "end", "body": "Hook", "point": [0.1, 0, 0.1]}}]}}]}}}}"#
        )
    };
    let (i0, i_stall, limit, stall, window, rate) = (0.1, 2.0, 1.5, 0.5, 0.05, 100.0);
    let judged = format!(
        r#", "current": {{"i0": {i0}, "i_stall": {i_stall}, "limit": {limit}}}, "stall_window": {window}"#
    );
    let (code, err, out) = launch("model_motor_monitors", &scene(&judged));
    assert_eq!(code, Some(0), "{err}");
    let mut z = involve_viewer::npz::Npz::open(&out.join("trajectory.npz")).unwrap();
    let cur = z.array("motor_current").unwrap().to_f64().unwrap();
    let tau = z.array("motor_torque").unwrap().to_f64().unwrap();
    let t = z.array("t").unwrap().to_f64().unwrap();
    let w = z.array("W").unwrap().to_f64().unwrap();
    let nf = t.len();
    for f in 0..nf {
        assert!(cur[2 * f].is_nan(), "the hook has no motor: {}", cur[2 * f]);
        let duty = if t[f] <= 0.1 {
            0.0
        } else {
            (t[f] - 0.1).min(0.01) / 0.01
        };
        let idle = if duty == 0.0 { 0.0 } else { i0 };
        let want = idle + (i_stall - i0) * tau[2 * f + 1].abs() / stall;
        assert!(
            (cur[2 * f + 1] - want).abs() < 1e-12,
            "frame {f}: {} against {want}",
            cur[2 * f + 1]
        );
    }
    assert!(
        (cur[2 * nf - 1] - i_stall).abs() < 1e-3,
        "stalled: {}",
        cur[2 * nf - 1]
    );
    let events = std::fs::read_to_string(out.join("events.csv")).unwrap();
    let rows: Vec<&str> = events.lines().skip(1).collect();
    assert_eq!(rows.len(), 2, "{events}");
    assert!(rows[0].contains(",motor_current,Arm,current="), "{events}");
    assert!(rows[0].contains(&format!(" limit={limit} ")), "{events}");
    let field = |row: &str, key: &str| -> f64 {
        let v = row.split(&format!("{key}=")).nth(1).unwrap();
        v.split(' ').next().unwrap().parse().unwrap()
    };
    let t_over: f64 = rows[0].split(',').next().unwrap().parse().unwrap();
    let f_over = (t_over * rate).round() as usize;
    assert!(
        cur[2 * f_over + 1] > limit && cur[2 * f_over - 1] <= limit,
        "{events}"
    );
    assert!(rows[1].contains(",motor_stall,Arm,speed="), "{events}");
    let t_stall: f64 = rows[1].split(',').next().unwrap().parse().unwrap();
    let since = field(rows[1], "since");
    assert!(
        t_stall >= since + window - 1e-9 && t_stall < since + window + 1.0 / rate,
        "{events}"
    );
    // the spell began at the first frame driven and under the threshold, its speed the hinge's
    let f_since = (since * rate).round() as usize;
    let speed = |f: usize| w[(f * 2 + 1) * 3 + 1].abs();
    let thresh = 0.05 * 10.0;
    assert!(
        speed(f_since) < thresh && speed(f_since - 1) >= thresh,
        "{events}"
    );
    // the same motor without its line and window: no event, no current
    let (code, err, out) = launch("model_motor_unjudged", &scene(""));
    assert_eq!(code, Some(0), "{err}");
    let events = std::fs::read_to_string(out.join("events.csv")).unwrap();
    assert_eq!(events.lines().count(), 1, "{events}");
    let mut z = involve_viewer::npz::Npz::open(&out.join("trajectory.npz")).unwrap();
    let cur = z.array("motor_current").unwrap().to_f64().unwrap();
    assert!(cur.iter().all(|c| c.is_nan()));
}

/// docs/model.md's "Drives" and outputs.md's `drive` and `motor_torque`
/// rows (rung AJ.6, GitHub #26, triage 0030): a motor on a joint under an
/// `angle` table acts all along, its line beside the table, and the table's
/// `drive` is what it adds beyond the line.  #26's minimal scene, kept as
/// the fixture `tests/design/free_body/motor_table`: two arms on hinges
/// under one table, `WithMotor` with a motor (its duty constant), `NoMotor`
/// without.  While the table runs (to its last time, 1.5 s) both follow it
/// alike; `WithMotor`'s `drive` is `NoMotor`'s less the motor's line at the
/// joint's rate, `stall_torque` u - (`stall_torque` / `noload_speed`) v, and
/// its `motor_torque` reads that net drive, not the line; its
/// `motor_current` is the line's, from the motor's own torque.  After the
/// table, the motor alone: `drive` and `motor_torque` are its line.
#[test]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::many_single_char_names,
    reason = "a frame index from a time times the rate, rounded: small and positive; the \
              scene's and the run's short names, as the other motor tests have them"
)]
fn a_motor_under_a_table_drives_beside_it() {
    let sc = root().join("tests/design/free_body/motor_table/scene.json");
    let scene = loads(&std::fs::read_to_string(&sc).unwrap()).unwrap();
    let num = |j: &Json, path: &[&str]| -> f64 {
        let mut x = j;
        for k in path {
            x = match (k.parse::<usize>(), x) {
                (Ok(i), Json::Array(v)) => &v[i],
                _ => x.get(k).unwrap(),
            };
        }
        x.as_f64().unwrap()
    };
    let drives = scene.get("drives").unwrap();
    let (stall, noload, duty) = (
        num(drives, &["1", "stall_torque"]),
        num(drives, &["1", "noload_speed"]),
        num(drives, &["1", "duty", "0", "1"]),
    );
    assert_eq!(
        num(drives, &["1", "duty", "1", "1"]).to_bits(),
        duty.to_bits(),
        "a constant duty"
    );
    let (i0, i_stall) = (
        num(drives, &["1", "current", "i0"]),
        num(drives, &["1", "current", "i_stall"]),
    );
    // the table's last time
    let last = num(drives, &["0", "angle", "3", "0"]);
    let rate = num(&scene, &["scenario", "output_rate"]);
    let d = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "model_motor_table");
    let o = Command::new(BIN)
        .arg("run")
        .arg(&sc)
        .arg("--out")
        .arg(&d)
        .arg("-q")
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let mut tz = involve_viewer::npz::Npz::open(&d.join("tendon.npz")).unwrap();
    let meta = loads(&tz.array("meta").unwrap().to_str().unwrap()).unwrap();
    let dofs: Vec<&str> = match meta.get("dofs") {
        Some(Json::Array(xs)) => xs.iter().map(|x| x.as_str().unwrap()).collect(),
        _ => panic!("no dofs"),
    };
    assert_eq!(dofs, ["WithMotor", "NoMotor"]);
    let drive = tz.array("drive").unwrap().to_f64().unwrap();
    let v = tz.array("v").unwrap().to_f64().unwrap();
    let q = tz.array("q").unwrap().to_f64().unwrap();
    let mut jz = involve_viewer::npz::Npz::open(&d.join("trajectory.npz")).unwrap();
    let tau = jz.array("motor_torque").unwrap().to_f64().unwrap();
    let cur = jz.array("motor_current").unwrap().to_f64().unwrap();
    // bodies: Frame, Anchor, WithMotor, NoMotor
    let nb = 4;
    let (with, without) = (2, 3);
    let line = |f: usize| stall * duty - stall / noload * v[2 * f];
    // the frames the report reads, under the table: at rest, on the ramp, held
    for t in [0.25, 0.75, 0.999, 1.25] {
        let f = (t * rate).round() as usize;
        assert!(
            (q[2 * f] - q[2 * f + 1]).abs() < 1e-12,
            "t {t}: both follow the table"
        );
        let (dw, dn) = (drive[2 * f], drive[2 * f + 1]);
        println!(
            "t {t}: drive WithMotor {dw:.8}, NoMotor {dn:.8}, the motor's line {:.8}, \
             motor_torque {:.8}, motor_current {:.6}",
            line(f),
            tau[nb * f + with],
            cur[nb * f + with]
        );
        assert!(
            (dw - (dn - line(f))).abs() < 1e-9,
            "t {t}: {dw} against {dn} - {}",
            line(f)
        );
        assert!(
            (tau[nb * f + with] - dw).abs() < 1e-12,
            "t {t}: motor_torque is the net drive"
        );
        assert!((tau[nb * f + without] - dn).abs() < 1e-12, "t {t}");
        let want = i0 + (i_stall - i0) * line(f).abs() / stall;
        assert!(
            (cur[nb * f + with] - want).abs() < 1e-9,
            "t {t}: {} against {want}",
            cur[nb * f + with]
        );
    }
    // after the table's last time the motor alone drives it: its torque is its line, and the
    // drive the motor's (model.md: "For a motor alone, the motor's torque")
    let f = ((last + 0.25) * rate).round() as usize;
    println!(
        "t {}: drive WithMotor {:.8}, motor_torque {:.8}, the line {:.8}",
        f as f64 / rate,
        drive[2 * f],
        tau[nb * f + with],
        line(f)
    );
    assert!((drive[2 * f] - line(f)).abs() < 1e-9, "{}", drive[2 * f]);
    assert!((tau[nb * f + with] - line(f)).abs() < 1e-9);
}

/// docs/model.md's "Drives" and "The events" (rung AJ.2, GitHub #11,
/// triage 0015): a motor on a screw is judged on its rate of turn, `|k
/// v|` with k = 2 pi / pitch, the rate its line reads, not on its travel's
/// m/s.  #11's minimal scene (its meshes dropped: nothing touches them, and
/// the run takes 1.23.0's same Newton iterations): one vertical right-hand
/// screw lifting its own weight on a motor with a `stall_window`.  It turns
/// near its no-load speed, far above the threshold, and writes no
/// `motor_stall` (1.23.0 wrote one at one window, `speed` = its travel's
/// 0.0185 m/s against 1.5 rad/s).  The same screw held by a cord along its
/// axis, `slack` short of where it lifts to, with a current line: it turns
/// freely, the cord catches it, the motor stalls, and `motor_stall`'s and
/// every `motor_current`'s `speed` is |k v| at its frame (`tendon.npz`'s
/// `v` is the travel's).
#[test]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a frame index from an event's time times the rate, rounded: small and positive"
)]
fn a_screws_motor_monitors_read_its_turn_rate() {
    let (pitch, stall, noload, fraction, window, rate) = (0.004, 0.01, 30.0, 0.05, 0.3, 1000.0);
    let k = 2.0 * std::f64::consts::PI / pitch;
    let threshold = fraction * noload;
    let scene = |drive: &str, cable: &str| {
        format!(
            r#"{{"involve_scene": 16,
 "bodies": [{{"name": "Frame", "kind": "fixed"}},
  {{"name": "Screw", "kind": "screw", "position": [0, 0, 0], "axis": [0, 0, 1], "pitch": {pitch},
    "hand": "right", "mass": 0.05, "com": [0, 0, 0],
    "inertia": [[3.3e-6, 0, 0], [0, 3.3e-6, 0], [0, 0, 3.3e-6]]}}],
 "drives": [{{"body": "Screw", "type": "motor", "stall_torque": {stall}, "noload_speed": {noload},
   "stall_fraction": {fraction}, "duty": [[0, 1], [1, 1]], "stall_window": {window}{drive}}}],
 "scenario": {{"gravity": [0, 0, -9.81], "duration": 1, "output_rate": {rate}}},
 "solver": {{"mode": "tendon"}},
 "tendons": {{"cables": [{{"name": "idle", "EA": 1000, "diameter": 0.001, "nodes": [
   {{"type": "end", "body": "Frame", "point": [-0.04, 0, -0.05]}},
   {{"type": "end", "body": "Frame", "point": [0.04, 0, -0.05]}}]}}{cable}]}}}}"#
        )
    };
    let field = |row: &str, key: &str| -> f64 {
        let v = row.split(&format!("{key}=")).nth(1).unwrap();
        v.split(' ').next().unwrap().parse().unwrap()
    };
    let frame = |row: &str| -> usize {
        let t: f64 = row.split(',').next().unwrap().parse().unwrap();
        (t * rate).round() as usize
    };
    // #11's minimal scene: turning on its line at the run's end, above the threshold, no event
    let r = run_scene("model_screw_motor_turning", &scene("", ""));
    assert_eq!(r.names("dofs"), ["Screw"]);
    let turn = k * r.last("v")[0];
    assert!(turn > threshold, "{turn} rad/s against {threshold}");
    let tau = stall * (1.0 - turn / noload);
    assert!(tau > 0.0 && tau < stall, "lifting on its line: {tau} N m");
    assert_eq!(r.events.lines().count(), 1, "{}", r.events);
    // held by a cord along its axis: it stalls, and each event's speed is |k v| at its frame
    let current = r#", "current": {"i0": 0.1, "i_stall": 2, "limit": 1}"#;
    let hold = r#", {"name": "hold", "EA": 1000, "diameter": 0.001, "slack": 0.005, "nodes": [
   {"type": "end", "body": "Screw", "point": [0, 0, 0]},
   {"type": "end", "body": "Frame", "point": [0, 0, -0.05]}]}"#;
    let r = run_scene("model_screw_motor_held", &scene(current, hold));
    let rows: Vec<&str> = r.events.lines().skip(1).collect();
    let stalls: Vec<&&str> = rows
        .iter()
        .filter(|row| row.contains(",motor_stall,Screw,"))
        .collect();
    assert_eq!(stalls.len(), 1, "{}", r.events);
    let currents: Vec<&&str> = rows
        .iter()
        .filter(|row| row.contains(",motor_current,Screw,"))
        .collect();
    assert!(!currents.is_empty(), "{}", r.events);
    for row in stalls.iter().chain(&currents) {
        let want = (k * r.row("v", frame(row))[0]).abs();
        let got = field(row, "speed");
        assert!(
            (got - want).abs() <= 1e-5 * want.max(1e-9),
            "{row}: speed {got} against |k v| {want}"
        );
    }
    let s = stalls[0];
    assert!(field(s, "speed") < threshold, "{s}");
    assert!((field(s, "threshold") - threshold).abs() < 1e-12, "{s}");
    // a motor_current while the screw still turns: its speed is the turn's, k times the travel's
    assert!(
        currents.iter().any(|row| field(row, "speed") > threshold),
        "{}",
        r.events
    );
}

/// docs/model.md's "Drives" (rung S.4, S.3's verifier's fault 1): a
/// motor's current is its own torque's, never a no-back's hold.  A 0.1 kg
/// arm 0.1 m out on a motor hinge, driven for 0.1 s and then held by its
/// two-way no-back at duty 0 under its weight: while held, `motor_torque`
/// (the drive) reads the hold's reaction, the weight's moment, and the
/// current is 0 (no duty, so no `i0`; the motor's own torque at rest is 0).
/// Before S.4 the current line converted the hold's torque, 0.93 A here,
/// and `motor_current` fired at a limit of 0.5 A with the motor off (on
/// L5's cycle, 1.2 A at 2.41 s).  While driven (a light duty on a fast
/// motor, so its current stays under the limit as the arm falls) the
/// current is the line's at the motor's torque, which is the drive there.
#[test]
fn a_no_backs_hold_draws_no_motor_current() {
    let (i0, i_stall, limit, stall, g) = (0.1, 2.0, 0.5, 0.2, 9.81);
    let (mass, arm, rate) = (0.1, 0.1, 100.0);
    let scene = format!(
        r#"{{"involve_scene": 3,
 "bodies": [{{"name": "Hook", "kind": "fixed"}},
  {{"name": "Arm", "kind": "hinge", "axis": [0, 1, 0], "mass": {mass}, "com": [{arm}, 0, 0],
    "inertia": [[1e-4, 0, 0], [0, 1e-4, 0], [0, 0, 1e-4]]}}],
 "drives": [{{"body": "Arm", "type": "motor", "stall_torque": {stall}, "noload_speed": 1000,
   "duty": [[0, 0.02], [0.1, 0.02], [0.11, 0]],
   "current": {{"i0": {i0}, "i_stall": {i_stall}, "limit": {limit}}}}}],
 "scenario": {{"duration": 0.4, "output_rate": {rate}, "gravity": [0, 0, -{g}]}},
 "solver": {{"mode": "tendon"}},
 "tendons": {{"joints": [{{"body": "Arm", "noback": true}}],
  "cables": [{{"name": "c", "EA": 2000, "diameter": 0.001, "slack": 0.05,
  "nodes": [{{"type": "end", "body": "Arm", "point": [0.1, 0, 0]}},
            {{"type": "end", "body": "Hook", "point": [0.1, 0, 0.1]}}]}}]}}}}"#
    );
    let (code, err, out) = launch("model_noback_current", &scene);
    assert_eq!(code, Some(0), "{err}");
    let mut z = involve_viewer::npz::Npz::open(&out.join("trajectory.npz")).unwrap();
    let cur = z.array("motor_current").unwrap().to_f64().unwrap();
    let tau = z.array("motor_torque").unwrap().to_f64().unwrap();
    let t = z.array("t").unwrap().to_f64().unwrap();
    let held: Vec<usize> = (0..t.len()).filter(|&f| t[f] >= 0.11).collect();
    assert!(held.len() > 20, "{}", held.len());
    for &f in &held {
        // the hold's reaction carries the weight's moment, whatever the arm's angle
        assert!(
            tau[2 * f + 1].abs() > 0.1 * mass * g * arm,
            "frame {f}: {}",
            tau[2 * f + 1]
        );
        assert!(cur[2 * f + 1] == 0.0, "frame {f}: {}", cur[2 * f + 1]);
    }
    // what the old reading gave: the line at the hold's torque, over the limit
    let f = held[held.len() - 1];
    assert!(
        (i_stall - i0) * tau[2 * f + 1].abs() / stall > limit,
        "{}",
        tau[2 * f + 1]
    );
    // driven, the motor alone turns the joint: the drive is its torque, the current its line's
    for f in (1..t.len()).filter(|&f| t[f] <= 0.1) {
        let want = i0 + (i_stall - i0) * tau[2 * f + 1].abs() / stall;
        assert!(
            (cur[2 * f + 1] - want).abs() < 1e-12,
            "frame {f}: {} against {want}",
            cur[2 * f + 1]
        );
    }
    let events = std::fs::read_to_string(out.join("events.csv")).unwrap();
    assert!(!events.contains("motor_current"), "{events}");
}

/// docs/model.md's "The step" and "Friction at a node" (rung S.3, S.2's
/// verifier's fault 1): a stiff, heavily damped cord at a fine step.  78
/// and 103 g over a via with mu 0.1, EA 20000 N, damping 0.02 s, laid 1 mm
/// slack, at a step of 1e-5 s: the catch's tension resolves to 1.1e-8 N a
/// double, over `newton_tol`, and before S.3 the step was halved to the
/// floor and the run stopped at t = 0.010271 s; it runs to its end with no
/// step halved, a few accepted at float64's floor.  And two vias on fixed
/// posts, the cord laid at rest, a weight thrown up at 0.1 s (the
/// verifier's stress cord 101): the middle segment, stretched between the
/// posts and carrying nothing, with each neighbour slack, held both nodes
/// before S.3 and stopped at t = 0.143 s; its nodes slide now, no step
/// halved and none at the floor.
#[test]
fn a_stiff_damped_cord_at_a_fine_step_runs() {
    let catch = r#"{"involve_scene": 3, "friction": [["cord", "post", 0.1]], "bodies": [{"name": "Post", "kind": "fixed", "material": "post"}, {"name": "M1", "kind": "slide", "position": [-0.01, 0, -0.15769903129444693], "mass": 0.0783980698494692, "axis": [0, 0, -1]}, {"name": "M2", "kind": "slide", "position": [0.01, 0, -0.09943373470795411], "mass": 0.10306341665197748, "axis": [0, 0, -1]}], "scenario": {"duration": 0.4, "output_rate": 100}, "solver": {"mode": "tendon"}, "tendons": {"cables": [{"name": "rope", "EA": 20000, "diameter": 0.0005, "material": "cord", "nodes": [{"type": "end", "body": "M1", "point": [0, 0, 0]}, {"type": "via", "body": "Post", "point": [0, 0, 0.1]}, {"type": "end", "body": "M2", "point": [0, 0, 0]}], "damping": 0.02, "slack": 0.001}], "settings": {"step": 1e-05}}}"#;
    let (code, err, out) = launch("model_stiff_catch", catch);
    assert_eq!(code, Some(0), "{err}");
    let summary = std::fs::read_to_string(out.join("summary.md")).unwrap();
    assert!(
        summary.contains("40000 steps of 1e-05 s (0 halved)"),
        "{summary}"
    );
    assert!(
        summary.contains("accepted with the residual at float64's resolution"),
        "{summary}"
    );
    let two_posts = r#"{"involve_scene": 3, "friction": [["cord", "post", 0.1]], "bodies": [{"name": "P1", "kind": "fixed", "material": "post", "position": [-0.1, 0, 0]}, {"name": "P2", "kind": "fixed", "material": "post", "position": [0.1, 0, 0]}, {"name": "M1", "kind": "slide", "position": [-0.13, 0, -0.10577880972924528], "axis": [0, 0, -1], "mass": 0.07183444424392126}, {"name": "M3", "kind": "slide", "position": [0.13, 0, -0.28592890313976715], "axis": [0, 0, -1], "mass": 0.32091927490952094}], "scenario": {"duration": 0.6, "output_rate": 100, "loads": [{"body": "M3", "force": [[0, 0, 0, 0], [0.1, 0, 0, 0], [0.101, 0, 0, 16.74518934030571], [0.13, 0, 0, 16.74518934030571], [0.131, 0, 0, 0]]}]}, "solver": {"mode": "tendon"}, "tendons": {"cables": [{"name": "c", "EA": 2000, "diameter": 0.001, "material": "cord", "nodes": [{"type": "end", "body": "M1", "point": [0, 0, 0]}, {"type": "via", "body": "P1", "point": [0, 0, 0]}, {"type": "via", "body": "P2", "point": [0, 0, 0]}, {"type": "end", "body": "M3", "point": [0, 0, 0]}], "damping": 0.02}], "settings": {"step": 1e-05}}}"#;
    let (code, err, out) = launch("model_two_posts", two_posts);
    assert_eq!(code, Some(0), "{err}");
    let summary = std::fs::read_to_string(out.join("summary.md")).unwrap();
    assert!(
        summary.contains("60000 steps of 1e-05 s (0 halved)"),
        "{summary}"
    );
    assert!(!summary.contains("float64"), "{summary}");
}

/// docs/model.md's "The step" (rung S.4, S.3's verifier's fault 2): a run
/// whose steps stand at float64's floor, which before rung AL.6 needed the
/// body positions' reach in the floor's acceptance (rung M.4b), which before
/// S.4 only a unit test held (`fixed_reach_is_one_double_of_the_cords_ends`).
/// The S.2 verifier's stress cord 208: two weights over a frictionless via
/// and wrap on fixed posts, `EA` 20000 N, damping 0.02 s, laid 20 mm slack,
/// one weight pulled down at 0.1 s, at a step of 1e-5 s.  It runs, steps
/// accepted at float64's floor.  With the reach left out (the hidden hook
/// `INVOLVE_TEST_NO_POSITIONS_REACH`) it stopped at t = 0.103553 s, "the step
/// does not converge", as 9 of the 300 stress cords did, until rung AL.6:
/// its worst row, the wrap's node row at 8.6e-7 N, stood at 0.11 times its
/// floor on the unknowns' doubles alone, and the step was refused for a row
/// already under `newton_tol` but over its own floor, which the positions'
/// reach widened.  Since AL.6 a step a coarse segment allows stands where
/// every row is at its floor or under `newton_tol` (the rescue's rule,
/// `Solver::floor_accept`), so it runs to its end without the reach too,
/// and this scene holds that acceptance; the reach's need is held by the
/// same scene with its `EA` ten times stiffer
/// (`a_stiff_cords_run_at_its_float_floor_needs_the_positions_reach`) and its
/// arithmetic by `fixed_reach_is_one_double_of_the_cords_ends`.  Until rung C.2
/// this was cord 103 (mu 0.3, laid at 1 N, stopping at 0.102103 s, one of
/// 7): on C.2's own arithmetic for the Newton direction (`linalg.rs`) it
/// runs to its end without the reach, so it no longer showed the need.
#[test]
fn a_cords_run_at_its_float_floor_runs_without_the_positions_reach() {
    let scene = r#"{"involve_scene": 3, "friction": [["cord", "post", 0.0]], "bodies": [{"name": "P1", "kind": "fixed", "material": "post", "position": [-0.1, 0, 0]}, {"name": "P2", "kind": "fixed", "material": "post", "position": [0.1, 0, 0]}, {"name": "M1", "kind": "slide", "position": [-0.13, 0, -0.23111780521276504], "axis": [0, 0, -1], "mass": 0.3075685077076766}, {"name": "M3", "kind": "slide", "position": [0.13, 0, -0.2644716081991599], "axis": [0, 0, -1], "mass": 0.43411203700694684}], "scenario": {"duration": 0.11, "output_rate": 100, "loads": [{"body": "M3", "force": [[0, 0, 0, 0], [0.1, 0, 0, 0], [0.101, 0, 0, 15.196075782868016], [0.13, 0, 0, 15.196075782868016], [0.131, 0, 0, 0]]}]}, "solver": {"mode": "tendon"}, "tendons": {"cables": [{"name": "c", "EA": 20000, "diameter": 0.001, "material": "cord", "nodes": [{"type": "end", "body": "M1", "point": [0, 0, 0]}, {"type": "via", "body": "P1", "point": [0, 0, 0]}, {"type": "wrap", "body": "P2", "point": [0, 0, 0], "axis": [0, 1, 0], "radius": 0.01}, {"type": "end", "body": "M3", "point": [0, 0, 0]}], "damping": 0.02, "slack": 0.02}], "settings": {"step": 1e-05}}}"#;
    let (code, err, out) = launch("model_positions_reach", scene);
    assert_eq!(code, Some(0), "{err}");
    let summary = std::fs::read_to_string(out.join("summary.md")).unwrap();
    assert!(
        summary.contains("11000 steps of 1e-05 s (0 halved)"),
        "{summary}"
    );
    assert!(
        summary.contains("accepted with the residual at float64's resolution"),
        "{summary}"
    );
    // the same scene, run again beside it with the reach left out
    let d = out.parent().unwrap();
    let o = Command::new(BIN)
        .env("INVOLVE_TEST_NO_POSITIONS_REACH", "1")
        .arg("run")
        .arg(d.join("scene.json"))
        .arg("--out")
        .arg(d.join("without"))
        .arg("-q")
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(0), "{err}");
    let without = std::fs::read_to_string(d.join("without").join("summary.md")).unwrap();
    assert!(
        without.contains("accepted with the residual at float64's resolution"),
        "{without}"
    );
}

/// The scene of `a_cords_run_at_its_float_floor_runs_without_the_positions_reach`
/// with its cord's `EA` ten times stiffer, 2e5 N (rung AL.6, attempt 1's
/// verifier's defect 1: since AL.6's floor acceptance that scene no longer
/// needs the reach, and `INVOLVE_TEST_NO_POSITIONS_REACH`'s row in
/// docs/cli.md says a test shows a run that does).  With the reach it runs
/// to its end, thousands of its steps accepted at float64's floor, none
/// solved by the rescue or with friction regularized, so the hook's leaving
/// out of those two (`Solver::rescue`, which the hook also turns off) is not
/// what decides it.  Without the reach it stops at t = 0.100593 s on the
/// momentum row of body M3 at 3.2e-8 N: over `newton_tol` (so the floor's
/// acceptance of a row already under it does not take it) and 26 times
/// that row's floor on the unknowns' doubles alone, inside the floor the
/// positions' reach widens.  Found at AL.6 by trying every ladder case and
/// example under the hook (only rescued or regularized runs stopped) and
/// this scene at `EA` 2e4, 2e5 and 2e6 N, at the origin and 500 and 900 m
/// out (each at 2e5 and 2e6 stops without the reach).
#[test]
fn a_stiff_cords_run_at_its_float_floor_needs_the_positions_reach() {
    let scene = r#"{"involve_scene": 3, "friction": [["cord", "post", 0.0]], "bodies": [{"name": "P1", "kind": "fixed", "material": "post", "position": [-0.1, 0, 0]}, {"name": "P2", "kind": "fixed", "material": "post", "position": [0.1, 0, 0]}, {"name": "M1", "kind": "slide", "position": [-0.13, 0, -0.23111780521276504], "axis": [0, 0, -1], "mass": 0.3075685077076766}, {"name": "M3", "kind": "slide", "position": [0.13, 0, -0.2644716081991599], "axis": [0, 0, -1], "mass": 0.43411203700694684}], "scenario": {"duration": 0.11, "output_rate": 100, "loads": [{"body": "M3", "force": [[0, 0, 0, 0], [0.1, 0, 0, 0], [0.101, 0, 0, 15.196075782868016], [0.13, 0, 0, 15.196075782868016], [0.131, 0, 0, 0]]}]}, "solver": {"mode": "tendon"}, "tendons": {"cables": [{"name": "c", "EA": 200000, "diameter": 0.001, "material": "cord", "nodes": [{"type": "end", "body": "M1", "point": [0, 0, 0]}, {"type": "via", "body": "P1", "point": [0, 0, 0]}, {"type": "wrap", "body": "P2", "point": [0, 0, 0], "axis": [0, 1, 0], "radius": 0.01}, {"type": "end", "body": "M3", "point": [0, 0, 0]}], "damping": 0.02, "slack": 0.02}], "settings": {"step": 1e-05}}}"#;
    let (code, err, out) = launch("model_positions_reach_stiff", scene);
    assert_eq!(code, Some(0), "{err}");
    let summary = std::fs::read_to_string(out.join("summary.md")).unwrap();
    assert!(
        summary.contains("accepted with the residual at float64's resolution"),
        "{summary}"
    );
    assert!(!summary.contains("solved by the rescue"), "{summary}");
    assert!(!summary.contains("regularized"), "{summary}");
    // the same scene, run again beside it with the reach left out
    let d = out.parent().unwrap();
    let o = Command::new(BIN)
        .env("INVOLVE_TEST_NO_POSITIONS_REACH", "1")
        .arg("run")
        .arg(d.join("scene.json"))
        .arg("--out")
        .arg(d.join("without"))
        .arg("-q")
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(1), "{err}");
    assert!(err.contains("the step does not converge"), "{err}");
    assert!(err.contains("not at float64's floor"), "{err}");
}

/// docs/model.md's "Cords" (rung S.2, 1.3.0's item 1; the opposite
/// of the F1 test it replaces, on the same scenes): a damped cord that
/// comes taut one segment first over a via catches the weight and runs,
/// at the default step and at a tenth of it, no step halved, its tension
/// settling on the weight; so do the undamped cord, the damped cord with no
/// inner node, two segments coming taut together and a cord whose fixed
/// side stays at its rest length; two free weights thrown apart over a via
/// are caught too, and the run ends where the thrown one is drawn back up
/// past its via a centimetre beside it: a run-out (S.1's verifier's fault
/// 2), not the catch.  Before S.2 the first stopped at the halving's floor
/// with "the step does not converge", at either step.
#[test]
fn a_damped_cord_coming_taut_one_segment_first_runs() {
    let via = r#"{"type": "via", "body": "Post", "point": [0, 0, 0.1]},"#;
    let fixed = r#"{"name": "M1", "kind": "fixed", "position": [-0.01, 0, -0.1]}"#;
    let free = r#"{"name": "M1", "kind": "slide", "position": [-0.01, 0, -0.2], "mass": 0.2, "axis": [0, 0, -1]}"#;
    let damped = r#""damping": 0.004, "slack": 0.03,"#;
    let most = |r: &Ran| {
        let (_, _, t) = r.arrays.iter().find(|(n, _, _)| n == "tension").unwrap();
        t.iter().copied().fold(0.0, f64::max)
    };
    // the weight dropped on a slack cord over a via to a fixed end: the segment to the weight
    // comes taut first; the cord catches it and the run goes to its end with no step halved, at
    // the default step and at a tenth of it, the weight at rest on the cord (0.2 x 9.81 N)
    let one_first =
        caught(fixed, via, damped, "[]").replace(r#""duration": 0.3"#, r#""duration": 1.0"#);
    for (name, scene) in [
        ("model_catch_damped", one_first.clone()),
        (
            "model_catch_damped_fine",
            one_first.replace(
                r#""tendons": {"#,
                r#""tendons": {"settings": {"step": 1e-5}, "#,
            ),
        ),
    ] {
        let (code, err, out) = launch(name, &scene);
        assert_eq!(code, Some(0), "{name}: {err}");
        let summary = std::fs::read_to_string(out.join("summary.md")).unwrap();
        assert!(summary.contains(" (0 halved)"), "{name}: {summary}");
        let r = run_scene(name, &scene);
        assert!(most(&r) > 1.0, "{name}: caught at {}", most(&r));
        for t in r.last("tension") {
            assert!((t - 0.2 * 9.81).abs() < 1e-3, "{name}: settled at {t} N");
        }
    }
    // ... and without the damping it runs
    let r = run_scene(
        "model_catch_undamped",
        &caught(fixed, via, r#""slack": 0.03,"#, "[]"),
    );
    assert!(most(&r) > 1.0, "caught: {}", most(&r));
    // a damped cord with no inner node, caught: runs
    let r = run_scene("model_catch_no_node", &caught(fixed, "", damped, "[]"));
    assert!(most(&r) > 1.0);
    // two equal segments sharing the slack equally come taut together: runs
    let r = run_scene("model_catch_together", &caught(free, via, damped, "[]"));
    assert!(most(&r) > 1.0);
    // laid at rest to a fixed end, the weight thrown up by a load and caught again: runs (the
    // fixed side never goes shorter than its rest length)
    let thrown = r#"[{"body": "M2", "force": [[0, 0, 0, 0], [0.05, 0, 0, 0], [0.051, 0, 0, 10],
                    [0.08, 0, 0, 10], [0.081, 0, 0, 0]]}]"#;
    let r = run_scene(
        "model_catch_thrown",
        &caught(fixed, via, r#""damping": 0.004,"#, thrown)
            .replace(r#""duration": 0.3"#, r#""duration": 0.6"#),
    );
    let (_, shape, t) = r.arrays.iter().find(|(n, _, _)| n == "tension").unwrap();
    let w = shape[1];
    let slack_at = (0..shape[0])
        .position(|f| t[f * w..(f + 1) * w].iter().all(|&x| x == 0.0) && f > 0)
        .unwrap();
    assert!(
        (slack_at..shape[0]).any(|f| t[f * w..(f + 1) * w].iter().all(|&x| x > 1.0)),
        "the thrown weight is caught again"
    );
    // ... with both ends on free weights both go slack and the cord catches them; the thrown
    // one is drawn back up past its via, a centimetre beside it, and runs out there, laid at
    // rest or at the weights' tension (before S.2 the step failed there, at 0.576 s, and the
    // fix round after trial 1 took it for the catch)
    for (name, cord) in [
        ("model_catch_thrown_free", r#""damping": 0.004,"#),
        (
            "model_catch_thrown_free_laid",
            r#""damping": 0.004, "pretension": 1.962,"#,
        ),
    ] {
        let scene =
            caught(free, via, cord, thrown).replace(r#""duration": 0.3"#, r#""duration": 0.6"#);
        let (code, err, out) = launch(name, &scene);
        assert_eq!(code, Some(1), "{name}: {err}");
        assert!(
            err.contains("cord rope's segment 1 ran out at node 1 (the via on Post)"),
            "{name}: {err}"
        );
        let mut z = involve_viewer::npz::Npz::open(&out.join("tendon.npz")).unwrap();
        let tension = z.array("tension").unwrap().to_f64().unwrap();
        assert!(
            tension.iter().copied().fold(0.0, f64::max) > 1.0,
            "{name}: caught before it ran out"
        );
    }
}

/// docs/model.md's "Friction at a node" (rung S.2, 1.3.0's item 1):
/// a node between two segments both stretched and carrying nothing (a
/// damped cord relaxing faster than its damping lets it pull) does not
/// hold; cord runs over it at the node's drag.  A 2 kg car seated on its
/// buffer, its cord over a sheave to a 1.5 kg counterweight thrown up by
/// the landing: as the counterweight runs on, both segments unload faster
/// than their damping lets them pull, and the run goes to its end with no
/// step halved, the seated car carried by the cord and the buffer
/// together.  With the damping's rate fixed but the node held there, as it
/// was before S.2, the run stopped at t = 1.12304 s ("the step does not
/// converge at h = 3.91e-07 s").  Run with `--no-check`: the faces are the
/// stop's, with no meshes.
#[test]
fn a_damped_cord_relaxing_over_a_node_runs() {
    let scene = r#"{"involve_scene": 3, "bodies": [{"name": "Sheave", "kind": "fixed"}, {"name": "Car", "kind": "slide", "position": [-0.025, 0, -0.35], "axis": [0, 0, -1], "mass": 2, "guides": [{"kind": "face", "name": "bottom", "point": [0, 0, -0.05], "normal": [0, 0, -1], "u": [1, 0, 0], "u0": -0.02, "u1": 0.02, "v0": -0.02, "v1": 0.02}]}, {"name": "Counterweight", "kind": "slide", "position": [0.025, 0, -0.35], "axis": [0, 0, 1], "mass": 1.5, "guides": [{"kind": "face", "name": "crown", "point": [0, 0.015, 0.05], "normal": [0, 0, 1], "u": [1, 0, 0], "u0": -0.02, "u1": 0.02, "v0": -0.005, "v1": 0.005}]}, {"name": "Buffer", "kind": "fixed", "position": [-0.025, 0, -0.6000000000000001], "guides": [{"kind": "face", "name": "top", "point": [0, 0, 0], "normal": [0, 0, 1], "u": [1, 0, 0], "u0": -0.02, "u1": 0.02, "v0": -0.02, "v1": 0.02}]}], "scenario": {"duration": 1.5, "output_rate": 200, "stops": [{"body_a": "Buffer", "face_a": "top", "body_b": "Car", "face_b": "bottom"}]}, "solver": {"mode": "tendon"}, "tendons": {"cables": [{"name": "cord", "EA": 5000, "diameter": 0.002, "nodes": [{"type": "end", "body": "Car", "point": [0, 0, 0.05]}, {"type": "wrap", "body": "Sheave", "point": [0, 0, 0], "axis": [0, 1, 0], "radius": 0.025}, {"type": "end", "body": "Counterweight", "point": [0, 0, 0.05]}], "damping": 0.004, "pretension": 16.817143}]}, "mesh_deflection": 1e-06}"#;
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "model_relax");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("scene.json"), written(scene)).unwrap();
    let out = Command::new(BIN)
        .arg("run")
        .arg(dir.join("scene.json"))
        .arg("--out")
        .arg(dir.join("out"))
        .args(["-q", "--no-check"])
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{err}");
    let summary = std::fs::read_to_string(dir.join("out/summary.md")).unwrap();
    assert!(
        summary.contains("mode tendon: 15000 steps of 0.0001 s (0 halved)"),
        "{summary}"
    );
    let mut z = involve_viewer::npz::Npz::open(&dir.join("out/tendon.npz")).unwrap();
    let tension = z.array("tension").unwrap().to_f64().unwrap();
    let force = z.array("stop_force").unwrap().to_f64().unwrap();
    let (cord, buffer) = (tension[tension.len() - 1], force[force.len() - 1]);
    assert!(
        (cord + buffer - 2.0 * 9.81).abs() < 1e-6 && buffer > 0.0,
        "cord {cord} N, buffer {buffer} N"
    );
}

/// What docs/model.md states and no other test holds, each on a small
/// scene run by the binary (the page's statements checked by a run, rung
/// D.3): a node's capstan law and its slide's sign; a wrap's whole turns in
/// its length and its theta, a via's in its theta alone; a drum paying out
/// as it turns positively, by the helix's radius a radian, and its take-off
/// on the tangent turn nearest `anchor + wound`; a slide's friction only
/// through its joint entry, against the world without a parent.
#[test]
fn the_model_pages_statements_hold_on_small_scenes() {
    let tau = std::f64::consts::TAU;
    let wrap = |turns: i64| {
        format!(
            r#"{{"type": "wrap", "body": "Post", "point": [0, 0, 0], "axis": [0, 1, 0],
                "radius": 0.01, "turns": {turns}}}"#
        )
    };
    // the capstan law: M1 (twice M2) slides at mu 0.1 (e^(mu pi) < 2), the ratio at its bound,
    // and cord runs toward the first node: slide > 0
    let r = run_scene("model_wrap_slip", &over_a_post(&wrap(0), 0.1));
    let (t, th) = (r.last("tension"), r.last("theta"));
    let bound = (0.1 * th[1]).exp();
    assert!((t[0] / t[1] / bound - 1.0).abs() < 1e-6, "{t:?} {bound}");
    assert!((th[1] - std::f64::consts::PI).abs() < 1e-9, "{th:?}");
    assert!(r.last("slide")[0] > 0.0 && r.last("q")[0] > 0.0);
    // ... and holds at mu 0.3 (e^(mu pi) > 2): no slide
    let r = run_scene("model_wrap_hold", &over_a_post(&wrap(0), 0.3));
    assert!(r.last("slide")[0].abs() < 1e-12, "{:?}", r.last("slide"));
    // a wrap's whole turn: a circumference of length and a turn of theta
    let length = |r: &Ran| r.row("length", 0).iter().sum::<f64>();
    let (r0, r1) = (
        run_scene("model_wrap_turns0", &over_a_post(&wrap(0), 0.3)),
        run_scene("model_wrap_turns1", &over_a_post(&wrap(1), 0.3)),
    );
    assert!((length(&r1) - length(&r0) - tau * 0.01).abs() < 1e-12);
    assert!((r1.row("theta", 0)[1] - r0.row("theta", 0)[1] - tau).abs() < 1e-9);
    // a via's whole turn: a turn of theta and no length
    let via = |turns: i64| {
        format!(r#"{{"type": "via", "body": "Post", "point": [0, 0, 0.01], "turns": {turns}}}"#)
    };
    let (v0, v1) = (
        run_scene("model_via_turns0", &over_a_post(&via(0), 0.3)),
        run_scene("model_via_turns1", &over_a_post(&via(1), 0.3)),
    );
    assert!((length(&v1) - length(&v0)).abs() < 1e-15);
    assert!((v1.row("theta", 0)[1] - v0.row("theta", 0)[1] - tau).abs() < 1e-9);
    // a drum: positive turning pays out by the helix's radius a radian, negative winds in
    let xs = 0.01f64.hypot(0.002 / tau);
    for rate in [1.0, -1.0] {
        let r = run_scene("model_drum", &drum(rate, 2.0 * tau));
        let paid = r.row("wound", 0)[0] - r.last("wound")[0];
        assert!((paid - rate * 0.1 * xs).abs() < 1e-9, "{rate}: {paid}");
        assert_eq!(r.names("drums"), ["c:0"]);
    }
    // ... its take-off on the tangent turn nearest anchor + wound: the hanging cord leaves at
    // angle 0, so a wound of two turns and a radian, or less a radian, winds two turns
    for w in [2.0 * tau + 1.0, 2.0 * tau - 1.0] {
        let r = run_scene("model_drum_turn", &drum(0.0, w));
        assert!((r.row("wound", 0)[0] - xs * 2.0 * tau).abs() < 1e-9, "{w}");
    }
    // slide friction: the table alone gives none; the joint's mu acts against the world
    let r = run_scene(
        "model_block_table",
        &block("[]", r#"[["steel", "steel", 0.3]]"#),
    );
    assert!(r.names("friction").is_empty());
    let free = r.last("v")[0];
    let r = run_scene(
        "model_block_world",
        &block(r#"[{"body": "Block", "mu": 0.3}]"#, "[]"),
    );
    assert_eq!(r.names("friction"), ["Block|"]);
    let mu_mg = 0.3 * 0.2 * 9.81;
    assert!(
        (r.last("friction")[0] + mu_mg).abs() < 1e-9,
        "{:?}",
        r.last("friction")
    );
    assert!((r.last("v")[0] - (1.0 - mu_mg) / 0.2 * 0.1).abs() < 1e-6);
    assert!((free - 1.0 / 0.2 * 0.1).abs() < 1e-6, "{free}");
    // ... and the table's, with the parent named
    let r = run_scene(
        "model_block_parent",
        &block(
            r#"[{"body": "Block", "parent": "Rail"}]"#,
            r#"[["steel", "steel", 0.3]]"#,
        ),
    );
    assert_eq!(r.names("friction"), ["Block|Rail"]);
    assert!((r.last("friction")[0] + mu_mg).abs() < 1e-9);
    assert!(r.events.lines().count() == 1, "{}", r.events);
}

/// A 0.2 kg load (the route's first node) and a 0.1 kg tail on vertical
/// slides, their cord over a via at the origin on a fixed post (`mu` 0.1,
/// so the load draws the tail up), the tail on the via's own vertical line
/// 0.2 m below it; `extra` adds fields to the scene (a drive).
fn tail_under_a_via(extra: &str) -> String {
    format!(
        r#"{{"involve_scene": 3, "friction": [["cord", "post", 0.1]],
 "bodies": [{{"name": "Post", "kind": "fixed", "material": "post"}},
  {{"name": "Load", "kind": "slide", "position": [-0.05, 0, -0.2], "mass": 0.2, "axis": [0, 0, -1]}},
  {{"name": "Tail", "kind": "slide", "position": [0, 0, -0.2], "mass": 0.1, "axis": [0, 0, -1]}}],
 "scenario": {{"duration": 1.0, "output_rate": 100}}, "solver": {{"mode": "tendon"}}{extra},
 "tendons": {{"cables": [{{"name": "c", "EA": 2000.0, "diameter": 0.001, "material": "cord",
  "nodes": [{{"type": "end", "body": "Load", "point": [0, 0, 0]}},
            {{"type": "via", "body": "Post", "point": [0, 0, 0]}},
            {{"type": "end", "body": "Tail", "point": [0, 0, 0]}}]}}]}}}}"#
    )
}

/// docs/model.md's "A segment that runs out" and "The events" (rung S.1 of
/// 1.3.0's item 3): a tail drawn up to its via, and a tail driven
/// through it on a slack cord, each stop the run, exit 1, with one
/// `route_run_out` event naming the cord, the segment and the node, the
/// words on stderr, the ABORTED note in summary.md, and the frames up to
/// the last output frame before it.  Before S.1 the first stopped with
/// "the step does not converge" and no event, and the second ran on with
/// the tail through the hole.
#[test]
fn a_segment_run_out_stops_the_run_with_its_event() {
    for (name, extra, failed) in [
        ("model_runout_drawn", "", "True"),
        (
            "model_runout_driven",
            r#", "drives": [{"body": "Tail", "type": "angle", "angle": [[0, 0], [1.0, -0.5]]}]"#,
            "False",
        ),
    ] {
        let (code, err, out) = launch(name, &tail_under_a_via(extra));
        assert_eq!(code, Some(1), "{name}: {err}");
        assert!(
            err.contains("cord c's segment 1 ran out at node 1 (the via on Post)"),
            "{name}: {err}"
        );
        let events = std::fs::read_to_string(out.join("events.csv")).unwrap();
        let rows: Vec<&str> = events.lines().skip(1).collect();
        assert_eq!(rows.len(), 1, "{name}: {events}");
        let f: Vec<&str> = rows[0].splitn(4, ',').collect();
        assert_eq!(&f[1..3], ["route_run_out", "c/Post"], "{name}: {events}");
        assert!(
            f[3].starts_with("segment=1 node=1 span=")
                && f[3].ends_with(&format!("step_failed={failed}")),
            "{name}: {events}"
        );
        let t: f64 = f[0].parse().unwrap();
        let summary = std::fs::read_to_string(out.join("summary.md")).unwrap();
        assert!(summary.contains("## route_run_out"), "{name}: {summary}");
        assert!(summary.contains("- ABORTED at t = "), "{name}: {summary}");
        let mut z = involve_viewer::npz::Npz::open(&out.join("tendon.npz")).unwrap();
        let ts = z.array("t").unwrap().to_f64().unwrap();
        let last = *ts.last().unwrap();
        assert!(
            last < t && t - last <= 0.01 + 1e-12,
            "{name}: frames to {last}, ran out at {t}"
        );
    }
}

/// docs/model.md's "A segment that runs out" (rung S.2 of 1.3.0,
/// S.1's verifier's fault 1): a step failing at the smallest step is
/// attributed by the segment's straight span and its rest length, within
/// `solver.run_out_steps` steps.  A damped tail drawn onto a wrap's post
/// (its segment's length and rest length hold half the arc, 26 mm, and
/// never near zero) ends with `route_run_out`, `step_failed` True; before,
/// it stopped with "the step does not converge" and no event.
#[test]
fn a_damped_tail_drawn_onto_its_wrap_runs_out_by_its_span() {
    let onto_post = r#"{"involve_scene": 3, "friction": [["cord", "m", 0.1]],
 "bodies": [{"name": "Post", "kind": "fixed", "material": "m"},
  {"name": "Load", "kind": "slide", "position": [-0.01, 0, -0.2], "axis": [0, 0, -1], "mass": 0.2},
  {"name": "Tail", "kind": "slide", "position": [0.005, 0, -0.2], "axis": [0, 0, -1], "mass": 0.1}],
 "scenario": {"duration": 1.5, "output_rate": 1000}, "solver": {"mode": "tendon"},
 "tendons": {"settings": {"step": 0.001}, "cables": [{"name": "c", "EA": 20000, "diameter": 0.001,
  "material": "cord", "damping": 0.004,
  "nodes": [{"type": "end", "body": "Load", "point": [0, 0, 0]},
            {"type": "wrap", "body": "Post", "point": [0, 0, 0], "axis": [0, 1, 0], "radius": 0.01},
            {"type": "end", "body": "Tail", "point": [0, 0, 0]}]}]}}"#;
    let (code, err, out) = launch("model_runout_onto_post", onto_post);
    assert_eq!(code, Some(1), "{err}");
    assert!(
        err.contains("cord c's segment 1 ran out at node 1 (the wrap on Post)"),
        "{err}"
    );
    let events = std::fs::read_to_string(out.join("events.csv")).unwrap();
    let rows: Vec<&str> = events.lines().skip(1).collect();
    assert_eq!(rows.len(), 1, "{events}");
    assert!(
        rows[0].contains("route_run_out,c/Post,segment=1 node=1 span=")
            && rows[0].ends_with("step_failed=True"),
        "{events}"
    );
    // the span, under a millimetre, is what ran out; the segment's length holds the arc
    let f = |k: &str| -> f64 {
        let v = rows[0].split(&format!(" {k}=")).nth(1).unwrap();
        v.split(' ').next().unwrap().parse().unwrap()
    };
    assert!(f("span") < 1e-3 && f("length") > 0.02, "{events}");
}

/// docs/model.md's "A segment that runs out" (rung S.2 of 1.3.0,
/// S.1's verifier's fault 2): an end that passes its node beside it, its
/// span turned against its direction at its longest while shorter than
/// `solver.run_out_pass` of that length, runs out there.  A tail driven up
/// 2 mm beside its via, and `docs/examples/5-drum`'s weight wound in past
/// its take-off (its slide 5.8 mm off the drum's tangent), each end with
/// `route_run_out`, its `span` the few millimetres it passed at; before,
/// the first ran to its end and the second ran on 0.12 s to 1.3e8 N, no
/// event.  A tail passing 20 mm beside the via swings round it and runs.
#[test]
fn an_end_passing_its_node_beside_it_runs_out() {
    let beside = |off: f64| {
        format!(
            r#"{{"involve_scene": 3, "friction": [["cord", "smooth", 0.1]],
 "bodies": [{{"name": "Post", "kind": "fixed", "material": "smooth"}},
  {{"name": "Load", "kind": "slide", "position": [-0.05, 0, -0.2], "axis": [0, 0, -1], "mass": 0.2}},
  {{"name": "Tail", "kind": "slide", "position": [{off}, 0, -0.2], "axis": [0, 0, -1], "mass": 0.1}}],
 "drives": [{{"body": "Tail", "type": "angle", "angle": [[0, 0], [0.1, 0], [0.5, -0.4]]}}],
 "scenario": {{"duration": 1.0, "output_rate": 100}}, "solver": {{"mode": "tendon"}},
 "tendons": {{"settings": {{"step": 0.001}}, "cables": [{{"name": "c", "EA": 2000, "diameter": 0.001,
  "material": "cord",
  "nodes": [{{"type": "end", "body": "Load", "point": [0, 0, 0]}},
            {{"type": "via", "body": "Post", "point": [0, 0, 0]}},
            {{"type": "end", "body": "Tail", "point": [0, 0, 0]}}]}}]}}}}"#
        )
    };
    let wound_in = |damping: &str| {
        format!(
            r#"{{"involve_scene": 3,
 "bodies": [{{"name": "Drum", "kind": "driven", "axis": [0, 1, 0], "mass": 0.05}},
  {{"name": "Weight", "kind": "slide", "position": [0.01, 0.006, -0.25], "axis": [0, 0, -1], "mass": 0.3}}],
 "drives": [{{"body": "Drum", "type": "angle", "angle": [[0, 0], [1.0, -30.0]]}}],
 "scenario": {{"duration": 1.0, "output_rate": 100}}, "solver": {{"mode": "tendon"}},
 "tendons": {{"cables": [{{"name": "cord", "EA": 2000, "diameter": 0.001, {damping}
  "pretension": 2.943,
  "nodes": [{{"type": "drum", "body": "Drum", "point": [0, 0, 0], "axis": [0, 1, 0], "radius": 0.01,
             "pitch": 0.002, "wound": 12.566371}},
            {{"type": "end", "body": "Weight", "point": [0, 0, 0]}}]}}]}}}}"#
        )
    };
    for (name, scene, row, most) in [
        (
            "model_runout_beside",
            beside(0.002),
            "route_run_out,c/Post,segment=1 node=1 span=",
            0.003,
        ),
        (
            "model_runout_wound_in",
            wound_in(r#""damping": 0.004,"#),
            "route_run_out,cord/Drum,segment=0 node=0 span=",
            0.007,
        ),
        (
            "model_runout_wound_in_undamped",
            wound_in(""),
            "route_run_out,cord/Drum,segment=0 node=0 span=",
            0.007,
        ),
    ] {
        let (code, err, out) = launch(name, &scene);
        assert_eq!(code, Some(1), "{name}: {err}");
        assert!(err.contains("ran out at node"), "{name}: {err}");
        let events = std::fs::read_to_string(out.join("events.csv")).unwrap();
        let rows: Vec<&str> = events.lines().skip(1).collect();
        assert_eq!(rows.len(), 1, "{name}: {events}");
        assert!(
            rows[0].contains(row) && rows[0].ends_with("step_failed=False"),
            "{name}: {events}"
        );
        let span: f64 = rows[0]
            .split(" span=")
            .nth(1)
            .unwrap()
            .split(' ')
            .next()
            .unwrap()
            .parse()
            .unwrap();
        assert!(span < most, "{name}: {events}");
    }
    let r = run_scene("model_runout_beside_far", &beside(0.02));
    assert!(
        r.events
            .lines()
            .skip(1)
            .all(|l| !l.contains("route_run_out")),
        "{}",
        r.events
    );
}

/// docs/model.md's "The step" (rung S.2 of 1.3.0, S.1's verifier's
/// fault 3): a frame interval's leftover under `solver.step_absorb` of the
/// step is its last step's.  `docs/examples/9-counterweight` undamped with
/// its bracket lowered, at a `step` of 3.333333e-5 s (300 steps a frame and
/// 1e-9 s over) and at the default step with 99.99999 frames a second
/// (100 steps and 1e-9 s over), runs a second with no step halved; before, a step of the
/// leftover failed beside the seated stop and the run stopped at 0.12 or
/// 0.17 s ("the step does not converge at h = 3.91e-12 s").
#[test]
fn a_leftover_under_a_share_of_the_step_is_the_last_steps() {
    let ex = root().join("docs/examples/9-counterweight");
    // (rung AN.6) the edits made on the scene's one line, the step a top-level `solver`
    let mut base = one_line("docs/examples/9-counterweight/scene.json");
    for (from, to) in [
        (
            r#""EA": 4000, "diameter": 0.002, "damping": 0.004,"#,
            r#""EA": 4000, "diameter": 0.002,"#,
        ),
        (
            r#""position": [0.02, 0.01, -0.17]"#,
            r#""position": [0.02, 0.01, -0.22]"#,
        ),
        (r#""duration": 3.0"#, r#""duration": 1.0"#),
    ] {
        base = swapped(&base, from, to);
    }
    for (name, scene, line) in [
        (
            "model_absorb_step",
            swapped(
                &base,
                r#""output_rate": 100}"#,
                r#""output_rate": 100}, "solver": {"step": 3.333333e-5}"#,
            ),
            "mode tendon: 30000 steps of 3.33333e-05 s (0 halved)",
        ),
        (
            "model_absorb_rate",
            swapped(&base, r#""output_rate": 100"#, r#""output_rate": 99.99999"#),
            "steps of 0.0001 s (0 halved)",
        ),
    ] {
        assert_ne!(scene, base, "{name}: the replacement found its text");
        let d = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name);
        std::fs::create_dir_all(&d).unwrap();
        for e in std::fs::read_dir(&ex).unwrap() {
            let p = e.unwrap().path();
            if p.extension().is_some_and(|x| x == "stl") {
                std::fs::copy(&p, d.join(p.file_name().unwrap())).unwrap();
            }
        }
        std::fs::write(d.join("scene.json"), written(&scene)).unwrap();
        let o = Command::new(BIN)
            .arg("run")
            .arg(d.join("scene.json"))
            .args(["--out"])
            .arg(d.join("out"))
            .arg("-q")
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&o.stderr);
        assert_eq!(o.status.code(), Some(0), "{name}: {err}");
        let summary = std::fs::read_to_string(d.join("out/summary.md")).unwrap();
        assert!(summary.contains(line), "{name}: {summary}");
    }
}

/// docs/model.md's "The step" (rung S.1, 1.3.0's item 2): the
/// run's clock is a count of steps.  A weight hung on a cord for 20 s at
/// the default step and 100 frames a second takes 200000 steps of the step
/// exactly, none halved, and every frame's time is f / 100 to the bit.
/// Before S.1 the clock was the steps' sum, 4.4e-12 s off by 20 s.
#[test]
#[expect(
    clippy::cast_precision_loss,
    reason = "frame indices up to 2000: exact in f64"
)]
fn a_long_runs_frames_are_counted_steps() {
    let scene = r#"{"involve_scene": 3,
 "bodies": [{"name": "Top", "kind": "fixed"},
  {"name": "W", "kind": "slide", "position": [0, 0, -0.2], "mass": 0.5, "axis": [0, 0, -1]}],
 "scenario": {"duration": 20.0, "output_rate": 100}, "solver": {"mode": "tendon"},
 "tendons": {"cables": [{"name": "c", "EA": 2000.0, "diameter": 0.001,
  "nodes": [{"type": "end", "body": "Top", "point": [0, 0, 0]},
            {"type": "end", "body": "W", "point": [0, 0, 0]}]}]}}"#;
    let (code, err, out) = launch("model_clock", scene);
    assert_eq!(code, Some(0), "{err}");
    let summary = std::fs::read_to_string(out.join("summary.md")).unwrap();
    assert!(
        summary.contains("mode tendon: 200000 steps of 0.0001 s (0 halved)"),
        "{summary}"
    );
    let mut z = involve_viewer::npz::Npz::open(&out.join("tendon.npz")).unwrap();
    let ts = z.array("t").unwrap().to_f64().unwrap();
    assert_eq!(ts.len(), 2001);
    for (f, t) in ts.iter().enumerate() {
        assert_eq!(*t, f as f64 / 100.0, "frame {f}");
    }
}

/// Rung J.8 (1.9.0): "Twisted segments" states the parallel-axis rule with
/// its bound (`involve_geom::twist::TWIST_PARALLEL`), the constant radius and
/// the drawn folds, the helix's pieces a turn
/// (`involve_geom::twist::TWIST_PER_TURN`), and its Proved-by names the four
/// twisted ladder cases (every case `tests/cases/twist_*`, read from the
/// folder) and both docs examples with their derivations.
#[test]
fn the_twisted_segments_section_states_its_rules() {
    let page = page();
    let text = prose(&page);
    let at = text
        .find("\n## Twisted segments\n")
        .expect("docs/model.md has its section \"Twisted segments\"");
    let rest = &text[at + 1..];
    let sec = &rest[..rest[3..].find("\n## ").map_or(rest.len(), |e| e + 3)];
    let flat = sec.split_whitespace().collect::<Vec<_>>().join(" ");
    let parallel = format!(
        "hinge more than {:e} rad off the axis is refused (65) naming the body and the angle",
        involve_geom::twist::TWIST_PARALLEL
    );
    let pieces = format!(
        "sampled {} pieces a turn",
        involve_geom::twist::TWIST_PER_TURN
    );
    for said in [
        "**The parallel-axis rule.**",
        parallel.as_str(),
        "**The radius is constant**",
        // rung K.9 (1.10.0): the folds fill each segment's own span (rung K.8 removed 1.9.0's
        // gathering at the first node's end), and the segment's pressure on its core
        "**draws its slack as folds** over the segment's own span",
        "**Its pressure on its core** (1.10.0)",
        "`N = T r theta^2 / P`",
        "`T_high <= e^(mu theta) T_low + mu N`",
        "The folds are a drawing",
        pieces.as_str(),
    ] {
        assert!(
            flat.contains(said),
            "docs/model.md's \"Twisted segments\" does not say {said:?}"
        );
    }
    let proved = &flat[flat.find("Proved by:").expect("its Proved by")..];
    let mut cases: Vec<String> = std::fs::read_dir(root().join("tests/cases"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.starts_with("twist_"))
        .collect();
    cases.sort();
    assert_eq!(cases.len(), 4, "the four twisted ladder cases: {cases:?}");
    for name in cases.iter().map(|c| format!("`tests/cases/{c}/`")).chain(
        [
            "`every_ladder_case_holds`",
            "`docs/examples/11-twisted-string/claims.json`",
            "`the_twisted_strings_lift_and_torque_are_derived_from_its_scene`",
            "`docs/examples/12-sheath/claims.json`",
            "`the_sheaths_slack_window_is_derived_from_its_scene`",
        ]
        .map(String::from),
    ) {
        assert!(
            proved.contains(&name),
            "docs/model.md's \"Twisted segments\" does not name {name} in its Proved by"
        );
    }
    println!(
        "Twisted segments: the parallel-axis rule at {:e} rad, the constant radius, the drawn \
         folds, {} pieces a turn; Proved by names {cases:?} and both examples",
        involve_geom::twist::TWIST_PARALLEL,
        involve_geom::twist::TWIST_PER_TURN
    );
}

/// Rung K.9 (1.10.0): "Runners" states the runner's unknowns, its normal
/// force and its two friction rows, and its Proved-by names the three
/// sleeve ladder cases (every case `tests/cases/sleeve_*`, read from the
/// folder), K.3's unit tests of the runner's arithmetic, and the docs
/// example with its derivation.
#[test]
fn the_runners_section_states_its_rules() {
    let page = page();
    let text = prose(&page);
    let at = text
        .find("\n## Runners\n")
        .expect("docs/model.md has its section \"Runners\"");
    let rest = &text[at + 1..];
    let sec = &rest[..rest[3..].find("\n## ").map_or(rest.len(), |e| e + 3)];
    let flat = sec.split_whitespace().collect::<Vec<_>>().join(" ");
    for said in [
        "**It is a material point of the fabric.**",
        "it has no `s`",
        "**Its normal force**",
        "`N_k = T_k r theta_k^2 / (2 P_k) + T_k+1 r theta_k+1^2 / (2 P_k+1)`",
        "**Its friction.**",
        "at most `mu N_k`",
        "**The runner count is a resolution.**",
        // rung K.9, the owner's ruling (a): the slips' booking, the rows' work
        "booked as the energy record's `node` at the work its two rows do",
        "the same on the arc `r |dpsi|`",
    ] {
        assert!(
            flat.contains(said),
            "docs/model.md's \"Runners\" does not say {said:?}"
        );
    }
    let proved = &flat[flat.find("Proved by:").expect("its Proved by")..];
    let mut cases: Vec<String> = std::fs::read_dir(root().join("tests/cases"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.starts_with("sleeve_"))
        .collect();
    cases.sort();
    assert_eq!(cases.len(), 3, "the three sleeve ladder cases: {cases:?}");
    for name in cases.iter().map(|c| format!("`tests/cases/{c}/`")).chain(
        [
            "`every_ladder_case_holds`",
            "`a_runners_normal_force_and_turn_are_its_half_segments_pressure`",
            "`the_runners_sum_approaches_the_capstan_integral_as_one_over_m_squared`",
            "`the_runners_jacobian_blocks_are_their_rows_central_difference`",
            "`a_runner_stops_at_its_tracks_end_and_the_end_carries_the_rest`",
            "`a_runners_slips_are_booked_at_their_rows_work_its_angles_too`",
            "`the_energy_balance_holds_on_every_docs_example`",
            "`docs/examples/13-sheath-core/claims.json`",
            "`the_sheath_cores_pressure_bunch_and_runner_count_are_derived_from_its_scene`",
        ]
        .map(String::from),
    ) {
        assert!(
            proved.contains(&name),
            "docs/model.md's \"Runners\" does not name {name} in its Proved by"
        );
    }
    println!("Runners: its rules stated; Proved by names {cases:?}, K.3's tests and the example");
}

/// `docs/model.md`'s section `title`, its heading to the next, flattened.
fn section(text: &str, title: &str) -> String {
    let at = text
        .find(&format!("\n## {title}\n"))
        .unwrap_or_else(|| panic!("docs/model.md has its section {title:?}"));
    let rest = &text[at + 1..];
    let sec = &rest[..rest[3..].find("\n## ").map_or(rest.len(), |e| e + 3)];
    sec.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Rung U.8 (1.12.0): "Couplings" states the law, the band, the loss
/// booked in `slide`, self-locking as the bound's consequence, the chain
/// rule, the held train's indeterminacy and what is refused, and its
/// Proved-by names the coupling ladder cases (every live case
/// `tests/cases/coupling_*`, read from the folder), U.3's and U.4's unit
/// tests of the rows, AF.4's catch tests (rung AF.4, 1.21.1: a catch books
/// the mesh's slip, with its load on b or behind it, the step after it the
/// power's share), the event's and the design check's tests and the docs
/// example with its derivation; "The energy balance" says `slide` holds the
/// mesh's loss.
#[test]
fn the_couplings_section_states_its_rules() {
    let page = page();
    let text = prose(&page);
    let flat = section(text, "Couplings");
    for said in [
        "**The law.** The coupling holds `q_b - ratio q_a = d`, with `d` within the band \
         `[-backlash / 2, backlash / 2]`, centred where the coupling is laid",
        "**The band.** The coupling is one row of the step",
        "Inside the band the row is open: `lam` is zero and `d` moves freely",
        "At a backlash of zero the row is the equality `d = 0` at every step",
        "**The loss, in `slide`.**",
        "its bound `c |ratio lam|` with `c = 1 / eta - 1`",
        "`body_a` receives `2 - 1 / eta` of `body_b`'s power",
        "The loss's work is booked in the energy record's `slide`",
        // rung AF.4 (1.21.1's item 3): a catch books the mesh's slip, not the catch's energy
        "A catch books the mesh's slip, not the catch's energy (since 1.21.1)",
        "the step after a catch books `(1 / eta - 1)` times the power the mesh passes times the step",
        // AF.4 attempt 2: the impulse taken out is the whole mechanism's, not b's alone
        "so a wheel behind `body_b` adds its inertia as `body_b`'s own does",
        "times the move after the teeth met",
        // AF.4 attempt 3: the loss's own share of the impulse where it rides on body_a
        "so the impulse taken out has the loss's own in it, and a heavy crank's catch books no jump either",
        "**Self-locking is a consequence, not a flag.**",
        "**The chain rule.**",
        "`T_out = T_in eta_1 eta_2 / |ratio_1 ratio_2|`",
        "**A held train is statically indeterminate.**",
        "a stage's own `coupling_force` is one admissible split; the totals (the output torque, \
         the speed, the loss) are determinate",
        "**What is refused.**",
    ] {
        assert!(
            flat.contains(said),
            "docs/model.md's \"Couplings\" does not say {said:?}"
        );
    }
    let proved = &flat[flat.find("Proved by:").expect("its Proved by")..];
    let mut cases: Vec<String> = std::fs::read_dir(root().join("tests/cases"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.starts_with("coupling_"))
        .collect();
    cases.sort();
    // (rung AF.1) the seven of rung U.1 until 1.21.1's catch case, on RED, joined them: the live
    // ones, each named, as many as the page names
    let cases = live_family(
        cases,
        proved,
        |c| format!("`tests/cases/{c}/`"),
        Some("`tests/cases/coupling_"),
        "the coupling ladder cases",
    );
    for name in cases.iter().map(|c| format!("`tests/cases/{c}/`")).chain(
        [
            "`every_ladder_case_holds`",
            // U.3: the band's row
            "`a_coupling_at_backlash_zero_is_the_equality_and_takes_no_least_norm_direction`",
            "`a_couplings_jacobian_blocks_are_their_rows_central_difference_in_each_piece`",
            "`a_coupling_rack_written_slide_first_is_the_same_mesh`",
            "`a_couplings_row_is_in_the_rescues_sig_and_fixed_reach`",
            // U.4: the loss row
            "`a_couplings_loss_rows_bound_is_c_times_the_ratio_times_lc_and_its_lc_column_its_central_difference`",
            "`a_lossy_coupling_back_drives_at_two_less_one_over_eta_and_drives_at_eta`",
            "`a_coupling_of_efficiency_at_most_one_half_holds_a_still`",
            "`a_couplings_loss_rides_on_bs_coordinate_scaled_by_one_over_the_ratio_where_a_is_given`",
            "`a_held_two_stage_coupling_train_is_held_by_the_stage_nearest_the_load`",
            // AF.4: the catch books the mesh's slip
            "`a_catch_books_the_meshs_slip_at_every_step_and_no_jump`",
            "`a_catch_with_its_load_behind_a_train_books_the_meshs_slip_and_no_jump`",
            "`a_catch_books_the_cranks_move_after_the_teeth_meet_not_its_approach`",
            "`a_catch_on_a_heavy_crank_books_no_more_than_the_steady_step`",
            "`a_catch_at_efficiency_one_books_no_mesh_loss`",
            // the energy walk, the event, the design check
            "`the_energy_balance_holds_on_every_ladder_case`",
            "`the_energy_balance_holds_on_every_docs_example`",
            "`coupling_band_is_one_event_a_reversal_and_none_at_backlash_zero`",
            "`a_coupling_band_crossing_is_one_event_row`",
            "`a_rack_not_across_its_pinion_is_refused_by_the_coupling_class`",
            "`a_self_locking_mesh_driven_from_its_b_side_is_warned_by_the_coupling_class`",
            // the example
            "`docs/examples/14-gearbox/claims.json`",
            "`the_gearboxs_operating_point_is_derived_from_its_scene`",
        ]
        .map(String::from),
    ) {
        assert!(
            proved.contains(&name),
            "docs/model.md's \"Couplings\" does not name {name} in its Proved by"
        );
    }
    let energy = section(text, "The energy balance");
    assert!(
        energy.contains("`slide` (lost to joint friction and to a coupling's mesh"),
        "docs/model.md's \"The energy balance\" does not say `slide` holds the mesh's loss"
    );
    // rung Y.4: and a contact's friction (Y.0's section 11), proved by its booking's test
    assert!(
        energy.contains("to a contact's friction")
            && energy.contains("`a_contacts_friction_is_booked_as_slide`"),
        "docs/model.md's \"The energy balance\" does not say `slide` holds a contact's friction"
    );
    println!(
        "Couplings: its rules stated; Proved by names {cases:?}, U.3's and U.4's tests, the \
         event, the design check and the example; the energy balance books the mesh in slide"
    );
}

/// Rung W.8 (1.13.0): "Closed loops" states the law (a pin's two rows, a
/// slot's one, the multipliers the reactions), that the loop is closed by
/// force with each body on its own chain, that a pin does no work, the
/// rank and singular poses and what is refused, and its Proved-by names the
/// five loop ladder cases (every case whose scene has a pin or a slot, read
/// from the folder), W.3's unit tests of the rows and the start's
/// refusals, W.5's design check tests, the energy walk and the docs example
/// with its derivation; "Parents and chains" ends, before its proofs, with
/// the paragraph that a loop is closed by a pin's force and each body keeps
/// one parent.
#[test]
fn the_closed_loops_section_states_its_rules() {
    let page = page();
    let text = prose(&page);
    let flat = section(text, "Closed loops");
    for said in [
        "**The law.** A pin holds the two points together in the plane normal to its axis n: two \
         rows `t_j . (x_a - x_b) = 0`",
        "one row `m . (x_a - x_l) = 0`",
        "Each row's multiplier is the reaction",
        "**Closed by force.**",
        "each keeps its one coordinate on its own chain, the chain's inertia is unchanged, and \
         the loop is closed by the pin's force alone",
        "the joint that is cut is the maker's, the pin they declare, never one the program picks",
        "**A pin does no work.**",
        "**Rank and singular poses.**",
        "a redundant pin): refused with the pair named",
        "`loop_singular` event, once a spell",
        "**What is refused.**",
        "the reader never moves a body to close a pin",
        "**What a run writes.**",
    ] {
        assert!(
            flat.contains(said),
            "docs/model.md's \"Closed loops\" does not say {said:?}"
        );
    }
    let proved = &flat[flat.find("Proved by:").expect("its Proved by")..];
    let ladders = root().join("tests/cases");
    let mut cases: Vec<String> = std::fs::read_dir(&ladders)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| {
            std::fs::read_to_string(ladders.join(n).join("scene.json"))
                .is_ok_and(|s| s.contains("\"pins\"") || s.contains("\"slots\""))
        })
        .collect();
    cases.sort();
    // (rung AF.1) the five of rung W.1 until 1.21.1's dragged four-bar, on RED, joined them: the
    // live ones, each named (their names share no prefix, so the count is the folders'); rung
    // AF.6 held its drag and it is live, six named
    let cases = live_family(
        cases,
        proved,
        |c| format!("`tests/cases/{c}/`"),
        None,
        "the loop ladder cases",
    );
    for name in cases.iter().map(|c| format!("`tests/cases/{c}/`")).chain(
        [
            "`every_ladder_case_holds`",
            // W.3: the rows and the start's refusals
            "`a_pins_and_a_slots_jacobian_blocks_are_their_rows_central_difference`",
            "`a_planar_pins_third_row_is_zero_at_every_pose`",
            "`the_linkage_builds_with_its_pin_and_its_slot`",
            "`a_redundant_pin_is_refused_naming_the_pair`",
            "`a_change_point_at_rest_is_refused`",
            "`a_spatial_loop_is_refused_naming_the_later_batch`",
            "`a_mu_on_a_looped_joint_is_refused_and_its_drag_taken`",
            "`a_slot_whose_axis_is_along_its_line_is_refused`",
            "`the_crank_sliders_pin_reaction_converges_at_first_order_through_two_turns`",
            // the energy walk: a pin does no work
            "`the_energy_balance_holds_on_every_ladder_case`",
            "`the_energy_balance_holds_on_every_docs_example`",
            // W.5: the design check
            "`each_ladder_loop_closes_to_its_closed_form_at_every_pose`",
            "`a_pin_the_drives_leave_open_is_refused_at_the_first_pose_past_eps_p`",
            "`the_toggle_draws_singular_at_its_toggle_and_none_before_it`",
            // the example
            "`docs/examples/15-linkage/claims.json`",
            "`the_linkages_sweep_and_peak_reaction_are_derived_from_its_scene`",
        ]
        .map(String::from),
    ) {
        assert!(
            proved.contains(&name),
            "docs/model.md's \"Closed loops\" does not name {name} in its Proved by"
        );
    }
    // "Parents and chains": its last paragraph before its proofs
    let parents = section(text, "Parents and chains");
    let body = &parents[..parents.find("Proved by:").expect("its Proved by")];
    assert!(
        body.trim_end().ends_with(
            "and gives no body a second parent, so the chain's inertia above is each body's on \
             its own chain, loop or no loop (\"Closed loops\")."
        ) && body.contains("the loop is closed by a pin's force"),
        "docs/model.md's \"Parents and chains\" does not end with the loop closed by a pin's \
         force, each body keeping one parent"
    );
    println!(
        "Closed loops: its rules stated; Proved by names {cases:?}, W.3's and W.5's tests, the \
         energy walk and the example; Parents and chains ends with the pin's force"
    );
}

/// Rung AF.6 (1.21.1's item 5, issue 0009): a drag on a joint whose rate
/// a closed loop fixes is the slip's at that rate, never a stick.  "Closed
/// loops" says it in its own paragraph and "Friction at a joint" beside the
/// given coordinate's, each naming the case and the solver's three tests in
/// its Proved by (`docs_model`'s every-name walk holds that each exists).
#[test]
fn a_drag_inside_a_loop_is_stated_and_proved() {
    let page = page();
    let text = prose(&page);
    let proofs = [
        "fourbar_drag",
        "`a_drag_inside_a_driven_loop_slips_at_the_loops_rate_through_a_reversal`",
        "`a_rate_a_loop_fixes_is_determined_and_a_free_loops_is_not`",
        // the free loop's stick in a run (rung AF.8, AF.6's verifier's note 7)
        "`a_drag_inside_an_undriven_loop_holds_it_against_a_weak_motor`",
    ];
    for (title, words) in [
        (
            "Closed loops",
            [
                "**A drag inside a loop (1.21.1).**",
                "is the slip's at that rate, never a stick",
                "A joint the loop leaves a motion of its own keeps its stick.",
            ],
        ),
        (
            "Friction at a joint",
            [
                "A joint inside a closed loop whose rate the loop fixes",
                "The loop's angles are the drag-free linkage's",
                "keeps its stick: it can hold",
            ],
        ),
    ] {
        let flat = section(text, title);
        for w in words {
            assert!(
                flat.contains(w),
                "docs/model.md's {title:?} does not say {w:?}"
            );
        }
        let proved = &flat[flat.find("Proved by:").expect("its Proved by")..];
        for p in proofs {
            assert!(
                proved.contains(p),
                "docs/model.md's {title:?} does not name {p} among its proofs"
            );
        }
    }
}

/// Rung Y.9 (1.15.0): "Contacts" states the four pairs, the gap found at
/// every evaluation and met at a face's border beyond its extent, the
/// normal force as the stop's row, the friction's two rows in a frame fixed
/// in body a held within `mu lam` (the box and its limit), what it does not
/// do and what it writes; its Proved-by names every contact ladder case
/// (`tests/cases/contact_*`, read from the folder), rung Y.3's and Y.4's
/// unit tests and the docs example with its derivation; and "Stops" says
/// that a stop is a frictionless point-on-face contact and stays a stop,
/// proved by the twin's test.
#[test]
fn the_contacts_section_states_its_rules() {
    let page = page();
    let text = prose(&page);
    let flat = section(text, "Contacts");
    for said in [
        "Contact is declared, not found",
        "a point on a face: `guide_a` a `face`, standing for its `point`",
        "a cylinder on a face",
        "a cylinder in a bore",
        "an edge on a face",
        "any other is refused by name",
        "found on the two patches in closed form at every evaluation of the step, not frozen \
         where the step began",
        "Beyond a face's extent the face is met at its border",
        "so a face is never met from behind",
        "**The normal force.** One row a contact, the stop's: `min(g - g_ref, gam lam) = 0`",
        "in a frame fixed in body a",
        "Each row's force is held within `mu lam`, on the same step's `lam`",
        "else the friction table's for the two bodies' materials",
        "a box rather than Coulomb's circle",
        "the square root of two times `mu lam`: a known limit",
        "is booked in the energy record's `slide`",
        "It takes no energy back",
        "the step takes the least-norm one",
        "`contact_normal` (N), `contact_friction` (N, the friction on body a as a world vector), \
         `contact_gap` (m) and `contact_point` (m",
    ] {
        assert!(
            flat.contains(said),
            "docs/model.md's \"Contacts\" does not say {said:?}"
        );
    }
    let proved = &flat[flat.find("Proved by:").expect("its Proved by")..];
    let mut cases: Vec<String> = std::fs::read_dir(root().join("tests/cases"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.starts_with("contact_"))
        .collect();
    cases.sort();
    assert!(
        cases.len() >= 6,
        "the contact ladder cases, the batch's six and the journal: {cases:?}"
    );
    for name in cases.iter().map(|c| format!("`tests/cases/{c}/`")).chain(
        [
            "`every_ladder_case_holds`",
            // rung Y.3: the four pairs' gaps, points and rows
            "`a_point_on_a_face_reads_the_plane_inside_and_the_border_beyond`",
            "`a_cylinder_on_a_face_is_y0s_worked_number_and_the_brute_forces`",
            "`a_cylinders_range_clamps`",
            "`a_cylinder_in_a_bore_is_y0s_worked_number`",
            "`an_edge_on_a_face_is_y0s_worked_number_and_the_brute_forces`",
            "`a_point_on_a_faces_gap_and_row_are_its_closed_form_and_central_difference`",
            "`a_cylinder_on_a_faces_gap_and_row_are_its_closed_form_and_central_difference`",
            "`a_cylinder_in_a_bores_gap_and_row_are_its_closed_form_and_central_difference`",
            "`an_edge_on_a_faces_gap_and_row_are_its_closed_form_and_central_difference`",
            "`a_point_on_a_face_with_mu_0_is_the_stop`",
            "`a_pin_its_joint_would_tilt_is_refused_by_name`",
            // rung Y.4: the friction rows
            "`the_friction_rows_blocks_are_their_central_difference`",
            "`a_planar_pairs_out_of_plane_row_is_null`",
            "`a_contacts_mu_is_its_own_or_the_tables`",
            "`a_contacts_friction_is_booked_as_slide`",
            "`the_contact_cases_record`",
            "`a_contact_adds_its_arrays`",
            // rung Y.9: the example
            "`docs/examples/17-latch/claims.json`",
            "`the_latchs_hold_release_and_open_lid_are_derived_from_its_scene`",
        ]
        .map(String::from),
    ) {
        assert!(
            proved.contains(&name),
            "docs/model.md's \"Contacts\" does not name {name} in its Proved by"
        );
    }
    let stops = section(text, "Stops");
    for said in [
        "A stop is a contact without friction, and stays a stop.",
        "with a `mu` of zero it runs as the stop does, frame for frame \
         (`a_point_on_a_face_with_mu_0_is_the_stop`)",
        "no stop is read as a contact",
    ] {
        assert!(
            stops.contains(said),
            "docs/model.md's \"Stops\" does not say {said:?}"
        );
    }
    let stops_proved = &stops[stops.find("Proved by:").expect("its Proved by")..];
    assert!(
        stops_proved.contains("`a_point_on_a_face_with_mu_0_is_the_stop`"),
        "\"Stops\" names the twin's test in its Proved by"
    );
    println!(
        "Contacts: its rules stated; Proved by names {cases:?}, Y.3's and Y.4's tests and the \
         example; Stops: the frictionless twin"
    );
}

/// "Laws between joints" (rung Z.8, 1.16.0's item 6) states the law's
/// rules as the model runs them, and its Proved by names the ladder's law
/// cases (read from the folders: every case whose scene gives
/// `laws`), rung Z.2's reader, Z.3's and Z.4's unit tests and the
/// example; "The energy balance" names a law's friction and its landings.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the section's rules and its proofs, one list each, in the page's order"
)]
fn the_laws_section_states_its_rules() {
    let page = page();
    let text = prose(&page);
    let flat = section(text, "Laws between joints");
    for said in [
        "a one-sided relation between two bodies' joint coordinates, given as a table",
        "The table is the part: its shape is not read from a mesh or met by one",
        "natural, with no curvature at its ends, without a `period`, and periodic with one",
        "A spline's f'' is linear between rows, so its extremes are at rows",
        "Past the ends of a table without a period, its end piece's line goes on",
        "q_a is wrapped into the span to its own double",
        "A tooth's face is rows of finite slope, not a drop",
        "the gap `g = s (q_b - f(q_a))` is held at or above zero by one row, the stop's: \
         `min(g - g_ref, gam lam) = 0`",
        "`s lam` on b's",
        "`-s f'(q_a) lam` on a's",
        "Without friction it does no work",
        "The law holds it there with two rows, one each face's line, each with its own \
         multiplier",
        "at the halvings' floor the run stops naming the law",
        "is split at the crest",
        "`w* = sqrt(F / (m |f''|))`",
        "the landing stops the follower's motion into the table as a stop's catch does",
        "the contact's normal force is `lam |t| / |e x u|`",
        "held within `mu` times that normal force on the same step's `lam`",
        "a `mu` without a `point` is refused",
        "Seated at a tooth's foot, the two faces lock the pair and the friction carries nothing",
        "The friction's work is booked in the energy record's `slide`",
        "`90 deg - atan(mu)`",
        "A law is one-sided: a grooved cam or a desmodromic follower, held both ways, is two \
         laws, one each `sense`",
        "A cam's or a wheel's shape is not built from its table",
        "It takes no energy back at a landing",
        "`law_force` (b's unit), `law_reaction` (a's), `law_gap` (b's), `law_opens` and \
         `law_closes`",
        "`law_friction` (N)",
    ] {
        assert!(
            flat.contains(said),
            "docs/model.md's \"Laws between joints\" does not say {said:?}"
        );
    }
    let proved = &flat[flat.find("Proved by:").expect("its Proved by")..];
    let mut cases: Vec<String> = std::fs::read_dir(root().join("tests/cases"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            std::fs::read_to_string(p.join("scene.json"))
                .ok()
                .and_then(|t| loads(&t).ok())
                // (rung AN.6) a version 19 case: `laws` a top-level section
                .is_some_and(|d| d.get("laws").is_some())
        })
        .map(|p| p.file_name().unwrap().to_str().unwrap().to_string())
        .collect();
    cases.sort();
    for five in [
        "cam_lift",
        "cam_liftoff",
        "ratchet_hold",
        "ratchet_clicks",
        "law_wedge",
    ] {
        assert!(
            cases.iter().any(|c| c == five),
            "the law's five ladder cases: {five} among {cases:?}"
        );
    }
    for name in cases.iter().map(|c| format!("`tests/cases/{c}/`")).chain(
        [
            "`every_ladder_case_holds`",
            "`the_energy_balance_holds_on_every_ladder_case`",
            // rung Z.2: the reader
            "`a_law_is_refused_by_name`",
            "`the_cam_and_the_ratchet_pass_with_their_laws_read`",
            // rung Z.3: the frictionless law in the step
            "`a_laws_jacobian_rows_are_their_central_difference_on_a_line_and_a_spline`",
            "`a_splines_f_prime_and_f_second_are_continuous_at_every_knot_and_the_seam`",
            "`a_step_carrying_q_a_across_a_knot_lands_on_it_with_the_piece_in_sig`",
            "`a_law_run_writes_its_force_and_reaction_named_by_the_meta`",
            // rung Z.4: the gap, the spells and the friction
            "`a_laws_friction_box_jacobian_is_its_central_difference_in_stick_and_slip`",
            "`a_laws_friction_with_one_coordinate_free_is_its_kinematic_slip_and_its_central_difference`",
            "`a_law_with_friction_in_a_valley_holds_its_friction_open`",
            "`a_laws_friction_reads_its_slip_from_the_engaged_rows_line`",
            "`a_laws_friction_is_at_most_mu_kappa_times_its_multiplier_as_written`",
            "`a_law_builds_and_its_friction_needs_a_normal_at_its_point`",
            "`a_periodic_line_moves_with_each_double_of_q_a`",
            "`a_tables_knots_are_its_rows_and_none_past_its_ends`",
            "`a_wheel_past_whole_teeth_at_the_halvings_floor_stops_naming_the_law`",
            "`a_law_le_without_force_writes_plus_zero`",
            "`law_open_and_close_are_one_event_a_spell_at_the_step`",
            "`a_pawls_clicks_are_law_closes_each_on_the_next_tooth`",
            // rung Z.8: the example
            "`docs/examples/18-cam/claims.json`",
            "`the_cams_lift_lift_off_speed_and_hold_are_derived_from_its_scene`",
        ]
        .map(String::from),
    ) {
        assert!(
            proved.contains(&name),
            "docs/model.md's \"Laws between joints\" does not name {name} in its Proved by"
        );
    }
    let energy = section(text, "The energy balance");
    for said in [
        "since 1.16.0 to a law's",
        "each law's `law_friction`",
        "a law's follower landing on its table, a pawl's click, is such a catch",
    ] {
        assert!(
            energy.contains(said),
            "docs/model.md's \"The energy balance\" does not say {said:?}"
        );
    }
    println!(
        "Laws between joints: its rules stated; Proved by names {cases:?}, Z.2's, Z.3's and \
         Z.4's tests and the example; The energy balance: a law's friction and its landings"
    );
}

/// Rung AA.8 (1.17.0): the joints' reactions on the page.  "Parents and
/// chains" takes a chained joint's `mu` (its normal force the joint's
/// reaction, a step late) and says what stays refused, with no refusal of
/// the `mu` itself; "Friction at a joint" gives the pin's radial term;
/// "The output quantities" has its "Reactions" paragraph (the arrays, the
/// backward pass from backward Euler's momentum differences, the statics
/// at the first frame, the radial load, the omitted elements); "The design
/// check" has `pin_load`.  Each of the four names, in its Proved-by, the
/// ladder's reaction cases (every `tests/cases/` scene that has a chain
/// or a joint's pin and is one of the batch's, read from the folders),
/// AA.3's, AA.4's and AA.5's unit tests and `docs/examples/19-arm`.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the four sections' words and the one list of proofs they share, in the page's order"
)]
fn the_reactions_sections_state_their_rules_and_name_their_proofs() {
    let page = page();
    let text = prose(&page);
    let said = [
        (
            "Parents and chains",
            vec![
                "A friction coefficient on a joint in a chain is taken since 1.17.0",
                "Its normal force is the joint's reaction",
                "It is read from the last accepted step",
                "What a chain may still not have:",
                "\"Reactions\" under \"The output quantities\"",
                // rung AJ.3 (GitHub #16, #31 item 2): a joint on the world that carries a body
                "A joint is in a chain when it has a parent or carries a body",
            ],
        ),
        (
            "Friction at a joint",
            vec![
                "`mu` x `pin_radius` x the reaction across its axis",
                "`mu` x `radius` x the reaction along it",
                "`drag` + `mu` x the reaction across its axis",
                // AA.8 attempt 2 (its verifier's defect 1): a hold by the pin's friction
                // alone is refused only near level; its gain carries the centre's sin(theta)
                "the hold takes `mu` x `pin_radius` at least `d sin(theta)`",
                "the gain is then at least `M d^2 sin(theta) / I_a`",
                "Near hanging the hold is light, its gain small, and it runs.",
                // rung AJ.3 (GitHub #16, #31 item 2): a carrying world joint reads its
                // reaction, and the refusal's scope is the subtree the joint carries
                "A joint on the world that carries a body is in a chain",
                "some of the bodies it acts on are in the subtree the joint carries",
                "neither is refused",
            ],
        ),
        (
            "The output quantities",
            vec![
                "**Reactions (1.17.0).**",
                "`reaction_force` (N) and `reaction_moment` (N m)",
                "`meta.reactions` names the bodies",
                "a run with neither writes neither",
                "the backward pass of the recursive Newton-Euler method",
                "so no second derivative is taken",
                "they are the statics at the scene's pose",
                "a hinge's pin's radial load, the force's part across its axis",
                "`meta.reaction_omits`",
            ],
        ),
        (
            "The design check",
            vec!["- `pin_load`: each joint whose `joints[]` entry gives a `pin`"],
        ),
    ];
    let proofs = [
        "`every_ladder_case_holds`",
        "`tests/cases/chain_reactions`",
        "`tests/cases/world_reactions`",
        "`tests/cases/chain_pendulum`",
        "`tests/cases/pin_friction`",
        // rung AA.3: the recursion and its arrays
        "`a_chained_joints_reaction_along_its_free_direction_is_its_drive_and_friction`",
        "`the_lays_reactions_are_the_statics_at_the_scenes_pose`",
        "`a_scene_without_a_chain_or_a_pin_computes_no_reaction`",
        "`a_chained_run_writes_its_joints_reactions_named_by_the_meta`",
        // rung AA.4: the friction that reads them
        "`the_lagged_pin_bound_keeps_the_pendulums_decay_and_its_steps`",
        "`the_lags_gain_is_the_carried_bodies_mu_r_p_m_c_over_i`",
        "`a_pins_friction_the_reaction_cannot_give_is_refused_by_name`",
        // rung AA.5: the design check's pin load
        "`the_quasi_static_reactions_are_the_carried_weights_and_loads`",
        "`a_slides_pin_load_is_the_part_across_its_travel`",
        // rung AA.8: the example
        "`docs/examples/19-arm/claims.json`",
    ];
    // the batch's ladder cases with a joint's pin, read from the folders: each is named
    let pinned: Vec<String> = std::fs::read_dir(root().join("tests/cases"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            std::fs::read_to_string(p.join("scene.json"))
                .ok()
                .and_then(|t| loads(&t).ok())
                // (rung AN.6) a version 19 case: `joints` a top-level section
                .and_then(|d| d.get("joints").cloned())
                .is_some_and(|js| match js {
                    Json::Array(xs) => xs
                        .iter()
                        .any(|j| j.get("pin").is_some() || j.get("pin_radius").is_some()),
                    _ => false,
                })
        })
        .map(|p| format!("`tests/cases/{}`", p.file_name().unwrap().to_str().unwrap()))
        .collect();
    assert!(!pinned.is_empty(), "the ladder's pinned cases");
    for (title, words) in &said {
        let flat = section(text, title);
        for w in words {
            assert!(
                flat.contains(w),
                "docs/model.md's {title:?} does not say {w:?}"
            );
        }
        let proved = &flat[flat.find("Proved by:").expect("its Proved by")..];
        for p in proofs
            .iter()
            .map(ToString::to_string)
            .chain(pinned.iter().cloned())
        {
            assert!(
                proved.contains(&p),
                "docs/model.md's {title:?} does not name {p} among its proofs"
            );
        }
    }
    // rung AJ.3 (GitHub #16): the two sections that state the refusal's scope name its proofs
    for title in ["Parents and chains", "Friction at a joint"] {
        let flat = section(text, title);
        let proved = &flat[flat.find("Proved by:").expect("its Proved by")..];
        for p in [
            "`a_reaction_read_mu_is_refused_only_across_its_joints_subtree`",
            "`exit_65_a_reaction_read_mu_only_beside_an_element_across_its_joint`",
        ] {
            assert!(
                proved.contains(p),
                "docs/model.md's {title:?} does not name {p} among its proofs"
            );
        }
    }
    // the stiff elbow's refusal is not stated for every pose (AA.8 attempt 2): a centre near
    // hanging is held by the pin's friction alone at a gain under solver.pin_lag_gain
    let friction = section(text, "Friction at a joint");
    assert!(
        !friction.contains("cannot be held against its carried weight's moment"),
        "\"Friction at a joint\" refuses every hold by the pin's friction, near hanging too"
    );
    // the refusal paragraph is gone: no sentence refuses a chained joint's mu itself
    let chains = section(text, "Parents and chains");
    for gone in [
        "A friction coefficient on a joint in a chain is refused",
        "chain_mu",
    ] {
        assert!(
            !chains.contains(gone),
            "\"Parents and chains\" still says {gone:?}"
        );
    }
}

/// Rung AJ.11 (1.23.1, GitHub #27): "Friction at a joint" says what a world
/// slide's normal force and a thread's N count, a contact's push among them
/// (its normal of the step before, not its friction, and none at the first
/// step), what they leave out, and names the pair's proofs.
#[test]
fn the_friction_section_counts_a_contacts_push() {
    let page = page();
    let text = prose(&page);
    let flat = section(text, "Friction at a joint");
    for said in [
        "its cords' pull, its springs' and force laws' push, its weight, its loads and each \
         contact's push on it (not a stop's force, nor a coupling's, a loop's or a law's)",
        "**A contact's push (1.23.1).**",
        "It is the contact's normal force of the step before",
        "Its own friction (a contact with a `mu`) is not counted, only its normal force.",
        "At the first step the step before is the lay, which solves no contact",
        "The axial force and the torque are those of the screw's cords, springs, force laws, \
         joint spring, weight and loads, and (since 1.23.1) each contact's push on it",
        "A stop's, a coupling's, a loop's or a law's force is not counted.",
    ] {
        assert!(
            flat.contains(said),
            "docs/model.md's \"Friction at a joint\" does not say {said:?}"
        );
    }
    let proved = &flat[flat.find("Proved by:").expect("its Proved by")..];
    for p in [
        "`tests/cases/slide_pressed`",
        "`tests/cases/thread_pushed`",
        "`the_contact_pair_matches_its_bumper_twin_but_for_the_first_steps_slip`",
        "`a_contacts_push_of_the_step_before_is_in_a_slides_and_a_threads_bound`",
    ] {
        assert!(
            proved.contains(p),
            "docs/model.md's \"Friction at a joint\" does not name {p} among its proofs"
        );
    }
}

/// Rung AB.8 (1.18.0): the belt on the page.  "Cords" has the closed cord
/// (its route's segments, what is refused, the circle of `s`, the lay, no
/// creep stated as a limit, a belt's slip and an open cord's, since rung
/// AF.5 (1.21.1); what a slip can slide until then); "Nodes", under
/// "Friction at a node", the belt's slip (the held wrap's torque on its
/// pulley, the tight and slack sides at fixed centres and with a
/// tensioner, `route_slip`) and the toothed wrap.  Each names, in its
/// Proved-by, the ladder's belt cases (every `tests/cases/belt_*`, read
/// from the folder), AB.4's unit tests of the step and
/// `docs/examples/20-belt`.
#[test]
fn the_belts_sections_state_their_rules_and_name_their_proofs() {
    let page = page();
    let text = prose(&page);
    let said = [
        (
            "Cords",
            vec![
                "**A closed cord: a belt** (since 1.18.0).",
                "A closed route of n nodes has n segments",
                "the last from the last node back to the first",
                "Every node is an inner node",
                "`\"slack\": 0`",
                "a twisted belt, crossing itself, is refused by name (65)",
                "**The circle of `s`.**",
                "the segments' rest lengths sum to L whatever the nodes' places are",
                "**The lay.**",
                "**No creep.**",
                "The model has none of it",
                "**A belt's slip.**",
                "a slip moves no rest length from one span to the other",
                "**An open cord's slip** is not handled so (a known limit)",
            ],
        ),
        (
            "Nodes",
            vec![
                "**A belt's slip** (since 1.18.0).",
                "a held wrap gives its hinge `(T_out - T_in) r`",
                "`2 T0 (e - 1) / (e + 1)`",
                "`T_slack (e - 1)`",
                "raises `route_slip` there, once a spell",
                "An open cord's node that slides is the cord running over it and raises none",
                "**A toothed wrap.**",
                "the belt never slips there and no `route_slip` is raised",
                "a toothed wrap holds past any ratio",
            ],
        ),
    ];
    let mut proofs: Vec<String> = [
        "`every_ladder_case_holds`",
        // rung AB.4: the step's closed cord
        "`a_closed_cords_jacobian_blocks_are_their_rows_central_difference`",
        "`a_frictionless_belts_gauge_is_conditioned_by_the_node_drag`",
        "`a_held_wrap_on_a_hinge_gives_its_joint_the_tension_difference_times_r`",
        "`a_toothed_wrap_holds_past_its_capstan_limit`",
        // rung AF.5: a belt's slip keeps its spans' rest lengths; an open cord's, the limit
        "`a_belt_slipping_keeps_its_segments_rest_lengths`",
        "`an_open_cord_slipping_on_a_turning_wrap_runs_its_segment_out`",
        // rung AB.8: the example
        "`docs/examples/20-belt/claims.json`",
    ]
    .map(String::from)
    .to_vec();
    let mut belts: Vec<String> = std::fs::read_dir(root().join("tests/cases"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.starts_with("belt_"))
        .map(|n| format!("`tests/cases/{n}`"))
        .collect();
    belts.sort();
    // (rung AF.1) the three of rung AB.1 until 1.21.1's held belt, on RED, joined them: the live
    // ones, each named in each section's Proved by, as many as each names
    let names: Vec<String> = belts
        .iter()
        .map(|b| {
            b.trim_matches('`')
                .trim_start_matches("tests/cases/")
                .to_string()
        })
        .collect();
    for (title, _) in &said {
        let flat = section(text, title);
        let proved = &flat[flat.find("Proved by:").expect("its Proved by")..];
        live_family(
            names.clone(),
            proved,
            |c| format!("`tests/cases/{c}`"),
            Some("`tests/cases/belt_"),
            title,
        );
    }
    let red = red_cases();
    proofs.extend(
        belts
            .into_iter()
            .filter(|b| !red.iter().any(|r| *b == format!("`tests/cases/{r}`"))),
    );
    for (title, words) in &said {
        let flat = section(text, title);
        for w in words {
            assert!(
                flat.contains(w),
                "docs/model.md's {title:?} does not say {w:?}"
            );
        }
        let proved = &flat[flat.find("Proved by:").expect("its Proved by")..];
        for p in &proofs {
            assert!(
                proved.contains(p.as_str()),
                "docs/model.md's {title:?} does not name {p} among its proofs"
            );
        }
    }
}

/// Rung AC.10 (1.19.0): the joints of more than one coordinate on the page.
/// "Bodies and their joints" has the four kinds, each with its map, the
/// multiplicative update and why no pose is singular; "Parents and chains"
/// their inertia, a block a body with its coupling to the parent's.  Each
/// names, in its Proved-by, every ladder case with such a joint (read from
/// the folders: a body of kind `ball`, `cylindrical`, `universal` or `free`
/// in a scene with `tendons`), tests of each of rungs AC.3 to AC.6, and
/// `docs/examples/21-gimbal`.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the two sections' words and proofs, listed as the page writes them, then one walk"
)]
fn the_joints_of_more_than_one_coordinate_are_on_the_page_with_their_proofs() {
    let page = page();
    let text = prose(&page);
    let said = [
        (
            "Bodies and their joints",
            vec![
                "- `ball` (1.19.0): three coordinates, `rx`, `ry` and `rz`",
                "its rotation is `exp(phi) R0`",
                "- `cylindrical` (1.19.0): two coordinates, `turn` (rad) and `travel`",
                "the two motions commute",
                "- `universal` (1.19.0): two coordinates, `a` and `b`",
                "`rot(axis_a, a) rot(axis_b, b) R0`",
                "The order of the axes is the order of the turns.",
                "- `free`: since 1.19.0 the solver's too (the particle solver's before it)",
                "the rotation vector of its turn about its centre of mass",
                "**The multiplicative update, and why no pose is singular.**",
                "`exp(phi1) = exp(h w1) exp(phi0)`, so `phi1 = log(exp(h w1) exp(phi0))`",
                "never added to phi",
                "(gimbal lock)",
                "so it has no singular pose either",
                "a body of more than one coordinate's is an n x n block",
            ],
        ),
        (
            "Parents and chains",
            vec![
                "**A body of more than one coordinate in a chain (1.19.0).**",
                "`m c_i . c_j + s_i . I s_j`",
                "its coupling to each parent's coordinates sits beside it",
                "A one-coordinate chain's block is the single entry it always was",
                "A free body is on the world: one with a `parent` is refused (65).",
            ],
        ),
    ];
    let both = [
        "`every_ladder_case_holds`",
        "`docs/examples/21-gimbal/claims.json`",
        "`the_gimbals_level_tilt_and_holding_torque_are_derived_from_its_scene`",
    ];
    // a test of each rung, AC.3 (the maps) to AC.6 (friction), in each section
    let rungs: [(&str, &[&str]); 4] = [
        (
            "AC.3",
            &[
                "`a_balls_columns_are_its_poses_differences_through_jl`",
                "`a_one_coordinate_body_beside_a_new_kind_keeps_its_bits`",
            ],
        ),
        (
            "AC.4",
            &["`the_turns_momentum_rows_jacobian_is_its_central_difference_through_jl`"],
        ),
        (
            "AC.5",
            &[
                "`a_turn_moved_additively_misses_the_bound`",
                "`chain_inertia_kane_s_force_and_the_mass_matrix_on_every_kind`",
            ],
        ),
        (
            "AC.6",
            &["`a_ball_and_a_universal_hold_under_mu_r_m_g_and_turn_past_it`"],
        ),
    ];
    // the ladder's cases with such a joint, read from the folders
    let mut cases: Vec<String> = std::fs::read_dir(root().join("tests/cases"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            std::fs::read_to_string(p.join("scene.json"))
                .ok()
                .and_then(|t| loads(&t).ok())
                // (rung AN.6) every version 19 case is a tendon scene, the tendons section
                // the old layout's mark of one gone
                .is_some_and(|d| {
                    matches!(d.get("bodies"), Some(Json::Array(bs)) if bs.iter().any(|b| {
                        matches!(
                            b.get("kind").and_then(Json::as_str),
                            Some("ball" | "cylindrical" | "universal" | "free")
                        )
                    }))
                })
        })
        .map(|p| format!("`tests/cases/{}`", p.file_name().unwrap().to_str().unwrap()))
        .collect();
    cases.sort();
    for c in ["conical_pendulum", "gimbal", "dropped_part"] {
        assert!(
            cases.contains(&format!("`tests/cases/{c}`")),
            "the batch's case {c} has such a joint: {cases:?}"
        );
    }
    for (title, words) in &said {
        let flat = section(text, title);
        for w in words {
            assert!(
                flat.contains(w),
                "docs/model.md's {title:?} does not say {w:?}"
            );
        }
        let proved = &flat[flat.find("Proved by:").expect("its Proved by")..];
        for p in both
            .iter()
            .map(ToString::to_string)
            .chain(cases.iter().cloned())
        {
            assert!(
                proved.contains(&p),
                "docs/model.md's {title:?} does not name {p} among its proofs"
            );
        }
        for (rung, names) in &rungs {
            assert!(
                names.iter().any(|n| proved.contains(n)),
                "docs/model.md's {title:?} names no test of rung {rung} ({names:?})"
            );
        }
    }
    println!(
        "docs/model.md: the joints of more than one coordinate, their cases {cases:?} named in \
         both sections"
    );
}

/// Rung AD.8 (1.20.0's item 6): "Force laws" is the section after
/// "Springs" (the springs' siblings), states each kind's law, its lay, its
/// energy's account and what is refused, and its Proved by names every
/// ladder case whose scene gives `forces` and every docs example
/// that does (both read from the folders), each unit test of the laws and
/// of the events (every test of `crates/tendon/src/solver.rs`,
/// `crates/tendon/src/model.rs` and `crates/monitors/src/route.rs` whose
/// name says magnet, damper, bumper or force law, a spring's damper left
/// out, read from the sources), and the example's derivation: a law
/// tested and not named on the page fails here.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the section's rules and its proofs, one list each, then the walks that read them"
)]
fn the_force_laws_section_states_its_rules_and_names_its_proofs() {
    let page = page();
    let text = prose(&page);
    let springs = text.find("\n## Springs\n").expect("its Springs section");
    let next = springs
        + 1
        + text[springs + 1..]
            .find("\n## ")
            .expect("a section after Springs");
    assert!(
        text[next..].starts_with("\n## Force laws\n"),
        "docs/model.md's \"Force laws\" is the section after \"Springs\""
    );
    let flat = section(text, "Force laws");
    for said in [
        "Its closed form is `F0 (g0 / (g0 + g))^2`",
        "so its holding force at a seat is the law at the seat's gap",
        "its first gap zero, its forces never rising and its last force zero",
        "`F0 g0 L / (g0 + L)` on the closed form",
        "and P is U's slope, so the record books its pull's work exactly",
        "- `damper`: P = c dL/dt",
        "Its work over a step, c dL^2 / h, is in `damp` and never negative",
        "P = k (L - L0) + c dL/dt",
        "so it never pulls",
        "no multiplier, the step's Newton takes its slope, k + c / h while it presses",
        "with no `preload`, is refused at the lay (65)",
        "`force_law_force` (N, P above) and `force_law_length` (m, L: a magnet's gap)",
        "named by `meta.forces`",
    ] {
        assert!(
            flat.contains(said),
            "docs/model.md's \"Force laws\" does not say {said:?}"
        );
    }
    let proved = &flat[flat.find("Proved by:").expect("its Proved by")..];
    let forced = |dir: &str| -> Vec<String> {
        let mut out: Vec<String> = std::fs::read_dir(root().join(dir))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| {
                std::fs::read_to_string(p.join("scene.json"))
                    .ok()
                    .and_then(|t| loads(&t).ok())
                    // (rung AN.6) a version 19 case: `forces` a top-level section
                    .is_some_and(|d| d.get("forces").is_some())
            })
            .map(|p| p.file_name().unwrap().to_str().unwrap().to_string())
            .collect();
        out.sort();
        out
    };
    // (rung AM.2, 1.27.0) a force law's case gives no law: a maker's mechanism cut from an
    // exhibit (#33's wringer) carries a bumper beside the law it is about, and "Laws between
    // joints" names it
    // and (rung AM.8) no contact: #37's gripper seats its part on a bumper beside the two pads
    // it is about, and "Friction at a joint" names it
    let lawed_in = |dir: &str, c: &String| {
        std::fs::read_to_string(root().join(dir).join(c).join("scene.json"))
            .ok()
            .and_then(|t| loads(&t).ok())
            // (rung AN.6) `laws` and `contacts` top-level sections of a version 19 case
            .is_some_and(|d| d.get("laws").is_some() || d.get("contacts").is_some())
    };
    let lawed = |c: &String| lawed_in("tests/cases", c);
    let cases: Vec<String> = forced("tests/cases")
        .into_iter()
        .filter(|c| !lawed(c))
        .collect();
    assert_eq!(
        cases,
        ["bumper_settle", "damper_terminal", "magnet_latch"],
        "the ladder's force-law cases (rung AD.1's three)"
    );
    for c in &cases {
        assert!(
            proved.contains(&format!("`tests/cases/{c}`")),
            "\"Force laws\" does not name its ladder case {c}"
        );
    }
    // (rung AN.15) and a docs example's alike: the trigger group (`docs/examples/24-trigger`)
    // presses its firing pin on a bumper, the primer, beside the three contacts it is about; it
    // is the exemplar of a scene built as its parts, held by docs.rs, not a force law's proof
    let examples: Vec<String> = forced("docs/examples")
        .into_iter()
        .filter(|e| !lawed_in("docs/examples", e))
        .collect();
    assert!(!examples.is_empty(), "a docs example with a force law");
    for e in &examples {
        assert!(
            proved.contains(&format!("`docs/examples/{e}/claims.json`")),
            "\"Force laws\" does not name its example {e}"
        );
    }
    // the laws' and the events' unit tests, read from their sources
    let mut tests = Vec::new();
    for file in [
        "crates/tendon/src/solver.rs",
        "crates/tendon/src/model.rs",
        "crates/monitors/src/route.rs",
    ] {
        let src = std::fs::read_to_string(root().join(file)).unwrap();
        for chunk in src.split("#[test]").skip(1) {
            let Some(at) = chunk.find("fn ") else {
                continue;
            };
            let name: String = chunk[at + 3..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            let of_a_law = ["magnet", "damper", "bumper", "force_law"]
                .iter()
                .any(|w| name.contains(w));
            // a spring's or a joint spring's damper is the springs' section's
            if of_a_law && !name.contains("springs_damper") {
                tests.push(name);
            }
        }
    }
    assert!(tests.len() >= 12, "the force laws' unit tests: {tests:?}");
    for t in tests.iter().map(String::as_str).chain([
        "every_ladder_case_holds",
        "the_energy_balance_holds_on_every_ladder_case",
        "the_energy_balance_holds_on_every_docs_example",
        "the_lids_closing_time_and_release_force_are_derived_from_its_scene",
        "a_force_law_run_writes_its_release_and_strike_rows",
    ]) {
        assert!(
            proved.contains(&format!("`{t}`")),
            "\"Force laws\" does not name {t}"
        );
    }
    println!(
        "Force laws: {} ladder cases, {} examples and {} unit tests named",
        cases.len(),
        examples.len(),
        tests.len()
    );
}

// GitHub #31's doc items (rung AJ.13, 1.23.1's item 9): each sentence the
// page gained for an item, shown on the smallest scene that shows it.

/// `involve check --design` on `scene` (its JSON) in a scratch folder named
/// `name`: its exit status and its standard output.
fn design(name: &str, scene: &str) -> (Option<i32>, String) {
    let d = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name);
    std::fs::create_dir_all(&d).unwrap();
    let sc = d.join("scene.json");
    std::fs::write(&sc, written(scene)).unwrap();
    let o = Command::new(BIN)
        .arg("check")
        .arg("--design")
        .arg(&sc)
        .output()
        .unwrap();
    (
        o.status.code(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
    )
}

/// docs/model.md's "Drives", `noback` (#31 item 14): the hold takes the
/// joint at the first step whose end reads the duty zero, so a joint still
/// turning is stopped in that one step.  A 0.05 kg arm on a vertical axis
/// (gravity does no work on it) spun up by its motor at full duty for 0.1 s,
/// its duty then stepped to zero over one step: at the frame before, the
/// arm turns at some 40 rad/s; at the first frame read zero it is still,
/// and the drive that held it there is the arm's momentum over the one
/// step, `I w / h`, an impulse spread over the step.
#[test]
fn a_no_backs_catch_stops_its_joint_in_one_step() {
    let (h, inertia) = (1e-4, 1e-4);
    let scene = format!(
        r#"{{"involve_scene": 3,
 "bodies": [{{"name": "Hook", "kind": "fixed"}},
  {{"name": "Arm", "kind": "hinge", "axis": [0, 0, 1], "mass": 0.05,
    "inertia": [[{inertia}, 0, 0], [0, {inertia}, 0], [0, 0, {inertia}]]}}],
 "drives": [{{"body": "Arm", "type": "motor", "stall_torque": 0.05, "noload_speed": 1000,
   "duty": [[0, 1], [0.1, 1], [0.1001, 0]]}}],
 "scenario": {{"duration": 0.102, "output_rate": {rate}, "gravity": [0, 0, -9.81]}},
 "solver": {{"mode": "tendon"}},
 "tendons": {{"joints": [{{"body": "Arm", "noback": true}}],
  "settings": {{"step": {h}}},
  "cables": [{{"name": "c", "EA": 2000, "diameter": 0.001, "slack": 0.05,
  "nodes": [{{"type": "end", "body": "Hook", "point": [0.1, 0, 0]}},
            {{"type": "end", "body": "Hook", "point": [0.1, 0, 0.1]}}]}}]}}}}"#,
        rate = 1.0 / h
    );
    let ran = run_scene("model_noback_catch", &scene);
    let nf = {
        let (_, shape, _) = ran.arrays.iter().find(|(n, _, _)| n == "t").unwrap();
        shape[0]
    };
    let at = |f: usize| {
        (
            ran.row("t", f)[0],
            ran.row("v", f)[0],
            ran.row("drive", f)[0],
        )
    };
    let caught = (0..nf)
        .find(|&f| at(f).0 > 0.1 + 0.5 * h)
        .expect("a frame past the duty's drop");
    let (t0, w0, _) = at(caught - 1);
    let (t1, w1, d1) = at(caught);
    println!(
        "frame {}: t {t0} s, the arm at {w0} rad/s; frame {caught}: t {t1} s, {w1} rad/s, \
         the hold's torque {d1} N m against I w / h {}",
        caught - 1,
        inertia * w0 / h
    );
    assert!(w0 > 10.0, "the arm turns before the drop: {w0}");
    assert!(w1.abs() <= 1e-9, "held in the one step: {w1}");
    assert!(
        (d1.abs() - inertia * w0 / h).abs() <= 0.05 * inertia * w0 / h,
        "the hold's torque {d1} is the impulse over the step"
    );
    for f in caught..nf {
        assert!(at(f).1.abs() <= 1e-9, "held after: {:?}", at(f));
    }
}

/// docs/model.md's "The energy balance" (#31 item 16): the step's own
/// damping is backward Euler's.  An undamped mass on a joint spring (1 kg,
/// k 100 N/m, so w = 10 rad/s) laid 10 mm off its rest at a step of 1 ms:
/// each step multiplies its energy by exactly `1 / (1 + (w h)^2)`, so after
/// n steps kinetic plus elastic is the start's times that to the n, which
/// is `exp(-w^2 h t)` while `w h` is small, a damping ratio of `w h / 2`;
/// halving the step halves it.
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "the closed form's symbols, as the doc names them"
)]
fn the_steps_own_damping_is_backward_eulers_rate() {
    let (m, k, x0) = (1.0_f64, 100.0_f64, 0.01_f64);
    let w = (k / m).sqrt();
    for h in [1e-3_f64, 5e-4] {
        let scene = format!(
            r#"{{"involve_scene": 3,
 "bodies": [{{"name": "Frame", "kind": "fixed"}},
  {{"name": "M", "kind": "slide", "axis": [1, 0, 0], "mass": {m}}}],
 "scenario": {{"duration": 1, "output_rate": 10, "gravity": [0, 0, -9.81]}},
 "solver": {{"mode": "tendon"}},
 "tendons": {{"settings": {{"step": {h}}},
  "springs": [{{"name": "s", "joint": "M", "stiffness": {k}, "rest": {rest}}}],
  "cables": [{{"name": "c", "EA": 2000, "diameter": 0.001, "slack": 0.05,
  "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.1]}},
            {{"type": "end", "body": "Frame", "point": [0, 0.1, 0.1]}}]}}]}}}}"#,
            rest = -x0
        );
        let ran = run_scene(&format!("model_step_damping_{h}"), &scene);
        let names = ran.names("energy");
        let col = |n: &str| names.iter().position(|x| x == n).unwrap();
        let e = |f: usize| {
            let r = ran.row("energy", f);
            r[col("kinetic")] + r[col("elastic")]
        };
        let start = 0.5 * k * x0 * x0;
        assert!((e(0) - start).abs() <= 1e-12 * start, "{} {start}", e(0));
        let n = (1.0 / h).round();
        let want = (1.0 + (w * h).powi(2)).powf(-n);
        let got = e(usize::MAX) / e(0);
        println!(
            "h {h} s: energy kept over {n} steps {got}, (1 + (w h)^2)^-n {want}, exp(-w^2 h t) {}, \
             the ratio w h / 2 = {}",
            (-w * w * h).exp(),
            w * h / 2.0
        );
        assert!((got - want).abs() <= 1e-6 * want, "{got} against {want}");
    }
}

/// docs/model.md's "The design check", `screw` (#31 item 21): only a drive
/// on the screw itself counts.  A self-locking lead screw (pitch 2 mm, its
/// thread's radius 4 mm, mu 0.2) turned by a belt from a motor's pulley is
/// warned as undriven, though the run lifts it: the WARN says its own load
/// cannot turn it, and nothing about the belt.
#[test]
fn a_belt_driven_self_locking_screw_is_warned_as_undriven() {
    let scene = r#"{"involve_scene": 3, "friction": [["belt", "rubber", 0.5]],
 "bodies": [{"name": "Frame", "kind": "fixed"},
  {"name": "Pulley", "kind": "hinge", "position": [0.05, 0, 0.1], "axis": [0, 0, 1], "mass": 0.05,
   "material": "rubber", "inertia": [[1e-5, 0, 0], [0, 1e-5, 0], [0, 0, 2e-5]]},
  {"name": "Lead", "kind": "screw", "position": [0, 0, 0.1], "axis": [0, 0, 1], "pitch": 0.002,
   "hand": "right", "mass": 2, "material": "rubber",
   "inertia": [[1e-4, 0, 0], [0, 1e-4, 0], [0, 0, 2e-5]]}],
 "drives": [{"body": "Pulley", "type": "motor", "stall_torque": 2, "noload_speed": 100,
   "torque_limit": 0.1}],
 "scenario": {"gravity": [0, 0, -9.81], "duration": 0.2, "output_rate": 100},
 "solver": {"mode": "tendon"},
 "tendons": {"cables": [{"name": "belt", "closed": true, "EA": 2000, "diameter": 0.001,
   "material": "belt", "damping": 0.002, "pretension": 20,
   "nodes": [{"type": "wrap", "body": "Pulley", "point": [0, 0, 0], "axis": [0, 0, 1], "radius": 0.01},
             {"type": "wrap", "body": "Lead", "point": [0, 0, 0], "axis": [0, 0, 1], "radius": 0.01}]}],
  "joints": [{"body": "Lead", "mu": 0.2, "radius": 0.004}],
  "settings": {"step": 0.0001}}}"#;
    let (code, out) = design("model_screw_belt_design", scene);
    println!("{out}");
    assert_eq!(code, Some(0), "a WARN and no REFUSE: {out}");
    assert!(
        out.contains("screw Lead: self-locking") && out.contains("no drive turns it"),
        "{out}"
    );
    let ran = run_scene("model_screw_belt", scene);
    let travel = ran.last("q")[1];
    println!("the screw's travel at the end: {travel} m");
    assert!(travel > 1e-3, "the belt lifts the screw: {travel}");
}

/// The frames of `ran`.
fn frames(ran: &Ran) -> usize {
    ran.arrays.iter().find(|(n, _, _)| n == "t").unwrap().1[0]
}

/// A value of `ran`'s events.csv row `row` (its `key=value` field).
fn event_value(row: &str, key: &str) -> f64 {
    let at = row
        .find(&format!(" {key}="))
        .unwrap_or_else(|| panic!("{key} in {row}"));
    let v = &row[at + key.len() + 2..];
    v.split([' ', ',']).next().unwrap().parse().unwrap()
}

/// The 0.1 kg nose of `a_contact_closes_normal_is_its_closing_steps_share_of_the_impact`
/// dropped `drop` m onto a face, a step of `h`, `rate` frames a second.
fn contact_drop(drop: f64, m: f64, g: f64, h: f64, rate: f64) -> String {
    format!(
        r#"{{"involve_scene": 16, "mesh_deflection": 1e-06,
 "bodies": [{{"name": "Frame", "kind": "fixed",
   "guides": [{{"kind": "face", "name": "top", "point": [0, 0, 0], "normal": [0, 0, 1], "u": [1, 0, 0],
               "u0": -0.05, "u1": 0.05, "v0": -0.05, "v1": 0.05}}]}},
  {{"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}},
  {{"name": "Drop", "kind": "slide", "position": [0, 0, {drop}], "axis": [0, 0, 1], "mass": {m},
   "guides": [{{"kind": "face", "name": "nose", "point": [0, 0, 0], "normal": [0, 0, -1], "u": [1, 0, 0],
               "u0": -0.002, "u1": 0.002, "v0": -0.002, "v1": 0.002}}]}}],
 "scenario": {{"gravity": [0, 0, -{g}], "duration": 0.03, "output_rate": {rate},
  "contacts": [{{"name": "seat", "body_a": "Drop", "guide_a": "nose", "body_b": "Frame", "guide_b": "top"}}]}},
 "solver": {{"mode": "tendon"}},
 "tendons": {{"settings": {{"step": {h}}},
  "cables": [{{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
    "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0]}},
              {{"type": "end", "body": "Anchor", "point": [0, 0, 0]}}]}}]}}}}"#
    )
}

/// `ran`'s one `contact_close` row's `normal`.
fn close_normal(ran: &Ran) -> f64 {
    let rows: Vec<&str> = ran
        .events
        .lines()
        .filter(|l| l.contains(",contact_close,"))
        .collect();
    assert_eq!(rows.len(), 1, "{}", ran.events);
    event_value(rows[0], "normal")
}

/// The first frame of `ran` whose contact normal is above zero.
fn first_pressed(ran: &Ran) -> usize {
    (0..frames(ran))
        .find(|&f| ran.row("contact_normal", f)[0] > 0.0)
        .unwrap()
}

/// docs/model.md's "The events", `contact_close` (#31 item 4): a close's
/// `normal` is the frame's force, so a contact that closes in the step
/// ending at that frame reads that step's share of the impact, not the
/// seated load.  The step's gap row is position-level (g + h v >= 0), so
/// the closing step only brings the gap to zero, its velocity `-z_p / h`
/// with `z_p` the gap at the frame before, and the next step stops the
/// rest: `N_f = m (|v_p| - z_p / h) / h + m g`, and
/// `N_f + N_{f+1} = m |v_p| / h + 2 m g` at a frame a step (rung AJ.13
/// attempt 2, the verifier's defect 1).  A 0.1 kg nose dropped about 1 mm
/// onto a face, h = 0.1 ms, a frame a step: three drops a few micrometres
/// apart split the same impact differently, and the last frame reads the
/// weight, m g.
///
/// At a coarser `output_rate` (attempt 3, the verifier's defect 1 of
/// attempt 2) a frame is the last step's force and no sum: the same scene
/// at ten steps a frame reads, at the close's frame, the closing step's
/// share, the stopping step's force or the seated load m g, by where the
/// closing step ends against the frames; each drop below lands in one.
#[test]
fn a_contact_closes_normal_is_its_closing_steps_share_of_the_impact() {
    let (m, g, h) = (0.1_f64, 9.81_f64, 1e-4_f64);
    let mut shares = Vec::new();
    for drop in [0.001_f64, 0.001_002, 0.001_003] {
        let scene = contact_drop(drop, m, g, h, (1.0 / h).round());
        let ran = run_scene_with(
            &format!("model_contact_close_{drop}"),
            &scene,
            &["--no-check"],
        );
        let normal = close_normal(&ran);
        // the closing frame: the first whose normal is the event's
        let f = first_pressed(&ran);
        assert!((ran.row("contact_normal", f)[0] - normal).abs() <= 1e-9 * normal);
        let (z_p, v_p) = (drop + ran.row("q", f - 1)[0], ran.row("v", f - 1)[0]);
        let next = ran.row("contact_normal", f + 1)[0];
        let share = m * (v_p.abs() - z_p / h) / h + m * g;
        let sum = m * v_p.abs() / h + 2.0 * m * g;
        let seated = ran.last("contact_normal")[0];
        println!(
            "drop {drop} m: the close's normal {normal} N against m (|v_p| - z_p / h) / h + m g \
             {share}; the next frame's {next} N, the two {} against m |v_p| / h + 2 m g {sum}; \
             the last frame's {seated} N against m g {}",
            normal + next,
            m * g
        );
        assert!((normal - share).abs() <= 1e-6 * sum, "{normal} {share}");
        assert!((normal + next - sum).abs() <= 1e-6 * sum, "{next} {sum}");
        assert!(ran.row("v", f + 1)[0].abs() <= 1e-9, "stopped at f + 1");
        assert!((seated - m * g).abs() <= 1e-6 * m * g, "{seated}");
        shares.push((normal, sum));
    }
    // the split is where in the step the gap closed: drops 2 and 3
    // micrometres apart move the close's normal by more than a tenth of the
    // impact's m |v_p| / h
    let (lo, hi) = shares
        .iter()
        .fold((f64::MAX, f64::MIN), |(lo, hi), &(n, _)| {
            (lo.min(n), hi.max(n))
        });
    assert!(hi - lo > 0.1 * shares[0].1, "{shares:?}");

    // a coarse frame: `per` steps a frame
    let per = 10_u32;
    let coarse_rate = (1.0 / (h * f64::from(per))).round();
    let mut classes = Vec::new();
    for drop in [0.001_097_f64, 0.001_095, 0.001] {
        let fine = run_scene_with(
            &format!("model_contact_close_fine_{drop}"),
            &contact_drop(drop, m, g, h, (1.0 / h).round()),
            &["--no-check"],
        );
        let coarse = run_scene_with(
            &format!("model_contact_close_coarse_{drop}"),
            &contact_drop(drop, m, g, h, coarse_rate),
            &["--no-check"],
        );
        let normal = close_normal(&coarse);
        let big = first_pressed(&coarse);
        // the coarse frame is the fine run's step at the same time
        let at = big * usize::try_from(per).unwrap();
        let t_fine = fine.row("t", at)[0];
        let t_coarse = coarse.row("t", big)[0];
        assert!((t_fine - t_coarse).abs() <= 1e-12, "{t_fine} {t_coarse}");
        let step = fine.row("contact_normal", at)[0];
        assert!((normal - step).abs() <= 1e-9 * step, "{normal} {step}");
        let f = first_pressed(&fine);
        let sum = m * fine.row("v", f - 1)[0].abs() / h + 2.0 * m * g;
        let next = coarse.row("contact_normal", big + 1)[0];
        let class = match at - f {
            0 => "the closing step's share",
            1 => "the stopping step's force",
            _ => "the seated load",
        };
        println!(
            "drop {drop} m at {coarse_rate} frames/s: the close at {t_coarse} s reads {normal} N, \
             the fine run's step there (step {at}, the gap closed at step {f}): {class}; the next \
             frame {next} N, the two {} against the frame-a-step sum {sum}",
            normal + next
        );
        // whatever the close read, the next coarse frame is seated
        assert!((next - m * g).abs() <= 1e-6 * m * g, "{next}");
        if at - f >= 2 {
            assert!((normal - m * g).abs() <= 1e-6 * m * g, "{normal}");
        } else {
            assert!(
                (normal + next - sum).abs() > 1e-2 * sum,
                "no sum at a coarse frame"
            );
        }
        classes.push(class);
    }
    assert_eq!(
        classes,
        [
            "the closing step's share",
            "the stopping step's force",
            "the seated load"
        ],
        "each drop lands in its own reading"
    );
}

/// docs/model.md's "Laws between joints" (#31 item 7): a law on a chained
/// `body_b` reads its coordinate relative to its parent, and its push acts
/// on that joint, between the body and its parent.  A 0.1 kg follower on a
/// slide carried by an arm turned at 20 rad/s about a vertical axis, held at
/// its laid place on the arm (`q_b <= 0`) by a law from a cam held still:
/// the arm turns 2 rad in the world while the follower's coordinate stays
/// at its table's 0, and the law's force is the centripetal force the
/// follower's circle takes, m w^2 r.
#[test]
fn a_law_on_a_chained_follower_reads_and_pushes_its_joint_on_the_parent() {
    let (m, w, r) = (0.1_f64, 20.0_f64, 0.05_f64);
    let scene = format!(
        r#"{{"involve_scene": 12,
 "bodies": [{{"name": "Frame", "kind": "fixed"}},
  {{"name": "Cam", "kind": "driven", "position": [0, 0.3, 0], "axis": [0, 1, 0], "mass": 0.05,
    "inertia": [[1e-5, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]]}},
  {{"name": "Arm", "kind": "driven", "axis": [0, 0, 1], "mass": 0.05,
    "inertia": [[1e-5, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]]}},
  {{"name": "Follower", "kind": "slide", "parent": "Arm", "position": [{r}, 0, 0],
    "axis": [1, 0, 0], "mass": {m}}}],
 "drives": [{{"body": "Cam", "type": "angle", "angle": [[0, 0], [1, 0]]}},
  {{"body": "Arm", "type": "velocity", "velocity": {w}}}],
 "scenario": {{"gravity": [0, 0, -9.81], "duration": 0.1, "output_rate": 100}},
 "solver": {{"mode": "tendon"}},
 "tendons": {{"settings": {{"step": 0.0001}},
  "cables": [{{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
    "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.3]}},
              {{"type": "end", "body": "Frame", "point": [0, 0.5, 0.3]}}]}}],
  "laws": [{{"name": "keep", "body_a": "Cam", "body_b": "Follower", "sense": "<=",
             "profile": [[0, 0], [1, 0]]}}]}}}}"#
    );
    let ran = run_scene("model_law_chained", &scene);
    let q = ran.last("q");
    let force = ran.last("law_force")[0];
    println!(
        "the arm at {} rad, the follower's coordinate on it {} m; the law's force {force} \
         against m w^2 r {}",
        q[1],
        q[2],
        m * w * w * r
    );
    assert!((q[1] - w * 0.1).abs() <= 1e-9, "{q:?}");
    assert!(q[2].abs() <= 1e-9, "{q:?}");
    assert!(
        (force.abs() - m * w * w * r).abs() <= 1e-3 * m * w * w * r,
        "{force}"
    );
}

/// docs/model.md's "Laws between joints", its friction (#31 item 12, AJ.13
/// attempt 2's verifier's note 4): a coaxial clutch's slip drag is a `drag`
/// on `body_b`'s joint, and it acts on the slip only when `body_b` is
/// parented on `body_a`; on a hinge on the world it acts against the frame.
/// A driven turn A (an angle table, at rest to 0.05 s and at W after: a
/// corner) and a coaxial B of I = 1e-4 kg m^2 with a drag D of 0.01 N m:
/// parented on A, B's rate in the world rises at D / I after the corner
/// (half W at 0.06 s); on the world, it stays at rest.
#[test]
fn a_coaxial_clutchs_drag_acts_on_the_slip_when_b_is_parented_on_a() {
    let (w, d, i) = (2.0_f64, 0.01_f64, 1e-4_f64);
    let scene = |parent: &str| {
        format!(
            r#"{{"involve_scene": 12,
 "bodies": [{{"name": "Frame", "kind": "fixed"}},
  {{"name": "A", "kind": "driven", "axis": [0, 0, 1], "mass": 0.05,
    "inertia": [[1e-5, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]]}},
  {{"name": "B", "kind": "hinge", {parent}"axis": [0, 0, 1], "mass": 0.05,
    "inertia": [[1e-4, 0, 0], [0, 1e-4, 0], [0, 0, {i}]]}}],
 "drives": [{{"body": "A", "type": "angle", "angle": [[0, 0], [0.05, 0], [1, {end}]]}}],
 "scenario": {{"gravity": [0, 0, -9.81], "duration": 0.1, "output_rate": 100}},
 "solver": {{"mode": "tendon"}},
 "tendons": {{"settings": {{"step": 0.0001}},
  "cables": [{{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
    "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.3]}},
              {{"type": "end", "body": "Frame", "point": [0, 0.5, 0.3]}}]}}],
  "joints": [{{"body": "B", "drag": {d}}}]}}}}"#,
            end = w * 0.95
        )
    };
    let on_a = run_scene("model_clutch_drag_on_a", &scene(r#""parent": "A", "#));
    let on_world = run_scene("model_clutch_drag_on_world", &scene(""));
    // frame 6 is t = 0.06 s, 0.01 s after the corner
    let (va, vb) = (on_a.row("v", 6)[0], on_a.row("v", 6)[1]);
    let world = on_world.row("v", 6)[1];
    println!(
        "at 0.06 s: A at {va} rad/s; B parented on A at {} rad/s in the world against D t / I {}; \
         B on the world at {world} rad/s",
        va + vb,
        d * 0.01 / i
    );
    assert!((va - w).abs() <= 1e-9, "{va}");
    assert!((va + vb - d * 0.01 / i).abs() <= 1e-6 * w, "{}", va + vb);
    assert!(world.abs() <= 1e-9, "{world}");
}

/// The geared pair of #31's items 8 and 18: a pinion (pitch radius 10 mm)
/// given by `table` driving a gear (20 mm, 1e-5 kg m^2 about its axis)
/// meshing outside, `backlash` rad, a step of `h`, a frame a step.
fn gears(table: &str, backlash: f64, h: f64, duration: f64) -> String {
    format!(
        r#"{{"involve_scene": 8,
 "bodies": [{{"name": "Frame", "kind": "fixed"}},
  {{"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}},
  {{"name": "Pinion", "kind": "driven", "position": [0, 0, 0.1], "axis": [1, 0, 0], "mass": 0.01,
    "inertia": [[1e-6, 0, 0], [0, 1e-6, 0], [0, 0, 1e-6]]}},
  {{"name": "Gear", "kind": "hinge", "position": [0, 0.03, 0.1], "axis": [1, 0, 0], "mass": 0.03,
    "inertia": [[1e-5, 0, 0], [0, 5e-6, 0], [0, 0, 5e-6]]}}],
 "drives": [{{"body": "Pinion", "type": "angle", "angle": {table}}}],
 "scenario": {{"gravity": [0, 0, -9.81], "duration": {duration}, "output_rate": {rate}}},
 "solver": {{"mode": "tendon"}},
 "tendons": {{"settings": {{"step": {h}}},
  "cables": [{{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
    "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.1]}},
              {{"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}}]}}],
  "couplings": [{{"name": "mesh", "body_a": "Pinion", "body_b": "Gear",
    "pitch_radius_a": 0.01, "pitch_radius_b": 0.02, "backlash": {backlash}}}]}}}}"#,
        rate = (1.0 / h).round()
    )
}

/// docs/model.md's "Couplings" (#31 item 8): the band is centred at the
/// lay, where a table gives `body_a` its first value, not at the drawn
/// pose.  The pinion's table starts at 0.5 rad (the drawn pose is 0) and
/// turns it 3 rad/s; with a backlash of 0.2 rad the gear (ratio -1/2) is
/// left still and unpushed until the pinion has turned half the band over
/// the ratio, 0.2 rad from its table's start, at 1/15 s, and pushed from
/// there.  Centred at the drawn pose the band would have been seated from
/// the first step (d = 0.25 rad past its 0.1).
#[test]
fn a_couplings_band_is_centred_where_a_table_lays_body_a() {
    let h = 1e-4;
    let ran = run_scene(
        "model_coupling_lay",
        &gears("[[0, 0.5], [0.1, 0.8]]", 0.2, h, 0.1),
    );
    let first = (1..frames(&ran))
        .find(|&f| ran.row("coupling_force", f)[0].abs() > 0.0)
        .expect("the band seats");
    let t = ran.row("t", first)[0];
    let want = (0.1 / 0.5) / 3.0;
    println!(
        "the band first pushes at t {t} s (the pinion's turn from its start {}) against {want}; \
         the gear before it {} rad",
        3.0 * t,
        ran.row("q", first - 1)[1]
    );
    assert!((t - want).abs() <= 2.0 * h, "{t} against {want}");
    for f in 0..first {
        assert!(ran.row("q", f)[1].abs() <= 1e-12, "frame {f}");
    }
    assert!(ran.last("q")[1].abs() > 1e-3);
}

/// docs/model.md's "Drives" (#31 item 18): a table's corner is a jump in
/// the given rate, and whatever the drive carries seated (a gear in mesh,
/// a body on a stop or a contact) takes that jump in the one step, as an
/// impulse over the step.  The pinion's table holds 0 rad to 0.05 s, then
/// turns 6 rad/s; at backlash 0 the gear's mesh force at the corner's step
/// is the gear's momentum change over it, `I_B |ratio| 6 / h`, twice as
/// large at half the step, and none once the rate is steady.
#[test]
fn a_tables_corner_is_an_impulse_through_a_seated_mesh() {
    let (i_b, ratio, rate) = (1e-5_f64, 0.5_f64, 6.0_f64);
    for h in [1e-4_f64, 5e-5] {
        let ran = run_scene(
            &format!("model_table_corner_{h}"),
            &gears("[[0, 0], [0.05, 0], [0.1, 0.3]]", 0.0, h, 0.07),
        );
        let nf = frames(&ran);
        let (f_max, peak) = (0..nf)
            .map(|f| (f, ran.row("coupling_force", f)[0].abs()))
            .fold((0, 0.0), |a, b| if b.1 > a.1 { b } else { a });
        let want = i_b * ratio * rate / h;
        println!(
            "h {h} s: the mesh's peak {peak} N m at t {} s against I_B ratio w / h {want}; at the \
             end {}",
            ran.row("t", f_max)[0],
            ran.last("coupling_force")[0]
        );
        assert!((ran.row("t", f_max)[0] - 0.05).abs() <= 1.5 * h);
        assert!((peak - want).abs() <= 1e-3 * want, "{peak} against {want}");
        assert!(ran.last("coupling_force")[0].abs() <= 1e-6 * want);
    }
}

/// docs/model.md's "Force laws" (#31 item 9): a bumper pushes along the
/// line between its ends, so across that line it holds nothing: pushed,
/// the line tilts with the body's offset and its push grows the offset, an
/// inverted pendulum's `x0 cosh(sqrt(P / (m L)) t)`.  A 0.1 kg body on a
/// level slide along x, a soft bumper (100 N/m) from a world point 0.1 m
/// under it laid at a 1 N preload, the body laid 1 mm off the point: it
/// is pushed away along the slide, its offset after 0.2 s that law's
/// (P / (m L) = 100 s^-2) within 2 %.  A free body set on such lines
/// (rubber feet) is not seated by them.
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "the closed form's symbols, as the doc names them"
)]
fn a_bumper_line_pushes_a_body_off_it_sideways() {
    let (m, p, l, x0, t) = (0.1_f64, 1.0_f64, 0.1_f64, 0.001_f64, 0.2_f64);
    let scene = format!(
        r#"{{"involve_scene": 16,
 "bodies": [{{"name": "Frame", "kind": "fixed"}},
  {{"name": "Puck", "kind": "slide", "position": [{x0}, 0, 0], "axis": [1, 0, 0], "mass": {m}}}],
 "scenario": {{"gravity": [0, 0, -9.81], "duration": {t}, "output_rate": 100}},
 "solver": {{"mode": "tendon"}},
 "tendons": {{"settings": {{"step": 0.0001}},
  "cables": [{{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
    "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.3]}},
              {{"type": "end", "body": "Frame", "point": [0, 0.5, 0.3]}}]}}],
  "forces": [{{"kind": "bumper", "name": "foot", "body_a": "Puck", "point_a": [0, 0, 0],
    "point_b": [0, 0, -{l}], "stiffness": 100, "preload": {p}}}]}}}}"#
    );
    let ran = run_scene("model_bumper_sideways", &scene);
    let x = x0 + ran.last("q")[0];
    let want = x0 * ((p / (m * l)).sqrt() * t).cosh();
    println!("the body's offset after {t} s: {x} m against x0 cosh(sqrt(P / (m L)) t) {want}");
    assert!((x - want).abs() <= 0.02 * want, "{x} against {want}");
}

/// docs/model.md's "Contacts" (#31 item 10): a body held by the friction
/// of three pads is held in more ways than it has motions, so the step's
/// split of the friction among them is its least-norm one.  The design
/// fixture `contact/coplanar_three` (a free tote on three pads with mu 0.25
/// on a tray a table tilts) runs, its least-norm directions counted on
/// `involve run`'s line; the same tote on frictionless pads takes none.
#[test]
fn a_body_on_three_friction_pads_takes_least_norm_steps() {
    let text =
        std::fs::read_to_string(root().join("tests/design/contact/coplanar_three/scene.json"))
            .unwrap();
    let count = |name: &str, text: &str| {
        let d = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name);
        std::fs::create_dir_all(&d).unwrap();
        // the fixture's meshes beside its scene
        let meshes = root().join("tests/design/contact/coplanar_three/meshes");
        std::fs::create_dir_all(d.join("meshes")).unwrap();
        for e in std::fs::read_dir(&meshes).unwrap() {
            let e = e.unwrap();
            std::fs::copy(e.path(), d.join("meshes").join(e.file_name())).unwrap();
        }
        std::fs::write(d.join("scene.json"), written(text)).unwrap();
        let o = Command::new(BIN)
            .arg("run")
            .arg(d.join("scene.json"))
            .arg("--out")
            .arg(d.join("out"))
            .arg("-q")
            .output()
            .unwrap();
        // the run's line is on standard output, its notes on standard error
        let err = format!(
            "{}{}",
            String::from_utf8_lossy(&o.stderr),
            String::from_utf8_lossy(&o.stdout)
        );
        assert_eq!(o.status.code(), Some(0), "{err}");
        let at = err
            .find(" least-norm directions")
            .unwrap_or_else(|| panic!("{err}"));
        let n: u64 = err[..at]
            .rsplit([' ', ','])
            .next()
            .unwrap()
            .parse()
            .unwrap();
        (n, err)
    };
    let (rough, line) = count("model_three_pads", &text);
    let smooth_text = text.replace("\"mu\": 0.25", "\"mu\": 0.0");
    assert_eq!(smooth_text.matches("\"mu\": 0.0").count(), 3);
    let (smooth, _) = count("model_three_pads_mu0", &smooth_text);
    println!("with friction: {line}; frictionless: {smooth} least-norm directions");
    assert!(rough > 100, "{rough}");
    assert_eq!(smooth, 0);
}

/// docs/model.md's "Every element on a joint of more than one coordinate"
/// (#31 item 15): a motor on a cylindrical joint is refused, and a belt
/// from a motor on a hinge turns it.  A spindle on a cylindrical joint
/// (vertical) with a 10 mm wrap, belted to a motor's 10 mm pulley: the
/// spindle turns with the pulley, within the belt's stretch; the motor
/// put on the spindle's turn is refused with the words that name a drive
/// on a coordinate.
#[test]
fn a_cylindrical_joint_is_turned_by_a_belt_from_a_motor_on_a_hinge() {
    let scene = r#"{"involve_scene": 14, "friction": [["belt", "rubber", 0.5]],
 "bodies": [{"name": "Frame", "kind": "fixed"},
  {"name": "Pulley", "kind": "hinge", "position": [0.05, 0, 0.1], "axis": [0, 0, 1], "mass": 0.05,
   "material": "rubber", "inertia": [[1e-5, 0, 0], [0, 1e-5, 0], [0, 0, 2e-5]]},
  {"name": "Spindle", "kind": "cylindrical", "position": [0, 0, 0.1], "axis": [0, 0, 1], "mass": 0.2,
   "material": "rubber", "inertia": [[1e-4, 0, 0], [0, 1e-4, 0], [0, 0, 2e-5]]}],
 "drives": [{"body": "Pulley", "type": "motor", "stall_torque": 0.05, "noload_speed": 100}],
 "scenario": {"gravity": [0, 0, -9.81], "duration": 0.1, "output_rate": 100},
 "solver": {"mode": "tendon"},
 "tendons": {"cables": [{"name": "belt", "closed": true, "EA": 2000, "diameter": 0.001,
   "material": "belt", "damping": 0.002, "pretension": 20,
   "nodes": [{"type": "wrap", "body": "Pulley", "point": [0, 0, 0], "axis": [0, 0, 1], "radius": 0.01},
             {"type": "wrap", "body": "Spindle", "point": [0, 0, 0], "axis": [0, 0, 1], "radius": 0.01}]}],
  "settings": {"step": 0.0001}}}"#;
    let ran = run_scene("model_cylindrical_belt", scene);
    let q = ran.last("q");
    println!(
        "the pulley at {} rad, the spindle's turn {} rad, its travel {} m",
        q[0], q[1], q[2]
    );
    assert!(q[1] > 1.0 && (q[1] - q[0]).abs() <= 0.01 * q[0], "{q:?}");
    let on = scene.replace(
        r#"[{"body": "Pulley", "type": "motor","#,
        r#"[{"body": "Spindle", "on": "turn", "type": "motor","#,
    );
    assert_ne!(on, scene);
    let (code, err, _) = launch("model_cylindrical_motor", &on);
    println!("{err}");
    assert_eq!(code, Some(65), "{err}");
    assert!(
        err.contains("expected a motor on a hinge, a driven hinge or a screw")
            && err.contains("takes an angle or a velocity drive on a coordinate"),
        "{err}"
    );
}

/// docs/model.md's "The events", `law_open` and `law_close` (#31 item 19):
/// a spell is the follower off its table, not a tooth.  `ratchet_clicks`'
/// pawl lifted onto a second law (a cap 0.3 rad up, the same period) by a
/// load from 0.3 s to 0.9 s while the wheel turns on: one `law_open` and
/// one `law_close` of the pawl for that lift, and the close's `tooth` four
/// past the last one's, the teeth that went by under it; the clicks before
/// and after are one tooth each.  Teeth are counted from `tooth`, not from
/// the closes.
#[test]
fn a_periodic_laws_spell_may_pass_several_teeth() {
    // (rung AN.6) the edits made on the case's one line, the load a top-level `loads`
    let text = one_line("tests/cases/ratchet_clicks/scene.json");
    let sc = swapped(
        &text,
        r#""duration": 4.5, "output_rate": 1000}"#,
        r#""duration": 1.5, "output_rate": 100},
  "loads": [{"body": "Pawl", "point": [0.02, 0, 0], "force": [[0, 0, 0, 0], [0.3, 0, 0, 0],
            [0.301, 0, 0, 0.3], [0.9, 0, 0, 0.3], [0.901, 0, 0, 0]]}]"#,
    );
    let sc = swapped(
        &sc,
        r#""laws": ["#,
        r#""laws": [{"name": "cap", "body_a": "Wheel", "body_b": "Pawl", "sense": "<=",
            "period": 0.5235987755982988, "profile": [[0, 0.3], [0.5235987755982988, 0.3]]},"#,
    );
    assert!(sc.contains("\"loads\"") && sc.contains("\"cap\""), "{sc}");
    let ran = run_scene("model_law_spell_teeth", &sc);
    println!("{}", ran.events);
    let pawl: Vec<(f64, &str, f64)> = ran
        .events
        .lines()
        .filter(|l| l.contains("law=pawl"))
        .map(|l| {
            let t: f64 = l.split(',').next().unwrap().parse().unwrap();
            let kind = l.split(',').nth(1).unwrap();
            let tooth = if kind == "law_close" {
                event_value(l, "tooth")
            } else {
                f64::NAN
            };
            (t, kind, tooth)
        })
        .collect();
    let lifted: Vec<&(f64, &str, f64)> = pawl.iter().filter(|e| e.0 > 0.3 && e.0 < 0.95).collect();
    assert_eq!(lifted.len(), 2, "{lifted:?}");
    assert_eq!((lifted[0].1, lifted[1].1), ("law_open", "law_close"));
    let closes: Vec<f64> = pawl
        .iter()
        .filter(|e| e.1 == "law_close")
        .map(|e| e.2)
        .collect();
    let jumps: Vec<f64> = closes.windows(2).map(|w| w[1] - w[0]).collect();
    println!("the pawl's closes' teeth {closes:?}, their steps {jumps:?}");
    assert!(jumps.contains(&4.0), "{jumps:?}");
    assert_eq!(jumps.iter().filter(|&&j| j > 1.0).count(), 1, "{jumps:?}");
}

/// docs/model.md's "Cords", the damped cord's catch (#31 item 17): the
/// ratio `c / (2 sqrt(k m))` is one cord's along one weight's motion; a
/// mode that barely stretches the cord is barely damped by it.  A 0.1 kg
/// mass on a slide along x ringing on a joint spring (2000 N/m, laid 1 mm
/// off its rest) and held by a cord at 10 N (k = EA / L0 = 2000 N/m,
/// damping 2 ms: a ratio of 0.1 with the spring) run along x and across
/// it, each with that damping and with none: along, the damping takes the
/// ring's peak-to-peak from its first 50 ms to its last 50 ms down to under
/// a hundredth of the undamped cord's share; across, the share kept is
/// the undamped cord's within 2 % (what is lost is the step's own).
#[test]
fn a_damped_cords_ratio_damps_only_the_motion_that_stretches_it() {
    let kept = |name: &str, anchor: &str, damping: f64| {
        let scene = format!(
            r#"{{"involve_scene": 14,
 "bodies": [{{"name": "Frame", "kind": "fixed"}},
  {{"name": "M", "kind": "slide", "axis": [1, 0, 0], "mass": 0.1}}],
 "scenario": {{"gravity": [0, 0, -9.81], "duration": 0.3, "output_rate": 2000}},
 "solver": {{"mode": "tendon"}},
 "tendons": {{"settings": {{"step": 0.0001}},
  "springs": [{{"name": "s", "joint": "M", "stiffness": 2000, "rest": -0.001}}],
  "cables": [{{"name": "c", "EA": 200, "diameter": 0.001, "damping": {damping}, "pretension": 10,
    "nodes": [{{"type": "end", "body": "Frame", "point": {anchor}}},
              {{"type": "end", "body": "M", "point": [0, 0, 0]}}]}}]}}}}"#
        );
        let ran = run_scene(name, &scene);
        let span = |from: f64, to: f64| {
            let q: Vec<f64> = (0..frames(&ran))
                .filter(|&f| (from..to).contains(&ran.row("t", f)[0]))
                .map(|f| ran.row("q", f)[0])
                .collect();
            q.iter().copied().fold(f64::MIN, f64::max) - q.iter().copied().fold(f64::MAX, f64::min)
        };
        span(0.25, 0.31) / span(1e-9, 0.05)
    };
    let along = (
        kept("model_kv_along", "[-0.1, 0, 0]", 0.002),
        kept("model_kv_along_0", "[-0.1, 0, 0]", 0.0),
    );
    let across = (
        kept("model_kv_across", "[0, -0.1, 0]", 0.002),
        kept("model_kv_across_0", "[0, -0.1, 0]", 0.0),
    );
    println!(
        "the ring's share kept, damped and undamped: along the cord {along:?}, across it {across:?}"
    );
    assert!(along.0 < 0.01 * along.1, "{along:?}");
    assert!((across.0 - across.1).abs() <= 0.02 * across.1, "{across:?}");
}

/// docs/model.md's "Couplings", a held train (#31 item 25): a pinion
/// holding two racks through two self-locking meshes (efficiency 0.4) is
/// held, each mesh's force its own rack's weight; the holding of the
/// pinion's one coordinate between the two meshes' losses is split as a
/// held train's is, the least-norm one at the first step from rest and at
/// any later step whose Newton moves it, and the totals are determinate.
/// Until 1.23.1 the run took one least-norm direction, its first step's;
/// since rung AI.6 each mesh's row reads its own scale (the train's mass at
/// its rack, the pinion and the other rack turned with it, 3.1 kg against
/// the heavier rack's 2 kg every row read before), its predictor is under
/// `newton_tol` on fewer steps, and each step whose Newton moves the split
/// takes the least-norm one (48 of the run's 200 at AI.6's measurement):
/// at least one, never more than the run's steps.
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "the closed form's symbols, as the doc names them"
)]
fn a_pinion_holding_two_racks_through_lossy_meshes_holds_both() {
    let g = 9.81;
    let scene = format!(
        r#"{{"involve_scene": 8,
 "bodies": [{{"name": "Frame", "kind": "fixed"}},
  {{"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}},
  {{"name": "Pinion", "kind": "hinge", "position": [0, 0, 0.3], "axis": [1, 0, 0], "mass": 0.01,
   "inertia": [[1e-5, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]]}},
  {{"name": "Left", "kind": "slide", "position": [0, 0.01, 0.3], "axis": [0, 0, 1], "mass": 1}},
  {{"name": "Right", "kind": "slide", "position": [0, -0.01, 0.3], "axis": [0, 0, 1], "mass": 2}}],
 "scenario": {{"gravity": [0, 0, -{g}], "duration": 0.1, "output_rate": 100}},
 "solver": {{"mode": "tendon"}},
 "tendons": {{"settings": {{"step": 0.0005}},
  "cables": [{{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
    "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.1]}},
              {{"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}}]}}],
  "couplings": [{{"name": "left", "body_a": "Pinion", "body_b": "Left", "pitch_radius_a": 0.01,
                  "efficiency": 0.4}},
                {{"name": "right", "body_a": "Pinion", "body_b": "Right", "pitch_radius_a": 0.01,
                  "efficiency": 0.4}}]}}}}"#
    );
    let ran = run_scene("model_two_racks", &scene);
    let (q, f) = (ran.last("q"), ran.last("coupling_force"));
    println!("held: q {q:?}, the meshes' forces {f:?} against 1 g and 2 g");
    assert!(q.iter().all(|x| x.abs() <= 1e-9), "{q:?}");
    assert!(
        (f[0] - g).abs() <= 1e-6 * g && (f[1] - 2.0 * g).abs() <= 1e-6 * g,
        "{f:?}"
    );
    // the run's line (on standard output or error): its least-norm directions, the first step's
    // and any later step's whose Newton moves the split, at most one a step
    let d = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "model_two_racks_line");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("scene.json"), written(&scene)).unwrap();
    let o = Command::new(BIN)
        .arg("run")
        .arg(d.join("scene.json"))
        .arg("--out")
        .arg(d.join("again"))
        .arg("-q")
        .output()
        .unwrap();
    let line = format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    println!("{line}");
    let count = |key: &str| -> Option<u64> {
        let at = line.find(key)?;
        line[..at].rsplit([' ', '(']).next()?.parse().ok()
    };
    let least = count(" least-norm direction").unwrap_or(0);
    let steps = count(" steps (").unwrap_or(0);
    assert!(least >= 1 && least <= steps, "{line}");
}

/// docs/model.md's "wrap" (#31 item 32): a belt's pulley may travel along
/// its own axis.  `belt_ratio` with its large pulley on a carriage that a
/// 0.5 N load slides along the pulleys' axis: the carriage goes the load's
/// `F t^2 / (2 m)` (20 mm over the run), the belt's spans run from tangent
/// to tangent out of one plane, and the large pulley turns as on fixed
/// centres, the same angle within 1e-6 rad.
#[test]
fn a_belt_runs_on_with_a_pulley_carried_along_its_axis() {
    let text = std::fs::read_to_string(root().join("tests/cases/belt_ratio/scene.json")).unwrap();
    // (rung AN.6) the edits made on the case's one line, the load a top-level `loads`
    let carried = swapped(
        &one_line("tests/cases/belt_ratio/scene.json"),
        r#"{"name": "Large", "kind": "hinge","#,
        r#"{"name": "Carriage", "kind": "slide", "position": [0.08, 0, 0], "axis": [0, 1, 0], "mass": 0.1},
  {"name": "Large", "kind": "hinge", "parent": "Carriage","#,
    );
    let carried = swapped(
        &carried,
        r#""duration": 0.2, "output_rate": 1000}"#,
        r#""duration": 0.2, "output_rate": 1000},
  "loads": [{"body": "Carriage", "force": [[0, 0, 0.5, 0], [1, 0, 0.5, 0]]}]"#,
    );
    assert!(
        carried.contains("Carriage") && carried.contains("loads"),
        "{carried}"
    );
    let fixed = run_scene("model_belt_fixed", &text).last("q");
    let moved = run_scene("model_belt_carried", &carried).last("q");
    let want = 0.5 * 0.2 * 0.2 / (2.0 * (0.1 + 0.4));
    println!(
        "fixed centres: Large at {} rad; carried: the carriage {} m (F t^2 / 2m {want}), Large at {} rad",
        fixed[1], moved[1], moved[2]
    );
    assert!((moved[1] - want).abs() <= 1e-3 * want, "{moved:?}");
    assert!((moved[2] - fixed[1]).abs() <= 1e-6, "{moved:?} {fixed:?}");
}

/// GitHub #31's doc items (rung AJ.13, 1.23.1's item 9): each item's
/// sentence is in its section of docs/model.md, and the test that shows it
/// is named in that section's Proved by.  (item, section, phrase, proof); a
/// row whose phrase is reworded or whose proof is dropped fails by its item.
const ISSUE_31: [(u8, &str, &str, &str); 29] = [
    (
        1,
        "Couplings",
        "It is the same form, not a second one",
        "a_couplings_loss_rides_on_bs_coordinate_scaled_by_one_over_the_ratio_where_a_is_given",
    ),
    (
        2,
        "Friction at a joint",
        "A joint on the world that carries a body is in a chain",
        "a_reaction_read_mu_is_refused_only_across_its_joints_subtree",
    ),
    (
        3,
        "The energy balance",
        "a cord's drag where it slides over a node",
        "a_given_coordinates_friction_is_its_rows_its_drives_and_slides_at_every_frame",
    ),
    (
        4,
        "The events",
        "the closing step only brings the gap to zero",
        "a_contact_closes_normal_is_its_closing_steps_share_of_the_impact",
    ),
    (
        4,
        "The events",
        "At a coarser rate a frame is still only the step that ends at it",
        "a_contact_closes_normal_is_its_closing_steps_share_of_the_impact",
    ),
    (
        5,
        "Drives",
        "The motor's line acts under the table too",
        "a_motor_under_a_table_drives_beside_it",
    ),
    (
        6,
        "Closed loops",
        "a step left singular by any row raises the event on every loop",
        "a_least_norm_step_is_a_loop_singular_on_every_loop_whatever_row_made_it",
    ),
    (
        6,
        "The events",
        "also any other row that left the step singular",
        "a_least_norm_step_is_a_loop_singular_on_every_loop_whatever_row_made_it",
    ),
    (
        7,
        "Laws between joints",
        "Each coordinate is its joint's own, relative to its parent",
        "a_law_on_a_chained_follower_reads_and_pushes_its_joint_on_the_parent",
    ),
    (
        8,
        "Couplings",
        "a pinion whose table starts away from its drawn angle meshes in the middle of its band",
        "a_couplings_band_is_centred_where_a_table_lays_body_a",
    ),
    (
        9,
        "Force laws",
        "A bumper holds nothing across its line",
        "a_bumper_line_pushes_a_body_off_it_sideways",
    ),
    (
        10,
        "Contacts",
        "So is a body on three or more pads with friction",
        "a_body_on_three_friction_pads_takes_least_norm_steps",
    ),
    (
        12,
        "Laws between joints",
        "Two hinges on one axis",
        "a_coaxial_laws_point_has_no_normal_wherever_it_is",
    ),
    (
        12,
        "Laws between joints",
        "parent `body_b` on `body_a`",
        "a_coaxial_clutchs_drag_acts_on_the_slip_when_b_is_parented_on_a",
    ),
    (
        13,
        "Couplings",
        "The rack's pitch line is the line through the slide's `position` along its `axis`",
        "a_racks_pitch_line_runs_through_its_slides_position_along_its_axis",
    ),
    (
        14,
        "Drives",
        "a joint still turning then is stopped in that one step",
        "a_no_backs_catch_stops_its_joint_in_one_step",
    ),
    (
        15,
        "Bodies and their joints",
        "or by a belt from a pulley on a hinge that carries the motor",
        "a_cylindrical_joint_is_turned_by_a_belt_from_a_motor_on_a_hinge",
    ),
    (
        16,
        "The energy balance",
        "That is a damping ratio of `w h / 2`",
        "the_steps_own_damping_is_backward_eulers_rate",
    ),
    (
        17,
        "Cords",
        "That ratio is one cord's along one weight's motion",
        "a_damped_cords_ratio_damps_only_the_motion_that_stretches_it",
    ),
    (
        18,
        "Drives",
        "the seat's force there is the impulse over the step",
        "a_tables_corner_is_an_impulse_through_a_seated_mesh",
    ),
    (
        19,
        "The events",
        "A spell is the follower off its table, not a tooth",
        "a_periodic_laws_spell_may_pass_several_teeth",
    ),
    (
        20,
        "The step",
        "Choosing `newton_tol`.",
        "a_held_law_at_its_reach_writes_no_law_spell",
    ),
    (
        21,
        "The design check",
        "Only a drive on the screw itself counts",
        "a_belt_driven_self_locking_screw_is_warned_as_undriven",
    ),
    (
        22,
        "The design check",
        "has no pull to compare and is not judged, and no note says so",
        "a_magnet_square_to_its_joints_motion_is_not_judged",
    ),
    (
        23,
        "The design check",
        "belt whose wraps are all toothed cannot slip",
        "a_belt_whose_wraps_are_all_toothed_is_not_judged_and_nothing_says_so",
    ),
    (
        25,
        "Couplings",
        "Two lossy meshes from one `body_a` held still",
        "a_pinion_holding_two_racks_through_lossy_meshes_holds_both",
    ),
    (
        26,
        "The design check",
        "It does not say the run lets the part go",
        "the_magnet_and_free_body_warns_say_what_they_do_not_count",
    ),
    (
        32,
        "Nodes",
        "A belt's pulley may travel along its own axis",
        "a_belt_runs_on_with_a_pulley_carried_along_its_axis",
    ),
    (
        33,
        "Contacts",
        "1.23.1 runs a contact on each of them",
        "contacts_normal_and_the_two_friction_rows_on_every_kind",
    ),
];

#[test]
fn issue_31s_doc_items_are_stated_and_proved() {
    let page = page();
    let text = prose(&page);
    for (item, title, phrase, proof) in ISSUE_31 {
        let sec = section(text, title);
        let at = sec
            .find("Proved by:")
            .unwrap_or_else(|| panic!("#31 item {item}: {title:?} has no Proved by"));
        let phrase = phrase.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            sec[..at].contains(&phrase),
            "#31 item {item}: docs/model.md's {title:?} no longer says {phrase:?}"
        );
        assert!(
            sec[at..].contains(&format!("`{proof}`")),
            "#31 item {item}: {title:?}'s Proved by does not name {proof}"
        );
    }
    println!("#31: {} sentences stated, each proof named", ISSUE_31.len());
}

/// Rung AM.15 (GitHub #44's item 2, triage 0050): a screw whose travel a drive prescribes
/// reads its thread's N without the drive's force, as "Friction at a joint" says: the drive's
/// force is the generalized force on the travel, along the thread's own motion, and presses
/// no flank.  `tests/cases/screw_lift`'s screw (its weight W = m g its load, mu on a square
/// thread) with its motor replaced by a `velocity` drive raising it steadily: at every frame
/// after the start the thread's friction on the travel is `-mu W / tan(lambda)` (N = W
/// cos(lambda), bound `mu_eff N / sin(lambda)`), and the drive `W (1 + mu / tan(lambda))`, not
/// the textbook's turned screw, `W tan(lambda + phi) / tan(lambda)` on the travel (the
/// torque W r tan(lambda + phi) times 2 pi / pitch), which a motor's torque gives.
#[test]
fn a_table_driven_screws_thread_reads_n_without_the_drives_force() {
    let path = root().join("tests/cases/screw_lift/scene.json");
    let raw = std::fs::read_to_string(&path).unwrap();
    let scene = loads(&raw).unwrap();
    let get = |j: &Json, path: &[&str]| -> f64 {
        let mut x = j;
        for k in path {
            x = match (k.parse::<usize>(), x) {
                (Ok(i), Json::Array(v)) => &v[i],
                _ => x.get(k).unwrap(),
            };
        }
        x.as_f64().unwrap()
    };
    // the screw by its name and its joint entry a top-level `joints` (rung AN.6: `involve
    // migrate` dropped the case's tie and the Frame and Anchor only it named)
    let nut = body(&scene, "Nut");
    let mass = get(nut, &["mass"]);
    let pitch = get(nut, &["pitch"]);
    let grav = -get(&scene, &["scenario", "gravity", "2"]);
    let mu = get(&scene, &["joints", "0", "mu"]);
    let radius = get(&scene, &["joints", "0", "radius"]);
    // a hundredth of a turn a second on the travel: a steady raise well inside the run
    let speed = pitch / 100.0;
    // the case's drives, its motor, replaced by the velocity drive (rung AN.6: set in the
    // document, the file's drives being no longer one line)
    let mut doc = scene.clone();
    assert!(doc.get("drives").is_some(), "the case has its motor");
    doc.set(
        "drives",
        loads(&format!(
            r#"[{{"body": "Nut", "type": "velocity", "velocity": {speed}}}]"#
        ))
        .unwrap(),
    );
    let text = involve_scene::json::dumps(&doc, &involve_scene::json::DumpOptions::scene());
    let ran = run_scene("model_screw_table", &text);
    let (w, tan_l) = (mass * grav, pitch / (std::f64::consts::TAU * radius));
    let phi = mu.atan();
    let want_friction = -mu * w / tan_l;
    let want_drive = w * (1.0 + mu / tan_l);
    let textbook = w * (tan_l.atan() + phi).tan() / tan_l;
    // one coordinate (the Nut's travel) and one friction row (its thread)
    assert_eq!(ran.last("drive").len(), 1);
    assert_eq!(ran.last("friction").len(), 1);
    let n = ran
        .arrays
        .iter()
        .find(|(name, _, _)| name == "drive")
        .map(|(_, shape, _)| shape[0])
        .unwrap()
        - 1;
    for f in 2..=n {
        let (d, fr) = (ran.row("drive", f)[0], ran.row("friction", f)[0]);
        assert!(
            (d - want_drive).abs() <= 1e-9 * want_drive,
            "frame {f}: drive {d} against W (1 + mu / tan(lambda)) {want_drive}"
        );
        assert!(
            (fr - want_friction).abs() <= 1e-9 * want_drive,
            "frame {f}: friction {fr} against -mu W / tan(lambda) {want_friction}"
        );
    }
    println!(
        "W {w} N, tan(lambda) {tan_l}: drive {want_drive:.6} N (the textbook's turned screw \
         {textbook:.6} N), friction {want_friction:.6} N over {n} frames"
    );
    assert!(textbook > want_drive);
}

/// A drum held still by a `velocity` drive at 0 (the drive is its holding moment), a 0.1 kg
/// load hung from it on a vertical slide at `y` along the drum's axis, its cord laid at
/// `pretension` (N; 0 at rest), run until it settles.
fn drum_held(pretension: f64, y: f64) -> String {
    format!(
        r#"{{"involve_scene": 3,
 "bodies": [{{"name": "Drum", "kind": "driven", "axis": [0, 1, 0], "mass": 0.05}},
  {{"name": "W", "kind": "slide", "position": [0.01, {y}, -0.2], "mass": 0.1, "axis": [0, 0, -1]}}],
 "drives": [{{"body": "Drum", "type": "velocity", "velocity": 0}}],
 "scenario": {{"duration": 2.0, "output_rate": 10}}, "solver": {{"mode": "tendon"}},
 "tendons": {{"cables": [{{"name": "c", "EA": 200.0, "diameter": 0.0005, "damping": 0.02,
  "pretension": {pretension},
  "nodes": [{{"type": "drum", "body": "Drum", "point": [0, 0, 0], "axis": [0, 1, 0],
              "radius": 0.01, "pitch": 0.002, "wound": 3.0}},
            {{"type": "end", "body": "W", "point": [0, 0, 0]}}]}}]}}}}"#
    )
}

/// Rung AM.15 (GitHub #44's item 1, triage 0050): "Its static tension" for a cord laid at a
/// `pretension`, strain `e0 = T0 / EA`: the wound cord keeps `e0`, so a radian pays out
/// `xs / (1 + e0)` of rest length and the energy `T0^2 / (2 EA)` a rest length with it, and
/// `M = xs (T + T^2 / (2 EA) + T0^2 / (2 EA)) / (1 + e0) + T (pitch / (2 pi)) d / l`, `d` the
/// take-off's place along `axis` less the far end's.  At `e0 = 0` it is the page's laid-at-rest
/// form.  Held on three lays of one drum (at rest, at a pretension, and at the pretension with
/// the load moved along the axis so the span leans, d > 0), each settled, the holding moment
/// the drive's: the form to 1e-9 of M, the laid-at-rest form with the arm `xs / (1 + e0)` (one
/// of #44's two fits) missing the pretensioned lay by more than a thousandth, and the lean
/// adding to M.
#[test]
fn a_drum_laid_at_a_pretension_holds_its_derived_moment() {
    let (ea, radius, pitch, t0) = (200.0, 0.01, 0.002, 2.0);
    let cz = pitch / std::f64::consts::TAU;
    let xs = f64::hypot(radius, cz);
    let mut held = Vec::new();
    for (name, pre, y) in [
        ("model_drum_rest", 0.0, 0.0),
        ("model_drum_pre", t0, 0.0),
        ("model_drum_lean", t0, -0.03),
    ] {
        let ran = run_scene(name, &drum_held(pre, y));
        let (tension, span) = (ran.last("tension")[0], ran.last("length")[0]);
        let moment = -ran.last("drive")[0];
        let e0 = pre / ea;
        // the take-off at y 0 (wound 3 rad from an anchor laid at 0), the far end at y
        let d = -y;
        let form = xs * (tension + tension * tension / (2.0 * ea) + pre * pre / (2.0 * ea))
            / (1.0 + e0)
            + tension * cz * d / span;
        let fit = xs / (1.0 + e0) * (tension + tension * tension / (2.0 * ea));
        println!(
            "{name}: T {tension:.9} N, M {moment:.9e} N m, the form {form:.9e}, the arm's fit \
             {fit:.9e}"
        );
        assert!(
            (moment - form).abs() <= 1e-9 * moment,
            "{name}: M {moment} against {form}"
        );
        // #44's other fit, the arm at the span's strain
        let fit_strain = tension * xs * (1.0 + tension / ea) / (1.0 + e0);
        if name == "model_drum_pre" {
            assert!((moment - fit).abs() > 1e-3 * moment, "{name}: {fit}");
            assert!(
                (moment - fit_strain).abs() > 1e-3 * moment,
                "{name}: {fit_strain}"
            );
        }
        held.push((moment, tension));
    }
    // the lean adds: more than the same pretension's square span
    assert!(held[2].0 > held[1].0, "{held:?}");
}

/// Rung AM.15 (GitHub #44's item 3, triage 0050): at a catch of a lossy mesh whose `body_a` a
/// table gives, the drive does the catch's work with the loss's factor, `(1 + c) J w^2`, and
/// `slide` books none of it, so `balance` holds `(1/2 + c) J w^2`: the catch's `J w^2 / 2` and
/// the mesh's `c J w^2`, the latter in no account.  `tests/cases/coupling_catch_loss` (a
/// crank on an `angle` table catching a sash through its backlash, efficiency 0.8, so c =
/// 1 / 0.8 - 1) with the sash's joint friction taken out, so nothing else books: past the
/// catch, at the sash's steady rate w, `kinetic` is `J w^2 / 2`, `in` is `(1 + c) J w^2`
/// and `balance` `(1/2 + c) J w^2`, each to a thousandth of `J w^2` (the crank's own kinetic
/// energy, 7.7e-5 J at its table's rate, is within it), `slide` under a micro-joule.
#[test]
fn a_tables_catch_through_a_lossy_mesh_leaves_its_loss_in_balance() {
    let raw =
        std::fs::read_to_string(root().join("tests/cases/coupling_catch_loss/scene.json")).unwrap();
    let scene = loads(&raw).unwrap();
    let get = |j: &Json, path: &[&str]| -> f64 {
        let mut x = j;
        for k in path {
            x = match (k.parse::<usize>(), x) {
                (Ok(i), Json::Array(v)) => &v[i],
                _ => x.get(k).unwrap(),
            };
        }
        x.as_f64().unwrap()
    };
    // the sash: its inertia about its hinge's axis (z), its own and its mass's at the com
    // the sash by its name (rung AN.6: `involve migrate` dropped the case's stay and the Frame
    // and Bracket only it named)
    let sash = body(&scene, "Sash");
    let mass = get(sash, &["mass"]);
    let (cx, cy) = (get(sash, &["com", "0"]), get(sash, &["com", "1"]));
    let inertia = get(sash, &["inertia", "2", "2"]) + mass * (cx * cx + cy * cy);
    let c = 1.0 / get(&scene, &["couplings", "0", "efficiency"]) - 1.0;
    // the sash's joint friction taken out: the case's `joints` entry
    let (from, to) = (
        raw.find("\"joints\"").unwrap(),
        raw.find("\"couplings\"").unwrap(),
    );
    let text = format!("{}{}", &raw[..from], &raw[to..]);
    let ran = run_scene("model_catch_loss", &text);
    let names = ran.names("energy");
    let col = |k: &str| {
        let i = names.iter().position(|n| n == k).unwrap();
        ran.last("energy")[i]
    };
    let w = ran.last("v")[1];
    let jw2 = inertia * w * w;
    let (kinetic, input, balance, slide) =
        (col("kinetic"), col("in"), col("balance"), col("slide"));
    println!(
        "J {inertia} kg m^2, c {c}, w {w:.9} rad/s: kinetic {kinetic:.6} (J w^2 / 2 {:.6}), in \
         {input:.6} ((1 + c) J w^2 {:.6}), balance {balance:.6} ((1/2 + c) J w^2 {:.6}), slide \
         {slide:.3e}",
        jw2 / 2.0,
        (1.0 + c) * jw2,
        (0.5 + c) * jw2
    );
    assert!((kinetic - jw2 / 2.0).abs() <= 1e-3 * jw2, "{kinetic}");
    assert!((input - (1.0 + c) * jw2).abs() <= 1e-3 * jw2, "{input}");
    assert!((balance - (0.5 + c) * jw2).abs() <= 1e-3 * jw2, "{balance}");
    assert!(slide.abs() < 1e-6, "{slide}");

    // the corner: the table at a fifth of its rate to half its time (the catch at that rate,
    // the mesh then seated), then at its rate; the corner's step books `c J w2 (w2 - w1)` in
    // `slide` and leaves `J (w2 - w1)^2 / 2` in `balance`
    let rows = scene.get("drives").unwrap();
    let Json::Array(drives) = rows else { panic!() };
    let last = get(&drives[0], &["angle", "1", "1"]);
    let slow = last / 5.0;
    let half = slow / 2.0;
    let cornered = text.replacen(
        &format!("{last}"),
        &format!("{half}\n    ],\n    [\n     1,\n     {}", half + last / 2.0),
        1,
    );
    let cornered = cornered.replacen("     1,\n     ", "     0.5,\n     ", 1);
    let ran = run_scene("model_corner_loss", &cornered);
    let names = ran.names("energy");
    let at = |f: usize, k: &str| ran.row("energy", f)[names.iter().position(|n| n == k).unwrap()];
    let (w1, w2) = (ran.row("v", 490)[1], ran.row("v", 520)[1]);
    let dslide = at(520, "slide") - at(490, "slide");
    let dbalance = at(520, "balance") - at(490, "balance");
    let (want_slide, want_balance) = (
        c * inertia * w2 * (w2 - w1),
        inertia * (w2 - w1) * (w2 - w1) / 2.0,
    );
    println!(
        "the corner: w {w1:.6} to {w2:.6} rad/s: slide {dslide:.6} (c J w2 (w2 - w1) \
         {want_slide:.6}), balance {dbalance:.6} (J (w2 - w1)^2 / 2 {want_balance:.6})"
    );
    assert!((dslide - want_slide).abs() <= 1e-3 * want_slide, "{dslide}");
    assert!(
        (dbalance - want_balance).abs() <= 1e-2 * want_balance,
        "{dbalance}"
    );
}

/// Rung AM.15 (GitHub #44's item 12, triage 0050): a pawl that rides the holding face down
/// writes no `law_open` and no `law_close`, as `docs/outputs.md` and "The events" say: a spell
/// is the follower off its table.  `tests/cases/ratchet_clicks` with its wheel turned three
/// teeth in its table's time (an eighth of its rate), each tooth's back face drawn from 0.3
/// rad to the period (the case's falls in its last 0.005 rad), and its pawl's spring ten times
/// as stiff: the pawl follows every back face down to its root, so its coordinate drops
/// from the crest to the root at each tooth (three drops) and events.csv has no law row.
#[test]
fn a_pawl_riding_its_face_down_writes_no_law_events() {
    // (rung AN.6) the edits made on the case's one line
    let raw = one_line("tests/cases/ratchet_clicks/scene.json");
    let edit = |text: &str, from: &str, to: &str| {
        assert_eq!(text.matches(from).count(), 1, "{from}");
        text.replace(from, to)
    };
    let period = std::f64::consts::PI / 6.0;
    let teeth = 3.0;
    // the table's two rows at its last angle
    assert_eq!(raw.matches("12.566370614359172").count(), 2);
    let mut text = raw.replace("12.566370614359172", &format!("{}", teeth * period));
    text = edit(&text, "[0.5185987755982988, 0.2]", "[0.3, 0.2]");
    text = edit(&text, "\"stiffness\": 0.005", "\"stiffness\": 0.05");
    let ran = run_scene("model_pawl_rides", &text);
    assert!(
        !ran.events.contains(",law_"),
        "a riding pawl wrote law events: {}",
        ran.events
    );
    let dofs = ran.names("dofs");
    let pawl = dofs.iter().position(|d| d == "Pawl").unwrap();
    let n = ran
        .arrays
        .iter()
        .find(|(name, _, _)| name == "q")
        .map(|(_, shape, _)| shape[0])
        .unwrap();
    // a drop: the pawl high on a face (over three quarters of the rise) and then near its root
    // (under a quarter)
    let (mut drops, mut high) = (0, false);
    for f in 0..n {
        let q = ran.row("q", f)[pawl];
        if q > 0.15 {
            high = true;
        } else if high && q < 0.05 {
            drops += 1;
            high = false;
        }
    }
    println!("{drops} drops of the pawl over {n} frames, no law event");
    assert_eq!(drops, 3);
}

/// `text` with its runs of whitespace made one space (a phrase the page
/// wraps across lines reads as it is written).
fn flat_text(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A number written as the page writes a length or a count: rounded to the
/// nanometre (a sum of two floats, 0.01 + 0.0008, reads 0.0108) and in
/// Rust's shortest form (35, 0.0108, 10.8).
fn tidy(x: f64) -> String {
    format!("{}", (x * 1e9).round() / 1e9)
}

/// `x` as Python's `repr` writes a small float, and the scene file does
/// (`1.462e-05`): the exponent of two digits at least.
fn py_small(x: f64) -> String {
    let s = format!("{x:e}");
    let (m, e) = s.split_once('e').unwrap();
    let e: i32 = e.parse().unwrap();
    format!("{m}e{}{:02}", if e < 0 { '-' } else { '+' }, e.abs())
}

/// Whether `computed` is `written` to the digits `written` has (half a unit
/// of its last significant digit): a scene's inertia rounded by the script
/// that printed it (`.4g`).
fn to_its_digits(written: f64, computed: f64) -> bool {
    let s = format!("{written:e}");
    let (m, e) = s.split_once('e').unwrap();
    let digits = m.split_once('.').map_or(0, |(_, f)| f.len());
    let e: i32 = e.parse().unwrap();
    (written - computed).abs() <= 0.5 * 10f64.powi(e - i32::try_from(digits).unwrap())
}

/// A closed mesh's mass properties at `density` (kg/m^3): its mass, its
/// centre of mass and its inertia about it (kg m^2), by the signed
/// tetrahedra from the origin to each facet (Mirtich 1996; the design
/// check's `volume` is the same divergence theorem).
#[allow(
    clippy::many_single_char_names,
    reason = "a facet's corners a, b, c and their sum s, as the formula writes them"
)]
fn mass_properties(
    mesh: &involve_scene::stl::Mesh,
    density: f64,
) -> (f64, [f64; 3], [[f64; 3]; 3]) {
    let mut vol = 0.0;
    let mut first = [0.0; 3];
    let mut second = [[0.0; 3]; 3];
    for f in &mesh.faces {
        let [a, b, c] = f.map(|i| mesh.vertices[i as usize]);
        let cross = [
            b[1] * c[2] - b[2] * c[1],
            b[2] * c[0] - b[0] * c[2],
            b[0] * c[1] - b[1] * c[0],
        ];
        let v = (a[0] * cross[0] + a[1] * cross[1] + a[2] * cross[2]) / 6.0;
        let s = [a[0] + b[0] + c[0], a[1] + b[1] + c[1], a[2] + b[2] + c[2]];
        vol += v;
        for i in 0..3 {
            first[i] += v * s[i] / 4.0;
            for j in 0..3 {
                second[i][j] += v / 20.0 * (a[i] * a[j] + b[i] * b[j] + c[i] * c[j] + s[i] * s[j]);
            }
        }
    }
    let com = first.map(|x| x / vol);
    let mut cov = second;
    for i in 0..3 {
        for j in 0..3 {
            cov[i][j] -= vol * com[i] * com[j];
        }
    }
    let tr = cov[0][0] + cov[1][1] + cov[2][2];
    let mut inertia = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            inertia[i][j] = density * (if i == j { tr } else { 0.0 } - cov[i][j]);
        }
    }
    (density * vol, com, inertia)
}

/// The value a line `NAME = VALUE` (or `A, B = X, Y`) of a script gives
/// `name`, read from its text.
fn script_value(script: &str, name: &str) -> f64 {
    for line in script.lines() {
        let Some((names, values)) = line.split_once(" = ") else {
            continue;
        };
        let names: Vec<&str> = names.split(',').map(str::trim).collect();
        let values: Vec<&str> = values
            .split('#')
            .next()
            .unwrap()
            .split(',')
            .map(str::trim)
            .collect();
        if names.len() == values.len()
            && let Some(i) = names.iter().position(|n| *n == name)
            && let Ok(x) = values[i].parse()
        {
            return x;
        }
    }
    panic!("the script gives no {name}")
}

/// The level rows (`REFUSE`, `WARN`, `NOTED`) of `involve check`'s table,
/// each a line, its time column dropped.
fn check_rows(out: &str) -> Vec<String> {
    out.lines()
        .filter(|l| {
            let w = l.split_whitespace().next().unwrap_or("");
            ["REFUSE", "WARN", "NOTED"].contains(&w)
        })
        .map(flat_text)
        .collect()
}

/// `involve check` on the repository's scene `rel` (its meshes beside it).
fn check_file(rel: &str) -> (Option<i32>, String) {
    let o = Command::new(BIN)
        .arg("check")
        .arg(root().join(rel))
        .output()
        .unwrap();
    (
        o.status.code(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
    )
}

/// `involve check` on the docs example `name` copied into a scratch folder
/// with its scene's text `edit`ed (its meshes copied beside it).
fn check_example_edited(name: &str, edit: impl Fn(&str) -> String) -> (Option<i32>, String) {
    let from = root().join("docs/examples").join(name);
    let d = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("parts-{name}"));
    for e in std::fs::read_dir(&from).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "stl") {
            std::fs::copy(&p, d.join(p.file_name().unwrap())).unwrap();
        }
    }
    let scene = std::fs::read_to_string(from.join("scene.json")).unwrap();
    let sc = d.join("scene.json");
    std::fs::write(&sc, edit(&scene)).unwrap();
    let o = Command::new(BIN).arg("check").arg(&sc).output().unwrap();
    let r = (
        o.status.code(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
    );
    let _ = std::fs::remove_dir_all(&d);
    r
}

/// The item of the scene `sc`'s list `list` named `name`.
fn named_item<'a>(sc: &'a Json, list: &str, name: &str) -> &'a Json {
    let Some(Json::Array(xs)) = sc.get(list) else {
        panic!("no {list}")
    };
    xs.iter()
        .find(|x| x.get("name").and_then(Json::as_str) == Some(name))
        .unwrap_or_else(|| panic!("no {list} {name}"))
}

/// Rung AN.14 (2.0.0's item 6): `docs/building-scenes.md`'s "The scene as
/// the parts" states no number of its own.  Each one is derived here, from
/// a docs example's scene, mesh or script, from `involve limits --json`, or
/// from the worked example's inputs (a steel wire's moduli and sizes, the
/// test's constants below), and the page must say each in the phrase built
/// here; then every number the section writes outside code must be one of
/// these phrases' numbers, so a number typed in, or one gone stale, fails.
/// What the section says the code does is run: the coil sizes it derives
/// pass the design check on the two examples' scenes as they do without
/// them, a mass off its mesh is warned by the row it names, `involve
/// guides` prints the patch names it quotes and no mass, the three NOTED
/// rows say the words it quotes, and an `interference` WARN is one.
#[test]
#[allow(
    clippy::too_many_lines,
    clippy::many_single_char_names,
    clippy::similar_names,
    reason = "one section of the page, read top to bottom, each part's numbers beside its phrase, \
              named by the formulas' own letters (k, n, l, w, t)"
)]
fn the_scene_as_the_parts_states_only_numbers_its_examples_give() {
    // the worked example's inputs: a steel spring wire's shear and Young's moduli (Shigley's
    // table A-5, carbon steel), and the wire and the coil chosen for each spring
    const G: f64 = 79.3e9;
    const E: f64 = 207e9;
    const WIRE: f64 = 0.8e-3;
    const MEAN: f64 = 10e-3;
    const TORSION_WIRE: f64 = 0.5e-3;
    const TORSION_MEAN: f64 = 6e-3;
    let page = std::fs::read_to_string(root().join("docs/building-scenes.md")).unwrap();
    let at = page
        .find("\n## The scene as the parts\n")
        .expect("building-scenes.md has \"The scene as the parts\"");
    let rest = &page[at + 1..];
    let sec = &rest[..rest[3..].find("\n## ").map_or(rest.len(), |e| e + 3)];
    let flat = flat_text(sec);
    let mut phrases: Vec<String> = Vec::new();
    let limits = limits_doc();
    let lim = |k: &str| resolve(&limits, k).unwrap().0;

    // the formulas, the ones computed below
    for f in [
        "`k = G d^4 / (8 D^3 n)`",
        "`k = E d^4 / (64 D n)`",
        "`k = E b t^3 / (12 L)`",
        "n = G d^4 / (8 D^3 k)",
        "n = E d^4 / (64 D k)",
    ] {
        phrases.push(f.into());
    }

    // a part's mesh is the part: 17-latch's lid, from its script, its mesh and its scene
    let latch = root().join("docs/examples/17-latch");
    let script = std::fs::read_to_string(latch.join("make_meshes.py")).unwrap();
    let density = script_value(&script, "ALUMINIUM");
    let (l, w, t) = (
        script_value(&script, "LENGTH"),
        script_value(&script, "WIDTH"),
        script_value(&script, "THICK"),
    );
    let sc = loads(&std::fs::read_to_string(latch.join("scene.json")).unwrap()).unwrap();
    let lid = body(&sc, "Lid");
    let mass = lid.get("mass").and_then(Json::as_f64).unwrap();
    let Some(Json::Array(rows)) = lid.get("inertia") else {
        panic!("the lid's inertia")
    };
    let inertia: Vec<Vec<f64>> = rows
        .iter()
        .map(|r| match r {
            Json::Array(xs) => xs.iter().map(|x| x.as_f64().unwrap()).collect(),
            _ => panic!("an inertia row"),
        })
        .collect();
    let mesh = involve_scene::stl::load_stl(latch.join("lid.stl")).unwrap();
    let (m, _, i) = mass_properties(&mesh, density);
    assert!(
        to_its_digits(mass, m),
        "the lid's mass {mass} is not its mesh's at {density} kg/m^3, {m}"
    );
    assert!(to_its_digits(mass, density * l * w * t), "the plate's");
    let biggest = (0..3).map(|k| i[k][k]).fold(0.0, f64::max);
    for r in 0..3 {
        for c in 0..3 {
            if r == c {
                assert!(
                    to_its_digits(inertia[r][c], i[r][c]),
                    "the lid's inertia [{r}][{c}] {} is not its mesh's, {}",
                    inertia[r][c],
                    i[r][c]
                );
            } else {
                assert_eq!(inertia[r][c], 0.0);
                assert!(i[r][c].abs() < 1e-9 * biggest, "{r}{c}: {}", i[r][c]);
            }
        }
    }
    let line = script
        .lines()
        .find(|l| l.starts_with("ALUMINIUM = "))
        .unwrap();
    phrases.push(format!("(`{line}`)"));
    phrases.push(format!(
        "an aluminium plate (`{line}`) {} m long, {} m wide and {} m thick",
        tidy(l),
        tidy(w),
        tidy(t)
    ));
    phrases.push(format!(
        "its mass is {} kg and its inertia's diagonal {}, {} and {} kg m^2",
        tidy(mass),
        py_small(inertia[0][0]),
        py_small(inertia[1][1]),
        py_small(inertia[2][2])
    ));
    phrases.push(format!(
        "under {} or over {} kg/m^3 is a WARN (`body Lid/density`",
        lim("design.density_least"),
        lim("design.density_most")
    ));
    // ... and the row it names is the check's, for a lid a thousand times too heavy
    let (_, out) = check_example_edited("17-latch", |s| {
        swapped(
            s,
            &format!("\"mass\": {mass}"),
            &format!("\"mass\": {}", mass * 1e3),
        )
    });
    assert!(
        check_rows(&out)
            .iter()
            .any(|r| r.starts_with("WARN plausible body Lid/density")),
        "{out}"
    );

    // the real spring: 10-spring's return spring and 22-lid's torsion spring
    let spring_sc =
        loads(&std::fs::read_to_string(root().join("docs/examples/10-spring/scene.json")).unwrap())
            .unwrap();
    let ret = named_item(&spring_sc, "springs", "return");
    let k = ret.get("stiffness").and_then(Json::as_f64).unwrap();
    let min_length = ret.get("min_length").and_then(Json::as_f64).unwrap();
    let n = G * WIRE.powi(4) / (8.0 * MEAN.powi(3) * k);
    let turns = format!("{n:.1}");
    let turns_given: f64 = turns.parse().unwrap();
    let outer = MEAN + WIRE;
    let end = lim("design.spring_end_coils");
    let solid = (turns_given + end) * WIRE;
    assert!(solid < min_length, "{solid} m solid, {min_length} m least");
    assert!(WIRE < lim("design.spring_wire_share") * outer);
    phrases.push(format!("asks for {} N/m", tidy(k)));
    phrases.push(format!(
        "G {} GPa, {} mm across, on a coil {} mm across its middle ({} mm outside), that is n = \
         G d^4 / (8 D^3 k) = {turns} active turns",
        tidy(G / 1e9),
        tidy(WIRE * 1e3),
        tidy(MEAN * 1e3),
        tidy(outer * 1e3)
    ));
    let sizes = format!(
        "\"diameter\": {}, \"wire_diameter\": {}, \"turns\": {turns}",
        tidy(outer),
        tidy(WIRE)
    );
    phrases.push(format!(
        "`\"diameter\": {}`, `\"wire_diameter\": {}`, `\"turns\": {turns}`",
        tidy(outer),
        tidy(WIRE)
    ));
    phrases.push(format!(
        "({turns} + {end} end coils) x {} mm = {:.1} mm, is under its `min_length`, {} mm",
        tidy(WIRE * 1e3),
        solid * 1e3,
        tidy(min_length * 1e3)
    ));
    let (code, plain) = check_example_edited("10-spring", str::to_string);
    let (code_sized, sized) = check_example_edited("10-spring", |s| {
        swapped(
            s,
            "\"name\": \"return\",",
            &format!("\"name\": \"return\", {sizes},"),
        )
    });
    assert_eq!(code, Some(0), "{plain}");
    assert_eq!(code_sized, Some(0), "{sized}");
    assert_eq!(check_rows(&sized), check_rows(&plain), "{sized}");

    let lid_sc =
        loads(&std::fs::read_to_string(root().join("docs/examples/22-lid/scene.json")).unwrap())
            .unwrap();
    let torsion = named_item(&lid_sc, "springs", "torsion");
    let kt = torsion.get("stiffness").and_then(Json::as_f64).unwrap();
    let nt = E * TORSION_WIRE.powi(4) / (64.0 * TORSION_MEAN * kt);
    let nt_text = format!("{nt:.2}");
    phrases.push(format!(
        "(`examples/22-lid/`, {} N m/rad) in steel wire, E {} GPa, {} mm across, on a coil {} mm \
         across its middle, is n = E d^4 / (64 D k) = {nt_text} turns",
        tidy(kt),
        tidy(E / 1e9),
        tidy(TORSION_WIRE * 1e3),
        tidy(TORSION_MEAN * 1e3)
    ));
    let (code, plain) = check_example_edited("22-lid", str::to_string);
    let (code_sized, sized) = check_example_edited("22-lid", |s| {
        swapped(
            s,
            "\"name\": \"torsion\",",
            &format!(
                "\"name\": \"torsion\", \"diameter\": {}, \"wire_diameter\": {}, \"turns\": \
                 {nt_text},",
                tidy(TORSION_MEAN + TORSION_WIRE),
                tidy(TORSION_WIRE)
            ),
        )
    });
    assert_eq!(code_sized, code, "{sized}");
    assert_eq!(check_rows(&sized), check_rows(&plain), "{sized}");

    // each form the format has, named as the scene writes it
    let form = involve_scene::format::FIELDS
        .iter()
        .find(|f| f.path == "springs[].form")
        .unwrap();
    let forms: Vec<&str> = form.ty.split('"').skip(1).step_by(2).collect();
    assert_eq!(forms.len(), 4, "{}", form.ty);
    for f in forms {
        phrases.push(format!("`\"{f}\"`"));
    }

    // symbols on the faces: the patch names `involve guides` prints, and no mass
    let o = Command::new(BIN)
        .args(["guides", "--json"])
        .arg(root().join("docs/examples/8-mesh/post.stl"))
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0));
    let fitted = loads(&String::from_utf8(o.stdout).unwrap()).unwrap();
    let Some(Json::Array(guides)) = fitted.get("guides") else {
        panic!("involve guides --json: its guides")
    };
    for name in ["face-2", "cylinder-1"] {
        assert!(
            guides
                .iter()
                .any(|g| g.get("name").and_then(Json::as_str) == Some(name)),
            "involve guides names no {name}"
        );
        phrases.push(format!("`{name}`"));
    }
    let Json::Object(keys) = &fitted else {
        panic!("an object")
    };
    assert!(
        keys.iter()
            .all(|(k, _)| !["mass", "inertia", "volume"].contains(&k.as_str())),
        "involve guides prints a mass now: the page says it prints none"
    );
    phrases.push("the `shape` it is; it prints no mass".into());

    // the three NOTED rows, in their words, and an interference WARN
    for (rel, words) in [
        (
            "tests/design/noted/law_no_point/scene.json",
            "the profile is drawn from the follower's origin; give `point`",
        ),
        (
            "tests/design/noted/force_point_off/scene.json",
            "its point_a is outside every mesh of",
        ),
        (
            "tests/design/noted/cord_touches_nothing/scene.json",
            "every node is on a fixed body and outside every mesh: the cord pulls nothing and \
             touches no part",
        ),
    ] {
        let (code, out) = check_file(rel);
        assert_eq!(code, Some(0), "{rel}: {out}");
        let rows = check_rows(&out);
        assert!(
            rows.iter()
                .any(|r| r.starts_with("NOTED") && r.contains(words)),
            "{rel}: {out}"
        );
        phrases.push(format!("\"{words}"));
    }
    let (_, out) = check_file("tests/design/interference/shaft_through_wall/scene.json");
    assert!(
        check_rows(&out)
            .iter()
            .any(|r| r.starts_with("WARN interference Frame|Shaft") && r.contains("deep")),
        "{out}"
    );
    phrases.push("no `interference` WARN".into());

    // one clean cycle: 17-latch's duty table ends where its run does
    let Some(Json::Array(drives)) = sc.get("drives") else {
        panic!("17-latch's drives")
    };
    let Some(Json::Array(duty)) = drives[0].get("duty") else {
        panic!("17-latch's duty")
    };
    let last = match duty.last() {
        Some(Json::Array(row)) => row[0].as_f64().unwrap(),
        _ => panic!("a duty row"),
    };
    let duration = sc
        .get("scenario")
        .and_then(|s| s.get("duration"))
        .and_then(Json::as_f64)
        .unwrap();
    assert_eq!(last, duration, "17-latch's duty table ends at its duration");
    phrases.push(format!(
        "to its last row at {} s, and the scene's `duration` is {} s",
        tidy(last),
        tidy(duration)
    ));

    let mut allowed: Vec<f64> = Vec::new();
    for p in &phrases {
        assert!(
            flat.contains(&flat_text(p)),
            "docs/building-scenes.md's \"The scene as the parts\" does not say {p:?}"
        );
        allowed.extend(numbers_in(p).into_iter().map(|(_, x)| x));
        allowed.extend(numbers_in(&outside_code(p)).into_iter().map(|(_, x)| x));
    }
    for (s, x) in numbers_in(&outside_code(sec)) {
        assert!(
            allowed.contains(&x),
            "\"The scene as the parts\" writes {s}, a number no phrase of this test derives"
        );
    }
    println!(
        "The scene as the parts: {} phrases held, {} numbers on the section, each derived",
        phrases.len(),
        numbers_in(&outside_code(sec)).len()
    );
}
