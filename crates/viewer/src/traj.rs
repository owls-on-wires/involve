//! A trajectory file as the viewer reads it (`ui/server/frames.py`'s
//! `read_head` and `TrajectoryView`): the meta and the time axis first, each
//! display field loaded only when first asked for and held at the
//! display's precision (float32, the contact state as uint8).
//!
//! The checks are Python's: the format version member and its value
//! (`TRAJECTORY_VERSION`), and for each field the dtype and per-frame shape
//! of `involve.trajectory.FIELDS` and one row per frame; the contact state
//! must fit a byte.  A refusal is a [`TrajectoryError`] with Python's
//! message, which the server answers with 422.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use involve_scene::json::{Json, loads};

use crate::npz::{Dtype, Npz, Shared};

/// The trajectory format version this reader takes (`TRAJECTORY_VERSION`).
pub const TRAJECTORY_VERSION: i64 = 1;

/// A trajectory this reader refuses (`involve.trajectory.TrajectoryError`).
#[derive(Clone, Debug)]
pub struct TrajectoryError(pub String);

impl std::fmt::Display for TrajectoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// The display fields (`frames.DISPLAY_FIELDS`), in the order a frame
/// record holds them.
pub const DISPLAY_FIELDS: [&str; 6] = ["X", "Q", "angle", "x", "tension", "ctype"];

/// The display fields (`frames.DISPLAY_FIELDS`) with the trajectory
/// format's dtype and per-frame shape for each (`trajectory.FIELDS`):
/// `(name, float64?, shape from (nb, n))`.
fn field_spec(k: &str, nb: usize, n: usize) -> Option<(Dtype, Vec<usize>)> {
    Some(match k {
        "X" => (Dtype::F8, vec![nb, 3]),
        "Q" => (Dtype::F8, vec![nb, 4]),
        "angle" => (Dtype::F8, vec![nb]),
        "x" => (Dtype::F8, vec![n, 3]),
        "tension" => (Dtype::F8, vec![n]),
        "ctype" => (Dtype::I4, vec![n]),
        _ => return None,
    })
}

/// One display field, all frames, at the display's precision.
#[derive(Clone, Debug)]
pub enum Field {
    /// float32 (rounded to nearest from the file's float64), C order.
    F32(Vec<f32>),
    /// uint8 (the contact state).
    U8(Vec<u8>),
}

impl Field {
    /// The float32 values.
    #[must_use]
    pub fn f32(&self) -> &[f32] {
        match self {
            Field::F32(v) => v,
            Field::U8(_) => &[],
        }
    }

    /// The bytes.
    #[must_use]
    pub fn u8(&self) -> &[u8] {
        match self {
            Field::U8(v) => v,
            Field::F32(_) => &[],
        }
    }
}

/// `read_head`: the meta (parsed) and the time axis (float64) of a
/// trajectory, reading those two members only, after the version check.
///
/// # Errors
///
/// The file cannot be read, or is not a trajectory of a version this reader takes.
pub fn read_head(path: &Path) -> Result<(Json, Vec<f64>), TrajectoryError> {
    read_head_of(&Src::File(path.to_path_buf()), path)
}

/// [`read_head`] of a trajectory held in memory (a container's member,
/// rung V.1), `label` naming it in a message.
///
/// # Errors
///
/// The bytes are not a trajectory of a version this reader takes.
pub fn read_head_bytes(
    bytes: Arc<Vec<u8>>,
    label: &Path,
) -> Result<(Json, Vec<f64>), TrajectoryError> {
    read_head_of(&Src::Bytes(Shared(bytes)), label)
}

/// Where a trajectory is read from.
#[derive(Clone)]
enum Src {
    File(PathBuf),
    Bytes(Shared),
}

fn read_head_of(src: &Src, path: &Path) -> Result<(Json, Vec<f64>), TrajectoryError> {
    let mut z = open(src, path)?;
    check_version(path, &mut z)?;
    // a member's refusal names the member; the file is named here (rung
    // V.5: "meta: dtype |O is not read here" said which array, not where)
    let named = |e: crate::npz::NpzError| TrajectoryError(format!("{}: {e}", path.display()));
    let meta = z.array("meta").map_err(named)?;
    let text = meta
        .to_str()
        .ok_or_else(|| TrajectoryError(format!("{}: meta is not a string", path.display())))?;
    let meta =
        loads(&text).map_err(|e| TrajectoryError(format!("{}: meta: {e}", path.display())))?;
    let t = z.array("t").map_err(named)?;
    let t = t
        .to_f64()
        .ok_or_else(|| TrajectoryError(format!("{}: t is {}", path.display(), t.dtype.name())))?;
    Ok((meta, t))
}

fn open(src: &Src, path: &Path) -> Result<Npz, TrajectoryError> {
    match src {
        Src::File(p) => Npz::open(p),
        Src::Bytes(b) => Npz::from_bytes(b.clone(), path),
    }
    .map_err(|e| TrajectoryError(e.0))
}

fn check_version(path: &Path, z: &mut Npz) -> Result<(), TrajectoryError> {
    if !z.has("involve_trajectory") {
        return Err(TrajectoryError(format!(
            "{}: not an Involve trajectory (no format version)",
            path.display()
        )));
    }
    let v = z
        .array("involve_trajectory")
        .map_err(|e| TrajectoryError(format!("{}: {e}", path.display())))?;
    let v = v.to_i64().and_then(|v| v.first().copied()).ok_or_else(|| {
        TrajectoryError(format!(
            "{}: the format version is not an integer",
            path.display()
        ))
    })?;
    if v != TRAJECTORY_VERSION {
        return Err(TrajectoryError(format!(
            "{}: trajectory version {v} (this reader: {TRAJECTORY_VERSION})",
            path.display()
        )));
    }
    Ok(())
}

/// The length of a JSON list (`len(meta.get(k, []))`), 0 when absent.
#[must_use]
pub fn list_len(meta: &Json, k: &str) -> usize {
    match meta.get(k) {
        Some(Json::Array(a)) => a.len(),
        Some(Json::Object(o)) => o.len(),
        Some(Json::Str(s)) => s.chars().count(),
        _ => 0,
    }
}

/// A JSON number as an integer (`int(x)`), truncating a float.
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    reason = "Python's int(x) of a finite float: `as` saturates beyond i64, which no index the meta holds reaches"
)]
pub fn json_int(v: Option<&Json>) -> Option<i64> {
    match v? {
        Json::Int(i) => Some(*i),
        Json::Float(x) if x.is_finite() => Some(x.trunc() as i64),
        Json::Bool(b) => Some(i64::from(*b)),
        _ => None,
    }
}

/// A trajectory file as a frame source (`TrajectoryView`).
pub struct TrajectoryView {
    /// The file (for a container's member, `container[trajectory.npz]`: the
    /// name messages give it).
    pub path: PathBuf,
    src: Src,
    /// Its meta.
    pub meta: Json,
    /// Its time axis.
    pub t: Vec<f64>,
    /// The number of bodies (`len(meta["bodies"])`).
    pub nb: usize,
    /// Each cable's particle range `(start, end)` in the meta's order.
    pub cables: Vec<(usize, usize)>,
    /// Whether each cable is closed, in the meta's order (rung AB.6,
    /// 1.18.0): its meta entry's `closed`, which the writer gives `true` on
    /// a closed cord (a belt, rung AB.5) and leaves out on every other, so
    /// `false` where it is absent; a `closed` that is not a bool is
    /// refused by name when the file is opened.
    pub closed: Vec<bool>,
    /// The total particle count.
    pub n: usize,
    fields: Mutex<HashMap<&'static str, Arc<Field>>>,
}

impl TrajectoryView {
    /// Opens `path`: its head is read and checked; the fields wait.
    ///
    /// # Errors
    ///
    /// The file cannot be read, or its head is not a trajectory's.
    pub fn open(path: &Path) -> Result<TrajectoryView, TrajectoryError> {
        TrajectoryView::open_src(Src::File(path.to_path_buf()), path)
    }

    /// Opens a trajectory held in memory (a container's member, rung V.1),
    /// `label` naming it in a message, as [`TrajectoryView::open`] opens a
    /// file.
    ///
    /// # Errors
    ///
    /// The bytes' head is not a trajectory's.
    pub fn open_bytes(
        bytes: Arc<Vec<u8>>,
        label: &Path,
    ) -> Result<TrajectoryView, TrajectoryError> {
        TrajectoryView::open_src(Src::Bytes(Shared(bytes)), label)
    }

    #[expect(
        clippy::cast_sign_loss,
        reason = "checked non-negative in the pattern; a cable's point index"
    )]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "checked non-negative in the pattern; a cable's point index"
    )]
    fn open_src(src: Src, path: &Path) -> Result<TrajectoryView, TrajectoryError> {
        let (meta, t) = read_head_of(&src, path)?;
        let nb = list_len(&meta, "bodies");
        let mut cables = Vec::new();
        let mut closed = Vec::new();
        if let Some(Json::Array(cs)) = meta.get("cables") {
            for (k, c) in cs.iter().enumerate() {
                // rung AB.6: a closed cord's entry says so (`closed`: true, rung AB.5), any
                // other leaves the key out; a value of another type is the meta's error, named
                closed.push(match c.get("closed") {
                    None => false,
                    Some(Json::Bool(b)) => *b,
                    Some(other) => {
                        return Err(TrajectoryError(format!(
                            "{}: cable {k}'s closed in the meta is {}: true on a closed cord, \
                             or absent",
                            path.display(),
                            other.type_name()
                        )));
                    }
                });
                let s = json_int(c.get("start"));
                let e = json_int(c.get("end"));
                match (s, e) {
                    (Some(s), Some(e)) if s >= 0 && e >= 0 => cables.push((s as usize, e as usize)),
                    _ => {
                        return Err(TrajectoryError(format!(
                            "{}: a cable without a particle range in the meta",
                            path.display()
                        )));
                    }
                }
            }
        }
        // checked: the ranges are the meta's word, and a forged one must not
        // overflow the sum (rung V.2); each range must lie within the total
        let n = cables
            .iter()
            .try_fold(0usize, |acc, (s, e)| acc.checked_add(e.saturating_sub(*s)))
            .ok_or_else(|| {
                TrajectoryError(format!(
                    "{}: the cables' particle ranges in the meta add up to more particles than any \
                     file holds",
                    path.display()
                ))
            })?;
        if let Some((k, (s, e))) = cables
            .iter()
            .enumerate()
            .find(|(_, (s, e))| *s > n || *e > n)
        {
            return Err(TrajectoryError(format!(
                "{}: cable {k}'s particle range {s}..{e} in the meta is not within its {n} particles",
                path.display()
            )));
        }
        // ... and the total must be the particle count the particle fields'
        // shapes hold, read from their headers now: the frames are sized
        // from the meta's ranges (`record_bytes`) before a field is loaded,
        // so a meta that claims more particles than the file has must be
        // refused here, by name (rung V.2's third pass: a forged
        // cables[0].end of 2^62 overflowed the record size).  A field that
        // is missing or whose header cannot be read is left to its own load
        // ([`TrajectoryView::field`]), which refuses it with its message.
        let mut z = open(&src, path)?;
        for k in ["x", "tension", "ctype"] {
            if !z.has(k) {
                continue;
            }
            if let Ok((dtype, shape)) = z.header(k)
                && shape.get(1) != Some(&n)
            {
                return Err(TrajectoryError(format!(
                    "{}: field {k} is {} {}: not the {n} particles of the meta's cables",
                    path.display(),
                    dtype.name(),
                    fmt_shape(&shape)
                )));
            }
        }
        Ok(TrajectoryView {
            path: path.to_path_buf(),
            src,
            meta,
            t,
            nb,
            cables,
            closed,
            n,
            fields: Mutex::new(HashMap::new()),
        })
    }

    /// The number of frames.
    pub fn len(&self) -> usize {
        self.t.len()
    }

    /// The bytes the display fields take once loaded (rung V.5: reckoned
    /// from the head before any is loaded): per frame, float32 positions,
    /// orientations and angles of the bodies, points and tensions of the
    /// cords, and a byte of contact state a point; saturating.
    #[must_use]
    pub fn display_bytes(&self) -> u64 {
        let per_frame = (self.nb as u64)
            .saturating_mul(8 * 4)
            .saturating_add((self.n as u64).saturating_mul(4 * 4 + 1));
        per_frame.saturating_mul(self.t.len() as u64)
    }

    /// Whether it has no frames.
    pub fn is_empty(&self) -> bool {
        self.t.is_empty()
    }

    /// The display field `k` (`X`, `Q`, `angle`, `x`, `tension`, `ctype`),
    /// loaded and checked on first use.
    ///
    /// # Errors
    ///
    /// The field is missing, or not of its dtype and shape.
    #[expect(
        clippy::cast_sign_loss,
        reason = "ctype is checked within 0..=255 just above; the positions are stored as the f32 the frames carry"
    )]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "ctype is checked within 0..=255 just above; the positions are stored as the f32 the frames carry"
    )]
    pub fn field(&self, k: &'static str) -> Result<Arc<Field>, TrajectoryError> {
        let mut fields = crate::sync::lock_or_reset(&self.fields, HashMap::clear);
        if let Some(f) = fields.get(k) {
            return Ok(f.clone());
        }
        let (dt, shape) = field_spec(k, self.nb, self.n).ok_or_else(|| {
            TrajectoryError(format!(
                "{}: {k} is not a display field",
                self.path.display()
            ))
        })?;
        let wrong_type = || {
            TrajectoryError(format!(
                "{}: field {k} is not {}",
                self.path.display(),
                dt.name()
            ))
        };
        let mut z = open(&self.src, &self.path)?;
        let a = z
            .array(k)
            .map_err(|e| TrajectoryError(format!("{}: {e}", self.path.display())))?;
        if a.dtype != dt
            || a.shape.len() != shape.len() + 1
            || a.shape[1..] != shape[..]
            || a.shape[0] != self.t.len()
        {
            return Err(TrajectoryError(format!(
                "{}: field {k} is {} {}",
                self.path.display(),
                a.dtype.name(),
                fmt_shape(&a.shape)
            )));
        }
        let f = if k == "ctype" {
            let v = a.to_i64().ok_or_else(wrong_type)?;
            if v.iter().any(|&x| !(0..=255).contains(&x)) {
                return Err(TrajectoryError(format!(
                    "{}: {k} outside 0..255",
                    self.path.display()
                )));
            }
            Field::U8(v.into_iter().map(|x| x as u8).collect())
        } else {
            // np.ascontiguousarray(a, dtype=float32): round to nearest.
            // The dtype is float64 (checked above): each element straight
            // from its bytes, without a float64 copy of the whole field
            // between (rung V.5: a field's load holds the member's bytes
            // and its float32 values, no more)
            if a.dtype != Dtype::F8 {
                return Err(wrong_type());
            }
            Field::F32(
                a.data
                    .as_chunks::<8>()
                    .0
                    .iter()
                    .map(|c| f64::from_le_bytes(*c) as f32)
                    .collect(),
            )
        };
        let f = Arc::new(f);
        fields.insert(k, f.clone());
        Ok(f)
    }

    /// `tension_range`: the largest segment tension over the run, and each
    /// cable's (segment j of a cable is its particle entry j; the last entry
    /// of each cable is not a segment), as float32 maxima with `initial=0.0`.
    ///
    /// # Errors
    ///
    /// The tension field cannot be read ([`TrajectoryView::field`]).
    pub fn tension_range(&self) -> Result<(f32, Vec<f32>), TrajectoryError> {
        let t = self.field("tension")?;
        let t = t.f32();
        let n = self.n;
        let mut per = Vec::with_capacity(self.cables.len());
        for &(s, e) in &self.cables {
            let hi = e.saturating_sub(1).max(s);
            let mut m = 0.0f32;
            for f in 0..self.len() {
                for &x in &t[f * n + s..f * n + hi] {
                    // numpy's max propagates NaN
                    if x.is_nan() || m.is_nan() {
                        m = f32::NAN;
                    } else if x > m {
                        m = x;
                    }
                }
            }
            per.push(m);
        }
        // Python's max(per, default=0.0)
        Ok((if per.is_empty() { 0.0 } else { first_max(&per) }, per))
    }
}

/// A shape as Python prints a tuple: `(3,)`, `(2, 3)`, `()`.
fn fmt_shape(s: &[usize]) -> String {
    match s {
        [one] => format!("({one},)"),
        _ => format!(
            "({})",
            s.iter()
                .map(std::string::ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// Python's `max(per, default=0.0)` over floats: the first element, replaced
/// by each later one that compares greater.
fn first_max(v: &[f32]) -> f32 {
    let mut m = v[0];
    for &x in &v[1..] {
        if x > m {
            m = x;
        }
    }
    m
}
