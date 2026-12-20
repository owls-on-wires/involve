//! What the viewer's tests share (rung AN.2): a ladder case's run, made
//! here into a temp folder, where the tests until 1.27.0 copied the packed
//! run that `examples/ladders/` committed.  2.0.0's item 1 takes the packed
//! copies out of the repository (the release's examples asset is built from
//! `tests/cases/` by `tools/pack_examples.sh`), so a test that serves a
//! case's `.isim` makes it from the case's one copy, `tests/cases/<case>/`.
//!
//! The `.isim` is the one `involve run <case>.iscene` writes, member for
//! member, but for what the CLI's monitors add: the run is the solver's
//! (`involve_tendon::run`, as `chain.rs` runs its scene), its
//! `trajectory.npz` and `tendon.npz` the output crate's writers', so every
//! array of the two is the CLI's bit for bit, but `meta`, which names the
//! scene by the path the run was given (measured at AN.2 against the
//! committed `fourbar`, `twist_statics`, `drawer_slide` and
//! `coupling_backlash` runs: every other member equal); the scene's members are packed as `involve pack`
//! packs a loose scene (`involve_container::scene_members_of_file`); but the
//! viewer crate does not depend on the monitors, so `events.csv` holds no
//! event and `summary.md` only its title.  The tests served from here read
//! the scene, the two npz and the container's members, never the events
//! (each was checked for it when it moved here).
//!
//! Each folder is under the system's temp folder (`std::env::temp_dir()`,
//! `$TMPDIR`), named for the process and the test, and removed when its
//! [`Temp`] drops, so a run leaves nothing behind, pass or fail.

#![allow(
    dead_code,
    reason = "each test file includes this module and uses part of it (tendon_scenes.rs only Temp)"
)]

use std::path::{Path, PathBuf};

use involve_scene::json::{DumpOptions, Json, dumps, loads};

/// A folder of the system's temp folder, removed with everything in it when
/// this drops (a test that panics unwinds through it too).
pub struct Temp(PathBuf);

impl Temp {
    /// A fresh, empty folder named for `tag` and this process.
    pub fn new(tag: &str) -> Temp {
        let p = std::env::temp_dir().join(format!("involve-viewer-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        Temp(p)
    }

    /// The folder.
    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// `tests/cases/<case>/scene.json`, the case's one copy.
pub fn case_scene(case: &str) -> PathBuf {
    involve_testkit::repo_root()
        .join("tests/cases")
        .join(case)
        .join("scene.json")
}

/// The ladder case `case` run and packed as `<dir>/<case>.isim` (the module
/// docs say what of `involve run`'s file it is); the file's path.
pub fn case_isim(case: &str, dir: &Path) -> PathBuf {
    let scene = case_scene(case);
    let sc = involve_scene::Scene::load(&scene).unwrap();
    let run = involve_tendon::run(&sc, None, None).unwrap();
    assert!(run.error.is_none(), "{case}: {:?}", run.error);
    let cursor = || std::io::Cursor::new(Vec::new());
    let trajectory = involve_output::trajectory::write_trajectory(cursor(), &run)
        .unwrap()
        .into_inner();
    let tendon = involve_output::tendon::write_tendon(cursor(), &run)
        .unwrap()
        .into_inner();
    let outputs = vec![
        ("trajectory.npz".to_string(), trajectory),
        ("tendon.npz".to_string(), tendon),
        (
            "events.csv".to_string(),
            involve_output::events::events_csv(&[]).into_bytes(),
        ),
        (
            "summary.md".to_string(),
            involve_output::events::summary_text(&[], case, &[]).into_bytes(),
        ),
    ];
    let name = involve_container::default_name(&scene);
    assert_eq!(name, case, "pack names a case's scene by its folder");
    let members = involve_container::sim_members(
        &name,
        involve_container::scene_members_of_file(&scene).unwrap(),
        outputs,
    )
    .unwrap();
    let file = dir.join(format!("{case}.isim"));
    involve_container::write_run(&file, &members).unwrap();
    file
}

/// A scene's text edited as its document (rung AN.6): the repository's
/// scenes are version 19 since then, written as `Scene::to_json` writes
/// them (one item a line), so a test that changes one edits the document
/// `edit` is given, not the text, and the result is written as the scene
/// writer writes (`DumpOptions::scene()`).
pub fn edited(text: &str, edit: impl FnOnce(&mut Json)) -> String {
    let mut doc = loads(text).unwrap();
    edit(&mut doc);
    dumps(&doc, &DumpOptions::scene())
}

/// The value at `path` in a document, its steps split by `.`: a key of an
/// object, or of an array an index or the name of the element whose
/// `name` it is (`"bodies.Bar.guides.0"`).  A step that names nothing
/// panics, so an edit that misses is a failed test, never a silent one.
pub fn at<'a>(doc: &'a mut Json, path: &str) -> &'a mut Json {
    let mut j = doc;
    for step in path.split('.').filter(|s| !s.is_empty()) {
        j = match j {
            Json::Object(o) => {
                &mut o
                    .iter_mut()
                    .find(|(k, _)| k == step)
                    .unwrap_or_else(|| panic!("no {step} in {path}"))
                    .1
            }
            Json::Array(a) => match step.parse::<usize>() {
                Ok(i) => a
                    .get_mut(i)
                    .unwrap_or_else(|| panic!("no {step} in {path}")),
                Err(_) => a
                    .iter_mut()
                    .find(|e| e.get("name").and_then(Json::as_str) == Some(step))
                    .unwrap_or_else(|| panic!("no {step} in {path}")),
            },
            _ => panic!("{step} of {path}: not a container"),
        };
    }
    j
}

/// Sets `key` of the object at `path` to `value` (in its own place when it
/// is there, last when it is not).
pub fn put(doc: &mut Json, path: &str, key: &str, value: Json) {
    assert!(at(doc, path).set(key, value), "{path}: not an object");
}

/// Takes `key` out of the object at `path`, returning its value; panics
/// when the object has none.
pub fn take(doc: &mut Json, path: &str, key: &str) -> Json {
    let Json::Object(o) = at(doc, path) else {
        panic!("{path}: not an object")
    };
    let i = o
        .iter()
        .position(|(k, _)| k == key)
        .unwrap_or_else(|| panic!("no {key} in {path}"));
    o.remove(i).1
}

/// A JSON literal as a value (a test's own text, so it parses).
pub fn json(text: &str) -> Json {
    loads(text).unwrap()
}
