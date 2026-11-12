//! What a run's `tendon.npz` says of its cords' turns, frame by frame:
//! each wrap's angle (`theta`, its capstan angle) and each drum's wound
//! length (`wound`) - the two quantities the app needs to draw a cord as
//! the solver models it (GOAL.md, rung N.3, `/api/turns`).
//!
//! **Why the app needs them.**  `trajectory.npz` keeps a wrap's two
//! tangent points and the marker between them, and a drum's take-off
//! point alone (`crates/tendon/src/traj.rs`).  From those points and the
//! scene's node geometry the app can lay the arc on a wrap and the helix on
//! a drum, all but one thing: the whole turns.  A tangent point's angle on
//! its circle is known only modulo a turn, so a wrap of one and a half
//! turns and one of half a turn leave the same points, and so does a drum
//! with three turns wound on and one with four.  The solver's own record of
//! the angles resolves it: a wrap's `theta` is `dth / sf` (`route.rs`:
//! the arc's angle in its plane over the helix's slope factor), a drum's
//! `wound` is `xs (psi - anchor)` (the length on the drum, m).  Nothing is
//! added to any output file (ground rule 1): both are columns `tendon.npz`
//! already writes (`docs/outputs.md`).
//!
//! **What is read.**  The meta (its `nodes` and `drums` lists, checked
//! against the scene the run was made from, so a column is never matched to
//! the wrong node), `t` (one row a frame: the trajectory's frame count),
//! `theta` (frames x nodes) and `wound` (frames x drums), float64.  Only
//! the wraps' columns of `theta` are kept; a via's or an end's turn is not
//! needed to draw it.  Bounds (rung V.5's rule for every reader): the
//! arrays' shapes are checked from their headers before any data is read;
//! the two arrays the reader loads may take at most
//! [`crate::config::VIEW_FIELDS_MAX`] together; a container's member at
//! most [`crate::config::CONTAINER_TRAJECTORY_MAX`] bytes.  A file this
//! reader refuses is a [`TurnsError`] naming the file and what is wrong
//! (the server answers it with 422).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use involve_scene::Scene;
use involve_scene::json::{Json, loads};

use crate::npz::{Dtype, Npz, Shared};

/// The `tendon.npz` format version this reader takes (`meta.tendon`).
pub const TENDON_VERSION: i64 = 1;

/// The file the turns are read from, beside a run's trajectory (or a
/// container's member of that name).
pub const TENDON: &str = "tendon.npz";

/// A `tendon.npz` this reader refuses, its message naming the file.
#[derive(Clone, Debug)]
pub struct TurnsError(pub String);

impl std::fmt::Display for TurnsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// One cord's turns, every frame.
#[derive(Clone, Debug, PartialEq)]
pub struct CableTurns {
    /// The cord's name (the scene's `tendons.cables[].name`).
    pub name: String,
    /// Its wrap nodes (indices into its route).
    pub wraps: Vec<usize>,
    /// Each wrap's `theta` (rad), frames x wraps, row-major.
    pub theta: Vec<f64>,
    /// Its drum nodes (indices into its route: 0 or the last).
    pub drums: Vec<usize>,
    /// Each drum's `wound` (m), frames x drums, row-major.
    pub wound: Vec<f64>,
}

/// A run's turns: every tendon cord's, in the scene's order.
#[derive(Clone, Debug, PartialEq)]
pub struct Turns {
    /// The file (for a container's member, `container[tendon.npz]`).
    pub path: PathBuf,
    /// The number of frames.
    pub frames: usize,
    /// Each cord's.
    pub cables: Vec<CableTurns>,
}

/// Where the file is read from.
pub enum Src<'a> {
    /// A file on disk.
    File(&'a Path),
    /// A container's member, held in memory.
    Bytes(Arc<Vec<u8>>),
}

fn refuse(path: &Path, what: impl std::fmt::Display) -> TurnsError {
    TurnsError(format!("{}: {what}", path.display()))
}

/// A float64 array's values in C order, its shape checked first (from
/// its header: nothing is read for a wrong one).
fn array_f64(z: &mut Npz, path: &Path, k: &str, shape: &[usize]) -> Result<Vec<f64>, TurnsError> {
    let (dt, sh) = z.header(k).map_err(|e| refuse(path, e))?;
    if dt != Dtype::F8 || sh != shape {
        return Err(refuse(
            path,
            format!(
                "{k} is {} {:?}: the reader wants float64 {:?} (the run's frames by the scene's columns)",
                dt.name(),
                sh,
                shape
            ),
        ));
    }
    let a = z.array(k).map_err(|e| refuse(path, e))?;
    a.to_f64()
        .ok_or_else(|| refuse(path, format!("{k} is not float64")))
}

/// The meta's list `k` as strings.
fn names(meta: &Json, path: &Path, k: &str) -> Result<Vec<String>, TurnsError> {
    match meta.get(k) {
        Some(Json::Array(a)) => a
            .iter()
            .map(|v| {
                v.as_str()
                    .map(str::to_string)
                    .ok_or_else(|| refuse(path, format!("meta.{k} holds a {}", v.type_name())))
            })
            .collect(),
        _ => Err(refuse(path, format!("meta has no list {k}"))),
    }
}

impl Turns {
    /// Reads the turns of a run of `scene` from its `tendon.npz`, which must
    /// hold `frames` frames (the trajectory's).
    ///
    /// # Errors
    ///
    /// The file cannot be read, is not a `tendon.npz` of a version this
    /// reader takes, does not hold `frames` frames, its columns are not the
    /// scene's cords' nodes and drums, or its arrays are larger than the
    /// viewer holds.
    pub fn read(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
    ) -> Result<Turns, TurnsError> {
        let mut z = match src {
            Src::File(p) => Npz::open(p),
            Src::Bytes(b) => Npz::from_bytes(Shared(b), label),
        }
        .map_err(|e| TurnsError(e.0))?;
        let path = label;
        let meta = z.array("meta").map_err(|e| refuse(path, e))?;
        let text = meta
            .to_str()
            .ok_or_else(|| refuse(path, "meta is not a string"))?;
        let meta = loads(&text).map_err(|e| refuse(path, format!("meta: {e}")))?;
        if crate::traj::json_int(meta.get("tendon")) != Some(TENDON_VERSION) {
            return Err(refuse(
                path,
                format!(
                    "tendon version {} (this reader: {TENDON_VERSION})",
                    meta.get("tendon")
                        .map_or_else(|| "none".to_string(), Json::brief)
                ),
            ));
        }
        let nodes = names(&meta, path, "nodes")?;
        let drums = names(&meta, path, "drums")?;
        // the columns the scene's cords make, as the writer names them
        // (`involve_tendon::run::tendon_meta`): `cord:k:type:body` a node,
        // `cord:k` a drum, cord after cord in the scene's order
        let td = scene.tendons.as_ref();
        let mut want_nodes = Vec::new();
        let mut want_drums = Vec::new();
        for c in td.map_or(&[][..], |t| t.cables.as_slice()) {
            for (k, n) in c.nodes.iter().enumerate() {
                want_nodes.push(format!("{}:{k}:{}:{}", c.name, n.kind.name(), n.body));
                if n.kind.name() == "drum" {
                    want_drums.push(format!("{}:{k}", c.name));
                }
            }
        }
        if nodes != want_nodes || drums != want_drums {
            let at = nodes
                .iter()
                .zip(&want_nodes)
                .position(|(a, b)| a != b)
                .unwrap_or(nodes.len().min(want_nodes.len()));
            return Err(refuse(
                path,
                format!(
                    "meta.nodes and meta.drums are not the scene's cords ({} nodes and {} drums \
                     against the scene's {} and {}; first difference at node {at})",
                    nodes.len(),
                    drums.len(),
                    want_nodes.len(),
                    want_drums.len()
                ),
            ));
        }
        let (nn, nd) = (nodes.len(), drums.len());
        // rung V.5: what loading takes, reckoned before anything is read
        let bytes = (frames as u64)
            .saturating_mul((nn + nd) as u64)
            .saturating_mul(8);
        if bytes > crate::config::VIEW_FIELDS_MAX {
            return Err(refuse(
                path,
                format!(
                    "{frames} frames of {nn} nodes and {nd} drums take {bytes} bytes, more than \
                     the viewer's {}",
                    crate::config::VIEW_FIELDS_MAX
                ),
            ));
        }
        array_f64(&mut z, path, "t", &[frames])?;
        let theta = array_f64(&mut z, path, "theta", &[frames, nn])?;
        let wound = array_f64(&mut z, path, "wound", &[frames, nd])?;
        let mut cables = Vec::new();
        let (mut col, mut dcol) = (0usize, 0usize);
        for c in td.map_or(&[][..], |t| t.cables.as_slice()) {
            let wraps: Vec<usize> = (0..c.nodes.len())
                .filter(|&k| c.nodes[k].kind.name() == "wrap")
                .collect();
            let dk: Vec<usize> = (0..c.nodes.len())
                .filter(|&k| c.nodes[k].kind.name() == "drum")
                .collect();
            let mut th = Vec::with_capacity(frames * wraps.len());
            let mut wd = Vec::with_capacity(frames * dk.len());
            for f in 0..frames {
                th.extend(wraps.iter().map(|&k| theta[f * nn + col + k]));
                wd.extend((0..dk.len()).map(|i| wound[f * nd + dcol + i]));
            }
            col += c.nodes.len();
            dcol += dk.len();
            cables.push(CableTurns {
                name: c.name.clone(),
                wraps,
                theta: th,
                drums: dk,
                wound: wd,
            });
        }
        Ok(Turns {
            path: path.to_path_buf(),
            frames,
            cables,
        })
    }

    /// The numbers one frame takes in an answer (every wrap's and drum's
    /// value), at least 1.
    #[must_use]
    pub fn per_frame(&self) -> usize {
        self.cables
            .iter()
            .map(|c| c.wraps.len() + c.drums.len())
            .sum::<usize>()
            .max(1)
    }

    /// `/api/turns`'s body for frames `start .. start + count` (clamped to
    /// the run): `{first, count, frames, cables: [{name, wraps, theta,
    /// drums, wound}]}`, `theta` and `wound` a row a frame.
    #[must_use]
    pub fn json(&self, start: usize, count: usize) -> Json {
        let end = start.saturating_add(count).min(self.frames);
        let start = start.min(end);
        let int = |v: usize| Json::Int(i64::try_from(v).unwrap_or(i64::MAX));
        // a value the solver wrote non-finite (it does not) is null: an
        // answer never carries what JSON cannot say
        let num = |x: f64| {
            if x.is_finite() {
                Json::Float(x)
            } else {
                Json::Null
            }
        };
        // a cord with no wrap (or no drum) has no rows at all, not a row of
        // nothing a frame
        let rows = |v: &[f64], w: usize| {
            if w == 0 {
                return Json::Array(Vec::new());
            }
            Json::Array(
                (start..end)
                    .map(|f| Json::Array(v[f * w..(f + 1) * w].iter().map(|&x| num(x)).collect()))
                    .collect(),
            )
        };
        let cables = self
            .cables
            .iter()
            .map(|c| {
                Json::Object(vec![
                    ("name".into(), Json::Str(c.name.clone())),
                    (
                        "wraps".into(),
                        Json::Array(c.wraps.iter().map(|&k| int(k)).collect()),
                    ),
                    ("theta".into(), rows(&c.theta, c.wraps.len())),
                    (
                        "drums".into(),
                        Json::Array(c.drums.iter().map(|&k| int(k)).collect()),
                    ),
                    ("wound".into(), rows(&c.wound, c.drums.len())),
                ])
            })
            .collect();
        Json::Object(vec![
            ("first".into(), int(start)),
            ("count".into(), int(end - start)),
            ("frames".into(), int(self.frames)),
            ("cables".into(), Json::Array(cables)),
        ])
    }
}
