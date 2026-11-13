//! What the fuzz targets share (rung V.3): where the smoke subset is, a
//! scratch folder per process, the viewer's state over a fixed root, and
//! the structure-aware mutation of a scene document.
//!
//! A target fails by panicking (libFuzzer's panic hook aborts the process
//! and saves the input), so the assertions here are the targets' checks,
//! not error handling: a property that does not hold is the crash being
//! looked for.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use arbitrary::Arbitrary;
use involve_scene::json::{self, DumpOptions, Json};

/// The committed smoke subset (`tests/smoke/`): the seed scenes and runs.
#[must_use]
pub fn smoke() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/smoke")
}

/// A scratch folder for this process (under the system's temporary
/// folder, named by the target and the process), made on first use.
///
/// # Panics
///
/// The folder cannot be made: the target cannot run.
#[must_use]
pub fn scratch(target: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("involve-fuzz-{target}-{}", std::process::id()));
    #[expect(
        clippy::expect_used,
        reason = "a fuzz target that cannot make its scratch folder cannot run: stop at once"
    )]
    std::fs::create_dir_all(&d).expect("the fuzz target's scratch folder");
    d
}

/// The seed scenes for [`Mutation`]s: (the scene file, its document), the
/// tendon scenes of the smoke subset whose meshes are beside them, and
/// (rung M.4b) `tests/chain/two_link.json`, a two-link arm on serial
/// joints: its `parent` replaced by a name, null, another type or removed,
/// and its chain's numbers edited, reach the reader's chain rules and the
/// solver's chain.
#[must_use]
pub fn seeds() -> &'static [(PathBuf, Json)] {
    static SEEDS: OnceLock<Vec<(PathBuf, Json)>> = OnceLock::new();
    SEEDS.get_or_init(|| {
        let mut out = Vec::new();
        for run in [
            "T1/stop",
            "T1/faults",
            "T1/hang_down",
            "T1/capstan_180_mu0.3_x1.01",
            // not T1/drum_p1.2mm: its 244 KB drive table is most of a
            // mutation's time; r4_broken has the drum nodes
            "T2/r4_broken",
        ] {
            let f = smoke().join(run).join("scene.json");
            let Ok(text) = std::fs::read_to_string(&f) else {
                continue;
            };
            if let Ok(doc) = json::loads(&text) {
                out.push((f, doc));
            }
        }
        let f = smoke().join("../chain/two_link.json");
        if let Ok(Ok(doc)) = std::fs::read_to_string(&f).map(|t| json::loads(&t)) {
            out.push((f, doc));
        }
        out
    })
}

/// One step of a path into a document.
#[derive(Clone, Debug)]
enum Step {
    Key(String),
    Item(usize),
}

/// Every value's path in `v`, in document order (the root first).
fn paths(v: &Json, at: &mut Vec<Step>, out: &mut Vec<Vec<Step>>) {
    out.push(at.clone());
    match v {
        Json::Object(kv) => {
            for (k, x) in kv {
                at.push(Step::Key(k.clone()));
                paths(x, at, out);
                at.pop();
            }
        }
        Json::Array(a) => {
            for (i, x) in a.iter().enumerate() {
                at.push(Step::Item(i));
                paths(x, at, out);
                at.pop();
            }
        }
        _ => {}
    }
}

/// The value at `path`, if it is still there.
fn at_mut<'a>(v: &'a mut Json, path: &[Step]) -> Option<&'a mut Json> {
    let mut v = v;
    for s in path {
        v = match (v, s) {
            (Json::Object(kv), Step::Key(k)) => &mut kv.iter_mut().find(|(x, _)| x == k)?.1,
            (Json::Array(a), Step::Item(i)) => a.get_mut(*i)?,
            _ => return None,
        };
    }
    Some(v)
}

/// The numbers a scene's reader and its rules must tell apart: the
/// non-finite, the signed zeros, the edges of a double and of each bound.
const SPECIAL: &[f64] = &[
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    -1.0,
    1.0,
    0.5,
    2.0,
    1e-300,
    -1e-300,
    1e300,
    1e308,
    -1e308,
    f64::MAX,
    f64::MIN_POSITIVE,
    5e-324,
    1e-30,
    1e30,
    1e-9,
    1e-7,
    1e-6,
    1e3,
    1e4,
    1e6,
    1e9,
    3600.0,
    4_294_967_296.0,
    9.0e15,
    -9.0e15,
];

/// What one edit puts in place of a value.
#[derive(Arbitrary, Debug)]
pub enum Value {
    /// One of [`SPECIAL`].
    Special(u8),
    /// Any double.
    Float(f64),
    /// Any integer.
    Int(i64),
    /// An integer past i64 (a Python int), as digits.
    Big(u8),
    /// A string.
    Str(String),
    /// The name of a body of the scene, or of none.
    Name(u8),
    /// null.
    Null,
    /// A boolean.
    Bool(bool),
    /// The value removed from its object or list.
    Remove,
    /// The value repeated in its list (a duplicate name, a second joint).
    Duplicate,
    /// An empty list or object of the value's kind.
    Empty,
}

/// One edit: the value at the `at`-th path (modulo their count) replaced.
#[derive(Arbitrary, Debug)]
pub struct Edit {
    /// Which value, in document order.
    pub at: u32,
    /// What it becomes.
    pub value: Value,
}

/// A structure-aware input: a seed scene with a few edits, so that most
/// inputs are a valid scene but for the edit (rung V.3's "mostly-valid
/// scenes with one mutation").
#[derive(Arbitrary, Debug)]
pub struct Mutation {
    /// Which seed ([`seeds`], modulo their count).
    pub seed: u8,
    /// One to a few edits (more are ignored).
    pub edits: Vec<Edit>,
    /// Whether a scene the rules take is also run for a few steps.
    pub run: bool,
}

impl Mutation {
    /// The edited document's text (as Python's json writes it, NaN and
    /// Infinity as words) and the seed's file, or None without seeds.
    #[must_use]
    pub fn apply(&self) -> Option<(String, PathBuf)> {
        let seeds = seeds();
        if seeds.is_empty() {
            return None;
        }
        let (file, doc) = &seeds[usize::from(self.seed) % seeds.len()];
        let mut doc = doc.clone();
        let names: Vec<String> = match doc.get("bodies") {
            Some(Json::Array(b)) => b
                .iter()
                .filter_map(|b| b.get("name").and_then(Json::as_str).map(str::to_string))
                .collect(),
            _ => Vec::new(),
        };
        for e in self.edits.iter().take(3) {
            let mut all = Vec::new();
            paths(&doc, &mut Vec::new(), &mut all);
            let path = &all[e.at as usize % all.len()];
            edit(&mut doc, path, &e.value, &names);
        }
        Some((json::dumps(&doc, &DumpOptions::scene()), file.clone()))
    }
}

/// Applies one edit at `path`.
fn edit(doc: &mut Json, path: &[Step], value: &Value, names: &[String]) {
    let new = match value {
        Value::Special(i) => Json::Float(SPECIAL[usize::from(*i) % SPECIAL.len()]),
        Value::Float(x) => Json::Float(*x),
        Value::Int(i) => Json::Int(*i),
        Value::Big(n) => Json::BigInt(format!("1{}", "0".repeat(19 + usize::from(*n) * 2))),
        Value::Str(s) => Json::Str(s.clone()),
        Value::Name(i) => {
            let i = usize::from(*i);
            if i < names.len() {
                Json::Str(names[i].clone())
            } else {
                Json::Str(format!("no-body-{i}"))
            }
        }
        Value::Null => Json::Null,
        Value::Bool(b) => Json::Bool(*b),
        Value::Remove | Value::Duplicate => {
            let Some((last, parent)) = path.split_last() else {
                return;
            };
            let Some(p) = at_mut(doc, parent) else {
                return;
            };
            match (p, last) {
                (Json::Object(kv), Step::Key(k)) if matches!(value, Value::Remove) => {
                    kv.retain(|(x, _)| x != k);
                }
                (Json::Array(a), Step::Item(i)) if *i < a.len() => {
                    if matches!(value, Value::Remove) {
                        a.remove(*i);
                    } else {
                        let c = a[*i].clone();
                        a.insert(*i + 1, c);
                    }
                }
                _ => {}
            }
            return;
        }
        Value::Empty => match at_mut(doc, path) {
            Some(Json::Array(_)) => Json::Array(Vec::new()),
            Some(Json::Object(_)) => Json::Object(Vec::new()),
            _ => Json::Str(String::new()),
        },
    };
    if let Some(v) = at_mut(doc, path) {
        *v = new;
    }
}

/// A root made once a process for the viewer's targets: the smoke
/// subset's T1 runs (their small meshes: a decimation of r4's 2.7 MB drum
/// takes seconds, which is V.5's per-request time bound, not a reader's
/// fault), and `.isim` / `.iscene` files packed from two of them.
#[must_use]
pub fn app_root() -> &'static Path {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    ROOT.get_or_init(|| {
        let root = scratch("app").join("root");
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::create_dir_all(&root);
        for run in ["stop", "faults", "hang_down", "capstan_180_mu0.3_x1.01"] {
            let src = smoke().join("T1").join(run);
            let dst = root.join(run);
            let _ = std::fs::create_dir_all(&dst);
            if let Ok(rd) = std::fs::read_dir(&src) {
                for e in rd.flatten() {
                    let _ = std::fs::copy(e.path(), dst.join(e.file_name()));
                }
            }
        }
        for (run, file) in [("stop", "stop.isim"), ("faults", "faults.iscene")] {
            let _ = involve_container::pack(&root.join(run), &root.join(file), None);
        }
        root
    })
}

/// The viewer's state over [`app_root`], with the run ids its listing
/// gives.
#[must_use]
pub fn app() -> &'static (involve_viewer::app::App, Vec<String>) {
    static APP: OnceLock<(involve_viewer::app::App, Vec<String>)> = OnceLock::new();
    APP.get_or_init(|| {
        let root = app_root().to_path_buf();
        let app = involve_viewer::app::App::new(std::slice::from_ref(&root), None);
        let listing = app.handle("GET", "/api/runs", "");
        let mut ids = Vec::new();
        if let Ok(text) = std::str::from_utf8(&listing.body)
            && let Ok(doc) = json::loads(text)
            && let Some(Json::Array(runs)) = doc.get("runs")
        {
            for r in runs {
                if let Some(id) = r.get("id").and_then(Json::as_str) {
                    ids.push(id.to_string());
                }
            }
        }
        (app, ids)
    })
}
