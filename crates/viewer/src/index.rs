//! Finding runs under the roots, lazily (`ui/server/index.py`).
//!
//! A run is a folder holding a `trajectory.npz` (and the scene it ran: the
//! path the trajectory's meta names, else the scene file beside it), or a
//! scene file alone - shown with its bodies at their initial poses and no
//! frames.  A scene file is any `*.json` whose first 256 bytes hold the
//! `"involve_scene"` version key (the scene writer writes it first).
//!
//! A run id is `<root number>/<path of its trajectory.npz or scene file
//! under that root>`: stable across restarts while the roots are, and
//! never a path the server joins blindly (the index is the only way from an
//! id to a file).
//!
//! One-file runs and scenes (rung V.1): an `.isim` or `.iscene` file in a
//! walked folder, or given as a root itself, is a run (an `.isim` holding a
//! trajectory) or a scene (an `.iscene`, or an `.isim` of a refusal), read
//! through the container's zip reader, never extracted.  Its id is
//! `<root number>/<the container's path under the root>` (a root that is
//! the file: its file name) - a key, like every id.  It is listed as the
//! folder it unpacks to: its `name` is its path under the root without the
//! extension, and its `scene` that name and `/scene.json`.
//!
//! The walk only lists directories; nothing is parsed until a listing asks,
//! and each run's details are cached on the file's (size, mtime) and its
//! events.csv's, in memory and, when the server has a cache folder, in
//! `index-rs.json` there (Python's `index.json` format, a file of its own),
//! so a restart re-reads only what changed.  Meshes are never opened here.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use involve_scene::json::{DumpOptions, Json, dumps, loads};

use crate::paths::{Refused, real, safe_rel, text, under};
use crate::traj::{TrajectoryError, list_len, read_head};

/// The run file of a trajectory run.
pub const TRAJECTORY: &str = "trajectory.npz";
const SCENE_KEY: &[u8] = b"\"involve_scene\"";
/// Bytes read to find the version key (the first key the writer writes).
const SCENE_PEEK: usize = 256;
/// Folders never walked into (besides hidden ones).
const SKIP_DIRS: [&str; 3] = ["ui-cache", "__pycache__", "node_modules"];
/// JSON files beside a scene that are not scenes (the exporter's answers).
const SKIP_JSON: [&str; 1] = ["expected.json"];
const INDEX_FILE: &str = "index-rs.json";
/// The details cache's version: 2 since a scene alone is read as opening
/// it reads it (rung M.6, walk 3's finding 2), so a version 1 cache, whose
/// entries for a refused scene hold no `error`, is read afresh.
const INDEX_VERSION: i64 = 2;

/// Whether `path` is a scene file (`is_scene_file`).
#[must_use]
pub fn is_scene_file(path: &Path) -> bool {
    use std::io::Read;
    let Ok(f) = std::fs::File::open(path) else {
        return false;
    };
    let mut head = Vec::with_capacity(SCENE_PEEK);
    if f.take(SCENE_PEEK as u64).read_to_end(&mut head).is_err() {
        return false;
    }
    head.windows(SCENE_KEY.len()).any(|w| w == SCENE_KEY)
}

/// The scene files among a folder's file names, sorted (`scene_files`).
#[must_use]
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "the names are the formats' own, in lower case as the Python engine matched them"
)]
pub fn scene_files(folder: &Path, names: &[String]) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = names
        .iter()
        .filter(|n| n.ends_with(".json") && !n.starts_with('.') && !SKIP_JSON.contains(&n.as_str()))
        .map(|n| folder.join(n))
        .filter(|p| is_scene_file(p))
        .collect();
    out.sort_by_key(|p| text(p));
    out
}

/// The kind of a run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// A trajectory.npz (and its scene).
    Trajectory,
    /// A scene file alone.
    Scene,
}

impl Kind {
    /// Its name in the listing.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Kind::Trajectory => "trajectory",
            Kind::Scene => "scene",
        }
    }
}

/// One entry of the index (`index.Run`).
#[derive(Clone, Debug)]
pub struct Run {
    /// `<root number>/<path under the root>`.
    pub id: String,
    /// The root (its real path).
    pub root: PathBuf,
    /// The trajectory or scene file (or the container, rung V.1).
    pub path: PathBuf,
    /// Which.
    pub kind: Kind,
    /// The folder holding it.
    pub folder: PathBuf,
    /// The folder the id, the name and the scene are relative to: the
    /// root, or, for a root that is a container file, the folder it is in.
    pub base: PathBuf,
    /// Whether `path` is a container (`.isim`, `.iscene`), its files its
    /// members (rung V.1).
    pub container: bool,
}

impl Run {
    /// The file's path under the root.
    #[must_use]
    pub fn rel(&self) -> String {
        crate::paths::relpath(&self.path, &self.base)
    }

    /// Where a container's scene would be if it were unpacked beside it
    /// (`<the container without its extension>/scene.json`): the path its
    /// listing and summary give as `scene`.
    #[must_use]
    pub fn unpacked_scene(&self) -> PathBuf {
        self.path.with_extension("").join(involve_container::SCENE)
    }

    /// Its name in the listing: the folder under the root, and for a scene
    /// not named scene.json, `folder:stem`; for a container, its path under
    /// the root without the extension (the folder it unpacks to).
    #[must_use]
    pub fn name(&self) -> String {
        if self.container {
            return crate::paths::relpath(&self.path.with_extension(""), &self.base);
        }
        let rel_folder = crate::paths::relpath(&self.folder, &self.base);
        let base = self
            .path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if self.kind == Kind::Scene && base != "scene.json" {
            return format!("{rel_folder}:{}", &base[..base.len() - 5]);
        }
        rel_folder
    }
}

fn sig(p: &Path) -> std::io::Result<[i128; 2]> {
    let m = std::fs::metadata(p)?;
    Ok([i128::from(m.len()), crate::meshes::mtime_ns(&m)])
}

/// A run's details as last read: (the files' mtimes they were read at, the
/// details).
type Details = (Vec<i128>, Vec<(String, Json)>);

/// The index of runs under the roots (`index.Index`).
pub struct Index {
    /// The roots, real paths, in order (a run id's number is its root's place).
    pub roots: Vec<PathBuf>,
    cache_dir: Option<PathBuf>,
    /// The runs found by the last walk, by id.
    pub runs: BTreeMap<String, Run>,
    details: HashMap<String, Details>,
    dirty: bool,
}

/// Python's `os.walk` (top-down, not following links to folders) over one
/// root, with the index's pruning: hidden folders and `SKIP_DIRS` are not
/// entered, the others in name order.  Calls `visit(folder, file names)`.
fn walk(folder: &Path, visit: &mut dyn FnMut(&Path, &[String])) {
    let Ok(rd) = std::fs::read_dir(folder) else {
        return;
    };
    let mut dirs: Vec<String> = Vec::new();
    let mut files: Vec<String> = Vec::new();
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        // os.walk's is_dir follows a link, so a link to a folder is listed
        // as a folder - and then not walked into (followlinks=False)
        let is_dir = std::fs::metadata(e.path())
            .map(|m| m.is_dir())
            .unwrap_or(false);
        if is_dir {
            let is_link = e.file_type().map(|t| t.is_symlink()).unwrap_or(false);
            if !is_link && !name.starts_with('.') && !SKIP_DIRS.contains(&name.as_str()) {
                dirs.push(name);
            }
        } else {
            files.push(name);
        }
    }
    visit(folder, &files);
    dirs.sort();
    for d in dirs {
        walk(&folder.join(d), visit);
    }
}

impl Index {
    /// An index over `roots` (made real paths), its details cache read
    /// from `cache_dir` when there is one.
    #[must_use]
    pub fn new(roots: &[PathBuf], cache_dir: Option<PathBuf>) -> Index {
        let mut ix = Index {
            roots: roots.iter().map(|r| real(r)).collect(),
            cache_dir,
            runs: BTreeMap::new(),
            details: HashMap::new(),
            dirty: false,
        };
        ix.load_cache();
        ix
    }

    /// The index made afresh over the same roots and walked again: what a
    /// mutex poisoned by a panicking request holds is not trusted
    /// (`crate::sync`).
    pub(crate) fn reset(&mut self) {
        let roots = std::mem::take(&mut self.roots);
        *self = Index::new(&roots, self.cache_dir.take());
        self.scan();
    }

    /// Walks the roots for runs (`scan`): in each folder a trajectory.npz,
    /// else its scene files; and every container file (rung V.1).  A root
    /// that is a container file is that one run.
    pub fn scan(&mut self) {
        let mut runs = BTreeMap::new();
        for (i, root) in self.roots.iter().enumerate() {
            if root.is_file() {
                if involve_container::is_container(root) {
                    let base = root.parent().map(Path::to_path_buf).unwrap_or_default();
                    let r = container_run(i, root, &base, root.clone());
                    runs.insert(r.id.clone(), r);
                }
                continue;
            }
            if !root.is_dir() {
                continue;
            }
            walk(root, &mut |folder, files| {
                let found: Vec<(PathBuf, Kind)> = if files.iter().any(|f| f == TRAJECTORY) {
                    vec![(folder.join(TRAJECTORY), Kind::Trajectory)]
                } else {
                    scene_files(folder, files)
                        .into_iter()
                        .map(|p| (p, Kind::Scene))
                        .collect()
                };
                for (p, kind) in found {
                    let id = format!("{i}/{}", crate::paths::relpath(&p, root));
                    let folder = p.parent().map(Path::to_path_buf).unwrap_or_default();
                    let r = Run {
                        id,
                        root: root.clone(),
                        path: p,
                        kind,
                        folder,
                        base: root.clone(),
                        container: false,
                    };
                    runs.insert(r.id.clone(), r);
                }
                let mut cs: Vec<&String> = files
                    .iter()
                    .filter(|f| {
                        !f.starts_with('.') && involve_container::is_container(Path::new(f))
                    })
                    .collect();
                cs.sort();
                for f in cs {
                    let r = container_run(i, root, root, folder.join(f));
                    runs.insert(r.id.clone(), r);
                }
            });
        }
        self.runs = runs;
    }

    /// The run with this id (`get`): a rescan first if it is not yet
    /// indexed (a run finished since the last walk).  Malformed ids,
    /// traversal included, are refused before any lookup.  `Ok(None)` is
    /// "no such run".
    ///
    /// # Errors
    ///
    /// A malformed id (traversal included).
    pub fn get(&mut self, rid: &str) -> Result<Option<Run>, Refused> {
        let Some((head, rel)) = rid.split_once('/') else {
            return Err(Refused(format!("bad run id {}", crate::py::str_repr(rid))));
        };
        if head.is_empty() || !head.chars().all(|c| c.is_ascii_digit()) {
            return Err(Refused(format!("bad run id {}", crate::py::str_repr(rid))));
        }
        safe_rel(rel)?;
        if !self.runs.contains_key(rid) {
            self.scan();
        }
        Ok(self.runs.get(rid).cloned())
    }

    /// A run's details (`details`), from the cache when its files have
    /// not changed.
    #[expect(
        clippy::cast_possible_wrap,
        reason = "counts and indices written into an event or a reply: far below i64::MAX"
    )]
    fn details(&mut self, run: &Run) -> Result<Vec<(String, Json)>, String> {
        if run.container {
            return self.container_details(run);
        }
        let ev = run.folder.join("events.csv");
        let mut s: Vec<i128> = sig(&run.path)
            .map_err(|e| format!("FileNotFoundError: {e}"))?
            .to_vec();
        let has_events = ev.exists();
        s.extend(if has_events {
            sig(&ev).map(|x| x.to_vec()).unwrap_or(vec![0, 0])
        } else {
            vec![0, 0]
        });
        let key = text(&run.path);
        if let Some((cs, d)) = self.details.get(&key)
            && *cs == s
        {
            return Ok(d.clone());
        }
        let mut d = match run.kind {
            Kind::Trajectory => self.trajectory_details(run)?,
            Kind::Scene => scene_details(&run.path, Opened::Checked)?,
        };
        d.push(("has_events".into(), Json::Bool(has_events)));
        d.push((
            "events".into(),
            Json::Int(if has_events {
                count_rows(&ev) as i64
            } else {
                0
            }),
        ));
        self.details.insert(key, (s, d.clone()));
        self.dirty = true;
        Ok(d)
    }

    /// A container's details (rung V.1), as a folder's are made: the
    /// trajectory's head and the scene's light details read from its
    /// members, the events counted in its events.csv; cached on the
    /// container's size and mtime (its members cannot change apart).
    #[expect(
        clippy::cast_possible_wrap,
        reason = "counts and indices written into an event or a reply: far below i64::MAX"
    )]
    fn container_details(&mut self, run: &Run) -> Result<Vec<(String, Json)>, String> {
        let mut s: Vec<i128> = sig(&run.path)
            .map_err(|e| format!("FileNotFoundError: {e}"))?
            .to_vec();
        s.extend([0, 0]);
        let key = text(&run.path);
        if let Some((cs, d)) = self.details.get(&key)
            && *cs == s
        {
            return Ok(d.clone());
        }
        let c = involve_container::Container::open(&run.path)
            .map_err(|e| format!("ContainerError: {e}"))?;
        let read = |n: &str| c.read(n).map_err(|e| format!("ContainerError: {e}"));
        let scene = run.unpacked_scene();
        // a scene alone is checked as opening it checks it; a run's scene
        // is read for its duration only, as before
        let opened = if run.kind == Kind::Scene {
            Opened::Checked
        } else {
            Opened::Light
        };
        let sd = scene_details_of(&read(involve_container::SCENE)?, &scene, opened)?;
        let mut d = if run.kind == Kind::Trajectory {
            let label = PathBuf::from(c.label(TRAJECTORY));
            let (meta, t) =
                crate::traj::read_head_bytes(std::sync::Arc::new(read(TRAJECTORY)?), &label)
                    .map_err(|TrajectoryError(e)| format!("TrajectoryError: {e}"))?;
            let f = |x: Option<&f64>| x.map_or(Json::Null, |v| Json::Float(*v));
            let dur = sd
                .into_iter()
                .find(|(k, _)| k == "scenario_duration")
                .map_or(Json::Null, |(_, v)| v);
            vec![
                ("scene".into(), Json::Str(text(&scene))),
                ("bodies".into(), Json::Int(list_len(&meta, "bodies") as i64)),
                ("cables".into(), Json::Int(list_len(&meta, "cables") as i64)),
                ("frames".into(), Json::Int(t.len() as i64)),
                ("t0".into(), f(t.first())),
                ("t1".into(), f(t.last())),
                (
                    "duration".into(),
                    Json::Float(if t.is_empty() {
                        0.0
                    } else {
                        t[t.len() - 1] - t[0]
                    }),
                ),
                (
                    "output_rate".into(),
                    meta.get("output_rate").cloned().unwrap_or(Json::Null),
                ),
                ("scenario_duration".into(), dur),
            ]
        } else {
            sd
        };
        let has_events = c.has("events.csv");
        let events = if has_events {
            count_rows_of(&read("events.csv")?)
        } else {
            0
        };
        d.push(("has_events".into(), Json::Bool(has_events)));
        d.push(("events".into(), Json::Int(events as i64)));
        self.details.insert(key, (s, d.clone()));
        self.dirty = true;
        Ok(d)
    }

    #[expect(
        clippy::cast_possible_wrap,
        reason = "counts and indices written into an event or a reply: far below i64::MAX"
    )]
    fn trajectory_details(&self, run: &Run) -> Result<Vec<(String, Json)>, String> {
        let (meta, t) =
            read_head(&run.path).map_err(|TrajectoryError(e)| format!("TrajectoryError: {e}"))?;
        let scene = scene_of(&self.roots, run, Some(&meta))
            .map_err(|TrajectoryError(e)| format!("TrajectoryError: {e}"))?;
        let f = |x: Option<&f64>| x.map_or(Json::Null, |v| Json::Float(*v));
        let mut d = vec![
            (
                "scene".into(),
                scene.as_ref().map_or(Json::Null, |p| Json::Str(text(p))),
            ),
            ("bodies".into(), Json::Int(list_len(&meta, "bodies") as i64)),
            ("cables".into(), Json::Int(list_len(&meta, "cables") as i64)),
            ("frames".into(), Json::Int(t.len() as i64)),
            ("t0".into(), f(t.first())),
            ("t1".into(), f(t.last())),
            (
                "duration".into(),
                Json::Float(if t.is_empty() {
                    0.0
                } else {
                    t[t.len() - 1] - t[0]
                }),
            ),
            (
                "output_rate".into(),
                meta.get("output_rate").cloned().unwrap_or(Json::Null),
            ),
        ];
        if let Some(sc) = scene {
            let sd = scene_details(&sc, Opened::Light)?;
            let dur = sd
                .into_iter()
                .find(|(k, _)| k == "scenario_duration")
                .map_or(Json::Null, |(_, v)| v);
            d.push(("scenario_duration".into(), dur));
        }
        Ok(d)
    }

    /// Every run with its details (`listing`), sorted by id; a broken file is
    /// listed with `error`.
    pub fn listing(&mut self) -> Vec<Json> {
        self.scan();
        let runs: Vec<Run> = self.runs.values().cloned().collect();
        let mut out = Vec::with_capacity(runs.len());
        for r in runs {
            let mut e: Vec<(String, Json)> = vec![
                ("id".into(), Json::Str(r.id.clone())),
                ("name".into(), Json::Str(r.name())),
                ("kind".into(), Json::Str(r.kind.name().into())),
                ("root".into(), Json::Str(text(&r.root))),
                ("path".into(), Json::Str(r.rel())),
            ];
            match self.details(&r) {
                Ok(d) => e.extend(d),
                Err(msg) => e.push(("error".into(), Json::Str(msg))),
            }
            // every listed scene is under a root: shown under its run's
            // (the container's own folder for a root that is a container)
            if let Some((_, Json::Str(s))) = e.iter_mut().find(|(k, _)| k == "scene")
                && !s.is_empty()
            {
                *s = crate::paths::relpath(Path::new(s.as_str()), &r.base);
            }
            out.push(Json::Object(e));
        }
        self.save_cache();
        out
    }

    fn cache_path(&self) -> Option<PathBuf> {
        self.cache_dir.as_ref().map(|d| d.join(INDEX_FILE))
    }

    fn load_cache(&mut self) {
        let Some(p) = self.cache_path() else { return };
        let Ok(txt) = std::fs::read_to_string(&p) else {
            return;
        };
        let Ok(c) = loads(&txt) else { return };
        if c.get("version") != Some(&Json::Int(INDEX_VERSION)) {
            return;
        }
        let Some(Json::Object(runs)) = c.get("runs") else {
            return;
        };
        for (k, v) in runs {
            let s: Option<Vec<i128>> = match v.get("sig") {
                Some(Json::Array(a)) => a
                    .iter()
                    .map(|x| match x {
                        Json::Int(i) => Some(i128::from(*i)),
                        Json::BigInt(s) => s.parse().ok(),
                        _ => None,
                    })
                    .collect(),
                _ => None,
            };
            if let (Some(s), Some(Json::Object(d))) = (s, v.get("d")) {
                self.details.insert(k.clone(), (s, d.clone()));
            }
        }
    }

    fn save_cache(&mut self) {
        let Some(p) = self.cache_path() else { return };
        if !self.dirty {
            return;
        }
        let mut keys: Vec<&String> = self.details.keys().collect();
        keys.sort();
        let runs: Vec<(String, Json)> = keys
            .into_iter()
            .map(|k| {
                let (s, d) = &self.details[k];
                let sig = s
                    .iter()
                    .map(|&x| i64::try_from(x).map_or(Json::BigInt(x.to_string()), Json::Int))
                    .collect();
                (
                    k.clone(),
                    Json::Object(vec![
                        ("sig".into(), Json::Array(sig)),
                        ("d".into(), Json::Object(d.clone())),
                    ]),
                )
            })
            .collect();
        let doc = Json::Object(vec![
            ("version".into(), Json::Int(INDEX_VERSION)),
            ("runs".into(), Json::Object(runs)),
        ]);
        if let Some(dir) = &self.cache_dir {
            let _ = std::fs::create_dir_all(dir);
        }

        let tmp = p.with_extension(format!("{}.tmp", std::process::id()));
        if std::fs::write(&tmp, dumps(&doc, &DumpOptions::compact())).is_ok() {
            let _ = std::fs::rename(&tmp, &p);
        }
        self.dirty = false;
    }
}

/// A container's run (rung V.1): the file `path`, found under root `i`,
/// its id and name relative to `base`; a trajectory run when the
/// container holds a trajectory, else a scene (an `.iscene`, or an `.isim`
/// of a refusal).  Only the zip's directory is read; a file that is not one
/// is listed by its extension and refused when its details are read.
fn container_run(i: usize, root: &Path, base: &Path, path: PathBuf) -> Run {
    let has_traj = match involve_container::member_names(&path) {
        Ok(names) => names.iter().any(|n| n == TRAJECTORY),
        Err(_) => involve_container::Format::of_path(&path) == Some(involve_container::Format::Sim),
    };
    let kind = if has_traj {
        Kind::Trajectory
    } else {
        Kind::Scene
    };
    let id = format!("{i}/{}", crate::paths::relpath(&path, base));
    let folder = path.parent().map(Path::to_path_buf).unwrap_or_default();
    Run {
        id,
        root: root.to_path_buf(),
        path,
        kind,
        folder,
        base: base.to_path_buf(),
        container: true,
    }
}

/// How a scene's details are read.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Opened {
    /// The JSON alone: a trajectory run's scene, for its duration.
    Light,
    /// The JSON, then the scene reader and the input rules, as opening it
    /// reads it (`Scene::load_valid`, a container's `scene()`): a scene
    /// alone that opening would refuse is listed with the refusal as its
    /// `error`, and the tree greys it with the reason (rung M.6, walk 3's
    /// finding 2: the stranger's `typo3.json`, refused by `check`, was
    /// listed as "a scene alone, 2 bodies, 1 cable" and failed only once
    /// opened).  Every scene of the reference set's V runs reads, so no
    /// frozen listing moves.
    Checked,
}

/// A scene's details from its JSON (`_scene_details`): its path, counts
/// and the scenario's duration as written.
fn scene_details(path: &Path, opened: Opened) -> Result<Vec<(String, Json)>, String> {
    let raw = std::fs::read(path).map_err(|e| format!("OSError: {e}"))?;
    scene_details_of(&raw, path, opened)
}

/// [`scene_details`] of a scene's bytes, `path` the scene's (for a
/// container's, where it would be unpacked).
#[expect(
    clippy::cast_possible_wrap,
    reason = "counts and indices written into an event or a reply: far below i64::MAX"
)]
fn scene_details_of(
    raw: &[u8],
    path: &Path,
    opened: Opened,
) -> Result<Vec<(String, Json)>, String> {
    let txt = String::from_utf8(raw.to_vec()).map_err(|e| format!("JSONDecodeError: {e}"))?;
    let d = loads(&txt).map_err(|e| format!("JSONDecodeError: {e}"))?;
    if opened == Opened::Checked {
        // the field and what it holds, not the file: the tree's item is the
        // file, and its tooltip names it
        involve_scene::Scene::from_json(&d, Some(path.to_path_buf()))
            .and_then(|s| s.validate())
            .map_err(|e| format!("SceneError: {e}"))?;
    }
    let dur = match d.get("scenario") {
        Some(sc) => sc.get("duration").cloned().unwrap_or(Json::Null),
        None => Json::Null,
    };
    // a tendon scene's cords are `tendons.cables` (rung N.4, fault 1: the
    // top-level list, which such a scene leaves empty, was counted, and
    // the listing said "0 cables"); read from the JSON as the rest of the
    // listing is, so listing a root stays light.  A trajectory's count is
    // its meta's, which already lists the cords: no run's entry moves.
    let tendon = d
        .get("solver")
        .and_then(|s| s.get("mode"))
        .and_then(Json::as_str)
        == Some("tendon");
    // a scene of version 19 (rung AN.6) holds its cords at the top level
    let cables = match d.get("tendons") {
        _ if involve_scene::migrate::is_current(&d) => list_len(&d, "cords"),
        Some(td) if tendon => list_len(td, "cables"),
        _ => list_len(&d, "cables"),
    };
    Ok(vec![
        ("scene".into(), Json::Str(text(path))),
        ("bodies".into(), Json::Int(list_len(&d, "bodies") as i64)),
        ("cables".into(), Json::Int(cables as i64)),
        ("frames".into(), Json::Int(0)),
        ("duration".into(), Json::Null),
        ("scenario_duration".into(), dur),
    ])
}

/// The data rows of a CSV file: its non-blank lines less the header
/// (`_count_rows`).
fn count_rows(p: &Path) -> usize {
    let Ok(b) = std::fs::read(p) else { return 0 };
    count_rows_of(&b)
}

/// [`count_rows`] of a CSV's bytes.
fn count_rows_of(b: &[u8]) -> usize {
    let lines = b
        .split_inclusive(|&c| c == b'\n')
        .filter(|l| l.iter().any(|c| !c.is_ascii_whitespace() && *c != 0x0b))
        .count();
    lines.saturating_sub(1)
}

/// The scene file a run shows (`Index.scene_of`): itself (scene-only), else
/// the scene the trajectory's meta names (absolute, or relative to the run
/// folder), else a scene file beside the trajectory with that name, else
/// the only scene file beside it.  None if none of those exists under a
/// root (a scene elsewhere is not read: its meshes could not be served).
/// The meta is read when not given, and a trajectory this reader refuses
/// is the error.
///
/// # Errors
///
/// The trajectory's head cannot be read.
#[expect(
    clippy::similar_names,
    reason = "named (the scene the meta names) beside names (the files in the folder)"
)]
pub fn scene_of(
    roots: &[PathBuf],
    run: &Run,
    meta: Option<&Json>,
) -> Result<Option<PathBuf>, TrajectoryError> {
    if run.kind == Kind::Scene {
        return Ok(Some(run.path.clone()));
    }
    let owned;
    let meta = if let Some(m) = meta {
        m
    } else {
        owned = read_head(&run.path)?.0;
        &owned
    };
    let named = match meta.get("scene") {
        Some(Json::Str(s)) => s.clone(),
        _ => String::new(),
    };
    let mut cands: Vec<PathBuf> = Vec::new();
    if !named.is_empty() {
        let np = Path::new(&named);
        cands.push(if np.is_absolute() {
            np.to_path_buf()
        } else {
            run.folder.join(np)
        });
        // os.path.basename: the text after the last '/' (empty for a name
        // ending in one: the folder itself, never a file)
        let base = named.rsplit('/').next().unwrap_or("");
        cands.push(if base.is_empty() {
            run.folder.clone()
        } else {
            run.folder.join(base)
        });
    }
    let names: Vec<String> = std::fs::read_dir(&run.folder)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    let beside = scene_files(&run.folder, &names);
    if beside.len() == 1 {
        cands.push(beside[0].clone());
    }
    Ok(cands
        .into_iter()
        .find(|c| c.is_file() && under(c, roots).is_some() && is_scene_file(c)))
}
