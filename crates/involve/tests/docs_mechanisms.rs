//! `docs/mechanisms.md`, "what Involve models" (goal-v1.11.0's item 5, rung
//! Q.2): the catalogue of the mechanisms a maker prints, each row's state
//! held to the ladder harness's own lists (ground rule 9: a page's facts
//! come from the code).
//!
//! The lists are read from `crates/involve/tests/ladders.rs`'s text, as
//! `files.rs` reads `RED`: `RED`'s rows (the case, the capability it waits
//! for, the field its refusal names), one a line, and `CAPABILITIES`, the
//! eleven words of the goal's item 1 and (rung AE.1, 1.21.0) a fix's, "a
//! strike on a driven follower", and (rung AF.1, 1.21.1) four more fixes,
//! each red by its own number.  The live cases are the folders under
//! `tests/cases/` less `RED`'s (`every_ladder_case_holds` holds the folders
//! and the harness's `CASES` equal, so the folders are the cases).
//!
//! The page has two tables: "The catalogue" (mechanism, capability, case or
//! cases, state) and "The ladder's other cases" (case, what it holds,
//! state).  [`mismatches`] lists every way the page and the lists differ;
//! the page is right when it lists none.  The five mismatches, each shown
//! by `the_check_fails_on_each_mismatch` on the real page changed one way:
//!
//! 1. a `RED` case missing from the page;
//! 2. a live case missing from the page;
//! 3. a name on the page that is no case (no folder under `tests/cases/`);
//! 4. a row's state not the lists' ("runs" for a live case, "waits for
//!    {capability}" for a `RED` one);
//! 5. a row's capability not the lists' (not one of `CAPABILITIES`, or,
//!    rung Q.5, several of them joined by " and ", as a case that waits
//!    for each is on `RED`; a waiting row's not its `RED` row's; a running
//!    row's not "none").
//!
//! A case named twice, a waiting row naming more than one case, and a
//! capability the page's "The capabilities" section does not name are
//! mismatches too.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    involve_testkit::repo_root()
}

fn read(rel: &str) -> String {
    let p = root().join(rel);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// The string literals of a line of Rust, in order, their escapes undone
/// (`files.rs`'s, copied: a test crate's helpers are its own).
fn string_literals(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c != '"' {
            continue;
        }
        let mut s = String::new();
        while let Some(c) = chars.next() {
            match c {
                '\\' => s.extend(chars.next()),
                '"' => break,
                c => s.push(c),
            }
        }
        out.push(s);
    }
    out
}

/// The lines of `ladders.rs` from `head` to the next line that is `];`,
/// the head's own line left out.
fn block<'a>(harness: &'a str, head: &str) -> Vec<&'a str> {
    let at = harness
        .find(head)
        .unwrap_or_else(|| panic!("ladders.rs has no `{head}`"));
    let rest = &harness[at..];
    rest[..rest.find("\n];").expect("the list's end")]
        .lines()
        .skip(1)
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("//"))
        .collect()
}

/// What the harness says: `RED` (case -> capability), `CAPABILITIES`, and
/// the folders under `tests/cases/`.
struct Lists {
    red: BTreeMap<String, String>,
    capabilities: Vec<String>,
    folders: Vec<String>,
}

fn lists() -> Lists {
    let harness = read("crates/involve/tests/ladders.rs");
    let mut red = BTreeMap::new();
    for line in block(&harness, "const RED: &[(&str, &str, &str)] = &[") {
        let cols = string_literals(line);
        assert_eq!(cols.len(), 3, "ladders.rs's RED: three columns: {line}");
        red.insert(cols[0].clone(), cols[1].clone());
    }
    let capabilities: Vec<String> = block(&harness, "const CAPABILITIES: [&str; ")
        .iter()
        .flat_map(|l| string_literals(l))
        .collect();
    assert!(
        capabilities.first().is_some_and(|c| c == "none"),
        "CAPABILITIES starts with \"none\": {capabilities:?}"
    );
    let mut folders: Vec<String> = std::fs::read_dir(root().join("tests/cases"))
        .unwrap()
        .map(|e| e.unwrap())
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    folders.sort();
    Lists {
        red,
        capabilities,
        folders,
    }
}

/// A table's rows under the page's `## {title}`: each row's cells, the
/// header and the rule left out.
fn table(page: &str, title: &str) -> Vec<Vec<String>> {
    let head = format!("## {title}\n");
    let at = page
        .find(&head)
        .unwrap_or_else(|| panic!("docs/mechanisms.md has no section {title:?}"));
    let rest = &page[at + head.len()..];
    let section = &rest[..rest.find("\n## ").unwrap_or(rest.len())];
    section
        .lines()
        .filter(|l| l.starts_with("| "))
        .skip(1)
        .map(|l| {
            l.trim_matches('|')
                .split(" | ")
                .map(|c| c.trim().to_string())
                .collect()
        })
        .collect()
}

/// The case names a cell gives, each in backticks.
fn names(cell: &str) -> Vec<String> {
    cell.split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect()
}

/// The state the lists give a case: "runs", or "waits for {capability}".
fn state_of(l: &Lists, case: &str) -> String {
    l.red
        .get(case)
        .map_or_else(|| "runs".to_string(), |c| format!("waits for {c}"))
}

/// Every way the page and the lists differ (the module's doc).
fn mismatches(page: &str, l: &Lists) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let mut named = |n: &str, out: &mut Vec<String>| {
        *seen.entry(n.to_string()).or_default() += 1;
        if !l.folders.iter().any(|f| f == n) {
            out.push(format!(
                "no case: the page names `{n}`, which is no folder under tests/cases/"
            ));
            return false;
        }
        true
    };
    // the section's words, its line breaks read as spaces
    let caps_section = table_free_section(page, "The capabilities")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    for c in &l.capabilities {
        if !caps_section.contains(c.as_str()) {
            out.push(format!(
                "capability: \"The capabilities\" does not name {c:?}"
            ));
        }
    }
    for row in table(page, "The catalogue") {
        let [mechanism, capability, cases, state] = &row[..] else {
            out.push(format!("a catalogue row of four cells: {row:?}"));
            continue;
        };
        let cases = names(cases);
        if cases.is_empty() {
            out.push(format!("no case: {mechanism:?} names no case"));
        }
        let known: Vec<&String> = cases.iter().filter(|n| named(n, &mut out)).collect();
        // (rung Q.5) a row waiting for several capabilities names each, joined by " and " as its
        // RED row does (the snap-fit's): each part one of CAPABILITIES
        if !capability
            .split(" and ")
            .all(|c| l.capabilities.iter().any(|k| k == c))
        {
            out.push(format!(
                "capability: {mechanism:?}'s {capability:?} is not one of CAPABILITIES, or several \
                 joined by \" and \""
            ));
        }
        let red: Vec<&&String> = known.iter().filter(|n| l.red.contains_key(**n)).collect();
        if red.len() > 1 || (!red.is_empty() && cases.len() > 1) {
            out.push(format!(
                "state: {mechanism:?} names a waiting case among others: one waiting case a row"
            ));
        }
        for n in &known {
            let want = state_of(l, n);
            if *state != want {
                out.push(format!(
                    "state: {mechanism:?} says {state:?}, and `{n}`'s is {want:?}"
                ));
            }
            let cap = l.red.get(*n).map_or("none", String::as_str);
            if capability != cap {
                out.push(format!(
                    "capability: {mechanism:?} says {capability:?}, and `{n}`'s is {cap:?}"
                ));
            }
        }
    }
    for row in table(page, "The ladder's other cases") {
        let [case, _, state] = &row[..] else {
            out.push(format!("an other-cases row of three cells: {row:?}"));
            continue;
        };
        for n in names(case) {
            if named(&n, &mut out) && *state != state_of(l, &n) {
                out.push(format!(
                    "state: `{n}` says {state:?}, and its is {:?}",
                    state_of(l, &n)
                ));
            }
        }
    }
    for f in &l.folders {
        match (seen.get(f), l.red.contains_key(f)) {
            (None, true) => out.push(format!("missing: RED's `{f}` is not on the page")),
            (None, false) => out.push(format!("missing: the live case `{f}` is not on the page")),
            (Some(k), _) if *k > 1 => out.push(format!("twice: `{f}` is named {k} times")),
            _ => {}
        }
    }
    out
}

/// A section's text, `## {title}` to the next `## `.
fn table_free_section<'a>(page: &'a str, title: &str) -> &'a str {
    let head = format!("## {title}\n");
    let at = page
        .find(&head)
        .unwrap_or_else(|| panic!("docs/mechanisms.md has no section {title:?}"));
    let rest = &page[at + head.len()..];
    &rest[..rest.find("\n## ").unwrap_or(rest.len())]
}

/// The catalogue's least size: goal-v1.11.0's item 1, "at least twenty
/// mechanisms a maker prints" (rung Q.7's pass line, "the page has at least
/// twenty rows"), held so the page cannot shrink under it unnoticed (moved
/// above the test's own doc at rung Q.8: Q.7's verify, minor note 2).
const CATALOGUE_AT_LEAST: usize = 20;

/// The page lists every case, each in the state and with the capability
/// the harness's lists give it.
#[test]
fn the_mechanisms_page_is_the_harness_s_lists() {
    let l = lists();
    let page = read("docs/mechanisms.md");
    let m = mismatches(&page, &l);
    let rows = table(&page, "The catalogue").len();
    println!(
        "docs/mechanisms.md: {rows} catalogue rows, {} cases, {} waiting (RED), {} mismatches",
        l.folders.len(),
        l.red.len(),
        m.len()
    );
    assert!(
        m.is_empty(),
        "docs/mechanisms.md and the harness's lists differ:\n{}",
        m.join("\n")
    );
    assert!(
        rows >= CATALOGUE_AT_LEAST,
        "docs/mechanisms.md's catalogue has {rows} rows, under the {CATALOGUE_AT_LEAST} \
         goal-v1.11.0's item 1 asks for"
    );
}

/// The check fails on each of the five mismatches (the module's doc), each
/// made on the real page: a `RED` case's row taken out, a live case's row
/// taken out, a case renamed to no case, a waiting row's state written
/// "runs", and a waiting row's capability written as another, and (rung
/// Q.6) a row waiting for two whose second is written as no capability
/// ("the gears"; rung Y.1: written on a waiting row of one, as no `RED`
/// case waits for two now).  Each must give a mismatch of its kind naming the case,
/// or the capability that is none.
///
/// Rung AD.4 (1.20.0): `RED` emptied, the bumper's case the last to leave
/// it.  The mismatches of a waiting row are made on a staged page and
/// lists: `bumper_settle` put back on a copy of `RED` waiting for a force
/// law, its row written as a waiting row, the pair first held to have no
/// mismatch (so each change below is the one mismatch it makes), so the
/// check stays tested until the next case written red is on `RED` again.
#[test]
fn the_check_fails_on_each_mismatch() {
    let mut l = lists();
    let mut page = read("docs/mechanisms.md");
    let row_in = |page: &str, case: &str| -> String {
        page.lines()
            .find(|line| line.starts_with("| ") && names(line).iter().any(|n| n == case))
            .unwrap_or_else(|| panic!("the page has no row naming `{case}`"))
            .to_string()
    };
    if l.red.is_empty() {
        let (case, cap) = ("bumper_settle", "a force law");
        assert!(
            l.capabilities.iter().any(|c| c == cap),
            "{cap:?} is one of CAPABILITIES"
        );
        let row = row_in(&page, case);
        let waiting = row.replacen("| none |", &format!("| {cap} |"), 1).replacen(
            "| runs |",
            &format!("| waits for {cap} |"),
            1,
        );
        assert_ne!(row, waiting, "{case}'s row written as waiting");
        page = page.replace(&row, &waiting);
        l.red.insert(case.to_string(), cap.to_string());
        let m = mismatches(&page, &l);
        assert!(m.is_empty(), "the staged page and lists agree: {m:?}");
    }
    let row_of = |case: &str| row_in(&page, case);
    let (red, red_cap) = l.red.iter().next().expect("a RED case to test with");
    let live = l
        .folders
        .iter()
        .find(|f| !l.red.contains_key(*f))
        .expect("a live case to test with");
    let other_cap = l
        .capabilities
        .iter()
        .find(|c| *c != red_cap && *c != "none")
        .unwrap();
    let red_row = row_of(red);
    // (rung Q.6: Q.5's verify, minor note 4) a waiting row of several capabilities, one part of
    // which is no capability.  Rung Y.1: the snap-fit, the one RED case that waited for two, waits
    // for contact alone (its beam 1.14.0's joint spring), so the row of several is written on a
    // waiting row of one: its capability and "the gears", which the page's reader must split and
    // refuse whether or not any RED row has two
    let wrong_two = format!("{red_cap} and the gears");
    let cases: [(&str, String, String); 6] = [
        (
            "missing",
            page.replace(&format!("{red_row}\n"), ""),
            format!("RED's `{red}`"),
        ),
        (
            "missing",
            page.replace(&format!("{}\n", row_of(live)), ""),
            format!("live case `{live}`"),
        ),
        (
            "no case",
            page.replace(&format!("`{live}`"), "`no_such_case`"),
            "`no_such_case`".to_string(),
        ),
        (
            "state",
            page.replace(
                &red_row,
                &red_row.replace(&format!("waits for {red_cap} |"), "runs |"),
            ),
            format!("`{red}`"),
        ),
        (
            "capability",
            page.replace(
                &red_row,
                &red_row.replacen(&format!("| {red_cap} |"), &format!("| {other_cap} |"), 1),
            ),
            format!("`{red}`"),
        ),
        (
            "capability",
            page.replace(
                &red_row,
                &red_row.replacen(&format!("| {red_cap} |"), &format!("| {wrong_two} |"), 1),
            ),
            format!("{wrong_two:?} is not one of CAPABILITIES"),
        ),
    ];
    for (kind, changed, says) in cases {
        assert_ne!(changed, page, "the {kind} change changed nothing");
        let m = mismatches(&changed, &l);
        println!("{kind} ({says}): {m:?}");
        assert!(
            m.iter()
                .any(|x| x.starts_with(&format!("{kind}:")) && x.contains(&says)),
            "the page changed to a {kind} mismatch passes, or fails another way: {m:?}"
        );
    }
}

/// The page writes down what the catalogue leaves out (rung Q.5,
/// goal-v1.11.0's boundary): a mechanism whose parts meet wherever their
/// printed shapes touch needs collision between meshes, which no case
/// builds; the finding is on the page, under its own heading, naming it.
#[test]
fn the_page_writes_down_what_the_catalogue_leaves_out() {
    let page = read("docs/mechanisms.md");
    let words = table_free_section(&page, "What the catalogue leaves out")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    println!("What the catalogue leaves out: {words}");
    assert!(
        words.contains("collision between the meshes"),
        "the section names collision between meshes"
    );
}

/// A heading's anchor as a Markdown renderer makes it: lower case, its
/// spaces hyphens, every other character but a letter, a digit, `-` and
/// `_` dropped ("Force laws" is `force-laws`).
fn anchor(heading: &str) -> String {
    heading
        .trim()
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
            _ => None,
        })
        .collect()
}

/// Rung AD.8 (1.20.0's item 6): every link of the page, `[words](PAGE.md#ANCHOR)`,
/// names a page of the folder and a heading of it (the folder needs
/// nothing outside itself, so a link out of it fails here too), and each
/// catalogue row whose case gives `forces` and (rung AM.2) no law
/// (the magnet's, the damper's and the bumper's, read from the folders) links the model
/// page's "Force laws", the section whose Proved by names its case: a
/// section renamed or moved leaves no row pointing at nothing.
#[test]
fn every_link_names_a_heading_of_the_folder_and_the_force_law_rows_link_their_proof() {
    let page = read("docs/mechanisms.md");
    let mut links = 0;
    for (i, _) in page.match_indices("](") {
        let rest = &page[i + 2..];
        let target = &rest[..rest.find(')').expect("a link's target closes")];
        let (file, hash) = target
            .split_once('#')
            .unwrap_or_else(|| panic!("docs/mechanisms.md links {target:?}, not a page's heading"));
        assert!(
            !file.contains('/')
                && std::path::Path::new(file)
                    .extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("md")),
            "docs/mechanisms.md links {target:?}, not a page of the folder"
        );
        let linked = read(&format!("docs/{file}"));
        assert!(
            linked
                .lines()
                .filter_map(|l| l.strip_prefix('#'))
                .any(|h| anchor(h.trim_start_matches('#')) == hash),
            "docs/mechanisms.md links {target:?}: docs/{file} has no such heading"
        );
        links += 1;
    }
    // (rung AM.2, 1.27.0) a force law's case gives `forces` and no law: a maker's
    // mechanism cut from an exhibit (#33's wringer) carries a bumper beside the law its row is
    // about, and its row is the law's, not a force law's; (rung AM.8) nor a contact: #37's
    // gripper seats its part on a bumper beside the two pads its row is about; (rung AN.6) the
    // cases are version 19's layout, `forces`, `laws` and `contacts` each a top-level section
    let forced = |case: &str| {
        std::fs::read_to_string(root().join("tests/cases").join(case).join("scene.json"))
            .ok()
            .and_then(|t| involve_scene::json::loads(&t).ok())
            .is_some_and(|d| {
                d.get("forces").is_some() && d.get("laws").is_none() && d.get("contacts").is_none()
            })
    };
    let mut rows = 0;
    for row in table(&page, "The catalogue") {
        if names(&row[2]).iter().any(|c| forced(c)) {
            assert!(
                row[0].contains("](model.md#force-laws)"),
                "the catalogue's row {:?} names a force law's case and does not link its proof, \
                 model.md's \"Force laws\"",
                row[0]
            );
            rows += 1;
        }
    }
    assert_eq!(rows, 3, "the magnet's, the damper's and the bumper's rows");
    println!(
        "docs/mechanisms.md: {links} links, each a heading of the folder; {rows} force-law rows linking theirs"
    );
}

/// The last of `CAPABILITIES` that adds to what a scene can say (rung
/// AN.14): the ones after it are fixes of how a mechanism runs, and the
/// page says so.
const LAST_ELEMENT: &str = "a force law";

/// Rung AN.14 (2.0.0's item 6): "Where each capability is in the scene"
/// reads against the format 2.0.  Its rows are `CAPABILITIES` from the first
/// after "none" to [`LAST_ELEMENT`], in their order; each backticked name of
/// a row is a field of the format (`involve_scene::format::FIELDS`' path), a
/// value (`"screw"`) the type or the words of one of the row's fields
/// give, or an output `outputs.md` lists (`reaction_force`) or a page of
/// the folder; and every field named that is a list of its own is one of
/// the document's top-level fields.  A section renamed in the format, or a
/// capability added before the fixes, fails here.
#[test]
fn each_capability_is_named_where_the_format_has_it() {
    let l = lists();
    let page = read("docs/mechanisms.md");
    let rows = table(&page, "Where each capability is in the scene");
    let end = l
        .capabilities
        .iter()
        .position(|c| c == LAST_ELEMENT)
        .expect("CAPABILITIES names the force law");
    let want = &l.capabilities[1..=end];
    let got: Vec<&str> = rows.iter().map(|r| r[0].as_str()).collect();
    assert_eq!(got, want, "the section's capabilities");
    assert!(
        table_free_section(&page, "Where each capability is in the scene")
            .contains("The capabilities after the force law are fixes"),
        "the section says the later capabilities add no field"
    );
    let fields = involve_scene::format::FIELDS;
    let outputs = read("docs/outputs.md");
    for row in &rows {
        let named = names(&row[1]);
        let paths: Vec<_> = named
            .iter()
            .filter_map(|n| fields.iter().find(|f| f.path == n.as_str()))
            .collect();
        // a capability that is an output only says so ("no field: ...")
        assert!(
            !paths.is_empty() || row[1].starts_with("no field: "),
            "{}: names no field",
            row[0]
        );
        for n in &named {
            if fields.iter().any(|f| f.path == n.as_str()) {
                continue;
            }
            if let Some(v) = n.strip_prefix('"').and_then(|v| v.strip_suffix('"')) {
                let q = format!("\"{v}\"");
                assert!(
                    paths
                        .iter()
                        .any(|f| f.ty.contains(&q) || f.doc.contains(&q)),
                    "{}: {n} is no value of {:?}",
                    row[0],
                    paths.iter().map(|f| f.path).collect::<Vec<_>>()
                );
            } else if Path::new(n).extension().is_some_and(|x| x == "md") {
                assert!(root().join("docs").join(n).is_file(), "{}: {n}", row[0]);
            } else {
                assert!(
                    outputs.contains(&format!("| `{n}` |")),
                    "{}: {n} is no field of the format and no output",
                    row[0]
                );
            }
        }
    }
    // the lists named are top-level sections of the document
    for row in &rows {
        for n in names(&row[1]) {
            if fields.iter().any(|f| f.path == n.as_str()) && !n.contains('.') && !n.contains('[') {
                assert!(
                    involve_scene::format::SECTIONS
                        .iter()
                        .any(|(p, _, _)| *p == format!("{n}[]")),
                    "{}: {n} is not a list of its own",
                    row[0]
                );
            }
        }
    }
    println!(
        "docs/mechanisms.md: {} capabilities each where the format has it",
        rows.len()
    );
}
