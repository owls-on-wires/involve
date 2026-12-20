//! What a run's `tendon.npz` says of its cords' turns, frame by frame:
//! each wrap's angle (`theta`, its capstan angle) and each drum's wound
//! length (`wound`) - the two quantities the app needs to draw a cord as
//! the solver models it (rung N.3, 1.1.0, `/api/turns`).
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
//!
//! The series beside the turns (each its own reader, its own parameter):
//! a moving body's drive and a stop's force ([`Joints`], N.6), its rate
//! ([`Rates`], M.6), a spring's ([`Springs`], F.4), a twisted segment's
//! ([`Twists`], J.5), a runner's ([`Runners`], K.7), a coupling's
//! ([`Couplings`], U.6), since rung W.6 (1.13.0) a pin's and a slot's
//! reaction ([`Pins`]), whose meta entries are objects, `{name, normals}`,
//! and since rung X.6 (1.14.0) a screw's turn and friction torque
//! ([`Screws`]) and a joint spring's moment and coordinate
//! ([`JointSprings`]), and since rung Y.7 (1.15.0) a contact's normal
//! force, friction, gap and point ([`Contacts`]), the first series with a
//! vector a frame, and since rung Z.6 (1.16.0) a law's force, gap,
//! friction and wrapped `q_a` ([`Laws`]), and since rung AA.6 (1.17.0) each
//! body's joint reaction, force and moment ([`Reactions`]), world vectors,
//! and since rung AC.8 (1.19.0) each body of more than one coordinate's `q`
//! and `v` ([`Coords`], named by `meta.coords`), an n-vector a frame.  Since
//! AC.8 the readers of `meta.dofs` ([`Joints`], [`Rates`], [`Laws`]) take a
//! body's name repeated once a coordinate exactly when the file has
//! `meta.coords` (`want_dofs`).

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

/// The meta's list `k` of `{name, kind}` objects (rung AD.6: `meta.forces`,
/// AD.5's), each a string name and a string kind.
fn kinded_names(meta: &Json, path: &Path, k: &str) -> Result<Vec<(String, String)>, TurnsError> {
    let Some(Json::Array(a)) = meta.get(k) else {
        return Err(refuse(path, format!("meta has no list {k}")));
    };
    a.iter()
        .enumerate()
        .map(|(i, v)| {
            match (
                v.get("name").and_then(Json::as_str),
                v.get("kind").and_then(Json::as_str),
            ) {
                (Some(n), Some(kd)) => Ok((n.to_string(), kd.to_string())),
                _ => Err(refuse(
                    path,
                    format!(
                        "meta.{k}[{i}] is not an object with a string name and a string kind \
                         ({})",
                        v.type_name()
                    ),
                )),
            }
        })
        .collect()
}

/// The file opened and its meta read, its version checked.
fn open(src: Src<'_>, label: &Path) -> Result<(Npz, Json), TurnsError> {
    let z = match src {
        Src::File(p) => Npz::open(p),
        Src::Bytes(b) => Npz::from_bytes(Shared(b), label),
    };
    let mut z = z.map_err(|e| TurnsError(e.0))?;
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
    Ok((z, meta))
}

/// The scene's moving bodies (every body but a fixed one, the writer's
/// `meta.dofs` order) with their coordinates' names, in q's order
/// ([`involve_scene::model::Kind::coordinates`], the list the writer's
/// `Joint::coord_names` gives the same kind).
fn moving(scene: &Scene) -> Vec<(&str, &'static [&'static str])> {
    scene
        .bodies
        .iter()
        .filter(|b| b.kind.name() != "fixed")
        .map(|b| (b.name.as_str(), b.kind.coordinates()))
        .collect()
}

/// What `meta.dofs` must be for `scene` (rung AC.8, 1.19.0's item 5): a
/// file without `meta.coords` names each moving body once, as every run
/// before 1.19.0 did and every run whose bodies have one coordinate each
/// still does; a file with it (the writer's rule since AC.7: written
/// exactly when a body has more than one coordinate) names each moving body
/// once a coordinate, n adjacent columns for a body of n, and its
/// `meta.coords` must then be the scene's `body:coordinate` names in order,
/// so a column is never read as another body's or another coordinate's.
/// The wanted `meta.dofs` and, for a file with `meta.coords`, each column's
/// coordinate name (`rx`, `turn`, `angle`, ...).
fn want_dofs(
    meta: &Json,
    path: &Path,
    scene: &Scene,
) -> Result<(Vec<String>, Option<Vec<String>>), TurnsError> {
    let bodies = moving(scene);
    if meta.get("coords").is_none() {
        return Ok((bodies.iter().map(|(b, _)| (*b).to_string()).collect(), None));
    }
    let coords = names(meta, path, "coords")?;
    let want: Vec<String> = bodies
        .iter()
        .flat_map(|(b, cs)| cs.iter().map(move |c| format!("{b}:{c}")))
        .collect();
    if coords != want {
        return Err(refuse(
            path,
            format!(
                "meta.coords is not the scene's coordinates ({} columns against the scene's {})",
                coords.len(),
                want.len()
            ),
        ));
    }
    Ok((
        bodies
            .iter()
            .flat_map(|(b, cs)| cs.iter().map(|_| (*b).to_string()))
            .collect(),
        Some(
            bodies
                .iter()
                .flat_map(|(_, cs)| cs.iter().map(|c| (*c).to_string()))
                .collect(),
        ),
    ))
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
        let (mut z, meta) = open(src, label)?;
        let path = label;
        let nodes = names(&meta, path, "nodes")?;
        let drums = names(&meta, path, "drums")?;
        // the columns the scene's cords make, as the writer names them
        // (`involve_tendon::run::tendon_meta`): `cord:k:type:body` a node,
        // `cord:k` a drum, cord after cord in the scene's order; a runner's
        // type is `runner` (rung K.7: its `kind` is the reader's placeholder,
        // so 1.9.0's `kind.name()` read a sleeve's run as not its scene's)
        let td = scene.tendons.as_ref();
        let mut want_nodes = Vec::new();
        let mut want_drums = Vec::new();
        for c in td.map_or(&[][..], |t| t.cables.as_slice()) {
            for (k, n) in c.nodes.iter().enumerate() {
                want_nodes.push(format!("{}:{k}:{}:{}", c.name, n.type_name(), n.body));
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

/// What a run's `tendon.npz` says of its joints, frame by frame: each
/// moving body's drive force or torque (`drive`) and each stop's contact
/// force (`stop_force`) - the forces rung N.6's read-out (F-1) and plot
/// (F-2) show beside a body's coordinate and speed (`/api/turns?joints=1`).
///
/// **Why from this file.**  The coordinate and the speed the app works out
/// from the frames it already has (a hinge's angle, a slide's centre of
/// mass along its axis); the forces are in no frame.  `tendon.npz` writes
/// both, the solver's own numbers: `drive` (frames x `meta.dofs`, every
/// body with a joint in the scene's order: a prescribed joint's force or
/// torque, a motor's own torque where its joint runs free, 0 for a joint
/// nothing drives) and `stop_force` (frames x `meta.stops`, named
/// `A.face_a|B.face_b`).  Nothing is added to any file (ground rule 1).
/// A particle run writes no `tendon.npz`: its drive and stop forces are in
/// no file the viewer reads (its trajectory's `motor_torque` is a hinge
/// motor's alone, and not read here: 1.1.0's record, N.6 part 2).
///
/// **What is checked.**  The columns are matched to the scene, as the
/// turns' are: `meta.dofs` must be the scene's bodies that are not fixed,
/// in order, and `meta.stops` the scene's stops by the name the writer
/// gives them, in order, so a force is never shown on the wrong body.
/// Since rung AC.8 (1.19.0) a file with `meta.coords` (a run with a body of
/// more than one coordinate) names each such body once a coordinate, and
/// `meta.coords` must be the scene's `body:coordinate` names; each column is
/// then an entry of its own, its coordinate named (`coord`) and `driven` as
/// a drive names it (`on`).
/// Bounds as [`Turns::read`]'s: shapes from the headers before any data is
/// read, the two arrays within [`crate::config::VIEW_FIELDS_MAX`]; a
/// container's member is bounded by the caller.
#[derive(Clone, Debug, PartialEq)]
pub struct Joints {
    /// The file (for a container's member, `container[tendon.npz]`).
    pub path: PathBuf,
    /// The number of frames.
    pub frames: usize,
    /// The bodies with a joint (`meta.dofs`), and whether the scene drives
    /// each (a drive names it, or its kind is `driven`).
    pub dofs: Vec<(String, bool)>,
    /// Each one's drive force (N) or torque (N m), frames x dofs.
    pub drive: Vec<f64>,
    /// Each column's coordinate name (`rx`, `turn`, `angle`, ...), for a
    /// file with `meta.coords` alone (rung AC.8: a run with a body of more
    /// than one coordinate, whose `dofs` repeat its name a column); `None`
    /// for every other run, whose answer is N.6's byte for byte.
    pub coords: Option<Vec<String>>,
    /// The stops: name, and the two bodies whose faces meet.
    pub stops: Vec<(String, String, String)>,
    /// Each stop's contact force (N), frames x stops.
    pub force: Vec<f64>,
}

impl Joints {
    /// Reads the joints of a run of `scene` from its `tendon.npz`, which
    /// must hold `frames` frames (the trajectory's).
    ///
    /// # Errors
    ///
    /// As [`Turns::read`]; or `meta.dofs` is not the scene's moving bodies,
    /// or `meta.stops` not its stops.
    pub fn read(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
    ) -> Result<Joints, TurnsError> {
        let (mut z, meta) = open(src, label)?;
        let path = label;
        let dofs = names(&meta, path, "dofs")?;
        let stops = names(&meta, path, "stops")?;
        // rung AC.8: each body once, or once a coordinate where the file has
        // `meta.coords`
        let (want_dofs, coords) = want_dofs(&meta, path, scene)?;
        let want_stops: Vec<String> = scene
            .scenario
            .stops
            .iter()
            .map(|s| format!("{}.{}|{}.{}", s.body_a, s.face_a, s.body_b, s.face_b))
            .collect();
        if dofs != want_dofs || stops != want_stops {
            return Err(refuse(
                path,
                format!(
                    "meta.dofs and meta.stops are not the scene's joints ({} bodies and {} stops \
                     against the scene's {} moving bodies and {} stops)",
                    dofs.len(),
                    stops.len(),
                    want_dofs.len(),
                    want_stops.len()
                ),
            ));
        }
        let (nq, ns) = (dofs.len(), stops.len());
        let bytes = (frames as u64)
            .saturating_mul((nq + ns) as u64)
            .saturating_mul(8);
        if bytes > crate::config::VIEW_FIELDS_MAX {
            return Err(refuse(
                path,
                format!(
                    "{frames} frames of {nq} joints and {ns} stops take {bytes} bytes, more than \
                     the viewer's {}",
                    crate::config::VIEW_FIELDS_MAX
                ),
            ));
        }
        array_f64(&mut z, path, "t", &[frames])?;
        let drive = array_f64(&mut z, path, "drive", &[frames, nq])?;
        let force = array_f64(&mut z, path, "stop_force", &[frames, ns])?;
        // a drive giving one coordinate of several names it with `on`
        // (rung AC.2): the column of that coordinate alone is driven
        let driven = |name: &str, coord: Option<&str>| {
            scene
                .drives
                .iter()
                .any(|d| d.body == name && (d.on.is_none() || d.on.as_deref() == coord))
                || scene
                    .bodies
                    .iter()
                    .any(|b| b.name == name && b.kind.name() == "driven")
        };
        Ok(Joints {
            path: path.to_path_buf(),
            frames,
            dofs: dofs
                .into_iter()
                .enumerate()
                .map(|(k, n)| {
                    let c = coords.as_ref().and_then(|c| c.get(k)).map(String::as_str);
                    let d = driven(&n, c);
                    (n, d)
                })
                .collect(),
            coords,
            drive,
            stops: scene
                .scenario
                .stops
                .iter()
                .zip(stops)
                .map(|(s, n)| (n, s.body_a.clone(), s.body_b.clone()))
                .collect(),
            force,
        })
    }

    /// The numbers one frame takes in an answer.
    #[must_use]
    pub fn per_frame(&self) -> usize {
        self.dofs.len() + self.stops.len()
    }

    /// `/api/turns?joints=1`'s `joints` for frames `start .. start + count`
    /// (clamped to the run): `{dofs: [{body, driven, drive}], stops: [{name,
    /// body_a, body_b, force}]}`, `drive` and `force` a value a frame.
    /// With `rates` (`&rates=1`, rung M.6) each of `dofs` also has `rate`,
    /// its joint's rate a frame ([`Rates`]); without, the answer is N.6's,
    /// byte for byte.
    #[must_use]
    pub fn json(&self, start: usize, count: usize, rates: Option<&Rates>) -> Json {
        let end = start.saturating_add(count).min(self.frames);
        let start = start.min(end);
        let num = |x: f64| {
            if x.is_finite() {
                Json::Float(x)
            } else {
                Json::Null
            }
        };
        // column `k` of a frames x `w` array over the frames answered (a
        // value past the array, which a rates array read from a file other
        // than the joints' could be, is null rather than a panic)
        let column = |v: &[f64], w: usize, k: usize| {
            Json::Array(
                (start..end)
                    .map(|f| num(v.get(f * w + k).copied().unwrap_or(f64::NAN)))
                    .collect(),
            )
        };
        let (nq, ns) = (self.dofs.len(), self.stops.len());
        let dofs = self
            .dofs
            .iter()
            .enumerate()
            .map(|(k, (name, driven))| {
                let mut o = vec![("body".into(), Json::Str(name.clone()))];
                // rung AC.8: on a run with `meta.coords`, each column's
                // coordinate after its body
                if let Some(c) = &self.coords {
                    o.push((
                        "coord".into(),
                        Json::Str(c.get(k).cloned().unwrap_or_default()),
                    ));
                }
                o.push(("driven".into(), Json::Bool(*driven)));
                o.push(("drive".into(), column(&self.drive, nq, k)));
                if let Some(r) = rates {
                    o.push(("rate".into(), column(&r.v, nq, k)));
                }
                Json::Object(o)
            })
            .collect();
        let stops = self
            .stops
            .iter()
            .enumerate()
            .map(|(k, (name, a, b))| {
                Json::Object(vec![
                    ("name".into(), Json::Str(name.clone())),
                    ("body_a".into(), Json::Str(a.clone())),
                    ("body_b".into(), Json::Str(b.clone())),
                    ("force".into(), column(&self.force, ns, k)),
                ])
            })
            .collect();
        Json::Object(vec![
            ("dofs".into(), Json::Array(dofs)),
            ("stops".into(), Json::Array(stops)),
        ])
    }
}

/// Each moving joint's rate, frame by frame, from a run's `tendon.npz`
/// (`v`, frames x `meta.dofs`: m/s on a slide, rad/s on a hinge, relative
/// to its parent for a body with one, as `q` is; `docs/outputs.md`) - what
/// `/api/turns?joints=1&rates=1` adds to each of `joints.dofs` (rung M.6).
///
/// **Why.**  The app works a joint's speed out from the frames, by the
/// difference of a frame's neighbours; at the run's first and last frames
/// there is one neighbour only, and the one-sided difference lags half a
/// frame: the stranger's walk 1 read `speed: -5.3018 mm/s` at frame 0 for
/// the counterweight's car, released from rest.  The solver writes the
/// rate itself, and the app takes it there.  Nothing is added to any file.
///
/// **What is checked.**  As [`Joints::read`]: `meta.dofs` must be the
/// scene's moving bodies in order, `v`'s shape frames x dofs from its
/// header before its data is read, and the array within
/// [`crate::config::VIEW_FIELDS_MAX`].
#[derive(Clone, Debug, PartialEq)]
pub struct Rates {
    /// The number of frames.
    pub frames: usize,
    /// The bodies with a joint (`meta.dofs`).
    pub dofs: Vec<String>,
    /// Each one's rate (m/s or rad/s), frames x dofs.
    pub v: Vec<f64>,
}

impl Rates {
    /// Reads the joints' rates of a run of `scene` from its `tendon.npz`,
    /// which must hold `frames` frames (the trajectory's).
    ///
    /// # Errors
    ///
    /// As [`Turns::read`]; or `meta.dofs` is not the scene's moving bodies.
    pub fn read(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
    ) -> Result<Rates, TurnsError> {
        let (mut z, meta) = open(src, label)?;
        let path = label;
        let dofs = names(&meta, path, "dofs")?;
        // rung AC.8: once a coordinate where the file has `meta.coords`
        let (want, _) = want_dofs(&meta, path, scene)?;
        if dofs != want {
            return Err(refuse(
                path,
                format!(
                    "meta.dofs is not the scene's moving bodies ({} bodies against the scene's {})",
                    dofs.len(),
                    want.len()
                ),
            ));
        }
        let nq = dofs.len();
        let bytes = (frames as u64).saturating_mul(nq as u64).saturating_mul(8);
        if bytes > crate::config::VIEW_FIELDS_MAX {
            return Err(refuse(
                path,
                format!(
                    "{frames} frames of {nq} joints' rates take {bytes} bytes, more than the \
                     viewer's {}",
                    crate::config::VIEW_FIELDS_MAX
                ),
            ));
        }
        array_f64(&mut z, path, "t", &[frames])?;
        let v = array_f64(&mut z, path, "v", &[frames, nq])?;
        Ok(Rates { frames, dofs, v })
    }

    /// The numbers one frame takes in an answer.
    #[must_use]
    pub fn per_frame(&self) -> usize {
        self.dofs.len()
    }
}

/// Each linear spring's force and length, frame by frame, from a run's
/// `tendon.npz` (`spring_force` and `spring_length`, frames x
/// `meta.springs`; `docs/outputs.md`) - what `/api/turns?springs=1` adds
/// as its last field (rung F.4, 1.7.0: a spring is a quantity the plot and
/// the CSV export carry, as a cord's tension is).
///
/// **Why from this file.**  A spring's length the app could work out from
/// its two ends' places, but not its force (the damping's share needs the
/// rate, the rest length the solver's lay); the solver writes both, and
/// the app shows its numbers, never a second reckoning.  Nothing is added
/// to any file (ground rule 1).
///
/// **What is checked.**  As [`Joints::read`]: `meta.springs` must be the
/// scene's `tendons.springs` by name in order, so a force is never shown on
/// the wrong spring.  A run with no spring writes neither array nor
/// `meta.springs` (E.3), so a scene with no spring whose file has no
/// `meta.springs` reads as no springs, and nothing more is read; a scene
/// with a spring whose file has none is refused naming the file.  The
/// shapes are checked from the headers before any data is read, and the
/// two arrays within [`crate::config::VIEW_FIELDS_MAX`].
#[derive(Clone, Debug, PartialEq)]
pub struct Springs {
    /// The number of frames.
    pub frames: usize,
    /// The springs (`meta.springs`, the scene's order).
    pub names: Vec<String>,
    /// Each one's force along its line (N, positive stretched), frames x
    /// springs.
    pub force: Vec<f64>,
    /// Each one's length between its ends (m), frames x springs.
    pub length: Vec<f64>,
}

impl Springs {
    /// Reads the springs' series of a run of `scene` from its
    /// `tendon.npz`, which must hold `frames` frames (the trajectory's).
    ///
    /// # Errors
    ///
    /// As [`Turns::read`]; or `meta.springs` is not the scene's springs.
    pub fn read(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
    ) -> Result<Springs, TurnsError> {
        Self::read_within(src, label, scene, frames, crate::config::VIEW_FIELDS_MAX)
    }

    /// [`Springs::read`] with the bytes the two arrays may take given, so
    /// the bound is tested at its edge without a file of its size.
    ///
    /// # Errors
    ///
    /// As [`Springs::read`], `max` in place of the viewer's bound.
    pub fn read_within(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
        max: u64,
    ) -> Result<Springs, TurnsError> {
        let want: Vec<String> = scene
            .tendons
            .as_ref()
            .map_or(&[][..], |t| t.springs.as_slice())
            .iter()
            .map(|s| s.name.clone())
            .collect();
        let mut cols = pair_read(src, label, frames, max, &want, &SPRING_PAIR)?;
        let length = cols.cols.pop().unwrap_or_default();
        let force = cols.cols.pop().unwrap_or_default();
        Ok(Springs {
            frames,
            names: cols.names,
            force,
            length,
        })
    }

    /// The numbers one frame takes in an answer (a force and a length a
    /// spring).
    #[must_use]
    pub fn per_frame(&self) -> usize {
        2 * self.names.len()
    }

    /// `/api/turns?springs=1`'s `springs` for frames `start .. start +
    /// count` (clamped to the run): `[{name, force, length}]`, `force` and
    /// `length` a value a frame (null for one not finite, which the solver
    /// does not write).
    #[must_use]
    pub fn json(&self, start: usize, count: usize) -> Json {
        pair_json(
            &self.names,
            self.frames,
            &[("force", &self.force), ("length", &self.length)],
            start,
            count,
        )
    }
}

/// What a run's columns a named item (a spring's, a twisted segment's,
/// a runner's) are read as: the meta's list naming the columns, the items'
/// noun (plural) and the quantities, as the refusals say them, and the
/// arrays (two for a spring and a twisted segment, three for a runner since
/// rung K.7), each with its width: the values an item takes a frame in it
/// (1 for every array before rung Y.7, whose contacts' friction and point
/// are world vectors, 3; Y.6 wrote them F x contacts x 3).
struct Pair {
    key: &'static str,
    noun: &'static str,
    what: &'static str,
    arrays: &'static [&'static str],
    widths: &'static [usize],
    /// Whether a file without the meta's list reads as none whatever the
    /// scene holds (rung AA.6's reactions alone: their list is the scene's
    /// bodies, never empty, and a run with no chain nor pin writes neither
    /// the arrays nor the list, as every run written before 1.17.0); every
    /// earlier series refuses a scene with items whose file has no list.
    absent_is_none: bool,
}

/// The springs' columns (rung F.4).
const SPRING_PAIR: Pair = Pair {
    key: "springs",
    noun: "springs",
    what: "force and length",
    arrays: &["spring_force", "spring_length"],
    widths: &[1, 1],
    absent_is_none: false,
};

/// The twisted segments' columns (rung J.5).
const TWIST_PAIR: Pair = Pair {
    key: "twists",
    noun: "twisted segments",
    what: "angle and length",
    arrays: &["twist_angle", "twist_length"],
    widths: &[1, 1],
    absent_is_none: false,
};

/// The runners' columns (rung K.7): tendon.npz's `RUNNER_FIELDS` (rung
/// K.6, `crates/output/src/tendon.rs`), in the file's order.
const RUNNER_PAIR: Pair = Pair {
    key: "runners",
    noun: "runners",
    what: "place, friction and normal force",
    arrays: &["runner_z", "runner_friction", "runner_normal"],
    widths: &[1, 1, 1],
    absent_is_none: false,
};

/// The couplings' columns (rung U.6, goal-v1.12.0's item 5):
/// tendon.npz's `COUPLING_FIELDS` (rung U.5, `crates/output/src/tendon.rs`),
/// in the file's order.
const COUPLING_PAIR: Pair = Pair {
    key: "couplings",
    noun: "couplings",
    what: "force, d and loss",
    arrays: &["coupling_force", "coupling_d", "coupling_loss"],
    widths: &[1, 1, 1],
    absent_is_none: false,
};

/// Float64 arrays of frames x items from a run's `tendon.npz`, their
/// columns named by `meta.<key>`, which must be `want` (the scene's items
/// in order) - the springs' reader of rung F.4, shared by the twisted
/// segments' of rung J.5 and the runners' of rung K.7 (three arrays; the
/// springs' words and bound unchanged).  A run with none
/// writes neither array nor the meta's list, so a scene with none whose
/// file has no list reads as none and nothing more is read; a list that is
/// not the scene's (or a scene with items whose file has no list) is
/// refused naming the file.  The shapes are checked from the headers
/// before any data is read, and the two arrays within `max` bytes.
fn pair_read(
    src: Src<'_>,
    label: &Path,
    frames: usize,
    max: u64,
    want: &[String],
    pair: &Pair,
) -> Result<PairCols, TurnsError> {
    kinded_read(src, label, frames, max, want, None, pair)
}

/// [`pair_read`], the meta's list read as `{name, kind}` objects where
/// `kinds` is given (rung AD.6: `meta.forces`, AD.5's), each entry's name
/// and kind matched to `want` and `kinds` in order, so a force is never
/// shown on a law of another kind that shares its name; `None` reads a list
/// of names, as every series before it.
fn kinded_read(
    src: Src<'_>,
    label: &Path,
    frames: usize,
    max: u64,
    want: &[String],
    kinds: Option<&[&str]>,
    pair: &Pair,
) -> Result<PairCols, TurnsError> {
    let (mut z, meta) = open(src, label)?;
    let path = label;
    let key = pair.key;
    let noun = pair.noun;
    // absent on a run with none (the writer's rule, E.3 and J.4)
    let absent = meta.get(key).is_none();
    let names = match (absent, kinds) {
        (true, _) => Vec::new(),
        (false, None) => names(&meta, path, key)?,
        (false, Some(kinds)) => {
            let got = kinded_names(&meta, path, key)?;
            if let Some((i, ((name, kind), (w, k)))) = got
                .iter()
                .zip(want.iter().zip(kinds))
                .enumerate()
                .find(|(_, ((n, kd), (w, k)))| n != *w || kd != *k)
            {
                return Err(refuse(
                    path,
                    format!(
                        "meta.{key} is not the scene's {noun} ({key}[{i}] is {name:?}, a \
                         {kind}, the scene's {w:?}, a {k})"
                    ),
                ));
            }
            got.into_iter().map(|(n, _)| n).collect()
        }
    };
    // rung AA.6: the reactions' absent list is a run that computed none
    if names != want && !(absent && pair.absent_is_none) {
        return Err(refuse(
            path,
            format!(
                "meta.{key} is not the scene's {noun} ({} {noun} against the scene's {}{})",
                names.len(),
                want.len(),
                if absent {
                    format!("; the file has no meta.{key}")
                } else {
                    String::new()
                }
            ),
        ));
    }
    let n = names.len();
    if n == 0 {
        return Ok(PairCols {
            names,
            cols: vec![Vec::new(); pair.arrays.len()],
        });
    }
    let width: usize = pair.widths.iter().sum();
    let bytes = (frames as u64)
        .saturating_mul((width * n) as u64)
        .saturating_mul(8);
    if bytes > max {
        return Err(refuse(
            path,
            format!(
                "{frames} frames of {n} {noun}' {} take {bytes} bytes, more than the viewer's \
                 {max}",
                pair.what
            ),
        ));
    }
    array_f64(&mut z, path, "t", &[frames])?;
    // a width-1 array is F x items, as every one before rung Y.7; a wider
    // one F x items x width (its last axis an item's vector)
    let cols = pair
        .arrays
        .iter()
        .zip(pair.widths)
        .map(|(a, &w)| {
            if w == 1 {
                array_f64(&mut z, path, a, &[frames, n])
            } else {
                array_f64(&mut z, path, a, &[frames, n, w])
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(PairCols { names, cols })
}

/// What [`pair_read`] reads: the items' names and their arrays (one for
/// each of [`Pair::arrays`], in its order), frames x items each.
struct PairCols {
    names: Vec<String>,
    cols: Vec<Vec<f64>>,
}

/// Each twisted segment's twist angle and helix length, frame by frame,
/// from a run's `tendon.npz` (`twist_angle` and `twist_length`, frames x
/// `meta.twists`; `docs/outputs.md`, rung J.4) - what
/// `/api/turns?twists=1` adds as its last field (rung J.5, 1.9.0): the app
/// draws the sleeve's fibres at the frame's angle and colours it by its
/// stretch, the length over its rest length (`/api/nodes?twists=1`).
///
/// **Why from this file.**  The angle the app could not work out from the
/// frames: a body's pose gives its turn modulo a turn, and the laid turns
/// and the hinges' shares are the solver's; the length it could, but the
/// app shows the solver's numbers, never a second reckoning.  Nothing is
/// added to any file (ground rule 1).
///
/// **What is checked.**  As [`Springs::read`]: `meta.twists` must be the
/// scene's twisted segments in order, each named `cable:k` (the segment
/// its node k starts: 1.9.0's one a cable `cable:0`, a sleeve's every
/// segment since rung K.7), so an angle is
/// never shown on the wrong cord; a run with none writes neither array
/// nor `meta.twists`; the shapes are checked from the headers before any
/// data is read, and the two arrays within
/// [`crate::config::VIEW_FIELDS_MAX`].
#[derive(Clone, Debug, PartialEq)]
pub struct Twists {
    /// The number of frames.
    pub frames: usize,
    /// The twisted segments (`meta.twists`: `cable:k`, the scene's order).
    pub names: Vec<String>,
    /// Each one's twist angle (rad), frames x twisted segments.
    pub angle: Vec<f64>,
    /// Each one's helix length (m), frames x twisted segments.
    pub length: Vec<f64>,
}

impl Twists {
    /// Reads the twisted segments' series of a run of `scene` from its
    /// `tendon.npz`, which must hold `frames` frames (the trajectory's).
    ///
    /// # Errors
    ///
    /// As [`Turns::read`]; or `meta.twists` is not the scene's twisted
    /// segments.
    pub fn read(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
    ) -> Result<Twists, TurnsError> {
        Self::read_within(src, label, scene, frames, crate::config::VIEW_FIELDS_MAX)
    }

    /// [`Twists::read`] with the bytes the two arrays may take given, so
    /// the bound is tested at its edge without a file of its size.
    ///
    /// # Errors
    ///
    /// As [`Twists::read`], `max` in place of the viewer's bound.
    pub fn read_within(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
        max: u64,
    ) -> Result<Twists, TurnsError> {
        // the writer's names (`crates/tendon/src/run.rs`, `tendon_meta`):
        // each twisted segment `cable:k`, the segment its node k starts, cable
        // by cable in route order (1.9.0's one a cable `cable:0`; a sleeve's
        // every segment, rung K.3, read here since rung K.7)
        let want: Vec<String> = scene
            .tendons
            .as_ref()
            .map_or(&[][..], |t| t.cables.as_slice())
            .iter()
            .flat_map(|c| {
                c.nodes
                    .iter()
                    .enumerate()
                    .filter(|(_, n)| n.twist.is_some())
                    .map(move |(k, _)| format!("{}:{k}", c.name))
            })
            .collect();
        let mut cols = pair_read(src, label, frames, max, &want, &TWIST_PAIR)?;
        let length = cols.cols.pop().unwrap_or_default();
        let angle = cols.cols.pop().unwrap_or_default();
        Ok(Twists {
            frames,
            names: cols.names,
            angle,
            length,
        })
    }

    /// The numbers one frame takes in an answer (an angle and a length a
    /// twisted segment).
    #[must_use]
    pub fn per_frame(&self) -> usize {
        2 * self.names.len()
    }

    /// `/api/turns?twists=1`'s `twists` for frames `start .. start +
    /// count` (clamped to the run): `[{name, angle, length}]`, `angle` and
    /// `length` a value a frame (null for one not finite, which the solver
    /// does not write).
    #[must_use]
    pub fn json(&self, start: usize, count: usize) -> Json {
        pair_json(
            &self.names,
            self.frames,
            &[("angle", &self.angle), ("length", &self.length)],
            start,
            count,
        )
    }
}

/// Each runner's place, normal force and friction, frame by frame, from a
/// run's `tendon.npz` (`runner_z`, `runner_friction` and `runner_normal`,
/// frames x `meta.runners`; `docs/outputs.md`, rung K.6) - what
/// `/api/turns?runners=1` adds as its last field (rung K.7, 1.10.0): the
/// app draws the sleeve's sections at the runners' places and names each
/// runner under the pointer with its place and its friction.
///
/// **Why from this file.**  A runner's place is the solver's unknown: no
/// body's pose gives it, and the trajectory keeps a sleeve's drawn points,
/// not the place along the guide; its forces are the solver's evaluation.
/// The app shows the solver's numbers, never a second reckoning.  Nothing
/// is added to any file (ground rule 1).
///
/// **What is checked.**  As [`Springs::read`]: `meta.runners` must be the
/// scene's runners in order, each named `cable:k:body:guide` (the writer's
/// `runner_names`: cable by cable, each in route order, k its node's
/// index), so a place is never shown on the wrong runner; a run with none
/// writes neither the arrays nor `meta.runners`; the shapes are checked
/// from the headers before any data is read, and the three arrays within
/// [`crate::config::VIEW_FIELDS_MAX`].
#[derive(Clone, Debug, PartialEq)]
pub struct Runners {
    /// The number of frames.
    pub frames: usize,
    /// The runners (`meta.runners`: `cable:k:body:guide`, the scene's
    /// order).
    pub names: Vec<String>,
    /// Each one's place along its guide's axis from the guide's point (m),
    /// frames x runners.
    pub z: Vec<f64>,
    /// Each one's normal force on the core (N), frames x runners.
    pub normal: Vec<f64>,
    /// Each one's friction force along the axis (N, positive towards the
    /// axis's direction), frames x runners.
    pub friction: Vec<f64>,
}

/// The scene's runners as `tendon.npz`'s `meta.runners` names them
/// (`crates/tendon/src/run.rs`, `runner_names`): `cable:k:body:guide`,
/// cable by cable, each in route order.
#[must_use]
pub fn runner_names(scene: &Scene) -> Vec<String> {
    scene
        .tendons
        .as_ref()
        .map_or(&[][..], |t| t.cables.as_slice())
        .iter()
        .flat_map(|c| {
            c.nodes.iter().enumerate().filter_map(move |(k, n)| {
                n.runner
                    .as_ref()
                    .map(|r| format!("{}:{k}:{}:{}", c.name, n.body, r.guide))
            })
        })
        .collect()
}

impl Runners {
    /// Reads the runners' series of a run of `scene` from its
    /// `tendon.npz`, which must hold `frames` frames (the trajectory's).
    ///
    /// # Errors
    ///
    /// As [`Turns::read`]; or `meta.runners` is not the scene's runners.
    pub fn read(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
    ) -> Result<Runners, TurnsError> {
        Self::read_within(src, label, scene, frames, crate::config::VIEW_FIELDS_MAX)
    }

    /// [`Runners::read`] with the bytes the three arrays may take given,
    /// so the bound is tested at its edge without a file of its size.
    ///
    /// # Errors
    ///
    /// As [`Runners::read`], `max` in place of the viewer's bound.
    pub fn read_within(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
        max: u64,
    ) -> Result<Runners, TurnsError> {
        let want = runner_names(scene);
        let mut cols = pair_read(src, label, frames, max, &want, &RUNNER_PAIR)?;
        // RUNNER_PAIR's order: z, friction, normal
        let normal = cols.cols.pop().unwrap_or_default();
        let friction = cols.cols.pop().unwrap_or_default();
        let z = cols.cols.pop().unwrap_or_default();
        Ok(Runners {
            frames,
            names: cols.names,
            z,
            normal,
            friction,
        })
    }

    /// The numbers one frame takes in an answer (a place, a normal force
    /// and a friction a runner).
    #[must_use]
    pub fn per_frame(&self) -> usize {
        3 * self.names.len()
    }

    /// `/api/turns?runners=1`'s `runners` for frames `start .. start +
    /// count` (clamped to the run): `[{name, z, normal, friction}]`, each a
    /// value a frame (null for one not finite, which the solver does not
    /// write).
    #[must_use]
    pub fn json(&self, start: usize, count: usize) -> Json {
        pair_json(
            &self.names,
            self.frames,
            &[
                ("z", &self.z),
                ("normal", &self.normal),
                ("friction", &self.friction),
            ],
            start,
            count,
        )
    }
}

/// Each coupling's transmitted force, relative coordinate and loss, frame
/// by frame, from a run's `tendon.npz` (`coupling_force`, `coupling_d` and
/// `coupling_loss`, frames x `meta.couplings`; `docs/outputs.md`, rung
/// U.5) - what `/api/turns?couplings=1` adds as its last field (rung U.6,
/// goal-v1.12.0's item 5, its server half): the app names a coupling
/// under the pointer with its torque and its band state, and plots and
/// exports the three.
///
/// **Why from this file.**  The multiplier is the solver's unknown (no
/// pose gives it), `d` is read against the band's centre at the lay (the
/// solver's own, the owner's ruling 3 (a)), and the loss is the energy
/// record's booking; the app shows the solver's numbers, never a second
/// reckoning.  Nothing is added to any file (ground rule 1).
///
/// **What is checked.**  As [`Springs::read`]: `meta.couplings` must be
/// the scene's `tendons.couplings` by name in order, so a torque is never
/// shown on the wrong mesh; a run with none writes neither the arrays nor
/// `meta.couplings` (U.5); the shapes are checked from the headers before
/// any data is read, and the three arrays within
/// [`crate::config::VIEW_FIELDS_MAX`].
#[derive(Clone, Debug, PartialEq)]
pub struct Couplings {
    /// The number of frames.
    pub frames: usize,
    /// The couplings (`meta.couplings`, the scene's order).
    pub names: Vec<String>,
    /// Each one's multiplier lam: the force (N, a slide `body_b`) or torque
    /// (N m, a hinge `body_b`) its mesh holds `body_b` by, frames x
    /// couplings.
    pub force: Vec<f64>,
    /// Each one's relative coordinate `q_b - ratio q_a` less its value at
    /// the lay (`body_b`'s units), frames x couplings.
    pub d: Vec<f64>,
    /// The energy each one's loss has taken since t = 0 (J), frames x
    /// couplings.
    pub loss: Vec<f64>,
}

impl Couplings {
    /// Reads the couplings' series of a run of `scene` from its
    /// `tendon.npz`, which must hold `frames` frames (the trajectory's).
    ///
    /// # Errors
    ///
    /// As [`Turns::read`]; or `meta.couplings` is not the scene's
    /// couplings.
    pub fn read(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
    ) -> Result<Couplings, TurnsError> {
        Self::read_within(src, label, scene, frames, crate::config::VIEW_FIELDS_MAX)
    }

    /// [`Couplings::read`] with the bytes the three arrays may take given,
    /// so the bound is tested at its edge without a file of its size.
    ///
    /// # Errors
    ///
    /// As [`Couplings::read`], `max` in place of the viewer's bound.
    pub fn read_within(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
        max: u64,
    ) -> Result<Couplings, TurnsError> {
        // the writer's names (`tendon_meta`, U.5): each coupling's `name`,
        // the scene's order
        let want: Vec<String> = scene
            .tendons
            .as_ref()
            .map_or(&[][..], |t| t.couplings.as_slice())
            .iter()
            .map(|c| c.name.clone())
            .collect();
        let mut cols = pair_read(src, label, frames, max, &want, &COUPLING_PAIR)?;
        // COUPLING_PAIR's order: force, d, loss
        let loss = cols.cols.pop().unwrap_or_default();
        let d = cols.cols.pop().unwrap_or_default();
        let force = cols.cols.pop().unwrap_or_default();
        Ok(Couplings {
            frames,
            names: cols.names,
            force,
            d,
            loss,
        })
    }

    /// The numbers one frame takes in an answer (a force, a d and a loss a
    /// coupling).
    #[must_use]
    pub fn per_frame(&self) -> usize {
        COUPLING_PAIR.arrays.len() * self.names.len()
    }

    /// `/api/turns?couplings=1`'s `couplings` for frames `start .. start +
    /// count` (clamped to the run): `[{name, force, d, loss}]`, each a
    /// value a frame (null for one not finite, which the solver does not
    /// write).
    #[must_use]
    pub fn json(&self, start: usize, count: usize) -> Json {
        pair_json(
            &self.names,
            self.frames,
            &[("force", &self.force), ("d", &self.d), ("loss", &self.loss)],
            start,
            count,
        )
    }
}

/// The screws' columns (rung X.6, goal-v1.14.0's item 6): tendon.npz's
/// `SCREW_FIELDS` (rung X.5, `crates/output/src/tendon.rs`), in the file's
/// order.
const SCREW_PAIR: Pair = Pair {
    key: "screws",
    noun: "screws",
    what: "turn and friction torque",
    arrays: &["screw_turn", "screw_torque"],
    widths: &[1, 1],
    absent_is_none: false,
};

/// The joint springs' columns (rung X.6): tendon.npz's
/// `JOINT_SPRING_FIELDS` (rung X.5), in the file's order.
const JOINT_SPRING_PAIR: Pair = Pair {
    key: "joint_springs",
    noun: "joint springs",
    what: "moment and coordinate",
    arrays: &["joint_spring_moment", "joint_spring_q"],
    widths: &[1, 1],
    absent_is_none: false,
};

/// Each screw's turn and friction torque, frame by frame, from a run's
/// `tendon.npz` (`screw_turn` and `screw_torque`, frames x `meta.screws`;
/// `docs/outputs.md`, rung X.5) - what `/api/turns?screws=1` adds as its
/// last field (rung X.6, 1.14.0, goal-v1.14.0's item 6, its server half):
/// the app turns a screw's pitch line by its turn and names it under the
/// pointer with its turn and torque, and plots and exports both.
///
/// **Why from this file.**  The turn is the travel times `2 pi / pitch`
/// signed by the hand, which the app could work out; the friction torque is
/// the solver's rows, which it could not; the app shows the solver's
/// numbers, never a second reckoning.  Nothing is added to any file (ground
/// rule 1).
///
/// **What is checked.**  As [`Springs::read`]: `meta.screws` must be the
/// scene's screws (each `kind: "screw"` body, by name, in the scene's body
/// order: the writer's `screw_names`), so a torque is never shown on the
/// wrong screw; a run with none writes neither array nor `meta.screws`
/// (X.5); the shapes are checked from the headers before any data is read,
/// and the two arrays within [`crate::config::VIEW_FIELDS_MAX`].
#[derive(Clone, Debug, PartialEq)]
pub struct Screws {
    /// The number of frames.
    pub frames: usize,
    /// The screws' bodies (`meta.screws`, the scene's body order).
    pub names: Vec<String>,
    /// Each one's turn about its axis since the scene's pose (rad), frames
    /// x screws.
    pub turn: Vec<f64>,
    /// Each one's friction torque about its axis (N m), frames x screws.
    pub torque: Vec<f64>,
}

/// The scene's screws as `meta.screws` names them (rung X.5's
/// `screw_names`): each `kind: "screw"` body's name, in the scene's order.
#[must_use]
pub fn screw_names(scene: &Scene) -> Vec<String> {
    scene
        .bodies
        .iter()
        .filter(|b| b.kind == involve_scene::Kind::Screw)
        .map(|b| b.name.clone())
        .collect()
}

impl Screws {
    /// Reads the screws' series of a run of `scene` from its `tendon.npz`,
    /// which must hold `frames` frames (the trajectory's).
    ///
    /// # Errors
    ///
    /// As [`Turns::read`]; or `meta.screws` is not the scene's screws.
    pub fn read(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
    ) -> Result<Screws, TurnsError> {
        Self::read_within(src, label, scene, frames, crate::config::VIEW_FIELDS_MAX)
    }

    /// [`Screws::read`] with the bytes the two arrays may take given, so the
    /// bound is tested at its edge without a file of its size.
    ///
    /// # Errors
    ///
    /// As [`Screws::read`], `max` in place of the viewer's bound.
    pub fn read_within(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
        max: u64,
    ) -> Result<Screws, TurnsError> {
        let want = screw_names(scene);
        let mut cols = pair_read(src, label, frames, max, &want, &SCREW_PAIR)?;
        // SCREW_PAIR's order: turn, torque
        let torque = cols.cols.pop().unwrap_or_default();
        let turn = cols.cols.pop().unwrap_or_default();
        Ok(Screws {
            frames,
            names: cols.names,
            turn,
            torque,
        })
    }

    /// The numbers one frame takes in an answer (a turn and a torque a
    /// screw).
    #[must_use]
    pub fn per_frame(&self) -> usize {
        SCREW_PAIR.arrays.len() * self.names.len()
    }

    /// `/api/turns?screws=1`'s last fields for frames `start .. start +
    /// count` (clamped to the run): `screws`, `[{name, turn, torque}]`, each
    /// a value a frame (null for one not finite, which the solver does not
    /// write), for a run with a screw; none for a run with none, whose
    /// answer is then what it was.
    #[must_use]
    pub fn fields(&self, start: usize, count: usize) -> Vec<(String, Json)> {
        if self.names.is_empty() {
            return Vec::new();
        }
        vec![(
            SCREW_PAIR.key.to_string(),
            pair_json(
                &self.names,
                self.frames,
                &[("turn", &self.turn), ("torque", &self.torque)],
                start,
                count,
            ),
        )]
    }
}

/// Each joint spring's moment (or force) and its joint's coordinate, frame
/// by frame, from a run's `tendon.npz` (`joint_spring_moment` and
/// `joint_spring_q`, frames x `meta.joint_springs`; `docs/outputs.md`, rung
/// X.5) - what `/api/turns?joint_springs=1` adds as its last field (rung
/// X.6, 1.14.0, goal-v1.14.0's item 6, its server half): the app colours a
/// joint spring's coil by its moment and names it under the pointer, and
/// plots and exports both.
///
/// **Why from this file.**  The moment is `k (q - q0) + c dq/dt`, whose
/// rate term is the solver's; the app shows the solver's numbers, never a
/// second reckoning.  Nothing is added to any file (ground rule 1).
///
/// **What is checked.**  As [`Springs::read`]: `meta.joint_springs` must be
/// the scene's `tendons.springs[]` entries that name a `joint` (the
/// reader's `Tendons::joint_springs`, the owner's ruling 8 (a): arrays of
/// their own), by name in order; a run with none writes neither array nor
/// the meta's list (X.5); the shapes are checked from the headers before
/// any data is read, and the two arrays within
/// [`crate::config::VIEW_FIELDS_MAX`].
#[derive(Clone, Debug, PartialEq)]
pub struct JointSprings {
    /// The number of frames.
    pub frames: usize,
    /// The joint springs (`meta.joint_springs`, the scene's order).
    pub names: Vec<String>,
    /// Each one's moment (N m on a hinge) or force (N on a slide or a
    /// screw), positive wound past its rest toward +q, frames x springs.
    pub moment: Vec<f64>,
    /// Its joint's coordinate q (rad or m), frames x springs.
    pub q: Vec<f64>,
}

impl JointSprings {
    /// Reads the joint springs' series of a run of `scene` from its
    /// `tendon.npz`, which must hold `frames` frames (the trajectory's).
    ///
    /// # Errors
    ///
    /// As [`Turns::read`]; or `meta.joint_springs` is not the scene's
    /// joint springs.
    pub fn read(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
    ) -> Result<JointSprings, TurnsError> {
        Self::read_within(src, label, scene, frames, crate::config::VIEW_FIELDS_MAX)
    }

    /// [`JointSprings::read`] with the bytes the two arrays may take given,
    /// so the bound is tested at its edge without a file of its size.
    ///
    /// # Errors
    ///
    /// As [`JointSprings::read`], `max` in place of the viewer's bound.
    pub fn read_within(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
        max: u64,
    ) -> Result<JointSprings, TurnsError> {
        let want: Vec<String> = scene
            .tendons
            .as_ref()
            .map_or(&[][..], |t| t.joint_springs.as_slice())
            .iter()
            .map(|s| s.name.clone())
            .collect();
        let mut cols = pair_read(src, label, frames, max, &want, &JOINT_SPRING_PAIR)?;
        // JOINT_SPRING_PAIR's order: moment, q
        let q = cols.cols.pop().unwrap_or_default();
        let moment = cols.cols.pop().unwrap_or_default();
        Ok(JointSprings {
            frames,
            names: cols.names,
            moment,
            q,
        })
    }

    /// The numbers one frame takes in an answer (a moment and a q a joint
    /// spring).
    #[must_use]
    pub fn per_frame(&self) -> usize {
        JOINT_SPRING_PAIR.arrays.len() * self.names.len()
    }

    /// `/api/turns?joint_springs=1`'s last fields for frames `start ..
    /// start + count` (clamped to the run): `joint_springs`, `[{name,
    /// moment, q}]`, each a value a frame (null for one not finite), for a
    /// run with a joint spring; none for a run with none, whose answer is
    /// then what it was.
    #[must_use]
    pub fn fields(&self, start: usize, count: usize) -> Vec<(String, Json)> {
        if self.names.is_empty() {
            return Vec::new();
        }
        vec![(
            JOINT_SPRING_PAIR.key.to_string(),
            pair_json(
                &self.names,
                self.frames,
                &[("moment", &self.moment), ("q", &self.q)],
                start,
                count,
            ),
        )]
    }
}

/// The contacts' columns (rung Y.7, goal-v1.15.0's item 5): tendon.npz's
/// `CONTACT_FIELDS` (rungs Y.3, Y.4 and Y.6, `crates/output/src/tendon.rs`),
/// in the file's order: the normal force and the gap F x contacts, the
/// friction force on body a and the contact point world vectors, F x
/// contacts x 3.
const CONTACT_PAIR: Pair = Pair {
    key: "contacts",
    noun: "contacts",
    what: "normal force, gap, friction and point",
    arrays: &[
        "contact_normal",
        "contact_gap",
        "contact_friction",
        "contact_point",
    ],
    widths: &[1, 1, 3, 3],
    absent_is_none: false,
};

/// Each contact's normal force, friction force, gap and contact point,
/// frame by frame, from a run's `tendon.npz` (`contact_normal` and
/// `contact_gap`, F x `meta.contacts`; `contact_friction` and
/// `contact_point`, F x contacts x 3; `docs/outputs.md`, rungs Y.3 to Y.6) -
/// what `/api/turns?contacts=1` adds as its last field (rung Y.7, 1.15.0,
/// goal-v1.15.0's item 5, its server half): the app draws a closed contact
/// as a mark at its point, sized or coloured by its force, names it under
/// the pointer with its normal and friction, and plots and exports them.
///
/// **Why from this file.**  The forces are the solver's multipliers and the
/// point is the one the step found on the patches (Y.0's section 5): no
/// body's pose gives them, and the app shows the solver's numbers, never a
/// second reckoning.  Nothing is added to any file (ground rule 1).
///
/// **What is checked.**  As [`Springs::read`]: `meta.contacts` must be the
/// scene's `scenario.contacts` by name in order, so a force is never shown
/// on the wrong pair; a run with none writes neither the arrays nor the
/// meta's list (Y.3), and reads as none; the four arrays' shapes are
/// checked from their headers before any data is read, and the four within
/// [`crate::config::VIEW_FIELDS_MAX`] together.
#[derive(Clone, Debug, PartialEq)]
pub struct Contacts {
    /// The number of frames.
    pub frames: usize,
    /// The contacts (`meta.contacts`, the scene's order).
    pub names: Vec<String>,
    /// Each one's normal force (N, never negative), frames x contacts.
    pub normal: Vec<f64>,
    /// Each one's gap (m, positive open), frames x contacts.
    pub gap: Vec<f64>,
    /// Each one's friction force on body a, a world vector (N), frames x
    /// contacts x 3.
    pub friction: Vec<f64>,
    /// Each one's contact point in the world (m), frames x contacts x 3.
    pub point: Vec<f64>,
}

/// A vector series' components a frame (`contact_friction`'s and
/// `contact_point`'s last axis).
const CONTACT_VECTOR: usize = 3;

impl Contacts {
    /// Reads the contacts' series of a run of `scene` from its `tendon.npz`,
    /// which must hold `frames` frames (the trajectory's).
    ///
    /// # Errors
    ///
    /// As [`Turns::read`]; or `meta.contacts` is not the scene's contacts.
    pub fn read(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
    ) -> Result<Contacts, TurnsError> {
        Self::read_within(src, label, scene, frames, crate::config::VIEW_FIELDS_MAX)
    }

    /// [`Contacts::read`] with the bytes the four arrays may take given, so
    /// the bound is tested at its edge without a file of its size.
    ///
    /// # Errors
    ///
    /// As [`Contacts::read`], `max` in place of the viewer's bound.
    pub fn read_within(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
        max: u64,
    ) -> Result<Contacts, TurnsError> {
        let want: Vec<String> = scene
            .scenario
            .contacts
            .iter()
            .map(|c| c.name.clone())
            .collect();
        let mut cols = pair_read(src, label, frames, max, &want, &CONTACT_PAIR)?;
        // CONTACT_PAIR's order: normal, gap, friction, point
        let point = cols.cols.pop().unwrap_or_default();
        let friction = cols.cols.pop().unwrap_or_default();
        let gap = cols.cols.pop().unwrap_or_default();
        let normal = cols.cols.pop().unwrap_or_default();
        Ok(Contacts {
            frames,
            names: cols.names,
            normal,
            gap,
            friction,
            point,
        })
    }

    /// The numbers one frame takes in an answer: a normal force, a gap and
    /// two vectors a contact (8).
    #[must_use]
    pub fn per_frame(&self) -> usize {
        CONTACT_PAIR.widths.iter().sum::<usize>() * self.names.len()
    }

    /// `/api/turns?contacts=1`'s `contacts` for frames `start .. start +
    /// count` (clamped to the run): `[{name, normal, friction, gap,
    /// point}]`, `normal` and `gap` a value a frame, `friction` and `point`
    /// an `[x, y, z]` a frame (each value null where not finite, which the
    /// solver does not write); `[]` for a run with none, as `springs`
    /// answers.
    #[must_use]
    pub fn json(&self, start: usize, count: usize) -> Json {
        let end = start.saturating_add(count).min(self.frames);
        let start = start.min(end);
        let n = self.names.len();
        let value = |v: &[f64], i: usize| match v.get(i) {
            Some(&x) if x.is_finite() => Json::Float(x),
            _ => Json::Null,
        };
        let scalar =
            |v: &[f64], k: usize| Json::Array((start..end).map(|f| value(v, f * n + k)).collect());
        let vector = |v: &[f64], k: usize| {
            Json::Array(
                (start..end)
                    .map(|f| {
                        let at = (f * n + k) * CONTACT_VECTOR;
                        Json::Array((at..at + CONTACT_VECTOR).map(|i| value(v, i)).collect())
                    })
                    .collect(),
            )
        };
        Json::Array(
            self.names
                .iter()
                .enumerate()
                .map(|(k, name)| {
                    Json::Object(vec![
                        ("name".into(), Json::Str(name.clone())),
                        ("normal".into(), scalar(&self.normal, k)),
                        ("friction".into(), vector(&self.friction, k)),
                        ("gap".into(), scalar(&self.gap, k)),
                        ("point".into(), vector(&self.point, k)),
                    ])
                })
                .collect(),
        )
    }
}

/// The joints' reactions' columns (rung AA.6, goal-v1.17.0's item 6):
/// tendon.npz's `JOINT_REACTION_FIELDS` (rung AA.3,
/// `crates/output/src/tendon.rs`), in the file's order, each a world
/// vector a body a frame (F x bodies x 3).
const REACTION_PAIR: Pair = Pair {
    key: "reactions",
    noun: "bodies",
    what: "reaction force and moment",
    arrays: &["reaction_force", "reaction_moment"],
    widths: &[3, 3],
    absent_is_none: true,
};

/// Each body's joint reaction, force and moment, frame by frame, from a
/// run's `tendon.npz` (`reaction_force` and `reaction_moment`, F x
/// `meta.reactions` x 3; `docs/outputs.md`, rung AA.3) - what
/// `/api/turns?reactions=1` adds as its last field (rung AA.6, 1.17.0,
/// goal-v1.17.0's item 6, its server half): the app plots and exports what
/// each joint carries and names it on the body's hover.
///
/// **Why from this file.**  A reaction is the solver's backward pass over
/// each chain, the acceleration read from the step's change of momentum
/// (AA.1): the frames cannot give it, and the app shows the solver's
/// numbers, never a second reckoning.  Nothing is added to any file
/// (ground rule 1).
///
/// **What is checked.**  `meta.reactions` must be the scene's bodies by
/// name in order (the writer names every body), so a force is never shown
/// on the wrong body; a list that is not is refused naming the file.  A
/// run whose scene has neither a chain nor a pin writes neither the arrays
/// nor the list (ruling 5 (a)), and neither does a run written before
/// 1.17.0: a file without the list reads as none, whatever the scene (the
/// one series whose absent list is not refused, its list never empty).
/// The arrays' shapes are checked from their headers before any data is
/// read, and the two within [`crate::config::VIEW_FIELDS_MAX`] together.
#[derive(Clone, Debug, PartialEq)]
pub struct Reactions {
    /// The number of frames.
    pub frames: usize,
    /// The bodies (`meta.reactions`, the scene's order), or none.
    pub names: Vec<String>,
    /// Each one's joint force from its parent or the world, a world vector
    /// (N), frames x bodies x 3.
    pub force: Vec<f64>,
    /// Each one's joint moment about its joint's point, a world vector
    /// (N m), frames x bodies x 3.
    pub moment: Vec<f64>,
}

impl Reactions {
    /// Reads the joints' reactions of a run of `scene` from its
    /// `tendon.npz`, which must hold `frames` frames (the trajectory's).
    ///
    /// # Errors
    ///
    /// As [`Turns::read`]; or `meta.reactions` is not the scene's bodies.
    pub fn read(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
    ) -> Result<Reactions, TurnsError> {
        Self::read_within(src, label, scene, frames, crate::config::VIEW_FIELDS_MAX)
    }

    /// [`Reactions::read`] with the bytes the two arrays may take given, so
    /// the bound is tested at its edge without a file of its size.
    ///
    /// # Errors
    ///
    /// As [`Reactions::read`], `max` in place of the viewer's bound.
    pub fn read_within(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
        max: u64,
    ) -> Result<Reactions, TurnsError> {
        // the writer's names (`crates/tendon/src/run.rs`, `reactions_meta`):
        // every body, the scene's order
        let want: Vec<String> = scene.bodies.iter().map(|b| b.name.clone()).collect();
        let mut cols = pair_read(src, label, frames, max, &want, &REACTION_PAIR)?;
        // REACTION_PAIR's order: force, moment
        let moment = cols.cols.pop().unwrap_or_default();
        let force = cols.cols.pop().unwrap_or_default();
        Ok(Reactions {
            frames,
            names: cols.names,
            force,
            moment,
        })
    }

    /// The numbers one frame takes in an answer: two vectors a body (6).
    #[must_use]
    pub fn per_frame(&self) -> usize {
        REACTION_PAIR.widths.iter().sum::<usize>() * self.names.len()
    }

    /// `/api/turns?reactions=1`'s `reactions` for frames `start .. start +
    /// count` (clamped to the run): `[{name, force, moment}]`, each an
    /// `[x, y, z]` a frame (each value null where not finite, which the
    /// solver does not write); `[]` for a run that wrote none.
    #[must_use]
    pub fn json(&self, start: usize, count: usize) -> Json {
        let end = start.saturating_add(count).min(self.frames);
        let start = start.min(end);
        let n = self.names.len();
        let vector = |v: &[f64], k: usize| {
            Json::Array(
                (start..end)
                    .map(|f| {
                        let at = (f * n + k) * CONTACT_VECTOR;
                        Json::Array(
                            (at..at + CONTACT_VECTOR)
                                .map(|i| match v.get(i) {
                                    Some(&x) if x.is_finite() => Json::Float(x),
                                    _ => Json::Null,
                                })
                                .collect(),
                        )
                    })
                    .collect(),
            )
        };
        Json::Array(
            self.names
                .iter()
                .enumerate()
                .map(|(k, name)| {
                    Json::Object(vec![
                        ("name".into(), Json::Str(name.clone())),
                        ("force".into(), vector(&self.force, k)),
                        ("moment".into(), vector(&self.moment, k)),
                    ])
                })
                .collect(),
        )
    }
}

/// A body of more than one coordinate's columns of `q` and `v` (rung
/// AC.8): its name, its kind, its `meta.coords` entries and its first
/// column.
#[derive(Clone, Debug, PartialEq)]
pub struct CoordBody {
    /// The body's name.
    pub body: String,
    /// Its kind (`ball`, `cylindrical`, `universal`, `free`).
    pub kind: String,
    /// Its columns' names, `meta.coords`' entries (`body:coordinate`).
    pub names: Vec<String>,
    /// Its first column in `q` and `v`.
    pub first: usize,
}

/// Each body of more than one coordinate's `q` and `v`, frame by frame,
/// from a run's `tendon.npz` (F x `meta.dofs`, the body's n adjacent
/// columns named by `meta.coords`; `docs/outputs.md`, rung AC.7) - what
/// `/api/turns?coords=1` adds as its last field (rung AC.8, 1.19.0's item
/// 5, its server half): the app shows a ball's, a cylindrical's, a
/// universal's and a free body's coordinates on its hover and plots and
/// exports them, as `joints=1` gives a hinge's drive and `rates=1` its rate.
///
/// **Why a series of its own.**  A hinge's angle the app reads from the
/// frames' turn about its axis; a ball's rotation vector, a cylindrical's
/// turn and travel or a universal's two angles are each the solver's own
/// coordinates, its `q` and its `v` (a ball's angular velocity relative to
/// its parent, in its parent's frame, not its rotation vector's rate), and
/// the app shows the solver's numbers, never a second reckoning (ruling 5
/// (a): `angle` stays a hinge's).  Nothing is added to any file.
///
/// **What is checked.**  As [`Joints::read`] (`want_dofs`): `meta.coords`
/// must be the scene's `body:coordinate` names in order and `meta.dofs`
/// each moving body once a coordinate.  A run whose bodies have one
/// coordinate each writes no `meta.coords` (AC.7), and reads as none; a
/// scene with a body of more than one coordinate whose file has no
/// `meta.coords` is refused naming the file.  `q`'s and `v`'s shapes are
/// checked from their headers before any data is read, and the two within
/// [`crate::config::VIEW_FIELDS_MAX`] together.
#[derive(Clone, Debug, PartialEq)]
pub struct Coords {
    /// The number of frames.
    pub frames: usize,
    /// The bodies of more than one coordinate, the scene's order.
    pub bodies: Vec<CoordBody>,
    /// The columns of `q` and `v` (`meta.dofs`' length).
    pub nq: usize,
    /// `q`, frames x nq (m and rad).
    pub q: Vec<f64>,
    /// `v`, frames x nq (m/s and rad/s).
    pub v: Vec<f64>,
}

impl Coords {
    /// Reads the coordinates of a run of `scene` from its `tendon.npz`,
    /// which must hold `frames` frames (the trajectory's).
    ///
    /// # Errors
    ///
    /// As [`Turns::read`]; or `meta.coords` is not the scene's coordinates,
    /// or `meta.dofs` not its moving bodies once a coordinate, or the scene
    /// has a body of more than one coordinate and the file no
    /// `meta.coords`.
    pub fn read(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
    ) -> Result<Coords, TurnsError> {
        Self::read_within(src, label, scene, frames, crate::config::VIEW_FIELDS_MAX)
    }

    /// [`Coords::read`] with the bytes the two arrays may take given, so
    /// the bound is tested at its edge without a file of its size.
    ///
    /// # Errors
    ///
    /// As [`Coords::read`], `max` in place of the viewer's bound.
    pub fn read_within(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
        max: u64,
    ) -> Result<Coords, TurnsError> {
        let (mut z, meta) = open(src, label)?;
        let path = label;
        let several = scene.bodies.iter().find(|b| b.kind.coordinates().len() > 1);
        let none = Coords {
            frames,
            bodies: Vec::new(),
            nq: 0,
            q: Vec::new(),
            v: Vec::new(),
        };
        if meta.get("coords").is_none() {
            // the writer's rule (AC.7): no body of more than one coordinate,
            // no `meta.coords`
            return match several {
                None => Ok(none),
                Some(b) => Err(refuse(
                    path,
                    format!(
                        "the file has no meta.coords, and the scene's body {:?} has {} \
                         coordinates",
                        b.name,
                        b.kind.coordinates().len()
                    ),
                )),
            };
        }
        let dofs = names(&meta, path, "dofs")?;
        let (want, _) = want_dofs(&meta, path, scene)?;
        if dofs != want {
            return Err(refuse(
                path,
                format!(
                    "meta.dofs is not the scene's moving bodies once a coordinate ({} columns \
                     against the scene's {})",
                    dofs.len(),
                    want.len()
                ),
            ));
        }
        let coords = names(&meta, path, "coords")?;
        let mut bodies = Vec::new();
        let mut at = 0;
        for b in scene.bodies.iter().filter(|b| b.kind.name() != "fixed") {
            let n = b.kind.coordinates().len();
            if n > 1 {
                bodies.push(CoordBody {
                    body: b.name.clone(),
                    kind: b.kind.name().to_string(),
                    names: coords.get(at..at + n).unwrap_or_default().to_vec(),
                    first: at,
                });
            }
            at += n;
        }
        if bodies.is_empty() {
            return Ok(none);
        }
        let nq = dofs.len();
        let bytes = (frames as u64)
            .saturating_mul(2 * nq as u64)
            .saturating_mul(8);
        if bytes > max {
            return Err(refuse(
                path,
                format!(
                    "{frames} frames of {nq} coordinates' q and v take {bytes} bytes, more than \
                     the viewer's {max}"
                ),
            ));
        }
        array_f64(&mut z, path, "t", &[frames])?;
        let q = array_f64(&mut z, path, "q", &[frames, nq])?;
        let v = array_f64(&mut z, path, "v", &[frames, nq])?;
        Ok(Coords {
            frames,
            bodies,
            nq,
            q,
            v,
        })
    }

    /// The numbers one frame takes in an answer: a body's n coordinates
    /// and their n rates.
    #[must_use]
    pub fn per_frame(&self) -> usize {
        2 * self.bodies.iter().map(|b| b.names.len()).sum::<usize>()
    }

    /// `/api/turns?coords=1`'s `coords` for frames `start .. start + count`
    /// (clamped to the run): `[{body, kind, names, q, v}]`, `q` and `v` an
    /// n-vector a frame (each value null where not finite, which the solver
    /// does not write); `[]` for a run with no body of more than one
    /// coordinate.
    #[must_use]
    pub fn json(&self, start: usize, count: usize) -> Json {
        let end = start.saturating_add(count).min(self.frames);
        let start = start.min(end);
        let nq = self.nq;
        let rows = |a: &[f64], b: &CoordBody| {
            Json::Array(
                (start..end)
                    .map(|f| {
                        let at = f * nq + b.first;
                        Json::Array(
                            (at..at + b.names.len())
                                .map(|i| match a.get(i) {
                                    Some(&x) if x.is_finite() => Json::Float(x),
                                    _ => Json::Null,
                                })
                                .collect(),
                        )
                    })
                    .collect(),
            )
        };
        Json::Array(
            self.bodies
                .iter()
                .map(|b| {
                    Json::Object(vec![
                        ("body".into(), Json::Str(b.body.clone())),
                        ("kind".into(), Json::Str(b.kind.clone())),
                        (
                            "names".into(),
                            Json::Array(b.names.iter().map(|n| Json::Str(n.clone())).collect()),
                        ),
                        ("q".into(), rows(&self.q, b)),
                        ("v".into(), rows(&self.v, b)),
                    ])
                })
                .collect(),
        )
    }
}

/// Each law's force, gap and friction, and its `body_a`'s coordinate
/// wrapped into its table, frame by frame, from a run's `tendon.npz`
/// (`law_force`, `law_gap` and, in a run where a law has friction,
/// `law_friction`, F x `meta.laws`; `q`, F x `meta.dofs`; `docs/outputs.md`,
/// rungs Z.3 to Z.5) - what `/api/turns?laws=1` adds as its last field
/// (rung Z.6, 1.16.0, goal-v1.16.0's item 5, its server half): the app puts
/// the follower's point on the drawn profile at the frame's `q_a`, names
/// the law under the pointer with its force and state (the gap open or
/// closed), and plots and exports them.
///
/// **Why from this file.**  The force and the friction are the solver's
/// multipliers and the gap its own `s (q_b - f(q_a))`: no body's pose gives
/// them, and the app shows the solver's numbers, never a second reckoning.
/// The wrapped `q_a` is `body_a`'s column of `q` through the solver's own
/// wrap ([`involve_tendon::law::Law::wrap`], the table's period its span),
/// so the point the app places on a ratchet's one drawn tooth is the tooth
/// the solver read.  Nothing is added to any file (ground rule 1).
///
/// **What is checked.**  As [`Springs::read`]: `meta.laws` must be the
/// scene's `tendons.laws` by name in order, so a force is never shown on the
/// wrong law, and `meta.dofs` the scene's moving bodies (as
/// [`Joints::read`]), so `q_a` is never another body's; a run with none
/// writes neither the arrays nor `meta.laws` (Z.3), and reads as none; a
/// run whose laws are all frictionless writes no `law_friction` (the
/// writer's rule), and its friction reads 0 a frame, as the file would
/// write for a frictionless law beside one with friction.  The arrays'
/// shapes are checked from their headers before any data is read, and the
/// arrays read within [`crate::config::VIEW_FIELDS_MAX`] together.
#[derive(Clone, Debug, PartialEq)]
pub struct Laws {
    /// The number of frames.
    pub frames: usize,
    /// The laws (`meta.laws`, the scene's order).
    pub names: Vec<String>,
    /// Each one's force on `body_b`'s coordinate (N or N m), frames x laws.
    pub force: Vec<f64>,
    /// Each one's gap (m or rad, positive open), frames x laws.
    pub gap: Vec<f64>,
    /// Each one's friction force at its point (N), frames x laws: the
    /// file's `law_friction`, or zeros where the run writes none.
    pub friction: Vec<f64>,
    /// Each one's `body_a` coordinate wrapped into its table (rad or m),
    /// frames x laws.
    pub q_a: Vec<f64>,
}

/// The law arrays the series reads (`crates/output/src/tendon.rs`'s
/// `LAW_FIELDS` and `LAW_FRICTION_FIELDS`, by name): each F x laws.
const LAW_ARRAYS: [&str; 3] = ["law_force", "law_gap", "law_friction"];

/// The values a law takes a frame in an answer: its force, gap, friction
/// and wrapped `q_a`.
const LAW_VALUES: usize = 4;

impl Laws {
    /// Reads the laws' series of a run of `scene` from its `tendon.npz`,
    /// which must hold `frames` frames (the trajectory's).
    ///
    /// # Errors
    ///
    /// As [`Turns::read`]; or `meta.laws` is not the scene's laws, or
    /// `meta.dofs` not its moving bodies.
    pub fn read(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
    ) -> Result<Laws, TurnsError> {
        Self::read_within(src, label, scene, frames, crate::config::VIEW_FIELDS_MAX)
    }

    /// [`Laws::read`] with the bytes the arrays may take given, so the
    /// bound is tested at its edge without a file of its size.
    ///
    /// # Errors
    ///
    /// As [`Laws::read`], `max` in place of the viewer's bound.
    pub fn read_within(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
        max: u64,
    ) -> Result<Laws, TurnsError> {
        let (mut z, meta) = open(src, label)?;
        let path = label;
        let list = scene
            .tendons
            .as_ref()
            .map_or(&[][..], |t| t.laws.as_slice());
        let want: Vec<String> = list.iter().map(|l| l.name.clone()).collect();
        // absent on a run with none (the writer's rule, Z.3)
        let absent = meta.get("laws").is_none();
        let names = if absent {
            Vec::new()
        } else {
            names(&meta, path, "laws")?
        };
        if names != want {
            return Err(refuse(
                path,
                format!(
                    "meta.laws is not the scene's laws ({} laws against the scene's {}{})",
                    names.len(),
                    want.len(),
                    if absent {
                        "; the file has no meta.laws"
                    } else {
                        ""
                    }
                ),
            ));
        }
        let n = names.len();
        if n == 0 {
            return Ok(Laws {
                frames,
                names,
                force: Vec::new(),
                gap: Vec::new(),
                friction: Vec::new(),
                q_a: Vec::new(),
            });
        }
        let (nq, cols) = law_columns(&meta, path, scene, list)?;
        let rubbed = z.has(LAW_ARRAYS[2]);
        let width = if rubbed { 3 } else { 2 };
        let bytes = (frames as u64)
            .saturating_mul((width * n + nq) as u64)
            .saturating_mul(8);
        if bytes > max {
            return Err(refuse(
                path,
                format!(
                    "{frames} frames of {n} laws' force, gap, friction and q_a take {bytes} \
                     bytes, more than the viewer's {max}"
                ),
            ));
        }
        array_f64(&mut z, path, "t", &[frames])?;
        let force = array_f64(&mut z, path, LAW_ARRAYS[0], &[frames, n])?;
        let gap = array_f64(&mut z, path, LAW_ARRAYS[1], &[frames, n])?;
        let friction = if rubbed {
            array_f64(&mut z, path, LAW_ARRAYS[2], &[frames, n])?
        } else {
            vec![0.0; frames * n]
        };
        let q = array_f64(&mut z, path, "q", &[frames, nq])?;
        // the solver's own wrap, the table's period its span (Law::new)
        let tables = list
            .iter()
            .map(|l| {
                involve_tendon::law::Law::new(l, &l.name, 0, 0)
                    .map_err(|e| refuse(path, format!("law {:?}: {e}", l.name)))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut q_a = Vec::with_capacity(frames * n);
        for f in 0..frames {
            q_a.extend(
                tables
                    .iter()
                    .zip(&cols)
                    .map(|(t, &c)| t.wrap(q[f * nq + c]).0),
            );
        }
        Ok(Laws {
            frames,
            names,
            force,
            gap,
            friction,
            q_a,
        })
    }

    /// The numbers one frame takes in an answer: a force, a gap, a friction
    /// and a wrapped `q_a` a law (4).
    #[must_use]
    pub fn per_frame(&self) -> usize {
        LAW_VALUES * self.names.len()
    }

    /// `/api/turns?laws=1`'s `laws` for frames `start .. start + count`
    /// (clamped to the run): `[{name, force, gap, friction, q_a}]`, each a
    /// value a frame (null where not finite, which the solver does not
    /// write); `[]` for a run with none, as `springs` answers.
    #[must_use]
    pub fn json(&self, start: usize, count: usize) -> Json {
        pair_json(
            &self.names,
            self.frames,
            &[
                ("force", &self.force),
                ("gap", &self.gap),
                ("friction", &self.friction),
                ("q_a", &self.q_a),
            ],
            start,
            count,
        )
    }
}

/// Each law's column of `q` (its `body_a`'s, by `meta.dofs`) and the
/// columns' count, `meta.dofs` checked to be the scene's moving bodies (as
/// [`Joints::read`]), so a law's `q_a` is never another body's (rung Z.6).
fn law_columns(
    meta: &Json,
    path: &Path,
    scene: &Scene,
    list: &[involve_scene::tendons::TendonLaw],
) -> Result<(usize, Vec<usize>), TurnsError> {
    let dofs = names(meta, path, "dofs")?;
    // rung AC.8: once a coordinate where the file has `meta.coords`
    let (moving, _) = want_dofs(meta, path, scene)?;
    if dofs != moving {
        return Err(refuse(
            path,
            format!(
                "meta.dofs is not the scene's moving bodies ({} bodies against the scene's {})",
                dofs.len(),
                moving.len()
            ),
        ));
    }
    // the reader holds body_a to a body with one coordinate, so it is among
    // the moving bodies
    let cols = list
        .iter()
        .map(|l| {
            dofs.iter().position(|d| *d == l.body_a).ok_or_else(|| {
                refuse(
                    path,
                    format!(
                        "law {:?}'s body_a {:?} is not among meta.dofs",
                        l.name, l.body_a
                    ),
                )
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok((dofs.len(), cols))
}

/// Each pin's and slot's reaction, frame by frame, from a run's
/// `tendon.npz` (`pin_reaction`, frames x 2 pins, two columns a pin side by
/// side, and `slot_reaction`, frames x slots, named by `meta.pins` and
/// `meta.slots`; `docs/outputs.md`, rung W.4) - what `/api/turns?pins=1`
/// adds as its last fields (rung W.6, 1.13.0, goal-v1.13.0's item 6, its
/// server half): the app names a pin under the pointer with its reaction
/// and plots and exports each component, as it does a spring's force.
///
/// **Why from this file.**  A reaction is the solver's multiplier: no
/// body's pose gives it.  The app shows the solver's numbers, never a
/// second reckoning, and the directions they are along travel with them
/// (each meta entry's `normals`: a pin's two, fixed for the run, a slot's
/// one at the scene's pose, which turns with `body_b`).  Nothing is added
/// to any file (ground rule 1).
///
/// **What is checked.**  As [`Springs::read`], for two lists: `meta.pins`
/// must be the scene's `tendons.pins` and `meta.slots` its `tendons.slots`,
/// by name in order, each key only in a run with one of its kind (the
/// writer's rule, W.4), so a reaction is never shown on the wrong pin.
/// Unlike every earlier meta list, an entry is an object, `{name,
/// normals}`: a string `name` and `normals` exactly as many triples of
/// finite numbers as its kind has components (2 a pin, 1 a slot), or the
/// file is refused naming the entry.  The shapes are checked from the
/// headers before any data is read, and the two arrays within
/// [`crate::config::VIEW_FIELDS_MAX`].
#[derive(Clone, Debug, PartialEq)]
pub struct Pins {
    /// The number of frames.
    pub frames: usize,
    /// The pins (`meta.pins`, the scene's order).
    pub pins: Vec<PinEntry>,
    /// The slots (`meta.slots`, the scene's order).
    pub slots: Vec<PinEntry>,
    /// The pins' reactions (N), frames x (2 x pins): a pin's two columns
    /// side by side, along its two normals.
    pub pin_reaction: Vec<f64>,
    /// The slots' reactions (N), frames x slots, along each slot's normal.
    pub slot_reaction: Vec<f64>,
}

/// A pin or a slot as `meta.pins` / `meta.slots` names it (rung W.4): its
/// scene `name` and its `normals`, the unit directions its reaction's
/// components are along, in the world at the scene's pose.
#[derive(Clone, Debug, PartialEq)]
pub struct PinEntry {
    /// The scene's name for it.
    pub name: String,
    /// Its normals: a pin's two, a slot's one.
    pub normals: Vec<[f64; 3]>,
}

/// A pin's reaction components (`pin_reaction`'s columns a pin, W.4).
const PIN_COMPONENTS: usize = 2;

/// A slot's reaction components (`slot_reaction`'s columns a slot, W.4).
const SLOT_COMPONENTS: usize = 1;

impl Pins {
    /// Reads the pins' and slots' series of a run of `scene` from its
    /// `tendon.npz`, which must hold `frames` frames (the trajectory's).
    ///
    /// # Errors
    ///
    /// As [`Turns::read`]; or `meta.pins` / `meta.slots` is not the scene's
    /// pins / slots, or an entry is not `{name, normals}` as its kind has
    /// them.
    pub fn read(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
    ) -> Result<Pins, TurnsError> {
        Self::read_within(src, label, scene, frames, crate::config::VIEW_FIELDS_MAX)
    }

    /// [`Pins::read`] with the bytes the two arrays may take given, so the
    /// bound is tested at its edge without a file of its size.
    ///
    /// # Errors
    ///
    /// As [`Pins::read`], `max` in place of the viewer's bound.
    pub fn read_within(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
        max: u64,
    ) -> Result<Pins, TurnsError> {
        let td = scene.tendons.as_ref();
        let want_pins: Vec<&str> = td
            .map_or(&[][..], |t| t.pins.as_slice())
            .iter()
            .map(|p| p.name.as_str())
            .collect();
        let want_slots: Vec<&str> = td
            .map_or(&[][..], |t| t.slots.as_slice())
            .iter()
            .map(|s| s.name.as_str())
            .collect();
        let (mut z, meta) = open(src, label)?;
        let path = label;
        let pins = entries(&meta, path, "pins", "pins", PIN_COMPONENTS, &want_pins)?;
        let slots = entries(&meta, path, "slots", "slots", SLOT_COMPONENTS, &want_slots)?;
        let (np, ns) = (pins.len(), slots.len());
        if np + ns == 0 {
            return Ok(Pins {
                frames,
                pins,
                slots,
                pin_reaction: Vec::new(),
                slot_reaction: Vec::new(),
            });
        }
        let columns = PIN_COMPONENTS * np + SLOT_COMPONENTS * ns;
        let bytes = (frames as u64)
            .saturating_mul(columns as u64)
            .saturating_mul(8);
        if bytes > max {
            return Err(refuse(
                path,
                format!(
                    "{frames} frames of {np} pins' and {ns} slots' reactions take {bytes} bytes, \
                     more than the viewer's {max}"
                ),
            ));
        }
        array_f64(&mut z, path, "t", &[frames])?;
        // each array only in a run with one of its kind (the writer's rule,
        // W.4): its absence there is the header's refusal, naming it
        let pin_reaction = if np > 0 {
            array_f64(&mut z, path, "pin_reaction", &[frames, PIN_COMPONENTS * np])?
        } else {
            Vec::new()
        };
        let slot_reaction = if ns > 0 {
            array_f64(
                &mut z,
                path,
                "slot_reaction",
                &[frames, SLOT_COMPONENTS * ns],
            )?
        } else {
            Vec::new()
        };
        Ok(Pins {
            frames,
            pins,
            slots,
            pin_reaction,
            slot_reaction,
        })
    }

    /// The numbers one frame takes in an answer (two a pin, one a slot).
    #[must_use]
    pub fn per_frame(&self) -> usize {
        PIN_COMPONENTS * self.pins.len() + SLOT_COMPONENTS * self.slots.len()
    }

    /// `/api/turns?pins=1`'s last fields for frames `start .. start +
    /// count` (clamped to the run): `pins` for a run with a pin, `slots` for
    /// one with a slot (neither for a run with none, whose answer is then
    /// what it was), each `[{name, normals, reaction}]`: `normals` the
    /// meta's, `reaction` a series a normal (a pin's two, a slot's one),
    /// the component along it a frame (null for one not finite, which the
    /// solver does not write).
    #[must_use]
    pub fn fields(&self, start: usize, count: usize) -> Vec<(String, Json)> {
        let mut out = Vec::new();
        for (key, list, v, k) in [
            ("pins", &self.pins, &self.pin_reaction, PIN_COMPONENTS),
            ("slots", &self.slots, &self.slot_reaction, SLOT_COMPONENTS),
        ] {
            if !list.is_empty() {
                out.push((
                    key.to_string(),
                    entries_json(list, v, k, self.frames, start, count),
                ));
            }
        }
        out
    }
}

/// The meta's list `key` of `{name, normals}` entries (rung W.4), which must
/// name `want` in order, each with `k` normals of finite numbers: absent
/// in a run with none of its kind (the writer's rule), so a scene with none
/// whose file has no list reads as none.
fn entries(
    meta: &Json,
    path: &Path,
    key: &str,
    noun: &str,
    k: usize,
    want: &[&str],
) -> Result<Vec<PinEntry>, TurnsError> {
    let absent = meta.get(key).is_none();
    let entries = match meta.get(key) {
        None => &[][..],
        Some(Json::Array(a)) => a.as_slice(),
        Some(v) => {
            return Err(refuse(
                path,
                format!("meta.{key} is {}, not a list", v.type_name()),
            ));
        }
    };
    if entries.len() != want.len() {
        return Err(refuse(
            path,
            format!(
                "meta.{key} is not the scene's {noun} ({} {noun} against the scene's {}{})",
                entries.len(),
                want.len(),
                if absent {
                    format!("; the file has no meta.{key}")
                } else {
                    String::new()
                }
            ),
        ));
    }
    let mut out = Vec::with_capacity(entries.len());
    for (i, (e, w)) in entries.iter().zip(want).enumerate() {
        let name = e.get("name").and_then(Json::as_str).ok_or_else(|| {
            refuse(
                path,
                format!("meta.{key}[{i}] is not an object with a string name"),
            )
        })?;
        if name != *w {
            return Err(refuse(
                path,
                format!(
                    "meta.{key} is not the scene's {noun} ({key}[{i}] is {name:?}, the scene's {w:?})"
                ),
            ));
        }
        let normals = match e.get("normals") {
            Some(Json::Array(list)) if list.len() == k => {
                list.iter().map(triple).collect::<Option<Vec<_>>>()
            }
            _ => None,
        }
        .ok_or_else(|| {
            refuse(
                path,
                format!(
                    "meta.{key}[{i}] ({name}): its normals are not {k} triples of finite numbers"
                ),
            )
        })?;
        out.push(PinEntry {
            name: name.to_string(),
            normals,
        });
    }
    Ok(out)
}

/// A normal of a meta entry (rung W.6): three finite numbers, or `None`.
fn triple(n: &Json) -> Option<[f64; 3]> {
    let Json::Array(parts) = n else {
        return None;
    };
    let v: Vec<f64> = parts.iter().filter_map(Json::as_f64).collect();
    match v[..] {
        [x0, x1, x2] if parts.len() == 3 && v.iter().all(|c| c.is_finite()) => Some([x0, x1, x2]),
        _ => None,
    }
}

/// One list's answer (rung W.6): `[{name, normals, reaction}]`, `reaction`
/// `k` series, column `j * k + c` of `v` (frames x `k` items) its item
/// `j`'s component `c`.
fn entries_json(
    list: &[PinEntry],
    v: &[f64],
    k: usize,
    frames: usize,
    start: usize,
    count: usize,
) -> Json {
    let end = start.saturating_add(count).min(frames);
    let start = start.min(end);
    let width = k * list.len();
    let vec3 = |n: &[f64; 3]| Json::Array(n.iter().map(|&x| Json::Float(x)).collect());
    Json::Array(
        list.iter()
            .enumerate()
            .map(|(j, item)| {
                let series = (0..k)
                    .map(|c| {
                        Json::Array(
                            (start..end)
                                .map(|f| match v.get(f * width + j * k + c) {
                                    Some(&x) if x.is_finite() => Json::Float(x),
                                    _ => Json::Null,
                                })
                                .collect(),
                        )
                    })
                    .collect();
                Json::Object(vec![
                    ("name".into(), Json::Str(item.name.clone())),
                    (
                        "normals".into(),
                        Json::Array(item.normals.iter().map(vec3).collect()),
                    ),
                    ("reaction".into(), Json::Array(series)),
                ])
            })
            .collect(),
    )
}

/// A series' answer for frames `start .. start + count` (clamped to the
/// run): `[{name, <a>, <b>, ...}]`, a value a frame each, null for one not
/// finite.
fn pair_json(
    names: &[String],
    frames: usize,
    cols: &[(&str, &[f64])],
    start: usize,
    count: usize,
) -> Json {
    let end = start.saturating_add(count).min(frames);
    let start = start.min(end);
    let n = names.len();
    let column = |v: &[f64], k: usize| {
        Json::Array(
            (start..end)
                .map(|f| match v.get(f * n + k) {
                    Some(&x) if x.is_finite() => Json::Float(x),
                    _ => Json::Null,
                })
                .collect(),
        )
    };
    Json::Array(
        names
            .iter()
            .enumerate()
            .map(|(k, name)| {
                let mut o = vec![("name".into(), Json::Str(name.clone()))];
                o.extend(cols.iter().map(|(key, v)| ((*key).into(), column(v, k))));
                Json::Object(o)
            })
            .collect(),
    )
}

/// The force laws' columns (rung AD.6, goal-v1.20.0's item 5):
/// tendon.npz's `FORCE_FIELDS` (rungs AD.4 and AD.5,
/// `crates/output/src/tendon.rs`), in the file's order.
const FORCE_PAIR: Pair = Pair {
    key: "forces",
    noun: "force laws",
    what: "force and length",
    arrays: &["force_law_force", "force_law_length"],
    widths: &[1, 1],
    absent_is_none: false,
};

/// Each force law's force and length, frame by frame, from a run's
/// `tendon.npz` (`force_law_force` and `force_law_length`, frames x
/// `meta.forces`; `docs/outputs.md`, rungs AD.4 and AD.5) - what
/// `/api/turns?forces=1` adds as its last field (rung AD.6, 1.20.0): the
/// app names a magnet, a damper or a bumper under the pointer with its
/// force, plots it and exports it, as it does a spring's.
///
/// **Why from this file.**  A force law's length the app could work out
/// from its two ends' places, but not its force (a damper's and a bumper's
/// need the rate over the step, a bumper's its free length at the lay); the
/// solver writes both, and the app shows its numbers, never a second
/// reckoning.  Nothing is added to any file (ground rule 1).
///
/// **What is checked.**  As [`Springs::read`], with `meta.forces` a list of
/// `{name, kind}` objects (AD.5): each entry must be the scene's
/// `tendons.forces` entry at its place, by name and by kind, so a force is
/// never shown on the wrong law; a run with none writes neither array nor
/// `meta.forces`, so a scene with none whose file has none reads as none,
/// and a scene with one whose file has none is refused naming the file. The
/// shapes are checked from the headers before any data is read, and the two
/// arrays within [`crate::config::VIEW_FIELDS_MAX`].
#[derive(Clone, Debug, PartialEq)]
pub struct Forces {
    /// The number of frames.
    pub frames: usize,
    /// The force laws (`meta.forces`' names, the scene's order).
    pub names: Vec<String>,
    /// Each one's force along its line (N, positive a pull: a bumper's push
    /// negative), frames x force laws.
    pub force: Vec<f64>,
    /// Each one's length between its two points (m: a magnet's gap), frames
    /// x force laws.
    pub length: Vec<f64>,
}

impl Forces {
    /// Reads the force laws' series of a run of `scene` from its
    /// `tendon.npz`, which must hold `frames` frames (the trajectory's).
    ///
    /// # Errors
    ///
    /// As [`Turns::read`]; or `meta.forces` is not the scene's force laws
    /// by name and kind.
    pub fn read(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
    ) -> Result<Forces, TurnsError> {
        Self::read_within(src, label, scene, frames, crate::config::VIEW_FIELDS_MAX)
    }

    /// [`Forces::read`] with the bytes the two arrays may take given, so
    /// the bound is tested at its edge without a file of its size.
    ///
    /// # Errors
    ///
    /// As [`Forces::read`], `max` in place of the viewer's bound.
    pub fn read_within(
        src: Src<'_>,
        label: &Path,
        scene: &Scene,
        frames: usize,
        max: u64,
    ) -> Result<Forces, TurnsError> {
        let list = scene
            .tendons
            .as_ref()
            .map_or(&[][..], |t| t.forces.as_slice());
        let want: Vec<String> = list.iter().map(|f| f.name.clone()).collect();
        let kinds: Vec<&str> = list.iter().map(|f| f.law.kind()).collect();
        let mut cols = kinded_read(src, label, frames, max, &want, Some(&kinds), &FORCE_PAIR)?;
        let length = cols.cols.pop().unwrap_or_default();
        let force = cols.cols.pop().unwrap_or_default();
        Ok(Forces {
            frames,
            names: cols.names,
            force,
            length,
        })
    }

    /// The numbers one frame takes in an answer (a force and a length a
    /// force law).
    #[must_use]
    pub fn per_frame(&self) -> usize {
        2 * self.names.len()
    }

    /// `/api/turns?forces=1`'s `forces` for frames `start .. start + count`
    /// (clamped to the run): `[{name, force, length}]`, `force` and `length`
    /// a value a frame (null for one not finite, which the solver does not
    /// write).
    #[must_use]
    pub fn json(&self, start: usize, count: usize) -> Json {
        pair_json(
            &self.names,
            self.frames,
            &[("force", &self.force), ("length", &self.length)],
            start,
            count,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The springs' bound at its edge (rung F.4): the smoke subset's spring
    /// run (one spring) reads within the bytes its two arrays take, and is
    /// refused one byte under them, naming the file, the frames, the springs
    /// and the bytes, before any array is read.
    #[test]
    fn the_springs_series_holds_to_its_bound_at_its_edge() {
        // the run's outputs, and its scene, docs/examples/10-spring's since
        // rung AN.3 (`involve_testkit::smoke_scene`)
        let dir = involve_testkit::smoke_dir().join("T1/spring");
        let sc = Scene::load(involve_testkit::smoke_scene("T1/spring")).unwrap();
        let path = dir.join(TENDON);
        let (z, _) = open(Src::File(&path), &path).unwrap();
        let mut z = z;
        let (_, shape) = z.header("t").unwrap();
        let frames = shape[0];
        let ns = sc.tendons.as_ref().unwrap().springs.len();
        let bytes = (frames * 2 * ns * 8) as u64;
        let s = Springs::read_within(Src::File(&path), &path, &sc, frames, bytes).unwrap();
        assert_eq!(s.names, ["return"]);
        assert_eq!((s.force.len(), s.length.len()), (frames * ns, frames * ns));
        assert_eq!(s.per_frame(), 2 * ns);
        let e = Springs::read_within(Src::File(&path), &path, &sc, frames, bytes - 1).unwrap_err();
        for word in [
            path.display().to_string(),
            format!("{frames} frames of {ns} springs"),
            format!("{bytes} bytes"),
            format!("viewer's {}", bytes - 1),
        ] {
            assert!(e.0.contains(&word), "{word} in {}", e.0);
        }
        // the viewer's own bound takes it
        assert_eq!(
            Springs::read(Src::File(&path), &path, &sc, frames).unwrap(),
            s
        );
        // a frame count the file does not hold is refused by name
        let e = Springs::read(Src::File(&path), &path, &sc, frames + 1).unwrap_err();
        assert!(e.0.contains("float64"), "{}", e.0);
    }

    /// The answer's columns over a window, clamped to the run, and a value
    /// that is not finite answered as null.
    #[test]
    fn the_springs_json_is_a_column_a_spring() {
        let s = Springs {
            frames: 3,
            names: vec!["a".into(), "b".into()],
            force: vec![1.0, 2.0, 3.0, f64::NAN, 5.0, 6.0],
            length: vec![0.1, 0.2, 0.3, 0.4, 0.5, 0.6],
        };
        let j = involve_scene::json::dumps(
            &s.json(1, 99),
            &involve_scene::json::DumpOptions::compact(),
        );
        assert_eq!(
            j,
            r#"[{"name": "a", "force": [3.0, 5.0], "length": [0.3, 0.5]}, {"name": "b", "force": [null, 6.0], "length": [0.4, 0.6]}]"#
        );
    }
}
