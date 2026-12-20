//! What the level T and level 5 tests share (rung V.0: the Python ladder's
//! assertions as Rust tests over the binary's outputs): running `involve run`
//! on reference scenes, reading what a run wrote (tendon.npz's arrays and
//! metadata, events.csv, summary.md's counts), the scenes' fields, and the
//! few numerical helpers the Python tests took from NumPy (`polyfit`,
//! `interp`) - written here so each test reads as its Python original.
//!
//! Frames and conventions are the tendon mode's (tendon.npz, format 1):
//! `q` per degree of freedom (a slide's travel along its axis in m, a
//! hinge's angle in rad), `tension` and `length` and `rest` per segment
//! (N, m), `theta` per node (rad), `slide` per inner node and `wound` per
//! drum node (m), `drive` per degree of freedom (N or N m), `stop_gap` /
//! `stop_force` per stop (m, N; a gap positive open), one row per output
//! frame.

#![allow(
    dead_code,
    reason = "each test binary uses its own share of these helpers"
)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

use involve_scene::json::{Json, loads};

/// `tendon.NEWTON_TOL` (`involve_geom::consts::NEWTON_TOL`, the Python
/// engine's constant): a step is accepted at this residual.
pub const NEWTON_TOL: f64 = 1e-8;

/// A matrix of f64, one row a frame (C order, as NumPy's).
#[derive(Clone, Debug)]
pub struct Mat {
    /// Rows (frames).
    pub rows: usize,
    /// Columns.
    pub cols: usize,
    /// Row-major data.
    pub data: Vec<f64>,
}

impl Mat {
    /// Element (i, j).
    pub fn at(&self, i: usize, j: usize) -> f64 {
        self.data[i * self.cols + j]
    }
    /// Column j.
    pub fn col(&self, j: usize) -> Vec<f64> {
        (0..self.rows).map(|i| self.at(i, j)).collect()
    }
    /// Row i.
    pub fn row(&self, i: usize) -> &[f64] {
        &self.data[i * self.cols..(i + 1) * self.cols]
    }
    /// The last row (`a[-1]`).
    pub fn last(&self) -> &[f64] {
        self.row(self.rows - 1)
    }
    /// The largest element over the rows where `mask` holds and the given
    /// columns (`a[mask][:, cols].max()`).
    pub fn max_over(&self, mask: &[bool], cols: &[usize]) -> f64 {
        let mut m = f64::NEG_INFINITY;
        for (i, &k) in mask.iter().enumerate() {
            if k {
                for &j in cols {
                    m = m.max(self.at(i, j));
                }
            }
        }
        assert!(m > f64::NEG_INFINITY, "max of an empty selection");
        m
    }
    /// The largest element (`a.max()`), NaN-propagating as NumPy's.
    pub fn max(&self) -> f64 {
        self.data.iter().copied().fold(f64::NEG_INFINITY, |a, b| {
            if a.is_nan() || b.is_nan() {
                f64::NAN
            } else {
                a.max(b)
            }
        })
    }
    /// (row, column) of the largest element (`np.unravel_index(np.argmax(a))`).
    pub fn argmax(&self) -> (usize, usize) {
        let k = argmax(&self.data);
        (k / self.cols, k % self.cols)
    }
}

/// One event of events.csv: its time, monitor, cable and body (the `where`
/// column: `cable/body`, a cable alone, or a body alone for the joint
/// monitor) and its `key=value` details.
#[derive(Clone, Debug)]
pub struct Event {
    /// s.
    pub t: f64,
    /// The monitor (`kind`).
    pub monitor: String,
    /// The cable, if the event names one.
    pub cable: Option<String>,
    /// The body, if the event names one.
    pub body: Option<String>,
    /// The details, in order.
    pub detail: Vec<(String, String)>,
}

impl Event {
    /// A detail as a number (`inf` reads as infinity, as Python's `float()`).
    pub fn num(&self, k: &str) -> Option<f64> {
        self.detail
            .iter()
            .find(|(a, _)| a == k)
            .and_then(|(_, v)| v.parse().ok())
    }
}

/// What one `involve run` wrote, read back.
pub struct Run {
    /// The run's folder name (the scene's folder).
    pub name: String,
    /// The scene, as JSON.
    pub scene: Json,
    /// tendon.npz's metadata (`dofs`, `segments`, `nodes`, `drums`,
    /// `inner_nodes`, `stops`, `energy`, ...).
    pub meta: Json,
    /// The frames' times (s).
    pub t: Vec<f64>,
    /// tendon.npz's arrays by name.
    pub arrays: BTreeMap<String, Mat>,
    /// events.csv.
    pub events: Vec<Event>,
    /// summary.md's counts: steps, halvings, Newton iterations, frames.
    pub steps: usize,
    /// Step halvings.
    pub halvings: usize,
    /// Newton iterations.
    pub newton: usize,
    /// Output frames.
    pub frames: usize,
    /// summary.md's route checks and their CPU (s).
    pub route_checks: usize,
    /// The route checks' CPU (s).
    pub route_cpu: f64,
    /// The wall time of the process that made it (s; a batch's when run
    /// side by side).
    pub wall: f64,
}

impl Run {
    /// Array `name`.
    pub fn a(&self, name: &str) -> &Mat {
        self.arrays
            .get(name)
            .unwrap_or_else(|| panic!("{}: no array {name}", self.name))
    }
    /// The metadata's list `key` as strings.
    pub fn names(&self, key: &str) -> Vec<String> {
        match self.meta.get(key) {
            Some(Json::Array(a)) => a
                .iter()
                .map(|x| x.as_str().unwrap_or_default().to_string())
                .collect(),
            _ => panic!("{}: meta has no list {key}", self.name),
        }
    }
    /// The index of `name` in the metadata's list `key` (`.index()`).
    pub fn idx(&self, key: &str, name: &str) -> usize {
        self.names(key)
            .iter()
            .position(|n| n == name)
            .unwrap_or_else(|| panic!("{}: {name} not in {key}", self.name))
    }
    /// A degree of freedom's column (`d[a][:, dofs.index(body)]`).
    pub fn dof(&self, array: &str, body: &str) -> Vec<f64> {
        self.a(array).col(self.idx("dofs", body))
    }
    /// The output rate (Hz) of the scene.
    pub fn rate(&self) -> f64 {
        num(path(&self.scene, &["scenario", "output_rate"]))
    }
    /// `np.arange(len(t)) / rate`: the frame times the Python tests built.
    #[expect(
        clippy::cast_precision_loss,
        reason = "a test's counts, indices and rounded values, well inside each type's range"
    )]
    pub fn frame_times(&self) -> Vec<f64> {
        let r = self.rate();
        (0..self.t.len()).map(|i| i as f64 / r).collect()
    }
}

/// The reference set's root, or `None` in the fast tier.
pub fn reference() -> Option<PathBuf> {
    involve_testkit::reference("the physics checks")
}

/// The scene the binary is given for `scene` (rung AN.6, decision 9): the
/// file itself when it says version 19; for a scene of versions 1 to 18 (the
/// reference set's, which is never rewritten), its migration in memory: the
/// legacy reader's scene written as version 19 by `Scene::to_json`, which
/// drops nothing but the particle solver's fields (no run reads them; a stay
/// is kept, so the run's cords are the old run's, index for index), each
/// mesh named by its absolute path, in `<CARGO_TARGET_TMPDIR>/migrated/`
/// under a folder of the scene's own folder's name (a run of several
/// scenes names its outputs by it) and the scene's file name.  The test
/// reads the scene's fields from `scene` itself; only the binary's input
/// is the migrated copy, and nothing is written under `reference/`.
pub fn current(scene: &Path) -> PathBuf {
    let text =
        std::fs::read_to_string(scene).unwrap_or_else(|e| panic!("{}: {e}", scene.display()));
    let d = loads(&text).unwrap_or_else(|e| panic!("{}: {e}", scene.display()));
    if involve_scene::migrate::is_current(&d) || !involve_scene::legacy::reads_version(&d) {
        return scene.to_path_buf();
    }
    let sc = involve_scene::Scene::load(scene).unwrap_or_else(|e| panic!("{e}"));
    let mut doc = loads(&sc.to_json()).expect("the writer writes JSON");
    let dir = involve_scene::absolute(scene.parent().unwrap_or(Path::new(".")));
    if let Json::Object(kv) = &mut doc
        && let Some((_, Json::Array(bodies))) = kv.iter_mut().find(|(k, _)| k == "bodies")
    {
        for b in bodies {
            let Json::Object(bkv) = b else { continue };
            if let Some((_, Json::Str(m))) = bkv.iter_mut().find(|(k, _)| k == "mesh") {
                *m = dir.join(&*m).to_string_lossy().into_owned();
            }
        }
    }
    let key: String = dir
        .to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    let folder = scene.parent().and_then(Path::file_name).unwrap_or_default();
    let out_dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("migrated")
        .join(format!("{key}-{}", std::process::id()))
        .join(folder);
    std::fs::create_dir_all(&out_dir).unwrap_or_else(|e| panic!("{}: {e}", out_dir.display()));
    let out = out_dir.join(scene.file_name().unwrap_or_default());
    // written whole then renamed: two tests may migrate the same scene at once
    let part = out.with_extension(format!("part{:?}", std::thread::current().id()));
    let part = PathBuf::from(
        part.to_string_lossy()
            .chars()
            .filter(|c| !"() ".contains(*c))
            .collect::<String>(),
    );
    let written = involve_scene::json::dumps(&doc, &involve_scene::json::DumpOptions::scene());
    std::fs::write(&part, written).unwrap_or_else(|e| panic!("{}: {e}", part.display()));
    std::fs::rename(&part, &out).unwrap_or_else(|e| panic!("{}: {e}", out.display()));
    out
}

/// A scene's JSON.
pub fn read_json(p: &Path) -> Json {
    let t = std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    loads(&t).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// An empty list: what a version-19 scene's absent list section holds
/// (its writer leaves an empty list out, rung AN.5).
static EMPTY: Json = Json::Array(Vec::new());

/// `v[k0][k1]...`, the keys named in the old layout (`tendons.cables`,
/// `tendons.settings`, `scenario.stops`), which the reference set's scenes
/// keep.  On a scene of version 19 (rung AN.6: the repository's, rewritten by
/// `involve migrate`) the same field is found where version 19 holds it
/// (`cords`, `solver`, `stops`: `involve_scene::migrate::ELEMENTS` and
/// `RISEN`), and a list section the writer left out for being empty reads as
/// an empty list, so a test reads a field by one name in either layout.
pub fn path<'a>(v: &'a Json, keys: &[&str]) -> &'a Json {
    let moved = current_keys(v, keys);
    let keys: &[&str] = &moved;
    let mut x = v;
    for (i, k) in keys.iter().enumerate() {
        x = match x.get(k) {
            Some(y) => y,
            None if i == 0 && involve_scene::migrate::is_current(v) && list_section(k) => &EMPTY,
            None => panic!("no field {k} (of {keys:?})"),
        };
    }
    x
}

/// Whether `k` is one of version 19's list sections.
fn list_section(k: &str) -> bool {
    ["friction", "bodies", "drives", "acknowledged"].contains(&k)
        || involve_scene::migrate::ELEMENTS
            .iter()
            .any(|(new, _)| *new == k)
        || involve_scene::migrate::RISEN.contains(&k)
}

/// The keys of an old-layout path as a version-19 scene `v` holds the field
/// (`tendons.cables` as `cords`, `tendons.<list>` as `<list>`,
/// `tendons.settings` as `solver`, `scenario.<risen>` as `<risen>`); the
/// keys unchanged for any other document.
fn current_keys<'k>(v: &Json, keys: &[&'k str]) -> Vec<&'k str> {
    if !involve_scene::migrate::is_current(v) || keys.len() < 2 {
        return keys.to_vec();
    }
    let rest = &keys[2..];
    let head: &'k str = match (keys[0], keys[1]) {
        ("tendons", "settings") => "solver",
        ("tendons", list) => involve_scene::migrate::ELEMENTS
            .iter()
            .find(|(_, old)| *old == list)
            .map_or(list, |(new, _)| new),
        ("scenario", risen) if involve_scene::migrate::RISEN.contains(&risen) => risen,
        _ => return keys.to_vec(),
    };
    std::iter::once(head).chain(rest.iter().copied()).collect()
}

/// A number.
pub fn num(v: &Json) -> f64 {
    v.as_f64()
        .unwrap_or_else(|| panic!("not a number: {}", v.brief()))
}

/// A list.
pub fn arr(v: &Json) -> &[Json] {
    match v {
        Json::Array(a) => a,
        _ => panic!("not a list: {}", v.brief()),
    }
}

/// A list of numbers.
pub fn nums(v: &Json) -> Vec<f64> {
    arr(v).iter().map(num).collect()
}

/// A 3-vector.
pub fn v3(v: &Json) -> [f64; 3] {
    let a = nums(v);
    assert_eq!(a.len(), 3, "a 3-vector");
    [a[0], a[1], a[2]]
}

/// A string field.
pub fn st<'a>(v: &'a Json, k: &str) -> &'a str {
    v.get(k)
        .and_then(Json::as_str)
        .unwrap_or_else(|| panic!("no string field {k}"))
}

/// An object's entries.
pub fn obj(v: &Json) -> &[(String, Json)] {
    match v {
        Json::Object(kv) => kv,
        _ => panic!("not an object: {}", v.brief()),
    }
}

/// The scene's body `name`.
pub fn body<'a>(scene: &'a Json, name: &str) -> &'a Json {
    arr(path(scene, &["bodies"]))
        .iter()
        .find(|b| b.get("name").and_then(Json::as_str) == Some(name))
        .unwrap_or_else(|| panic!("no body named {name}"))
}

/// `Scene.mu(a, b)`: the friction table's coefficient for the pair, 0 when
/// the table has none (the Python engine's rule).
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
pub fn mu(scene: &Json, a: &str, b: &str) -> f64 {
    let Some(table) = scene.get("friction") else {
        // a version-19 scene leaves an empty table out (rung AN.6)
        return 0.0;
    };
    for row in arr(table) {
        let r = arr(row);
        let (x, y) = (
            r[0].as_str().unwrap_or_default(),
            r[1].as_str().unwrap_or_default(),
        );
        if (x == a && y == b) || (x == b && y == a) {
            return num(&r[2]);
        }
    }
    0.0
}

/// The scene's first cable.
pub fn cable0(scene: &Json) -> &Json {
    &arr(path(scene, &["tendons", "cables"]))[0]
}

// -- vectors -----------------------------------------------------------------------------------

/// a + b.
pub fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
/// a - b.
pub fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
/// s a.
pub fn scale(s: f64, a: [f64; 3]) -> [f64; 3] {
    [s * a[0], s * a[1], s * a[2]]
}
/// a . b.
pub fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
/// a x b.
pub fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
/// |a|.
pub fn norm(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}

// -- NumPy's helpers the tests used --------------------------------------------------------------

/// The index of the first largest element (`np.argmax`; a NaN wins, as there).
pub fn argmax(v: &[f64]) -> usize {
    let mut k = 0;
    for (i, &x) in v.iter().enumerate() {
        if x.is_nan() {
            return i;
        }
        if x > v[k] {
            k = i;
        }
    }
    k
}

/// The mean (`np.mean`).
#[expect(
    clippy::cast_precision_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
pub fn mean(v: &[f64]) -> f64 {
    assert!(!v.is_empty(), "the mean of nothing");
    v.iter().sum::<f64>() / v.len() as f64
}

/// The elements where `mask` holds (`v[mask]`).
pub fn pick(v: &[f64], mask: &[bool]) -> Vec<f64> {
    v.iter()
        .zip(mask)
        .filter(|(_, m)| **m)
        .map(|(x, _)| *x)
        .collect()
}

/// The largest element.
pub fn vmax(v: &[f64]) -> f64 {
    assert!(!v.is_empty(), "the max of nothing");
    v.iter().copied().fold(f64::NEG_INFINITY, f64::max)
}

/// The largest absolute element (`np.abs(v).max()`).
pub fn amax(v: &[f64]) -> f64 {
    vmax(&v.iter().map(|x| x.abs()).collect::<Vec<_>>())
}

/// `np.polyfit(x, y, deg)` for deg 1 or 2: the least-squares polynomial's
/// coefficients, highest power first.  Solved on x centred and scaled (so
/// the normal equations stay well conditioned) and mapped back; NumPy's
/// lstsq on the raw Vandermonde agrees to roundoff, far inside every
/// tolerance the tests apply to what they read from it.
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
#[expect(
    clippy::cast_possible_wrap,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
#[expect(
    clippy::cast_precision_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
pub fn polyfit(x: &[f64], y: &[f64], deg: usize) -> Vec<f64> {
    assert!(deg == 1 || deg == 2, "deg 1 or 2");
    assert_eq!(x.len(), y.len());
    let n = x.len() as f64;
    let m = x.iter().sum::<f64>() / n;
    let s = x
        .iter()
        .map(|v| (v - m).abs())
        .fold(0.0, f64::max)
        .max(f64::MIN_POSITIVE);
    let k = deg + 1;
    let mut a = vec![vec![0.0; k + 1]; k];
    for (xi, yi) in x.iter().zip(y) {
        let u = (xi - m) / s;
        let p: Vec<f64> = (0..k).map(|j| u.powi(j as i32)).collect();
        for r in 0..k {
            for c in 0..k {
                a[r][c] += p[r] * p[c];
            }
            a[r][k] += p[r] * yi;
        }
    }
    // Gaussian elimination with partial pivoting
    for c in 0..k {
        let piv = (c..k)
            .max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))
            .expect("rows");
        a.swap(c, piv);
        // the pivot row copied: the other rows are updated from it in place
        let pivot = a[c].clone();
        for (r, row) in a.iter_mut().enumerate() {
            if r != c {
                let f = row[c] / pivot[c];
                for (v, p) in row[c..=k].iter_mut().zip(&pivot[c..=k]) {
                    *v -= f * p;
                }
            }
        }
    }
    let b: Vec<f64> = (0..k).map(|j| a[j][k] / a[j][j]).collect(); // in u = (x - m) / s, ascending
    if deg == 1 {
        vec![b[1] / s, b[0] - b[1] * m / s]
    } else {
        let (c0, c1, c2) = (b[0], b[1] / s, b[2] / (s * s));
        vec![c2, c1 - 2.0 * c2 * m, c0 - c1 * m + c2 * m * m]
    }
}

/// `measure.least_squares_ratio(x, y)`: the least-squares slope of y on x.
pub fn least_squares_ratio(x: &[f64], y: &[f64]) -> f64 {
    polyfit(x, y, 1)[0]
}

/// `np.interp(x, xp, fp)`: linear, clamped at the ends.
pub fn interp(x: f64, xp: &[f64], fp: &[f64]) -> f64 {
    if x <= xp[0] {
        return fp[0];
    }
    if x >= xp[xp.len() - 1] {
        return fp[fp.len() - 1];
    }
    let k = xp.partition_point(|&v| v <= x);
    let (x0, x1, y0, y1) = (xp[k - 1], xp[k], fp[k - 1], fp[k]);
    y0 + (y1 - y0) * (x - x0) / (x1 - x0)
}

/// `np.searchsorted(t, x)` (side left): the first index with t[i] >= x.
pub fn searchsorted(t: &[f64], x: f64) -> usize {
    t.partition_point(|&v| v < x)
}

// -- running the binary --------------------------------------------------------------------------

/// summary.md's counts: (steps, halvings, Newton iterations, frames, route
/// checks, route CPU s).
fn counts(text: &str) -> (usize, usize, usize, usize, usize, f64) {
    let line = text
        .lines()
        .find(|l| l.starts_with("- mode tendon: "))
        .expect("a mode tendon line");
    let w: Vec<&str> = line
        .split([' ', '(', ')', ','])
        .filter(|s| !s.is_empty())
        .collect();
    // "- mode tendon: <steps> steps of <h> s (<halved> halved), <iters> Newton iterations, <frames> frames"
    let n = |i: usize| {
        w[i].parse::<usize>()
            .unwrap_or_else(|e| panic!("{line}: {e}"))
    };
    let (steps, halved, iters, frames) = (n(3), n(8), n(10), n(13));
    let (mut rc, mut cpu) = (0, 0.0);
    if let Some(l) = text.lines().find(|l| l.starts_with("- route checks: ")) {
        let w: Vec<&str> = l.split([' ', '(']).filter(|s| !s.is_empty()).collect();
        rc = w[3].parse().unwrap_or(0);
        cpu = w[4].parse().unwrap_or(0.0);
    }
    (steps, halved, iters, frames, rc, cpu)
}

/// One CSV line's fields (quotes as the csv module writes them).
fn csv_fields(line: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                out.last_mut().expect("a field").push('"');
            }
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(String::new()),
            _ => out.last_mut().expect("a field").push(c),
        }
    }
    out
}

/// events.csv, read.
pub fn read_events(p: &Path) -> Vec<Event> {
    let text = std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let mut out = Vec::new();
    for line in text.lines().skip(1) {
        if line.is_empty() {
            continue;
        }
        let f = csv_fields(line);
        let (monitor, wh) = (f[1].clone(), f[2].clone());
        let (cable, body) = match wh.split_once('/') {
            Some((c, b)) => (Some(c.to_string()), Some(b.to_string())),
            None if monitor == "joint_past_stop" => (None, Some(wh)),
            None => (Some(wh), None),
        };
        let detail = f[3]
            .split(' ')
            .filter_map(|kv| {
                kv.split_once('=')
                    .map(|(k, v)| (k.to_string(), v.to_string()))
            })
            .collect();
        out.push(Event {
            t: f[0].parse().expect("a time"),
            monitor,
            cable,
            body,
            detail,
        });
    }
    out
}

/// What `involve run` wrote into `out` for `scene`.
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
pub fn read_run(scene: &Path, out: &Path, wall: f64) -> Run {
    let mut z = involve_viewer::npz::Npz::open(&out.join("tendon.npz"))
        .unwrap_or_else(|e| panic!("{}: {e}", out.join("tendon.npz").display()));
    let meta = loads(
        &z.array("meta")
            .expect("meta")
            .to_str()
            .expect("meta is a string"),
    )
    .expect("meta is JSON");
    let mut arrays = BTreeMap::new();
    let mut t = Vec::new();
    for n in z.files() {
        let n = n.trim_end_matches(".npy").to_string();
        if n == "meta" {
            continue;
        }
        let a = z.array(&n).unwrap_or_else(|e| panic!("{n}: {e}"));
        let data = a.to_f64().unwrap_or_else(|| panic!("{n}: numeric"));
        if n == "t" {
            t = data;
            continue;
        }
        // a row a frame: a three-dimensional array (rung Y.6: a contact's friction and point,
        // F x contacts x 3) is read with its trailing axes flattened, its frame's row the same
        // numbers in the same order as Y.4's F x 3 contacts
        let (rows, cols) = match a.shape.as_slice() {
            [r, c] => (*r, *c),
            [r] => (*r, 1),
            [r, c, k] => (*r, c * k),
            s => panic!("{n}: shape {s:?}"),
        };
        arrays.insert(n, Mat { rows, cols, data });
    }
    let summary = std::fs::read_to_string(out.join("summary.md")).expect("summary.md");
    let (steps, halvings, newton, frames, route_checks, route_cpu) = counts(&summary);
    Run {
        name: out.file_name().unwrap().to_string_lossy().into_owned(),
        scene: read_json(scene),
        meta,
        t,
        arrays,
        events: read_events(&out.join("events.csv")),
        steps,
        halvings,
        newton,
        frames,
        route_checks,
        route_cpu,
        wall,
    }
}

/// `involve run SCENES... --out DIR [--jobs N] [extra]`: each scene's run
/// into `DIR/<its folder name>` (one scene: `DIR` itself), read back, and
/// the wall time of the whole.  Panics with the binary's output when it
/// does not exit 0.
pub fn run_scenes(tag: &str, scenes: &[PathBuf], extra: &[&str], jobs: usize) -> (Vec<Run>, f64) {
    let out = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), tag);
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_involve"));
    cmd.arg("run")
        .args(scenes.iter().map(|s| current(s)))
        .arg("--out")
        .arg(&out)
        .args(extra);
    if scenes.len() > 1 {
        cmd.arg("--jobs").arg(jobs.to_string());
    }
    let t0 = Instant::now();
    let o = cmd.output().expect("the binary runs");
    let wall = t0.elapsed().as_secs_f64();
    assert!(
        o.status.success(),
        "{tag}: involve run exit {:?}\n{}\n{}",
        o.status.code(),
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    let runs = scenes
        .iter()
        .map(|s| {
            let dir = if scenes.len() > 1 {
                out.join(s.parent().unwrap().file_name().unwrap())
            } else {
                out.clone()
            };
            read_run(s, &dir, wall)
        })
        .collect();
    let _ = std::fs::remove_dir_all(&out);
    (runs, wall)
}

/// The cache behind [`run_once`]: per key, a cell the first caller fills
/// while the others wait on it (the map's lock is not held during a run).
type RunCache = Mutex<BTreeMap<String, Arc<OnceLock<Arc<Run>>>>>;

/// One scene's run, made once per test binary and shared (`runs` caches by
/// the scene's path and the extra arguments).
pub fn run_once(scene: &Path, extra: &[&str]) -> Arc<Run> {
    static CACHE: OnceLock<RunCache> = OnceLock::new();
    let key = format!("{} {}", scene.display(), extra.join(" "));
    let cell = {
        let mut m = CACHE
            .get_or_init(|| Mutex::new(BTreeMap::new()))
            .lock()
            .expect("no panic holds the cache");
        m.entry(key.clone()).or_default().clone()
    };
    cell.get_or_init(|| {
        let tag = key.replace(['/', ' '], "_");
        let tag = &tag[tag.len().saturating_sub(80)..];
        Arc::new(
            run_scenes(tag, &[scene.to_path_buf()], extra, 1)
                .0
                .remove(0),
        )
    })
    .clone()
}

/// `richardson(coarse, fine, ratio, order)` (`test_level5.py`, rung 5.2r):
/// a converged reading from steps h and h / ratio, the error leading as
/// C h^order: g* = g(h/r) + (g(h/r) - g(h)) / (r^p - 1).
pub fn richardson(coarse: f64, fine: f64, ratio: f64, order: i32) -> f64 {
    fine + (fine - coarse) / (ratio.powi(order) - 1.0)
}

/// `a` equal to the frozen figure `b` to 1e-12 relative (a derivation here
/// against a figure the freeze recorded from mk2's design code, or a value
/// against the one it was derived from; until rung C.4b also against the
/// Python test's own derivations).
#[expect(
    clippy::float_cmp,
    reason = "a value read back or computed by the same arithmetic must equal its expectation to the bit"
)]
pub fn same(what: &str, a: f64, b: f64) {
    assert!(
        (a - b).abs() <= 1e-12 * b.abs().max(1e-300) || a == b,
        "{what}: derived {a:e} here, {b:e} as frozen"
    );
}
