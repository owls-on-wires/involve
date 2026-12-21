//! The server's endpoints (`ui/server/app.py`), as a function from a
//! request (method, path, query) to a reply, so every endpoint is tested
//! without a socket and the HTTP layer ([`crate::server`]) only carries
//! bytes.
//!
//! ```text
//! GET /api/runs                          every run under the roots
//! GET /api/run?run=ID                    one run's scene summary and time axis; &chain=1
//!                                        adds each body's parent (rung M.4b); &looks=1
//!                                        each body's and cable's scene colour (rung F.4);
//!                                        &display=1 each tendon cord's width (rung AH.4)
//!                                        and each body's shape (rung AH.8)
//! GET /api/frames?run=ID&start=I&count=N a chunk of frames (binary, IVF1)
//! GET /api/mesh?run=ID&body=NAME&faces=B a body's mesh (binary, IVM1)
//! GET /api/events?run=ID                 events.csv as JSON; &cords=1 adds each event's
//!                                        tendon cord (rung M.4a)
//! GET /api/summary?run=ID                summary.md as text
//! GET /api/nodes?run=ID                  the tendon cords' nodes, body frames (rung N.4);
//!                                        &bends=1 adds each via's bend radius (rung N.3);
//!                                        &springs=1 the springs (rung E.3), &looks=1 with
//!                                        it their sizes and colours (rung F.4); &twists=1
//!                                        the twisted segments (rung J.5); a runner as one,
//!                                        with its guide, and bears_on (rung K.7);
//!                                        &couplings=1 the couplings (rung U.6); &pins=1
//!                                        the pins and the slots (rung W.6); &screws=1
//!                                        the screws, &joint_springs=1 the joint springs
//!                                        (rung X.6); &contacts=1 the contacts, their
//!                                        guides and mu (rung Y.7); &laws=1 the laws,
//!                                        a's axis, the profile as drawn and the
//!                                        follower's point (rung Z.6); &forces=1
//!                                        the force laws, their ends and law
//!                                        parameters, with &looks=1 their colours
//!                                        (rung AD.6); &stops=1 the stops, their
//!                                        bodies and both faces (rung AH.1); &display=1
//!                                        each kind's display fields (rung AH.4); &draw=1
//!                                        each entry's scene `draw` (rung AN.8); &form=1
//!                                        each spring's drawn form (rung AN.9); &sizes=1
//!                                        each slot's, contact's, law's, force law's and
//!                                        coupling's sizes from the scene (rung AN.10);
//!                                        &loads=1 the loads, their bodies, points and
//!                                        force tables (rung AN.11)
//! GET /api/turns?run=ID&start=I&count=N  each wrap's angle and drum's wound length a frame,
//!                                        from tendon.npz (rung N.3); &joints=1 adds each
//!                                        joint's drive and each stop's force (rung N.6);
//!                                        &springs=1 each spring's force and length (F.4);
//!                                        &twists=1 each twisted segment's angle and length (J.5);
//!                                        &runners=1 each runner's place, normal force and
//!                                        friction (K.7); &couplings=1 each coupling's
//!                                        force, d and loss (U.6); &pins=1 each pin's and
//!                                        slot's reaction (W.6); &screws=1 each screw's turn
//!                                        and friction torque, &joint_springs=1 each joint
//!                                        spring's moment and coordinate (X.6);
//!                                        &contacts=1 each contact's normal, friction,
//!                                        gap and point (Y.7); &laws=1 each law's force,
//!                                        gap, friction and wrapped q_a (Z.6);
//!                                        &reactions=1 each body's joint reaction,
//!                                        force and moment (AA.6); &coords=1 each
//!                                        body of more than one coordinate's q and v
//!                                        (AC.8); &forces=1 each force law's force
//!                                        and length (AD.6)
//! GET /api/status                        the server's bounds and load (rung V.5)
//! GET /                                  the web app (compiled in), if built
//! ```
//!
//! Rung V.5 bounds every answer ([`crate::config`]): a URL, its query and
//! a run id past their sizes are refused (414, 400) before anything is
//! read; an answer not produced within its time is 503 with `Retry-After`
//! (what was loaded stays, so the request asked again goes on from there);
//! a decimation the gate cannot take now is 503 with `Retry-After`; a
//! run's frames or text files past what the viewer holds in memory are
//! refused (422) naming the numbers.
//!
//! The answers are the Python server's to the byte: the JSON as FastAPI
//! writes it (`ensure_ascii=False`, no spaces, Python's float repr), the
//! same status codes and `{"detail": ...}` bodies for a bad id (400), an
//! unknown run or body (404), a file outside the roots (403), a frame past
//! the end (416), a run whose files this reader refuses (422), and
//! FastAPI's validation errors for a missing or malformed query parameter
//! (422, pydantic's wording).  Two messages are this reader's own: a
//! scene's or trajectory's refusal (422) quotes the Rust reader, whose
//! words are not Python's, and a broken run in the listing names the
//! error the same way.  `/api/docs` (FastAPI's generated OpenAPI page) is
//! not served.
//!
//! Every handler that touches a file goes through the index (an id is a
//! key, never a path) or `paths::check` (a scene's mesh), and every file
//! is opened read-only: nothing is ever written under a root.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use involve_container::Container;
use involve_scene::Scene;
use involve_scene::json::{DumpOptions, Json, dumps};

use crate::config::{self, Config};
use crate::frames::{self, record_bytes};
use crate::index::{Index, Kind, Run, scene_of};
use crate::meshes::{
    DISPLAY_FACES, MeshCache, ServeError, mtime_ns, stl_face_count, stl_face_count_bytes,
};
use crate::paths::{Refused, check, relpath, text};
use crate::py::{pydantic_int, str_repr};
use crate::traj::{TrajectoryError, TrajectoryView};
use crate::turns::{
    Contacts, Coords, Couplings, Forces, JointSprings, Joints, Laws, Pins, Rates, Reactions,
    Runners, Screws, Springs, TENDON, Turns, TurnsError, Twists,
};

/// Body colours by kind (`app.KIND_COLOURS`): the one place they are set
/// (the app reads them from the summary).  Fixed parts recede (grey), the
/// moving kinds stand apart.  The screw (rung X.6, 1.14.0) follows the
/// five protocol 1 always lists, and after it the joints of more than one
/// coordinate (rung AC.8, 1.19.0: the ball, the cylindrical, the
/// universal; the tendon mode's free body is drawn as the particle
/// solver's); the summary's `kind_colours` lists each of these only for a
/// scene with a body of its kind (`ALWAYS_LISTED`), so every answer of a
/// scene without one is what it was, byte for byte (the 150 frozen
/// responses hold five of them).
pub const KIND_COLOURS: [(&str, &str); 9] = [
    ("fixed", "#8a8f98"),
    ("free", "#e0a040"),
    ("slide", "#4f8fd8"),
    ("hinge", "#5cb85c"),
    ("driven", "#c060c0"),
    (SCREW_KIND, "#d0782c"),
    ("ball", "#d05a78"),
    ("cylindrical", "#3fa8a8"),
    ("universal", "#9a8a30"),
];

/// The [`KIND_COLOURS`] entries every summary lists (protocol 1's five);
/// each later one is listed only in a scene with a body of its kind.
const ALWAYS_LISTED: usize = 5;

/// `/api/nodes`' integer parameters and their defaults, in the order its
/// handler reads them by index (rung X.6 named the list, its ninth and
/// tenth the screws' and joint springs'; rung Y.7 the contacts'; rung
/// Z.6 the laws'; rung AD.6 the force laws'; rung AH.1 the stops'; rung
/// AH.4 the display fields'; rung AN.8 the `draw` switches'; rung AN.9 the
/// springs' drawn `form`; rung AN.10 the sizes from the scene; rung AN.11
/// its last, the loads).
const NODES_PARAMS: [(&str, Option<i64>); 17] = [
    ("bends", Some(0)),
    ("springs", Some(0)),
    ("looks", Some(0)),
    ("twists", Some(0)),
    ("couplings", Some(0)),
    ("pins", Some(0)),
    ("screws", Some(0)),
    ("joint_springs", Some(0)),
    ("contacts", Some(0)),
    ("laws", Some(0)),
    ("forces", Some(0)),
    ("stops", Some(0)),
    ("display", Some(0)),
    ("draw", Some(0)),
    ("form", Some(0)),
    ("sizes", Some(0)),
    ("loads", Some(0)),
];

/// `/api/turns`' integer parameters and their defaults, in the order its
/// handler reads them by index (rung X.6 named the list; rung Y.7 the
/// contacts'; rung Z.6 the laws'; rung AA.6 the reactions'; rung AC.8 the
/// coordinates'; rung AD.6 its last, the force laws').
const TURNS_PARAMS: [(&str, Option<i64>); 16] = [
    ("start", Some(0)),
    ("count", None),
    ("joints", Some(0)),
    ("rates", Some(0)),
    ("springs", Some(0)),
    ("twists", Some(0)),
    ("runners", Some(0)),
    ("couplings", Some(0)),
    ("pins", Some(0)),
    ("screws", Some(0)),
    ("joint_springs", Some(0)),
    ("contacts", Some(0)),
    ("laws", Some(0)),
    ("reactions", Some(0)),
    ("coords", Some(0)),
    ("forces", Some(0)),
];

/// The screw's kind (rung X.6): the first [`KIND_COLOURS`] entry the
/// summary lists only for a scene that has one.
const SCREW_KIND: &str = "screw";

/// The summary's `kind_colours` for a scene whose bodies' kinds are
/// `kinds` (rung X.6; rung AC.8 the joints of more than one coordinate):
/// every entry of [`KIND_COLOURS`] in its order, each past
/// [`ALWAYS_LISTED`] only when one of `kinds` is it.
fn kind_colours<'a>(kinds: impl Iterator<Item = &'a str>) -> Json {
    let present: Vec<&str> = kinds.collect();
    Json::Object(
        KIND_COLOURS
            .iter()
            .enumerate()
            .filter(|(i, (k, _))| *i < ALWAYS_LISTED || present.contains(k))
            .map(|(_, (k, c))| ((*k).to_string(), Json::Str((*c).into())))
            .collect(),
    )
}
/// The particle solver's per-point contact states (`solver.C_FREE ...
/// C_SLIP = 0 .. 4`; the Python server reads them from solver.py's source).
pub const CONTACT_STATES: [(i64, &str); 5] = [
    (0, "free"),
    (1, "fixed"),
    (2, "pin"),
    (3, "stick"),
    (4, "slip"),
];
/// A chunk's size: ~1 MB of records - a few hundred frames of a ladder
/// scene, tens of a many-body one's - so the first chunk arrives in well under a second
/// over a forwarded port and playback starts while the rest stream.  A
/// request may ask for more, up to `MAX_CHUNK_BYTES`.
pub const CHUNK_BYTES: usize = 1 << 20;
/// The largest chunk a request may ask for.
pub const MAX_CHUNK_BYTES: usize = 16 << 20;
/// The time axis is sent in full in the summary (the scrubber's ticks) up
/// to this many frames; beyond, t0 / t1 / output rate describe it.
pub const T_AXIS_MAX: usize = 200_000;
/// Trajectories held loaded (LRU).
pub const VIEWS_KEPT: usize = 4;
/// The most numbers one `/api/turns` answer carries (frames x the run's
/// wraps and drums; rung N.3): about 20 MB of JSON at Python's float repr,
/// so an answer is bounded whatever `count` asks.  The app asks for a
/// frame chunk's worth at a time (mk2's cycle: 18 numbers a frame).
pub const TURNS_VALUES_MAX: usize = 1 << 20;
/// Scenes held loaded (LRU).
pub const SCENES_KEPT: usize = 16;
const OCTET: &str = "application/octet-stream";
const JSON: &str = "application/json";

/// One reply: status, content type, extra headers, body.
#[derive(Clone, Debug)]
pub struct Reply {
    /// The HTTP status.
    pub status: u16,
    /// The `content-type`.
    pub content_type: String,
    /// Other headers, as the Python server sends them (`x-involve-*`,
    /// `cache-control`, `etag`, `allow`).
    pub headers: Vec<(String, String)>,
    /// The body.
    pub body: Arc<Vec<u8>>,
}

impl Reply {
    fn new(status: u16, content_type: &str, body: Vec<u8>) -> Reply {
        Reply {
            status,
            content_type: content_type.into(),
            headers: Vec::new(),
            body: Arc::new(body),
        }
    }

    fn json(status: u16, v: &Json) -> Reply {
        if has_non_finite(v) {
            // json.dumps(allow_nan=False) raises: Starlette's 500
            return Reply::new(
                500,
                "text/plain; charset=utf-8",
                b"Internal Server Error".to_vec(),
            );
        }
        Reply::new(status, JSON, dumps(v, &DumpOptions::fastapi()).into_bytes())
    }

    fn detail(status: u16, msg: impl Into<String>) -> Reply {
        Reply::json(
            status,
            &Json::Object(vec![("detail".into(), Json::Str(msg.into()))]),
        )
    }

    fn header(mut self, k: &str, v: impl Into<String>) -> Reply {
        self.headers.push((k.into(), v.into()));
        self
    }
}

fn has_non_finite(v: &Json) -> bool {
    match v {
        Json::Float(x) => !x.is_finite(),
        Json::Array(a) => a.iter().any(has_non_finite),
        Json::Object(o) => o.iter().any(|(_, x)| has_non_finite(x)),
        _ => false,
    }
}

/// A refusal on the way to a reply: the reply it makes.
struct Stop(Reply);

impl From<Refused> for Stop {
    fn from(e: Refused) -> Stop {
        Stop(Reply::detail(403, e.0))
    }
}

impl From<TrajectoryError> for Stop {
    fn from(e: TrajectoryError) -> Stop {
        Stop(Reply::detail(422, e.0))
    }
}

type R<T> = Result<T, Stop>;

/// A frame record's size ([`record_bytes`]) or the refusal of a trajectory
/// whose bodies and cables add up to a record no `usize` holds (rung V.2:
/// sized from the file's word, and divided by).  A size it returns is never
/// 0.
fn sized(rec: Option<usize>, file: &str) -> R<usize> {
    rec.filter(|&b| b > 0).ok_or_else(|| {
        Stop::from(TrajectoryError(format!(
            "{file}: the bodies and cables of the meta make a frame record larger than any file holds"
        )))
    })
}

/// A small least-recently-used map.
struct Lru<K, V> {
    items: Vec<(K, V)>,
    cap: usize,
}

impl<K: PartialEq, V: Clone> Lru<K, V> {
    fn get(&mut self, k: &K) -> Option<V> {
        let i = self.items.iter().position(|(kk, _)| kk == k)?;
        let e = self.items.remove(i);
        let v = e.1.clone();
        self.items.push(e);
        Some(v)
    }

    fn put(&mut self, k: K, v: V) {
        self.items.retain(|(kk, _)| *kk != k);
        self.items.push((k, v));
        while self.items.len() > self.cap {
            self.items.remove(0);
        }
    }
}

type FileKey = (PathBuf, u64, i128);

/// What `/api/turns` joins to the turns (rung N.6's `joints`, rung M.6's
/// `rates`), named so a call site says which is which.
#[derive(Clone, Copy, Debug)]
struct Joined {
    /// `&joints=1`: each moving body's drive and each stop's force.
    joints: bool,
    /// `&rates=1` (with `joints`): each moving body's rate.
    rates: bool,
    /// `&springs=1` (rung F.4) and `&twists=1` (rung J.5): each spring's
    /// force and length, each twisted segment's angle and length.
    items: Items,
    /// `&runners=1` (rung K.7) and `&couplings=1` (rung U.6).
    solved: Solved,
}

/// The series of the solver's own unknowns `/api/turns` adds after the
/// scene's items, each a last field (`runners`, then `couplings`): a struct
/// of their own so a call site names them.
#[derive(Clone, Copy, Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each a query parameter the endpoint reads, named at its call site"
)]
struct Solved {
    /// `&runners=1` (rung K.7): each runner's place, normal force and
    /// friction (after `twists`).
    runners: bool,
    /// `&couplings=1` (rung U.6): each coupling's force, d and loss (after
    /// `runners`).
    couplings: bool,
    /// `&pins=1` (rung W.6): each pin's and slot's reaction (after
    /// `couplings`).
    pins: bool,
    /// `&screws=1` (rung X.6): each screw's turn and friction torque
    /// (after `pins`).
    screws: bool,
    /// `&joint_springs=1` (rung X.6): each joint spring's moment and
    /// coordinate (after `screws`).
    joint_springs: bool,
    /// `&contacts=1` (rung Y.7): each contact's normal force, friction,
    /// gap and point (after `joint_springs`).
    contacts: bool,
    /// `&laws=1` (rung Z.6): each law's force, gap, friction and wrapped
    /// `q_a` (after `contacts`).
    laws: bool,
    /// `&reactions=1` (rung AA.6): each body's joint reaction, force and
    /// moment (after `laws`, so after `runners`).
    reactions: bool,
    /// `&coords=1` (rung AC.8): each body of more than one coordinate's `q`
    /// and `v` (after `reactions`).
    coords: bool,
    /// `&forces=1` (rung AD.6): each force law's force and length (after
    /// `coords`, so after every field asked).
    forces: bool,
}

/// What `/api/nodes` adds after the scene's items, each a last field
/// (`couplings`, then `pins` and `slots`, then `screws`, then
/// `joint_springs`): rung U.6's couplings, rung W.6's pins and slots and
/// rung X.6's screws and joint springs, the bodies' ties and joints beside
/// their chains.  A struct of their own so a call site names them.
#[derive(Clone, Copy, Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each a query parameter the endpoint reads, named at its call site"
)]
struct Ties {
    /// `&couplings=1` (rung U.6).
    couplings: bool,
    /// `&pins=1` (rung W.6).
    pins: bool,
    /// `&screws=1` (rung X.6).
    screws: bool,
    /// `&joint_springs=1` (rung X.6).
    joint_springs: bool,
    /// `&contacts=1` (rung Y.7): the contacts, after `joint_springs`.
    contacts: bool,
    /// `&laws=1` (rung Z.6): the laws, after `contacts`.
    laws: bool,
    /// `&forces=1` (rung AD.6): the force laws, after `laws` (with
    /// `&looks=1` each one's colour).
    forces: bool,
    /// `&stops=1` (rung AH.1): the stops, after `forces`.
    stops: bool,
    /// `&display=1` (rung AH.4): each kind's display fields, after every
    /// other field of its entries (not a field of the answer's own).
    display: bool,
    /// `&draw=1` (rung AN.8): each entry's scene `draw`, its last field.
    draw: bool,
    /// `&form=1` (rung AN.9): each spring's and joint spring's drawn form,
    /// its last fields (after `draw`).
    form: bool,
    /// `&sizes=1` (rung AN.10): each slot's, contact's, law's, force law's
    /// and coupling's sizes from the scene, its last fields (after `draw`).
    sizes: bool,
    /// `&loads=1` (rung AN.11): the loads, after `stops`.
    loads: bool,
}

/// The scene's items an answer adds after its cords' own, each a last
/// field (`springs`, then `twists`): rung E.3's springs and rung J.5's
/// twisted segments, on `/api/nodes` (the scene's) and `/api/turns` (the
/// run's series).  A struct of their own so a call site names them.
#[derive(Clone, Copy, Debug)]
struct Items {
    /// `&springs=1`.
    springs: bool,
    /// `&twists=1`.
    twists: bool,
}

/// `/api/turns`' last series as read ([`App::later_series`]), each `None`
/// when not asked.
struct Later {
    /// Rung X.6's screws.
    screws: Option<Arc<Screws>>,
    /// Rung X.6's joint springs.
    joint_springs: Option<Arc<JointSprings>>,
    /// Rung Y.7's contacts.
    contacts: Option<Arc<Contacts>>,
    /// Rung Z.6's laws.
    laws: Option<Arc<Laws>>,
    /// Rung AA.6's joints' reactions.
    reactions: Option<Arc<Reactions>>,
    /// Rung AC.8's coordinates of the bodies of more than one.
    coords: Option<Arc<Coords>>,
    /// Rung AD.6's force laws.
    forces: Option<Arc<Forces>>,
}

impl Later {
    /// The numbers one frame of them takes in an answer.
    fn per_frame(&self) -> usize {
        self.screws.as_ref().map_or(0, |s| s.per_frame())
            + self.joint_springs.as_ref().map_or(0, |s| s.per_frame())
            + self.contacts.as_ref().map_or(0, |c| c.per_frame())
            + self.laws.as_ref().map_or(0, |l| l.per_frame())
            + self.reactions.as_ref().map_or(0, |r| r.per_frame())
            + self.coords.as_ref().map_or(0, |c| c.per_frame())
            + self.forces.as_ref().map_or(0, |f| f.per_frame())
    }

    /// Their fields for frames `start .. start + count`, in order: rung
    /// X.6's screws' series, then the joint springs' (neither for a run
    /// with none), then rung Y.7's contacts', rung Z.6's laws', rung
    /// AA.6's reactions', rung AC.8's coordinates' and rung AD.6's force
    /// laws' (each `[]` for a run with none, as the springs' answer), each
    /// the last field when asked.
    fn fields(&self, start: usize, count: usize) -> Vec<(String, Json)> {
        let mut out = Vec::new();
        if let Some(sw) = &self.screws {
            out.extend(sw.fields(start, count));
        }
        if let Some(js) = &self.joint_springs {
            out.extend(js.fields(start, count));
        }
        if let Some(ct) = &self.contacts {
            out.push(("contacts".into(), ct.json(start, count)));
        }
        if let Some(lw) = &self.laws {
            out.push(("laws".into(), lw.json(start, count)));
        }
        if let Some(re) = &self.reactions {
            out.push(("reactions".into(), re.json(start, count)));
        }
        if let Some(co) = &self.coords {
            out.push(("coords".into(), co.json(start, count)));
        }
        if let Some(fo) = &self.forces {
            out.push(("forces".into(), fo.json(start, count)));
        }
        out
    }
}

/// The server's state: the roots, the run index, the loaded trajectories,
/// scenes and containers, the mesh cache, and the bounds it answers within.
pub struct App {
    /// The roots, real paths.
    pub roots: Vec<PathBuf>,
    index: Mutex<Index>,
    views: Mutex<Lru<FileKey, Arc<TrajectoryView>>>,
    turns: Mutex<Lru<FileKey, Arc<Turns>>>,
    joints: Mutex<Lru<FileKey, Arc<Joints>>>,
    rates: Mutex<Lru<FileKey, Arc<Rates>>>,
    springs: Mutex<Lru<FileKey, Arc<Springs>>>,
    twists: Mutex<Lru<FileKey, Arc<Twists>>>,
    runners: Mutex<Lru<FileKey, Arc<Runners>>>,
    couplings: Mutex<Lru<FileKey, Arc<Couplings>>>,
    pins: Mutex<Lru<FileKey, Arc<Pins>>>,
    screws: Mutex<Lru<FileKey, Arc<Screws>>>,
    joint_springs: Mutex<Lru<FileKey, Arc<JointSprings>>>,
    contacts: Mutex<Lru<FileKey, Arc<Contacts>>>,
    laws: Mutex<Lru<FileKey, Arc<Laws>>>,
    reactions: Mutex<Lru<FileKey, Arc<Reactions>>>,
    coords: Mutex<Lru<FileKey, Arc<Coords>>>,
    forces: Mutex<Lru<FileKey, Arc<Forces>>>,
    scenes: Mutex<Lru<FileKey, Arc<Scene>>>,
    containers: Mutex<Lru<FileKey, Arc<Container>>>,
    meshes: MeshCache,
    config: Config,
    in_flight: AtomicUsize,
}

thread_local! {
    /// When the answer this thread is producing must be done by
    /// ([`App::answer`]; none for [`App::handle`]): checked between the
    /// stages of an answer ([`on_time`]).
    static DEADLINE: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// Whether the answer in progress is still within its time; past it, the
/// 503 that says so (rung V.5).  Loading is checked between its stages,
/// never inside one: a stage done is kept (a trajectory opened, a field
/// loaded), so the same request asked again continues.
fn on_time(what: &str) -> R<()> {
    let late = DEADLINE.with(|d| d.get().is_some_and(|t| Instant::now() >= t));
    if late {
        return Err(Stop(
            Reply::detail(
                503,
                format!(
                    "{what}: not answered within the server's time for an answer; what was \
                     loaded is kept, so asking again goes on from there"
                ),
            )
            .header("retry-after", "1"),
        ));
    }
    Ok(())
}

/// Counts a request in flight while it lives.
struct InFlight<'a>(&'a AtomicUsize);

impl Drop for InFlight<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Containers held open (LRU): one open file each.
pub const CONTAINERS_KEPT: usize = 16;

fn file_key(p: &Path) -> std::io::Result<FileKey> {
    let m = std::fs::metadata(p)?;
    Ok((p.to_path_buf(), m.len(), mtime_ns(&m)))
}

/// One query parameter's validation failure, as pydantic reports it.
fn missing(name: &str) -> Json {
    Json::Object(vec![
        ("type".into(), Json::Str("missing".into())),
        (
            "loc".into(),
            Json::Array(vec![Json::Str("query".into()), Json::Str(name.into())]),
        ),
        ("msg".into(), Json::Str("Field required".into())),
        ("input".into(), Json::Null),
    ])
}

/// An integer query parameter with a lower bound: Ok(value) or the error.
fn int_param(name: &str, raw: &str, ge: i64) -> Result<Json, Json> {
    let loc = Json::Array(vec![Json::Str("query".into()), Json::Str(name.into())]);
    let Some(v) = pydantic_int(raw) else {
        return Err(Json::Object(vec![
            ("type".into(), Json::Str("int_parsing".into())),
            ("loc".into(), loc),
            (
                "msg".into(),
                Json::Str(
                    "Input should be a valid integer, unable to parse string as an integer".into(),
                ),
            ),
            ("input".into(), Json::Str(raw.into())),
        ]));
    };
    let below = match &v {
        Json::Int(i) => *i < ge,
        Json::BigInt(s) => s.starts_with('-'),
        _ => false,
    };
    if below {
        return Err(Json::Object(vec![
            ("type".into(), Json::Str("greater_than_equal".into())),
            ("loc".into(), loc),
            (
                "msg".into(),
                Json::Str(format!("Input should be greater than or equal to {ge}")),
            ),
            ("input".into(), Json::Str(raw.into())),
            (
                "ctx".into(),
                Json::Object(vec![("ge".into(), Json::Int(ge))]),
            ),
        ]));
    }
    Ok(v)
}

/// A non-negative JSON integer as usize, saturating (a `BigInt` is beyond any
/// count this server can hold).
fn as_count(v: &Json) -> usize {
    match v {
        Json::Int(i) => usize::try_from(*i).unwrap_or(usize::MAX),
        _ => usize::MAX,
    }
}

/// The query string's parameters as `urllib.parse.parse_qsl(qs,
/// keep_blank_values=True)` reads them: `&`-separated, `+` a space,
/// percent escapes decoded as UTF-8 (an invalid sequence replaced).
#[must_use]
pub fn parse_query(qs: &str) -> Vec<(String, String)> {
    qs.split('&')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (k, v) = p.split_once('=').unwrap_or((p, ""));
            (unquote(k, true), unquote(v, true))
        })
        .collect()
}

/// Percent-decoding (`unquote_plus` with `plus`).
#[must_use]
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "two hex digits: a * 16 + d is at most 255"
)]
pub fn unquote(s: &str, plus: bool) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c == b'%' && i + 2 < b.len() {
            let h = |x: u8| (x as char).to_digit(16);
            if let (Some(a), Some(d)) = (h(b[i + 1]), h(b[i + 2])) {
                out.push((a * 16 + d) as u8);
                i += 3;
                continue;
            }
        }
        out.push(if plus && c == b'+' { b' ' } else { c });
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The last value given for a parameter (Starlette's `QueryParams.get`).
fn param<'a>(q: &'a [(String, String)], k: &str) -> Option<&'a str> {
    q.iter()
        .rev()
        .find(|(kk, _)| kk == k)
        .map(|(_, v)| v.as_str())
}

/// Python's `X0[i] - position` then `quat_rotate_inv(q, v)`: R(q)^T v for
/// q = x y z w, in NumPy's operation order (the cross products' two
/// products rounded apart, no fused multiply-add), with Python's numeric
/// types: an int component is negated as an int (no -0.0) and then made a
/// float, as `np.array([-x, -y, -z])` makes it.
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
#[expect(
    clippy::cast_precision_loss,
    reason = "Python's float(-i): rounded to the nearest double"
)]
fn com_of(q: &[Json], v: [f64; 3]) -> Option<[f64; 3]> {
    if q.len() != 4 {
        return None;
    }
    let neg = |j: &Json| -> Option<f64> {
        Some(match j {
            Json::Int(i) => -(*i as f64),
            Json::Float(x) => -x,
            _ => return None,
        })
    };
    let u = [neg(&q[0])?, neg(&q[1])?, neg(&q[2])?];
    let w = q[3].as_f64()?;
    let cross = |a: [f64; 3], b: [f64; 3]| {
        let c0 = a[1] * b[2];
        let c0 = c0 - a[2] * b[1];
        let c1 = a[2] * b[0];
        let c1 = c1 - a[0] * b[2];
        let c2 = a[0] * b[1];
        let c2 = c2 - a[1] * b[0];
        [c0, c1, c2]
    };
    let c = cross(u, v);
    let t = [2.0 * c[0], 2.0 * c[1], 2.0 * c[2]];
    let ut = cross(u, t);
    Some([
        v[0] + w * t[0] + ut[0],
        v[1] + w * t[1] + ut[1],
        v[2] + w * t[2] + ut[2],
    ])
}

/// A scene's colour (rung F.3's `#rrggbb`, already checked by the scene's
/// reader) as `looks=1` answers it (rung F.4): the string, or null where the
/// scene gives none.
fn colour_json(c: Option<&str>) -> Json {
    c.map_or(Json::Null, |c| Json::Str(c.to_string()))
}

fn json_sub(a: &Json, b: &Json) -> Json {
    match (a, b) {
        (Json::Int(x), Json::Int(y)) => x.checked_sub(*y).map_or(Json::Null, Json::Int),
        _ => match (a.as_f64(), b.as_f64()) {
            (Some(x), Some(y)) => Json::Float(x - y),
            _ => Json::Null,
        },
    }
}

impl App {
    /// The server's state over `roots`, with a cache folder for the run
    /// index and decimated meshes if given (`create_app`); the roots are
    /// walked once now.  The bounds are [`Config::default`]'s.
    #[must_use]
    pub fn new(roots: &[PathBuf], cache_dir: Option<PathBuf>) -> App {
        App::with_config(roots, cache_dir, Config::default())
    }

    /// [`App::new`] with its bounds given.
    #[must_use]
    pub fn with_config(roots: &[PathBuf], cache_dir: Option<PathBuf>, config: Config) -> App {
        let mut index = Index::new(roots, cache_dir.clone());
        index.scan();
        App {
            roots: index.roots.clone(),
            index: Mutex::new(index),
            views: Mutex::new(Lru {
                items: Vec::new(),
                cap: VIEWS_KEPT,
            }),
            turns: Mutex::new(Lru {
                items: Vec::new(),
                cap: VIEWS_KEPT,
            }),
            joints: Mutex::new(Lru {
                items: Vec::new(),
                cap: VIEWS_KEPT,
            }),
            rates: Mutex::new(Lru {
                items: Vec::new(),
                cap: VIEWS_KEPT,
            }),
            springs: Mutex::new(Lru {
                items: Vec::new(),
                cap: VIEWS_KEPT,
            }),
            twists: Mutex::new(Lru {
                items: Vec::new(),
                cap: VIEWS_KEPT,
            }),
            runners: Mutex::new(Lru {
                items: Vec::new(),
                cap: VIEWS_KEPT,
            }),
            couplings: Mutex::new(Lru {
                items: Vec::new(),
                cap: VIEWS_KEPT,
            }),
            pins: Mutex::new(Lru {
                items: Vec::new(),
                cap: VIEWS_KEPT,
            }),
            screws: Mutex::new(Lru {
                items: Vec::new(),
                cap: VIEWS_KEPT,
            }),
            joint_springs: Mutex::new(Lru {
                items: Vec::new(),
                cap: VIEWS_KEPT,
            }),
            contacts: Mutex::new(Lru {
                items: Vec::new(),
                cap: VIEWS_KEPT,
            }),
            laws: Mutex::new(Lru {
                items: Vec::new(),
                cap: VIEWS_KEPT,
            }),
            reactions: Mutex::new(Lru {
                items: Vec::new(),
                cap: VIEWS_KEPT,
            }),
            coords: Mutex::new(Lru {
                items: Vec::new(),
                cap: VIEWS_KEPT,
            }),
            forces: Mutex::new(Lru {
                items: Vec::new(),
                cap: VIEWS_KEPT,
            }),
            scenes: Mutex::new(Lru {
                items: Vec::new(),
                cap: SCENES_KEPT,
            }),
            containers: Mutex::new(Lru {
                items: Vec::new(),
                cap: CONTAINERS_KEPT,
            }),
            meshes: MeshCache::new(cache_dir, config.decimation.clone()),
            config,
            in_flight: AtomicUsize::new(0),
        }
    }

    /// The bounds it answers within.
    #[must_use]
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// [`App::handle`] within the server's time for an answer
    /// ([`Config::response`], a decimation excepted): what the HTTP layer
    /// calls.  Counted in `/api/status`'s requests in flight.
    pub fn answer(&self, method: &str, path: &str, query: &str) -> Reply {
        self.in_flight.fetch_add(1, Ordering::SeqCst);
        let _counted = InFlight(&self.in_flight);
        let deadline = Instant::now().checked_add(self.config.response);
        let before = DEADLINE.with(|d| d.replace(deadline));
        let reply = self.handle(method, path, query);
        DEADLINE.with(|d| d.set(before));
        reply
    }

    fn lock_index(&self) -> std::sync::MutexGuard<'_, Index> {
        crate::sync::lock_or_reset(&self.index, Index::reset)
    }

    /// Answers one request: `method`, the decoded path, the raw query string.
    pub fn handle(&self, method: &str, path: &str, query: &str) -> Reply {
        if method != "GET" && method != "HEAD" {
            // every path is a route: the API's, or the app's mount at "/"
            return Reply::detail(405, "Method Not Allowed").header("allow", "GET, HEAD");
        }
        if let Err(Stop(reply)) = Self::within_limits(path, query) {
            return reply;
        }
        let q = parse_query(query);
        let r = match path {
            "/api/runs" => Ok(self.runs()),
            "/api/status" => Ok(self.status()),
            "/api/run" => self.with_run(
                &q,
                &[("chain", Some(0)), ("looks", Some(0)), ("display", Some(0))],
                |s, run, ints| {
                    let on = |k: usize| ints[k].as_ref().is_some_and(|v| as_count(v) > 0);
                    s.run_summary(&run, on(0), (on(1), on(2)))
                },
            ),
            "/api/frames" => self.with_run(
                &q,
                &[("start", Some(0)), ("count", None)],
                |s, run, ints| {
                    s.frames(
                        &run,
                        ints[0].as_ref().map_or(0, as_count),
                        ints[1].as_ref().map(as_count),
                    )
                },
            ),
            "/api/mesh" => self.mesh(&q),
            "/api/events" => self.with_run(&q, &[("cords", Some(0))], |s, run, ints| {
                let cords = ints[0].as_ref().is_some_and(|v| as_count(v) > 0);
                s.events(&run, cords)
            }),
            "/api/summary" => self.with_run(&q, &[], |s, run, _| s.summary(&run)),
            "/api/nodes" => self.with_run(&q, &NODES_PARAMS, |s, run, ints| {
                let on = |k: usize| ints[k].as_ref().is_some_and(|v| as_count(v) > 0);
                s.nodes(
                    &run,
                    on(0),
                    on(2),
                    Items {
                        springs: on(1),
                        twists: on(3),
                    },
                    Ties {
                        couplings: on(4),
                        pins: on(5),
                        screws: on(6),
                        joint_springs: on(7),
                        contacts: on(8),
                        laws: on(9),
                        forces: on(10),
                        stops: on(11),
                        display: on(12),
                        draw: on(13),
                        form: on(14),
                        sizes: on(15),
                        loads: on(16),
                    },
                )
            }),
            "/api/turns" => self.with_run(&q, &TURNS_PARAMS, |s, run, ints| {
                let on = |k: usize| ints[k].as_ref().is_some_and(|v| as_count(v) > 0);
                s.turns(
                    &run,
                    ints[0].as_ref().map_or(0, as_count),
                    ints[1].as_ref().map(as_count),
                    Joined {
                        joints: on(2),
                        rates: on(3),
                        items: Items {
                            springs: on(4),
                            twists: on(5),
                        },
                        solved: Solved {
                            runners: on(6),
                            couplings: on(7),
                            pins: on(8),
                            screws: on(9),
                            joint_springs: on(10),
                            contacts: on(11),
                            laws: on(12),
                            reactions: on(13),
                            coords: on(14),
                            forces: on(15),
                        },
                    },
                )
            }),
            _ => Ok(Self::static_file(path)),
        };
        r.unwrap_or_else(|Stop(reply)| reply)
    }

    /// The request's own bounds (rung V.5, [`crate::config`]): the URL's
    /// length (414), the query's parameter count, each value's length and
    /// the run id's (400), checked before anything is decoded further or
    /// read.
    fn within_limits(path: &str, query: &str) -> R<()> {
        let url = path.len() + 1 + query.len();
        if url > config::URL_MAX {
            return Err(Stop(Reply::detail(
                414,
                format!(
                    "a URL of {url} bytes: at most {} (the path and the query)",
                    config::URL_MAX
                ),
            )));
        }
        let pieces = query.split('&').filter(|p| !p.is_empty()).count();
        if pieces > config::QUERY_PARAMS_MAX {
            return Err(Stop(Reply::detail(
                400,
                format!(
                    "{pieces} query parameters: at most {}",
                    config::QUERY_PARAMS_MAX
                ),
            )));
        }
        for (k, v) in parse_query(query) {
            let most = if k == "run" {
                config::RUN_ID_MAX
            } else {
                config::QUERY_VALUE_MAX
            };
            if v.len() > most {
                let what = if k == "run" {
                    "a run id".to_string()
                } else {
                    format!("query parameter {}", str_repr(&k[..k.len().min(64)]))
                };
                return Err(Stop(Reply::detail(
                    400,
                    format!("{what} of {} bytes: at most {most}", v.len()),
                )));
            }
        }
        Ok(())
    }

    /// `/api/status` (rung V.5, an addition to `ui/PROTOCOL.md`'s version
    /// 1): the bounds the server answers within and its load now - the
    /// mesh cache's bytes against its bound, the decimations running and
    /// waiting, the requests in flight.
    #[expect(
        clippy::cast_possible_wrap,
        reason = "counts and bounds written into a reply: far below i64::MAX"
    )]
    fn status(&self) -> Reply {
        let c = self.meshes.status();
        let d = &c.decimation;
        let int = |x: u64| Json::Int(x as i64);
        let us = |x: usize| Json::Int(x as i64);
        let secs = |t: std::time::Duration| Json::Float(t.as_secs_f64());
        let h = &self.config.http;
        let obj = |v: Vec<(&str, Json)>| {
            Json::Object(v.into_iter().map(|(k, x)| (k.to_string(), x)).collect())
        };
        let out = obj(vec![
            ("involve", Json::Str(env!("CARGO_PKG_VERSION").into())),
            ("commit", Json::Str(self.config.commit.clone())),
            ("protocol", Json::Int(frames::PROTOCOL)),
            (
                "requests",
                obj(vec![
                    ("in_flight", us(self.in_flight.load(Ordering::SeqCst))),
                    ("answer_s", secs(self.config.response)),
                ]),
            ),
            (
                "mesh_cache",
                obj(vec![
                    ("entries", us(c.entries)),
                    ("bytes", int(c.bytes)),
                    ("limit", int(c.limit)),
                    (
                        "disk",
                        c.disk.as_ref().map_or(Json::Null, |p| Json::Str(text(p))),
                    ),
                    ("corrupt_removed", int(c.corrupt)),
                ]),
            ),
            (
                "decimation",
                obj(vec![
                    ("jobs", us(d.jobs)),
                    ("running", us(c.running)),
                    ("faces", us(c.faces)),
                    ("faces_limit", us(d.faces)),
                    ("waiting", us(c.waiting)),
                    ("queue", us(d.queue)),
                    ("wait_s", secs(d.wait)),
                    ("timeout_s", secs(d.timeout)),
                    ("refused", int(c.refused)),
                ]),
            ),
            (
                "limits",
                obj(vec![
                    ("request_line", us(h.request_line)),
                    ("header_line", us(h.header_line)),
                    ("headers", us(h.headers)),
                    ("head_bytes", us(h.head_bytes)),
                    ("url", us(config::URL_MAX)),
                    ("query_params", us(config::QUERY_PARAMS_MAX)),
                    ("query_value", us(config::QUERY_VALUE_MAX)),
                    ("run_id", us(config::RUN_ID_MAX)),
                    ("drain_bytes", us(h.drain_bytes)),
                    ("connections", us(h.connections)),
                    ("idle_s", secs(h.idle)),
                    ("head_s", secs(h.head)),
                    ("write_s", secs(h.write)),
                    ("drain_s", secs(h.drain)),
                    ("chunk_bytes", us(MAX_CHUNK_BYTES)),
                    ("view_fields_bytes", int(config::VIEW_FIELDS_MAX)),
                    ("text_file_bytes", int(config::TEXT_FILE_MAX)),
                    ("stl_bytes", int(config::STL_BYTES_MAX)),
                    (
                        "container_trajectory_bytes",
                        int(config::CONTAINER_TRAJECTORY_MAX),
                    ),
                ]),
            ),
        ]);
        Reply::json(200, &out).header("cache-control", "no-store")
    }

    /// Validates `run` and the integer parameters (each with its lower
    /// bound: start >= 0, count >= 1), as FastAPI would before the handler
    /// runs (every failure reported, in parameter order), then finds the run.
    fn with_run(
        &self,
        q: &[(String, String)],
        ints: &[(&str, Option<i64>)],
        f: impl FnOnce(&App, Run, Vec<Option<Json>>) -> R<Reply>,
    ) -> R<Reply> {
        let mut errors = Vec::new();
        let rid = param(q, "run");
        if rid.is_none() {
            errors.push(missing("run"));
        }
        let mut vals: Vec<Option<Json>> = Vec::new();
        for (name, default) in ints {
            let ge = i64::from(*name == "count");
            match param(q, name) {
                None => vals.push(default.map(Json::Int)),
                Some(raw) => match int_param(name, raw, ge) {
                    Ok(v) => vals.push(Some(v)),
                    Err(e) => {
                        errors.push(e);
                        vals.push(None);
                    }
                },
            }
        }
        // a missing run is among the errors, so the pattern fails exactly
        // when there is something to report
        let (Some(rid), true) = (rid, errors.is_empty()) else {
            return Err(Stop(Reply::json(
                422,
                &Json::Object(vec![("detail".into(), Json::Array(errors))]),
            )));
        };
        let run = self.run_of(rid)?;
        on_time(&run.id)?;
        f(self, run, vals)
    }

    fn run_of(&self, rid: &str) -> R<Run> {
        match self.lock_index().get(rid) {
            Err(e) => Err(Stop(Reply::detail(400, e.0))),
            Ok(None) => Err(Stop(Reply::detail(
                404,
                format!("no run {}", str_repr(rid)),
            ))),
            Ok(Some(r)) => Ok(r),
        }
    }

    /// A container run's container (rung V.1), opened and checked once
    /// per (path, size, mtime); a container this reader refuses is 422 with
    /// the reader's message.
    fn container_of(&self, run: &Run) -> R<Arc<Container>> {
        let key = file_key(&run.path)
            .map_err(|e| Stop(Reply::detail(422, format!("{}: {e}", text(&run.path)))))?;
        if let Some(c) = crate::sync::lock_or_reset(&self.containers, |l| l.items.clear()).get(&key)
        {
            return Ok(c);
        }
        let c = Container::open(&run.path).map_err(|e| Stop(Reply::detail(422, e.0)))?;
        crate::sync::lock_or_reset(&self.containers, |l| l.items.clear()).put(key, c.clone());
        Ok(c)
    }

    /// One of a run's files beside its trajectory or scene (`events.csv`,
    /// `summary.md`): the folder's file, checked under the roots, or the
    /// container's member; None when there is none.
    fn run_file(&self, r: &Run, name: &str) -> R<Option<Vec<u8>>> {
        // rung V.5: a text file is read whole, so its size is bounded first
        let too_big = |at: String, size: u64| {
            Stop(Reply::detail(
                422,
                format!(
                    "{at}: {size} bytes, more than the {} the viewer reads",
                    config::TEXT_FILE_MAX
                ),
            ))
        };
        if r.container {
            let c = self.container_of(r)?;
            if !c.has(name) {
                return Ok(None);
            }
            if let Some(size) = c.size(name)
                && size > config::TEXT_FILE_MAX
            {
                return Err(too_big(c.label(name), size));
            }
            return c
                .read(name)
                .map(Some)
                .map_err(|e| Stop(Reply::detail(500, e.0)));
        }
        let p = r.folder.join(name);
        if !p.exists() {
            return Ok(None);
        }
        check(&p, &self.roots)?;
        if let Ok(m) = std::fs::metadata(&p)
            && m.len() > config::TEXT_FILE_MAX
        {
            return Err(too_big(text(&p), m.len()));
        }
        std::fs::read(&p)
            .map(Some)
            .map_err(|e| Stop(Reply::detail(500, e.to_string())))
    }

    /// How a message names a run's file `name`: its path, or the
    /// container's `file[member]`.
    fn file_label(&self, r: &Run, name: &str) -> R<String> {
        if r.container {
            return Ok(self.container_of(r)?.label(name));
        }
        Ok(text(&r.folder.join(name)))
    }

    /// Whether a run has the file `name` beside it (or as a member).
    fn has_file(&self, r: &Run, name: &str) -> R<bool> {
        if r.container {
            return Ok(self.container_of(r)?.has(name));
        }
        Ok(r.folder.join(name).exists())
    }

    fn view_of(&self, run: &Run) -> R<Arc<TrajectoryView>> {
        if run.kind != Kind::Trajectory {
            return Err(Stop(Reply::detail(
                404,
                format!("{}: a scene alone, no frames", run.id),
            )));
        }
        let key = file_key(&run.path)
            .map_err(|e| Stop(Reply::detail(422, format!("{}: {e}", text(&run.path)))))?;
        if let Some(v) = crate::sync::lock_or_reset(&self.views, |l| l.items.clear()).get(&key) {
            return Ok(v);
        }
        let v = if run.container {
            let c = self.container_of(run)?;
            // rung V.5: the member is held in memory, so its size is bounded
            if let Some(size) = c.size(crate::index::TRAJECTORY)
                && size > config::CONTAINER_TRAJECTORY_MAX
            {
                return Err(Stop(Reply::detail(
                    422,
                    format!(
                        "{}: {size} bytes, more than the {} of a container's trajectory the \
                         viewer holds in memory",
                        c.label(crate::index::TRAJECTORY),
                        config::CONTAINER_TRAJECTORY_MAX
                    ),
                )));
            }
            let bytes = c
                .read(crate::index::TRAJECTORY)
                .map_err(|e| Stop(Reply::detail(422, e.0)))?;
            Arc::new(TrajectoryView::open_bytes(
                Arc::new(bytes),
                Path::new(&c.label(crate::index::TRAJECTORY)),
            )?)
        } else {
            Arc::new(TrajectoryView::open(&run.path)?)
        };
        // rung V.5: what showing the run would hold, before any of it is
        // loaded (the frames, bodies and particles are the head's)
        let held = v.display_bytes();
        if held > config::VIEW_FIELDS_MAX {
            return Err(Stop(Reply::detail(
                422,
                format!(
                    "{}: {} frames of {} bodies and {} cord points take {held} bytes to show, \
                     more than the viewer's {} (a shorter run, or a lower output_rate)",
                    v.path.display(),
                    v.len(),
                    v.nb,
                    v.n,
                    config::VIEW_FIELDS_MAX
                ),
            )));
        }
        crate::sync::lock_or_reset(&self.views, |l| l.items.clear()).put(key, v.clone());
        on_time(&run.id)?;
        Ok(v)
    }

    /// Loads the display fields one at a time, the answer's time checked
    /// between them (a field loaded is kept with its view).
    fn load_fields(v: &TrajectoryView, what: &str) -> R<()> {
        for k in crate::traj::DISPLAY_FIELDS {
            on_time(what)?;
            v.field(k)?;
        }
        on_time(what)
    }

    /// `load_scene`: `Scene::load_valid` (the reader and the input rules of
    /// rung V.3), kept (LRU) on (path, size, mtime): an
    /// exporter's scene is up to 3.5 MB of JSON, and every mesh request of
    /// a run needs it.
    fn load_scene(&self, p: &Path) -> R<Arc<Scene>> {
        check(p, &self.roots)?;
        let key = file_key(p).map_err(|e| Stop(Reply::detail(422, format!("{}: {e}", text(p)))))?;
        if let Some(s) = crate::sync::lock_or_reset(&self.scenes, |l| l.items.clear()).get(&key) {
            return Ok(s);
        }
        let sc =
            Arc::new(Scene::load_valid(p).map_err(|e| Stop(Reply::detail(422, e.to_string())))?);
        crate::sync::lock_or_reset(&self.scenes, |l| l.items.clear()).put(key, sc.clone());
        Ok(sc)
    }

    fn scene_of(&self, run: &Run) -> R<Option<Arc<Scene>>> {
        if run.container {
            let key = file_key(&run.path)
                .map_err(|e| Stop(Reply::detail(422, format!("{}: {e}", text(&run.path)))))?;
            if let Some(s) = crate::sync::lock_or_reset(&self.scenes, |l| l.items.clear()).get(&key)
            {
                return Ok(Some(s));
            }
            let sc = Arc::new(
                self.container_of(run)?
                    .scene()
                    .map_err(|e| Stop(Reply::detail(422, e.0)))?,
            );
            crate::sync::lock_or_reset(&self.scenes, |l| l.items.clear()).put(key, sc.clone());
            return Ok(Some(sc));
        }
        match scene_of(&self.roots, run, None)? {
            None => Ok(None),
            Some(p) => Ok(Some(self.load_scene(&p)?)),
        }
    }

    /// `/api/runs` (each scene shown under its run's root: the index's
    /// listing makes it relative).
    fn runs(&self) -> Reply {
        let list = self.lock_index().listing();
        let roots = self.roots.iter().map(|r| Json::Str(text(r))).collect();
        Reply::json(
            200,
            &Json::Object(vec![
                ("roots".into(), Json::Array(roots)),
                ("runs".into(), Json::Array(list)),
            ]),
        )
    }

    /// `/api/run`: the scene summary (PROTOCOL.md).  `chain` (rung M.4b,
    /// `&chain=1`, read as `bends` is) adds each body's `parent` as its last
    /// field, the body its joint is on (a name) or null for the world;
    /// without it the answer is byte for byte what it was.
    ///
    /// `looks` (rung F.4, 1.7.0, `&looks=1`, read as `bends` is) adds to
    /// each body and each cable a last field, `color`: the scene's own
    /// (`bodies[].color`, `tendons.cables[].color`, rung F.3's `#rrggbb`),
    /// or null where it gives none (a particle cable has no colour field).
    /// It is not the protocol's `colour`, the kind's palette colour, which
    /// stays; with `chain` too it comes after `parent`.
    ///
    /// A closed cord's cable (rung AB.6, 1.18.0: a belt) has `closed: true`
    /// after its `tension_max`, and no other cable has the key: for a run
    /// the trajectory's meta says it, refused (422) where the scene beside
    /// the run does not say the same; for a scene alone the scene.
    ///
    /// `display` (rung AH.4, 1.23.0, `&display=1`, read as `looks` is) adds
    /// to each cable a last field, `width` (after `looks`' `color` when both
    /// are asked): a tendon cord's display width (`tendons.cables[].width`,
    /// rung AH.3's ruling Q6 (a), so a flat belt reads as one), or null where
    /// the scene gives none and for a particle cable.  Since rung AH.8
    /// (1.23.0) it adds to each body a last field, `shape` (after its
    /// `joint`, when it has one): the box or cylinder the scene gives it to
    /// draw where it has no mesh (`bodies[].shape`), as the scene's written
    /// form holds it (`type`, a box's `size` or a cylinder's `radius` and
    /// `length`, and its `offset` when given), or null.
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
    #[expect(
        clippy::too_many_lines,
        reason = "one procedure in the order of the original it ports; split, its parts would pass most of its locals between them"
    )]
    #[expect(
        clippy::cast_sign_loss,
        reason = "counts and indices written into an event or a reply: far below i64::MAX"
    )]
    #[expect(
        clippy::cast_possible_wrap,
        reason = "counts and indices written into an event or a reply: far below i64::MAX"
    )]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "counts and indices written into an event or a reply: far below i64::MAX"
    )]
    fn run_summary(&self, r: &Run, chain: bool, flags: (bool, bool)) -> R<Reply> {
        let (looks, display) = flags;
        let Some(sc) = self.scene_of(r)? else {
            return Err(Stop(Reply::detail(
                404,
                format!("{}: its scene is not under the roots", r.id),
            )));
        };
        let v = if r.kind == Kind::Trajectory {
            Some(self.view_of(r)?)
        } else {
            None
        };
        // the old written form (rung AN.6): a scene read as version 19
        // answers as the scene it was migrated from, so the response's
        // `scenario` (its loads, stops and contacts) and a cord's diameter
        // (from `tendons.cables`) are the same bytes (ground rule 4)
        let legacy = sc.legacy_doc();
        let doc: &Json = &legacy;
        let empty = Vec::new();
        let doc_bodies = match doc.get("bodies") {
            Some(Json::Array(a)) => a,
            _ => &empty,
        };
        let names: Vec<Json> = sc
            .bodies
            .iter()
            .map(|b| Json::Str(b.name.clone()))
            .collect();
        if let Some(v) = &v
            && v.meta.get("bodies") != Some(&Json::Array(names.clone()))
        {
            let shown = v
                .meta
                .get("bodies")
                .map_or("None".to_string(), crate::py::json_repr);
            return Err(Stop(Reply::detail(
                409,
                format!(
                    "{}: trajectory bodies {shown} are not the scene's {}",
                    r.id,
                    crate::py::json_repr(&Json::Array(names))
                ),
            )));
        }
        let x0: Option<Vec<f32>> = match &v {
            Some(v) if !v.is_empty() => Some(v.field("X")?.f32()[..3 * v.nb].to_vec()),
            _ => None,
        };
        // the bodies of a chain (rung M.4b): each that names a parent or
        // carries one (below, the com)
        let chained = |b: &involve_scene::Body| {
            b.parent.is_some()
                || sc
                    .bodies
                    .iter()
                    .any(|o| o.parent.as_deref() == Some(b.name.as_str()))
        };
        let tendon = crate::lay::is_tendon(&sc);
        let mut bodies = Vec::new();
        for (i, b) in sc.bodies.iter().enumerate() {
            let bd = doc_bodies.get(i).cloned().unwrap_or(Json::Null);
            let field = |k: &str| bd.get(k).cloned().unwrap_or(Json::Null);
            let mut mesh = Json::Null;
            if let (Some(ms), Some(name)) = (&sc.members, &b.mesh)
                && ms.0.has(name)
            {
                // a container's member (rung V.1): inside the container,
                // which is under a root
                let bytes = ms.0.read(name).map_err(|e| Stop(Reply::detail(500, e)))?;
                let faces = stl_face_count_bytes(&bytes, Path::new(&ms.label(name)))
                    .map_err(|e| Stop(Reply::detail(500, e.0)))?;
                mesh = Json::Object(vec![
                    (
                        "url".into(),
                        Json::Str(format!("/api/mesh?run={}&body={}", r.id, b.name)),
                    ),
                    ("faces".into(), Json::Int(faces as i64)),
                    ("display_faces".into(), Json::Int(DISPLAY_FACES as i64)),
                ]);
            } else if let Some(mp) = sc.mesh_path(b)
                && mp.is_file()
            {
                mesh = match check(&mp, &self.roots) {
                    Ok(_) => {
                        let faces =
                            stl_face_count(&mp).map_err(|e| Stop(Reply::detail(500, e.0)))?;
                        Json::Object(vec![
                            (
                                "url".into(),
                                Json::Str(format!("/api/mesh?run={}&body={}", r.id, b.name)),
                            ),
                            ("faces".into(), Json::Int(faces as i64)),
                            ("display_faces".into(), Json::Int(DISPLAY_FACES as i64)),
                        ])
                    }
                    Err(_) => Json::Object(vec![(
                        "error".into(),
                        Json::Str("outside the server's roots".into()),
                    )]),
                };
            }
            // The trajectory's X is the com; the mesh is in the body's
            // frame.  The com in that frame, from frame 0 (X0 = position +
            // R com, the solver's own start): the app places the mesh at
            // X - R(Q) com.
            //
            // Not for a body of a chain in the tendon mode (rung M.4b): frame
            // 0 is the pose at the coordinates the run starts from, so a
            // body whose parent starts moved (a drive's table not 0 at t =
            // 0) is not at its scene `position` and `quaternion` there, and
            // the com worked out as if it were is wrong (and with it the
            // mesh's place and a chained slide's travel).  The tendon mode's
            // com is the scene's, or the body frame's origin when left out
            // (`involve_tendon::model`), so that is the answer.  A parent is
            // included, since its pose is what its child's coordinate is
            // read against.  No body in the 150 frozen responses has a
            // parent or carries one, so none of them moves (PROTOCOL.md
            // records the correction).
            let com = match &x0 {
                Some(_) if tendon && chained(b) => Json::Array(
                    b.com
                        .unwrap_or([0.0; 3])
                        .iter()
                        .map(|&x| Json::Float(x))
                        .collect(),
                ),
                Some(x0) => {
                    let pos = match field("position") {
                        Json::Array(a) => a
                            .iter()
                            .map(|j| j.as_f64().unwrap_or(f64::NAN))
                            .collect::<Vec<_>>(),
                        _ => vec![f64::NAN; 3],
                    };
                    let d = [
                        f64::from(x0[3 * i]) - pos.first().copied().unwrap_or(f64::NAN),
                        f64::from(x0[3 * i + 1]) - pos.get(1).copied().unwrap_or(f64::NAN),
                        f64::from(x0[3 * i + 2]) - pos.get(2).copied().unwrap_or(f64::NAN),
                    ];
                    let q = match field("quaternion") {
                        Json::Array(a) => a,
                        _ => Vec::new(),
                    };
                    match com_of(&q, d) {
                        Some(c) => Json::Array(c.iter().map(|&x| Json::Float(x)).collect()),
                        None => Json::Null,
                    }
                }
                None => field("com"),
            };
            let kind = b.kind.name();
            let colour = KIND_COLOURS
                .iter()
                .find(|(k, _)| *k == kind)
                .map_or("", |(_, c)| c);
            let mut body = vec![
                ("index".into(), Json::Int(i as i64)),
                ("name".into(), field("name")),
                ("kind".into(), field("kind")),
                ("colour".into(), Json::Str(colour.into())),
                ("material".into(), field("material")),
                ("position".into(), field("position")),
                ("quaternion".into(), field("quaternion")),
                ("com".into(), com),
                ("axis".into(), field("axis")),
                ("mesh".into(), mesh),
            ];
            if chain {
                body.push((
                    "parent".into(),
                    b.parent
                        .as_ref()
                        .map_or(Json::Null, |p| Json::Str(p.clone())),
                ));
            }
            if looks {
                body.push(("color".into(), colour_json(b.color.as_deref())));
            }
            // rung AC.8 (1.19.0's item 5): a tendon scene's body of more
            // than one coordinate (a ball, a cylindrical, a universal, the
            // tendon mode's free body) carries its joint as a last field:
            // its kind, its coordinates' names in q's order (the run's
            // `meta.coords` after the body's name) and the scene's point and
            // axes, world at the scene's pose, each null where the kind has
            // none.  Not a particle scene's free body (the particle solver's,
            // whose summary is protocol 1's), so every other body's answer is
            // what it was, byte for byte.
            let coordinates = b.kind.coordinates();
            if tendon && coordinates.len() > 1 {
                body.push((
                    "joint".into(),
                    Json::Object(vec![
                        ("kind".into(), Json::Str(kind.into())),
                        (
                            "coords".into(),
                            Json::Array(
                                coordinates.iter().map(|c| Json::Str((*c).into())).collect(),
                            ),
                        ),
                        ("point".into(), field("point")),
                        ("axis".into(), field("axis")),
                        ("axis_a".into(), field("axis_a")),
                        ("axis_b".into(), field("axis_b")),
                    ]),
                ));
            }
            if display {
                // rung AH.8 (1.23.0): a body's shape, the solid drawn where it has no mesh, as
                // the scene gives it (its written form's), null where it gives none; last
                body.push(("shape".into(), field("shape")));
            }
            bodies.push(Json::Object(body));
        }
        // the particle cables (by name, the last of a name winning, as a
        // dict does) and the tendon mode's cords (format v3: in
        // tendons.cables, which hold their diameter and break load)
        let doc_cables: Vec<Json> = match doc.get("cables") {
            Some(Json::Array(a)) => a.clone(),
            _ => Vec::new(),
        };
        let by_name = |n: &Json| {
            doc_cables
                .iter()
                .rev()
                .find(|c| c.get("name") == Some(n))
                .cloned()
        };
        let tendon_cables: Vec<Json> = match doc.get("tendons").and_then(|t| t.get("cables")) {
            Some(Json::Array(a)) => a.clone(),
            _ => Vec::new(),
        };
        let tendon_by_name = |n: &Json| {
            tendon_cables
                .iter()
                .rev()
                .find(|c| c.get("name") == Some(n))
                .cloned()
        };
        let (tmax, per) = match &v {
            Some(v) => {
                on_time(&r.id)?;
                let (m, p) = v.tension_range()?;
                (f64::from(m), p.into_iter().map(f64::from).collect())
            }
            None => (0.0, Vec::new()),
        };
        let meta_cables: Vec<Json> = match &v {
            Some(v) => match v.meta.get("cables") {
                Some(Json::Array(a)) => a.clone(),
                _ => {
                    return Err(Stop(Reply::new(
                        500,
                        "text/plain; charset=utf-8",
                        b"Internal Server Error".to_vec(),
                    )));
                }
            },
            // a scene alone in the tendon mode (rung N.4, fault 1): its
            // cords are `tendons.cables`, in the order a run's meta would
            // list them, each drawn as laid (`lay.rs`).  Protocol 1 listed
            // the top-level `cables` here, which a tendon scene leaves
            // empty, so such a scene showed "0 cables": a correction, the
            // one exception 1.1.0's ground rule 2 allows; no answer for
            // a run moves (a run's cables are its trajectory's meta)
            None if crate::lay::is_tendon(&sc) => tendon_cables
                .iter()
                .map(|c| {
                    Json::Object(vec![(
                        "name".into(),
                        c.get("name").cloned().unwrap_or(Json::Null),
                    )])
                })
                .collect(),
            None => doc_cables
                .iter()
                .map(|c| {
                    Json::Object(vec![(
                        "name".into(),
                        c.get("name").cloned().unwrap_or(Json::Null),
                    )])
                })
                .collect(),
        };
        // the tendon cords' polylines as laid, for a scene alone (a run
        // draws its frames' points instead)
        let laid = if v.is_none() && crate::lay::is_tendon(&sc) {
            crate::lay::laid(&sc)
        } else {
            None
        };
        let mut cables = Vec::new();
        let mut ppc = Vec::new();
        for (j, mc) in meta_cables.iter().enumerate() {
            let name = mc.get("name").cloned().unwrap_or(Json::Null);
            let c = by_name(&name);
            let tc = tendon_by_name(&name);
            let pick = |k: &str| match (&c, &tc) {
                (Some(c), _) => c.get(k).cloned().unwrap_or(Json::Null),
                (None, Some(t)) => t.get(k).cloned().unwrap_or(Json::Null),
                _ => Json::Null,
            };
            let points = match (mc.get("end"), mc.get("start")) {
                (Some(e), Some(s)) => json_sub(e, s),
                _ => Json::Null,
            };
            ppc.push(match &points {
                Json::Int(i) if *i > 0 => *i as usize,
                _ => 0,
            });
            let mut cable = vec![
                ("index".into(), Json::Int(j as i64)),
                ("name".into(), name.clone()),
                ("diameter".into(), pick("diameter")),
                (
                    "route".into(),
                    match (&c, &laid) {
                        (Some(c), _) => c.get("points").cloned().unwrap_or(Json::Null),
                        (None, Some(l)) => l
                            .routes
                            .get(j)
                            .map_or(Json::Null, |r| crate::lay::route_json(r)),
                        (None, None) => Json::Null,
                    },
                ),
                (
                    "start".into(),
                    mc.get("start").cloned().unwrap_or(Json::Null),
                ),
                ("end".into(), mc.get("end").cloned().unwrap_or(Json::Null)),
                ("points".into(), points),
                ("break_load".into(), pick("break_load")),
                ("safety_factor".into(), pick("safety_factor")),
                (
                    "tension_max".into(),
                    if v.is_some() {
                        per.get(j).map_or(Json::Null, |x| Json::Float(*x))
                    } else {
                        Json::Null
                    },
                ),
            ];
            // rung AB.6 (1.18.0): a closed cord (a belt) says so, `closed`: true, and no other
            // cable has the key, so every answer without a belt is what it was.  Its points
            // close the loop (the last is the first's place); `start` and `end` stay the
            // particle range.  A run's word is its meta's, which must be the scene's.
            let scene_closed = match &name {
                Json::Str(n) => sc.tendons.as_ref().is_some_and(|t| {
                    t.cables
                        .iter()
                        .rev()
                        .find(|tc| &tc.name == n)
                        .is_some_and(|tc| tc.closed)
                }),
                _ => false,
            };
            let closed = match &v {
                Some(v) => {
                    let meta_closed = v.closed.get(j).copied().unwrap_or(false);
                    if meta_closed != scene_closed {
                        return Err(Stop::from(TrajectoryError(format!(
                            "{}: cable {}'s closed in the meta is {meta_closed}, but the scene's \
                             cord of that name is {}",
                            v.path.display(),
                            name.brief(),
                            if scene_closed {
                                "closed"
                            } else {
                                "not closed (an open cord, or none)"
                            }
                        ))));
                    }
                    meta_closed
                }
                None => scene_closed,
            };
            if closed {
                cable.push(("closed".into(), Json::Bool(true)));
            }
            if looks {
                // a tendon cord's colour (the scene's tendons.cables, by
                // name); a particle cable's format has none
                let colour = match (&c, &name) {
                    (None, Json::Str(n)) => sc
                        .tendons
                        .as_ref()
                        .and_then(|t| t.cables.iter().find(|tc| &tc.name == n))
                        .and_then(|tc| tc.color.as_deref()),
                    _ => None,
                };
                cable.push(("color".into(), colour_json(colour)));
            }
            if display {
                // rung AH.4: a tendon cord's display width (by name, as its colour); a particle
                // cable's format has none
                let width = match (&c, &name) {
                    (None, Json::Str(n)) => sc
                        .tendons
                        .as_ref()
                        .and_then(|t| t.cables.iter().find(|tc| &tc.name == n))
                        .and_then(|tc| tc.looks.width),
                    _ => None,
                };
                cable.push(("width".into(), width.map_or(Json::Null, Json::Float)));
            }
            cables.push(Json::Object(cable));
        }
        let t: &[f64] = v.as_ref().map_or(&[], |v| &v.t);
        let rec = sized(
            record_bytes(bodies.len(), &ppc),
            &v.as_ref()
                .map_or_else(|| r.id.clone(), |v| v.path.display().to_string()),
        )?;
        let scenario = doc.get("scenario").cloned().unwrap_or(Json::Null);
        let scene_rel = if r.container {
            relpath(&r.unpacked_scene(), &r.base)
        } else {
            relpath(sc.path.as_deref().unwrap_or(Path::new("")), &r.root)
        };
        let (has_events, has_summary) = (
            self.has_file(r, "events.csv")?,
            self.has_file(r, "summary.md")?,
        );
        let id = r.id.clone();
        let out = Json::Object(vec![
            ("id".into(), Json::Str(id.clone())),
            ("name".into(), Json::Str(r.name())),
            ("kind".into(), Json::Str(r.kind.name().into())),
            ("scene".into(), Json::Str(scene_rel)),
            ("bodies".into(), Json::Array(bodies)),
            ("cables".into(), Json::Array(cables)),
            (
                "states".into(),
                Json::Object(
                    CONTACT_STATES
                        .iter()
                        .map(|(k, n)| (k.to_string(), Json::Str((*n).into())))
                        .collect(),
                ),
            ),
            (
                "kind_colours".into(),
                kind_colours(sc.bodies.iter().map(|b| b.kind.name())),
            ),
            (
                "gravity".into(),
                scenario.get("gravity").cloned().unwrap_or(Json::Null),
            ),
            (
                "time".into(),
                Json::Object(vec![
                    ("frames".into(), Json::Int(t.len() as i64)),
                    ("t0".into(), Json::Float(t.first().copied().unwrap_or(0.0))),
                    ("t1".into(), Json::Float(t.last().copied().unwrap_or(0.0))),
                    (
                        "output_rate".into(),
                        v.as_ref().map_or(Json::Null, |v| {
                            v.meta.get("output_rate").cloned().unwrap_or(Json::Null)
                        }),
                    ),
                    (
                        "scenario_duration".into(),
                        scenario.get("duration").cloned().unwrap_or(Json::Null),
                    ),
                    (
                        "t".into(),
                        if t.len() <= T_AXIS_MAX {
                            Json::Array(t.iter().map(|&x| Json::Float(x)).collect())
                        } else {
                            Json::Null
                        },
                    ),
                ]),
            ),
            (
                "tension".into(),
                Json::Object(vec![
                    ("max".into(), Json::Float(tmax)),
                    ("unit".into(), Json::Str("N".into())),
                ]),
            ),
            (
                "frames".into(),
                Json::Object(vec![
                    ("url".into(), Json::Str(format!("/api/frames?run={id}"))),
                    ("record_bytes".into(), Json::Int(rec as i64)),
                    (
                        "chunk_frames".into(),
                        Json::Int((CHUNK_BYTES / rec).max(1) as i64),
                    ),
                    ("protocol".into(), Json::Int(frames::PROTOCOL)),
                ]),
            ),
            (
                "events".into(),
                Json::Object(vec![
                    ("url".into(), Json::Str(format!("/api/events?run={id}"))),
                    ("present".into(), Json::Bool(has_events)),
                ]),
            ),
            ("summary_md".into(), Json::Bool(has_summary)),
        ]);
        Ok(Reply::json(200, &out))
    }

    /// `/api/frames`.
    fn frames(&self, r: &Run, start: usize, count: Option<usize>) -> R<Reply> {
        let v = self.view_of(r)?;
        if start >= v.len() {
            return Err(Stop(Reply::detail(
                416,
                format!("frame {start} of {}", v.len()),
            )));
        }
        let ppc: Vec<usize> = v.cables.iter().map(|(s, e)| e.saturating_sub(*s)).collect();
        let rec = sized(record_bytes(v.nb, &ppc), &v.path.display().to_string())?;
        let limit = (MAX_CHUNK_BYTES / rec).max(1);
        let count = count.unwrap_or((CHUNK_BYTES / rec).max(1)).min(limit);
        Self::load_fields(&v, &r.id)?;
        let buf = frames::encode_chunk(&v, start, count)?;
        let shown = count.min(v.len() - start);
        Ok(Reply::new(200, OCTET, buf)
            .header("x-involve-frames", format!("{start}+{shown}/{}", v.len())))
    }

    /// `/api/mesh`.
    fn mesh(&self, q: &[(String, String)]) -> R<Reply> {
        let mut errors = Vec::new();
        let rid = param(q, "run");
        if rid.is_none() {
            errors.push(missing("run"));
        }
        let body = param(q, "body");
        if body.is_none() {
            errors.push(missing("body"));
        }
        let mut faces = DISPLAY_FACES;
        if let Some(raw) = param(q, "faces") {
            match int_param("faces", raw, 0) {
                Ok(v) => faces = as_count(&v),
                Err(e) => errors.push(e),
            }
        }
        // a missing run or body is among the errors (as with_run's)
        let (Some(rid), Some(body), true) = (rid, body, errors.is_empty()) else {
            return Err(Stop(Reply::json(
                422,
                &Json::Object(vec![("detail".into(), Json::Array(errors))]),
            )));
        };

        let r = self.run_of(rid)?;
        let Some(sc) = self.scene_of(&r)? else {
            return Err(Stop(Reply::detail(404, format!("{}: no scene", r.id))));
        };
        let Some(b) = sc.body(body) else {
            return Err(Stop(Reply::detail(
                404,
                format!("no body {}", str_repr(body)),
            )));
        };
        let served = if let (Some(ms), Some(name)) = (&sc.members, &b.mesh) {
            if !ms.0.has(name) {
                return Err(Stop(Reply::detail(404, format!("body {body}: no mesh"))));
            }
            let size = ms.0.size(name).unwrap_or(u64::MAX);
            on_time(&r.id)?;
            self.meshes
                .member_bytes(&r.path, name, size, faces, || ms.0.read(name))
        } else {
            let mp = match sc.mesh_path(b) {
                Some(mp) if mp.is_file() => mp,
                _ => return Err(Stop(Reply::detail(404, format!("body {body}: no mesh")))),
            };
            on_time(&r.id)?;
            self.meshes.mesh_bytes(&mp, &self.roots, faces)?
        };
        let (buf, nf) = served.map_err(|e| {
            Stop(match e {
                ServeError::Mesh(e) => Reply::detail(500, e.0),
                // rung V.5: the decimation gate's refusals
                ServeError::Busy(why, after) => {
                    Reply::detail(503, why).header("retry-after", after.to_string())
                }
                ServeError::Overtime(why) => Reply::detail(503, why),
            })
        })?;
        Ok(Reply {
            status: 200,
            content_type: OCTET.into(),
            headers: Vec::new(),
            body: buf,
        }
        .header("x-involve-faces", nf.to_string())
        .header("cache-control", "max-age=3600"))
    }

    /// `/api/events`.  `cords` (rung M.4a, `&cords=1`, read as `bends` is)
    /// adds each event's tendon cord, `cord` (see
    /// [`crate::events::read_events`]); without it the answer is byte for
    /// byte what it was.
    fn events(&self, r: &Run, cords: bool) -> R<Reply> {
        if !self.has_file(r, "events.csv")? {
            return Ok(Reply::json(
                200,
                &Json::Object(vec![("events".into(), Json::Array(Vec::new()))]),
            ));
        }
        let sc = self.scene_of(r)?;
        // the scene's particle cables and its bodies (`sc.cables`: a
        // tendon scene's cords are not among them, so in the Python server
        // a tendon event's cable part stays in `where`; ported as it is)
        let cables: Vec<String> = sc.as_ref().map_or(Vec::new(), |s| {
            s.cables.iter().map(|c| c.name.clone()).collect()
        });
        let bodies: Vec<String> = sc.as_ref().map_or(Vec::new(), |s| {
            s.bodies.iter().map(|b| b.name.clone()).collect()
        });
        let txt = self.run_file(r, "events.csv")?.unwrap_or_default();
        // rung V.3: a damaged events.csv is refused naming the file and the
        // row (the Python server raised: a bare 500)
        let at = self.file_label(r, "events.csv")?;
        let txt = String::from_utf8(txt)
            .map_err(|e| Stop(Reply::detail(422, format!("{at}: not UTF-8 ({e})"))))?;
        let tendon: Option<Vec<String>> = cords.then(|| {
            sc.as_ref()
                .and_then(|s| s.tendons.as_ref())
                .map_or(Vec::new(), |t| {
                    t.cables.iter().map(|c| c.name.clone()).collect()
                })
        });
        let ev = crate::events::read_events(&txt, &cables, &bodies, tendon.as_deref())
            .map_err(|e| Stop(Reply::detail(422, format!("{at}: {}", e.0))))?;
        Ok(Reply::json(200, &Json::Object(vec![("events".into(), ev)])))
    }

    /// `/api/nodes` (rung N.4, an addition within protocol 1): the scene's
    /// tendon cords with their nodes in their bodies' frames
    /// ([`crate::lay::nodes_json`]), for a run or a scene alone - what the
    /// app draws a wrap or a drum from where its body has no mesh.
    ///
    /// `bends` (rung N.3, `&bends=1`) adds each via's bend radius as the
    /// scene gives it (`bend_radius`, null where it gives none), what the
    /// app rounds the cord's corner with; without it the answer is N.4's,
    /// byte for byte.
    ///
    /// `springs` (rung E.3, 1.6.0, `&springs=1`, read as `bends` is) adds a
    /// last field, `springs`: the scene's linear springs with their ends,
    /// stiffness, damping, travel and rest length at the lay
    /// ([`crate::lay::springs_json`]), what the app draws a spring from;
    /// without it the answer is byte for byte what it was.
    ///
    /// `looks` (rung F.4, 1.7.0, `&looks=1`, read as `bends` is) adds to
    /// each of those springs its `diameter`, `wire_diameter`, `turns` and
    /// `color` as the scene gives them, null for each it leaves out, after
    /// its other fields, counted in the same cap; without `springs` there is
    /// no spring to add them to and the answer is what it was.
    ///
    /// `twists` (rung J.5, 1.9.0, `&twists=1`, read as `bends` is) adds a
    /// last field, `twists` (after `springs` when both are asked): the
    /// scene's twisted segments with their cords, bodies, surface, laid
    /// turns, `max_stretch`, rest length at the lay and their cord's colour
    /// ([`crate::lay::twists_json`]), what the app draws a twisted tube
    /// from; bounded as the springs are; without it the answer is byte for
    /// byte what it was.
    ///
    /// Since rung K.7 (1.10.0) a runner node answers as one (`type:
    /// "runner"`, its guide and laid place), a sleeve's every twisted
    /// segment is in `twists`, and each runner and twisted segment gives
    /// its `bears_on` when the scene names one anywhere: all of it only in
    /// a scene that has them, so every other answer is what it was.
    ///
    /// `couplings` (rung U.6, 1.12.0, `&couplings=1`, read as `bends` is)
    /// adds a last field, `couplings` (after `twists` when both are asked):
    /// the scene's couplings with their bodies, joints, ratio as the run
    /// reads it, efficiency, backlash, pitch radii and each side's pitch
    /// geometry in its body's frame ([`crate::lay::couplings_json`]), what
    /// the app draws a coupling's pitch circles from; bounded as the
    /// springs are; without it the answer is byte for byte what it was.
    ///
    /// `pins` (rung W.6, 1.13.0, `&pins=1`, read as `bends` is) adds, in a
    /// scene with a pin, a last field `pins`, and in a scene with a slot a
    /// last field `slots` (after `couplings` and `pins` when asked): each
    /// pin's and slot's name, bodies by name and index, points in their
    /// bodies' frames, axis and (a slot's) line ([`crate::lay::pins_json`]),
    /// what the app draws a pin and a slot from; bounded as the springs
    /// are; a scene with neither answers what it did without it, byte for
    /// byte, as does an answer without it.
    ///
    /// `screws` (rung X.6, 1.14.0, `&screws=1`, read as `bends` is) adds,
    /// in a scene with a screw, a last field `screws` (after `pins` and
    /// `slots` when asked): each screw's body by name and index, its axis
    /// and a point of it in the body's frame, its pitch, hand and thread
    /// radius ([`crate::lay::screws_json`]), what the app draws a screw's
    /// pitch line from; `joint_springs` (`&joint_springs=1`) adds, in a
    /// scene with a spring on a joint, a last field `joint_springs` (after
    /// `screws` when both are asked): each one's body, joint, axis,
    /// stiffness, damping, rest and travel and its coil's looks
    /// ([`crate::lay::joint_springs_json`]), what the app draws its coil
    /// from.  Each bounded as the springs are; a scene without one answers
    /// what it did without it, byte for byte, as does an answer without it.
    ///
    /// `contacts` (rung Y.7, 1.15.0, `&contacts=1`, read as `springs` is)
    /// adds a last field `contacts` (after `joint_springs` when both are
    /// asked): each contact's name, bodies by name and index, both guides as
    /// data in their bodies' frames and its friction coefficient
    /// ([`crate::lay::contacts_json`]), what the app outlines a pair's
    /// patches from and names it with; `[]` for a scene with none, as
    /// `springs` answers; bounded as the springs are; without it the answer
    /// is byte for byte what it was.
    ///
    /// `laws` (rung Z.6, 1.16.0, `&laws=1`, read as `springs` is) adds a
    /// last field `laws` (after `contacts` when both are asked): each law's
    /// name, bodies by name and index, `body_a`'s axis and a point of it in
    /// its frame, sense, interp, period, the follower's point on `body_b`,
    /// mu and its profile as drawn in `body_a`'s frame
    /// ([`crate::lay::laws_json`]), what the app draws a cam's polar plot or
    /// a ratchet's sawtooth from; `[]` for a scene with none; bounded as the
    /// springs are, the profile's points reckoned before any is laid;
    /// without it the answer is byte for byte what it was.
    ///
    /// `forces` (rung AD.6, 1.20.0, `&forces=1`, read as `springs` is) adds
    /// a last field `forces` (after `laws` when both are asked): each force
    /// law's name, kind, ends (bodies by name and index, points in their
    /// frames) and its kind's law parameters (a magnet's `F0` and `g0` or
    /// its `table`, a damper's `damping`, a bumper's `stiffness`, `damping`
    /// and `rest_length` at the lay, null where the model refuses the
    /// scene), with `looks` each one's colour ([`crate::lay::forces_json`]),
    /// what the app draws a magnet's faces, a dashpot or a pad from; `[]`
    /// for a scene with none; bounded as the springs are; without it the
    /// answer is byte for byte what it was.
    ///
    /// `stops` (rung AH.1, 1.23.0, `&stops=1`, read as `springs` is) adds a
    /// last field `stops` (after `forces` when both are asked): each stop's
    /// name as the run names it, its bodies by name and index and both
    /// faces as data in their bodies' frames ([`crate::lay::stops_json`]),
    /// what the app draws each face's block from; `[]` for a scene with
    /// none; bounded as the springs are; without it the answer is byte for
    /// byte what it was.
    ///
    /// `display` (rung AH.4, 1.23.0, `&display=1`, read as `looks` is) adds
    /// to each entry of every kind asked its display fields (rung AH.3), each
    /// null where the scene gives none, after every other field of the
    /// entry: a `wrap` node's `width` and `color`, a `drum` node's `length`
    /// and `color` ([`crate::lay::nodes_json_with`]); a coupling's
    /// `face_width`, `teeth_a`, `teeth_b`, `drawn_radius_a`, `drawn_radius_b`
    /// and `color`; a pin's and a slot's `diameter`; a screw's `diameter`; a
    /// contact's `color`; a force law's `size` and `scene_color`; a stop's
    /// `depth` and `color`; each counted in its kind's cap.  The springs and
    /// the joint springs already carry theirs (`looks`, rung F.4; rung X.6).
    /// Without it, or with `display=0`, the answer is byte for byte what it
    /// was.
    ///
    /// `draw` (rung AN.8, 2.0.0's item 4, `&draw=1`, read as `display` is)
    /// adds to each entry of every kind asked its scene `draw` (`true`,
    /// `false`, null where the scene gives none), as the entry's last field,
    /// after the display fields ([`crate::lay::with_draws`]): what the app's
    /// defaults and its symbols switches decide each symbol from.  Counted in
    /// each kind's cap; without it, or with `draw=0`, the answer is byte for
    /// byte what it was.
    ///
    /// `form` (rung AN.9, 2.0.0's item 4, `&form=1`, read as `draw` is) adds
    /// to each spring and each joint spring its drawn `form`, `length`,
    /// `width` and `rod` (each null where the scene gives none), as its last
    /// fields, after `draw` when both are asked ([`crate::lay::with_forms`]).
    /// Counted in each list's cap; without it, or with `form=0`, the answer
    /// is byte for byte what it was.
    ///
    /// `sizes` (rung AN.10, 2.0.0's item 4, `&sizes=1`, read as `form` is)
    /// adds the sizes from the scene, each null where the scene gives none,
    /// as each entry's last fields, after `draw` when both are asked
    /// ([`crate::lay::with_sizes`]): a slot's `length`, a contact's and a
    /// law's `size`, a force law's `length`, a coupling's `kind`, `length`,
    /// `z` and `point`.  Counted in each list's cap; without it, or with
    /// `sizes=0`, the answer is byte for byte what it was.
    ///
    /// `loads` (rung AN.11, 2.0.0's item 4, `&loads=1`, read as `stops` is)
    /// adds a last field `loads` (after `stops` when both are asked): each
    /// load's name (`load 1`, `load 2`, ... by its place: the scene names
    /// none), its body by name and index, its point in the body's frame (the
    /// scene's, or the body's centre of mass as the solver takes it, with
    /// `at_com` saying which) and its force table as the scene gives it
    /// ([`crate::lay::loads_json_with`]), what the app draws each load's
    /// arrow from; with `display` its `color`, with `draw` its `draw` last;
    /// `[]` for a scene with none; bounded as the springs are; without it
    /// the answer is byte for byte what it was.
    fn nodes(&self, r: &Run, bends: bool, looks: bool, items: Items, ties: Ties) -> R<Reply> {
        let Items { springs, twists } = items;
        let Ties {
            couplings,
            pins,
            screws,
            joint_springs,
            ..
        } = ties;
        let Some(sc) = self.scene_of(r)? else {
            return Err(Stop(Reply::detail(
                404,
                format!("{}: its scene is not under the roots", r.id),
            )));
        };
        on_time(&r.id)?;
        let bends = if bends {
            crate::lay::Bends::Radii
        } else {
            crate::lay::Bends::Left
        };
        let display = ties.display;
        let mut j = crate::lay::nodes_json_with(&sc, bends, display);
        if springs && let Json::Object(o) = &mut j {
            // the springs' lay is a solver's (Solver::new): the answer's
            // time is checked before it
            on_time(&r.id)?;
            // bounded as the turns are (TURNS_VALUES_MAX values an answer)
            let list =
                crate::lay::springs_json_with(&sc, TURNS_VALUES_MAX, looks).map_err(|e| {
                    Stop(Reply::detail(
                        422,
                        format!(
                            "{}: springs: its {} springs take {} values to answer, more than \
                         the viewer's {} (ask without springs)",
                            r.id, e.springs, e.values, e.cap
                        ),
                    ))
                })?;
            o.push(("springs".into(), list));
        }
        if twists && let Json::Object(o) = &mut j {
            // the rest lengths are a solver's lay (Solver::new): the
            // answer's time is checked before it
            on_time(&r.id)?;
            // bounded as the springs are (TURNS_VALUES_MAX values an answer)
            let list = crate::lay::twists_json(&sc, TURNS_VALUES_MAX).map_err(|e| {
                Stop(Reply::detail(
                    422,
                    format!(
                        "{}: twists: its {} twisted segments take {} values to answer, more \
                         than the viewer's {} (ask without twists)",
                        r.id, e.twists, e.values, e.cap
                    ),
                ))
            })?;
            o.push(("twists".into(), list));
        }
        if couplings && let Json::Object(o) = &mut j {
            // the ratio is the model's (Model::new): the answer's time is
            // checked before it
            on_time(&r.id)?;
            // bounded as the springs are (TURNS_VALUES_MAX values an answer)
            let list =
                crate::lay::couplings_json_with(&sc, TURNS_VALUES_MAX, display).map_err(|e| {
                    Stop(Reply::detail(
                        422,
                        format!(
                            "{}: couplings: its {} couplings take {} values to answer, more than \
                         the viewer's {} (ask without couplings)",
                            r.id, e.couplings, e.values, e.cap
                        ),
                    ))
                })?;
            o.push(("couplings".into(), list));
        }
        if pins && let Json::Object(o) = &mut j {
            on_time(&r.id)?;
            // bounded as the springs are (TURNS_VALUES_MAX values an answer)
            let fields = crate::lay::pins_json_with(&sc, TURNS_VALUES_MAX, display).map_err(|e| {
                Stop(Reply::detail(
                    422,
                    format!(
                        "{}: pins: its {} pins and {} slots take {} values to answer, more than \
                         the viewer's {} (ask without pins)",
                        r.id, e.pins, e.slots, e.values, e.cap
                    ),
                ))
            })?;
            o.extend(fields);
        }
        if let Json::Object(o) = &mut j {
            o.extend(Self::joints_fields(
                r,
                &sc,
                (screws, joint_springs),
                display,
            )?);
        }
        if let Json::Object(o) = &mut j {
            o.extend(Self::touching_fields(r, &sc, ties, looks)?);
        }
        Self::last_fields(r, &sc, ties, &mut j)?;
        Ok(Reply::json(200, &j))
    }

    /// The passes that add each entry's last fields, in the protocol's
    /// order: `draw` (rung AN.8), then `form` (rung AN.9), then `sizes`
    /// (rung AN.10), each where asked.
    fn last_fields(r: &Run, sc: &Scene, ties: Ties, j: &mut Json) -> R<()> {
        if ties.draw {
            Self::with_draws(r, sc, j)?;
        }
        if ties.form {
            Self::with_forms(r, sc, j)?;
        }
        if ties.sizes {
            Self::with_sizes(r, sc, j)?;
        }
        Ok(())
    }

    /// `&sizes=1`'s pass over the answer `j` (rung AN.10): each slot's,
    /// contact's, law's, force law's and coupling's sizes from the scene as
    /// its last fields ([`crate::lay::with_sizes`]), bounded as each list is
    /// (`TURNS_VALUES_MAX` values), a list past it 422 naming `sizes`.
    fn with_sizes(r: &Run, sc: &Scene, j: &mut Json) -> R<()> {
        crate::lay::with_sizes(j, sc, TURNS_VALUES_MAX).map_err(|(key, e)| {
            Stop(Reply::detail(
                422,
                format!(
                    "{}: sizes: its {} {key} take {} values to answer with their sizes, more \
                     than the viewer's {} (ask without sizes)",
                    r.id, e.items, e.values, e.cap
                ),
            ))
        })
    }

    /// `&form=1`'s pass over the answer `j` (rung AN.9): each spring's and
    /// joint spring's drawn form as its last fields
    /// ([`crate::lay::with_forms`]), bounded as each list is
    /// (`TURNS_VALUES_MAX` values), a list past it 422 naming `form`.
    fn with_forms(r: &Run, sc: &Scene, j: &mut Json) -> R<()> {
        crate::lay::with_forms(j, sc, TURNS_VALUES_MAX).map_err(|(key, e)| {
            Stop(Reply::detail(
                422,
                format!(
                    "{}: form: its {} {key} take {} values to answer with their form, more than \
                     the viewer's {} (ask without form)",
                    r.id, e.items, e.values, e.cap
                ),
            ))
        })
    }

    /// `&draw=1`'s pass over the answer `j` (rung AN.8): each entry's scene
    /// `draw` as its last field ([`crate::lay::with_draws`]), bounded as each
    /// kind's list is (`TURNS_VALUES_MAX` values), a list past it 422 naming
    /// `draw`.
    fn with_draws(r: &Run, sc: &Scene, j: &mut Json) -> R<()> {
        crate::lay::with_draws(j, sc, TURNS_VALUES_MAX).map_err(|(key, e)| {
            Stop(Reply::detail(
                422,
                format!(
                    "{}: draw: its {} {key} take {} values to answer with their draw, more than \
                     the viewer's {} (ask without draw)",
                    r.id, e.items, e.values, e.cap
                ),
            ))
        })
    }

    /// `/api/turns` (rung N.3, an addition within protocol 1): each tendon
    /// cord's wrap angles and drum wound lengths for frames `start ..
    /// start + count` from the run's `tendon.npz` ([`crate::turns`]): what
    /// the app needs, besides the frames and the nodes, to draw the whole
    /// turns of a wrap and a drum.  404 for a scene alone (no frames) and
    /// for a run with no `tendon.npz` (a particle run, or one whose file
    /// was removed: the app then draws the trajectory's points); 416 for a
    /// frame past the end; 422 for a file the reader refuses.
    ///
    /// `joints` (rung N.6, `&joints=1`) adds `joints`: each moving body's
    /// drive and each stop's force over the same frames ([`Joints`]), what
    /// the app's read-out and plot show beside a body's coordinate.  The
    /// frames an answer may carry are then counted with those values too,
    /// so it stays within [`TURNS_VALUES_MAX`]; without it the answer is
    /// N.3's, byte for byte.
    ///
    /// `rates` (rung M.6, `&rates=1`, read only with `joints`) adds to each
    /// of `joints.dofs` its `rate` over the same frames ([`Rates`]), counted
    /// in the frames' values as well; without it the answer is N.6's, byte
    /// for byte.
    ///
    /// `springs` (rung F.4, `&springs=1`) adds `springs`, each spring's
    /// force and length ([`Springs`]); `twists` (rung J.5, 1.9.0,
    /// `&twists=1`) adds `twists` after it, each twisted segment's angle and
    /// helix length ([`Twists`], matched by `meta.twists`, a mismatch
    /// refused naming the file); both counted in the frames' values; without
    /// either the answer is what it was, byte for byte.
    ///
    /// `runners` (rung K.7, 1.10.0, `&runners=1`) adds `runners` after
    /// them, each runner's place along its guide, normal force and friction
    /// ([`Runners`], matched by `meta.runners`, a mismatch refused naming
    /// the file), counted in the frames' values; without it the answer is
    /// what it was, byte for byte.
    ///
    /// `couplings` (rung U.6, 1.12.0, `&couplings=1`) adds `couplings`
    /// after them, each coupling's transmitted force or torque, its `d` and
    /// its loss ([`Couplings`], matched by `meta.couplings`, a mismatch
    /// refused naming the file), counted in the frames' values; without it
    /// the answer is what it was, byte for byte.
    ///
    /// `pins` (rung W.6, 1.13.0, `&pins=1`) adds, in a run with a pin, a
    /// last field `pins`, and in a run with a slot a last field `slots`
    /// (after `couplings` and `pins` when asked): each one's reaction
    /// components a frame along its normals ([`Pins`], matched by
    /// `meta.pins` and `meta.slots`, a mismatch refused naming the file),
    /// counted in the frames' values; a run with neither answers what it
    /// did without it, byte for byte, as does an answer without it.
    ///
    /// `screws` (rung X.6, 1.14.0, `&screws=1`) adds, in a run with a
    /// screw, a last field `screws` (after the pins' when asked): each
    /// screw's turn and friction torque a frame ([`Screws`], matched by
    /// `meta.screws`); `joint_springs` (`&joint_springs=1`) adds, in a run
    /// with a spring on a joint, a last field `joint_springs` (after
    /// `screws`): each one's moment and coordinate a frame
    /// ([`JointSprings`], matched by `meta.joint_springs`); a mismatch
    /// refused naming the file, each counted in the frames' values; a run
    /// without one answers what it did without it, byte for byte, as does
    /// an answer without it.
    ///
    /// `contacts` (rung Y.7, 1.15.0, `&contacts=1`) adds a last field
    /// `contacts` (after `joint_springs` when both are asked): each
    /// contact's normal force, friction force, gap and contact point a
    /// frame ([`Contacts`], matched by `meta.contacts`, a mismatch refused
    /// naming the file), eight values a contact a frame counted in the
    /// frames' values; `[]` for a run with none, as `springs` answers;
    /// without it the answer is what it was, byte for byte.
    ///
    /// `laws` (rung Z.6, 1.16.0, `&laws=1`) adds a last field `laws` (after
    /// `contacts` when both are asked): each law's force, gap, friction and
    /// `body_a`'s coordinate wrapped into its table a frame ([`Laws`],
    /// matched by `meta.laws` and `meta.dofs`, a mismatch refused naming the
    /// file), four values a law a frame counted in the frames' values; `[]`
    /// for a run with none; without it the answer is what it was, byte for
    /// byte.
    ///
    /// `reactions` (rung AA.6, 1.17.0, `&reactions=1`) adds a last field
    /// `reactions` (after `laws` when both are asked, so after `runners`
    /// and every series asked): each body's joint reaction, force and
    /// moment, world vectors a frame ([`Reactions`], matched by
    /// `meta.reactions`, the scene's bodies, a mismatch refused naming the
    /// file), six values a body a frame counted in the frames' values;
    /// `[]` for a run that wrote none (no chain nor pin, or a run before
    /// 1.17.0); without it the answer is what it was, byte for byte.
    ///
    /// `coords` (rung AC.8, 1.19.0, `&coords=1`) adds a last field `coords`
    /// (after `reactions` when both are asked, so after every series asked):
    /// each body of more than one coordinate's `q` and `v`, an n-vector a
    /// frame ([`Coords`], named by `meta.coords`, a mismatch refused naming
    /// the file), 2 n values a body a frame counted in the frames' values;
    /// `[]` for a run with none; without it the answer is what it was, byte
    /// for byte.
    ///
    /// `forces` (rung AD.6, 1.20.0, `&forces=1`) adds a last field `forces`
    /// (after `coords` when both are asked, so after every series asked):
    /// each force law's force and length a frame ([`Forces`], matched by
    /// `meta.forces`' names and kinds, a mismatch refused naming the file),
    /// two values a force law a frame counted in the frames' values; `[]`
    /// for a run with none; without it the answer is what it was, byte for
    /// byte.
    fn turns(&self, r: &Run, start: usize, count: Option<usize>, with: Joined) -> R<Reply> {
        let Joined {
            joints,
            rates,
            items: Items { springs, twists },
            solved,
        } = with;
        let Solved {
            runners,
            couplings,
            pins,
            ..
        } = solved;
        let v = self.view_of(r)?;
        let frames = v.len();
        if start >= frames {
            return Err(Stop(Reply::detail(
                416,
                format!("frame {start} of {frames}"),
            )));
        }
        let Some(sc) = self.scene_of(r)? else {
            return Err(Stop(Reply::detail(
                404,
                format!("{}: its scene is not under the roots", r.id),
            )));
        };
        if !self.has_file(r, TENDON)? {
            return Err(Stop(Reply::detail(404, format!("{}: no {TENDON}", r.id))));
        }
        on_time(&r.id)?;
        let t = self.tendon_cached(r, &self.turns, |src, label| {
            Turns::read(src, label, &sc, frames)
        })?;
        let j = self.tendon_if(joints, r, &self.joints, |src, label| {
            Joints::read(src, label, &sc, frames)
        })?;
        let v = self.tendon_if(joints && rates, r, &self.rates, |src, label| {
            Rates::read(src, label, &sc, frames)
        })?;
        let sp = self.tendon_if(springs, r, &self.springs, |src, label| {
            Springs::read(src, label, &sc, frames)
        })?;
        let tw = self.tendon_if(twists, r, &self.twists, |src, label| {
            Twists::read(src, label, &sc, frames)
        })?;
        let ru = self.tendon_if(runners, r, &self.runners, |src, label| {
            Runners::read(src, label, &sc, frames)
        })?;
        let co = self.tendon_if(couplings, r, &self.couplings, |src, label| {
            Couplings::read(src, label, &sc, frames)
        })?;
        let pi = self.tendon_if(pins, r, &self.pins, |src, label| {
            Pins::read(src, label, &sc, frames)
        })?;
        let later = self.later_series(r, &sc, frames, solved)?;
        on_time(&r.id)?;
        let per = t.per_frame()
            + j.as_ref().map_or(0, |j| j.per_frame())
            + v.as_ref().map_or(0, |v| v.per_frame())
            + sp.as_ref().map_or(0, |s| s.per_frame())
            + tw.as_ref().map_or(0, |t| t.per_frame())
            + ru.as_ref().map_or(0, |r| r.per_frame())
            + co.as_ref().map_or(0, |c| c.per_frame())
            + pi.as_ref().map_or(0, |p| p.per_frame())
            + later.per_frame();
        let cap = (TURNS_VALUES_MAX / per.max(1)).max(1);
        let count = count.unwrap_or(cap).min(cap);
        let mut body = t.json(start, count);
        if let (Some(j), Json::Object(items)) = (&j, &mut body) {
            items.push(("joints".into(), j.json(start, count, v.as_deref())));
        }
        // rung F.4: the springs' series, the last field, after the joints
        // when both are asked
        if let (Some(sp), Json::Object(items)) = (&sp, &mut body) {
            items.push(("springs".into(), sp.json(start, count)));
        }
        // rung J.5: the twisted segments' series, the last field, after
        // the springs when both are asked
        if let (Some(tw), Json::Object(items)) = (&tw, &mut body) {
            items.push(("twists".into(), tw.json(start, count)));
        }
        // rung K.7: the runners' series, the last field, after the twisted
        // segments when both are asked
        if let (Some(ru), Json::Object(items)) = (&ru, &mut body) {
            items.push(("runners".into(), ru.json(start, count)));
        }
        // rung U.6: the couplings' series, the last field, after the
        // runners when both are asked
        if let (Some(co), Json::Object(items)) = (&co, &mut body) {
            items.push(("couplings".into(), co.json(start, count)));
        }
        // rung W.6: the pins' and the slots' series, the last fields, after
        // the couplings when both are asked; neither for a run with none
        if let (Some(pi), Json::Object(items)) = (&pi, &mut body) {
            items.extend(pi.fields(start, count));
        }
        if let Json::Object(items) = &mut body {
            items.extend(later.fields(start, count));
        }
        Ok(Reply::json(200, &body))
    }

    /// `/api/turns`' last series, each read when `on` asks it (the
    /// screws', the joint springs', the contacts', the laws', the
    /// reactions'): rung Y.7 moved rung X.6's two here beside its own, the
    /// turns' handler having grown past a page; rung Z.6 added the laws',
    /// rung AA.6 the reactions', rung AC.8 the coordinates', rung AD.6 the
    /// force laws' (rung AD.6 passes the parameters as asked, `solved`, the
    /// turns' handler having grown past a page again).
    fn later_series(&self, r: &Run, sc: &Scene, frames: usize, solved: Solved) -> R<Later> {
        let Solved {
            screws,
            joint_springs,
            contacts,
            laws,
            reactions,
            coords,
            forces,
            ..
        } = solved;
        Ok(Later {
            screws: self.tendon_if(screws, r, &self.screws, |src, label| {
                Screws::read(src, label, sc, frames)
            })?,
            joint_springs: self.tendon_if(
                joint_springs,
                r,
                &self.joint_springs,
                |src, label| JointSprings::read(src, label, sc, frames),
            )?,
            contacts: self.tendon_if(contacts, r, &self.contacts, |src, label| {
                Contacts::read(src, label, sc, frames)
            })?,
            laws: self.tendon_if(laws, r, &self.laws, |src, label| {
                Laws::read(src, label, sc, frames)
            })?,
            reactions: self.tendon_if(reactions, r, &self.reactions, |src, label| {
                Reactions::read(src, label, sc, frames)
            })?,
            coords: self.tendon_if(coords, r, &self.coords, |src, label| {
                Coords::read(src, label, sc, frames)
            })?,
            forces: self.tendon_if(forces, r, &self.forces, |src, label| {
                Forces::read(src, label, sc, frames)
            })?,
        })
    }

    /// `/api/nodes`' last fields, each when asked: rung Y.7's contacts,
    /// then rung Z.6's laws, then rung AD.6's force laws (with `looks` each
    /// one's colour), then rung AH.1's stops, then rung AN.11's loads (each
    /// `[]` for a scene with none), each bounded as the
    /// springs are ([`TURNS_VALUES_MAX`] values an answer) and refused past
    /// it naming its parameter; rung Z.6 moved the contacts' here beside its
    /// own, the nodes' handler having grown past a page.
    fn touching_fields(r: &Run, sc: &Scene, ties: Ties, looks: bool) -> R<Vec<(String, Json)>> {
        let Ties {
            contacts,
            laws,
            forces,
            stops,
            loads,
            display,
            ..
        } = ties;
        let mut out = Vec::new();
        if contacts {
            on_time(&r.id)?;
            // bounded as the springs are (TURNS_VALUES_MAX values an answer)
            out.extend(
                crate::lay::contacts_json_with(sc, TURNS_VALUES_MAX, display).map_err(|e| {
                    Stop(Reply::detail(
                        422,
                        format!(
                            "{}: contacts: its {} contacts take {} values to answer, more than \
                             the viewer's {} (ask without contacts)",
                            r.id, e.items, e.values, e.cap
                        ),
                    ))
                })?,
            );
        }
        if laws {
            // the profile is laid through the model (Model::new): the
            // answer's time is checked before it
            on_time(&r.id)?;
            // bounded as the springs are (TURNS_VALUES_MAX values an answer)
            out.extend(crate::lay::laws_json(sc, TURNS_VALUES_MAX).map_err(|e| {
                Stop(Reply::detail(
                    422,
                    format!(
                        "{}: laws: its {} laws take {} values to answer, more than the \
                         viewer's {} (ask without laws)",
                        r.id, e.items, e.values, e.cap
                    ),
                ))
            })?);
        }
        if forces {
            // a bumper's rest length is a solver's lay (Solver::new): the
            // answer's time is checked before it
            on_time(&r.id)?;
            // bounded as the springs are (TURNS_VALUES_MAX values an answer)
            out.extend(
                crate::lay::forces_json_with(sc, TURNS_VALUES_MAX, looks, display).map_err(
                    |e| {
                        Stop(Reply::detail(
                            422,
                            format!(
                                "{}: forces: its {} force laws take {} values to answer, more than \
                             the viewer's {} (ask without forces)",
                                r.id, e.items, e.values, e.cap
                            ),
                        ))
                    },
                )?,
            );
        }
        if stops {
            on_time(&r.id)?;
            // bounded as the springs are (TURNS_VALUES_MAX values an answer)
            out.extend(
                crate::lay::stops_json_with(sc, TURNS_VALUES_MAX, display).map_err(|e| {
                    Stop(Reply::detail(
                        422,
                        format!(
                            "{}: stops: its {} stops take {} values to answer, more than the \
                         viewer's {} (ask without stops)",
                            r.id, e.items, e.values, e.cap
                        ),
                    ))
                })?,
            );
        }
        if loads {
            on_time(&r.id)?;
            // bounded as the springs are (TURNS_VALUES_MAX values an answer)
            out.extend(
                crate::lay::loads_json_with(sc, TURNS_VALUES_MAX, display).map_err(|e| {
                    Stop(Reply::detail(
                        422,
                        format!(
                            "{}: loads: its {} loads take {} values to answer, more than the \
                             viewer's {} (ask without loads)",
                            r.id, e.items, e.values, e.cap
                        ),
                    ))
                })?,
            );
        }
        Ok(out)
    }

    /// `/api/nodes`' fields of rung X.6 (1.14.0): the screws, then the
    /// joint springs, each when asked and the scene has one, each bounded
    /// as the springs are ([`TURNS_VALUES_MAX`] values an answer) and refused
    /// past it naming its parameter; with `display` (rung AH.4) each screw's
    /// thread `diameter`.
    fn joints_fields(
        r: &Run,
        sc: &Scene,
        asked: (bool, bool),
        display: bool,
    ) -> R<Vec<(String, Json)>> {
        type Lay = fn(&Scene, usize) -> Result<Vec<(String, Json)>, crate::lay::TooManyItems>;
        let (screws, joint_springs) = asked;
        let screws_lay: Lay = if display {
            |sc, cap| crate::lay::screws_json_with(sc, cap, true)
        } else {
            crate::lay::screws_json
        };
        let joints: [(bool, &str, &str, Lay); 2] = [
            (screws, "screws", "screws", screws_lay),
            (
                joint_springs,
                "joint_springs",
                "joint springs",
                crate::lay::joint_springs_json,
            ),
        ];
        let mut out = Vec::new();
        for (on, key, noun, lay) in joints {
            if on {
                on_time(&r.id)?;
                out.extend(lay(sc, TURNS_VALUES_MAX).map_err(|e| {
                    Stop(Reply::detail(
                        422,
                        format!(
                            "{}: {key}: its {} {noun} take {} values to answer, more than the \
                             viewer's {} (ask without {key})",
                            r.id, e.items, e.values, e.cap
                        ),
                    ))
                })?);
            }
        }
        Ok(out)
    }

    /// [`App::tendon_cached`] when `on` (a parameter asked), `None`
    /// otherwise: what `/api/turns` joins to the turns, each read only when
    /// asked (rung W.6 named it, the turns' series having grown to seven).
    fn tendon_if<T>(
        &self,
        on: bool,
        r: &Run,
        cache: &Mutex<Lru<FileKey, Arc<T>>>,
        read: impl FnOnce(crate::turns::Src<'_>, &Path) -> Result<T, TurnsError>,
    ) -> R<Option<Arc<T>>> {
        if on {
            self.tendon_cached(r, cache, read).map(Some)
        } else {
            Ok(None)
        }
    }

    /// A run's `tendon.npz` read by `read` (the turns or the joints),
    /// cached in `cache` keyed on the file (or the container with the
    /// member's name joined on: a container is a file, so the two never
    /// meet).  A container's member is read into memory, so its size is
    /// bounded first (rung V.5, as a container's trajectory is).  A file
    /// the reader refuses is 422 naming it.
    fn tendon_cached<T>(
        &self,
        r: &Run,
        cache: &Mutex<Lru<FileKey, Arc<T>>>,
        read: impl FnOnce(crate::turns::Src<'_>, &Path) -> Result<T, TurnsError>,
    ) -> R<Arc<T>> {
        let refused = |e: TurnsError| Stop(Reply::detail(422, e.0));
        let src_path = if r.container {
            r.path.clone()
        } else {
            let p = r.folder.join(TENDON);
            check(&p, &self.roots)?;
            p
        };
        let mut key = file_key(&src_path)
            .map_err(|e| Stop(Reply::detail(422, format!("{}: {e}", text(&src_path)))))?;
        if r.container {
            key.0 = key.0.join(TENDON);
        }
        let cached = crate::sync::lock_or_reset(cache, |l| l.items.clear()).get(&key);
        if let Some(t) = cached {
            return Ok(t);
        }
        let t = if r.container {
            let c = self.container_of(r)?;
            if let Some(size) = c.size(TENDON)
                && size > config::CONTAINER_TRAJECTORY_MAX
            {
                return Err(Stop(Reply::detail(
                    422,
                    format!(
                        "{}: {size} bytes, more than the {} of a container's member the \
                         viewer reads into memory",
                        c.label(TENDON),
                        config::CONTAINER_TRAJECTORY_MAX
                    ),
                )));
            }
            let bytes = c.read(TENDON).map_err(|e| Stop(Reply::detail(422, e.0)))?;
            let label = PathBuf::from(c.label(TENDON));
            read(crate::turns::Src::Bytes(Arc::new(bytes)), &label).map_err(refused)?
        } else {
            read(crate::turns::Src::File(&src_path), &src_path).map_err(refused)?
        };
        let t = Arc::new(t);
        crate::sync::lock_or_reset(cache, |l| l.items.clear()).put(key, t.clone());
        Ok(t)
    }

    /// `/api/summary`: summary.md as text, its line ends made `\n` as
    /// Python's text-mode read makes them.
    fn summary(&self, r: &Run) -> R<Reply> {
        let Some(txt) = self.run_file(r, "summary.md")? else {
            return Err(Stop(Reply::detail(404, "no summary.md")));
        };
        let at = self.file_label(r, "summary.md")?;
        let txt = String::from_utf8(txt)
            .map_err(|e| Stop(Reply::detail(422, format!("{at}: not UTF-8 ({e})"))))?;
        let txt = txt.replace("\r\n", "\n").replace('\r', "\n");
        Ok(Reply::new(
            200,
            "text/plain; charset=utf-8",
            txt.into_bytes(),
        ))
    }

    /// `/` and the app's files, or the placeholder page without the app.
    fn static_file(path: &str) -> Reply {
        if !crate::assets::built() {
            if path == "/" {
                return Reply::new(
                    200,
                    "text/html; charset=utf-8",
                    crate::assets::PLACEHOLDER.as_bytes().to_vec(),
                );
            }
            return not_found(path);
        }
        match crate::assets::get(path) {
            Some((bytes, ct, cache)) => {
                let mut r =
                    Reply::new(200, ct, bytes.to_vec()).header("etag", crate::assets::etag(bytes));
                if let Some(c) = cache {
                    r = r.header("cache-control", c);
                }
                r
            }
            None => not_found(path),
        }
    }
}

/// What an address the server does not have is answered with (rung M.3;
/// walk 6: `/nosuchpage` gave a browser the API's raw `{"detail":"Not
/// Found"}`).  Under `/api` it is the API's answer as it always was, a
/// program's to read; anywhere else a person typed or followed it, and
/// gets a page saying so with a link back to the viewer at `/`.  The path
/// is written into the page escaped (it is the asker's text); it is
/// already bounded by `within_limits`.  Kept out of every cache: the page
/// it stands for may yet be built.
fn not_found(path: &str) -> Reply {
    if path == "/api" || path.starts_with("/api/") {
        return Reply::detail(404, "Not Found");
    }
    Reply::new(
        404,
        "text/html; charset=utf-8",
        not_found_page(path).into_bytes(),
    )
    .header("cache-control", "no-cache")
}

/// The page itself: the viewer's colours (dark, or light where the
/// browser prefers it), the address asked for, and the way back.
fn not_found_page(path: &str) -> String {
    let mut shown = String::with_capacity(path.len());
    for c in path.chars() {
        match c {
            '&' => shown.push_str("&amp;"),
            '<' => shown.push_str("&lt;"),
            '>' => shown.push_str("&gt;"),
            '"' => shown.push_str("&quot;"),
            '\'' => shown.push_str("&#39;"),
            c if c.is_control() => shown.push('\u{fffd}'),
            c => shown.push(c),
        }
    }
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
<title>Not found - Involve</title>\n\
<style>\n\
:root {{ color-scheme: dark light; --bg: #1f1f1f; --fg: #cccccc; --muted: #9d9d9d; --link: #4daafc; }}\n\
@media (prefers-color-scheme: light) {{ :root {{ --bg: #ffffff; --fg: #1b1f24; --muted: #5f6368; --link: #005fb8; }} }}\n\
body {{ margin: 0; background: var(--bg); color: var(--fg); font: 14px/1.5 system-ui, sans-serif; }}\n\
main {{ max-width: 36rem; margin: 15vh auto 0; padding: 0 16px; }}\n\
h1 {{ font-size: 18px; font-weight: 600; margin: 0 0 8px; }}\n\
code {{ color: var(--muted); overflow-wrap: anywhere; }}\n\
a {{ color: var(--link); }}\n\
</style>\n</head>\n<body>\n<main>\n\
<h1>Nothing here</h1>\n\
<p>This Involve server has no page at <code>{shown}</code>.</p>\n\
<p><a id=\"home\" href=\"/\">Open the viewer</a>, where the Files view lists every run and scene the server serves.</p>\n\
</main>\n</body>\n</html>\n"
    )
}
