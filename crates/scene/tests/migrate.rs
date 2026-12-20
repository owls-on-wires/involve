//! Rung AN.5 (2.0.0's item 2): the scene format's version 19 beside the
//! old, and `involve migrate`'s migration.
//!
//! Every scene of the repository that the old reader takes is migrated
//! (`involve_scene::migrate`), the version-19 text read again, and the model
//! held to the old reader's, section by section, field for field, except
//! the fields the migration drops: the particle solver's (the top-level
//! `cables`, a body's `density` ... `wrap`, the old `solver`'s every field
//! and its `mode`), and a stay with the `Anchor` only it named, which the
//! record names.  Migrating twice is migrating once, to the byte.
//!
//! Rung AN.6 rewrote every scene of the repository as version 19 (`involve
//! migrate`, the stays and their bare anchors dropped), and kept a few in
//! the old layout on purpose.  The old corpus these tests migrate is
//! therefore the files still in an old version (`fuzz/corpus/migrate`'s
//! seeds, one a version, `tests/fixtures/format/every_field.json` and this
//! crate's legacy fixtures) and, for each version-19 file, the old written
//! form it means (`Scene::legacy_doc`): what `involve migrate` read of the
//! file at 1.27.0, less the stays it dropped, so every section the
//! repository's scenes hold is still migrated and held to the old reader's
//! model.  The tests that hold a stay are given the stay's old text: the
//! fuzz corpus's seed of `17-latch`, its version-11 file.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test: a failure is the finding"
)]

use std::path::{Path, PathBuf};

use involve_scene::json::{self, Json};
use involve_scene::migrate::{FORMAT_VERSION, Migration, PARTICLE_BODY_FIELDS};
use involve_scene::{Mode, Scene, migrate};

/// The repository's root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The folders whose scenes are migrated (AN.6's list: the docs examples,
/// the cases, the golden, design and fixture scenes, the crates' test
/// scenes, the fuzz scenes and the e2e fixtures).
const FOLDERS: [&str; 6] = [
    "docs/examples",
    "tests",
    "crates",
    "fuzz/scenes",
    "ui/e2e",
    "clients",
];

/// Every `.json` under `dir` (no `node_modules`, no build output).
fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
    entries.sort();
    for p in entries {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if p.is_dir() {
            if !matches!(name, "node_modules" | "target" | "dist" | "corpus") {
                walk(&p, out);
            }
        } else if p.extension().is_some_and(|e| e == "json") {
            out.push(p);
        }
    }
}

/// `fuzz/corpus/migrate`: the `migrate` fuzz target's seeds, a scene of
/// each old version 1 to 18 as 1.27.0's repository held it (rung AN.5),
/// kept in the old layout by rung AN.6.
fn migrate_corpus() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(root().join("fuzz/corpus/migrate"))
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file())
        .collect();
    out.sort();
    out
}

/// Every old-layout scene the tests migrate: (its path from the root, its
/// document, the old reader's scene).  Rung AN.6: a file of an old version
/// the old reader takes (the kept-old files and the fuzz corpus's seeds)
/// as it is, and each version-19 file as the old written form it means
/// (`Scene::legacy_doc`, shown as the file's path with ` (old form)`): the
/// document `involve migrate` read at 1.27.0, the stays it dropped aside.
fn scenes() -> &'static [(String, Json, Scene)] {
    static SCENES: std::sync::OnceLock<Vec<(String, Json, Scene)>> = std::sync::OnceLock::new();
    SCENES.get_or_init(|| {
        let mut files = Vec::new();
        for f in FOLDERS {
            walk(&root().join(f), &mut files);
        }
        files.extend(migrate_corpus());
        let mut out = Vec::new();
        let (mut old, mut current) = (0, 0);
        for f in files {
            let Ok(text) = std::fs::read_to_string(&f) else {
                continue;
            };
            let Ok(d) = json::loads(&text) else { continue };
            if d.get("involve_scene").is_none() {
                continue;
            }
            let shown = f.strip_prefix(root()).unwrap_or(&f).display().to_string();
            if migrate::is_current(&d) {
                let Ok(s) = Scene::from_json(&d, Some(f.clone())) else {
                    continue;
                };
                let n = s.legacy_doc().into_owned();
                let s = involve_scene::legacy::read(&n, Some(f.clone()))
                    .unwrap_or_else(|e| panic!("{shown}: its old form does not read: {e}"));
                out.push((format!("{shown} (old form)"), n, s));
                current += 1;
                continue;
            }
            let Ok(s) = involve_scene::legacy::read(&d, Some(f.clone())) else {
                continue;
            };
            out.push((shown, d, s));
            old += 1;
        }
        println!("{old} files of an old version, {current} version-19 files' old forms");
        // the repository's scenes, one form or the other: 1.27.0's 327 and more (rung AN.6
        // kept the count's bound, every scene being here in one form)
        assert!(out.len() > 300, "{} scenes found", out.len());
        assert!(old > 0 && current > 0, "{old} old, {current} version 19");
        out
    })
}

/// A scene, its migration, and the version-19 text read again.
struct Trip {
    file: String,
    old: Scene,
    m: Migration,
    new: Scene,
}

/// Every scene's round trip, once.  A scene the migration refuses must be
/// one of the particle solver's with nothing the one mode runs (no
/// `tendons` section, and no drive: bodies alone), refused naming why.
fn trips() -> &'static [Trip] {
    static TRIPS: std::sync::OnceLock<Vec<Trip>> = std::sync::OnceLock::new();
    TRIPS.get_or_init(|| {
        let mut out = Vec::new();
        let mut refused = 0;
        for (file, d, old) in scenes() {
            let m = match migrate(d) {
                Ok(m) => m,
                Err(e) => {
                    assert!(
                        old.tendons.is_none()
                            && old.drives.is_empty()
                            && e.expected == involve_scene::NOTHING_TO_RUN,
                        "{file}: refused: {e}"
                    );
                    println!("{file}: refused, as it should be: {e}");
                    refused += 1;
                    continue;
                }
            };
            let new = Scene::parse(&m.text(), old.path.clone())
                .unwrap_or_else(|e| panic!("{file}: the migrated text does not read: {e}"));
            out.push(Trip {
                file: file.clone(),
                old: old.clone(),
                m,
                new,
            });
        }
        println!(
            "{} scenes migrated, {refused} of the particle solver refused (bodies alone)",
            out.len()
        );
        out
    })
}

/// The index of each cord and the name of each body the record says it
/// dropped (`tendons.cables[i](name)`, `bodies[i](name)`).
fn dropped(m: &Migration) -> (Vec<usize>, Vec<String>) {
    let index = |f: &str, pre: &str| -> Option<usize> {
        let rest = f.strip_prefix(pre)?;
        rest[..rest.find(']')?].parse().ok()
    };
    let mut cords = Vec::new();
    let mut bodies = Vec::new();
    for n in &m.dropped {
        if let Some(i) = index(&n.field, "tendons.cables[") {
            cords.push(i);
        } else if n.field.starts_with("bodies[") && n.field.ends_with(')') {
            let open = n.field.find('(').unwrap();
            bodies.push(n.field[open + 1..n.field.len() - 1].to_string());
        }
    }
    (cords, bodies)
}

/// The old reader's scene with what the migration drops taken out: the
/// particle fields at the values a scene without them reads as, the
/// mode the tendon mode, the old `solver`'s step fields unset, and the
/// stays and the bodies the record names removed.
fn without_dropped(t: &Trip) -> Scene {
    let mut s = t.old.clone();
    let (cords, bodies) = dropped(&t.m);
    let plain = Scene::parse(
        r#"{"involve_scene": 19, "bodies": [{"name": "B"}], "drives": [{"body": "B", "type": "velocity", "velocity": 0}]}"#,
        None,
    )
    .unwrap();
    let b0 = &plain.bodies[0];
    for b in &mut s.bodies {
        b.density = b0.density;
        b.samples = b0.samples;
        b.grooves = b0.grooves.clone();
        b.sample_subset = b0.sample_subset.clone();
        b.sample_margin = b0.sample_margin;
        b.play = b0.play;
        b.joint_point = b0.joint_point;
        b.tilt = b0.tilt.clone();
        b.wrap = b0.wrap;
    }
    s.bodies.retain(|b| !bodies.contains(&b.name));
    s.cables.clear();
    s.solver = plain.solver.clone();
    if let Some(t) = &mut s.tendons {
        let mut i = 0;
        t.cables.retain(|_| {
            i += 1;
            !cords.contains(&(i - 1))
        });
    }
    s
}

/// `section` of every scene that has it, held equal across the round trip:
/// the old reader's (less what is dropped) against the version-19
/// reader's.  At least one scene has it.
fn holds<T: PartialEq + std::fmt::Debug>(
    section: &str,
    has: impl Fn(&Scene) -> bool,
    get: impl Fn(&Scene) -> T,
) {
    let mut n = 0;
    for t in trips() {
        let want = without_dropped(t);
        if !has(&want) {
            continue;
        }
        n += 1;
        assert_eq!(
            get(&t.new),
            get(&want),
            "{}: {section} differs after the migration",
            t.file
        );
    }
    assert!(n > 0, "no scene of the repository has {section}");
    println!("{section}: {n} scenes, each the same model after old -> migrate -> new -> read");
}

fn tendons(s: &Scene) -> &involve_scene::tendons::Tendons {
    s.tendons.as_ref().unwrap()
}

fn has_tendons(s: &Scene) -> bool {
    s.tendons.is_some()
}

#[test]
fn the_bodies_section_is_the_same_model() {
    holds("bodies", |s| !s.bodies.is_empty(), |s| s.bodies.clone());
}

#[test]
fn the_drives_section_is_the_same_model() {
    holds("drives", |s| !s.drives.is_empty(), |s| s.drives.clone());
}

#[test]
fn the_cords_section_is_the_same_model() {
    holds(
        "cords (tendons.cables)",
        |s| has_tendons(s) && !tendons(s).cables.is_empty(),
        |s| tendons(s).cables.clone(),
    );
}

#[test]
fn the_joints_section_is_the_same_model() {
    holds(
        "joints",
        |s| has_tendons(s) && !tendons(s).joints.is_empty(),
        |s| tendons(s).joints.clone(),
    );
}

#[test]
fn the_springs_section_is_the_same_model() {
    holds(
        "springs",
        |s| has_tendons(s) && !tendons(s).springs.is_empty(),
        |s| tendons(s).springs.clone(),
    );
    holds(
        "springs on a joint",
        |s| has_tendons(s) && !tendons(s).joint_springs.is_empty(),
        |s| tendons(s).joint_springs.clone(),
    );
}

#[test]
fn the_couplings_section_is_the_same_model() {
    holds(
        "couplings",
        |s| has_tendons(s) && !tendons(s).couplings.is_empty(),
        |s| tendons(s).couplings.clone(),
    );
}

#[test]
fn the_pins_section_is_the_same_model() {
    holds(
        "pins",
        |s| has_tendons(s) && !tendons(s).pins.is_empty(),
        |s| tendons(s).pins.clone(),
    );
}

#[test]
fn the_slots_section_is_the_same_model() {
    holds(
        "slots",
        |s| has_tendons(s) && !tendons(s).slots.is_empty(),
        |s| tendons(s).slots.clone(),
    );
}

#[test]
fn the_laws_section_is_the_same_model() {
    holds(
        "laws",
        |s| has_tendons(s) && !tendons(s).laws.is_empty(),
        |s| tendons(s).laws.clone(),
    );
}

#[test]
fn the_forces_section_is_the_same_model() {
    holds(
        "forces",
        |s| has_tendons(s) && !tendons(s).forces.is_empty(),
        |s| tendons(s).forces.clone(),
    );
}

#[test]
fn the_loads_section_is_the_same_model() {
    holds(
        "loads (scenario.loads)",
        |s| !s.scenario.loads.is_empty(),
        |s| s.scenario.loads.clone(),
    );
}

#[test]
fn the_stops_section_is_the_same_model() {
    holds(
        "stops (scenario.stops)",
        |s| !s.scenario.stops.is_empty(),
        |s| s.scenario.stops.clone(),
    );
}

#[test]
fn the_contacts_section_is_the_same_model() {
    holds(
        "contacts (scenario.contacts)",
        |s| !s.scenario.contacts.is_empty(),
        |s| s.scenario.contacts.clone(),
    );
}

#[test]
fn the_scenario_section_is_the_same_model() {
    holds("scenario", |_| true, |s| s.scenario.clone());
}

#[test]
fn the_solver_section_is_the_same_model() {
    // the step's settings: the old `tendons.settings`, version 19's `solver`
    holds("solver (tendons.settings)", has_tendons, |s| {
        tendons(s).settings.clone()
    });
}

#[test]
fn the_top_level_fields_are_the_same_model() {
    holds(
        "friction, mesh_deflection, min_wall, design_check, acknowledged",
        |_| true,
        |s| {
            (
                s.friction.clone(),
                s.mesh_deflection,
                s.min_wall,
                s.design_check,
                s.acknowledged.clone(),
            )
        },
    );
}

/// The whole model, every field but the document the scene was read from
/// and the version it said: the sections above together, and the dropped
/// fields' values a scene without them reads as.
#[test]
fn every_scene_migrates_to_the_model_its_old_reader_gives() {
    let mut moved = 0;
    let mut with_tendons = 0;
    for t in trips() {
        let mut want = without_dropped(t);
        let mut got = t.new.clone();
        assert_eq!(got.read_version, FORMAT_VERSION, "{}", t.file);
        if want.tendons.is_none() {
            // a scene of the particle solver (no `tendons`, a mode not the tendon mode):
            // version 19 has one mode, so it reads with an empty element list
            assert_eq!(
                got.tendons.as_ref().map(|x| x.cables.len()),
                Some(0),
                "{}",
                t.file
            );
            got.tendons = None;
        } else {
            with_tendons += 1;
        }
        assert_eq!(got.solver.mode, Mode::Tendon, "{}", t.file);
        want.solver.mode = Mode::Tendon;
        want.read_version = got.read_version;
        // the documents differ by design: the old written form against version 19's
        let doc = Scene::parse(&t.m.text(), None).unwrap();
        assert_eq!(got.doc(), doc.doc(), "{}", t.file);
        assert_eq!(
            format!("{got:?}").replace(&format!("{:?}", got.doc()), ""),
            format!("{want:?}").replace(&format!("{:?}", want.doc()), ""),
            "{}: the model differs after the migration",
            t.file
        );
        moved += 1;
    }
    println!(
        "{moved} scenes of the repository (with tendons: {with_tendons}): the same model after \
         old -> migrate -> new -> read, the dropped fields aside"
    );
}

#[test]
fn migrating_twice_is_migrating_once_to_the_byte() {
    let (mut from_files, mut kept_stay) = (0, 0);
    for t in trips() {
        let once = t.m.text();
        let again = migrate(&json::loads(&once).unwrap()).unwrap();
        assert_eq!(
            again.text(),
            once,
            "{}: a second migration moved a byte",
            t.file
        );
        assert!(
            again.dropped.is_empty() && again.moved.is_empty() && again.differed.is_empty(),
            "{}: a second migration recorded a change: {}",
            t.file,
            again.report()
        );
        // the writer writes the migration's form
        assert_eq!(
            t.new.to_json(),
            once,
            "{}: to_json is not the migration",
            t.file
        );
        assert_eq!(t.new.version(), FORMAT_VERSION);
        assert!(once.starts_with(&format!("{{\n \"involve_scene\": {FORMAT_VERSION},")));
        // rung AN.6: a version-19 file's old form migrates back to the file, to the byte (the
        // file is what `involve migrate` wrote of its old text, and the old form is that text's
        // written form less the stays it dropped); a file written with a stay kept (the fuzz
        // root's display scene, which `Scene::to_json` wrote with every element kept, and the
        // e2e fixtures that keep theirs) loses it here, and is named
        if let Some(file) = t.file.strip_suffix(" (old form)") {
            let text = std::fs::read_to_string(root().join(file)).unwrap();
            if dropped(&t.m).0.is_empty() {
                assert_eq!(once, text, "{file}: its old form migrates back to it");
                from_files += 1;
            } else {
                println!("{file}: keeps a stay the migration of its old form drops");
                kept_stay += 1;
            }
        }
    }
    assert!(from_files > 0);
    println!(
        "{from_files} of them the old forms of version-19 files, migrated back to the file \
         ({kept_stay} more keep a stay)"
    );
    println!(
        "{} scenes: migrating twice is migrating once",
        trips().len()
    );
}

/// `tests/fixtures/format/every_field.json`, a scene holding every field
/// of the old format: each particle field it gives is named among the
/// dropped, `solver.mode` with them, each list of `tendons` and of the
/// scenario's moved, and the old `solver`'s `newton_tol` (1e-09 against
/// `tendons.settings`' 1e-08) and `newton_max` (50 against 30) named as
/// differing, its `step` (equal) as dropped.
#[test]
fn every_field_migrates_naming_each_particle_field_and_the_differing_step_setting() {
    let f = root().join("tests/fixtures/format/every_field.json");
    let d = json::loads(&std::fs::read_to_string(&f).unwrap()).unwrap();
    let m = migrate(&d).unwrap();
    print!("{}", m.report());
    let named = |field: &str| m.dropped.iter().any(|n| n.field == field);
    let mut want: Vec<String> = vec!["cables[0](line)".into()];
    for b in ["bodies[0](Frame)"] {
        for k in PARTICLE_BODY_FIELDS {
            want.push(format!("{b}.{k}"));
        }
    }
    for k in [
        "spacing",
        "substep",
        "iterations",
        "contact_margin",
        "penetration_target",
        "slack_tension",
        "damping",
        "damping_until",
        "theta",
        "beta_damping",
        "release_margin",
        "friction_iterations",
        "lay_forces",
        "crease",
        "wrap",
        "lay_settle",
        "adaptive",
        "mode",
        "step",
    ] {
        want.push(format!("solver.{k}"));
    }
    for w in &want {
        assert!(
            named(w),
            "{w} is not named among the dropped:\n{}",
            m.report()
        );
    }
    // the old solver's table, whole: each of its fields named (dropped or differed)
    let solver = d.get("solver").unwrap();
    let Json::Object(kv) = solver else { panic!() };
    for (k, _) in kv {
        let f = format!("solver.{k}");
        assert!(
            named(&f) || m.differed.iter().any(|n| n.field == f),
            "{f} not named"
        );
    }
    let differed: Vec<&str> = m.differed.iter().map(|n| n.field.as_str()).collect();
    assert_eq!(differed, ["solver.newton_tol", "solver.newton_max"]);
    assert!(m.differed[0].what.contains("1e-09") && m.differed[0].what.contains("1e-08"));
    assert!(m.differed[1].what.contains("50") && m.differed[1].what.contains("30"));
    for f in [
        "tendons.cables",
        "tendons.joints",
        "tendons.settings",
        "scenario.loads",
        "scenario.stops",
    ] {
        assert!(m.moved.iter().any(|n| n.field == f), "{f} not moved");
    }
    // the run's values are kept: `tendons.settings`' tolerance, not the old solver's
    let s = Scene::parse(&m.text(), None).unwrap();
    let st = &s.tendons.as_ref().unwrap().settings;
    assert_eq!((st.newton_tol, st.newton_max), (Some(1e-8), Some(30)));
    let doc = s.doc();
    for k in ["cables", "tendons"] {
        assert!(doc.get(k).is_none(), "{k} written");
    }
    assert!(m.text().contains("\"cords\""));
    assert!(!m.text().contains("density") && !m.text().contains("\"mode\""));
}

/// `docs/examples/17-latch` as 1.27.0 held it, version 11 (rung AN.6:
/// the file is version 19 now, its stay and `Anchor` dropped): the
/// `migrate` fuzz corpus's seed of it, found as the one seed whose
/// migration is the file's version-19 text to the byte, so the seed is
/// the example's old text and `involve migrate` wrote the file from it.
fn latch_old_text() -> String {
    let now = std::fs::read_to_string(root().join("docs/examples/17-latch/scene.json")).unwrap();
    let found: Vec<String> = migrate_corpus()
        .iter()
        .map(|p| std::fs::read_to_string(p).unwrap())
        .filter(|t| {
            json::loads(t)
                .ok()
                .and_then(|d| migrate(&d).ok())
                .is_some_and(|m| m.text() == now)
        })
        .collect();
    assert_eq!(
        found.len(),
        1,
        "one seed of fuzz/corpus/migrate migrates to docs/examples/17-latch"
    );
    found.into_iter().next().unwrap()
}

/// `docs/examples/17-latch` (its old text, [`latch_old_text`]): its one
/// cord is a stay between the frame and a fixed `Anchor` with no mesh that
/// nothing else names, the cord a scene needed before 2.0.0.  The migration
/// drops both and names both; the scene still reads (its springs and
/// hinges are elements enough).
#[test]
fn a_stay_only_scene_loses_its_stay_and_its_anchor_and_names_both() {
    let f = root().join("docs/examples/17-latch/scene.json");
    let d = json::loads(&latch_old_text()).unwrap();
    assert_eq!(
        d.get("involve_scene"),
        Some(&Json::Int(11)),
        "1.27.0's file"
    );
    let m = migrate(&d).unwrap();
    print!("{}", m.report());
    let fields: Vec<&str> = m.dropped.iter().map(|n| n.field.as_str()).collect();
    assert!(fields.contains(&"tendons.cables[0](stay)"), "{fields:?}");
    assert!(fields.contains(&"bodies[3](Anchor)"), "{fields:?}");
    let s = Scene::parse(&m.text(), Some(f)).unwrap();
    assert!(s.tendons.as_ref().unwrap().cables.is_empty());
    assert!(s.body("Anchor").is_none() && s.body("Frame").is_some());
    s.validate().unwrap();
    // a stay whose removal leaves nothing to run is kept, and the record says so
    let lone = json::loads(
        r#"{"involve_scene": 3, "bodies": [{"name": "Frame", "mesh": "f.stl"}, {"name": "Anchor"}],
            "solver": {"mode": "tendon"},
            "tendons": {"cables": [{"name": "stay", "EA": 2000, "diameter": 0.001, "slack": 0.05,
              "nodes": [{"type": "end", "body": "Frame", "point": [0, 0, 0]},
                        {"type": "end", "body": "Anchor", "point": [0, 0, -0.1]}]}]}}"#,
    )
    .unwrap();
    let m = migrate(&lone).unwrap();
    assert!(m.dropped.is_empty() || !m.dropped.iter().any(|n| n.field.contains("stay")));
    assert_eq!(m.kept.len(), 1, "{}", m.report());
    Scene::parse(&m.text(), None).unwrap();
}

/// A stay that another element names (a `bears_on`), or a cord with a node
/// on a moving body, stays; an anchor with a mesh stays.
#[test]
fn only_a_stay_on_fixed_bodies_and_its_bare_anchor_are_dropped() {
    let text = |anchor: &str| {
        format!(
            r#"{{"involve_scene": 3,
            "bodies": [{{"name": "Frame"}}, {anchor},
                       {{"name": "Arm", "kind": "hinge", "axis": [0, 1, 0], "mass": 0.1,
                         "inertia": [[1e-4, 0, 0], [0, 1e-4, 0], [0, 0, 1e-4]]}}],
            "drives": [{{"body": "Arm", "type": "velocity", "velocity": 1}}],
            "solver": {{"mode": "tendon"}},
            "tendons": {{"cables": [
              {{"name": "stay", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0]}},
                          {{"type": "end", "body": "Anchor", "point": [0, 0, -0.1]}}]}},
              {{"name": "line", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0]}},
                          {{"type": "end", "body": "Arm", "point": [0.1, 0, 0]}}]}}]}}}}"#
        )
    };
    let bare = migrate(&json::loads(&text(r#"{"name": "Anchor"}"#)).unwrap()).unwrap();
    let fields: Vec<&str> = bare
        .dropped
        .iter()
        .map(|n| n.field.as_str())
        .filter(|f| !f.starts_with("solver."))
        .collect();
    assert_eq!(fields, ["tendons.cables[0](stay)", "bodies[1](Anchor)"]);
    let meshed =
        migrate(&json::loads(&text(r#"{"name": "Anchor", "mesh": "a.stl"}"#)).unwrap()).unwrap();
    let fields: Vec<&str> = meshed
        .dropped
        .iter()
        .map(|n| n.field.as_str())
        .filter(|f| !f.starts_with("solver."))
        .collect();
    assert_eq!(fields, ["tendons.cables[0](stay)"]);
    let s = Scene::parse(&meshed.text(), None).unwrap();
    let cords: Vec<&str> = s
        .tendons
        .as_ref()
        .unwrap()
        .cables
        .iter()
        .map(|c| c.name.as_str())
        .collect();
    assert_eq!(cords, ["line"]);
}

/// The value of an object's key, for editing (the key there).
fn field_mut<'a>(d: &'a mut Json, key: &str) -> &'a mut Json {
    match d {
        Json::Object(kv) => &mut kv.iter_mut().find(|(k, _)| k == key).unwrap().1,
        _ => panic!("no {key}"),
    }
}

/// A fixed body a moving parent carries moves with it (rung AN.5, attempt
/// 2, its verifier's defect 1): `docs/examples/19-arm`'s `Load` rides on
/// the forearm, so a cord from the frame to it pulls the arm and is no
/// stay, and the load (with its mass) stays.  A fixed body on a fixed
/// parent on the world is on the world: a cord to it is a stay.  A bare
/// fixed body with a mass is no `Anchor`: only the stay goes.
#[test]
fn a_cord_to_a_body_a_moving_parent_carries_is_no_stay() {
    let f = root().join("docs/examples/19-arm/scene.json");
    // rung AN.6: the file is version 19, its stay (frame to post) and the two bare fixed bodies
    // only the stay named dropped by `involve migrate`; the scene as 1.27.0 held it is the old
    // form of the file (`legacy_doc`) with `Frame` and `Post` back at the head of `bodies` and
    // the stay back in `tendons.cables`, each as 1.27.0's file gave it, and the cord this test
    // adds (`pull`) before the stay, as it was added before
    let s19 = Scene::load(&f).unwrap();
    assert!(s19.body("Frame").is_none() && s19.body("Post").is_none());
    let mut d = s19.legacy_doc().into_owned();
    let Json::Array(bodies) = field_mut(&mut d, "bodies") else {
        panic!("bodies")
    };
    for (at, body) in [
        r#"{"name": "Frame", "kind": "fixed"}"#,
        r#"{"name": "Post", "kind": "fixed", "position": [0, 0.1, 0]}"#,
    ]
    .into_iter()
    .enumerate()
    {
        bodies.insert(at, json::loads(body).unwrap());
    }
    let Json::Object(tendons) = field_mut(&mut d, "tendons") else {
        panic!("the old form's tendons")
    };
    assert!(
        !tendons.iter().any(|(k, _)| k == "cables"),
        "the file has no cord"
    );
    tendons.push((
        "cables".into(),
        json::loads(
            r#"[{"name": "pull", "EA": 2000, "diameter": 0.001, "slack": 0,
        "nodes": [{"type": "end", "body": "Frame", "point": [0.3, 0, -0.4]},
                  {"type": "end", "body": "Load", "point": [0, 0, 0]}]},
            {"name": "stay", "EA": 2000, "diameter": 0.001, "slack": 0.05,
        "nodes": [{"type": "end", "body": "Frame", "point": [0, 0, 0.1]},
                  {"type": "end", "body": "Post", "point": [0, 0, 0.1]}]}]"#,
        )
        .unwrap(),
    ));
    let m = migrate(&d).unwrap();
    print!("{}", m.report());
    // the cords and bodies dropped whole (rung AN.6: the old form is the written form, which
    // gives every body's particle fields, so the record names `Load`'s among the dropped
    // fields; a body or cord dropped is named alone, `tendons.cables[i](name)`, `bodies[i](name)`)
    let fields: Vec<&str> = m
        .dropped
        .iter()
        .map(|n| n.field.as_str())
        .filter(|f| f.ends_with(')'))
        .collect();
    assert!(
        !fields
            .iter()
            .any(|f| f.contains("pull") || f.contains("Load")),
        "{fields:?}"
    );
    // the example's own stay (frame to post, both on the world) still goes
    assert!(fields.contains(&"tendons.cables[1](stay)"), "{fields:?}");
    let s = Scene::parse(&m.text(), Some(f)).unwrap();
    let cords: Vec<&str> = s
        .tendons
        .as_ref()
        .unwrap()
        .cables
        .iter()
        .map(|c| c.name.as_str())
        .collect();
    assert_eq!(cords, ["pull"]);
    let load = s.body("Load").unwrap();
    assert_eq!(
        (load.parent.as_deref(), load.mass),
        (Some("Fore"), Some(0.2))
    );
    // a chain of fixed bodies on the world is on the world; a mass keeps a bare body
    let chain = |anchor: &str| {
        format!(
            r#"{{"involve_scene": 13,
            "bodies": [{{"name": "Frame", "kind": "fixed"}},
                       {{"name": "Bracket", "kind": "fixed", "parent": "Frame", "mesh": "b.stl"}},
                       {anchor},
                       {{"name": "Arm", "kind": "hinge", "axis": [0, 1, 0], "mass": 0.1,
                         "inertia": [[1e-4, 0, 0], [0, 1e-4, 0], [0, 0, 1e-4]]}}],
            "drives": [{{"body": "Arm", "type": "velocity", "velocity": 1}}],
            "solver": {{"mode": "tendon"}},
            "tendons": {{"cables": [
              {{"name": "stay", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                "nodes": [{{"type": "end", "body": "Bracket", "point": [0, 0, 0]}},
                          {{"type": "end", "body": "Anchor", "point": [0, 0, -0.1]}}]}}]}}}}"#
        )
    };
    let dropped = |anchor: &str| -> Vec<String> {
        let m = migrate(&json::loads(&chain(anchor)).unwrap()).unwrap();
        m.dropped
            .iter()
            .map(|n| n.field.clone())
            .filter(|f| !f.starts_with("solver."))
            .collect()
    };
    assert_eq!(
        dropped(r#"{"name": "Anchor", "kind": "fixed", "parent": "Bracket"}"#),
        ["tendons.cables[0](stay)", "bodies[2](Anchor)"]
    );
    assert_eq!(
        dropped(r#"{"name": "Anchor", "kind": "fixed", "mass": 0.5}"#),
        ["tendons.cables[0](stay)"]
    );
    // on a fixed body the arm carries, the cord pulls the arm: kept, and its body
    assert!(dropped(r#"{"name": "Anchor", "kind": "fixed", "parent": "Arm"}"#).is_empty());
}

/// A `density` beside a mesh with no mass (rung AN.5, attempt 2, its
/// verifier's question 2): on a body not fixed to the world the run
/// refused the scene ("give the body its mass"), so the migration refuses
/// it with the same field rather than write a scene that runs the part
/// weighing nothing; on a body fixed to the world the run read it as
/// nothing, and the record says so.
#[test]
fn a_density_the_run_refused_is_refused_and_one_it_ignored_is_named() {
    // rung AN.6: the example's old text (its file is version 19, which refuses a density by name
    // before any migration), so the old run's rule is what is held
    let t = latch_old_text();
    assert_eq!(t.matches(r#""bodies": ["#).count(), 1);
    let with = |body: &str| {
        json::loads(&t.replacen(r#""bodies": ["#, &format!(r#""bodies": [{body},"#), 1)).unwrap()
    };
    for (body, why) in [
        (
            r#"{"name": "Weight", "kind": "fixed", "parent": "Hook", "mesh": "hook.stl", "density": 1000}"#,
            "its parent carries its weight",
        ),
        (
            r#"{"name": "Weight", "kind": "hinge", "axis": [0, 1, 0], "mesh": "hook.stl", "density": 1000}"#,
            "a moving body",
        ),
    ] {
        let e = migrate(&with(body)).unwrap_err();
        println!("{e}");
        assert_eq!(e.field, "bodies[0](Weight).mass");
        assert!(
            e.found.contains("density 1000") && e.adjust.contains(why),
            "{e}"
        );
    }
    let m = migrate(&with(
        r#"{"name": "Weight", "kind": "fixed", "mesh": "hook.stl", "density": 1000}"#,
    ))
    .unwrap();
    let note = m
        .dropped
        .iter()
        .find(|n| n.field == "bodies[0](Weight).density")
        .unwrap();
    assert!(
        note.what
            .contains("read it as nothing on a body fixed to the world"),
        "{note:?}"
    );
}

/// An old `solver.step` where `tendons.settings` gave none: the run read
/// the step's default, which the scene crate does not compute, so the
/// record names the value under "differed" without saying it differed
/// (AN.5 attempt 1's verifier's note 6).
#[test]
fn a_step_setting_tendons_settings_left_out_is_named_without_a_comparison() {
    let d = json::loads(
        r#"{"involve_scene": 13,
        "bodies": [{"name": "Frame", "kind": "fixed"},
                   {"name": "Arm", "kind": "hinge", "axis": [0, 1, 0], "mass": 0.1,
                    "inertia": [[1e-4, 0, 0], [0, 1e-4, 0], [0, 0, 1e-4]]}],
        "drives": [{"body": "Arm", "type": "velocity", "velocity": 1}],
        "solver": {"mode": "tendon", "step": 0.001}, "tendons": {"cables": []}}"#,
    )
    .unwrap();
    let m = migrate(&d).unwrap();
    assert_eq!(m.differed.len(), 1, "{}", m.report());
    let n = &m.differed[0];
    assert_eq!(n.field, "solver.step");
    assert!(
        n.what.contains("was not given") && !n.what.contains("differed"),
        "{n:?}"
    );
    let s = Scene::parse(&m.text(), None).unwrap();
    assert_eq!(s.tendons.as_ref().unwrap().settings.step, None);
}

/// Version 19 is read by its own layout: the old layout's sections and the
/// particle fields are refused by name with the move or removal (and
/// `involve migrate`), and a refusal of an element names its version-19
/// path.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one refusal a field of the old layout, each a few lines"
)]
fn version_19_refuses_the_old_layout_by_name_and_names_its_own_paths() {
    let base = r#"{"involve_scene": 19,
        "bodies": [{"name": "Frame"}, {"name": "Arm", "kind": "hinge", "axis": [0, 1, 0], "mass": 0.1,
                    "inertia": [[1e-4, 0, 0], [0, 1e-4, 0], [0, 0, 1e-4]]}],
        "cords": [{"name": "rope", "EA": 2000, "diameter": 0.001,
                   "nodes": [{"type": "end", "body": "Frame", "point": [0, 0, 0]},
                             {"type": "end", "body": "Arm", "point": [0.1, 0, 0]}]}],
        "solver": {"step": 0.001}}"#;
    let s = Scene::parse(base, None).unwrap();
    s.validate().unwrap();
    assert_eq!(s.tendons.as_ref().unwrap().settings.step, Some(0.001));
    let refused = |edit: &dyn Fn(&mut Json), field: &str, words: &str| {
        let mut d = json::loads(base).unwrap();
        edit(&mut d);
        let text = json::dumps(&d, &json::DumpOptions::scene());
        let e = Scene::parse(&text, None)
            .and_then(|s| s.validate().map(|()| s))
            .expect_err(field);
        println!("{e}");
        assert_eq!(e.field, field, "{e}");
        assert!(e.to_string().contains(words), "{e}");
    };
    let set = |d: &mut Json, path: &[&str], v: Json| {
        let mut at = d;
        for k in &path[..path.len() - 1] {
            at = match at {
                Json::Object(kv) => &mut kv.iter_mut().find(|(x, _)| x == k).unwrap().1,
                Json::Array(a) => &mut a[k.parse::<usize>().unwrap()],
                _ => panic!(),
            };
        }
        let last = path[path.len() - 1];
        match at {
            Json::Object(kv) => match kv.iter_mut().find(|(x, _)| x == last) {
                Some((_, x)) => *x = v,
                None => kv.push((last.to_string(), v)),
            },
            Json::Array(a) => a[last.parse::<usize>().unwrap()] = v,
            _ => panic!(),
        }
    };
    refused(
        &|d| set(d, &["tendons"], Json::Object(Vec::new())),
        "tendons",
        "involve migrate",
    );
    refused(
        &|d| set(d, &["cables"], Json::Array(Vec::new())),
        "cables",
        "involve migrate",
    );
    refused(
        &|d| set(d, &["bodies", "0", "density"], Json::Float(1000.0)),
        "bodies[0](Frame).density",
        "particle solver",
    );
    refused(
        &|d| set(d, &["solver", "mode"], Json::Str("tendon".into())),
        "solver.mode",
        "remove `mode`",
    );
    refused(
        &|d| set(d, &["solver", "spacing"], Json::Float(3e-4)),
        "solver.spacing",
        "particle solver",
    );
    refused(
        &|d| set(d, &["solver", "stpe"], Json::Float(3e-4)),
        "solver.stpe",
        "rename `stpe` to `step`",
    );
    refused(
        &|d| set(d, &["scenario"], json::loads(r#"{"loads": []}"#).unwrap()),
        "scenario.loads",
        "to the top level",
    );
    refused(
        &|d| set(d, &["cords", "0", "EA"], Json::Float(-1.0)),
        "cords[0](rope).EA",
        "",
    );
    refused(
        &|d| set(d, &["solver", "step"], Json::Float(-1.0)),
        "solver.step",
        "",
    );
    refused(
        &|d| {
            set(
                d,
                &["cords", "0", "nodes", "1", "body"],
                Json::Str("Nope".into()),
            );
        },
        "cords[0](rope).nodes[1](Nope).body",
        "",
    );
    refused(
        &|d| set(d, &["involve_scene"], Json::Int(20)),
        "involve_scene",
        "19",
    );
    // a version 1 to 18 scene still reads in this rung (AN.6 refuses it at the input commands)
    let old = Scene::parse(
        r#"{"involve_scene": 18, "bodies": [{"name": "B"}], "drives": [{"body": "B", "type": "velocity", "velocity": 0}], "solver": {"mode": "tendon"}, "tendons": {}}"#,
        None,
    )
    .unwrap();
    assert_eq!(old.read_version, 18);
    assert!(old.to_json().contains("\"involve_scene\": 19"));
    assert_eq!(involve_scene::legacy::version(&old), Some(3));
}

/// A corpus file's name for `text`: its SHA-256's first 40 hex digits, as
/// the scene reader's corpus names its seeds (`refusals.rs`).
fn corpus_name(text: &str) -> String {
    let mut h = involve_testkit::Sha256::default();
    h.update(text.as_bytes());
    h.hex()[..40].to_string()
}

/// The `migrate` fuzz target's seeds (rung AN.5): a scene of each old
/// version, 1 to 18, each one the old reader reads.  At rung AN.5 a version
/// some scene of the repository stated was seeded with the first such
/// scene (by path), a version none stated (18, the strict setting's, given
/// only in memory by `strict.rs`) with `every_field.json`, every field of
/// the old format, stating it; beside them `every_field.json` itself (every
/// particle field and the differing step settings) and `17-latch` (a stay
/// and its `Anchor`, the first scene stating 11, so one seed for both).
///
/// Rung AN.6 rewrote the repository's scenes as version 19, so the seeds
/// can no longer be made from them: the corpus is kept as AN.5 wrote it,
/// in the old layout, and this holds what it is.  Each seed is named for
/// its text (`corpus_name`) and read by the old reader; besides
/// `every_field.json`'s own text, each old version is stated by exactly one
/// seed; and `17-latch`'s seed is the one whose migration is the example's
/// version-19 file ([`latch_old_text`]), stating 11.  So the fuzzer still
/// starts from every version the migration reads.
#[test]
fn the_migrate_fuzz_corpus_holds_a_scene_of_each_old_version() {
    let every_field =
        std::fs::read_to_string(root().join("tests/fixtures/format/every_field.json")).unwrap();
    let mut by_version: std::collections::BTreeMap<i64, Vec<String>> =
        std::collections::BTreeMap::new();
    let mut every_field_seeded = false;
    let seeds = migrate_corpus();
    for p in &seeds {
        let t = std::fs::read_to_string(p).unwrap();
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        assert_eq!(name, corpus_name(&t), "{}: named for its text", p.display());
        let d = json::loads(&t).unwrap();
        let s = involve_scene::legacy::read(&d, None)
            .unwrap_or_else(|e| panic!("{}: the old reader refuses it: {e}", p.display()));
        if t == every_field {
            every_field_seeded = true;
            println!("every_field.json: {}", p.display());
            continue;
        }
        println!("version {}: {}", s.read_version, p.display());
        by_version.entry(s.read_version).or_default().push(name);
    }
    assert!(every_field_seeded, "every_field.json is not a seed");
    for v in involve_scene::READ_VERSIONS {
        let n = by_version.get(&v).map_or(0, Vec::len);
        assert_eq!(n, 1, "version {v}: {n} seeds");
    }
    assert_eq!(by_version.len(), involve_scene::READ_VERSIONS.len());
    let latch = latch_old_text();
    assert_eq!(
        by_version[&11],
        [corpus_name(&latch)],
        "17-latch's seed is version 11's"
    );
    // one seed a version and every_field.json's (17-latch's is version 11's)
    assert_eq!(seeds.len(), involve_scene::READ_VERSIONS.len() + 1);
}
