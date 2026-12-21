//! The scene reader's refusals an agent reads (rung AK.9, 1.25.0, item 8:
//! the refusal audit).  Every `SceneError` names its field's path and an
//! adjustment, appended as `; adjust: ...` after `found` with the
//! `path: expected X; found Y` prefix byte-identical (the owner's Q8).
//!
//! `format.rs`'s `every_refusal_names_its_field_and_an_adjustment` holds
//! that for each refusal the every-field scene's mutations reach (a bound,
//! a type, a field left out, a field the format does not have).  The audit
//! (rung AK.9's table of every site, in its record, rebuilt from the source) found the
//! rules that neither those mutations nor any file of the scene reader's
//! fuzz corpus reached: a rim's surface, a helix's crest, a runner's guide
//! of the wrong type, a `bears_on` on an end or at a negative node, a cord
//! both slack and pretensioned, a spring's, a coupling's and a force law's
//! own rules, the names that must be unique, the parent chains that must
//! end.  Each is one edit of a committed scene here, refused at its field
//! with its own words and an adjustment, and each is in
//! `fuzz/corpus/scene_json`, so the fuzzer starts from every refusal
//! (`INVOLVE_WRITE_CORPUS=1` writes a missing one).  Since rung AN.6 the
//! committed scenes but `every_field.json` are version 19 (`involve
//! migrate` rewrote them), each case's edits in the new layout; the corpus
//! keeps their 1.27.0 seeds in the old layout, which the fuzz root reads
//! too, matched by the refusal they reach (`in_corpus`).  The two the reader's
//! text cannot reach (a scene file that does not exist, a file that is not
//! UTF-8) are `Scene::load`'s, held here to the same form on files.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

mod common;
use common::{corpus_name, in_corpus, scene_json_corpus};
use std::path::PathBuf;

use involve_scene::Scene;
use involve_scene::json::{self, DumpOptions, Json};

fn root() -> PathBuf {
    involve_testkit::repo_root()
}

/// One refusal: what it is, the committed scene it edits, the edits (a
/// path of keys and indices, `/`-separated, and the JSON put there, or
/// `None` to remove the field), and the start of the words the rule
/// expects, as its site writes them.
struct Case {
    what: &'static str,
    base: &'static str,
    edits: &'static [(&'static str, Option<&'static str>)],
    expected: &'static str,
}

const EVERY: &str = "tests/fixtures/format/every_field.json";
/// A ladder case's scene, `tests/cases/<case>/scene.json`: the one place
/// this file names the cases' folder (AN.1's verifier's minor note 5, fixed
/// at rung AN.2).
macro_rules! case_scene {
    ($case:literal) => {
        concat!("tests/cases/", $case, "/scene.json")
    };
}
const COUPLING: &str = case_scene!("coupling_backdrive");
const SPRING: &str = case_scene!("spring_preload");
const SLEEVE: &str = case_scene!("sleeve_strings");
const RUNNER: &str = case_scene!("sleeve_friction");
const LAW: &str = case_scene!("law_wedge_smooth");
const MAGNET: &str = case_scene!("magnet_latch");
const BUMPER: &str = case_scene!("bumper_settle");
const TORSION: &str = case_scene!("torsion_lid");
const SWING: &str = case_scene!("torsion_swing");

const CASES: &[Case] = &[
    Case {
        what: "a helix's crest inside its tube",
        base: EVERY,
        edits: &[("bodies/0/guides/4/crest", Some("0.001"))],
        expected: "a crest at or above the tube's extent",
    },
    Case {
        what: "a rim's plane along its hole",
        base: EVERY,
        edits: &[("bodies/0/guides/8/surface/normal", Some("[1, 0, 0]"))],
        expected: "a plane the hole crosses",
    },
    Case {
        what: "a rim's surface of no kind",
        base: EVERY,
        edits: &[("bodies/0/guides/8/surface/type", Some("\"cone\""))],
        expected: "plane or cylinder",
    },
    Case {
        what: "a rim of no radius",
        base: EVERY,
        edits: &[("bodies/0/guides/8/radius", Some("0"))],
        expected: "a rim radius > 0",
    },
    Case {
        what: "a runner's guide not a name",
        base: RUNNER,
        edits: &[("cords/0/nodes/1/guide", Some("1"))],
        expected: "the name of a cylinder guide of body Core",
    },
    Case {
        what: "a bears_on at a negative node",
        base: SLEEVE,
        edits: &[("cords/0/nodes/0/twist/bears_on/0/node", Some("-1"))],
        expected: "the node's index in the cord's route, from 0",
    },
    Case {
        what: "a bears_on on another cord's end",
        base: SLEEVE,
        edits: &[
            ("cords/1/nodes/0/body", Some("\"Core\"")),
            ("cords/0/nodes/0/twist/bears_on/0/node", Some("0")),
        ],
        expected: "a via or a wrap",
    },
    Case {
        what: "a cord both pretensioned and slack",
        base: EVERY,
        edits: &[("tendons/cables/0/slack", Some("0.01"))],
        expected: "laid either at a pretension or slack, not both",
    },
    Case {
        what: "a joint spring's negative stiffness",
        base: TORSION,
        edits: &[("springs/0/stiffness", Some("-1"))],
        expected: "a stiffness >= 0",
    },
    Case {
        what: "a spring's negative damping",
        base: SPRING,
        edits: &[("springs/0/damping", Some("-1"))],
        expected: "a damping coefficient >= 0",
    },
    Case {
        what: "two springs of one name",
        base: SPRING,
        edits: &[(
            "springs/1",
            Some(
                r#"{"name": "spring", "body_a": "Weight", "point_a": [0, 0, 0], "point_b": [0, 0, 0], "stiffness": 50}"#,
            ),
        )],
        expected: "a name unique among the springs",
    },
    Case {
        what: "a rack's pitch radius of 0",
        base: COUPLING,
        edits: &[("couplings/0/pitch_radius_a", Some("0"))],
        expected: "a pitch radius > 0 (m), finite",
    },
    Case {
        what: "a rack with no pitch radius",
        base: COUPLING,
        edits: &[("couplings/0/pitch_radius_a", None)],
        expected: "the hinge's pitch radius (m)",
    },
    Case {
        what: "a pitch radius on two slides",
        base: COUPLING,
        edits: &[("bodies/0/kind", Some("\"slide\""))],
        expected: "a pitch radius on a hinge only",
    },
    Case {
        what: "a pitch radius beside a ratio on two slides",
        base: COUPLING,
        edits: &[
            ("bodies/0/kind", Some("\"slide\"")),
            ("couplings/0/ratio", Some("0.5")),
        ],
        expected: "a pitch radius on a hinge only",
    },
    Case {
        what: "two slides with no ratio",
        base: COUPLING,
        edits: &[
            ("bodies/0/kind", Some("\"slide\"")),
            ("couplings/0/pitch_radius_a", None),
        ],
        expected: "a ratio (q_b per q_a) on two slides",
    },
    Case {
        what: "two hinges with neither ratio nor pitch radii",
        base: COUPLING,
        edits: &[
            ("bodies/1/kind", Some("\"hinge\"")),
            (
                "bodies/1/inertia",
                Some("[[1e-5, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]]"),
            ),
            ("couplings/0/pitch_radius_a", None),
        ],
        expected: "a ratio (q_b per q_a), or both pitch radii, on two hinges",
    },
    Case {
        what: "two hinges with one pitch radius",
        base: COUPLING,
        edits: &[
            ("bodies/1/kind", Some("\"hinge\"")),
            (
                "bodies/1/inertia",
                Some("[[1e-5, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]]"),
            ),
        ],
        expected: "both pitch radii on two hinges",
    },
    Case {
        what: "two hinges with body_b's pitch radius alone",
        base: COUPLING,
        edits: &[
            ("bodies/1/kind", Some("\"hinge\"")),
            (
                "bodies/1/inertia",
                Some("[[1e-5, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]]"),
            ),
            ("couplings/0/pitch_radius_a", None),
            ("couplings/0/pitch_radius_b", Some("0.02")),
        ],
        expected: "both pitch radii on two hinges",
    },
    Case {
        what: "two couplings of one name",
        base: COUPLING,
        edits: &[(
            "couplings/1",
            Some(
                r#"{"name": "rack", "body_a": "Pinion", "body_b": "Load", "pitch_radius_a": 0.01}"#,
            ),
        )],
        expected: "a name unique among the couplings",
    },
    Case {
        what: "a law with no profile",
        base: LAW,
        edits: &[("laws/0/profile", None)],
        expected: "the law's table, rows [q_a, f], two or more",
    },
    Case {
        what: "a magnet's gap scale of 0",
        base: MAGNET,
        edits: &[("forces/0/g0", Some("0"))],
        expected: "a gap scale > 0 (m)",
    },
    Case {
        what: "a bumper with no stiffness",
        base: BUMPER,
        edits: &[("forces/0/stiffness", None)],
        expected: "a bumper's stiffness > 0 (N/m)",
    },
    // rung AN.4 (2.0.0's item 3): a scene with no cable reads (`a_cordless_scene_reads_and_is_in_the_
    // corpus`); until then this case, `tendons.cables` emptied on COUPLING, was refused "a tendons
    // section with at least one cable".  What is refused now is bodies alone: the lid's stay and
    // its spring taken off, nothing driving it.  Rung AN.6: `involve migrate` dropped the lid's
    // stay (a cord on the frame and its anchor, both fixed to the world) and the two bodies with
    // it, so the version-19 scene's spring is the one element to take off
    Case {
        what: "a scene of bodies alone, no cord, drive or element",
        base: SWING,
        edits: &[("springs", None)],
        expected: "a cord, a drive or another element",
    },
    Case {
        what: "a body its own parent",
        base: EVERY,
        edits: &[("bodies/3/parent", Some("\"Spool\""))],
        expected: "the name of another body",
    },
    Case {
        what: "two bodies each the other's parent",
        base: EVERY,
        edits: &[
            ("bodies/3/parent", Some("\"Arm\"")),
            ("bodies/2/parent", Some("\"Spool\"")),
        ],
        expected: "a chain of parents that ends at the world",
    },
    Case {
        what: "two joints each the other's parent",
        base: EVERY,
        edits: &[
            ("tendons/joints/0/parent", Some("\"Arm\"")),
            ("tendons/joints/1/parent", Some("\"Slider\"")),
        ],
        expected: "a parent chain that ends",
    },
    Case {
        what: "two particle cables of one name",
        base: EVERY,
        edits: &[(
            "cables/1",
            Some(
                r#"{"name": "line", "points": [[0, 0, 0], [0, 0, -0.1]], "diameter": 0.0005, "EA": 2000, "density": 1100, "material": "cord", "features": [], "pretension": 1, "break_load": 100, "safety_factor": 2, "slack": 0, "particles": false, "drawn": null, "running_tension": 1}"#,
            ),
        )],
        expected: "a name no other cable has",
    },
    Case {
        what: "two joint entries for one body",
        base: EVERY,
        edits: &[("tendons/joints/1/body", Some("\"Slider\""))],
        expected: "one joint entry for each body",
    },
];

/// `doc` with `value` at `path` (a key, an index, or one past an array's
/// end to append), or the field removed when `value` is `None`.
fn edit(doc: &mut Json, path: &str, value: Option<&str>) {
    let (parent, last) = path.rsplit_once('/').unwrap_or(("", path));
    let mut at = doc;
    for k in parent.split('/').filter(|k| !k.is_empty()) {
        at = match at {
            Json::Object(kv) => &mut kv.iter_mut().find(|(n, _)| n == k).unwrap().1,
            Json::Array(a) => &mut a[k.parse::<usize>().unwrap()],
            _ => panic!("{path}: {k} is not in an object or an array"),
        };
    }
    let value = value.map(|v| json::loads(v).unwrap());
    match (at, value) {
        (Json::Object(kv), None) => kv.retain(|(n, _)| n != last),
        (Json::Object(kv), Some(v)) => match kv.iter_mut().find(|(n, _)| n == last) {
            Some(slot) => slot.1 = v,
            None => kv.push((last.to_string(), v)),
        },
        (Json::Array(a), Some(v)) => {
            let i = last.parse::<usize>().unwrap();
            if i == a.len() {
                a.push(v);
            } else {
                a[i] = v;
            }
        }
        _ => panic!("{path}: no such place"),
    }
}

/// A case's scene text: its base with its edits, as Involve writes JSON.
fn text(c: &Case) -> String {
    let base = std::fs::read_to_string(root().join(c.base)).unwrap();
    let mut doc = json::loads(&base).unwrap();
    for (path, value) in c.edits {
        edit(&mut doc, path, *value);
    }
    json::dumps(&doc, &DumpOptions::scene())
}

/// Each case is refused at a field by its rule's own words, with an
/// adjustment appended after the unchanged prefix, and its scene is in the
/// scene reader's fuzz corpus: the case's text itself, or (rung AN.6, a
/// base rewritten as version 19) a seed refused at the same field, named
/// in the new layout, by the same rule ([`in_corpus`]).
#[test]
fn each_rule_no_mutation_reaches_is_refused_with_an_adjustment_and_in_the_corpus() {
    let write = std::env::var_os("INVOLVE_WRITE_CORPUS").is_some();
    let mut wrong = Vec::new();
    let mut by_rule = 0;
    for c in CASES {
        let t = text(c);
        // read as an input command reads it (rung AN.7: bodies alone are read, and `run`, `check`
        // and `pack` refuse them, `Scene::parse_input`); a base of an earlier version as the
        // reader of a run's scene reads it
        let current = json::loads(&t).is_ok_and(|d| involve_scene::migrate::is_current(&d));
        let r = if current {
            Scene::parse_input(&t, None, "s.json")
        } else {
            Scene::parse(&t, None)
        }
        .and_then(|s| s.validate().map(|()| s));
        let Err(e) = r else {
            wrong.push(format!("{}: read", c.what));
            continue;
        };
        let prefix = format!("{}: expected {}; found {}", e.field, e.expected, e.found);
        if !e.expected.starts_with(c.expected) {
            wrong.push(format!("{}: refused by another rule: {e}", c.what));
        } else if e.field.is_empty() || e.adjust.trim().is_empty() {
            wrong.push(format!("{}: no field or no adjustment: {e}", c.what));
        } else if e.to_string() != format!("{prefix}; adjust: {}", e.adjust) {
            wrong.push(format!(
                "{}: not the prefix and its adjustment: {e}",
                c.what
            ));
        } else {
            println!("{}: {e}", c.what);
        }
        let exact = scene_json_corpus().join(corpus_name(&t)).is_file();
        match in_corpus(
            &t,
            write,
            |seed| matches!(seed, Err((field, words)) if *field == e.field && words.starts_with(c.expected)),
        ) {
            Ok(()) => by_rule += usize::from(!exact),
            Err(why) => wrong.push(format!("{}: {why}", c.what)),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    println!(
        "{} rules, each refused with its adjustment and in the corpus ({by_rule} by a seed of \
         its base's old text refused at the same field by the same rule)",
        CASES.len()
    );
}

/// Rung AN.4 (2.0.0's item 3): a scene with no cord reads.  The ladder's
/// two cordless cases (`tests/cases/cordless_*`: an arm on its angle table
/// with `tendons.cables` empty, a spring pendulum with it left out) and the
/// coupling case this file once refused with its cables emptied, as text,
/// each read and valid with no cord, and each a seed of the scene reader's
/// fuzz corpus (`INVOLVE_WRITE_CORPUS=1` writes a missing one), so the
/// fuzzer starts from a cordless scene.  Rung AN.6: the three are version
/// 19 now (`involve migrate` rewrote the cases, and dropped the coupling
/// case's stay, its frame and its anchor, so the case itself has no cord);
/// the corpus's seeds are their 1.27.0 texts, found by what they read as
/// ([`in_corpus`]): a cordless scene the old reader read, valid, whose
/// elements (`tendons`, the step's settings with them), drives and
/// scenario are the case's.
#[test]
fn a_cordless_scene_reads_and_is_in_the_corpus() {
    let write = std::env::var_os("INVOLVE_WRITE_CORPUS").is_some();
    let mut texts: Vec<(String, String)> = [
        case_scene!("cordless_driven_arm"),
        case_scene!("cordless_spring_pendulum"),
    ]
    .iter()
    .map(|f| {
        (
            (*f).to_string(),
            std::fs::read_to_string(root().join(f)).unwrap(),
        )
    })
    .collect();
    texts.push((
        "coupling_backdrive with no cable".into(),
        text(&Case {
            what: "",
            base: COUPLING,
            edits: &[("cords", Some("[]"))],
            expected: "",
        }),
    ));
    for (what, t) in &texts {
        let s = Scene::parse(t, None).unwrap_or_else(|e| panic!("{what}: {e}"));
        s.validate().unwrap_or_else(|e| panic!("{what}: {e}"));
        assert!(
            s.tendons.as_ref().is_some_and(|x| x.cables.is_empty()),
            "{what}: no cord"
        );
        let seeded = |r: &Result<Scene, (String, String)>| {
            matches!(r, Ok(o) if o.read_version != involve_scene::FORMAT_VERSION
                && o.tendons == s.tendons
                && o.drives == s.drives
                && o.scenario == s.scenario)
        };
        if let Err(why) = in_corpus(t, write, seeded) {
            panic!("{what}: {why}");
        }
    }
}

/// The two refusals of a file, not of its text (`Scene::load`): one that
/// does not read and one that is not UTF-8, each said of the document
/// (`the scene`), with the file, and an adjustment.
#[test]
fn a_scene_file_that_does_not_read_is_refused_with_an_adjustment() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ak9-refusals");
    std::fs::create_dir_all(&dir).unwrap();
    let latin = dir.join("latin1.json");
    std::fs::write(&latin, b"{\"bodies\": [{\"name\": \"Gr\xfcn\"}]}").unwrap();
    for (file, expected) in [
        (dir.join("absent.json"), "a scene file"),
        (latin, "a UTF-8 JSON file"),
    ] {
        let e = Scene::load(&file).unwrap_err();
        assert_eq!(e.expected, expected, "{e}");
        assert!(!e.adjust.trim().is_empty(), "{e}");
        let shown = file.display().to_string();
        assert_eq!(
            e.to_string(),
            format!(
                "{shown}: the scene: expected {expected}; found {}; adjust: {}",
                e.found, e.adjust
            )
        );
        println!("{e}");
    }
}

/// Rung AK.10 (AK.9's verifier's notes 5 and 6): three adjustments that,
/// followed, led to another refusal or to nothing.  A cord's `EA` of -5 was
/// told "set `EA` above 0", which the bound then refused at 1e-4: its
/// adjustment is now the bound's two ends, "set `EA` between 1e-3 and 1e9
/// N" (rung AK.13b), the sign flip named.  A node's `body` in
/// a scene with no bodies offered "the scene's bodies: none": it now says
/// to add one first.  A bound whose unit carries a qualifier read "lower it
/// to 1000 m (each component) or less": the qualifier follows the bound's
/// words now.
#[test]
fn an_adjustment_followed_leads_to_a_scene_that_reads() {
    let refusal = |text: &str| {
        let e = Scene::parse(text, None)
            .and_then(|sc| sc.validate().map(|()| sc))
            .err()
            .unwrap_or_else(|| panic!("read: {text}"));
        println!("{e}");
        e
    };
    let cord = |ea: &str, bodies: &str| {
        format!(
            r#"{{"involve_scene": 3, "bodies": [{bodies}], "solver": {{"mode": "tendon"}},
             "tendons": {{"cables": [{{"name": "c", "EA": {ea}, "diameter": 0.001,
               "nodes": [{{"type": "end", "body": "A", "point": [0, 0, 0]}},
                         {{"type": "end", "body": "A", "point": [0, 0, 1]}}]}}]}}}}"#
        )
    };
    let a = r#"{"name": "A", "kind": "fixed"}"#;
    let e = refusal(&cord("-5", a));
    assert_eq!(e.field, "tendons.cables[0](c).EA", "{e}");
    // the bound's two ends (rung AK.13b): "set `EA` between 1e-3 and 1e9 N", derived
    let ea = involve_scene::validate::EA;
    assert!(
        e.adjust
            .starts_with(&format!("set `EA` between {:e} and {:e} N", ea.lo, ea.hi)),
        "{e}"
    );
    assert_eq!(e.adjust, ea.between("EA", Some(-5.0)), "the bound's own");
    assert!(
        e.adjust.contains("with its sign flipped, 5, is inside"),
        "{e}"
    );
    // at 0, no slip lands inside: the bound alone
    let e = refusal(&cord("0", a));
    assert_eq!(
        e.adjust,
        format!("set `EA` between {:e} and {:e} N", ea.lo, ea.hi),
        "{e}"
    );
    // followed, it reads
    let ok = cord("5", a);
    Scene::parse(&ok, None).unwrap().validate().unwrap();
    let e = refusal(&cord("2000", ""));
    assert!(
        e.adjust
            .ends_with("the scene has none: add the body to `bodies` first"),
        "{e}"
    );
    let far = format!(
        r#"{{"involve_scene": 3, "bodies": [{a}, {{"name": "B", "kind": "fixed", "position": [0, 0, 5000]}}],
         "solver": {{"mode": "tendon"}},
         "tendons": {{"cables": [{{"name": "c", "EA": 2000, "diameter": 0.001,
           "nodes": [{{"type": "end", "body": "A", "point": [0, 0, 0]}},
                     {{"type": "end", "body": "B", "point": [0, 0, 0]}}]}}]}}}}"#
    );
    let e = refusal(&far);
    assert_eq!(e.field, "bodies[1](B).position[2]", "{e}");
    assert!(
        e.adjust
            .starts_with("lower it to 1000 m or less (each component)"),
        "{e}"
    );
}
