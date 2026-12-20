//! `involve limits` (rung M.4a, 1.2.0; work-list item 7): the binary's
//! constants as text and as one JSON document, held to the code.
//!
//! - The document parses, holds every section, and `--json`'s text and the
//!   plain text come from the same table; an unknown argument is 64.
//! - Every `Limit` of `crates/scene/src/validate.rs` is a key of
//!   `scene_bounds` with its bounds, every constant of
//!   `crates/viewer/src/config.rs` a key of `server` with its value, and
//!   every constant of the solver's `consts.rs`, the design check, the start
//!   checks, the scene JSON's nesting, the viewer's npy header and
//!   `runctl.rs` a key somewhere (each found by reading the source, so a
//!   constant added there without a key fails here).
//! - `docs/scene-format.md`'s Bounds table holds the same numbers.
//! - `tests/limits_keys.txt` holds every key printed so far: each is still
//!   printed (never renamed or dropped), and a new one is added to it
//!   (`INVOLVE_WRITE_DOCS=1` appends, `tools/gen_format_docs.sh`).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers); a value printed by the binary is the constant to the bit"
)]

use std::process::Command;

use involve_scene::json::{Json, loads};
use involve_viewer::config;

const BIN: &str = env!("CARGO_BIN_EXE_involve");

fn root() -> std::path::PathBuf {
    involve_testkit::repo_root()
}

fn document() -> Json {
    let out = Command::new(BIN)
        .args(["limits", "--json"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    loads(&String::from_utf8(out.stdout).unwrap()).unwrap()
}

fn num(j: Option<&Json>) -> f64 {
    j.and_then(Json::as_f64)
        .unwrap_or_else(|| panic!("not a number: {j:?}"))
}

/// The names of the public constants a source file defines with one of
/// `types` (`pub const NAME: TYPE`), in order.  A private one is the
/// file's own arithmetic (an STL record's size), not a bound; the design
/// check's thresholds were made public for this (rung M.4a).
fn consts_of(file: &str, types: &[&str]) -> Vec<String> {
    let text = std::fs::read_to_string(root().join(file)).unwrap();
    text.lines()
        .filter_map(|l| {
            let rest = l.strip_prefix("pub const ")?;
            let (name, ty) = rest.split_once(':')?;
            let ty = ty.trim().split(" =").next()?.trim();
            types.contains(&ty).then(|| name.trim().to_string())
        })
        .collect()
}

/// Every `source` the document names.
fn sources(doc: &Json) -> Vec<String> {
    let Json::Object(top) = doc else { panic!() };
    let mut out = Vec::new();
    for (_, sec) in top {
        if let Json::Object(kv) = sec {
            for (_, e) in kv {
                if let Some(s) = e.get("source").and_then(Json::as_str) {
                    out.push(s.to_string());
                }
            }
        }
    }
    out
}

#[test]
fn the_document_holds_every_section_and_the_text_the_same_table() {
    let doc = document();
    assert_eq!(doc.get("involve_limits").and_then(Json::as_f64), Some(1.0));
    for sec in ["version", "scene_bounds", "scene_rules", "exit_statuses"]
        .into_iter()
        .chain(involve_cli::limits::TABLE.iter().map(|s| s.key))
    {
        assert!(doc.get(sec).is_some(), "no section {sec}");
    }
    // the version block is version --json's, its GPU probe aside
    let v = Command::new(BIN)
        .args(["version", "--json"])
        .output()
        .unwrap();
    let v = loads(&String::from_utf8(v.stdout).unwrap()).unwrap();
    for k in ["version", "commit", "target", "features"] {
        assert_eq!(doc.get("version").unwrap().get(k), v.get(k), "{k}");
    }
    // every constant of the table is a line of the text, its value beside its key
    let text = Command::new(BIN).arg("limits").output().unwrap();
    assert_eq!(text.status.code(), Some(0));
    let text = String::from_utf8(text.stdout).unwrap();
    let mut lines = 0;
    for sec in involve_cli::limits::TABLE {
        for k in sec.constants {
            let v = doc
                .get(sec.key)
                .unwrap()
                .get(k.key)
                .unwrap()
                .get("value")
                .unwrap();
            let line = text
                .lines()
                .find(|l| l.split_whitespace().next() == Some(k.key))
                .unwrap_or_else(|| panic!("no line for {}.{}", sec.key, k.key));
            let after: Vec<&str> = line.split_whitespace().skip(1).collect();
            match v {
                // a list: "1, 2, 3"
                Json::Array(xs) => {
                    let want: Vec<String> =
                        xs.iter().map(|x| format!("{}", num(Some(x)))).collect();
                    assert!(
                        line.contains(&want.join(", ")),
                        "{}.{}: {line}",
                        sec.key,
                        k.key
                    );
                }
                x => {
                    let got: f64 = after[0].parse().unwrap();
                    assert_eq!(got, num(Some(x)), "{}.{}: {line}", sec.key, k.key);
                }
            }
            lines += 1;
        }
    }
    let codes: Vec<&String> = match doc.get("exit_statuses") {
        Some(Json::Object(kv)) => kv.iter().map(|(k, _)| k).collect(),
        other => panic!("{other:?}"),
    };
    println!(
        "{lines} constants, {} scene bounds, {} exit statuses",
        involve_scene::validate::LIMITS.len(),
        codes.len()
    );
    // the exit statuses are the overview's, each listed there
    let help = Command::new(BIN).arg("--help").output().unwrap();
    let help = String::from_utf8(help.stdout).unwrap();
    for c in codes {
        assert!(
            help.contains(&format!("\n  {c} ")),
            "involve --help does not list exit status {c}"
        );
    }
    // a wrong argument is a usage error
    let bad = Command::new(BIN)
        .args(["limits", "--frob"])
        .output()
        .unwrap();
    assert_eq!(bad.status.code(), Some(64));
}

/// A help text's number as it writes it: whole below 10^15, in exponent
/// form past (`9.2e18`).
fn written(x: f64) -> String {
    if x.abs() >= 1e15 {
        format!("{x:e}")
    } else {
        format!("{x}")
    }
}

/// Numbers in a help that are not a bound of the limits table: (command,
/// "" the overview; the words), each with why.
const NOT_BOUNDS: [(&str, &str); 20] = [
    ("", "3-capstan"),      // a docs example's folder, in the overview's Try
    ("run", "512M, 16G"),   // the size syntax's examples
    ("view", "0 to 65535"), // a port number's range (TCP's 16 bits), not Involve's
    ("view", "Default: 0, a free one"), // port 0 asks the system for a free one
    ("serve", "0 to 65535"), // a port number's range (TCP's 16 bits), not Involve's
    ("serve", "(0: a free one"), // port 0 asks the system for a free one
    ("view", "3-D"),        // the view's name
    ("run", "scenario.output_rate + 1"), // the frame count's formula
    ("view", "127.0.0.1:P"), // the loopback address
    ("serve", "127.0.0.1"), // the loopback address
    ("serve", "::1"),       // the loopback address
    ("serve", "503"),       // an HTTP status
    ("serve", "SHA-256"),   // a digest's name
    ("", "x86-64: AVX2"),   // a CPU's name and feature
    ("", "UTF-8"),          // an encoding's name
    // the pack's measured share beside --no-pack (rung AG.2): a
    // measurement, not a bound, held to tests/budgets.toml's 1.22.0 comment
    // by `the_no_pack_share_is_the_budgets_measurement` below
    ("run", PACK_SHARE),
    ("export", "RFC 4180"),        // the CSV's standard (rung AG.4)
    ("export", "tension[cord:0]"), // a column's name in the claims notation, a segment's index
    // the sagitta's formula over a radius and a chord (rung AK.4; AK.2's
    // was over the dihedral)
    ("guides", "R - sqrt(R^2 - c^2 / 4)"),
    // the hint's example (rung AK.5): docs/examples/8-mesh's guide a millimetre off its post, the
    // line involve check prints, held to it by guides.rs's
    // `a_guide_off_its_mesh_names_the_cylinder_fitted_there`
    (
        "check",
        "(\"guide `bar` is 1.0e-3 m off its mesh; the cylinder fitted there has radius 0.015 \
         about (0, 1, 0)\")",
    ),
];

/// The words run's help says beside `--no-pack`, the pack's share of the
/// two budgets' instructions (rung AG.2).
const PACK_SHARE: &str = "15.9 % of r4_stroke's instructions and 12.2 % of mk2_cycle's";

/// The shares run's help quotes beside `--no-pack` are those
/// `tests/budgets.toml`'s 1.22.0 comment records (callgrind, the pack stored),
/// rounded to one place: the help's words are derived, and a re-measure
/// that edits the comment fails here until the help says it too.
#[test]
fn the_no_pack_share_is_the_budgets_measurement() {
    let toml = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/budgets.toml"),
    )
    .unwrap();
    let from = toml
        .find("the pack then counted")
        .expect("budgets.toml's 1.22.0 comment");
    // the comment's shares after the store: "(15.87 %)", "(12.21 %)"
    let shares: Vec<f64> = toml[from..]
        .split('(')
        .skip(1)
        .filter_map(|t| t.split_once(" %)").map(|(n, _)| n))
        .filter_map(|n| n.parse().ok())
        .take(2)
        .collect();
    assert_eq!(shares.len(), 2, "budgets.toml's 1.22.0 comment: {shares:?}");
    let want = format!(
        "{:.1} % of r4_stroke's instructions and {:.1} % of mk2_cycle's",
        shares[0], shares[1]
    );
    assert_eq!(PACK_SHARE, want);
    println!("run's help beside --no-pack: {want}");
}

/// Every help text writes its numbers out (a help text is a constant
/// string): each number the limits table holds is the table's (rung M.4a
/// for `involve run`; every command's from rung D.2 of 1.2.1, the
/// help being `docs/cli.md`'s source), and every other number in a help
/// is an exit status or one of the few that are not a bound (`NOT_BOUNDS`):
/// a number added to a help without its key here fails.
#[test]
#[expect(
    clippy::too_many_lines,
    clippy::many_single_char_names,
    reason = "one walk over every help text: the phrases held, the words allowed, the numbers left"
)]
fn every_helps_numbers_are_the_tables() {
    let doc = document();
    let v = |sec: &str, k: &str| {
        num(doc
            .get(sec)
            .unwrap_or_else(|| panic!("no section {sec}"))
            .get(k)
            .unwrap_or_else(|| panic!("no {sec}.{k}"))
            .get("value"))
    };
    let frames = v("run", "max_frames_default");
    let version = doc
        .get("version")
        .and_then(|x| x.get("version"))
        .and_then(Json::as_str)
        .unwrap()
        .to_string();
    // (command, "" the overview; the words its help holds, from the table)
    let held: Vec<(&str, String)> = vec![
        (
            "",
            format!("(default {})", written(v("server", "port_default"))),
        ),
        ("", format!("involve-{version}-docs.tar.gz")),
        (
            "run",
            format!("Default: {} (10^{})", written(frames), frames.log10()),
        ),
        ("run", format!("a count past 10^{}", frames.log10())),
        (
            "run",
            format!("at most {}", written(v("run", "max_frames_most"))),
        ),
        (
            "run",
            format!("with {} bits", (v("run", "max_frames_most") + 1.0).log2()),
        ),
        (
            "run",
            format!("(0 < S <= {})", written(v("run", "duration_most"))),
        ),
        (
            "run",
            format!(
                "wall-clock time (0 < S <= {})",
                written(v("run", "max_wall_most"))
            ),
        ),
        (
            "run",
            format!(
                "(at least {} byte, under {} bytes)",
                written(v("run", "max_memory_least")),
                written(v("run", "max_memory_below"))
            ),
        ),
        (
            "run",
            format!(
                "Default: {}G.",
                v("run", "max_memory_default") / f64::from(1u32 << 30)
            ),
        ),
        (
            "export",
            format!(
                "At most {} cells (involve limits: export.cells_most)",
                written(v("export", "cells_most"))
            ),
        ),
        (
            "serve",
            format!(
                "Default: INVOLVE_UI_PORT, else {}.",
                written(v("server", "port_default"))
            ),
        ),
        (
            "serve",
            format!("(1 to {})", written(v("server", "decimate_jobs_most"))),
        ),
        (
            "serve",
            format!("({} s at most)", written(v("server", "shutdown_grace"))),
        ),
        (
            "guides",
            format!(
                "turning by less than {} rad",
                written(v("fit", "curve_dihedral"))
            ),
        ),
    ];
    let statuses: Vec<String> = match doc.get("exit_statuses") {
        Some(Json::Object(kv)) => kv.iter().map(|(k, _)| k.clone()).collect(),
        other => panic!("{other:?}"),
    };
    let mut cmds = vec![("", None)];
    cmds.extend(
        involve_cli::help::COMMANDS
            .iter()
            .map(|(c, _)| (*c, Some(*c))),
    );
    let mut n_held = 0;
    for (cmd, sub) in cmds {
        let mut c = Command::new(BIN);
        c.arg("help");
        if let Some(s) = sub {
            c.arg(s);
        }
        let out = c.output().unwrap();
        assert_eq!(out.status.code(), Some(0), "involve help {cmd}");
        let flat = String::from_utf8(out.stdout)
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let mut rest = flat.clone();
        for (_, words) in held.iter().filter(|(c, _)| *c == cmd) {
            assert!(
                rest.contains(words.as_str()),
                "involve help {cmd} does not say {words:?} (the limits table's number): {flat}"
            );
            rest = rest.replace(words.as_str(), " ");
            n_held += 1;
        }
        for (_, words) in NOT_BOUNDS.iter().filter(|(c, _)| *c == cmd) {
            assert!(
                rest.contains(words),
                "involve help {cmd} no longer says {words:?}: drop it from NOT_BOUNDS"
            );
            rest = rest.replace(words, " ");
        }
        // what is left: each number an exit status, written as one is
        // (the exit status paragraph, "(2)", "exit 1")
        let tail = rest.find("exit status").map_or(rest.len(), |i| i);
        let b = rest.as_bytes();
        let mut i = 0;
        while i < b.len() {
            if b[i].is_ascii_digit() {
                let j = i + rest[i..]
                    .find(|ch: char| !ch.is_ascii_digit())
                    .unwrap_or(rest.len() - i);
                let n = &rest[i..j];
                let before = &rest[..i];
                let status_like = i >= tail
                    || (before.ends_with('(') && rest[j..].starts_with(')'))
                    || before.ends_with("exit ")
                    || before.ends_with("exits ");
                assert!(
                    status_like && statuses.iter().any(|s| s == n),
                    "involve help {cmd}: the number {n} in {:?} is neither the limits table's \
                     (held above) nor an exit status",
                    &rest[i.saturating_sub(40)..(j + 20).min(rest.len())]
                );
                i = j;
            } else {
                i += 1;
            }
        }
    }
    println!("{n_held} numbers of the help texts held to the limits table");
}

#[test]
fn every_limit_of_validate_rs_is_a_key_with_its_bounds() {
    let doc = document();
    let names = consts_of("crates/scene/src/validate.rs", &["Limit"]);
    assert!(names.len() >= 45, "{names:?}");
    let bounds = doc.get("scene_bounds").unwrap();
    for n in &names {
        let b = bounds
            .get(n)
            .unwrap_or_else(|| panic!("validate.rs's {n} is not in scene_bounds"));
        let (_, l) = involve_scene::validate::LIMITS
            .iter()
            .find(|(k, _)| k == n)
            .unwrap_or_else(|| panic!("validate.rs's {n} is not in LIMITS"));
        assert_eq!(num(b.get("low")).to_bits(), l.lo.to_bits(), "{n}.low");
        assert_eq!(num(b.get("high")).to_bits(), l.hi.to_bits(), "{n}.high");
        assert_eq!(b.get("low_inclusive"), Some(&Json::Bool(!l.open_lo)), "{n}");
        assert_eq!(b.get("unit").and_then(Json::as_str), Some(l.unit), "{n}");
    }
    let Json::Object(kv) = bounds else { panic!() };
    assert_eq!(
        kv.len(),
        names.len(),
        "scene_bounds holds a bound validate.rs does not define"
    );
    println!("{} bounds of validate.rs, each a key", names.len());
}

#[test]
#[expect(
    clippy::cast_precision_loss,
    reason = "byte counts and counts under 2^31: exact in a double"
)]
fn every_bound_of_config_rs_is_a_key_with_its_value() {
    let doc = document();
    let srcs = sources(&doc);
    let names = consts_of("crates/viewer/src/config.rs", &["usize", "u64", "Duration"]);
    assert!(names.len() >= 20, "{names:?}");
    // each value, read from the constant itself
    let value = |n: &str| -> f64 {
        match n {
            "REQUEST_LINE_MAX" => config::REQUEST_LINE_MAX as f64,
            "HEADER_LINE_MAX" => config::HEADER_LINE_MAX as f64,
            "HEADERS_MAX" => config::HEADERS_MAX as f64,
            "HEAD_MAX" => config::HEAD_MAX as f64,
            "URL_MAX" => config::URL_MAX as f64,
            "QUERY_PARAMS_MAX" => config::QUERY_PARAMS_MAX as f64,
            "QUERY_VALUE_MAX" => config::QUERY_VALUE_MAX as f64,
            "RUN_ID_MAX" => config::RUN_ID_MAX as f64,
            "DRAIN_MAX" => config::DRAIN_MAX as f64,
            "IDLE" => config::IDLE.as_secs_f64(),
            "HEAD_TIME" => config::HEAD_TIME.as_secs_f64(),
            "RESPONSE_TIME" => config::RESPONSE_TIME.as_secs_f64(),
            "WRITE_TIME" => config::WRITE_TIME.as_secs_f64(),
            "DRAIN_TIME" => config::DRAIN_TIME.as_secs_f64(),
            "SHUTDOWN_GRACE" => config::SHUTDOWN_GRACE.as_secs_f64(),
            "CONNECTIONS_MAX" => config::CONNECTIONS_MAX as f64,
            "VIEW_FIELDS_MAX" => config::VIEW_FIELDS_MAX as f64,
            "CONTAINER_TRAJECTORY_MAX" => config::CONTAINER_TRAJECTORY_MAX as f64,
            "TEXT_FILE_MAX" => config::TEXT_FILE_MAX as f64,
            "STL_BYTES_MAX" => config::STL_BYTES_MAX as f64,
            other => panic!(
                "config.rs's {other}: add it to this test's values and to the server section"
            ),
        }
    };
    let Some(Json::Object(server)) = doc.get("server") else {
        panic!()
    };
    for n in &names {
        let src = format!("crates/viewer/src/config.rs: {n}");
        let (k, e) = server
            .iter()
            .find(|(_, e)| e.get("source").and_then(Json::as_str) == Some(&src))
            .unwrap_or_else(|| panic!("config.rs's {n} is not a key of server"));
        assert_eq!(num(e.get("value")), value(n), "server.{k} ({n})");
        assert!(srcs.contains(&src));
    }
    println!(
        "{} bounds of config.rs, each a key with its value",
        names.len()
    );
}

#[test]
fn every_constant_of_the_solver_the_design_check_and_the_run_is_a_key() {
    let srcs = sources(&document());
    let numeric = ["f64", "usize", "u64", "i64", "i32", "(f64, f64)"];
    let files = [
        "crates/geom/src/consts.rs",
        "crates/design/src/bodies.rs",
        "crates/design/src/routes.rs",
        "crates/design/src/clearance.rs",
        "crates/design/src/stops.rs",
        "crates/design/src/stroke.rs",
        // rung F.3 (the owner's ruling on attempt 5's question 4): the spring's end coils and
        // the wire's share of the coil, as every other constant of the design check
        "crates/design/src/springs.rs",
        "crates/cli/src/runctl.rs",
        "crates/cli/src/lib.rs",
        "crates/scene/src/stl.rs",
        // rung M.4b (M.4a's verifier's fault 3): the start checks' constants, the scene JSON's
        // nesting, the viewer's npy header
        "crates/monitors/src/check.rs",
        "crates/monitors/src/guides.rs",
        "crates/scene/src/json.rs",
        "crates/viewer/src/npz.rs",
        // rung AK.2 (1.25.0): the fitter's rules
        "crates/geom/src/fit.rs",
        // rung AL.12 (1.26.0): the address-space reckoning's floor and figures
        "crates/output/src/address.rs",
    ];
    // public constants of those files that are arithmetic, not bounds: 2 pi and a full turn's
    // test (`guides.rs`)
    let not_bounds = ["TWO_PI", "FULL"];
    let mut n = 0;
    for f in files {
        // the exit statuses are their own section (below)
        for c in consts_of(f, &numeric)
            .into_iter()
            .filter(|c| !c.starts_with("EXIT_") && !not_bounds.contains(&c.as_str()))
        {
            let src = format!("{f}: {c}");
            assert!(
                srcs.contains(&src),
                "{src} is not a key of `involve limits`"
            );
            n += 1;
        }
    }
    println!("{n} constants of the solver, the design check, the run and the meshes, each a key");
    assert!(n >= 47, "{n}");
    // every exit status the code defines is a key of exit_statuses
    let doc = document();
    let statuses = [
        involve_cli::EXIT_STOPPED,
        involve_cli::EXIT_REFUSED,
        involve_cli::EXIT_USAGE,
        involve_cli::EXIT_DATA,
        involve_cli::EXIT_UNAVAILABLE,
        involve_cli::EXIT_BUG,
        involve_cli::EXIT_IO,
        involve_cli::runctl::EXIT_KILLED,
    ];
    let defined = consts_of("crates/cli/src/lib.rs", &["i32"]).len()
        + consts_of("crates/cli/src/runctl.rs", &["i32"]).len();
    assert_eq!(
        defined,
        statuses.len(),
        "an exit status this test does not know"
    );
    for s in statuses.iter().chain(&[0]) {
        assert!(
            doc.get("exit_statuses")
                .unwrap()
                .get(&s.to_string())
                .is_some(),
            "exit status {s} is not a key"
        );
    }
}

#[test]
fn scene_formats_bounds_are_the_same_numbers() {
    let doc = document();
    let bounds = doc.get("scene_bounds").unwrap();
    let page = std::fs::read_to_string(root().join("docs/scene-format.md")).unwrap();
    let table = &page[page.find("## Bounds").unwrap()..];
    let mut n = 0;
    for row in table
        .lines()
        .filter(|l| l.starts_with("| ") && !l.starts_with("| Name"))
    {
        let cells: Vec<&str> = row.split(" | ").collect();
        let name = cells[0].trim_start_matches("| ").trim();
        let Some(b) = bounds.get(name) else {
            panic!("docs/scene-format.md's {name} is not in scene_bounds")
        };
        // the numbers after `>=` / `>` and `<=` in the bounds' words
        let words = cells[1];
        let after = |op: &str| -> f64 {
            let i = words
                .find(op)
                .unwrap_or_else(|| panic!("{name}: no {op} in {words:?}"));
            words[i + op.len()..]
                .split_whitespace()
                .next()
                .unwrap()
                .parse()
                .unwrap()
        };
        let inclusive = b.get("low_inclusive") == Some(&Json::Bool(true));
        let low = if inclusive { after(">= ") } else { after("> ") };
        assert_eq!(low, num(b.get("low")), "{name}: low");
        assert_eq!(after("<= "), num(b.get("high")), "{name}: high");
        n += 1;
    }
    let Json::Object(kv) = bounds else { panic!() };
    assert_eq!(
        n,
        kv.len(),
        "docs/scene-format.md's Bounds table has {n} rows"
    );
    println!("docs/scene-format.md: {n} bounds, the same numbers");
}

#[test]
fn a_key_once_printed_is_never_renamed_or_dropped() {
    let p = root().join("tests/limits_keys.txt");
    let now = involve_cli::limits::keys();
    let text = std::fs::read_to_string(&p).unwrap_or_default();
    let have: Vec<&str> = text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .collect();
    if std::env::var_os("INVOLVE_WRITE_DOCS").is_some() {
        // append the new keys, never remove one
        let mut out = text.clone();
        if out.is_empty() {
            out.push_str(
                "# Every key `involve limits --json` has printed (rung M.4a, 1.2.0): a key, once\n\
                 # printed, is never renamed or dropped, since others read it.  New keys are\n\
                 # appended by tools/gen_format_docs.sh; none is ever removed.\n",
            );
        }
        for k in &now {
            if !have.contains(&k.as_str()) {
                out.push_str(k);
                out.push('\n');
            }
        }
        std::fs::write(&p, out).unwrap();
        return;
    }
    for k in &have {
        assert!(
            now.iter().any(|n| n == k),
            "{k} was printed before and is gone (renamed or dropped)"
        );
    }
    for k in &now {
        assert!(
            have.contains(&k.as_str()),
            "{k} is new: run tools/gen_format_docs.sh to add it to {}",
            p.display()
        );
    }
    println!("{} keys, none renamed or dropped", have.len());
}

/// Rung M.6 (the stranger's walk 1): the words `involve limits` prints for
/// a maker are a maker's, not the developer's.  Its `why` fields said "the
/// golden set's largest ..." and "V.2 found a position of 1e308 ...";
/// they now say "the test scenes'" and what was found, and no string of
/// the document names the golden set, a goal file or a rung (a capital letter,
/// a dot and a digit: V.2, M.4b).  Walk 2: nor a design class by its
/// number ("class 1"), as the README and the check's report name each by
/// its word.
#[test]
fn the_document_speaks_the_makers_words() {
    fn rung(s: &str) -> bool {
        let b = s.as_bytes();
        b.windows(3).enumerate().any(|(i, w)| {
            w[0].is_ascii_uppercase()
                && w[1] == b'.'
                && w[2].is_ascii_digit()
                && (i == 0 || !b[i - 1].is_ascii_alphanumeric())
        })
    }
    fn walk(v: &Json, at: &str, out: &mut Vec<String>) {
        match v {
            Json::Object(kv) => kv
                .iter()
                .for_each(|(k, x)| walk(x, &format!("{at}.{k}"), out)),
            Json::Array(xs) => xs
                .iter()
                .enumerate()
                .for_each(|(i, x)| walk(x, &format!("{at}[{i}]"), out)),
            Json::Str(s) if !at.ends_with(".source") => {
                if s.contains("golden") || s.contains("GOAL") || rung(s) || class_number(s) {
                    out.push(format!("{at}: {s}"));
                }
            }
            _ => {}
        }
    }
    // a design finding's class by its number (M.6, the stranger's walk 2:
    // "a finding (class 1)", "classes 3, 4"), where the README's table and
    // the check's report name it by its word
    fn class_number(s: &str) -> bool {
        ["class ", "classes "].iter().any(|w| {
            s.match_indices(w)
                .any(|(i, _)| s[i + w.len()..].starts_with(|c: char| c.is_ascii_digit()))
        })
    }
    let mut found = Vec::new();
    walk(&document(), "", &mut found);
    assert!(found.is_empty(), "{}", found.join("\n"));
    assert!(rung("V.2 found") && rung("(M.4b)") && !rung("1.2.0") && !rung("ABC.2"));
    assert!(class_number("a finding (class 1)") && class_number("(classes 3, 4)"));
    assert!(!class_number("a `plausible` finding") && !class_number("the class names"));
}

/// Rung F.3: `scene_written`'s sentence says a spring raises the version to
/// `SPRING_SCENE_VERSION` and a spring's size or a colour to the newest of
/// `scene_read` (1.6.0's said a spring raised it to the newest, false once
/// `APPEARANCE_SCENE_VERSION` joined the list).  The order it states is held
/// here against the constants, and the sentence against the words, so either
/// moving alone fails.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "each version's constant, its place in the order and its words in the sentence, one after the other (rung AC.2's the fifteenth)"
)]
fn the_written_versions_are_the_sentences() {
    let doc = document();
    let formats = doc.get("formats").unwrap();
    // the document's numbers are JSON's: compared as f64, each version a small integer exactly
    let read: Vec<f64> = match formats.get("scene_read").unwrap().get("value").unwrap() {
        Json::Array(a) => a.iter().map(|v| num(Some(v))).collect(),
        other => panic!("scene_read is not a list: {other:?}"),
    };
    let written = formats.get("scene_written").unwrap();
    let tendon = num(written.get("value"));
    let spring = f64::from(i32::try_from(involve_scene::SPRING_SCENE_VERSION).unwrap());
    let appearance = f64::from(i32::try_from(involve_scene::APPEARANCE_SCENE_VERSION).unwrap());
    let twist = f64::from(i32::try_from(involve_scene::TWIST_SCENE_VERSION).unwrap());
    let runner = f64::from(i32::try_from(involve_scene::RUNNER_SCENE_VERSION).unwrap());
    let coupling = f64::from(i32::try_from(involve_scene::COUPLING_SCENE_VERSION).unwrap());
    let looped = f64::from(i32::try_from(involve_scene::LOOP_SCENE_VERSION).unwrap());
    let screw = f64::from(i32::try_from(involve_scene::SCREW_SCENE_VERSION).unwrap());
    let contact = f64::from(i32::try_from(involve_scene::CONTACT_SCENE_VERSION).unwrap());
    let law = f64::from(i32::try_from(involve_scene::LAW_SCENE_VERSION).unwrap());
    let pin = f64::from(i32::try_from(involve_scene::PIN_SCENE_VERSION).unwrap());
    let belt = f64::from(i32::try_from(involve_scene::BELT_SCENE_VERSION).unwrap());
    let ball = f64::from(i32::try_from(involve_scene::BALL_SCENE_VERSION).unwrap());
    let force = f64::from(i32::try_from(involve_scene::FORCE_SCENE_VERSION).unwrap());
    let display = f64::from(i32::try_from(involve_scene::DISPLAY_SCENE_VERSION).unwrap());
    let strict = f64::from(i32::try_from(involve_scene::STRICT_SCENE_VERSION).unwrap());
    // the newest read is the force law's (rung AD.2; the joint of more than one coordinate's from
    // rung AC.2, the belt's from rung AB.2, the joint pin's from rung AA.2, the law's from rung
    // Z.2, the contact's from rung Y.2, the screw's from rung X.2, the loop's from rung W.2, the
    // coupling's from rung U.2, the runner's from rung K.2 and the twist's from rung J.1 until
    // then), the joint's, the belt's, the pin's, the law's, the contact's, the screw's, the
    // loop's, the coupling's, the runner's, the twist's and the appearance's below it, and the
    // order the sentence states holds (rung AH.3: the display fields' the newest, the force
    // law's below it; rung AI.3: the strict setting's the newest, the display fields' below it)
    assert_eq!(read.last().copied(), Some(strict));
    assert!(
        read.contains(&spring)
            && read.contains(&appearance)
            && read.contains(&twist)
            && read.contains(&runner)
            && read.contains(&coupling)
            && read.contains(&looped)
            && read.contains(&screw)
            && read.contains(&contact)
            && read.contains(&law)
            && read.contains(&pin)
            && read.contains(&belt)
            && read.contains(&ball)
            && read.contains(&force)
            && read.contains(&display),
        "{read:?}"
    );
    assert!(
        tendon < spring
            && spring < appearance
            && appearance < twist
            && twist < runner
            && runner < coupling
            && coupling < looped
            && looped < screw
            && screw < contact
            && contact < law
            && law < pin
            && pin < belt
            && belt < ball
            && ball < force
            && force < display
            && display < strict,
        "{tendon} {spring} {appearance} {twist} {runner} {coupling} {looped} {screw} {contact} \
         {law} {pin} {belt} {ball} {force} {display} {strict}"
    );
    let what = written.get("what").and_then(Json::as_str).unwrap();
    assert!(
        what.contains("crates/scene/src/legacy/normalize.rs: SPRING_SCENE_VERSION")
            && what.contains("crates/scene/src/legacy/normalize.rs: APPEARANCE_SCENE_VERSION")
            && what.contains("`color`")
            && what.contains(
                "a node's `twist` to `crates/scene/src/legacy/normalize.rs: TWIST_SCENE_VERSION`"
            )
            && what.contains(
                "a `runner` or a `bears_on` to `crates/scene/src/legacy/normalize.rs: RUNNER_SCENE_VERSION`"
            )
            && what.contains(
                "a coupling (`tendons.couplings`) to `crates/scene/src/legacy/normalize.rs: \
                 COUPLING_SCENE_VERSION`"
            )
            && what.contains(
                "a pin or a slot (`tendons.pins`, `tendons.slots`) to \
                 `crates/scene/src/legacy/normalize.rs: LOOP_SCENE_VERSION`"
            )
            && what.contains(
                "a screw (a body of kind `screw`) or a joint spring (a `tendons.springs` entry \
                 with `joint`) to `crates/scene/src/legacy/normalize.rs: SCREW_SCENE_VERSION`"
            )
            && what.contains(
                "a contact (`scenario.contacts`) to `crates/scene/src/legacy/normalize.rs: \
                 CONTACT_SCENE_VERSION`"
            )
            && what.contains(
                "a law (`tendons.laws`) to `crates/scene/src/legacy/normalize.rs: LAW_SCENE_VERSION`"
            )
            && what.contains(
                "a joint's pin (a `tendons.joints` entry with `pin_radius` or `pin`) to \
                 `crates/scene/src/legacy/normalize.rs: PIN_SCENE_VERSION`"
            )
            && what.contains(
                "a belt (a cord's `closed` or a node's `teeth`) to \
                 `crates/scene/src/legacy/normalize.rs: BELT_SCENE_VERSION`"
            )
            && what.contains(
                "a joint of more than one coordinate (a body of kind `ball`, `cylindrical` or \
                 `universal`, a body's `point`, `axis_a` or `axis_b`, a drive's `on`, or a \
                 `free` body beside `tendons`) to `crates/scene/src/legacy/normalize.rs: \
                 BALL_SCENE_VERSION`"
            )
            && what.contains(
                "a force law (`tendons.forces`) to `crates/scene/src/legacy/normalize.rs: \
                 FORCE_SCENE_VERSION`"
            )
            && what.contains(
                "a display field (how a part is drawn, read by no solver: a coupling's \
                 `face_width`, a stop's `depth` ...) to `crates/scene/src/legacy/normalize.rs: \
                 DISPLAY_SCENE_VERSION`"
            )
            && what.contains("the tendon settings' `strict` (the rigid verdict) to the newest of `scene_read`"),
        "{what}"
    );
    // the writer is the library's (the owner's ruling on attempt 3's question 4): the sentence
    // names it and says the commands keep the file's version, and never that pack writes it
    assert!(
        what.contains("`Scene::to_json`")
            && what.contains("`involve pack` and `involve run` keep the version the file states")
            && !what.contains("(`involve pack`)"),
        "{what}"
    );
    println!(
        "written {tendon}, a spring {spring}, a size or a colour {appearance}, a twist {twist}, a \
         runner {runner}, a coupling {coupling}, a pin or a slot {looped}, a screw or a joint \
         spring {screw}, a contact {contact}, a law {law}, a joint's pin {pin}, a belt {belt}, a \
         joint of more than one coordinate {ball}, a force law {force}, a display field \
         {display} (the newest of {read:?})"
    );
}

/// Rung Y.2 (1.15.0): a contact's clearance in its bore is refused at or
/// under the step's held gap, `involve_geom::consts::GAP_HOLD` (Y.0's
/// derivation, section 5.3: a pin that fills its bore is a hinge).  The
/// scene crate does not depend on the geometry's, so its `CLEARANCE` states
/// the number again; this holds the two equal, and the bound open there, so
/// either moving alone fails.
#[test]
#[expect(
    clippy::float_cmp,
    reason = "the two are one constant written twice: equal exactly or not"
)]
fn the_clearance_floor_is_the_held_gap() {
    let c = involve_scene::validate::CLEARANCE;
    assert_eq!(c.lo, involve_geom::consts::GAP_HOLD);
    assert!(c.open_lo, "a clearance of GAP_HOLD itself is refused");
    assert!(!c.admits(involve_geom::consts::GAP_HOLD));
}
