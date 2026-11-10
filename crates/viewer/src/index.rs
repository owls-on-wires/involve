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
const INDEX_VERSION: i64 = 1;

/// Whether `path` is a scene file (`is_scene_file`).
pub fn is_scene_file(path: &Path) -> bool {
    use std::io::Read;
    let Ok(f) = std::fs::File::open(path) else { return false };
    let mut head = Vec::with_capacity(SCENE_PEEK);
    if f.take(SCENE_PEEK as u64).read_to_end(&mut head).is_err() {
        return false;
    }
    head.windows(SCENE_KEY.len()).any(|w| w == SCENE_KEY)
}

/// The scene files among a folder's file names, sorted (`scene_files`).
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
    /// The trajectory or scene file.
    pub path: PathBuf,
    /// Which.
    pub kind: Kind,
    /// The folder holding it.
    pub folder: PathBuf,
}

impl Run {
    /// The file's path under the root.
    pub fn rel(&self) -> String {
        crate::paths::relpath(&self.path, &self.root)
    }

    /// Its name in the listing: the folder under the root, and for a scene
    /// not named scene.json, `folder:stem`.
    pub fn name(&self) -> String {
        let rel_folder = crate::paths::relpath(&self.folder, &self.root);
        let base = self.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if self.kind == Kind::Scene && base != "scene.json" {
            return format!("{rel_folder}:{}", &base[..base.len() - 5]);
        }
        rel_folder
    }
}

fn sig(p: &Path) -> std::io::Result<[i128; 2]> {
    let m = std::fs::metadata(p)?;
    Ok([m.len() as i128, crate::meshes::mtime_ns(&m)])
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
/// root, with the index's pruning: hidden folders and SKIP_DIRS are not
/// entered, the others in name order.  Calls `visit(folder, file names)`.
fn walk(folder: &Path, visit: &mut dyn FnMut(&Path, &[String])) {
    let Ok(rd) = std::fs::read_dir(folder) else { return };
    let mut dirs: Vec<String> = Vec::new();
    let mut files: Vec<String> = Vec::new();
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        // os.walk's is_dir follows a link, so a link to a folder is listed
        // as a folder - and then not walked into (followlinks=False)
        let is_dir = std::fs::metadata(e.path()).map(|m| m.is_dir()).unwrap_or(false);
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

    /// Walks the roots for runs (`scan`).
    pub fn scan(&mut self) {
        let mut runs = BTreeMap::new();
        for (i, root) in self.roots.iter().enumerate() {
            if !root.is_dir() {
                continue;
            }
            walk(root, &mut |folder, files| {
                let found: Vec<(PathBuf, Kind)> = if files.iter().any(|f| f == TRAJECTORY) {
                    vec![(folder.join(TRAJECTORY), Kind::Trajectory)]
                } else {
                    scene_files(folder, files).into_iter().map(|p| (p, Kind::Scene)).collect()
                };
                for (p, kind) in found {
                    let id = format!("{i}/{}", crate::paths::relpath(&p, root));
                    let folder = p.parent().map(Path::to_path_buf).unwrap_or_default();
                    runs.insert(id.clone(), Run { id, root: root.clone(), path: p, kind, folder });
                }
            });
        }
        self.runs = runs;
    }

    /// The run with this id (`get`): a rescan first if it is not yet
    /// indexed (a run finished since the last walk).  Malformed ids,
    /// traversal included, are refused before any lookup.  `Ok(None)` is
    /// "no such run".
    pub fn get(&mut self, rid: &str) -> Result<Option<Run>, Refused> {
        let (head, rel) = match rid.split_once('/') {
            Some((h, r)) => (h, r),
            None => return Err(Refused(format!("bad run id {}", crate::py::str_repr(rid)))),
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
    fn details(&mut self, run: &Run) -> Result<Vec<(String, Json)>, String> {
        let ev = run.folder.join("events.csv");
        let mut s: Vec<i128> = sig(&run.path).map_err(|e| format!("FileNotFoundError: {e}"))?.to_vec();
        let has_events = ev.exists();
        s.extend(if has_events { sig(&ev).map(|x| x.to_vec()).unwrap_or(vec![0, 0]) } else { vec![0, 0] });
        let key = text(&run.path);
        if let Some((cs, d)) = self.details.get(&key)
            && *cs == s
        {
            return Ok(d.clone());
        }
        let mut d = match run.kind {
            Kind::Trajectory => self.trajectory_details(run)?,
            Kind::Scene => scene_details(&run.path)?,
        };
        d.push(("has_events".into(), Json::Bool(has_events)));
        d.push(("events".into(), Json::Int(if has_events { count_rows(&ev) as i64 } else { 0 })));
        self.details.insert(key, (s, d.clone()));
        self.dirty = true;
        Ok(d)
    }

    fn trajectory_details(&self, run: &Run) -> Result<Vec<(String, Json)>, String> {
        let (meta, t) = read_head(&run.path).map_err(|TrajectoryError(e)| format!("TrajectoryError: {e}"))?;
        let scene =
            scene_of(&self.roots, run, Some(&meta)).map_err(|TrajectoryError(e)| format!("TrajectoryError: {e}"))?;
        let f = |x: Option<&f64>| x.map_or(Json::Null, |v| Json::Float(*v));
        let mut d = vec![
            ("scene".into(), scene.as_ref().map_or(Json::Null, |p| Json::Str(text(p)))),
            ("bodies".into(), Json::Int(list_len(&meta, "bodies") as i64)),
            ("cables".into(), Json::Int(list_len(&meta, "cables") as i64)),
            ("frames".into(), Json::Int(t.len() as i64)),
            ("t0".into(), f(t.first())),
            ("t1".into(), f(t.last())),
            ("duration".into(), Json::Float(if t.is_empty() { 0.0 } else { t[t.len() - 1] - t[0] })),
            ("output_rate".into(), meta.get("output_rate").cloned().unwrap_or(Json::Null)),
        ];
        if let Some(sc) = scene {
            let sd = scene_details(&sc)?;
            let dur = sd.into_iter().find(|(k, _)| k == "scenario_duration").map(|(_, v)| v).unwrap_or(Json::Null);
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
        let Ok(txt) = std::fs::read_to_string(&p) else { return };
        let Ok(c) = loads(&txt) else { return };
        if c.get("version") != Some(&Json::Int(INDEX_VERSION)) {
            return;
        }
        let Some(Json::Object(runs)) = c.get("runs") else { return };
        for (k, v) in runs {
            let s: Option<Vec<i128>> = match v.get("sig") {
                Some(Json::Array(a)) => a
                    .iter()
                    .map(|x| match x {
                        Json::Int(i) => Some(*i as i128),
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
                let sig = s.iter().map(|&x| i64::try_from(x).map_or(Json::BigInt(x.to_string()), Json::Int)).collect();
                (k.clone(), Json::Object(vec![("sig".into(), Json::Array(sig)), ("d".into(), Json::Object(d.clone()))]))
            })
            .collect();
        let doc = Json::Object(vec![("version".into(), Json::Int(INDEX_VERSION)), ("runs".into(), Json::Object(runs))]);
        let _ = std::fs::create_dir_all(self.cache_dir.as_ref().expect("a cache folder"));
        let tmp = p.with_extension(format!("{}.tmp", std::process::id()));
        if std::fs::write(&tmp, dumps(&doc, &DumpOptions::compact())).is_ok() {
            let _ = std::fs::rename(&tmp, &p);
        }
        self.dirty = false;
    }
}

/// A scene's light details from its JSON alone (`_scene_details`): its
/// path, counts and the scenario's duration as written.
fn scene_details(path: &Path) -> Result<Vec<(String, Json)>, String> {
    let raw = std::fs::read(path).map_err(|e| format!("OSError: {e}"))?;
    let txt = String::from_utf8(raw).map_err(|e| format!("JSONDecodeError: {e}"))?;
    let d = loads(&txt).map_err(|e| format!("JSONDecodeError: {e}"))?;
    let dur = match d.get("scenario") {
        Some(sc) => sc.get("duration").cloned().unwrap_or(Json::Null),
        None => Json::Null,
    };
    Ok(vec![
        ("scene".into(), Json::Str(text(path))),
        ("bodies".into(), Json::Int(list_len(&d, "bodies") as i64)),
        ("cables".into(), Json::Int(list_len(&d, "cables") as i64)),
        ("frames".into(), Json::Int(0)),
        ("duration".into(), Json::Null),
        ("scenario_duration".into(), dur),
    ])
}

/// The data rows of a CSV file: its non-blank lines less the header
/// (`_count_rows`).
fn count_rows(p: &Path) -> usize {
    let Ok(b) = std::fs::read(p) else { return 0 };
    let lines =
        b.split_inclusive(|&c| c == b'\n').filter(|l| l.iter().any(|c| !c.is_ascii_whitespace() && *c != 0x0b)).count();
    lines.saturating_sub(1)
}

/// The scene file a run shows (`Index.scene_of`): itself (scene-only), else
/// the scene the trajectory's meta names (absolute, or relative to the run
/// folder), else a scene file beside the trajectory with that name, else
/// the only scene file beside it.  None if none of those exists under a
/// root (a scene elsewhere is not read: its meshes could not be served).
/// The meta is read when not given, and a trajectory this reader refuses
/// is the error.
pub fn scene_of(roots: &[PathBuf], run: &Run, meta: Option<&Json>) -> Result<Option<PathBuf>, TrajectoryError> {
    if run.kind == Kind::Scene {
        return Ok(Some(run.path.clone()));
    }
    let owned;
    let meta = match meta {
        Some(m) => m,
        None => {
            owned = read_head(&run.path)?.0;
            &owned
        }
    };
    let named = match meta.get("scene") {
        Some(Json::Str(s)) => s.clone(),
        _ => String::new(),
    };
    let mut cands: Vec<PathBuf> = Vec::new();
    if !named.is_empty() {
        let np = Path::new(&named);
        cands.push(if np.is_absolute() { np.to_path_buf() } else { run.folder.join(np) });
        // os.path.basename: the text after the last '/' (empty for a name
        // ending in one: the folder itself, never a file)
        let base = named.rsplit('/').next().unwrap_or("");
        cands.push(if base.is_empty() { run.folder.clone() } else { run.folder.join(base) });
    }
    let names: Vec<String> = std::fs::read_dir(&run.folder)
        .map(|rd| rd.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect())
        .unwrap_or_default();
    let beside = scene_files(&run.folder, &names);
    if beside.len() == 1 {
        cands.push(beside[0].clone());
    }
    Ok(cands.into_iter().find(|c| c.is_file() && under(c, roots).is_some() && is_scene_file(c)))
}
