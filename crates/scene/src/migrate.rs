//! The scene format's version 19 (rung AN.5, 2.0.0's item 2) and the
//! migration of every earlier version to it.
//!
//! Version 19 is one format with no modes and no history: no `solver.mode`
//! and none of the particle solver's fields (the top-level `cables`, a
//! body's [`PARTICLE_BODY_FIELDS`], every field of the old `solver` but the
//! step's own); the elements the `tendons` section held stand at the top
//! level, named for what they are ([`ELEMENTS`]: `cords`, `joints`, ...);
//! the scenario's `loads`, `stops` and `contacts` stand beside them
//! ([`RISEN`], decision 12); `scenario` keeps the run's world
//! ([`SCENARIO_FIELDS`]); and `solver` holds what `tendons.settings` held.
//! [`TOP`] is the top level in the order written.
//!
//! The model is the one the old reader fills ([`Scene`]): a version-19
//! document is checked against this layout by name, turned into the old
//! written form in memory and read by [`crate::legacy`], each refusal's path
//! renamed into the new layout.  So a scene migrated and read again is the
//! model its old reader gave, the dropped fields aside, by construction, and
//! the tests hold it so over every scene of the repository.
//!
//! The written form ([`Scene::to_json`]) is `written` of the old written
//! form: a dataclass section's field (a body's, a drive's, the scenario's)
//! is written when it is not null and not an empty list, in the old table's
//! order, so a body keeps its `kind`, `material`, `position` and
//! `quaternion` as the old writer wrote them; every element of the old
//! `tendons` section and of `loads`, `stops` and `contacts` is written as it
//! was read (the old writer kept them so too); a section with no element,
//! a `false` `design_check` and an empty `acknowledged` are left out.  One
//! version is written, [`FORMAT_VERSION`], whatever the scene holds.

use std::path::PathBuf;

use crate::error::{Path, SceneError};
use crate::format::{FIELDS, name_of, section_of};
use crate::json::{DumpOptions, Json, dumps};
use crate::legacy::normalize::{BODY, DRIVE, Field, SCENARIO, SOLVER};
use crate::legacy::{READ_VERSIONS, STRICT_SCENE_VERSION};
use crate::model::{Kind, Scene};
use crate::read::unlisted;

/// The version this release writes, the next integer after the last of
/// [`READ_VERSIONS`] (decision 10: the pages call the format 2.0, its field
/// says 19).
pub const FORMAT_VERSION: i64 = STRICT_SCENE_VERSION + 1;

/// Every version read: [`READ_VERSIONS`] by the old reader, then
/// [`FORMAT_VERSION`] by this module's (`involve limits`' `scene_read`).
pub const VERSIONS: [i64; READ_VERSIONS.len() + 1] = {
    let mut v = [FORMAT_VERSION; READ_VERSIONS.len() + 1];
    let mut i = 0;
    while i < READ_VERSIONS.len() {
        v[i] = READ_VERSIONS[i];
        i += 1;
    }
    v
};

/// The element lists of the old `tendons` section, as (the name at version
/// 19's top level, the old name in `tendons`): a cord is what the old
/// format called a tendon cable.
pub const ELEMENTS: [(&str, &str); 8] = [
    ("cords", "cables"),
    ("joints", "joints"),
    ("springs", "springs"),
    ("couplings", "couplings"),
    ("pins", "pins"),
    ("slots", "slots"),
    ("laws", "laws"),
    ("forces", "forces"),
];

/// The scenario's lists that stand at version 19's top level (decision 12),
/// each under its own name.
pub const RISEN: [&str; 3] = ["loads", "stops", "contacts"];

/// The scenario's fields at version 19: the run's world (decision 12).
pub const SCENARIO_FIELDS: [&str; 5] = ["gravity", "duration", "output_rate", "expect", "taut"];

/// A body's fields that only the particle solver read, dropped by the
/// migration and refused by name at version 19.
pub const PARTICLE_BODY_FIELDS: [&str; 9] = [
    "density",
    "samples",
    "grooves",
    "sample_subset",
    "sample_margin",
    "play",
    "joint_point",
    "tilt",
    "wrap",
];

/// The old `solver`'s fields the step read through `tendons.settings`, which
/// the old `solver` also had (unread): a value given in both that differs is
/// named by the migration ([`Migration::differed`]).
pub const STEP_FIELDS: [&str; 3] = ["step", "newton_tol", "newton_max"];

/// Version 19's top level, in the order the writer ([`Scene::to_json`]) writes it.
pub const TOP: [&str; 21] = [
    "involve_scene",
    "friction",
    "bodies",
    "drives",
    "cords",
    "joints",
    "springs",
    "couplings",
    "pins",
    "slots",
    "laws",
    "forces",
    "loads",
    "stops",
    "contacts",
    "scenario",
    "solver",
    "mesh_deflection",
    "min_wall",
    "design_check",
    "acknowledged",
];

/// The top-level keys a reader of versions 1 to 18 read; any other was
/// dropped as it read (Python's `d.get`).
const OLD_TOP: [&str; 12] = [
    "involve_scene",
    "friction",
    "bodies",
    "cables",
    "drives",
    "scenario",
    "solver",
    "mesh_deflection",
    "min_wall",
    "design_check",
    "acknowledged",
    "tendons",
];

/// Version 19's `solver` fields: the old `tendons.settings`', from the
/// format's table (the one place they are listed).
#[must_use]
pub fn solver_fields() -> Vec<&'static str> {
    FIELDS
        .iter()
        .filter(|f| section_of(f.path) == "solver")
        .map(|f| name_of(f.path))
        .collect()
}

/// Whether `d` says it is version 19 (an integer, or a float with no
/// fraction, as the old reader takes a version).
#[must_use]
#[expect(
    clippy::float_cmp,
    reason = "a version written as a float is the integer exactly or not one"
)]
#[expect(
    clippy::cast_precision_loss,
    reason = "the version is a small integer: exact as f64"
)]
pub fn is_current(d: &Json) -> bool {
    match d.get("involve_scene") {
        Some(Json::Int(v)) => *v == FORMAT_VERSION,
        Some(Json::Float(x)) => *x == FORMAT_VERSION as f64,
        _ => false,
    }
}

/// The versions read, in words: "1, 2, ..., 18 or 19".
#[must_use]
pub fn versions_words() -> String {
    let old: Vec<String> = READ_VERSIONS.iter().map(ToString::to_string).collect();
    format!("{} or {FORMAT_VERSION}", old.join(", "))
}

/// Refuses a document whose version neither reader takes, naming both.
fn unknown_version(d: &Json) -> SceneError {
    let p = Path::root().key("involve_scene");
    match d.get("involve_scene") {
        None => SceneError::missing(&p, format!("the scene format's version, {FORMAT_VERSION}")),
        Some(v) => SceneError::value(
            &p,
            v,
            format!(
                "the scene format's version, {} (this reader's; {FORMAT_VERSION} is the one it \
                 writes)",
                versions_words()
            ),
        )
        .adjusted(format!(
            "set `involve_scene` to {FORMAT_VERSION} for a scene in this format, or read the \
             scene with the involve that wrote it"
        )),
    }
}

/// Reads a scene document of any version: version 19 by its layout
/// ([`read_current`]), versions 1 to 18 by [`crate::legacy`].
pub(crate) fn read_any(d: &Json, path: Option<PathBuf>) -> Result<Scene, SceneError> {
    if is_current(d) {
        return read_current(d, path);
    }
    if !matches!(d, Json::Object(_)) {
        return Err(SceneError::value(&Path::root(), d, "an object (a scene)"));
    }
    if !crate::legacy::reads_version(d) {
        return Err(unknown_version(d));
    }
    crate::legacy::read(d, path)
}

/// Reads a version-19 document: its layout checked by name, then read as
/// the old written form it means, each refusal renamed into the new
/// layout; the scene's document is the written form of it ([`written`]).
pub(crate) fn read_current(d: &Json, path: Option<PathBuf>) -> Result<Scene, SceneError> {
    let old = to_old(d)?;
    let mut s = crate::legacy::read_old_form(&old, path).map_err(renamed)?;
    s.read_version = FORMAT_VERSION;
    s.doc = written(&s.doc, &Skip::default());
    Ok(s)
}

/// The input commands' gate (rung AN.6, decision 9): a document that says
/// one of versions 1 to 18 is refused at `involve_scene`, naming every one
/// of them, with the one remedy, `involve migrate FILE` (`file` as the
/// command was given it).  A version neither reader takes is left to the
/// reader, which refuses it naming both.  `involve migrate`, and the readers
/// of a run's scene (the viewer, an `.isim`, the tests over `reference/`),
/// read the earlier versions through [`crate::legacy`] instead.
///
/// # Errors
///
/// The document says an earlier version.
pub fn refuse_earlier(d: &Json, file: &str) -> Result<(), SceneError> {
    if is_current(d) || !crate::legacy::reads_version(d) {
        return Ok(());
    }
    let p = Path::root().key("involve_scene");
    let v = d.get("involve_scene").unwrap_or(&Json::Null);
    let old: Vec<String> = READ_VERSIONS.iter().map(ToString::to_string).collect();
    Err(SceneError::value(
        &p,
        v,
        format!(
            "the scene format's version {FORMAT_VERSION} (versions {} are an earlier format, \
             which `involve migrate` rewrites)",
            old.join(", ")
        ),
    )
    .adjusted(format!(
        "run `involve migrate {file}`, which rewrites the scene as version {FORMAT_VERSION} and \
         says what it dropped and moved, then give the command the migrated scene"
    )))
}

/// The old written form a version-19 written document means
/// ([`Scene::legacy_doc`]): [`old_form`] read as the old reader reads it.
/// A document [`read_current`] took gives the form; anything else is given
/// back as it is.
pub(crate) fn legacy_doc(d: &Json) -> Json {
    crate::legacy::normalize::normalize(&old_form(d)).map_or_else(|_| d.clone(), |(n, _)| n)
}

/// A refusal of a field that version 19 does not have where it stands.
fn not_here(path: &Path, key: &str, v: &Json, why: &str, adjust: String) -> SceneError {
    SceneError::new(
        path,
        format!("{key:?}: {}, {why}", v.brief()),
        format!("a field of the scene format's version {FORMAT_VERSION}"),
        adjust,
    )
}

/// The old written form's document a version-19 document means, its
/// layout's names checked first (a field of the old layout or of the
/// particle solver refused by name, with the move or the removal).
fn to_old(d: &Json) -> Result<Json, SceneError> {
    check_layout(d)?;
    Ok(old_form(d))
}

/// Refuses a field version 19 does not have where it stands: a top-level
/// key not in [`TOP`] (the old `tendons` and `cables` with their remedy), a
/// body's particle field, a scenario's list that stands at the top level or
/// a field it does not have, and a `solver` field that is not the step's.
fn check_layout(d: &Json) -> Result<(), SceneError> {
    let root = Path::root();
    let Json::Object(kv) = d else {
        return Err(SceneError::value(&root, d, "an object (a scene)"));
    };
    let migrate_hint = "or run `involve migrate` on the scene as it was written for an earlier \
                        version";
    for (k, v) in kv {
        if TOP.contains(&k.as_str()) {
            continue;
        }
        let p = root.key(k);
        return Err(match k.as_str() {
            "tendons" => not_here(
                &p,
                k,
                v,
                "the section version 18 held the elements in",
                format!(
                    "move each of its lists to the top level ({}) and its `settings` to \
                     `solver`, {migrate_hint}",
                    ELEMENTS
                        .iter()
                        .map(|(new, old)| if new == old {
                            format!("`{new}`")
                        } else {
                            format!("`{old}` as `{new}`")
                        })
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ),
            "cables" => not_here(
                &p,
                k,
                v,
                "the particle solver's cables, which no version runs",
                format!("remove `cables` (a cord is an entry of `cords`), {migrate_hint}"),
            ),
            _ => match unlisted(&[(k.clone(), v.clone())], &root, &TOP, "scene") {
                Err(e) => e,
                Ok(()) => continue,
            },
        });
    }
    particle_bodies(d, migrate_hint)?;
    check_sections(d, migrate_hint)
}

/// [`check_layout`]'s bodies: a particle field refused by name.
fn particle_bodies(d: &Json, migrate_hint: &str) -> Result<(), SceneError> {
    let root = Path::root();
    if let Some(Json::Array(bodies)) = d.get("bodies") {
        for (i, b) in bodies.iter().enumerate() {
            let Json::Object(bkv) = b else { continue };
            if let Some((k, v)) = bkv
                .iter()
                .find(|(k, _)| PARTICLE_BODY_FIELDS.contains(&k.as_str()))
            {
                let p = root.key("bodies").item(i, crate::read::label(b)).key(k);
                return Err(not_here(
                    &p,
                    k,
                    v,
                    "a field of the particle solver, which no version runs",
                    format!("remove `{k}`, {migrate_hint}"),
                ));
            }
        }
    }
    Ok(())
}

/// [`check_layout`]'s `scenario` and `solver`.
fn check_sections(d: &Json, migrate_hint: &str) -> Result<(), SceneError> {
    let root = Path::root();
    if let Some(Json::Object(skv)) = d.get("scenario") {
        let p = root.key("scenario");
        for (k, v) in skv {
            if RISEN.contains(&k.as_str()) {
                return Err(not_here(
                    &p.key(k),
                    k,
                    v,
                    "a list version 19 holds at the top level",
                    format!("move `{k}` out of `scenario` to the top level, {migrate_hint}"),
                ));
            }
        }
        unlisted(skv, &p, &SCENARIO_FIELDS, "scenario")?;
    }
    if let Some(Json::Object(skv)) = d.get("solver") {
        let p = root.key("solver");
        let names = solver_fields();
        for (k, v) in skv {
            if names.contains(&k.as_str()) {
                continue;
            }
            if SOLVER.iter().any(|(n, _)| *n == k.as_str()) {
                return Err(not_here(
                    &p.key(k),
                    k,
                    v,
                    if k == "mode" {
                        "the mode version 18 chose, and there is one"
                    } else {
                        "a setting of the particle solver, which no version runs"
                    },
                    format!("remove `{k}`, {migrate_hint}"),
                ));
            }
        }
        unlisted(skv, &p, &names, "solver settings")?;
    }
    Ok(())
}

/// The old written form's document of a version-19 document whose layout
/// [`check_layout`] took: its elements back in `tendons`, `solver` as
/// `tendons.settings`, `loads`, `stops` and `contacts` back in the
/// scenario, the mode the tendon mode, at the last old version.
fn old_form(d: &Json) -> Json {
    let mut out: Vec<(String, Json)> =
        vec![("involve_scene".into(), Json::Int(STRICT_SCENE_VERSION))];
    let copy = |out: &mut Vec<(String, Json)>, k: &str| {
        if let Some(v) = d.get(k) {
            out.push((k.to_string(), v.clone()));
        }
    };
    for k in ["friction", "bodies", "drives"] {
        copy(&mut out, k);
    }
    let mut scenario = match d.get("scenario") {
        Some(Json::Object(skv)) => skv.clone(),
        Some(v) => {
            // not an object: the old reader refuses it at `scenario`, as it reads
            out.push(("scenario".into(), v.clone()));
            Vec::new()
        }
        None => Vec::new(),
    };
    let risen: Vec<(String, Json)> = RISEN
        .iter()
        .filter_map(|k| d.get(k).map(|v| ((*k).to_string(), v.clone())))
        .collect();
    if !matches!(d.get("scenario"), Some(v) if !matches!(v, Json::Object(_))) {
        scenario.extend(risen);
        out.push(("scenario".into(), Json::Object(scenario)));
    }
    out.push((
        "solver".into(),
        Json::Object(vec![("mode".into(), Json::Str("tendon".into()))]),
    ));
    for k in [
        "mesh_deflection",
        "min_wall",
        "design_check",
        "acknowledged",
    ] {
        copy(&mut out, k);
    }
    let mut tendons: Vec<(String, Json)> = ELEMENTS
        .iter()
        .filter_map(|(new, old)| d.get(new).map(|v| ((*old).to_string(), v.clone())))
        .collect();
    if let Some(v) = d.get("solver") {
        tendons.push(("settings".into(), v.clone()));
    }
    out.push(("tendons".into(), Json::Object(tendons)));
    Json::Object(out)
}

/// The renames of a refusal's path from the old layout to version 19's, in
/// the order tried: (old, new).
const RENAMES: [(&str, &str); 6] = [
    ("tendons.settings", "solver"),
    ("tendons.cables", "cords"),
    ("tendons.", ""),
    ("scenario.loads", "loads"),
    ("scenario.stops", "stops"),
    ("scenario.contacts", "contacts"),
];

/// A field's path in the old layout as version 19 names it.
pub(crate) fn rename_path(field: &str) -> String {
    for (old, new) in RENAMES {
        if let Some(rest) = field.strip_prefix(old) {
            let whole = old.ends_with('.') || rest.is_empty() || rest.starts_with(['.', '[']);
            if whole {
                return format!("{new}{rest}");
            }
        }
    }
    field.to_string()
}

/// A refusal's words with each old path quoted in backticks renamed.
fn rename_text(t: &str) -> String {
    let mut s = t.to_string();
    for (old, new) in RENAMES {
        s = s.replace(&format!("`{old}"), &format!("`{new}"));
    }
    s
}

/// A refusal of the old reader, said of version 19's layout.
fn renamed(e: SceneError) -> SceneError {
    SceneError {
        file: e.file,
        field: rename_path(&e.field),
        found: rename_text(&e.found),
        expected: rename_text(&e.expected),
        adjust: rename_text(&e.adjust),
    }
}

/// [`renamed`] for a refusal of the input rules (`Scene::validate`) of a
/// scene read as version 19.
pub(crate) fn renamed_for(s: &Scene, e: SceneError) -> SceneError {
    if s.read_version == FORMAT_VERSION {
        renamed(e)
    } else {
        e
    }
}

/// What the written form leaves out of the old one besides the particle
/// fields: the cords (by their index in `tendons.cables`) and the bodies
/// (by name) the migration drops.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Skip {
    cords: Vec<usize>,
    bodies: Vec<String>,
}

/// Whether a value is written: not null, and not an empty list.
fn kept(v: &Json) -> bool {
    !matches!(v, Json::Null) && !matches!(v, Json::Array(a) if a.is_empty())
}

/// A dataclass item in its table's order, its unwritten fields and `drop`
/// left out.
fn item(v: &Json, table: &[Field], drop: &[&str]) -> Json {
    let Json::Object(kv) = v else {
        return v.clone();
    };
    Json::Object(
        table
            .iter()
            .filter(|(n, _)| !drop.contains(n))
            .filter_map(|(n, _)| {
                kv.iter()
                    .find(|(k, x)| k == n && kept(x))
                    .map(|(k, x)| (k.clone(), x.clone()))
            })
            .collect(),
    )
}

/// The version-19 document of an old written-form document `n` (as the old
/// reader holds it, [`Scene::doc`] of a scene it read), less `skip`.
#[must_use]
pub(crate) fn written(n: &Json, skip: &Skip) -> Json {
    let mut out: Vec<(String, Json)> = vec![("involve_scene".into(), Json::Int(FORMAT_VERSION))];
    let list = |out: &mut Vec<(String, Json)>, k: &str, v: Option<&Json>| {
        if let Some(Json::Array(a)) = v
            && !a.is_empty()
        {
            out.push((k.to_string(), Json::Array(a.clone())));
        }
    };
    list(&mut out, "friction", n.get("friction"));
    if let Some(Json::Array(bodies)) = n.get("bodies") {
        let b: Vec<Json> = bodies
            .iter()
            .filter(|b| {
                !b.get("name")
                    .and_then(Json::as_str)
                    .is_some_and(|x| skip.bodies.iter().any(|s| s == x))
            })
            .map(|b| item(b, BODY, &PARTICLE_BODY_FIELDS))
            .collect();
        list(&mut out, "bodies", Some(&Json::Array(b)));
    }
    if let Some(Json::Array(drives)) = n.get("drives") {
        let d: Vec<Json> = drives.iter().map(|x| item(x, DRIVE, &[])).collect();
        list(&mut out, "drives", Some(&Json::Array(d)));
    }
    let t = n.get("tendons").filter(|t| !matches!(t, Json::Null));
    for (new, old) in ELEMENTS {
        let Some(Json::Array(a)) = t.and_then(|t| t.get(old)) else {
            continue;
        };
        let a: Vec<Json> = a
            .iter()
            .enumerate()
            .filter(|(i, _)| new != "cords" || !skip.cords.contains(i))
            .map(|(_, x)| x.clone())
            .collect();
        list(&mut out, new, Some(&Json::Array(a)));
    }
    let sc = n.get("scenario");
    for k in RISEN {
        list(&mut out, k, sc.and_then(|s| s.get(k)));
    }
    if let Some(sc) = sc {
        let world = item(sc, SCENARIO, &RISEN);
        if !matches!(&world, Json::Object(kv) if kv.is_empty()) {
            out.push(("scenario".into(), world));
        }
    }
    if let Some(Json::Object(skv)) = t.and_then(|t| t.get("settings")) {
        let solver: Vec<(String, Json)> = solver_fields()
            .into_iter()
            .filter_map(|f| {
                skv.iter()
                    .find(|(k, x)| k == f && !matches!(x, Json::Null))
                    .map(|(k, x)| (k.clone(), x.clone()))
            })
            .collect();
        if !solver.is_empty() {
            out.push(("solver".into(), Json::Object(solver)));
        }
    }
    for k in ["mesh_deflection", "min_wall"] {
        if let Some(v) = n.get(k).filter(|v| !matches!(v, Json::Null)) {
            out.push((k.to_string(), v.clone()));
        }
    }
    if n.get("design_check").is_some_and(Json::truthy) {
        out.push(("design_check".into(), Json::Bool(true)));
    }
    list(&mut out, "acknowledged", n.get("acknowledged"));
    Json::Object(out)
}

/// One line of a migration's record: the field, in the layout it was read
/// from, and what became of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    /// The field's path in the scene as it was written
    /// (`bodies[0](Frame).density`, `tendons.settings`).
    pub field: String,
    /// What became of it, in words.
    pub what: String,
}

impl Note {
    fn new(field: impl Into<String>, what: impl Into<String>) -> Self {
        Note {
            field: field.into(),
            what: what.into(),
        }
    }
}

/// A scene migrated to version 19 ([`migrate`]): the document and the
/// record of what changed.
#[derive(Clone, Debug, PartialEq)]
pub struct Migration {
    /// The version-19 document.
    pub doc: Json,
    /// The version the scene said.
    pub from: i64,
    /// What was dropped: each particle field the scene gave, `solver.mode`,
    /// a top-level field no version read, a stay whose nodes are all on
    /// fixed bodies, and a fixed body only such a stay named.
    pub dropped: Vec<Note>,
    /// What was moved: each list of the old `tendons` section to the top
    /// level, its `settings` to `solver`, and the scenario's `loads`,
    /// `stops` and `contacts` to the top level.
    pub moved: Vec<Note>,
    /// Each field of the old `solver` the step also read from
    /// [`STEP_FIELDS`] whose value differed from `tendons.settings`' (the
    /// one the run read, which is kept), named with both values.
    pub differed: Vec<Note>,
    /// A stay kept (with why): one whose removal would leave the scene
    /// nothing to run.
    pub kept: Vec<Note>,
}

impl Migration {
    /// The scene as Involve writes it ([`Scene::to_json`]'s form).
    #[must_use]
    pub fn text(&self) -> String {
        dumps(&self.doc, &DumpOptions::scene())
    }

    /// The record in words, a line a note under its heading, as `involve
    /// migrate` prints it.
    #[must_use]
    pub fn report(&self) -> String {
        use std::fmt::Write as _;
        let mut r = String::new();
        for (head, notes) in [
            ("dropped", &self.dropped),
            ("moved", &self.moved),
            ("differed", &self.differed),
            ("kept", &self.kept),
        ] {
            if notes.is_empty() {
                continue;
            }
            let _ = writeln!(r, "{head}:");
            for n in notes {
                let _ = writeln!(r, "  {}: {}", n.field, n.what);
            }
        }
        if r.is_empty() {
            r.push_str("nothing dropped or moved\n");
        }
        r
    }
}

/// `docs/migrating.md` (rung AN.7): where each field of versions 1 to 18
/// went, written from this module's own tables ([`ELEMENTS`], [`RISEN`],
/// [`SCENARIO_FIELDS`], [`PARTICLE_BODY_FIELDS`], [`STEP_FIELDS`], the old
/// reader's `solver` table and version 19's [`solver_fields`]) and the
/// refusal [`refuse_earlier`] makes, so the one page that names the old
/// layout cannot drift from the command that rewrites it.  A test
/// (`crates/involve/tests/docs.rs`) compares the committed page with it.
#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one page written top to bottom, as `format::reference` is: split, its parts would \
              only be called once each, in order"
)]
pub fn page() -> String {
    use std::fmt::Write as _;
    let mut o = String::new();
    let old_versions = format!("1 to {}", FORMAT_VERSION - 1);
    let _ = writeln!(o, "# Migrating a scene to the format 2.0\n");
    let _ = writeln!(
        o,
        "<!-- Generated by `tools/gen_format_docs.sh` from `involve migrate`'s own tables \
         (crates/scene/src/migrate.rs). Do not edit: a test compares this file with what the \
         code writes. -->\n"
    );
    let _ = writeln!(
        o,
        "Involve 2.0.0 reads one scene format, the format 2.0, whose `involve_scene` is \
         {FORMAT_VERSION} (`scene-format.md` lists its every field).  It has one solver and no \
         modes, and each element is a list of its own at the top level.  The input commands \
         (`involve run`, `check`, `pack`) refuse a scene of an earlier version, {old_versions}, \
         by name, with one remedy:\n"
    );
    let refusal = refuse_earlier(
        &Json::Object(vec![(
            "involve_scene".into(),
            Json::Int(FORMAT_VERSION - 1),
        )]),
        "scene.json",
    )
    .err()
    .map(|e| e.in_file("scene.json").to_string())
    .unwrap_or_default();
    let _ = writeln!(o, "```\ninvolve run: {refusal}\n```\n");
    let _ = writeln!(
        o,
        "`involve migrate scene.json` rewrites the scene in place (`-o OUT` writes it \
         elsewhere; in an `.iscene` or an `.isim` the scene is rewritten and every other member \
         kept), deterministically, and prints what it \
         dropped and what it moved, a line a field (`involve help migrate`, `cli.md`).  \
         Migrating a scene of version {FORMAT_VERSION} changes nothing of its meaning: it is \
         read and written again, so its bytes may change (a field left at its default is \
         written out, the writer's layout).  A run's scene (an \
         `.isim`, the viewer's) of an earlier version is still read, migrated in memory.\n"
    );
    let _ = writeln!(o, "## Where each field went\n");
    let _ = writeln!(
        o,
        "| Through version {} | In the format 2.0 |",
        FORMAT_VERSION - 1
    );
    let _ = writeln!(o, "|---|---|");
    for (new, old) in ELEMENTS {
        let _ = writeln!(o, "| `tendons.{old}` | `{new}`, at the top level |");
    }
    let step: Vec<String> = solver_fields().iter().map(|f| format!("`{f}`")).collect();
    let _ = writeln!(
        o,
        "| `tendons.settings` | `solver` (its fields: {}) |",
        step.join(", ")
    );
    for k in RISEN {
        let _ = writeln!(o, "| `scenario.{k}` | `{k}`, at the top level |");
    }
    let world: Vec<String> = SCENARIO_FIELDS.iter().map(|f| format!("`{f}`")).collect();
    let _ = writeln!(
        o,
        "| `scenario` | `scenario`, the run's world alone: {} |",
        world.join(", ")
    );
    let _ = writeln!(
        o,
        "\nEvery other field (`bodies`, `drives`, `friction`, `mesh_deflection`, `min_wall`, \
         `design_check`, `acknowledged`, and every field inside the elements) keeps its name \
         and its meaning.\n"
    );
    let _ = writeln!(o, "## What it drops\n");
    let _ = writeln!(
        o,
        "- `solver.mode`: there is one solver, the one the mode `\"tendon\"` named."
    );
    let old_solver: Vec<String> = SOLVER
        .iter()
        .map(|(n, _)| *n)
        .filter(|n| *n != "mode")
        .map(|n| format!("`{n}`"))
        .collect();
    let steps: Vec<String> = STEP_FIELDS.iter().map(|f| format!("`{f}`")).collect();
    let _ = writeln!(
        o,
        "- Every other field of the old `solver`: {}.  The step read its own settings from \
         `tendons.settings`, which become `solver`; where the old `solver` gave {} with a value \
         other than `tendons.settings`' the record names both (\"differed\") and keeps the one \
         the run read.",
        old_solver.join(", "),
        steps.join(", ")
    );
    let _ = writeln!(
        o,
        "- The top-level `cables`: the particle solver's cords, which no version runs (a cord \
         is an entry of `cords`)."
    );
    let body: Vec<String> = PARTICLE_BODY_FIELDS
        .iter()
        .map(|f| format!("`{f}`"))
        .collect();
    let _ = writeln!(o, "- A body's particle-solver fields: {}.", body.join(", "));
    let _ = writeln!(
        o,
        "- A stay: a cord whose every node is on a body fixed to the world, which pulls \
         nothing (through 1.27.0 a scene needed a cord, and a mechanism with none carried \
         one); and a body fixed to the world with no mesh, shape, guides or mass that only \
         such a stay named (an `Anchor`).  A stay is kept, and said so, where without it the \
         scene would have nothing to run.\n"
    );
    let _ = writeln!(o, "## What it refuses\n");
    let _ = writeln!(
        o,
        "- A moving body (or a fixed one a parent carries) with a `density` and a mesh and no \
         `mass`: the old run refused it, asking for its mass, and dropping the density would \
         make it weigh nothing.  Give it its `mass` and migrate again.\n\
         - A scene that, its particle fields dropped, has bodies alone: nothing to run."
    );
    o
}

/// Every string of `v` equal to `s`, counted.
fn count_str(v: &Json, s: &str) -> usize {
    match v {
        Json::Str(x) => usize::from(x == s),
        Json::Array(a) => a.iter().map(|x| count_str(x, s)).sum(),
        Json::Object(kv) => kv.iter().map(|(_, x)| count_str(x, s)).sum(),
        _ => 0,
    }
}

/// The body names of a cord's nodes.
fn node_bodies(c: &Json) -> Vec<&str> {
    match c.get("nodes") {
        Some(Json::Array(nodes)) => nodes
            .iter()
            .filter_map(|n| n.get("body").and_then(Json::as_str))
            .collect(),
        _ => Vec::new(),
    }
}

/// The names of the bodies of `s` fixed to the world: kind `fixed` with no
/// `parent`, or with a parent itself fixed to the world.  A fixed body a
/// moving parent carries moves with it (and weighs on it), so a cord to it
/// pulls something (rung AN.5, attempt 2: attempt 1 counted it fixed, and
/// dropped a cord that lifted a load, and the load with it).
pub(crate) fn on_the_world(s: &Scene) -> Vec<&str> {
    let mut on: Vec<&str> = Vec::new();
    // a chain of n bodies settles in n rounds; a cycle (refused by the reader) never joins
    loop {
        let before = on.len();
        for b in &s.bodies {
            let fixed =
                b.kind == Kind::Fixed && b.parent.as_deref().is_none_or(|p| on.contains(&p));
            if fixed && !on.contains(&b.name.as_str()) {
                on.push(&b.name);
            }
        }
        if on.len() == before {
            return on;
        }
    }
}

/// The stays of the old written form `n` (read as `s`) and the bodies only
/// they name: a cord whose every node is on a body fixed to the world
/// ([`on_the_world`]: it can pull nothing; a scene needed one before
/// 2.0.0) and that nothing else names, and a body fixed to the world with
/// no mesh, shape, guides or mass that only such cords named (the `Anchor`
/// a stay was tied to).
fn stays(n: &Json, s: &Scene) -> Skip {
    let bodies: &[Json] = match n.get("bodies") {
        Some(Json::Array(a)) => a,
        _ => &[],
    };
    let fixed = on_the_world(s);
    let cords: &[Json] = match n.get("tendons").and_then(|t| t.get("cables")) {
        Some(Json::Array(a)) => a,
        _ => &[],
    };
    let mut skip = Skip::default();
    for (i, c) in cords.iter().enumerate() {
        let on = node_bodies(c);
        let named = c
            .get("name")
            .and_then(Json::as_str)
            .is_some_and(|name| count_str(n, name) > 1);
        if !on.is_empty() && on.iter().all(|b| fixed.contains(b)) && !named {
            skip.cords.push(i);
        }
    }
    if skip.cords.is_empty() {
        return skip;
    }
    let rest = written(n, &skip);
    for b in bodies {
        let Some(name) = b.get("name").and_then(Json::as_str) else {
            continue;
        };
        let bare = fixed.contains(&name)
            && !b.get("mesh").is_some_and(kept)
            && !b.get("shape").is_some_and(kept)
            && !b.get("guides").is_some_and(kept)
            && !b.get("mass").is_some_and(kept);
        let in_stay = skip
            .cords
            .iter()
            .any(|&i| node_bodies(&cords[i]).contains(&name));
        // its own `name` is the one mention left when nothing else names it
        if bare && in_stay && count_str(&rest, name) == 1 {
            skip.bodies.push(name.to_string());
        }
    }
    skip
}

/// A number's value, an integer or a float, for comparing two settings.
#[expect(
    clippy::cast_precision_loss,
    reason = "a setting's integer (newton_max) is small: exact as f64"
)]
fn number(v: &Json) -> Option<f64> {
    match v {
        Json::Int(i) => Some(*i as f64),
        Json::Float(x) => Some(*x),
        _ => None,
    }
}

/// Migrates a scene document of any version to version 19: read by its own
/// version's reader (refused as that reader refuses it), written in the new
/// layout, with the record of what was dropped and moved.  A document of
/// version 19 is written again in its written form, with nothing recorded,
/// so migrating twice is migrating once.
///
/// # Errors
///
/// The document is not a scene its version's reader takes; the error names
/// the field.
pub fn migrate(raw: &Json) -> Result<Migration, SceneError> {
    if is_current(raw) {
        let scene = read_current(raw, None)?;
        return Ok(Migration {
            doc: scene.doc,
            from: FORMAT_VERSION,
            dropped: Vec::new(),
            moved: Vec::new(),
            differed: Vec::new(),
            kept: Vec::new(),
        });
    }
    let old = read_any(raw, None)?;
    let n = &old.doc;
    let mut m = Migration {
        doc: Json::Null,
        from: old.read_version,
        dropped: Vec::new(),
        moved: Vec::new(),
        differed: Vec::new(),
        kept: Vec::new(),
    };
    massless(&old)?;
    record(raw, &mut m, &on_the_world(&old));
    let mut skip = stays(n, &old);
    let mut doc = written(n, &skip);
    // a stay is kept where dropping it leaves bodies alone (rung AN.7: the reader takes such a
    // scene and the input commands refuse it, `Scene::runnable`)
    if skip != Skip::default() && read_current(&doc, None).and_then(|s| s.runnable()).is_err() {
        for &i in &skip.cords {
            m.kept.push(Note::new(
                cord_path(n, i),
                "every node on a fixed body, kept: without it the scene has nothing to run",
            ));
        }
        skip = Skip::default();
        doc = written(n, &skip);
    }
    for &i in &skip.cords {
        let on = n
            .get("tendons")
            .and_then(|t| t.get("cables"))
            .and_then(|c| match c {
                Json::Array(a) => a.get(i),
                _ => None,
            })
            .map(node_bodies)
            .unwrap_or_default();
        let mut on: Vec<&str> = on;
        on.dedup();
        m.dropped.push(Note::new(
            cord_path(n, i),
            format!(
                "a stay: every node on a body fixed to the world ({}), so it pulls nothing (a \
                 scene needed a cord before 2.0.0)",
                on.join(", ")
            ),
        ));
    }
    if let Some(Json::Array(bodies)) = n.get("bodies") {
        for (i, b) in bodies.iter().enumerate() {
            let name = b.get("name").and_then(Json::as_str).unwrap_or("");
            if skip.bodies.iter().any(|x| x == name) {
                m.dropped.push(Note::new(
                    Path::root().key("bodies").item(i, Some(name)).to_string(),
                    "a body fixed to the world with no mesh, shape, guides or mass that only \
                     the stay dropped named",
                ));
            }
        }
    }
    // the version-19 text must read: a scene of the particle solver with nothing the one mode
    // runs (bodies alone, as version 2 could be) is refused here, not written unreadable
    // (rung AN.7: and the input commands must run it, `Scene::runnable`)
    if let Err(e) = read_current(&doc, None).and_then(|s| s.runnable()) {
        return Err(SceneError {
            found: format!(
                "{} (the scene as migrated from version {}, the particle solver's fields dropped)",
                e.found, m.from
            ),
            ..e
        });
    }
    m.doc = doc;
    Ok(m)
}

/// Refuses a body the old run refused for its `density`: a mesh and a
/// density with no mass, on a body not fixed to the world (a moving one,
/// or a fixed one a parent carries).  The run said "give the body its
/// mass"; dropping the density as the particle solver's would make a scene
/// that did not run into one that runs the part weighing nothing (rung
/// AN.5, attempt 2, its verifier's question 2), so the migration refuses
/// it with the run's field and remedy.  On a body fixed to the world the
/// run read the density as nothing, and [`record`] says so.
fn massless(s: &Scene) -> Result<(), SceneError> {
    let world = on_the_world(s);
    for (i, b) in s.bodies.iter().enumerate() {
        if b.mass.is_none() && b.mesh.is_some() && !world.contains(&b.name.as_str()) {
            let Some(rho) = b.density else { continue };
            let why = if b.kind == Kind::Fixed {
                "its parent carries its weight"
            } else {
                "a moving body"
            };
            return Err(SceneError::new(
                &Path::root()
                    .key("bodies")
                    .item(i, Some(&b.name))
                    .key("mass"),
                format!(
                    "nothing, beside a density {rho} kg/m^3 and a mesh: a scene the run refused, \
                     which version {FORMAT_VERSION} would run weighing nothing"
                ),
                "a body's mass (kg): a mass from its mesh and density is not computed",
                format!(
                    "give the body its mass (kg) ({why}), and its com and inertia if it turns, \
                     then migrate again"
                ),
            ));
        }
    }
    Ok(())
}

/// A cord's path in the old layout, `tendons.cables[i](name)`.
fn cord_path(n: &Json, i: usize) -> String {
    let c = n
        .get("tendons")
        .and_then(|t| t.get("cables"))
        .and_then(|c| match c {
            Json::Array(a) => a.get(i),
            _ => None,
        });
    Path::root()
        .key("tendons")
        .key("cables")
        .item(i, c.and_then(crate::read::label))
        .to_string()
}

/// The record of what the raw document `d` gave that version 19 drops or
/// moves (every field named as the scene wrote it).
fn record(d: &Json, m: &mut Migration, world: &[&str]) {
    let root = Path::root();
    let Json::Object(kv) = d else { return };
    for (k, v) in kv {
        if !OLD_TOP.contains(&k.as_str()) {
            m.dropped.push(Note::new(
                root.key(k).to_string(),
                format!("{}: a field no version read", v.brief()),
            ));
        }
    }
    match d.get("cables") {
        Some(Json::Array(a)) if !a.is_empty() => {
            for (i, c) in a.iter().enumerate() {
                m.dropped.push(Note::new(
                    root.key("cables")
                        .item(i, crate::read::label(c))
                        .to_string(),
                    "the particle solver's cable",
                ));
            }
        }
        Some(v) => m.dropped.push(Note::new(
            "cables",
            format!("{}: the particle solver's cables", v.brief()),
        )),
        None => {}
    }
    if let Some(Json::Array(bodies)) = d.get("bodies") {
        for (i, b) in bodies.iter().enumerate() {
            let Json::Object(bkv) = b else { continue };
            for (k, v) in bkv {
                if PARTICLE_BODY_FIELDS.contains(&k.as_str()) {
                    // a density reached the one mode only to refuse a body with a mesh and no
                    // mass that is not fixed to the world (`massless` refuses those first): on
                    // any body left it was read as nothing, and the words say so
                    let on_world = bkv
                        .iter()
                        .find(|(x, _)| x == "name")
                        .and_then(|(_, n)| n.as_str())
                        .is_some_and(|n| world.contains(&n));
                    let what = if k == "density" && on_world {
                        "the particle solver's; the run read it as nothing on a body fixed to the \
                         world"
                    } else if k == "density" {
                        "the particle solver's; the run read it as nothing beside a mass or \
                         without a mesh"
                    } else {
                        "the particle solver's"
                    };
                    m.dropped.push(Note::new(
                        root.key("bodies")
                            .item(i, crate::read::label(b))
                            .key(k)
                            .to_string(),
                        format!("{}: {what}", v.brief()),
                    ));
                }
            }
        }
    }
    let tendons = d.get("tendons").filter(|t| !matches!(t, Json::Null));
    record_solver(d, tendons, m);
    if let Some(Json::Object(tkv)) = tendons {
        for (k, _) in tkv {
            let p = root.key("tendons").key(k).to_string();
            if k == "settings" {
                m.moved.push(Note::new(p, "to `solver`"));
            } else if let Some((new, _)) = ELEMENTS.iter().find(|(_, old)| old == k) {
                m.moved
                    .push(Note::new(p, format!("to `{new}`, at the top level")));
            }
        }
    }
    if let Some(Json::Object(skv)) = d.get("scenario") {
        for (k, _) in skv {
            if RISEN.contains(&k.as_str()) {
                m.moved.push(Note::new(
                    root.key("scenario").key(k).to_string(),
                    format!("to `{k}`, at the top level"),
                ));
            }
        }
    }
}

/// The record of the old `solver`'s fields (all dropped: the mode, the
/// particle solver's settings, and the step's three, named in
/// [`Migration::differed`] when their value differed from
/// `tendons.settings`').
fn record_solver(d: &Json, tendons: Option<&Json>, m: &mut Migration) {
    let root = Path::root();
    let settings = tendons.and_then(|t| t.get("settings"));
    if let Some(Json::Object(skv)) = d.get("solver") {
        for (k, v) in skv {
            let p = root.key("solver").key(k).to_string();
            if k == "mode" {
                m.dropped.push(Note::new(
                    p,
                    format!("{}: there is one mode, the one \"tendon\" named", v.brief()),
                ));
            } else if STEP_FIELDS.contains(&k.as_str()) && !matches!(v, Json::Null) {
                let run = settings.and_then(|s| s.get(k));
                let same = run.and_then(number).is_some_and(|r| number(v) == Some(r));
                if same {
                    m.dropped.push(Note::new(
                        p,
                        format!(
                            "{}: the same as `tendons.settings.{k}`, kept as `solver.{k}`",
                            v.brief()
                        ),
                    ));
                } else if let Some(run) = run.filter(|r| !matches!(r, Json::Null)) {
                    m.differed.push(Note::new(
                        p,
                        format!(
                            "{} differed from `tendons.settings.{k}` ({}), which the run read \
                             and which is kept as `solver.{k}`; this value is dropped",
                            v.brief(),
                            run.brief()
                        ),
                    ));
                } else {
                    // the default is the step's own (`involve_tendon`'s, the step's from the
                    // output rate), which this crate does not compute, so the words do not
                    // say whether the value equalled it (AN.5 attempt 1's verifier's note 6:
                    // "differed ... (not given: the default)" said it differed when it may not)
                    m.differed.push(Note::new(
                        p,
                        format!(
                            "{}: `tendons.settings.{k}` was not given, so the run read the \
                             step's default, not this value; this value is dropped and \
                             `solver.{k}` is left to the default",
                            v.brief()
                        ),
                    ));
                }
            } else {
                m.dropped.push(Note::new(
                    p,
                    format!("{}: the particle solver's", v.brief()),
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path as FsPath, PathBuf};

    use crate::Scene;
    use crate::json::loads;

    /// The repository's root (two folders above this crate).
    fn repo() -> PathBuf {
        FsPath::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// Every `.json` under `dir` that says the format's version.
    fn scenes(dir: &FsPath, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                scenes(&p, out);
            } else if p.extension().is_some_and(|x| x == "json")
                && std::fs::read_to_string(&p).is_ok_and(|t| t.contains("\"involve_scene\""))
            {
                out.push(p);
            }
        }
    }

    /// Rung AN.6: the viewer answers a version-19 scene from its old written
    /// form (`Scene::legacy_doc`, ground rule 4), so that form must be the
    /// same scene: read back by the old reader and written by Involve's
    /// writer, every repository scene of version 19 is its own text.
    #[test]
    fn a_version_19_scenes_old_form_is_the_same_scene() {
        let mut files = Vec::new();
        for d in [
            "docs/examples",
            "tests/cases",
            "tests/golden",
            "tests/design",
        ] {
            scenes(&repo().join(d), &mut files);
        }
        let mut n = 0;
        for f in &files {
            let text = std::fs::read_to_string(f).unwrap();
            if !super::is_current(&loads(&text).unwrap()) {
                continue;
            }
            let Ok(sc) = Scene::parse(&text, Some(f.clone())) else {
                // a scene the reader refuses on purpose (a refusal's case): nothing to answer
                continue;
            };
            let old = sc.legacy_doc();
            assert!(
                old.get("tendons").is_some(),
                "{}: the old form holds a tendons section",
                f.display()
            );
            let back = Scene::from_json(&old, Some(f.clone()))
                .unwrap_or_else(|e| panic!("{}: its old form does not read: {e}", f.display()));
            assert_eq!(back.to_json(), sc.to_json(), "{}", f.display());
            n += 1;
        }
        println!("{n} version-19 scenes: each one's old form reads back to the same scene");
        // a walk that found nothing would hold nothing
        assert!(n > 0, "the walk found no scene of version 19");
    }
}
