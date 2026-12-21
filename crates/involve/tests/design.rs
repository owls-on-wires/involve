//! The design check (rung V.7, 1.0.0) through the binary: each class's
//! fixture under `tests/design/` (a scene that triggers it and the same
//! scene a step on the safe side, `fixtures.json`) checked with `check
//! --json`; the table; `check`'s status, enforced and not; `run` enforced
//! (refused before the solve, the refusal written as the start checks
//! write theirs) and not (its files the bytes they were); an
//! acknowledged finding NOTED.  The fast tier: every fixture is a cord or
//! two and a box.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

mod common;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use involve_scene::json::{Json, loads};

/// `tests/cases/`, the ladder's cases: the one place this file names the
/// folder (AN.1's verifier's minor note, fixed at rung AN.2).
fn cases_dir() -> std::path::PathBuf {
    involve_testkit::repo_root().join("tests/cases")
}

/// `tests/cases/<case>/scene.json`, a case's one copy.
fn case_scene(case: &str) -> std::path::PathBuf {
    cases_dir().join(case).join("scene.json")
}

fn run(args: &[&dyn AsRef<std::ffi::OsStr>]) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_involve"));
    c.env("INVOLVE_NO_BROWSER", "1");
    for a in args {
        c.arg(a);
    }
    c.output().expect("the binary runs")
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn tmp(name: &str) -> PathBuf {
    involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name)
}

fn fixtures_dir() -> PathBuf {
    involve_testkit::repo_root().join("tests/design")
}

fn fixture(rel: &str) -> PathBuf {
    fixtures_dir().join(rel).join("scene.json")
}

fn arr(j: &Json) -> &[Json] {
    match j {
        Json::Array(v) => v,
        _ => panic!("an array: {j:?}"),
    }
}

/// A count in the JSON document: an integer, compared as one (a float
/// compare would be clippy's `float_cmp`, and a count is never fractional).
fn int(j: &Json, key: &str) -> usize {
    match j.get(key) {
        Some(Json::Int(n)) => usize::try_from(*n).expect("a count >= 0"),
        other => panic!("{key}: an integer count, found {other:?}"),
    }
}

fn s<'a>(j: &'a Json, key: &str) -> &'a str {
    j.get(key).and_then(Json::as_str).unwrap_or("")
}

/// `check --json` on a scene: its status and the document.
fn check_json(sc: &Path, extra: &[&str]) -> (Option<i32>, Json) {
    let mut args: Vec<&dyn AsRef<std::ffi::OsStr>> = vec![&"check", &"--json"];
    for e in extra {
        args.push(e);
    }
    args.push(&sc);
    let o = run(&args);
    let out = text(&o.stdout);
    let j = loads(&out).unwrap_or_else(|e| panic!("{}: not JSON ({e}): {out}", sc.display()));
    (o.status.code(), j)
}

#[test]
fn each_class_triggers_and_just_does_not() {
    // rung J.4 (1.9.0): the twist class's fixtures list themselves beside their scenes
    // (`tests/design/twist/fixtures.json`, in the same form), their paths from `tests/design/`
    // rung W.5 (1.13.0): the closed loops' classes likewise (`pin/`, `singular/`)
    let lists: Vec<Json> = [
        "fixtures.json",
        "twist/fixtures.json",
        "pin/fixtures.json",
        "singular/fixtures.json",
        // rung Y.6 (1.15.0): the stop class extended to the contacts (`contact/`); rung AJ.7
        // (1.23.1, GitHub #21, #23, #29): the WARNs on several contacts, each triage minimal and
        // its twin, matched by region (`contact/several.py`)
        "contact/fixtures.json",
        // rung Z.5 (1.16.0): the laws' class (`law/`, made by `law/make.py`); rung AJ.7 (GitHub
        // #19): the holding jam, #19's minimal and its mu 0 twin
        "law/fixtures.json",
        // rung AA.5 (1.17.0): a pin's load, either side of its limit and of the share of it
        // (`pin/load/`, made by `pin/load/make.py`)
        "pin/load/fixtures.json",
        // rung AJ.10 (1.23.1, GitHub #25's pin side): a pin laid open within eps_p beside a law
        // held at gap 0, #25's minimal and its closed twin (`pin/law/`, its meshes dropped);
        // since rung AI.6 (1.24.0) none of the three is warned, the WARN retired
        "pin/law/fixtures.json",
        // rung AB.5 (1.18.0): a belt's grip, either side of the capstan limit and of the limit
        // over its safety_factor (`belt/`, made by `belt/make.py`)
        "belt/fixtures.json",
        // rung AC.7 (1.19.0): a free body nothing holds, under gravity and without, and the
        // same part tied by its cord (`free_body/`, written by hand); rung AJ.6 (GitHub #30
        // and #26): the part hung on a magnet (a force law counts) and #26's minimal scene
        "free_body/fixtures.json",
        // rung AD.5 (1.20.0): the force laws in the spring class, a magnet that cannot hold at
        // rest and a bumper laid compressed without preload, each either side of its threshold
        // (`force/`, made by `force/make.py`); rung AJ.6 (GitHub #30): the magnet's relative
        // tolerance either side and #30's minimal scene, a gate resting on a contact
        "force/fixtures.json",
        // rung AN.12 (2.0.0's item 5): two bodies' meshes overlapping, a shaft through a wall,
        // a pin missing its bore, an arm turned into a block along the stroke and report 0052's
        // buried Anchor, beside a shaft just short, a pin in its bore and report 0051's scene
        // (`interference/`, made by `interference/make.py` and `involve migrate`)
        "interference/fixtures.json",
        // rung AN.13 (2.0.0's item 5): the rows the check notes itself, a law with no point, a
        // force law's point off its part and a cord touching nothing, each beside its clean
        // peer (`noted/`, made by `noted/make.py`)
        "noted/fixtures.json",
    ]
    .iter()
    .map(|l| loads(&std::fs::read_to_string(fixtures_dir().join(l)).unwrap()).unwrap())
    .collect();
    let mut classes = std::collections::BTreeMap::<String, (usize, usize)>::new();
    let mut levels = std::collections::BTreeSet::<(String, String)>::new();
    for f in lists.iter().flat_map(arr) {
        let (scene, class, want) = (s(f, "scene"), s(f, "class"), s(f, "want"));
        let sc = fixtures_dir().join(scene);
        let (code, j) = check_json(&sc, &[]);
        // not enforced: the status is the start checks' alone
        assert_eq!(code, Some(0), "{scene}");
        assert_eq!(j.get("enforced"), Some(&Json::Bool(false)), "{scene}");
        // rung AJ.7: an entry may name its finding's region, for a scene whose class has other
        // findings beside it (#21's and #29's minimals carry a line contact's WARN in the stop
        // class too); the level is then that region's alone
        let region = f.get("region").and_then(Json::as_str);
        let of_class: Vec<&Json> = arr(j.get("findings").unwrap())
            .iter()
            .filter(|x| s(x, "class") == class && region.is_none_or(|r| s(x, "region") == r))
            .collect();
        let got = match of_class.as_slice() {
            [] => "none",
            [one] if one.get("noted").is_some_and(|n| !matches!(n, Json::Null)) => "NOTED",
            [one] => s(one, "level"),
            more => panic!("{scene}: one finding of {class} expected: {more:?}"),
        };
        assert_eq!(got, want, "{scene} ({}): {j:?}", s(f, "why"));
        // a finding names its place, its reason and the time
        for x in &of_class {
            assert!(
                !s(x, "region").is_empty() && !s(x, "reason").is_empty(),
                "{x:?}"
            );
            assert!(x.get("t").and_then(Json::as_f64).is_some(), "{x:?}");
        }
        let e = classes.entry(class.to_string()).or_default();
        if want == "none" {
            e.1 += 1;
        } else {
            e.0 += 1;
        }
        levels.insert((class.to_string(), want.to_string()));
        // the counts are the findings'
        let lv = |l: &str| {
            arr(j.get("findings").unwrap())
                .iter()
                .filter(|x| {
                    s(x, "level") == l && x.get("noted").is_none_or(|n| matches!(n, Json::Null))
                })
                .count()
        };
        let counts = (lv("REFUSE"), lv("WARN"));
        assert_eq!((int(&j, "refuse"), int(&j, "warn")), counts, "{scene}");
    }
    // every class has a fixture that triggers it and one that just does not
    for c in [
        "cord_clearance",
        "bend_radius",
        "wrap_angle",
        "via_angle",
        "capstan",
        "drum_capacity",
        "stop",
        "plausible",
        "units",
        // rung E.5 (1.6.0): the class rung E.3 added, its pair under
        // tests/design/spring/
        "spring",
        // rung J.4 (1.9.0): a twisted segment past its max_stretch, under
        // tests/design/twist/
        "twist",
        // rung W.5 (1.13.0): a pin the drives leave open, a loop at its dead point, under
        // tests/design/pin/ and tests/design/singular/
        "pin",
        "singular",
        // rung Z.5 (1.16.0): a law's jam, lift-off and overshoot, under tests/design/law/
        "law",
        // rung AA.5 (1.17.0): a pin's load, under tests/design/pin/load/
        "pin_load",
        // rung AB.5 (1.18.0): a belt's grip, under tests/design/belt/
        "belt",
        // rung AC.7 (1.19.0): a free body nothing holds, under tests/design/free_body/
        "free_body",
        // rung AN.12 (2.0.0): two bodies' meshes overlapping, under tests/design/interference/
        "interference",
    ] {
        let (hit, miss) = classes.get(c).copied().unwrap_or_default();
        assert!(hit > 0 && miss > 0, "{c}: {hit} triggering, {miss} not");
    }
    // rung AA.5 (1.17.0): `pin_load` has two thresholds, so a pair each: REFUSE just past the
    // limit and WARN just within it, WARN just past the share and none just under it
    // rung AB.5 (1.18.0): `belt` has two thresholds too, the limit and the limit over the
    // cord's safety_factor
    for class in ["pin_load", "belt"] {
        for want in ["REFUSE", "WARN", "none"] {
            assert!(
                levels.contains(&(class.to_string(), want.to_string())),
                "{class}: no fixture wants {want}"
            );
        }
    }
    // rung AN.13 (2.0.0's item 5): each class that notes a row itself has a fixture that wants
    // it noted (beside its clean peer, counted above)
    for class in ["law", "spring", "cord_clearance"] {
        assert!(
            levels.contains(&(class.to_string(), "NOTED".to_string())),
            "{class}: no fixture wants NOTED"
        );
    }
}

/// Rung AN.13 (2.0.0's item 5): the three rows the check notes itself, on
/// their fixtures under `tests/design/noted/`, through the binary: each a
/// NOTED row counted in `noted` (never a warning or a refusal, so `check
/// --design` passes), its `noted` saying the check noted it, its words the
/// ones `involve-design`'s `the_noted_rows_say_what_the_goal_says` holds; the
/// force row's distance the part mesh's own offset (its least z, read from
/// the STL, less `point_a`'s 0); and a run enforced (`--design`) starts and
/// writes the row into summary.md as a NOTED line.
#[test]
fn the_noted_rows_are_noted_and_never_stop_a_run() {
    let stl_min_z = |p: &Path| -> f64 {
        let b = std::fs::read(p).unwrap();
        let n = u32::from_le_bytes(b[80..84].try_into().unwrap()) as usize;
        (0..n)
            .flat_map(|t| (0..3).map(move |v| 84 + 50 * t + 12 + 12 * v + 8))
            .map(|o| f64::from(f32::from_le_bytes(b[o..o + 4].try_into().unwrap())))
            .fold(f64::INFINITY, f64::min)
    };
    let off = stl_min_z(&fixtures_dir().join("noted/force_point_off/part.stl"));
    let rows = [
        (
            "noted/law_no_point",
            "law",
            "law incline: no point".to_string(),
            "the profile is drawn from the follower's origin; give `point`".to_string(),
        ),
        (
            "noted/force_point_off",
            "spring",
            "force pad: point_a".to_string(),
            format!(
                "its point_a is outside every mesh of Part, {:.3} mm from it: the end is drawn \
                 floating off the part",
                off * 1e3
            ),
        ),
        (
            "noted/cord_touches_nothing",
            "cord_clearance",
            "stay/touches nothing".to_string(),
            "every node is on a fixed body and outside every mesh: the cord pulls nothing and \
             touches no part"
                .to_string(),
        ),
    ];
    for (fx, class, region, reason) in &rows {
        let (code, j) = check_json(&fixture(fx), &["--design"]);
        assert_eq!(code, Some(0), "{fx}: a NOTED row never refuses");
        assert_eq!(
            (int(&j, "refuse"), int(&j, "warn"), int(&j, "noted")),
            (0, 0, 1),
            "{fx}: {j:?}"
        );
        let f = arr(j.get("findings").unwrap())
            .iter()
            .find(|f| s(f, "class") == *class)
            .unwrap_or_else(|| panic!("{fx}: no {class} row: {j:?}"));
        println!(
            "{fx}: {} {}: {}",
            s(f, "class"),
            s(f, "region"),
            s(f, "reason")
        );
        assert_eq!(
            (s(f, "region"), s(f, "reason")),
            (region.as_str(), reason.as_str())
        );
        assert_eq!(
            s(f, "noted"),
            "by the check itself: a note, never a warning or a refusal",
            "{fx}"
        );
    }
    // a run enforced starts and lists the row as summary.md's NOTED line (the cord's fixture:
    // 0.02 s)
    let d = tmp("design_self_noted");
    let o = run(&[
        &"run",
        &fixture("noted/cord_touches_nothing"),
        &"--design",
        &"--out",
        &d.join("out"),
    ]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    let summary = std::fs::read_to_string(d.join("out/summary.md")).unwrap();
    assert!(
        summary.contains("design NOTED cord_clearance:stay/touches nothing"),
        "{summary}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn the_table_names_each_finding() {
    let sc = fixture("cord_clearance/touch");
    let o = run(&[&"check", &sc]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    let out = text(&o.stdout);
    for want in [
        "design check: 1 refuse, 0 warn, 0 noted",
        "not enforced",
        "REFUSE  cord_clearance  cord/segment 0/Block",
        "the cord touches Block",
        "-> move the span 0.120 mm further from Block there",
    ] {
        assert!(out.contains(want), "{want:?} in {out}");
    }
    // the start checks' line first, as it was
    assert!(
        out.starts_with(&format!("{}: the start checks pass", sc.display())),
        "{out}"
    );
}

#[test]
fn check_refuses_when_enforced() {
    let sc = fixture("cord_clearance/touch");
    // --design enforces it: exit 2, as run would
    let (code, j) = check_json(&sc, &["--design"]);
    assert_eq!(code, Some(2));
    assert_eq!(j.get("enforced"), Some(&Json::Bool(true)));
    // so does the scene's design_check
    let d = tmp("design_enforced");
    let scene = copy_with(&sc, &d, |t| enforcing(&t));
    let o = run(&[&"check", &scene]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o.stderr));
    assert!(
        text(&o.stderr).contains("design check"),
        "{}",
        text(&o.stderr)
    );
    // a WARN never refuses
    let (code, j) = check_json(&fixture("cord_clearance/near"), &["--design"]);
    assert_eq!(code, Some(0));
    assert_eq!(int(&j, "warn"), 1);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn an_acknowledged_finding_is_noted_and_never_refuses() {
    let sc = fixture("cord_clearance/acknowledged");
    let (code, j) = check_json(&sc, &["--design"]);
    assert_eq!(code, Some(0));
    assert_eq!((int(&j, "refuse"), int(&j, "noted")), (0, 1));
    let f = &arr(j.get("findings").unwrap())[0];
    assert!(
        s(f, "noted").contains("cord_clearance:cord/segment 0/Bl?ck"),
        "{f:?}"
    );
    let d = tmp("design_noted");
    let o = run(&[&"run", &sc, &"--design", &"--out", &d.join("out")]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    let summary = std::fs::read_to_string(d.join("out/summary.md")).unwrap();
    assert!(summary.contains("design NOTED cord_clearance"), "{summary}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn run_enforced_refuses_before_the_solve() {
    let sc = fixture("cord_clearance/touch");
    let d = tmp("design_refused");
    let out = d.join("out");
    let o = run(&[&"run", &sc, &"--design", &"--out", &out]);
    let e = text(&o.stderr);
    assert_eq!(o.status.code(), Some(2), "{e}");
    assert!(
        e.contains("design REFUSE cord_clearance:cord/segment 0/Block"),
        "{e}"
    );
    assert!(e.contains("refused to start (the design check)"), "{e}");
    // the refusal as the start checks write theirs: events.csv with the
    // finding an event of its class, summary.md; no trajectory
    let ev = std::fs::read_to_string(out.join("events.csv")).unwrap();
    assert!(ev.starts_with("time,kind,where,value"), "{ev}");
    assert!(ev.contains("0.000000,cord_clearance,cord/Block,"), "{ev}");
    let summary = std::fs::read_to_string(out.join("summary.md")).unwrap();
    assert!(
        summary.contains("REFUSED TO START: cord_clearance at t = 0 (the design check)"),
        "{summary}"
    );
    assert!(!out.join("trajectory.npz").exists());
    // --no-check skips it with the start checks
    let o = run(&[
        &"run",
        &sc,
        &"--design",
        &"--no-check",
        &"--force",
        &"--out",
        &out,
    ]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    assert!(out.join("trajectory.npz").exists());
    // and says so on stdout, before the run's own line (rung M.6)
    let lines: Vec<String> = text(&o.stdout).lines().map(str::to_string).collect();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(
        lines[0].starts_with("checks skipped (--no-check): ") && lines[1].contains(" frames, "),
        "{lines:?}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn run_not_enforced_is_untouched() {
    // a scene with a REFUSE, not enforced: run runs as it always did
    let d = tmp("design_untouched");
    let o = run(&[
        &"run",
        &fixture("cord_clearance/touch"),
        &"--out",
        &d.join("t"),
    ]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    assert!(!text(&o.stderr).contains("design"), "{}", text(&o.stderr));
    // rung M.6 (the stranger's walk 1): the run says on stdout that the
    // check was not run, first, the run's own line still the last
    let lines: Vec<String> = text(&o.stdout).lines().map(str::to_string).collect();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(
        lines[0].starts_with("design check not enforced: the scene does not set design_check")
            && lines[1].contains(" frames, "),
        "{lines:?}"
    );
    // enforced with only a WARN: the same files to the byte, the WARN on
    // stderr and in summary.md
    let sc = fixture("cord_clearance/near");
    let a = run(&[&"run", &sc, &"--out", &d.join("a")]);
    let b = run(&[&"run", &sc, &"--design", &"--out", &d.join("b")]);
    assert_eq!(a.status.code(), Some(0), "{}", text(&a.stderr));
    assert_eq!(b.status.code(), Some(0), "{}", text(&b.stderr));
    assert!(
        !text(&b.stdout).contains("not enforced") && text(&a.stdout).contains("not enforced"),
        "{}",
        text(&b.stdout)
    );
    assert!(
        text(&b.stderr).contains("design WARN cord_clearance"),
        "{}",
        text(&b.stderr)
    );
    for f in ["events.csv", "tendon.npz", "trajectory.npz"] {
        assert_eq!(
            std::fs::read(d.join("a").join(f)).unwrap(),
            std::fs::read(d.join("b").join(f)).unwrap(),
            "{f}"
        );
    }
    let summary = std::fs::read_to_string(d.join("b/summary.md")).unwrap();
    assert!(
        summary.contains("- design WARN cord_clearance"),
        "{summary}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// The scene file at `sc` as one line (rung AN.6: the repository's scenes
/// are written by version 19's writer, one item a line; the tests' text
/// edits are made on the compact form, `", "` and `": "` between items).
fn compact(sc: &Path) -> String {
    involve_scene::json::dumps(
        &scene_json(sc),
        &involve_scene::json::DumpOptions::compact(),
    )
}

/// The compact scene text `t` with `design_check` true at its top level
/// (rung AN.6: version 19's writer leaves the default `false` out, so the
/// field is added rather than its `false` replaced).
fn enforcing(t: &str) -> String {
    assert!(
        !t.contains("\"design_check\""),
        "the scene gives design_check"
    );
    t.replacen('{', "{\"design_check\": true, ", 1)
}

/// A fixture's scene with `edit` applied to its compact form ([`compact`]),
/// written into `d` with the meshes beside it.
fn copy_with(sc: &Path, d: &Path, edit: impl Fn(String) -> String) -> PathBuf {
    std::fs::create_dir_all(d).unwrap();
    for e in std::fs::read_dir(sc.parent().unwrap()).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "stl") {
            std::fs::copy(&p, d.join(p.file_name().unwrap())).unwrap();
        }
    }
    let t = compact(sc);
    let out = edit(t.clone());
    assert_ne!(out, t, "the edit changed nothing");
    std::fs::write(d.join("scene.json"), out).unwrap();
    d.join("scene.json")
}

#[test]
fn a_near_miss_at_the_top_is_refused_naming_the_field_meant() {
    // M.6, the stranger's walk 2: `desgin_check` and `acknowleged` were kept unread with no
    // word; from M.6 to 1.27.0 check and run noted each with the field meant and ran the scene
    // as written.  Version 19 (rung AN.5's reader, the repository's scenes since rung AN.6)
    // holds its top level to the format's fields: a field it does not have is refused by name
    // before anything runs, a near miss with the field meant as its remedy, so a misspelt
    // `design_check` can no longer go unread with only a note.  Check, check --json and run
    // alike: exit 65, the field, the rename, no output written; the scene without them runs.
    let d = tmp("design_near_miss");
    let sc = fixture("cord_clearance/touch");
    let typo = copy_with(&sc, &d.join("typo"), |t| {
        t.replacen(
            '{',
            "{\"desgin_check\": true, \"acknowleged\": [{\"region\": \"x\", \"reason\": \"y\"}], ",
            1,
        )
    });
    let clean = copy_with(&sc, &d.join("clean"), |t| t.replacen('{', "{ ", 1));
    let words = [
        "desgin_check: expected one of scene's fields",
        "a field the format's scene does not have",
        "adjust: rename `desgin_check` to `design_check`",
    ];
    let refused = |o: &std::process::Output, what: &str| {
        let e = text(&o.stderr);
        assert_eq!(o.status.code(), Some(65), "{what}: {e}");
        for w in words {
            assert!(e.contains(w), "{what}: {w:?} not in {e}");
        }
        assert!(
            !text(&o.stdout).contains("unknown field"),
            "{what}: no note, a refusal"
        );
    };
    refused(&run(&[&"check", &typo]), "check");
    refused(&run(&[&"check", &typo, &"--json"]), "check --json");
    refused(&run(&[&"run", &typo, &"--out", &d.join("ra")]), "run");
    assert!(!d.join("ra").exists(), "a refused run writes nothing");
    let ok = run(&[&"run", &clean, &"--out", &d.join("rb")]);
    assert_eq!(ok.status.code(), Some(0), "{}", text(&ok.stderr));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn the_run_line_counts_in_words() {
    // M.6, the stranger's walk 2: "201 frames, 1 events, 5000 steps"
    assert_eq!(involve_cli::counted(1, "event"), "1 event");
    assert_eq!(involve_cli::counted(0, "event"), "0 events");
    assert_eq!(
        involve_cli::counted(6, "Newton iteration"),
        "6 Newton iterations"
    );
    let d = tmp("design_counted");
    let o = run(&[
        &"run",
        &fixture("cord_clearance/touch"),
        &"--out",
        &d.join("t"),
    ]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    let out = text(&o.stdout);
    let line = out.lines().last().unwrap();
    let events = std::fs::read_to_string(d.join("t/events.csv"))
        .unwrap()
        .lines()
        .count()
        - 1;
    let want = involve_cli::counted(events, "event");
    assert!(
        line.contains(&format!(", {want}, ")),
        "{line} ({events} events)"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_slides_mu_without_its_parent_is_taken_by_check_and_run() {
    // M.6, the stranger's walk 4, finding 1: `"joints": [{"body": "Block", "mu": 0.3}]` on a
    // slide was refused by fix round 3 while the same joint with a drag of 1e-9 ran with its
    // mu in full; it acts against the world now.  check and run take it (exit 0), and the run
    // spends the same energy in the slide's friction as the run with the parent named
    let sc = involve_testkit::repo_root().join("crates/scene/tests/fixtures/walk4_slide_mu.json");
    let d = tmp("design_slide_mu");
    std::fs::create_dir_all(&d).unwrap();
    // the fixture's compact form (rung AN.6: the file is written one item a line)
    let text_of = compact(&sc);
    let joint = r#"{"body": "Block", "mu": 0.3}"#;
    assert!(text_of.contains(joint), "the fixture as written");
    let parented = d.join("parented.json");
    std::fs::write(
        &parented,
        text_of.replace(joint, r#"{"body": "Block", "parent": "Anchor", "mu": 0.3}"#),
    )
    .unwrap();
    let o = run(&[&"check", &sc]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    let energy = |scene: &Path, out: &Path| {
        let o = run(&[&"run", &scene, &"--out", &out]);
        assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
        let summary = std::fs::read_to_string(out.join("summary.md")).unwrap();
        summary
            .lines()
            .find(|l| l.starts_with("- energy (J):"))
            .unwrap_or_else(|| panic!("{summary}"))
            .to_string()
    };
    let none = energy(&sc, &d.join("none"));
    let named = energy(&parented, &d.join("named"));
    assert_eq!(none, named);
    assert!(none.contains("slide 0.00299224"), "{none}");
    let _ = std::fs::remove_dir_all(&d);
}

/// Rung E.3's `spring` class through the binary, along the stroke: a hand
/// driven at 0.02 m/s for 1 s stretches a spring from the world from its
/// lay's 40 mm to 60 mm at the stroke's end.  A `max_length` of 55 mm is
/// passed at a pose (the finding at the stroke's last, where it is farthest
/// beyond, 5 mm), one of 65 mm never is: the class triggers and just does
/// not.  Enforced, the run refuses to start and its events.csv holds the
/// finding as a `spring` event on the spring's first body.  (The class's
/// fixtures are here rather than under `tests/design/`, whose files are
/// outside rung E.3's paths.)
#[test]
fn the_spring_class_triggers_along_the_stroke_and_just_does_not() {
    let d = tmp("design_spring");
    let scene = |max: &str| {
        // version 19's layout (rung AN.6: check and run refuse an earlier version)
        let text = r#"{"involve_scene": 19,
 "bodies": [{"name": "Frame", "kind": "fixed"},
            {"name": "Post", "kind": "fixed", "position": [0, 0.05, 0]},
            {"name": "Hand", "kind": "slide", "position": [0.04, 0, 0], "axis": [1, 0, 0], "mass": 0.1}],
 "drives": [{"body": "Hand", "type": "velocity", "velocity": 0.02}],
 "scenario": {"duration": 1.0, "output_rate": 100},
 "cords": [{"name": "frame", "EA": 2000, "diameter": 0.001,
            "nodes": [{"type": "end", "body": "Frame", "point": [0, 0, 0]},
                      {"type": "end", "body": "Post", "point": [0, 0, 0]}]}],
 "springs": [{"name": "return", "body_a": "Hand", "point_a": [0, 0, 0], "point_b": [0, 0, 0],
              "stiffness": 200, "min_length": 0.03, "max_length": MAX}]}"#;
        let dir = d.join(max);
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("scene.json");
        std::fs::write(&p, text.replace("MAX", max)).unwrap();
        p
    };
    let (code, j) = check_json(&scene("0.055"), &[]);
    assert_eq!(code, Some(0));
    let found: Vec<&Json> = arr(j.get("findings").unwrap())
        .iter()
        .filter(|x| s(x, "class") == "spring")
        .collect();
    assert_eq!(found.len(), 1, "{j:?}");
    let f = found[0];
    assert_eq!(
        (s(f, "level"), s(f, "region"), s(f, "body")),
        ("REFUSE", "spring return", "Hand")
    );
    // the stroke's last pose, where the hand has moved 0.02 x 1 = 20 mm
    assert_eq!(f.get("t").and_then(Json::as_f64), Some(1.0), "{f:?}");
    assert!(
        s(f, "reason").contains("60.000 mm long at t = 1.0000 s of the stroke, longer than its travel's max_length 55.000 mm"),
        "{f:?}"
    );
    let (code, j) = check_json(&scene("0.065"), &[]);
    assert_eq!(code, Some(0));
    assert_eq!(int(&j, "refuse"), 0, "{j:?}");
    // enforced: refused before the solve, the finding its event
    let out = d.join("out");
    let o = run(&[&"run", &scene("0.055"), &"--design", &"--out", &out]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o.stderr));
    let ev = std::fs::read_to_string(out.join("events.csv")).unwrap();
    assert!(ev.contains("1.000000,spring,Hand,"), "{ev}");
    assert!(!out.join("trajectory.npz").exists());
    let _ = std::fs::remove_dir_all(&d);
}

/// `check --json`'s findings of class `spring` for the scene at `sc`.
fn spring_findings(sc: &Path) -> Vec<Json> {
    let (code, j) = check_json(sc, &[]);
    assert_eq!(code, Some(0), "{}", sc.display());
    arr(j.get("findings").unwrap())
        .iter()
        .filter(|x| s(x, "class") == "spring")
        .cloned()
        .collect()
}

/// Rung F.3's sizes through the binary: the wire's and the solid height's
/// warnings name the spring, its body and the numbers they judge, and a
/// spring past its travel and faulted in both sizes gives all three
/// findings, each its own region, the travel's REFUSE first.  The solid
/// height is checked against the end coils the reason states (the
/// constant, `involve_design::springs::END_COILS`, is held to its source's
/// 2 by the design crate's unit test; this crate does not depend on it).
#[test]
fn a_springs_sizes_are_warned_by_name_beside_its_travel() {
    let wire = spring_findings(&fixture("spring/wire_half"));
    assert_eq!(wire.len(), 1, "{wire:?}");
    let f = &wire[0];
    assert_eq!(
        (s(f, "level"), s(f, "region"), s(f, "body")),
        ("WARN", "spring return: wire", "Carriage")
    );
    // the fixture: a 3 mm wire in a 6 mm coil, its mean diameter 3 mm
    assert!(
        s(f, "reason").contains("wire is 3.000 mm across in a coil 6.000 mm across")
            && s(f, "reason").contains("mean diameter 3.000 mm"),
        "{f:?}"
    );
    println!("{}: {}", s(f, "region"), s(f, "reason"));
    println!("  -> {}", s(f, "adjustment"));
    let solid = spring_findings(&fixture("spring/below_solid"));
    assert_eq!(solid.len(), 1, "{solid:?}");
    let f = &solid[0];
    assert_eq!(
        (s(f, "level"), s(f, "region"), s(f, "body")),
        ("WARN", "spring return: solid height", "Carriage")
    );
    // the fixture: 10 active coils of a 1 mm wire, min_length 11.99 mm
    let reason = s(f, "reason");
    let ends: f64 = reason
        .split("10 active + ")
        .nth(1)
        .and_then(|r| r.split(' ').next())
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("no end coils in {reason}"));
    let height = format!("{:.3} mm", (10.0 + ends) * 1.0);
    assert!(
        reason.contains(&format!(
            "min_length 11.990 mm is under its solid height {height} ((10 active + {ends} end coils) x 1.000 mm wire)"
        )),
        "{f:?}"
    );
    println!("{}: {}", s(f, "region"), reason);
    println!("  -> {}", s(f, "adjustment"));
    // past its travel and both sizes faulted: three findings, none merged into another
    let d = tmp("design_spring_sizes");
    let sc = copy_with(&fixture("spring/past"), &d, |t| {
        t.replace(
            "\"max_length\": 0.03999",
            "\"max_length\": 0.03999,\n    \"diameter\": 0.006,\n    \"wire_diameter\": 0.003,\n    \"turns\": 10,\n    \"min_length\": 0.035",
        )
    });
    let all = spring_findings(&sc);
    let got: Vec<(&str, &str)> = all
        .iter()
        .map(|x| (s(x, "level"), s(x, "region")))
        .collect();
    assert_eq!(
        got,
        [
            ("REFUSE", "spring return"),
            ("WARN", "spring return: wire"),
            ("WARN", "spring return: solid height"),
        ],
        "{all:?}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// Rung F.3: the solver and the outputs read none of a spring's sizes or
/// any colour.  The fixture whose spring is sized and whose body, cable and
/// spring are coloured runs to the same `events.csv`, `tendon.npz` and
/// `trajectory.npz`, byte for byte, as the same scene with every one of
/// those fields taken out (and so written as version 4, where it is 5).
/// Each runs from its own folder as `scene.json`, since `tendon.npz`'s meta
/// names the scene's path as it was given.
#[test]
fn the_solver_and_the_outputs_read_no_size_or_colour() {
    fn strip(v: &mut Json) {
        match v {
            Json::Object(kv) => {
                let spring = kv.iter().any(|(k, _)| k == "stiffness");
                kv.retain(|(k, _)| {
                    k != "color"
                        && !(spring && ["diameter", "wire_diameter", "turns"].contains(&k.as_str()))
                });
                for (_, x) in kv.iter_mut() {
                    strip(x);
                }
            }
            Json::Array(a) => a.iter_mut().for_each(strip),
            _ => {}
        }
    }
    let d = tmp("design_sizes_unread");
    let text = std::fs::read_to_string(fixture("spring/above_solid")).unwrap();
    for key in [
        "\"color\"",
        "\"diameter\": 0.006",
        "\"wire_diameter\"",
        "\"turns\"",
    ] {
        assert!(text.contains(key), "the fixture gives {key}");
    }
    let mut doc = loads(&text).unwrap();
    strip(&mut doc);
    let plain = involve_scene::json::dumps(&doc, &involve_scene::json::DumpOptions::scene());
    assert!(!plain.contains("color") && !plain.contains("wire_diameter"));
    for (dir, t) in [("sized", &text), ("plain", &plain)] {
        std::fs::create_dir_all(d.join(dir)).unwrap();
        std::fs::write(d.join(dir).join("scene.json"), t).unwrap();
    }
    // the two scenes as Involve writes them: 5 and 4
    // (the old writer's choice, `legacy::version`, since rung AN.5 made the writer write one;
    // since rung AN.6 the fixture is version 19, so the version is its old written form's,
    // `Scene::legacy_doc` read by the old reader)
    let version = |dir: &str| {
        let sc = involve_scene::Scene::load(d.join(dir).join("scene.json")).unwrap();
        let old = involve_scene::legacy::read(&sc.legacy_doc(), None).unwrap();
        involve_scene::legacy::version(&old).unwrap()
    };
    assert_eq!(
        (version("sized"), version("plain")),
        (
            involve_scene::APPEARANCE_SCENE_VERSION,
            involve_scene::SPRING_SCENE_VERSION
        )
    );
    for dir in ["sized", "plain"] {
        let o = Command::new(env!("CARGO_BIN_EXE_involve"))
            .env("INVOLVE_NO_BROWSER", "1")
            .current_dir(d.join(dir))
            .args(["run", "scene.json", "--out", "out"])
            .output()
            .expect("the binary runs");
        assert_eq!(o.status.code(), Some(0), "{}", text_of(&o));
    }
    for f in ["events.csv", "tendon.npz", "trajectory.npz"] {
        let (a, b) = (
            std::fs::read(d.join("sized/out").join(f)).unwrap(),
            std::fs::read(d.join("plain/out").join(f)).unwrap(),
        );
        assert!(a == b, "{f}: the outputs differ");
        println!("{f}: {} bytes, the same", a.len());
    }
    let _ = std::fs::remove_dir_all(&d);
}

fn text_of(o: &Output) -> String {
    text(&o.stderr)
}

/// `involve_design::stroke::STROKE_POSES`, read from the design crate's
/// source (this crate does not depend on it): the stroke's evenly spaced
/// poses after rest.
fn stroke_poses() -> u32 {
    let src =
        std::fs::read_to_string(involve_testkit::repo_root().join("crates/design/src/stroke.rs"))
            .unwrap();
    let head = "pub const STROKE_POSES: usize = ";
    let at = src.find(head).expect("stroke.rs: STROKE_POSES") + head.len();
    src[at..at + src[at..].find(';').unwrap()]
        .trim()
        .parse()
        .unwrap()
}

/// The keys of a path named in the old layout (`tendons.cables`,
/// `tendons.<list>`, `tendons.settings`, `scenario.loads`, `.stops`,
/// `.contacts`) as a version-19 scene `j` holds the field (rung AN.6: the
/// repository's scenes rewritten by `involve migrate`; `cords`, `<list>`,
/// `solver`, the risen lists at the top level); the keys unchanged for a
/// scene in the old layout.  An index into a list is the same in both: the
/// tests read no cord past a dropped stay (each such read says so).
fn now<'k>(j: &Json, path: &[&'k str]) -> Vec<&'k str> {
    if !involve_scene::migrate::is_current(j) || path.len() < 2 {
        return path.to_vec();
    }
    let head: &'k str = match (path[0], path[1]) {
        ("tendons", "settings") => "solver",
        ("tendons", list) => involve_scene::migrate::ELEMENTS
            .iter()
            .find(|(_, old)| *old == list)
            .map_or(list, |(new, _)| new),
        ("scenario", risen) if involve_scene::migrate::RISEN.contains(&risen) => risen,
        _ => return path.to_vec(),
    };
    std::iter::once(head)
        .chain(path[2..].iter().copied())
        .collect()
}

/// The index in `sc`'s `bodies` of the body named `name`, as a path key.
/// Rung AN.6: `involve migrate` dropped the cases' and fixtures' stays (a
/// `tie` from Frame to an `Anchor`) and the bodies only they named, so a
/// body's index is read from its name rather than written.
fn body_index(sc: &Json, name: &str) -> String {
    arr(sc.get("bodies").unwrap())
        .iter()
        .position(|b| s(b, "name") == name)
        .unwrap_or_else(|| panic!("no body {name}"))
        .to_string()
}

/// A number at `path` in a scene's JSON (an index for an array), the path
/// named in the old layout ([`now`]).
fn at(j: &Json, path: &[&str]) -> f64 {
    let path = &now(j, path)[..];
    let mut x = j;
    for k in path {
        x = match (k.parse::<usize>(), x) {
            (Ok(i), Json::Array(v)) => &v[i],
            _ => x.get(k).unwrap_or_else(|| panic!("{k} in {path:?}")),
        };
    }
    x.as_f64().unwrap_or_else(|| panic!("{path:?}: a number"))
}

/// The sleeve of `twist/past` and `twist/within` (`twist_stroke`'s ladder
/// scene), its numbers read from the scene: laid n0 turns at radius r over
/// a reach S0 at a pretension T0, so its rest length is L0 = P0 / (1 + T0 /
/// EA), P0 = sqrt(S0^2 + (r theta0)^2); its ring's table turns it phi1 and
/// its tip's draws it x1 over the same rows [`t_a`, `t_b`] (the ladder case
/// asserts one stroke), so at the stroke's share s its helix is P(s) =
/// sqrt((S0 + x1 s)^2 + (r (theta0 + phi1 s))^2).
struct Sleeve {
    radius: f64,
    theta0: f64,
    reach0: f64,
    rest: f64,
    rows: (f64, f64),
    turn: f64,
    draw: f64,
}

impl Sleeve {
    fn of(sc: &Json) -> Sleeve {
        let tw = |k: &str| at(sc, &["tendons", "cables", "0", "nodes", "0", "twist", k]);
        let row = |d: &str, i: &str, k: &str| at(sc, &["drives", d, "angle", i, k]);
        let mut sl = Sleeve {
            radius: tw("radius"),
            theta0: std::f64::consts::TAU * tw("turns"),
            reach0: at(sc, &["bodies", "1", "position", "2"]),
            rest: 0.0,
            rows: (row("0", "1", "0"), row("0", "2", "0")),
            turn: row("0", "2", "1") - row("0", "1", "1"),
            draw: row("1", "2", "1") - row("1", "1", "1"),
        };
        let ea = at(sc, &["tendons", "cables", "0", "EA"]);
        let pre = at(sc, &["tendons", "cables", "0", "pretension"]);
        sl.rest = sl.helix(0.0) / (1.0 + pre / ea);
        sl
    }

    /// P at the stroke's share `share`.
    fn helix(&self, share: f64) -> f64 {
        (self.reach0 + self.draw * share).hypot(self.radius * (self.theta0 + self.turn * share))
    }

    /// The share of the stroke at time `t`, held at its ends.
    fn share(&self, t: f64) -> f64 {
        ((t - self.rows.0) / (self.rows.1 - self.rows.0)).clamp(0.0, 1.0)
    }

    /// The slack window in time: P(s)^2 - L0^2 = A s^2 + B s + C below
    /// zero between the quadratic's roots (the ladder case's derivation).
    fn window(&self) -> (f64, f64) {
        let quad = self.draw.powi(2) + (self.radius * self.turn).powi(2);
        let lin =
            2.0 * (self.reach0 * self.draw + self.radius * self.radius * self.theta0 * self.turn);
        let cst = self.reach0.powi(2) + (self.radius * self.theta0).powi(2) - self.rest.powi(2);
        let disc = (lin * lin - 4.0 * quad * cst).sqrt();
        let (ta, tb) = self.rows;
        let time = |root: f64| ta + root * (tb - ta);
        (
            time((-lin - disc) / (2.0 * quad)),
            time((-lin + disc) / (2.0 * quad)),
        )
    }
}

/// The note `check` must write for the sleeve at the judged `times`
/// (`poses` in all): the poses inside the slack window, the first and the
/// last, and the deepest slack among them.
fn slack_note_for(sl: &Sleeve, times: &[f64], poses: usize) -> String {
    let (lo, hi) = sl.window();
    let slack: Vec<f64> = times
        .iter()
        .copied()
        .filter(|t| (lo..=hi).contains(t))
        .collect();
    let (deep, deep_t) = slack
        .iter()
        .map(|&t| (sl.rest - sl.helix(sl.share(t)), t))
        .fold((f64::MIN, 0.0), |m, x| if x.0 > m.0 { x } else { m });
    format!(
        "twist sleeve/segment 0 is slack at {} of the {poses} poses judged, t = {:.4} to {:.4} s: \
         its helix shorter than its rest length {:.3} mm, by up to {:.3} mm at t = {deep_t:.4} s",
        slack.len(),
        slack[0],
        slack[slack.len() - 1],
        sl.rest * 1e3,
        deep * 1e3,
    )
}

/// Rung J.4 (1.9.0): the `twist` class on its fixtures, every number
/// derived from the scenes' own ([`Sleeve`]).  The sleeve is stretched most
/// at the stroke's end, P(1) / L0.  `past` declares a `max_stretch` 1e-4
/// under that and is refused at the stroke's end, `within` 1e-4 over and is
/// not; both are slack mid-stroke, and the check's note names exactly the
/// judged poses inside the slack window, the first and the last, and the
/// deepest slack among them.  `taut` (a weight hung on a twisted string)
/// is never slack: no note.  Enforced (`--design`), `past` exits 2 and
/// `within` 0.
#[test]
fn a_twisted_segment_is_refused_past_its_max_stretch_and_its_slack_is_noted() {
    let scene = |f: &str| loads(&std::fs::read_to_string(fixture(f)).unwrap()).unwrap();
    let max_stretch = |sc: &Json| {
        at(
            sc,
            &[
                "tendons",
                "cables",
                "0",
                "nodes",
                "0",
                "twist",
                "max_stretch",
            ],
        )
    };
    let sl = Sleeve::of(&scene("twist/past"));
    let most = sl.helix(1.0) / sl.rest;
    // the judged poses: rest and STROKE_POSES evenly over the run, and the tables' extreme
    // times (the stroke's rows), neither of which falls in the window
    let duration = at(&scene("twist/past"), &["scenario", "duration"]);
    let poses = stroke_poses();
    let times: Vec<f64> = (0..=poses)
        .map(|k| duration * f64::from(k) / f64::from(poses))
        .collect();
    let (lo, hi) = sl.window();
    assert!(!(lo..=hi).contains(&sl.rows.0) && !(lo..=hi).contains(&sl.rows.1));
    for (fx, off, want) in [("twist/past", -1e-4, 2), ("twist/within", 1e-4, 0)] {
        let bound = max_stretch(&scene(fx));
        assert!(
            (bound - (most + off)).abs() < 5e-8,
            "{fx}: max_stretch {bound} is not P1 / L0 {most} {off:+e} (7 digits)"
        );
        let (code, doc) = check_json(&fixture(fx), &["--design"]);
        assert_eq!(code, Some(want), "{fx}: {doc:?}");
        let found: Vec<&Json> = arr(doc.get("findings").unwrap())
            .iter()
            .filter(|x| s(x, "class") == "twist")
            .collect();
        if want == 2 {
            let [one] = found.as_slice() else {
                panic!("{fx}: one twist finding: {found:?}")
            };
            assert_eq!(s(one, "region"), "sleeve/segment 0");
            assert!(
                (one.get("t").and_then(Json::as_f64).unwrap() - sl.rows.1).abs() < 1e-12,
                "{fx}: refused at the stroke's end: {one:?}"
            );
            assert!(
                s(one, "reason").contains(&format!("stretched {most:.4}"))
                    && s(one, "reason").contains(&format!("past its max_stretch {bound}")),
                "{one:?}"
            );
        } else {
            assert!(found.is_empty(), "{fx}: {found:?}");
        }
        let notes: Vec<&str> = arr(doc.get("notes").unwrap())
            .iter()
            .filter_map(Json::as_str)
            .filter(|n| n.starts_with("twist "))
            .collect();
        let want_note = slack_note_for(&sl, &times, int(&doc, "poses"));
        assert!(
            notes.len() == 1 && notes[0].starts_with(&want_note),
            "{fx}: {notes:?} against {want_note:?} (window {lo:.6} to {hi:.6} s)"
        );
        println!(
            "{fx}: max_stretch {bound} against P1 / L0 {most:.7}; {}",
            notes[0]
        );
    }
    let (code, doc) = check_json(&fixture("twist/taut"), &["--design"]);
    assert_eq!(code, Some(0), "{doc:?}");
    let notes = arr(doc.get("notes").unwrap());
    assert!(
        notes
            .iter()
            .filter_map(Json::as_str)
            .all(|n| !n.contains("slack")),
        "{notes:?}"
    );
}

// ---- rung K.6 (1.10.0's item 5): a sleeve's pressure, the friction it adds, its segments ----

/// A closed cylinder's binary STL at `path`: radius `r`, from z0 to z1 on
/// the z axis, `n` facets round, its sides' sagitta `r (1 - cos(pi / n))`
/// under the scenes' 1e-6 m `mesh_deflection`, so a `cylinder` guide of
/// radius r on it is on the mesh (the start checks' `guides_on_mesh`: a
/// ladder sleeve's core has no mesh, which they refuse).
#[expect(
    clippy::cast_precision_loss,
    reason = "a facet's angle from its index, of a few hundred"
)]
fn core_stl(path: &Path, r: f64, z0: f64, z1: f64, n: usize) {
    assert!(r * (1.0 - (std::f64::consts::PI / n as f64).cos()) < 1e-6);
    let p = |i: usize, z: f64| {
        let a = std::f64::consts::TAU * i as f64 / n as f64;
        [r * a.cos(), r * a.sin(), z]
    };
    let mut tris = Vec::new();
    for i in 0..n {
        tris.push([p(i, z0), p(i + 1, z0), p(i + 1, z1)]);
        tris.push([p(i, z0), p(i + 1, z1), p(i, z1)]);
        tris.push([[0.0, 0.0, z0], p(i + 1, z0), p(i, z0)]);
        tris.push([[0.0, 0.0, z1], p(i, z1), p(i + 1, z1)]);
    }
    write_stl(path, &tris);
}

/// Triangles as a binary STL at `path` (f32 vertices, no normals: the
/// reader takes them from the winding).
#[expect(
    clippy::cast_possible_truncation,
    reason = "an STL's f32 vertices and u32 count, from a few hundred facets"
)]
fn write_stl(path: &Path, tris: &[[[f64; 3]; 3]]) {
    let mut b = vec![0u8; 80];
    b.extend(u32::try_from(tris.len()).unwrap().to_le_bytes());
    for t in tris {
        b.extend([0u8; 12]);
        for v in t {
            for x in v {
                b.extend((*x as f32).to_le_bytes());
            }
        }
        b.extend([0u8; 2]);
    }
    std::fs::write(path, b).unwrap();
}

/// A box from `lo` to `hi` as a binary STL at `path`, its 12 facets wound
/// outward: a face guide on one of its faces is on the mesh.
fn box_stl(path: &Path, lo: [f64; 3], hi: [f64; 3]) {
    let c = |i: usize| {
        [
            if i & 1 == 0 { lo[0] } else { hi[0] },
            if i & 2 == 0 { lo[1] } else { hi[1] },
            if i & 4 == 0 { lo[2] } else { hi[2] },
        ]
    };
    // each face's corners counter-clockwise seen from outside
    let faces = [
        [0, 2, 3, 1],
        [4, 5, 7, 6],
        [0, 1, 5, 4],
        [2, 6, 7, 3],
        [0, 4, 6, 2],
        [1, 3, 7, 5],
    ];
    let tris: Vec<[[f64; 3]; 3]> = faces
        .iter()
        .flat_map(|f| [[c(f[0]), c(f[1]), c(f[2])], [c(f[0]), c(f[2]), c(f[3])]])
        .collect();
    write_stl(path, &tris);
}

/// A ladder sleeve case's scene copied into `d` with every fixed body (its
/// cores) given `core.stl`, a cylinder of the guide's radius over its track
/// ([`core_stl`]), its text (the compact form, [`compact`]) edited by
/// `edit`; the copy's path.
fn sleeve_scene(case: &str, d: &Path, edit: impl Fn(String) -> String) -> PathBuf {
    let src = case_scene(case);
    let text = compact(&src);
    let sc = loads(&text).unwrap();
    let g = ["bodies", "0", "guides", "0"];
    let num = |k: &str| at(&sc, &[g[0], g[1], g[2], g[3], k]);
    std::fs::create_dir_all(d).unwrap();
    core_stl(
        &d.join("core.stl"),
        num("radius"),
        num("z0"),
        num("z1"),
        512,
    );
    let meshed = text.replace(
        r#""kind": "fixed","#,
        r#""kind": "fixed", "mesh": "core.stl","#,
    );
    assert_ne!(meshed, text);
    let p = d.join("scene.json");
    std::fs::write(&p, edit(meshed)).unwrap();
    p
}

/// The notes of a `check --json` document that start with `head`.
fn notes_from(doc: &Json, head: &str) -> Vec<String> {
    arr(doc.get("notes").unwrap())
        .iter()
        .filter_map(Json::as_str)
        .filter(|n| n.starts_with(head))
        .map(String::from)
        .collect()
}

/// Rung K.6: the design check reports a sleeve's pressure profile at rest
/// and at each judged pose, the runner's normal force at its place, as
/// the run reports it at its lay.  `sleeve_bunch`'s three sleeves (each
/// four segments over three runners laid at 25 N on a 10 mm core) on cores
/// with a mesh: one `pressure` note a sleeve and a pose (rest and
/// `STROKE_POSES` more, the drive tables' corners added), each runner
/// at its laid place; the rest note's normal forces are the run's
/// `runner_normal` at frame 0, as the note prints them.
#[test]
fn a_sleeves_pressure_profile_is_noted_at_rest_and_at_each_pose() {
    let d = tmp("k6-pressure");
    let scene = sleeve_scene("sleeve_bunch", &d, |t| t);
    let (_, doc) = check_json(&scene, &[]);
    let poses = int(&doc, "poses");
    assert!(
        poses > stroke_poses() as usize,
        "rest, the poses and the corners"
    );
    let out = d.join("run");
    let o = run(&[&"run", &"--quiet", &"--no-check", &scene, &"--out", &out]);
    assert!(o.status.success(), "{}", text_of(&o));
    let mut z = involve_viewer::npz::Npz::open(&out.join("tendon.npz")).unwrap();
    let normal = z.array("runner_normal").unwrap().to_f64().unwrap();
    let meta = loads(&z.array("meta").unwrap().to_str().unwrap()).unwrap();
    let runners: Vec<String> = arr(meta.get("runners").unwrap())
        .iter()
        .map(|x| x.as_str().unwrap().to_string())
        .collect();
    for (i, (cable, core)) in [
        ("rough", "CoreRough"),
        ("smooth", "CoreSmooth"),
        ("fed", "CoreFed"),
    ]
    .into_iter()
    .enumerate()
    {
        let notes = notes_from(&doc, &format!("pressure {cable} on {core}/sleeve "));
        assert_eq!(notes.len(), poses, "{cable}: {notes:?}");
        for k in 1..4 {
            assert_eq!(runners[3 * i + k - 1], format!("{cable}:{k}:{core}:sleeve"));
        }
        let rest = (0..3)
            .map(|k| format!("{:.4}", normal[3 * i + k]))
            .collect::<Vec<_>>()
            .join(", ");
        let want = format!(
            "pressure {cable} on {core}/sleeve at rest: the runners' normal force {rest} N at \
             100.000 mm, 200.000 mm, 300.000 mm along the guide (nodes 1, 2, 3)"
        );
        assert!(notes[0].starts_with(&want), "{}\n{want}", notes[0]);
        println!("{}", notes[0]);
        println!("{}", notes[notes.len() - 1]);
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// Rung K.6: the friction a sleeve's pressure adds to the node its
/// `bears_on` names, from the scene's constants.  `sleeve_strings`: a
/// 1.9.0 sleeve of reach S (its ring's place) on a core of radius r (its
/// guide's), laid untwisted at rest with no pretension (L0 = S), bearing
/// on the strings' via, mu the friction table's (thread on rough); its
/// ring turns to the table's last angle q and holds, so from there its
/// twist is -q, its helix P = sqrt(S^2 + (r q)^2), its tension `EA (P -
/// S) / S` and its pressure `T r q^2 / P`.  The note says mu N is 0 at
/// rest and largest, mu times that pressure, from the pose the ring stops
/// at.
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the law the doc states"
)]
fn the_friction_a_sleeve_adds_to_its_bears_on_node_is_noted() {
    let d = tmp("k6-bears");
    let scene = sleeve_scene("sleeve_strings", &d, |t| t);
    let sc = loads(&std::fs::read_to_string(&scene).unwrap()).unwrap();
    let (_, doc) = check_json(&scene, &[]);
    let notes = notes_from(&doc, "friction strings/node 1 ");
    assert_eq!(notes.len(), 1, "{notes:?}");
    let s = at(&sc, &["bodies", "1", "position", "2"]);
    let r = at(&sc, &["bodies", "0", "guides", "0", "radius"]);
    let ea = at(&sc, &["tendons", "cables", "0", "EA"]);
    let mu = at(&sc, &["friction", "0", "2"]);
    let q = at(&sc, &["drives", "0", "angle", "3", "1"]);
    let t_hold = at(&sc, &["drives", "0", "angle", "2", "0"]);
    let p = s.hypot(r * q);
    let n = ea * (p - s) / s * r * q * q / p;
    let want = format!(
        "friction strings/node 1 (via on Core): the pressure of sleeve/segment 0 adds mu N = \
         0.0000 N to its holding bound at rest, up to {:.4} N at t = {t_hold:.4} s (mu {mu};",
        mu * n
    );
    println!("{}", notes[0]);
    assert!(notes[0].starts_with(&want), "{}\n{want}", notes[0]);
    let _ = std::fs::remove_dir_all(&d);
}

/// Rung K.6: a sleeve's stretch is judged segment by segment, through
/// the binary.  `sleeve_friction` (four segments of reach 0.1 m, turns n
/// each, on a 10 mm core, laid at rest) has its tip drawn out by its
/// table's last row, so with its runners as laid segment 3 stretches to
/// P / L0 = sqrt((0.1 + d)^2 + (r 2 pi n)^2) / sqrt(0.1^2 + (r 2 pi n)^2).
/// A `max_stretch` on segment 3's twist just under that is refused under
/// `--design` (exit 2, as `run` would), its region `sleeve/segment 3`; the same bound on
/// segment 2, which never stretches, is not; and the laid sleeve is slack
/// nowhere (no `twist` slack note: the lay's rounding is not slack).
#[test]
fn a_sleeves_stretch_is_judged_segment_by_segment() {
    let src = case_scene("sleeve_friction");
    let sc = loads(&std::fs::read_to_string(src).unwrap()).unwrap();
    let r = at(&sc, &["bodies", "0", "guides", "0", "radius"]);
    let turns = at(
        &sc,
        &["tendons", "cables", "0", "nodes", "3", "twist", "turns"],
    );
    let d = at(&sc, &["drives", "0", "angle", "2", "1"]);
    let rphi = r * std::f64::consts::TAU * turns;
    let x = (0.1 + d).hypot(rphi) / 0.1_f64.hypot(rphi);
    let key = format!(r#""turns": {turns}}}"#);
    let judged = |node: usize, m: f64| {
        let dir = tmp(&format!("k6-stretch-{node}"));
        let scene = sleeve_scene("sleeve_friction", &dir, |t| {
            let i = t.match_indices(&key).nth(node).unwrap().0;
            format!(
                "{}{}, \"max_stretch\": {m}}}{}",
                &t[..i],
                &key[..key.len() - 1],
                &t[i + key.len()..]
            )
        });
        let (code, doc) = check_json(&scene, &["--design"]);
        let _ = std::fs::remove_dir_all(&dir);
        let found: Vec<Json> = arr(doc.get("findings").unwrap())
            .iter()
            .filter(|f| s(f, "class") == "twist")
            .cloned()
            .collect();
        (code, found, notes_from(&doc, "twist "))
    };
    let (code, past, slack) = judged(3, x - 1e-6);
    println!("{past:?}");
    assert_eq!(code, Some(2));
    assert_eq!(past.len(), 1);
    assert_eq!(s(&past[0], "region"), "sleeve/segment 3");
    assert_eq!(s(&past[0], "level"), "REFUSE");
    assert!(slack.is_empty(), "{slack:?}");
    let (code, none, _) = judged(2, x - 1e-6);
    assert!(none.is_empty(), "{none:?}");
    assert_eq!(code, Some(0), "nothing else refuses the sleeve on its core");
}

// ---- rung U.5 (1.12.0's item 4): the coupling class ----

/// The `coupling` findings of `check --json` on `sc`: its status and each
/// finding of the class.
fn coupling_findings(sc: &Path) -> (Option<i32>, Vec<Json>) {
    let (code, j) = check_json(sc, &[]);
    let found = arr(j.get("findings").unwrap())
        .iter()
        .filter(|x| s(x, "class") == "coupling")
        .cloned()
        .collect();
    (code, found)
}

/// Rung U.5's REFUSE: a rack whose slide axis is not across its pinion's
/// hinge axis.  `coupling_rack` (a pinion about y, its rack along x) as
/// laid has no coupling finding; its rack's axis leaned out of the
/// pinion's plane, `[1, k, 0]`, has `|u_h x e_s| = 1 / sqrt(1 + k^2)`, so
/// `1 - |u_h x e_s|` is about k^2 / 2 against the fit `MESH_FIT`: at k^2 =
/// 8 `MESH_FIT` (four times past it) `coupling mesh: rack axis` is
/// refused on the rack, naming the angle and the 90 deg needed, and
/// `check` not enforced exits 65 with the tendon model's own refusal on
/// stderr, as `run` does (the design report on stdout first: the model
/// cannot be built, so the stroke's classes say nothing); enforced
/// (`--design`) `check` gives `run --design`'s status, 2, and writes the
/// same refusal files under `--out` (U.5 attempt 1's verifier's defect 1:
/// N.6's rule, check refuses what run refuses with run's status); at k^2
/// = `MESH_FIT` / 2 (a quarter of it) there is no finding and the scene
/// checks clean.
#[test]
fn a_rack_not_across_its_pinion_is_refused_by_the_coupling_class() {
    use involve_geom::consts::MESH_FIT;
    // the rack's mass and axis in version 19's writer's order (rung AN.6)
    const LAID: &str = r#""mass": 0.2, "axis": [1, 0, 0]"#;
    let d = tmp("coupling-rack-axis");
    let case = case_scene("coupling_rack");
    let leaned = |name: &str, k: f64| {
        copy_with(&case, &d.join(name), |t| {
            assert!(t.contains(LAID), "the case's rack");
            t.replace(LAID, &format!(r#""mass": 0.2, "axis": [1, {k}, 0]"#))
        })
    };
    let (code, none) = coupling_findings(&case);
    assert_eq!((code, none.len()), (Some(0), 0), "{none:?}");
    let (code, none) = coupling_findings(&leaned("fits", (MESH_FIT / 2.0).sqrt()));
    assert_eq!((code, none.len()), (Some(0), 0), "{none:?}");
    let sc = leaned("leans", (8.0 * MESH_FIT).sqrt());
    let (code, found) = coupling_findings(&sc);
    assert_eq!(code, Some(65), "the model refuses the pose too");
    let [f] = found.as_slice() else {
        panic!("one coupling finding: {found:?}")
    };
    println!("{} {}: {}", s(f, "level"), s(f, "region"), s(f, "reason"));
    assert_eq!(s(f, "level"), "REFUSE");
    assert_eq!(s(f, "region"), "coupling mesh: rack axis");
    assert_eq!(s(f, "body"), "Rack");
    assert!(s(f, "reason").contains("not across it"), "{f:?}");
    assert!(s(f, "adjustment").contains("90.00 deg needed"), "{f:?}");
    let o = run(&[&"check", &sc]);
    assert_eq!(o.status.code(), Some(65));
    assert!(
        text(&o.stdout).contains("REFUSE  coupling  coupling mesh: rack axis"),
        "{}",
        text(&o.stdout)
    );
    assert!(
        text(&o.stderr).contains("the rack's axis is not across the pinion's"),
        "{}",
        text(&o.stderr)
    );
    let o = run(&[&"run", &sc, &"--out", &d.join("run-plain")]);
    assert_eq!(o.status.code(), Some(65), "run not enforced: the model's");
    // enforced: check and run agree, 2, and write the same refusal
    let (cout, rout) = (d.join("check-design"), d.join("run-design"));
    let checked = run(&[&"check", &sc, &"--design", &"--out", &cout]);
    let ran = run(&[&"run", &sc, &"--design", &"--out", &rout]);
    println!(
        "check --design: {:?} {}; run --design: {:?} {}",
        checked.status.code(),
        text(&checked.stderr).trim(),
        ran.status.code(),
        text(&ran.stderr).trim()
    );
    assert_eq!(checked.status.code(), Some(2), "{}", text(&checked.stderr));
    assert_eq!(ran.status.code(), Some(2), "{}", text(&ran.stderr));
    assert!(
        text(&checked.stdout).contains("REFUSE  coupling  coupling mesh: rack axis"),
        "{}",
        text(&checked.stdout)
    );
    assert!(
        text(&checked.stderr)
            .contains("refused to start: the design check found 1 REFUSE finding(s)"),
        "{}",
        text(&checked.stderr)
    );
    assert!(
        !text(&checked.stderr).contains("not across the pinion's"),
        "enforced, the design gate refuses before the model, as run's does: {}",
        text(&checked.stderr)
    );
    for file in ["events.csv", "summary.md"] {
        let (from_check, from_run) = (
            std::fs::read_to_string(cout.join(file)).unwrap(),
            std::fs::read_to_string(rout.join(file)).unwrap(),
        );
        assert!(from_check.contains("coupling"), "{file}: {from_check}");
        assert_eq!(
            from_check, from_run,
            "{file}: check --design's refusal is run --design's"
        );
    }
    assert!(!rout.join("trajectory.npz").exists());
    let _ = std::fs::remove_dir_all(&d);
}

/// Rung U.5's WARN: a mesh of efficiency at or under one half (its back
/// share 2 - 1 / eta not positive) driven from `body_b`'s side alone.
/// `coupling_worm` (the motor on the worm, `body_a` of an efficiency-0.4
/// mesh) has no coupling finding; the same worm written the other way
/// round (the wheel `body_a`, the worm `body_b` at the inverse ratio, its
/// motor now on b's side) is warned, `coupling worm: self-locking`, on the
/// worm, the adjustment naming the swap; at an efficiency of one half
/// exactly it still is (the share 0), and just over it (the next double
/// above 0.5) it is not.
#[test]
fn a_self_locking_mesh_driven_from_its_b_side_is_warned_by_the_coupling_class() {
    const LAID: &str =
        r#""body_a": "Worm", "body_b": "Wheel", "ratio": 0.03125, "efficiency": 0.4"#;
    let d = tmp("coupling-self-locking");
    let case = case_scene("coupling_worm");
    let swapped = |name: &str, eta: f64| {
        copy_with(&case, &d.join(name), |t| {
            assert!(t.contains(LAID), "the case's worm");
            t.replace(
                LAID,
                &format!(
                    r#""body_a": "Wheel", "body_b": "Worm", "ratio": {}, "efficiency": {eta}"#,
                    1.0 / 0.03125
                ),
            )
        })
    };
    let (code, none) = coupling_findings(&case);
    assert_eq!((code, none.len()), (Some(0), 0), "{none:?}");
    for (name, eta, warned) in [
        ("worm-b", 0.4, true),
        ("half", 0.5, true),
        ("over-half", f64::from_bits(0.5_f64.to_bits() + 1), false),
    ] {
        let (code, found) = coupling_findings(&swapped(name, eta));
        assert_eq!(code, Some(0), "{name}: a WARN never refuses");
        if !warned {
            assert!(found.is_empty(), "{name}: {found:?}");
            continue;
        }
        let [f] = found.as_slice() else {
            panic!("{name}: one coupling finding: {found:?}")
        };
        println!(
            "{name}: {} {}: {}",
            s(f, "level"),
            s(f, "region"),
            s(f, "reason")
        );
        assert_eq!(s(f, "level"), "WARN");
        assert_eq!(s(f, "region"), "coupling worm: self-locking");
        assert_eq!(s(f, "body"), "Worm");
        assert!(s(f, "reason").contains("on Worm's side (Worm)"), "{f:?}");
        assert!(
            s(f, "adjustment").contains("swap body_a and body_b"),
            "{f:?}"
        );
    }
}

/// The findings of `class` in `check --json`'s document of `sc` (not
/// enforced: status 0).
fn findings_of(sc: &Path, class: &str) -> Vec<Json> {
    let (code, j) = check_json(sc, &[]);
    assert_eq!(code, Some(0), "{}", sc.display());
    arr(j.get("findings").unwrap())
        .iter()
        .filter(|x| s(x, "class") == class)
        .cloned()
        .collect()
}

/// A scene's JSON.
fn scene_json(sc: &Path) -> Json {
    loads(&std::fs::read_to_string(sc).unwrap()).unwrap()
}

/// An angle table's value at t (linear between its rows, its ends held).
fn table_at(rows: &[Json], t: f64) -> f64 {
    let row = |k: usize| (at(&rows[k], &["0"]), at(&rows[k], &["1"]));
    let (t0, q0) = row(0);
    if t <= t0 {
        return q0;
    }
    for k in 1..rows.len() {
        let ((ta, qa), (tb, qb)) = (row(k - 1), row(k));
        if t <= tb {
            return qa + (qb - qa) * (t - ta) / (tb - ta);
        }
    }
    row(rows.len() - 1).1
}

/// The stroke's times of a scene whose drives are angle tables: rest, the
/// evenly spaced poses to its duration and each table's least and
/// greatest value's time within it (`involve_design::stroke::times`).
fn stroke_times(j: &Json) -> Vec<f64> {
    let d = at(j, &["scenario", "duration"]);
    let n = stroke_poses();
    let mut ts: Vec<f64> = (0..=n).map(|k| d * f64::from(k) / f64::from(n)).collect();
    for dr in arr(j.get("drives").unwrap()) {
        let rows = arr(dr.get("angle").unwrap());
        let v = |k: usize| at(&rows[k], &["1"]);
        let lo = (0..rows.len()).fold(0, |b, k| if v(k) < v(b) { k } else { b });
        let hi = (0..rows.len()).fold(0, |b, k| if v(k) > v(b) { k } else { b });
        for k in [lo, hi] {
            let tk = at(&rows[k], &["0"]);
            if tk > 0.0 && tk < d {
                ts.push(tk);
            }
        }
    }
    ts.sort_by(f64::total_cmp);
    ts.dedup();
    ts
}

/// `v` turned by `th` about the unit `axis` (Rodrigues).
#[expect(clippy::many_single_char_names, reason = "Rodrigues's symbols")]
fn turned(v: [f64; 3], axis: [f64; 3], th: f64) -> [f64; 3] {
    let n = axis.iter().map(|a| a * a).sum::<f64>().sqrt();
    let a = axis.map(|x| x / n);
    let (c, s) = (th.cos(), th.sin());
    let ad = a[0] * v[0] + a[1] * v[1] + a[2] * v[2];
    let ax = [
        a[1] * v[2] - a[2] * v[1],
        a[2] * v[0] - a[0] * v[2],
        a[0] * v[1] - a[1] * v[0],
    ];
    [0, 1, 2].map(|i| v[i] * c + ax[i] * s + a[i] * ad * (1.0 - c))
}

fn vec3(j: &Json, path: &[&str]) -> [f64; 3] {
    [0, 1, 2].map(|i| {
        let mut p = path.to_vec();
        let k = i.to_string();
        p.push(&k);
        at(j, &p)
    })
}

/// Rung W.5's `pin` REFUSE (item 5): the parallelogram (the ladder's case)
/// with its rocker driven too, by the crank's table but its last angle
/// further, is over-constrained past t = 2 s.  Its pin's gap at a pose,
/// the least-squares closure over the coupler's one free angle, is the
/// rocker end's distance from the circle the coupler's end sweeps about
/// the crank's end, `| |P - B| - g |`.  `pin/open` (2 `eps_p` at its end) is
/// refused at the first stroke pose whose closed-form gap is past `eps_p`
/// (`PIN_GAP`'s top), naming the pin, its body and the pose; `pin/closed`
/// (`eps_p` / 2 at its end) has no finding, its least-squares closure being
/// within `eps_p`.  Enforced, `check --design` refuses (2).  The toggle
/// driven past its straight pose (the jaw at 1.15 times its straight
/// travel, rung W.4's case) is a drive past the loop's reach: refused at
/// the pose that drives it there, naming its pin.
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "the closed form's points and the finding, as the doc names them"
)]
#[expect(
    clippy::too_many_lines,
    reason = "the over-constrained pair, then the toggle past its reach"
)]
fn a_pin_the_drives_leave_open_is_refused_at_the_first_pose_past_eps_p() {
    use involve_scene::validate::PIN_GAP;
    let eps = PIN_GAP.hi;
    let gap = |j: &Json, t: f64| {
        let body = |name: &str| {
            arr(j.get("bodies").unwrap())
                .iter()
                .find(|b| s(b, "name") == name)
                .unwrap()
                .clone()
        };
        let drive = |name: &str| {
            arr(j.get("drives").unwrap())
                .iter()
                .find(|d| s(d, "body") == name)
                .map(|d| table_at(arr(d.get("angle").unwrap()), t))
                .unwrap()
        };
        let (crank, coupler, rocker) = (body("Crank"), body("Coupler"), body("Rocker"));
        let b = turned(
            vec3(&coupler, &["position"]),
            vec3(&crank, &["axis"]),
            drive("Crank"),
        );
        let g0 = vec3(&rocker, &["position"]);
        let pb = turned(
            vec3(j, &["tendons", "pins", "0", "point_b"]),
            vec3(&rocker, &["axis"]),
            drive("Rocker"),
        );
        let p = [0, 1, 2].map(|i| g0[i] + pb[i]);
        let pa = vec3(j, &["tendons", "pins", "0", "point_a"]);
        let g = pa.iter().map(|x| x * x).sum::<f64>().sqrt();
        let d = [0, 1, 2].map(|i| p[i] - b[i]);
        ((d.iter().map(|x| x * x).sum::<f64>()).sqrt() - g).abs()
    };
    let open = fixture("pin/open");
    let j = scene_json(&open);
    let times = stroke_times(&j);
    let end = *times.last().unwrap();
    assert!(
        (gap(&j, end) / (2.0 * eps) - 1.0).abs() < 1e-6,
        "{}",
        gap(&j, end)
    );
    let first = *times.iter().find(|&&t| gap(&j, t) > eps).unwrap();
    let found = findings_of(&open, "pin");
    println!(
        "pin/open: closed-form gap at its end {:e} m; first pose past eps_p {first} s (gap {:e} \
         m, the pose before it {:e} m): {found:?}",
        gap(&j, end),
        gap(&j, first),
        gap(
            &j,
            times[times
                .iter()
                .position(|&t| t.to_bits() == first.to_bits())
                .unwrap()
                - 1]
        )
    );
    let [f] = found.as_slice() else {
        panic!("one pin finding: {found:?}")
    };
    assert_eq!(s(f, "level"), "REFUSE");
    assert_eq!(s(f, "region"), "pin coupler_rocker");
    assert_eq!(s(f, "body"), "Coupler");
    assert_eq!(f.get("t").and_then(Json::as_f64), Some(first));
    assert!(
        s(f, "reason").starts_with("pins[0](coupler_rocker): its points stay ")
            && s(f, "reason").contains(&format!("at the pose the drives give at t = {first} s")),
        "{f:?}"
    );
    let (code, _) = check_json(&open, &["--design"]);
    assert_eq!(code, Some(2), "enforced, the pin's REFUSE refuses");
    // enforced, check and run agree and write the same refusal, carrying
    // `pin`, as the coupling's do (rung W.9: W.5's verifier's minor note 1)
    let d = tmp("pin-open-out");
    let (cout, rout) = (d.join("check-design"), d.join("run-design"));
    let checked = run(&[&"check", &open, &"--design", &"--out", &cout]);
    let ran = run(&[&"run", &open, &"--design", &"--out", &rout]);
    assert_eq!(checked.status.code(), Some(2), "{}", text(&checked.stderr));
    assert_eq!(ran.status.code(), Some(2), "{}", text(&ran.stderr));
    for file in ["events.csv", "summary.md"] {
        let (from_check, from_run) = (
            std::fs::read_to_string(cout.join(file)).unwrap(),
            std::fs::read_to_string(rout.join(file)).unwrap(),
        );
        assert!(from_check.contains("pin"), "{file}: {from_check}");
        assert_eq!(
            from_check, from_run,
            "{file}: check --design's refusal is run --design's"
        );
    }
    let events = std::fs::read_to_string(rout.join("events.csv")).unwrap();
    assert!(
        events.contains(",pin,Coupler,\"level=REFUSE region=pin coupler_rocker"),
        "{events}"
    );
    assert!(!rout.join("trajectory.npz").exists());
    let _ = std::fs::remove_dir_all(&d);

    let closed = fixture("pin/closed");
    let j = scene_json(&closed);
    let end = *stroke_times(&j).last().unwrap();
    assert!(
        (gap(&j, end) / (0.5 * eps) - 1.0).abs() < 1e-6,
        "{}",
        gap(&j, end)
    );
    assert!(findings_of(&closed, "pin").is_empty());
    assert!(
        findings_of(&closed, "singular").is_empty(),
        "over-constrained is the pin's alone"
    );

    // the toggle past straight: the jaw's last value 1.15 times its straight travel
    let toggle = fixture("singular/toggle");
    let j = scene_json(&toggle);
    let rows = arr(arr(j.get("drives").unwrap())[0].get("angle").unwrap());
    let straight = at(&rows[rows.len() - 1], &["1"]);
    let d = tmp("toggle-past");
    let past = copy_with(&toggle, &d, |t| {
        t.replacen(&format!("{straight}"), &format!("{}", 1.15 * straight), 1)
    });
    let found = findings_of(&past, "pin");
    println!("the toggle past straight: {found:?}");
    let [f] = found.as_slice() else {
        panic!("one pin finding: {found:?}")
    };
    assert_eq!((s(f, "level"), s(f, "region")), ("REFUSE", "pin jaw"));
    // its gap the jaw's overshoot past straight at that pose, the first past eps_p: the least
    // squares closure there has the links straight, its Jacobian singular, so Newton's
    // least-norm steps approach the overshoot from above, linearly, and stop where the gap
    // stops falling (within 1e-4 of it, measured 2e-5)
    let jp = scene_json(&past);
    let rows = arr(arr(jp.get("drives").unwrap())[0].get("angle").unwrap());
    let over = |t: f64| table_at(rows, t) - straight;
    let first = *stroke_times(&jp).iter().find(|&&t| over(t) > eps).unwrap();
    assert_eq!(f.get("t").and_then(Json::as_f64), Some(first));
    let r = s(f, "reason");
    let head = "its points stay ";
    let at = r.find(head).unwrap() + head.len();
    let gap_mm: f64 = r[at..at + r[at..].find(' ').unwrap()].parse().unwrap();
    let g = gap_mm * 1e-3;
    println!("its gap {g:e} m, the overshoot {:e} m", over(first));
    assert!(
        g >= over(first) - 1e-12 && g <= over(first) * (1.0 + 1e-4),
        "{gap_mm} mm, {} m",
        over(first)
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// Rung W.5's `singular` WARN (item 2's design half, the toggle case's
/// finding): the toggle clamp's ladder scene, its jaw held at 10 and 5 deg
/// short of straight, draws no `singular`; the same scene with its jaw
/// driven on to the toggle (`singular/toggle`, the links straight at its
/// last pose) draws it at that pose and none before it (the class keeps
/// the first pose it finds), on the jaw's coordinate, naming the loop's
/// pin.  The pair beside it straddles the bound sqrt(`eps_p` / L), L the
/// loop's span (the jaw's point from Link1's hinge at the scene's pose):
/// `singular/near` (0.95 of it at its last pose) warns with that value,
/// `singular/short` (1.05) does not.
#[test]
fn the_toggle_draws_singular_at_its_toggle_and_none_before_it() {
    use involve_scene::validate::PIN_GAP;
    let laid = case_scene("toggle_clamp");
    assert!(findings_of(&laid, "singular").is_empty());
    let toggle = fixture("singular/toggle");
    let j = scene_json(&toggle);
    let rows = arr(arr(j.get("drives").unwrap())[0].get("angle").unwrap());
    let t_toggle = at(&rows[rows.len() - 1], &["0"]);
    let times = stroke_times(&j);
    assert_eq!(
        times.last().unwrap().to_bits(),
        t_toggle.to_bits(),
        "the toggle is the last pose"
    );
    let found = findings_of(&toggle, "singular");
    println!("singular/toggle: {found:?}");
    let [f] = found.as_slice() else {
        panic!("one singular finding: {found:?}")
    };
    assert_eq!(
        (s(f, "level"), s(f, "region"), s(f, "body")),
        ("WARN", "loop jaw: Jaw", "Jaw")
    );
    // at the toggle's pose, so at none of the poses before it
    assert_eq!(f.get("t").and_then(Json::as_f64), Some(t_toggle));
    assert!(
        s(f, "reason").contains(&format!("as Jaw drives it at t = {t_toggle} s")),
        "{f:?}"
    );
    // the bound and the value the reason gives
    let jaw = arr(j.get("bodies").unwrap())
        .iter()
        .find(|b| s(b, "name") == "Jaw")
        .unwrap()
        .clone();
    let span = vec3(&jaw, &["position"])
        .iter()
        .map(|x| x * x)
        .sum::<f64>()
        .sqrt();
    let bound = (PIN_GAP.hi / span).sqrt();
    let value = |f: &Json| -> f64 {
        let r = s(f, "reason");
        let head = "a least singular value of ";
        let at = r.find(head).unwrap() + head.len();
        r[at..at + r[at..].find(' ').unwrap()].parse().unwrap()
    };
    assert!(s(f, "reason").contains(&format!("under sqrt(eps_p / L) = {bound:.3e}")));
    // a double root is found to the square root of the precision: the closure's gap L a^2 at
    // float's floor leaves the links within about sqrt(eps) rad of straight
    assert!(value(f) < f64::EPSILON.sqrt(), "{}", value(f));
    let near = findings_of(&fixture("singular/near"), "singular");
    let [n] = near.as_slice() else {
        panic!("one singular finding: {near:?}")
    };
    println!(
        "singular/near: {} against 0.95 bound {}",
        value(n),
        0.95 * bound
    );
    assert!((value(n) / (0.95 * bound) - 1.0).abs() < 1e-3);
    assert!(findings_of(&fixture("singular/short"), "singular").is_empty());
}

/// Rung X.5's `screw` class through the binary, on the ladder's two screw
/// cases, each number from the case's own scene.  `screw_lock`'s `Hold`
/// (p 2 mm on r 4 mm, mu 0.2: `mu_eff` >= tan(lambda) = p / (2 pi r)) has
/// no drive, so it is warned, `screw Hold: self-locking`, on its body, the
/// adjustment naming a motor and the pitch 2 pi r `mu_eff` its lead angle
/// would clear the friction angle at; its `Slip` (p 8 mm, over that) is
/// not.  `screw_lift`'s `Nut` (the same thread, a motor on it) is no
/// finding but a note giving its raising efficiency tan(lambda) /
/// tan(lambda + phi); with its drive taken away it is warned.  A WARN never
/// refuses (status 0).
#[test]
fn a_self_locking_screw_is_noted_with_its_motor_and_warned_without_one() {
    use std::f64::consts::PI;
    let d = tmp("screw-self-locking");
    let num = |sc: &Json, path: &[&str]| -> f64 {
        let path = &now(sc, path)[..];
        let mut j = sc;
        for k in path {
            j = match (k.parse::<usize>(), j) {
                (Ok(i), Json::Array(v)) => &v[i],
                _ => j.get(k).unwrap_or_else(|| panic!("{k}")),
            };
        }
        j.as_f64().unwrap()
    };
    let lock = case_scene("screw_lock");
    let sc = scene_json(&lock);
    let (p_hold, p_slip) = (
        num(&sc, &["bodies", &body_index(&sc, "Hold"), "pitch"]),
        num(&sc, &["bodies", &body_index(&sc, "Slip"), "pitch"]),
    );
    let (mu, r) = (
        num(&sc, &["tendons", "joints", "0", "mu"]),
        num(&sc, &["tendons", "joints", "0", "radius"]),
    );
    assert!(mu >= p_hold / (2.0 * PI * r) && mu < p_slip / (2.0 * PI * r));
    let (code, j) = check_json(&lock, &[]);
    assert_eq!(code, Some(0), "a WARN never refuses");
    let found: Vec<Json> = arr(j.get("findings").unwrap())
        .iter()
        .filter(|x| s(x, "class") == "screw")
        .cloned()
        .collect();
    let [f] = found.as_slice() else {
        panic!("one screw finding: {found:?}")
    };
    println!("{} {}: {}", s(f, "level"), s(f, "region"), s(f, "reason"));
    println!("  -> {}", s(f, "adjustment"));
    assert_eq!(s(f, "level"), "WARN");
    assert_eq!(s(f, "region"), "screw Hold: self-locking");
    assert_eq!(s(f, "body"), "Hold");
    assert!(s(f, "reason").contains("no drive turns it"), "{f:?}");
    let clear = format!("{:.3} mm", 2.0 * PI * r * mu * 1e3);
    assert!(
        s(f, "adjustment").contains("put a motor on Hold") && s(f, "adjustment").contains(&clear),
        "{f:?} against {clear}"
    );
    // the motor's screw: a note, no finding
    let lift = case_scene("screw_lift");
    let (code, j) = check_json(&lift, &[]);
    assert_eq!(code, Some(0));
    assert!(
        !arr(j.get("findings").unwrap())
            .iter()
            .any(|x| s(x, "class") == "screw"),
        "{j:?}"
    );
    let sc = scene_json(&lift);
    let tan_l = num(&sc, &["bodies", &body_index(&sc, "Nut"), "pitch"])
        / (2.0 * PI * num(&sc, &["tendons", "joints", "0", "radius"]));
    let phi = num(&sc, &["tendons", "joints", "0", "mu"]).atan();
    let eta = format!("{:.1} %", 100.0 * tan_l / (tan_l.atan() + phi).tan());
    let notes: Vec<&str> = arr(j.get("notes").unwrap())
        .iter()
        .filter_map(Json::as_str)
        .filter(|n| n.starts_with("screw Nut self-locks"))
        .collect();
    let [note] = notes.as_slice() else {
        panic!("one screw note: {j:?}")
    };
    println!("note: {note}");
    assert!(
        note.contains("with its motor off") && note.contains(&eta),
        "{note} against {eta}"
    );
    // the same screw with its motor taken away: warned
    let bare = copy_with(&lift, &d.join("bare"), |t| {
        // the scene's drives taken out of its document (rung AN.6: the compact form is one
        // line, so no line of it is the drives' alone)
        let Json::Object(mut top) = loads(&t).unwrap() else {
            panic!("an object")
        };
        assert!(top.iter().any(|(k, _)| k == "drives"), "the lift's drives");
        top.retain(|(k, _)| k != "drives");
        involve_scene::json::dumps(
            &Json::Object(top),
            &involve_scene::json::DumpOptions::compact(),
        )
    });
    let found = findings_of(&bare, "screw");
    let [f] = found.as_slice() else {
        panic!("one screw finding: {found:?}")
    };
    assert_eq!(
        (s(f, "level"), s(f, "region")),
        ("WARN", "screw Nut: self-locking")
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// Rung AM.10 (GitHub #35, triage 0040; attempt 1's verifier's defect 1): a
/// screw loaded through a contact by a body of one coordinate on the world
/// carries that body's mass in its thread's normal while the contact is
/// closed (the push a column of the step since 1.27.0), so its thread is
/// the model's Painleve bound with m + M in it, M the body's generalised
/// mass carried onto the travel by the contact's rates at the lay
/// (`docs/model.md`, the screw's paragraph).  On `screw_contact_heavy` (a
/// push along the axis, rates 1 and -1, so M is the ram's mass) the bound
/// fails past
///
///   M* = I (1 + `mu_eff` tan(lambda)) / (r^2 tan(lambda) (`mu_eff` - tan(lambda))) - m,
///
/// derived here from the scene's own numbers: the case's 50 kg is warned,
/// region `screw Screw: contact lift`, its adjustment naming the bumper and
/// M*; a ram a part in a million over M* is warned and one a part in a
/// million under is not.  A WARN never refuses (status 0).  What the run
/// does on either side is
/// `a_screw_lowering_through_a_contact_holds_inside_its_painleve_bound`'s.
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "the bound's quantities, named as in the doc"
)]
fn a_screw_loaded_through_a_contact_past_its_painleve_bound_is_warned() {
    use std::f64::consts::PI;
    let d = tmp("screw-contact-painleve");
    let case = case_scene("screw_contact_heavy");
    let sc = scene_json(&case);
    let at_screw = body_index(&sc, "Screw");
    let screw = ["bodies", at_screw.as_str()];
    let m = at(&sc, &[screw[0], screw[1], "mass"]);
    // the axis is z and the centre of mass on it: I about the axis is I_zz
    let i = at(&sc, &[screw[0], screw[1], "inertia", "2", "2"]);
    let p = at(&sc, &[screw[0], screw[1], "pitch"]);
    let r = at(&sc, &["tendons", "joints", "0", "radius"]);
    let mu_eff = at(&sc, &["tendons", "joints", "0", "mu"])
        / at(&sc, &["tendons", "joints", "0", "flank_angle"]).cos();
    let tan = p / (2.0 * PI * r);
    let star = i * (1.0 + mu_eff * tan) / (r * r * tan * (mu_eff - tan)) - m;
    let ram = at(&sc, &["bodies", &body_index(&sc, "Ram"), "mass"]);
    println!("M* = {star:.6} kg, the case's ram {ram} kg");
    assert!(star > 0.0 && ram > star);
    let region = "screw Screw: contact lift";
    // the case runs with --no-check and has no meshes, which the start checks require of a
    // body with guides: each body a box its face guide is a face of (the screw's tip at z
    // 0.04 of its frame, 4 mm square; the ram's foot at its z 0, 16 mm square)
    let meshed = |name: &str, mass: f64| {
        let sc = copy_with(&case, &d.join(name), |t| {
            t.replace(
                r#""name": "Screw","#,
                r#""name": "Screw", "mesh": "screw.stl","#,
            )
            .replace(r#""name": "Ram","#, r#""name": "Ram", "mesh": "ram.stl","#)
            .replace(
                &format!(r#""mass": {ram:?}"#),
                &format!(r#""mass": {mass:?}"#),
            )
        });
        let dir = sc.parent().unwrap();
        box_stl(
            &dir.join("screw.stl"),
            [-0.002, -0.002, 0.0],
            [0.002, 0.002, 0.04],
        );
        box_stl(
            &dir.join("ram.stl"),
            [-0.008, -0.008, 0.0],
            [0.008, 0.008, 0.06],
        );
        sc
    };
    let with_ram = |name: &str, mass: f64| {
        findings_of(&meshed(name, mass), "screw")
            .into_iter()
            .filter(|f| s(f, "region") == region)
            .collect::<Vec<Json>>()
    };
    let found = findings_of(&meshed("case", ram), "screw");
    let [f] = found.as_slice() else {
        panic!("one screw finding: {found:?}")
    };
    println!("{} {}: {}", s(f, "level"), s(f, "region"), s(f, "reason"));
    println!("  -> {}", s(f, "adjustment"));
    assert_eq!((s(f, "level"), s(f, "region")), ("WARN", region));
    assert_eq!(s(f, "body"), "Screw");
    let stars = format!("{star:.3} kg");
    assert!(
        s(f, "reason").contains("Ram") && s(f, "reason").contains("lowers"),
        "{f:?}"
    );
    assert!(
        s(f, "adjustment").contains("bumper") && s(f, "adjustment").contains(&stars),
        "{f:?} against {stars}"
    );
    let over = with_ram("over", star * (1.0 + 1e-6));
    assert_eq!(over.len(), 1, "a part in a million over M*: {over:?}");
    let under = with_ram("under", star * (1.0 - 1e-6));
    assert!(under.is_empty(), "a part in a million under M*: {under:?}");
    let _ = std::fs::remove_dir_all(&d);
}

/// Rung X.5's `spring` class on a joint spring's travel through the binary,
/// the point spring's peer (`the_spring_class_triggers_along_the_stroke_and_just_does_not`):
/// the ladder's `torsion_lid`, its torsion spring given a `max_deflection`.
/// Laid at q = 0 with its rest 1.2 rad from it, a travel under that is
/// passed at rest (the finding at t = 0, its deflection `0 - rest`), one at
/// the rest's size is not (at it is within, the run's
/// `joint_beyond_travel`).  Its rest moved to the lay and the lid driven by
/// an angle table to `TURN` at the run's end, a travel under `TURN` is passed
/// at the stroke's last pose, where it is farthest beyond.  Enforced, the run
/// refuses to start and its events.csv holds the finding on the lid.
#[test]
fn a_joint_springs_travel_is_refused_at_rest_and_along_the_stroke() {
    const REST: f64 = 1.2;
    const TURN: f64 = 1.0;
    let lid = case_scene("torsion_lid");
    let d = tmp("design-joint-spring");
    let rest_line = format!(r#""rest": {REST}}}"#);
    let edit = |dir: &str, rest: f64, max: f64, drive: bool| {
        let line = format!(r#""rest": {rest}, "max_deflection": {max}}}"#);
        copy_with(&lid, &d.join(dir), |t| {
            assert!(t.contains(&rest_line), "torsion_lid's rest is {REST}");
            let t = t.replace(&rest_line, &line);
            if drive {
                let dur = num_at(&scene_json(&lid), &["scenario", "duration"]);
                t.replace(
                    r#" "scenario""#,
                    &format!(
                        r#" "drives": [{{"body": "Lid", "type": "angle", "angle": [[0, 0], [{dur}, {TURN}]]}}],
 "scenario""#
                    ),
                )
            } else {
                t
            }
        })
    };
    let one = |sc: &Path| -> Json {
        let found = findings_of(sc, "spring");
        let [f] = found.as_slice() else {
            panic!("one spring finding: {found:?}")
        };
        println!(
            "{} {} at t = {}: {}",
            s(f, "level"),
            s(f, "region"),
            f.get("t").and_then(Json::as_f64).unwrap_or(f64::NAN),
            s(f, "reason")
        );
        println!("  -> {}", s(f, "adjustment"));
        assert_eq!(
            (s(f, "level"), s(f, "region"), s(f, "body")),
            ("REFUSE", "spring torsion", "Lid")
        );
        f.clone()
    };
    // at rest: laid 1.2 rad from its rest
    let max = REST / 2.0;
    let past = edit("rest", REST, max, false);
    let f = one(&past);
    assert_eq!(f.get("t").and_then(Json::as_f64), Some(0.0), "{f:?}");
    let rad = |x: f64| format!("{x:.4} rad ({:.2} deg)", x.to_degrees());
    let want = format!(
        "is {} from its rest at rest (q {}, its rest {})",
        rad(-REST),
        rad(0.0),
        rad(REST)
    );
    assert!(s(&f, "reason").contains(&want), "{f:?} against {want}");
    assert!(
        s(&f, "reason").contains(&format!("max_deflection {}", rad(max))),
        "{f:?}"
    );
    assert!(findings_of(&edit("at", REST, REST, false), "spring").is_empty());
    // along the stroke: driven to TURN at the run's end
    let max = TURN / 2.0;
    let f = one(&edit("stroke", 0.0, max, true));
    let dur = num_at(&scene_json(&lid), &["scenario", "duration"]);
    assert_eq!(f.get("t").and_then(Json::as_f64), Some(dur), "{f:?}");
    assert!(
        s(&f, "reason").contains(&format!(
            "is {} from its rest at t = {dur:.4} s of the stroke",
            rad(TURN)
        )),
        "{f:?}"
    );
    assert!(findings_of(&edit("stroke_in", 0.0, TURN, true), "spring").is_empty());
    // enforced: refused before the solve, the finding its event at rest
    let out = d.join("out");
    let o = run(&[&"run", &past, &"--design", &"--out", &out]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o.stderr));
    let ev = std::fs::read_to_string(out.join("events.csv")).unwrap();
    assert!(ev.contains("0.000000,spring,Lid,"), "{ev}");
    assert!(!out.join("trajectory.npz").exists());
    let _ = std::fs::remove_dir_all(&d);
}

/// The number at `path` in a scene's JSON, the path named in the old
/// layout ([`now`]).
fn num_at(sc: &Json, path: &[&str]) -> f64 {
    let path = &now(sc, path)[..];
    let mut j = sc;
    for k in path {
        j = j.get(k).unwrap_or_else(|| panic!("{k}"));
    }
    j.as_f64().unwrap()
}

/// The pin's numbers in a `pin/load` fixture: its load (the arm's mass times
/// gravity, the only force on it), its `break_load` and its `safety_factor`.
fn pin_numbers(sc: &Json) -> (f64, f64, f64) {
    let arm = arr(sc.get("bodies").unwrap())
        .iter()
        .find(|b| s(b, "name") == "Arm")
        .unwrap();
    let g = arr(sc.get("scenario").unwrap().get("gravity").unwrap())
        .iter()
        .map(|x| x.as_f64().unwrap().powi(2))
        .sum::<f64>()
        .sqrt();
    // version 19's `joints` (rung AN.6: the fixtures rewritten), at the top level
    let joint = &arr(sc.get("joints").unwrap())[0];
    let pin = joint.get("pin").unwrap();
    (
        arm.get("mass").unwrap().as_f64().unwrap() * g,
        pin.get("break_load").unwrap().as_f64().unwrap(),
        pin.get("safety_factor").unwrap().as_f64().unwrap(),
    )
}

/// The newton figure a `pin_load` reason prints (`pin_loads::newtons`).
fn newtons(x: f64) -> String {
    format!("{x:.4} N")
}

/// Rung AA.5 (1.17.0): `pin_load` names the pin's body, `body B/pin`, and
/// its reason holds the load across it, its limit `break_load /
/// safety_factor` and its parts in newtons and its radius in millimetres,
/// each the fixture's own numbers; the WARN names the share.  A load that
/// rises over the stroke is found at the pose where it is largest, past the
/// limit there and not at rest.
#[test]
fn a_pin_past_its_limit_is_refused_and_past_its_share_warned() {
    for (case, level) in [("past", "REFUSE"), ("share", "WARN")] {
        let sc = fixture(&format!("pin/load/{case}"));
        let (load, brk, sf) = pin_numbers(&scene_json(&sc));
        let f = findings_of(&sc, "pin_load");
        assert_eq!(f.len(), 1, "{case}: {f:?}");
        let f = &f[0];
        assert_eq!(s(f, "level"), level, "{case}");
        assert_eq!(s(f, "region"), "body Arm/pin", "{case}");
        assert_eq!(s(f, "body"), "Arm", "{case}");
        let reason = s(f, "reason");
        for want in [
            newtons(load),
            newtons(brk / sf),
            newtons(brk),
            "on a 1.500 mm radius pin".to_string(),
        ] {
            assert!(reason.contains(&want), "{case}: {want} in {reason}");
        }
        if level == "WARN" {
            // the share as `involve limits` prints it (this crate does not depend on the design
            // crate's `PIN_LOAD_SHARE`)
            let o = run(&[&"limits", &"--json"]);
            let share = at(
                &loads(&text(&o.stdout)).unwrap(),
                &["design", "pin_load_share", "value"],
            );
            assert!(
                reason.contains(&format!("design.pin_load_share ({share})")),
                "{reason}"
            );
        }
        assert!(s(f, "adjustment").contains("break_load is over"), "{f:?}");
    }
    // a load rising over the stroke: none at rest (under the share there), past the limit at
    // the end, and the finding at the end's pose
    let sc = fixture("pin/load/under_share");
    let (load, brk, sf) = pin_numbers(&scene_json(&sc));
    let duration = num_at(&scene_json(&sc), &["scenario", "duration"]);
    let push = 2.0 * brk / sf;
    let d = tmp("pin_load_ramp");
    let ramp = copy_with(&sc, &d, |t| {
        // version 19's `loads` at the top level (rung AN.6), which its writer leaves out
        // empty: written before the scenario
        assert!(
            !t.contains("\"loads\"") && t.contains("\"scenario\": {"),
            "{t}"
        );
        t.replace(
            "\"scenario\": {",
            &format!(
                "\"loads\": [{{\"body\": \"Arm\", \"force\": [[0, 0, 0, 0], [{duration}, 0, \
                 0, {}]]}}], \"scenario\": {{",
                -push
            ),
        )
    });
    let f = findings_of(&ramp, "pin_load");
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(s(&f[0], "level"), "REFUSE");
    let t = f[0].get("t").and_then(Json::as_f64).unwrap();
    assert!(
        (t - duration).abs() < 1e-12,
        "found at {t}, not at {duration}"
    );
    assert!(s(&f[0], "reason").contains(&newtons(load + push)), "{f:?}");
    let _ = std::fs::remove_dir_all(&d);
}

// ---- rung AJ.10 (1.23.1, GitHub #25's pin side): a pin laid open beside a held law ----

/// GitHub #25's pin side (triage 0029): `pin/law/open` (#25's minimal, `heel_pin` laid 5e-8 m
/// open beside law `esc_fixed` held at gap 0), its closed twin `pin/law/closed`, and
/// `pin/law/driven` (the closed twin with the Key's drive at 0.002 rad at t = 0, the pin
/// 0.128 mm open at the start).  Rung AJ.10 warned the first and third (region `pin heel_pin:
/// law esc_fixed`), predicting the stop each run made on the law's row in its first step.
/// Rung AI.6 (1.24.0's item 8, bin (a)) gives each row its own gam, the law's its follower's
/// mass, not the scene's largest, and the step settles the pin's closing: all three run their
/// whole duration with no step halved, so the WARN, predicting a stop the step no longer
/// makes, was retired (the owner's ruling on AI.6; #30's lesson: a finding is what its
/// fixture's run does).  Held here both ways: no `pin` finding on any of the three, and each
/// run exits 0 with no step halved (a change that brings the stop back fails here).
#[test]
fn a_pin_laid_open_beside_a_held_law_runs_and_is_not_warned() {
    let d = tmp("pin_law");
    for twin in ["open", "closed", "driven"] {
        let sc = fixture(&format!("pin/law/{twin}"));
        let f = findings_of(&sc, "pin");
        assert!(f.is_empty(), "{twin}: {f:?}");
        let o = run(&[&"run", &sc, &"--out", &d.join(format!("{twin}.isim"))]);
        let out = text(&o.stdout);
        assert_eq!(o.status.code(), Some(0), "{twin}: {}", text(&o.stderr));
        assert!(out.contains("(0 halved,"), "{twin}: {out}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

// ---- rung AB.5 (1.18.0's item 4): a belt's grip ----

/// The `belt` findings' grip in N m, as their reason prints it
/// (`grips <body> for <x> N m`).
fn grip_of(f: &Json) -> f64 {
    let r = s(f, "reason");
    let at = r.find(" for ").unwrap_or_else(|| panic!("{r}")) + " for ".len();
    let end = at + r[at..].find(" N m").unwrap();
    r[at..end].parse().unwrap()
}

/// Rung AB.5: the design check's capstan limit at rest is each ladder
/// case's derived slip threshold (AB.0-derive sections 6 and 7), from the
/// scene's own numbers, to the reason's nine decimals:
///
/// - `belt_slip` (two pulleys on fixed centres at `pretension` T0, mu on
///   both, Small's wrap theta1 = pi - 2 asin((r2 - r1) / C) the smaller):
///   `2 T0 r1 (e - 1) / (e + 1)`, e = e^(mu theta1);
/// - `belt_tensioner` (the slack side round an idler on a slide loaded by a
///   constant force F along it, the carriage and idler's weight along it
///   too, the idler's two spans along the slide, so c = 2; Small's wrap
///   theta1 = pi / 2 - asin((r2 - r1) / C)): `T_slack (e - 1) r1`,
///   `T_slack = (F + m g) / c`.
///
/// Each scene's `slip` belt's motor is over its threshold and is the one
/// REFUSE, at Small (`slip/node 0`); its `hold` belt's is under it, and
/// with the default `safety_factor` of 1 has no finding.
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "the derivation's symbols: e, g, f, c beside the scene's JSON"
)]
fn a_belts_grip_is_its_ladder_cases_derived_slip_threshold() {
    let ladders = cases_dir();
    for case in ["belt_slip", "belt_tensioner"] {
        let sc = ladders.join(case).join("scene.json");
        let j = scene_json(&sc);
        let num = |path: &[&str]| at(&j, path);
        let r1 = num(&["tendons", "cables", "1", "nodes", "0", "radius"]);
        let r2 = num(&["tendons", "cables", "1", "nodes", "1", "radius"]);
        let mu = num(&["friction", "0", "2"]);
        let small = arr(j.get("bodies").unwrap())
            .iter()
            .position(|b| s(b, "name") == "SmallSlip")
            .unwrap()
            .to_string();
        let large = arr(j.get("bodies").unwrap())
            .iter()
            .position(|b| s(b, "name") == "LargeSlip")
            .unwrap()
            .to_string();
        let centres =
            num(&["bodies", &large, "position", "0"]) - num(&["bodies", &small, "position", "0"]);
        let tilt = ((r2 - r1) / centres).asin();
        let want = if case == "belt_slip" {
            let e = (mu * (std::f64::consts::PI - 2.0 * tilt)).exp();
            let t0 = num(&["tendons", "cables", "1", "pretension"]);
            2.0 * t0 * r1 * (e - 1.0) / (e + 1.0)
        } else {
            let e = (mu * (std::f64::consts::FRAC_PI_2 - tilt)).exp();
            // the slip carriage's load along its axis (its axis -z, the load's -z component) and
            // the carriage's and idler's weight along it
            let bodies = arr(j.get("bodies").unwrap());
            let mass = |n: &str| {
                bodies
                    .iter()
                    .find(|b| s(b, "name") == n)
                    .map(|b| at(b, &["mass"]))
                    .unwrap()
            };
            let g = -num(&["scenario", "gravity", "2"]);
            let f = -num(&["scenario", "loads", "1", "force", "0", "3"]);
            // c = dP/dy: the idler's two spans run along its slide, each lengthened by its travel
            let c = 2.0;
            let t_slack = (f + (mass("CarriageSlip") + mass("IdlerSlip")) * g) / c;
            t_slack * (e - 1.0) * r1
        };
        let found = findings_of(&sc, "belt");
        println!("{case}: derived {want:.12} N m; {found:?}");
        let [one] = found.as_slice() else {
            panic!("{case}: one belt finding: {found:?}")
        };
        assert_eq!(
            (s(one, "level"), s(one, "region")),
            ("REFUSE", "slip/node 0")
        );
        assert_eq!((s(one, "cable"), s(one, "body")), ("slip", "SmallSlip"));
        let got = grip_of(one);
        assert!(
            (got - want).abs() <= 5e-10,
            "{case}: the check's limit {got} against the derived {want}"
        );
    }
}

/// Rung AE.6 (AB.5's note 6): a belt that slips is told the adjustment of
/// its cause, each fixture made by `tests/design/belt/make.py`:
///
/// - `belt/frictionless` (no friction pair for the belt, so mu 0 and
///   e = 1 at Small, the binding pulley, laid at its pretension): a grip of
///   0 that no tension clears, so the reason and the adjustment name the
///   missing friction at Small (its mu 0, e = 1) and the tension it is laid
///   at, and never "laid slack";
/// - `belt/slipping` (friction, laid at its pretension, the stall twice the
///   limit): the tension's factor, the drive over the grip times the cord's
///   `safety_factor`, and never "laid slack";
/// - `belt/slack` (friction, no pretension): a grip of 0, "laid slack".
#[test]
fn a_slipping_belts_adjustment_names_its_cause() {
    let one = |case: &str| {
        let sc = fixture(case);
        let found = findings_of(&sc, "belt");
        let [f] = found.as_slice() else {
            panic!("{case}: one belt finding: {found:?}")
        };
        println!("{case}: {}\n  -> {}", s(f, "reason"), s(f, "adjustment"));
        assert_eq!((s(f, "level"), s(f, "body")), ("REFUSE", "Small"), "{case}");
        (scene_json(&sc), f.clone())
    };
    let slack = "laid slack";
    let (j, f) = one("belt/frictionless");
    assert!(grip_of(&f).abs() <= 0.0, "{f:?}");
    // no friction pair names the belt's material, so its mu at Small is the reader's 0
    assert!(j.get("friction").is_none(), "{j:?}");
    let t0 = at(&j, &["tendons", "cables", "0", "pretension"]);
    assert!(t0 > 0.0);
    assert!(
        s(&f, "reason").ends_with(": no friction at Small, its mu 0, e = 1"),
        "{f:?}"
    );
    let adj = s(&f, "adjustment");
    assert!(
        adj.starts_with(&format!(
            "friction at Small: the belt's mu there is 0, so e = 1 and its tension at rest \
             ({t0:.4} N) grips nothing"
        )),
        "{adj}"
    );
    assert!(!adj.contains(slack), "{adj}");
    let (j, f) = one("belt/slipping");
    let sf = at(&j, &["tendons", "cables", "0", "safety_factor"]);
    let stall = at(&j, &["drives", "0", "stall_torque"]);
    let adj = s(&f, "adjustment");
    let factor = stall * sf / grip_of(&f);
    assert!(
        adj.starts_with(&format!(
            "the belt's tension at rest (its pretension, or its tensioner's force) times at \
             least {factor:.4}, more wrap or friction at Small"
        )),
        "{adj}"
    );
    assert!(
        !adj.contains(slack) && !s(&f, "reason").contains("mu 0"),
        "{f:?}"
    );
    let (j, f) = one("belt/slack");
    assert!(at(&j, &["tendons", "cables", "0", "pretension"]).abs() <= 0.0);
    assert!(grip_of(&f).abs() <= 0.0, "{f:?}");
    assert!(
        s(&f, "adjustment").starts_with("a tension at rest: the belt is laid slack"),
        "{f:?}"
    );
}

/// Rung AB.5: a loop the derivation does not cover is not judged, and the
/// notes say why by name: `belt_ratio`'s belt with a via on the frame
/// between its pulleys.  And a closed cord with an `end` node is the
/// reader's refusal (exit 65), named by the node, before the check.
#[test]
fn a_belt_the_derivation_does_not_cover_is_not_judged_and_an_end_is_refused() {
    let sc = case_scene("belt_ratio");
    let large = r#"{"type": "wrap", "body": "Large", "point": [0, 0, 0], "axis": [0, 1, 0], "radius": 0.025}"#;
    let with = |node: &str, dir: &str| {
        copy_with(&sc, &tmp(dir), |t| {
            t.replace(large, &format!("{large},\n     {node}"))
        })
    };
    let via = with(
        r#"{"type": "via", "body": "Frame", "point": [0.04, 0, -0.03]}"#,
        "belt-via",
    );
    let (code, j) = check_json(&via, &[]);
    assert_eq!(code, Some(0));
    let notes = notes_from(&j, "belt belt: its grip is not judged: ");
    println!("{notes:?}");
    assert_eq!(
        notes,
        [
            "belt belt: its grip is not judged: node 2 on Frame is a via, and the derivation \
          covers a loop of wraps alone"
        ]
    );
    assert!(findings_of(&via, "belt").is_empty());
    let end = with(
        r#"{"type": "end", "body": "Frame", "point": [0.04, 0, 0.05]}"#,
        "belt-end",
    );
    let o = run(&[&"check", &end]);
    let err = text(&o.stderr);
    println!("{err}");
    assert_eq!(o.status.code(), Some(65), "{err}");
    assert!(
        // version 19's reader names the cord in `cords` (rung AN.6)
        err.contains(
            "cords[0](belt).nodes[2](Frame).type: expected 'via' or 'wrap' on a closed cord"
        ),
        "{err}"
    );
}

/// Rung AD.5 (goal-v1.20.0's item 4): the force laws' findings, in the
/// spring class, each region `force <name>`, on the law's `body_a`, at rest
/// (`tests/design/force/`, `make.py`'s derivation):
///
/// - a magnet whose pull at its gap at rest, F(L) = F0 (g0 / (g0 + L))^2,
///   is under the pull the rest of the scene opens it with: on the latch's
///   door (a slide along the line) the constant load itself, so `magnet_weak`
///   needs 1.01 F(L) and `magnet_holds` 0.99 of it, no finding; on a lid (a
///   hinge, the magnet at its tip a out over a plate below it) its torsion
///   spring's moment k (rest - 0) less its weight's m g c, over the tip's
///   lever a, so `lid_weak` WARNs at (1.01 k* rest - m g c) / a and
///   `lid_holds` does not.  The WARN prints the hold and the need to four
///   decimals and the F0 that would hold, F0 need / hold;
/// - a bumper laid compressed without `preload` is refused with the run's
///   own lay's words (`exit_65_a_bumper_laid_compressed_without_preload`'s),
///   its adjustment the preload k (`rest_length` - laid) that lays it; laid
///   touching, a few eps short of its `rest_length` where the lay's rounding
///   lets the run build it, no finding;
/// - a magnet laid touching, its gap under the check's difference step, is
///   judged as at 1 mm, and the run agrees (`force_touching`).
#[test]
fn a_magnet_that_cannot_hold_is_warned_and_a_bumper_laid_compressed_refused() {
    force_magnets();
    force_bumpers();
}

/// The magnets of [`a_magnet_that_cannot_hold_is_warned_and_a_bumper_laid_compressed_refused`].
fn force_magnets() {
    let force = |name: &str| fixture(&format!("force/{name}"));
    let hold_of = |sc: &Json| {
        let (f0, g0) = (
            at(sc, &["tendons", "forces", "0", "F0"]),
            at(sc, &["tendons", "forces", "0", "g0"]),
        );
        let gap = {
            let a = at(sc, &["tendons", "forces", "0", "point_a", "2"]);
            let b = at(sc, &["tendons", "forces", "0", "point_b", "2"]);
            let (ax, bx) = (
                at(sc, &["tendons", "forces", "0", "point_a", "0"]),
                at(sc, &["tendons", "forces", "0", "point_b", "0"]),
            );
            ((a - b).powi(2) + (ax - bx).powi(2)).sqrt()
        };
        (f0, f0 * (g0 / (g0 + gap)).powi(2))
    };
    let gap_of = |sc: &Json| {
        let (f0, hold) = hold_of(sc);
        let g0 = at(sc, &["tendons", "forces", "0", "g0"]);
        // F = F0 (g0 / (g0 + L))^2 read back: L = g0 (sqrt(F0 / F) - 1)
        g0 * ((f0 / hold).sqrt() - 1.0)
    };
    let warn = |name: &str, need: f64| {
        let sc = scene_json(&force(name));
        let (f0, hold) = hold_of(&sc);
        let gap = gap_of(&sc) * 1e3;
        let f = findings_of(&force(name), "spring");
        assert_eq!(f.len(), 1, "{name}: {f:?}");
        let x = &f[0];
        println!("{name}: {}", s(x, "reason"));
        assert_eq!(
            (s(x, "level"), s(x, "region")),
            ("WARN", "force catch"),
            "{x:?}"
        );
        assert!(
            s(x, "reason").starts_with(&format!(
                "magnet catch pulls {hold:.4} N at its gap {gap:.3} mm at rest, under the {need:.4} N \
                 along its line"
            )),
            "{name}: {x:?}"
        );
        assert!(
            s(x, "adjustment").contains(&format!("its F0 at least {:.4} N", f0 * need / hold)),
            "{x:?}"
        );
    };
    // the door: the load along the line
    let load = |name: &str| {
        at(
            &scene_json(&force(name)),
            &["scenario", "loads", "0", "force", "0", "1"],
        )
    };
    let (_, hold) = hold_of(&scene_json(&force("magnet_weak")));
    assert!(load("magnet_weak") > hold && load("magnet_holds") < hold);
    warn("magnet_weak", load("magnet_weak"));
    assert!(findings_of(&force("magnet_holds"), "spring").is_empty());
    // the lid: the spring's moment less the weight's, over the tip's lever
    let need = |name: &str| {
        let sc = scene_json(&force(name));
        let stiff = at(&sc, &["tendons", "springs", "0", "stiffness"]);
        let rest = at(&sc, &["tendons", "springs", "0", "rest"]);
        let lid = body_index(&sc, "Lid");
        let mass = at(&sc, &["bodies", &lid, "mass"]);
        let com = at(&sc, &["bodies", &lid, "com", "0"]);
        let grav = -at(&sc, &["scenario", "gravity", "2"]);
        let lever = at(&sc, &["tendons", "forces", "0", "point_a", "0"]);
        (stiff * rest - mass * grav * com) / lever
    };
    assert!(need("lid_weak") > hold && need("lid_holds") < hold);
    warn("lid_weak", need("lid_weak"));
    assert!(findings_of(&force("lid_holds"), "spring").is_empty());
    force_touching(&warn, &load, &hold_of);
}

/// A magnet laid touching (rung AD.5's attempt 2, its verify's defect 1):
/// its gap under the check's difference step `FD_STEP` (1e-6 m), the
/// latch's plate 1e-9 m behind the door's point, its seat kept, so the need
/// is the load itself, as at 1 mm (the length's own difference read L / h
/// there, a need 1000 times the load), and the run agrees: under 1.01 of
/// the pull a `magnet_release`, under 0.99 none; and a gap of a sum's
/// rounding alone (5.6e-17 m), under 0.99 F0, no finding.
fn force_touching(
    warn: &dyn Fn(&str, f64),
    load: &dyn Fn(&str) -> f64,
    hold_of: &dyn Fn(&Json) -> (f64, f64),
) {
    let force = |name: &str| fixture(&format!("force/{name}"));
    let step = 1e-6; // design::forces::FD_STEP
    let sc = scene_json(&force("magnet_touching_weak"));
    let gap = -at(&sc, &["tendons", "forces", "0", "point_b", "0"]);
    assert!(gap > 0.0 && gap < step / 100.0, "under the step: {gap}");
    let (_, hold) = hold_of(&sc);
    assert!(load("magnet_touching_weak") > hold && load("magnet_touching_holds") < hold);
    warn("magnet_touching_weak", load("magnet_touching_weak"));
    assert!(findings_of(&force("magnet_touching_holds"), "spring").is_empty());
    // the run agrees: a release under the larger load, none under the smaller
    for (name, want) in [("magnet_touching_weak", 1), ("magnet_touching_holds", 0)] {
        let d = tmp(&format!("design_{name}"));
        let o = run(&[
            &"run",
            &force(name),
            &"--out",
            &d,
            &"--duration",
            &"0.05",
            &"-q",
        ]);
        assert!(o.status.success(), "{name}: {}", text(&o.stderr));
        let ev = std::fs::read_to_string(d.join("events.csv")).unwrap();
        let n = ev
            .lines()
            .filter(|l| l.contains(",magnet_release,"))
            .count();
        println!("{name}: {n} magnet_release in 0.05 s");
        assert_eq!(n, want, "{name}: {ev}");
    }
    // the rounding's gap: the door's x and its point's sum a few eps past the plate's
    let sc = scene_json(&force("magnet_rounded_holds"));
    let (x, a, b) = (
        at(&sc, &["bodies", &body_index(&sc, "Door"), "position", "0"]),
        at(&sc, &["tendons", "forces", "0", "point_a", "0"]),
        at(&sc, &["tendons", "forces", "0", "point_b", "0"]),
    );
    let gap = x + a - b;
    assert!(gap > 0.0 && gap < 1e-15, "{gap}");
    let (f0, g0) = (
        at(&sc, &["tendons", "forces", "0", "F0"]),
        at(&sc, &["tendons", "forces", "0", "g0"]),
    );
    assert!(load("magnet_rounded_holds") < f0 * (g0 / (g0 + gap)).powi(2));
    assert!(findings_of(&force("magnet_rounded_holds"), "spring").is_empty());
}

/// `involve_design::forces::MAGNET_HOLD_RTOL`, read from the design crate's
/// source (this crate does not depend on it): the magnet WARN's relative
/// tolerance.
fn magnet_hold_rtol() -> f64 {
    let src =
        std::fs::read_to_string(involve_testkit::repo_root().join("crates/design/src/forces.rs"))
            .unwrap();
    let head = "pub const MAGNET_HOLD_RTOL: f64 = ";
    let at = src.find(head).expect("forces.rs: MAGNET_HOLD_RTOL") + head.len();
    src[at..at + src[at..].find(';').unwrap()]
        .trim()
        .parse()
        .unwrap()
}

/// Rung AJ.6 (GitHub #30, triage 0034): the magnet and `free_body` WARNs
/// say what they do not count, and neither predicts the run.
///
/// - The magnet WARN compares with `MAGNET_HOLD_RTOL`, relative to the
///   pull: the latch's door under (1 + rtol / 2) F(L) is no finding (a seat
///   laid at the balance, scene 83's 7.5e-6 over it), under (1 + 2 rtol)
///   F(L) a WARN; `force/make.py`'s copy of the constant is the source's.
/// - Its words name what it leaves out (the stops, contacts, pins, slots,
///   laws between joints and couplings, and a bumper's push easing as the
///   gap opens) and no longer say "lets go at the run's start": #30's minimal scene
///   (`force/gate_on_rest`, a gate resting on a world face, its magnet
///   under the weight along its line) is warned, and its run holds the
///   gate on the face: no `magnet_release`, the contact closed.
/// - `free_body` counts a force law on the body: the loose part hung on a
///   magnet (`free_body/on_magnet`) is no finding and its run holds it;
///   `free_body/loose` is warned in words that name what the rule weighs
///   and not "falls from the first step".
#[test]
fn the_magnet_and_free_body_warns_say_what_they_do_not_count() {
    let force = |name: &str| fixture(&format!("force/{name}"));
    let rtol = magnet_hold_rtol();
    let make = std::fs::read_to_string(fixtures_dir().join("force/make.py")).unwrap();
    assert!(
        make.contains(&format!("\nRTOL = {rtol:e}\n")),
        "force/make.py's RTOL is not MAGNET_HOLD_RTOL = {rtol:e}"
    );
    // docs/model.md quotes it ("The design check", `spring`; docs_model.rs's UNKEYED)
    let page = std::fs::read_to_string(involve_testkit::repo_root().join("docs/model.md")).unwrap();
    assert!(
        page.contains(&format!("`MAGNET_HOLD_RTOL` ({rtol:e} of F(L)")),
        "docs/model.md does not quote MAGNET_HOLD_RTOL = {rtol:e}"
    );
    // the door's load against F(L_s) = F0 (g0 / (g0 + L))^2, L the plate's 1 mm
    let share = |name: &str| {
        let sc = scene_json(&force(name));
        let f = |k: &str| at(&sc, &["tendons", "forces", "0", k]);
        let gap = -at(&sc, &["tendons", "forces", "0", "point_b", "0"]);
        let hold = f("F0") * (f("g0") / (f("g0") + gap)).powi(2);
        at(&sc, &["scenario", "loads", "0", "force", "0", "1"]) / hold - 1.0
    };
    for (name, times, want) in [("magnet_balance", 0.5, 0), ("magnet_past_balance", 2.0, 1)] {
        let over = share(name);
        println!("{name}: the load over the pull by {over:e} (rtol {rtol:e})");
        assert!((over / rtol - times).abs() < 1e-6, "{name}: {over:e}");
        let found = findings_of(&force(name), "spring");
        assert_eq!(found.len(), want, "{name}: {found:?}");
    }
    let said = |x: &Json, not: &[&str]| {
        let r = s(x, "reason");
        for gone in ["lets go", "run's start", "falls from", "nothing catches"] {
            assert!(!r.contains(gone), "a prediction of the run, {gone:?}: {r}");
        }
        for n in not {
            assert!(r.contains(n), "{n:?} not said: {r}");
        }
    };
    for name in ["magnet_past_balance", "magnet_weak", "gate_on_rest"] {
        let f = findings_of(&force(name), "spring");
        assert_eq!(f.len(), 1, "{name}: {f:?}");
        println!("{name}: {}", s(&f[0], "reason"));
        said(
            &f[0],
            &[
                "Not counted: what the stops, contacts, pins, slots, laws between joints and \
                 couplings carry",
                "a bumper's push easing as the gap opens",
            ],
        );
    }
    // the gate's run: held on its face by the contact the WARN does not count
    let d = tmp("design_gate_on_rest");
    let o = run(&[&"run", &force("gate_on_rest"), &"--out", &d, &"-q"]);
    assert!(o.status.success(), "{}", text(&o.stderr));
    let ev = std::fs::read_to_string(d.join("events.csv")).unwrap();
    println!("gate_on_rest's run:\n{ev}");
    assert!(!ev.contains(",magnet_release,"), "{ev}");
    assert!(ev.contains(",contact_close,Gate,contact=rest "), "{ev}");
    // free_body: a force law counts; the loose part's words
    let free = |name: &str| fixture(&format!("free_body/{name}"));
    assert!(findings_of(&free("on_magnet"), "free_body").is_empty());
    let f = findings_of(&free("loose"), "free_body");
    assert_eq!(f.len(), 1, "{f:?}");
    println!("loose: {}", s(&f[0], "reason"));
    said(
        &f[0],
        &[
            "no cord, spring, force law, stop, contact, pin or slot is on it",
            "Not counted: the loads, as a hold",
        ],
    );
    let d = tmp("design_on_magnet");
    let o = run(&[&"run", &free("on_magnet"), &"--out", &d, &"-q"]);
    assert!(o.status.success(), "{}", text(&o.stderr));
    let mut z = involve_viewer::npz::Npz::open(&d.join("tendon.npz")).unwrap();
    let len = z.array("force_law_length").unwrap().to_f64().unwrap();
    // both laws on the same two points: every column is the one gap
    let laid = len[0];
    let most = len.iter().map(|l| (l - laid).abs()).fold(0.0, f64::max);
    println!("on_magnet: the magnet's gap {laid} m laid, off it by {most:e} m at most");
    // held at its seat: the gap moves by the seat's give alone (its push over its stiffness,
    // 7 N / 1e5 N/m = 7e-5 m at most), not the part's fall (g t^2 / 2 = 4.9e-4 m in 0.01 s)
    assert!(most < 1e-4, "{most:e}");
}

/// The bumpers of [`a_magnet_that_cannot_hold_is_warned_and_a_bumper_laid_compressed_refused`].
fn force_bumpers() {
    let force = |name: &str| fixture(&format!("force/{name}"));
    let sc = scene_json(&force("bumper_compressed"));
    let pad = |p: &str| at(&sc, &["tendons", "forces", "0", p]);
    let (stiff, rest) = (pad("stiffness"), pad("rest_length"));
    // the part at the origin, the frame's point below it (rung AN.6: version 19's writer
    // writes the default `position` out, and the stay's anchor before the part is dropped)
    let part = &arr(sc.get("bodies").unwrap())[body_index(&sc, "Part").parse::<usize>().unwrap()];
    assert!(
        part.get("position")
            .is_none_or(|p| arr(p).iter().all(|x| x.as_f64() == Some(0.0))),
        "{part:?}"
    );
    let laid = -at(&sc, &["tendons", "forces", "0", "point_b", "2"]);
    let found = findings_of(&force("bumper_compressed"), "spring");
    assert_eq!(found.len(), 1, "{found:?}");
    let x = &found[0];
    println!(
        "bumper_compressed: {} / {}",
        s(x, "reason"),
        s(x, "adjustment")
    );
    assert_eq!(
        (s(x, "level"), s(x, "region"), s(x, "body")),
        ("REFUSE", "force pad", "Part")
    );
    // the lay's lengths as it prints them
    let g6 = |x: f64| involve_scene::json::py_format_g(x, 6);
    assert_eq!(
        s(x, "reason"),
        format!(
            "force law pad: a bumper laid compressed without preload ({} m laid, {} m shorter \
             than its rest_length {} m: give its push at the lay as preload)",
            g6(laid),
            g6(rest - laid),
            g6(rest)
        )
    );
    assert!(
        s(x, "adjustment").contains(&format!("= {:.4} N", stiff * (rest - laid))),
        "{x:?}"
    );
    let sc = scene_json(&force("bumper_touching"));
    let (z, b) = (
        at(&sc, &["bodies", &body_index(&sc, "Part"), "position", "2"]),
        at(&sc, &["tendons", "forces", "0", "point_b", "2"]),
    );
    assert!(
        z - b < at(&sc, &["tendons", "forces", "0", "rest_length"]),
        "laid a few eps short"
    );
    assert!(findings_of(&force("bumper_touching"), "spring").is_empty());
}

/// Rung AG.3 (the batch's item 5): `involve pack` runs the design check
/// after the start checks and prints its report on stderr, the lines
/// `involve check` prints (check's stdout and stderr, pack's stderr
/// alone, since pack's stdout is its own "written" line).  Not enforced,
/// a REFUSE finding is a report and the file is written (0); enforced by
/// `--design` or the scene's `design_check: true`, it refuses the pack
/// (2) and no file is written; `--no-check` packs it silently.  The file
/// is the same bytes whether checked or not: the checks write nothing
/// into it.
#[test]
fn pack_reports_the_design_check_and_refuses_only_when_enforced() {
    let sc = fixture("cord_clearance/touch");
    let d = tmp("design_pack");
    std::fs::create_dir_all(&d).unwrap();
    // not enforced: check's lines, exit 0, the file written
    let check = run(&[&"check", &sc]);
    assert_eq!(check.status.code(), Some(0), "{}", text(&check.stderr));
    let plain = d.join("plain.iscene");
    let o = run(&[&"pack", &sc, &"-o", &plain]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    assert_eq!(
        text(&o.stderr),
        format!("{}{}", text(&check.stderr), text(&check.stdout)),
        "pack's report is check's lines"
    );
    assert!(
        text(&o.stderr).contains("REFUSE  cord_clearance"),
        "{}",
        text(&o.stderr)
    );
    assert!(plain.exists());
    // --design: refused, 2, check --design's lines then pack's own last
    // line, no file
    let check = run(&[&"check", &sc, &"--design"]);
    assert_eq!(check.status.code(), Some(2), "{}", text(&check.stderr));
    let refused = d.join("refused.iscene");
    let o = run(&[&"pack", &sc, &"-o", &refused, &"--design"]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o.stderr));
    let e = text(&o.stderr);
    let (body, last) = e
        .trim_end()
        .rsplit_once('\n')
        .unwrap_or_else(|| panic!("{e}"));
    assert_eq!(
        format!("{body}\n"),
        format!("{}{}", text(&check.stdout), text(&check.stderr)),
        "pack --design's report is check --design's lines"
    );
    assert!(
        last.starts_with("involve pack: not packed, no file written; --no-check packs"),
        "{last}"
    );
    assert!(!refused.exists());
    // the scene's design_check: true refuses it as --design does
    let enforcing = copy_with(&sc, &d.join("enforcing"), |t| enforcing(&t));
    let o = run(&[&"pack", &enforcing, &"-o", &refused]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o.stderr));
    assert!(!refused.exists());
    // --no-check: nothing checked, nothing said on stderr, the file the
    // same bytes as the checked pack's
    let quiet = d.join("quiet.iscene");
    let o = run(&[&"pack", &sc, &"-o", &quiet, &"--design", &"--no-check"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    assert_eq!(text(&o.stderr), "");
    assert!(std::fs::read(&quiet).unwrap() == std::fs::read(&plain).unwrap());
    let _ = std::fs::remove_dir_all(&d);
}

// ---- rung AI.5 (1.24.0's item 6): the WARNs at the lay name `strict` and the fallback ----

/// A fixture's folder with its scene's solver settings (`solver`, version 19's place for the
/// old tendon settings, rung AN.6) given `strict` true, written into `to` beside links to the
/// folder's other files (its meshes), as `strict.rs` writes its scenes.
fn strict_twin(dir: &Path, to: &Path) -> PathBuf {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        if e.file_name() != "scene.json" {
            std::os::unix::fs::symlink(e.path(), to.join(e.file_name())).unwrap();
        }
    }
    let mut d = loads(&std::fs::read_to_string(dir.join("scene.json")).unwrap()).unwrap();
    let Json::Object(top) = &mut d else {
        panic!("an object")
    };
    if !top.iter().any(|(k, _)| k == "solver") {
        top.push(("solver".into(), Json::Object(Vec::new())));
    }
    let Some((_, Json::Object(s))) = top.iter_mut().find(|(k, _)| k == "solver") else {
        panic!("{}: solver", dir.display())
    };
    s.push(("strict".into(), Json::Bool(true)));
    let p = to.join("scene.json");
    std::fs::write(
        &p,
        involve_scene::json::dumps(&d, &involve_scene::json::DumpOptions::scene()),
    )
    .unwrap();
    p
}

/// GitHub #23's and #29's minimals (`contact/coplanar_four`, a free tote on four coplanar
/// pads on a tray an angle table tilts; `contact/handover`, a can rolled from a fixed shelf
/// onto a coplanar fixed plate).  Rung AJ.7 warned both (regions `contacts
/// tote_c1|tote_c2|tote_c3|tote_c4: coplanar` and `contacts shelf|trap: handover`), and rung
/// AI.5 held #23's WARN here to its run, which stopped at 0.350303 s with both attempts named
/// (`the_fallbacks_warns_say_what_the_run_does`).  Since rung AI.8 the step solves the four
/// pads as one patch and takes the can from the shelf to the plate (the face it is past held
/// open, the two one patch over the overlap), so both run rigidly; a WARN predicting a stop the
/// step no longer makes is a wrong one (the owner's rule since AI.6, #30's lesson), and the two
/// rules leave the sets the step settles unwarned.  Held here both ways: no finding of either
/// rule's region on either, and each run exits 0 with no step regularized, as laid and with
/// `strict` true (a change that brings the stop back fails here).
#[test]
fn the_coplanar_pads_and_the_handover_run_and_are_not_warned() {
    let d = tmp("coplanar_runs");
    for (rel, suffix) in [
        ("contact/coplanar_four", ": coplanar"),
        ("contact/handover", ": handover"),
    ] {
        let laid = fixture(rel);
        let strict = strict_twin(laid.parent().unwrap(), &d.join(rel).join("strict"));
        for (sc, how) in [(laid, "laid"), (strict, "strict")] {
            let f: Vec<Json> = findings_of(&sc, "stop")
                .into_iter()
                .filter(|f| s(f, "region").ends_with(suffix))
                .collect();
            assert!(f.is_empty(), "{rel} {how}: {f:?}");
            let out = d.join(rel).join(format!("out-{how}"));
            let o = run(&[&"run", &sc, &"--out", &out, &"--no-pack", &"--no-check"]);
            let so = text(&o.stdout);
            println!("{rel} ({how}): exit {:?}: {}", o.status.code(), so.trim());
            assert_eq!(o.status.code(), Some(0), "{rel} {how}: {}", text(&o.stderr));
            assert!(!so.contains(" regularized"), "{rel} {how}: {so}");
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// GitHub #22 (triage 0026): `singular/dead_friction` (#22's minimal, a crank-rocker laid at
/// its dead point with a pad's friction on the rocker), its twins `singular/dead_friction_past`
/// (the crank laid 0.25 rad past) and `singular/dead_friction_mu0` (the pad at mu 0).  Rung
/// AJ.8 warned the first (region `loop knee: friction of contact rub`), predicting the stop
/// its run made 2.7 ms in; rung AI.2's fallback ran it with regularized steps, and rung
/// AI.7's determined-row rule (the pad's stuck row repeats a rate the loop's rows and the
/// pad's normal fix, so it takes the slip at its rate's sign) runs it rigidly.  A WARN
/// predicting a stop the step no longer makes is a wrong one, so the owner's ruling on AI.7
/// retired it, as AJ.10's pin WARN was at AI.6 (#30's lesson).  Held here both ways: no
/// `singular` finding on any of the three, and each run exits 0 with no step regularized,
/// the minimal with `strict` true too (a change that brings the stop back fails here).
#[test]
fn a_dead_point_with_friction_runs_and_is_not_warned() {
    let d = tmp("dead_friction");
    let minimal = fixture("singular/dead_friction");
    let strict = strict_twin(
        minimal.parent().unwrap(),
        &d.join("dead_friction").join("strict"),
    );
    for (name, sc) in [
        ("dead_friction", minimal.clone()),
        ("dead_friction_past", fixture("singular/dead_friction_past")),
        ("dead_friction_mu0", fixture("singular/dead_friction_mu0")),
        ("dead_friction strict", strict),
    ] {
        let f = findings_of(&sc, "singular");
        assert!(f.is_empty(), "{name}: {f:?}");
        let out = d.join("out").join(name.replace(' ', "_"));
        let o = run(&[&"run", &sc, &"--out", &out, &"--no-pack", &"--no-check"]);
        let so = text(&o.stdout);
        println!("{name}: exit {:?}: {}", o.status.code(), so.trim());
        assert_eq!(o.status.code(), Some(0), "{name}: {}", text(&o.stderr));
        assert!(!so.contains(" regularized"), "{name}: {so}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// The counts `involve run`'s last line gives `what` (as "N least-norm directions"), 0 where
/// the line has none.
fn run_count(line: &str, what: &str) -> usize {
    line.split([',', '(', ')'])
        .map(str::trim)
        .find_map(|part| part.strip_suffix(what).map(str::trim))
        .map_or(0, |n| n.parse().unwrap())
}

/// Rung AM.15 (GitHub #44's item 7, triage 0050): a law and a contact both closed at the lay
/// on the law's follower coordinate are warned (`law NAME|contact CONTACT: both closed`, the
/// fallback family's fifth configuration, `crates/design/src/laws.rs`), and the peer with the
/// contact laid open by twice `STOP_PAST` is not.  The WARN's ground is the run's: the closed
/// pair's two normal rows on one coordinate cost the step what the open peer does not (on
/// 1.27.0 a rescue, 16 halvings and 2427 least-norm directions against one halving and 39),
/// held here as at least ten times the peer's least-norm directions and more halvings.  Both
/// run to their end: #44's scene 27, which stopped its first step on 1.25.0, is not in the
/// report's attachments, and no lay of the configuration built for this rung stops on 1.24.0
/// or after, so the WARN says the step may not settle it, not that it stops.
#[test]
fn a_law_and_a_contact_closed_together_are_warned_and_their_peer_is_not() {
    let d = tmp("closed_beside");
    let region = "law cam|contact seated: both closed";
    let mut counts = Vec::new();
    for (name, want) in [("closed_beside", 1), ("closed_beside_open", 0)] {
        let sc = fixture(&format!("law/{name}"));
        let f = findings_of(&sc, "law");
        let hits: Vec<&Json> = f.iter().filter(|x| s(x, "region") == region).collect();
        assert_eq!(hits.len(), want, "{name}: {f:?}");
        for x in hits {
            assert_eq!(s(x, "level"), "WARN", "{x:?}");
            assert!(s(x, "reason").contains("solver.strict"), "{x:?}");
        }
        let out = d.join(name);
        let o = run(&[&"run", &sc, &"--out", &out, &"--no-pack"]);
        let so = text(&o.stdout);
        println!("{name}: exit {:?}: {}", o.status.code(), so.trim());
        assert_eq!(o.status.code(), Some(0), "{name}: {}", text(&o.stderr));
        let line = so.lines().last().unwrap_or("");
        counts.push((
            run_count(line, "least-norm directions"),
            run_count(line, "halved"),
        ));
    }
    let ((ln, hv), (ln_open, hv_open)) = (counts[0], counts[1]);
    assert!(ln >= 10 * ln_open.max(1), "{counts:?}");
    assert!(hv > hv_open, "{counts:?}");
    let _ = std::fs::remove_dir_all(&d);
}

/// Body `name`'s mesh's extent along axis k in its own frame, read from the scene's STL.
fn mesh_extent(sc: &Path, name: &str, k: usize) -> (f64, f64) {
    let doc = scene_json(sc);
    let body = arr(doc.get("bodies").unwrap())
        .iter()
        .find(|b| s(b, "name") == name)
        .unwrap();
    let m = involve_scene::stl::load_stl(sc.parent().unwrap().join(s(body, "mesh"))).unwrap();
    let lo = m
        .vertices
        .iter()
        .map(|v| v[k])
        .fold(f64::INFINITY, f64::min);
    let hi = m
        .vertices
        .iter()
        .map(|v| v[k])
        .fold(f64::NEG_INFINITY, f64::max);
    (lo, hi)
}

/// Rung AN.12 (2.0.0's item 5): an `interference` row names the two bodies (its region
/// `A|B`, its body the first), the pose (at rest, or the stroke's time) and the depth in the
/// table's millimetres, derived here from the fixture's meshes: the shaft through the wall at
/// rest, half the wall's thickness deep; the arm turned into the block at the stroke's last
/// pose, its length past the block's face.  `check --design` does not refuse on it (a WARN),
/// and an `acknowledged` pattern on `interference:Frame|Shaft` notes it.
#[test]
fn an_interference_names_the_two_bodies_the_pose_and_the_depth() {
    let shaft = fixture("interference/shaft_through_wall");
    let (lo, hi) = mesh_extent(&shaft, "Frame", 0);
    let f = findings_of(&shaft, "interference");
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(
        (s(&f[0], "level"), s(&f[0], "region"), s(&f[0], "body")),
        ("WARN", "Frame|Shaft", "Frame")
    );
    let want = format!("overlap at rest, {:.3} mm deep", (hi - lo) / 2.0 * 1e3);
    assert!(s(&f[0], "reason").contains(&want), "{want:?} in {f:?}");
    let arm = fixture("interference/arm_into_block");
    let length = mesh_extent(&arm, "Arm", 0).1;
    let face = mesh_extent(&arm, "Frame", 1).0;
    let f = findings_of(&arm, "interference");
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(s(&f[0], "region"), "Frame|Arm");
    assert_eq!(f[0].get("t").and_then(Json::as_f64), Some(1.0), "{f:?}");
    let want = format!(
        "at the stroke's pose t = 1 s, {:.3} mm deep",
        (length - face) * 1e3
    );
    assert!(s(&f[0], "reason").contains(&want), "{want:?} in {f:?}");
    // a WARN: enforced, the check passes
    let (code, j) = check_json(&shaft, &["--design"]);
    assert_eq!((code, int(&j, "warn")), (Some(0), 1));
    // acknowledged by its key
    let d = tmp("interference_noted");
    let noted = copy_with(&shaft, &d, |t| {
        t.replacen(
            "\"bodies\":",
            "\"acknowledged\": [{\"region\": \"interference:Frame|Shaft\", \"reason\": \"the fixture\"}], \"bodies\":",
            1,
        )
    });
    assert!(
        std::fs::read_to_string(&noted)
            .unwrap()
            .contains("acknowledged")
    );
    let (code, j) = check_json(&noted, &[]);
    assert_eq!((code, int(&j, "warn"), int(&j, "noted")), (Some(0), 0, 1));
    let _ = std::fs::remove_dir_all(&d);
}
