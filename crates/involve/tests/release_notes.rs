//! The release body (rung E.5, 1.6.0): CI's publish job sends the
//! version's own `CHANGELOG.md` section as the release's notes, cut by
//! `tools/release_notes.sh`.  1.5.0's job sent the whole file (132,359
//! characters) and GitHub refused it, over its limit of
//! [`GITHUB_BODY_LIMIT`] characters ("body is too long", HTTP 422); this
//! test runs the script on the workspace's version in the fast tier, so a
//! release whose section is missing, empty or too long fails here by name
//! before its tag is pushed.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// GitHub's largest release body, in characters (its API's 422 above it).
/// The script's own `LIMIT` must say the same: [`the_script_states_the_limit`].
const GITHUB_BODY_LIMIT: usize = 125_000;

fn root() -> PathBuf {
    involve_testkit::repo_root()
}

/// `tools/release_notes.sh VERSION [CHANGELOG]`.
fn notes(version: &str, changelog: Option<&Path>) -> Output {
    let mut c = Command::new("bash");
    c.arg(root().join("tools/release_notes.sh")).arg(version);
    if let Some(p) = changelog {
        c.arg(p);
    }
    c.output().expect("bash runs")
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

/// The workspace's version: the release this tree is (Cargo.toml's
/// `[workspace.package]`, which every crate inherits).
const VERSION: &str = env!("CARGO_PKG_VERSION");

#[test]
fn the_release_body_is_this_versions_section_within_githubs_limit() {
    let o = notes(VERSION, None);
    assert_eq!(
        o.status.code(),
        Some(0),
        "tools/release_notes.sh {VERSION}: the release body CI's publish job sends: {}",
        text(&o.stderr)
    );
    let body = text(&o.stdout);
    let chars = body.chars().count();
    println!(
        "the release body for {VERSION}: {chars} characters, GitHub's limit {GITHUB_BODY_LIMIT}"
    );
    assert!(
        body.starts_with(&format!("## {VERSION} - ")),
        "the body starts at the version's heading: {}",
        body.lines().next().unwrap_or("")
    );
    assert!(
        chars <= GITHUB_BODY_LIMIT,
        "the {VERSION} section is {chars} characters, over GitHub's {GITHUB_BODY_LIMIT}"
    );
    // the section alone: no other version's heading in it
    let headings = body.lines().filter(|l| l.starts_with("## ")).count();
    assert_eq!(headings, 1, "one version's heading in the body");
    // the whole CHANGELOG is what 1.5.0's job sent; the section is less
    let whole = std::fs::read_to_string(root().join("CHANGELOG.md")).unwrap();
    assert!(chars < whole.chars().count());
    // it is the file's text from the heading to the next, verbatim
    assert!(
        whole.contains(body.trim_end()),
        "the body is the file's own text"
    );
}

#[test]
fn the_script_states_the_limit() {
    let s = std::fs::read_to_string(root().join("tools/release_notes.sh")).unwrap();
    assert!(
        s.lines().any(|l| l == format!("LIMIT={GITHUB_BODY_LIMIT}")),
        "tools/release_notes.sh's LIMIT is GitHub's {GITHUB_BODY_LIMIT}"
    );
    // CONTRIBUTING.md's "Releases" quotes it with a thousands comma
    let readme = std::fs::read_to_string(root().join("CONTRIBUTING.md")).unwrap();
    let quoted = format!(
        "{},{:03} characters",
        GITHUB_BODY_LIMIT / 1000,
        GITHUB_BODY_LIMIT % 1000
    );
    assert!(readme.contains(&quoted), "CONTRIBUTING.md says {quoted:?}");
}

#[test]
fn ci_publishes_the_section_not_the_file() {
    let ci = std::fs::read_to_string(root().join(".github/workflows/ci.yml")).unwrap();
    assert!(
        !ci.contains("--notes-file CHANGELOG.md"),
        "ci.yml sends the whole CHANGELOG as the release body (1.5.0's 422)"
    );
    assert!(
        ci.contains("tools/release_notes.sh"),
        "ci.yml's publish job cuts the body with tools/release_notes.sh"
    );
}

#[test]
fn a_missing_empty_or_too_long_section_is_refused_by_name() {
    let tmp = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "release-notes");
    let write = |name: &str, body: &str| -> PathBuf {
        let p = tmp.join(name);
        std::fs::write(&p, body).unwrap();
        p
    };
    let refused = |o: &Output, words: &str| {
        assert_eq!(o.status.code(), Some(65), "{}", text(&o.stderr));
        assert!(o.stdout.is_empty(), "nothing printed on a refusal");
        assert!(
            text(&o.stderr).contains(words),
            "{words:?} in {}",
            text(&o.stderr)
        );
    };
    let two = "# Changelog\n\n## 2.0.0 - two (tag)\n\n- b\n\n## 1.0.0 - one\n\n- a\n";
    let p = write("two.md", two);
    // the section, to the next heading, its trailing blank line dropped
    let o = notes("2.0.0", Some(&p));
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    assert_eq!(text(&o.stdout), "## 2.0.0 - two (tag)\n\n- b\n");
    // the last section, to the file's end
    assert_eq!(
        text(&notes("1.0.0", Some(&p)).stdout),
        "## 1.0.0 - one\n\n- a\n"
    );
    // a version that is a prefix of another's is not that one's section
    refused(&notes("2.0", Some(&p)), "no section \"## 2.0 - ...\"");
    refused(&notes("3.0.0", Some(&p)), "no section \"## 3.0.0 - ...\"");
    let empty = write("empty.md", "## 2.0.0 - two\n\n   \n## 1.0.0 - one\n- a\n");
    refused(&notes("2.0.0", Some(&empty)), "empty under its heading");
    // over the limit by one character (a two-byte one: characters, not bytes)
    let head = "## 2.0.0 - two\n";
    let fill = GITHUB_BODY_LIMIT - head.chars().count() - 1;
    let at = format!("{head}{}\n", "é".repeat(fill));
    assert_eq!(at.chars().count(), GITHUB_BODY_LIMIT);
    let o = notes("2.0.0", Some(&write("at.md", &at)));
    assert_eq!(
        o.status.code(),
        Some(0),
        "at the limit: {}",
        text(&o.stderr)
    );
    let over = format!("{head}{}\n", "é".repeat(fill + 1));
    refused(
        &notes("2.0.0", Some(&write("over.md", &over))),
        &format!(
            "{} characters, over GitHub's release body limit of {GITHUB_BODY_LIMIT}",
            GITHUB_BODY_LIMIT + 1
        ),
    );
    let _ = std::fs::remove_dir_all(&tmp);
}
