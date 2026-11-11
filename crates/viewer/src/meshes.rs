//! Meshes: a body's STL as an indexed triangle mesh, decimated on request,
//! cached (`ui/server/meshes.py`), and the mesh encoding `IVM1`:
//!
//! ```text
//! mesh := "IVM1"  u32 nv  u32 nf  f32 vertices[nv][3]  u32 faces[nf][3]
//! ```
//!
//! Body frame, metres, little-endian.  A binary STL is read as its float32
//! triangles; an ASCII one as trimesh reads it (each coordinate parsed as a
//! double, then rounded to float32 by `np.asarray(.., float32)`).  Vertices
//! are welded by exact coordinate: identical float32 triples are one
//! vertex, ordered as `np.unique` orders the triples' 12 bytes
//! (lexicographically, byte by byte; -0.0 and 0.0 differ), each face its
//! three indices into that order.  So a mesh served as written is the
//! Python server's to the byte.
//!
//! A mesh over the request's face budget is decimated by quadric edge
//! collapse ([`crate::decimate`]); the Python server uses VTK's
//! `vtkQuadricDecimation` there, and the two need not pick the same
//! collapses (RUST-GOAL.md, R.7: the same budget, a Hausdorff distance no
//! worse).  The result is cached in memory, and on disk when the server has
//! a cache folder, keyed on the STL's real path, size, mtime and the budget,
//! so a re-exported mesh is never served stale.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use crate::paths::{Refused, check, real, text};

/// The mesh's magic.
pub const MAGIC: &[u8; 4] = b"IVM1";
/// The default level of detail: faces per body (`meshes.DISPLAY_FACES`).  A
/// dozen bodies at this is ~0.6 M triangles on the GPU - a laptop's browser
/// renders that at frame rate - and 50 k faces still shows a drum's grooves.
pub const DISPLAY_FACES: usize = 50_000;
const STL_HEADER: usize = 80;
const STL_RECORD: usize = 50;

/// A mesh that could not be read.
#[derive(Clone, Debug)]
pub struct MeshError(pub String);

impl std::fmt::Display for MeshError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// The STL's face count when the binary header's count matches the file
/// size (a binary STL), else None.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a file's u64 size: every release target is 64-bit, where usize holds it"
)]
fn binary_count(path: &Path) -> Result<Option<usize>, MeshError> {
    use std::io::Read;
    let size = std::fs::metadata(path)
        .map_err(|e| MeshError(format!("{}: {e}", path.display())))?
        .len() as usize;
    let mut f =
        std::fs::File::open(path).map_err(|e| MeshError(format!("{}: {e}", path.display())))?;
    let mut head = Vec::with_capacity(STL_HEADER + 4);
    (&mut f)
        .take((STL_HEADER + 4) as u64)
        .read_to_end(&mut head)
        .map_err(|e| MeshError(e.to_string()))?;
    Ok(binary_count_of(&head, size))
}

/// [`binary_count`] from the file's first bytes and its size.
fn binary_count_of(head: &[u8], size: usize) -> Option<usize> {
    if let Some(n) = u32_le(head, STL_HEADER) {
        let n = n as usize;
        if (n as u128) * (STL_RECORD as u128) + (STL_HEADER as u128) + 4 == size as u128 {
            return Some(n);
        }
    }
    None
}

/// The face count of an STL without reading it all (`stl_face_count`):
/// the binary header's count when it matches the file size, else by reading.
///
/// # Errors
///
/// The file cannot be read or is not an STL.
pub fn stl_face_count(path: &Path) -> Result<usize, MeshError> {
    match binary_count(path)? {
        Some(n) => Ok(n),
        None => Ok(read_stl(path)?.1.len()),
    }
}

/// [`stl_face_count`] of an STL held in memory (a container's member,
/// rung V.1), `label` naming it in a message.
///
/// # Errors
///
/// The bytes are not an STL.
pub fn stl_face_count_bytes(bytes: &[u8], label: &Path) -> Result<usize, MeshError> {
    match binary_count_of(bytes, bytes.len()) {
        Some(n) => Ok(n),
        None => Ok(read_stl_bytes(bytes, label)?.1.len()),
    }
}

/// The triangles' corners of an ASCII STL, as trimesh's loader parses them
/// (every `vertex x y z` line, in order), rounded to float32.
#[expect(
    clippy::cast_possible_truncation,
    reason = "an ASCII STL's coordinate parsed as Python's float, then stored as the f32 IVM1 holds"
)]
fn ascii_triangles(path: &Path, bytes: &[u8]) -> Result<Vec<[f32; 3]>, MeshError> {
    let txt = String::from_utf8_lossy(bytes);
    let mut out = Vec::new();
    for line in txt.lines() {
        let mut it = line.split_whitespace();
        if it.next().is_none_or(|w| !w.eq_ignore_ascii_case("vertex")) {
            continue;
        }
        let mut v = [0f32; 3];
        for c in &mut v {
            let w = it.next().ok_or_else(|| {
                MeshError(format!(
                    "{}: a vertex line without 3 numbers",
                    path.display()
                ))
            })?;
            *c = crate::py::py_float(w)
                .ok_or_else(|| MeshError(format!("{}: {w:?} is not a number", path.display())))?
                as f32;
        }
        out.push(v);
    }
    if out.is_empty() || out.len() % 3 != 0 {
        return Err(MeshError(format!("{}: not an STL", path.display())));
    }
    Ok(out)
}

/// A triangle mesh: (vertices `[nv][3]` float32, faces `[nf][3]` u32).
pub type TriMesh = (Vec<[f32; 3]>, Vec<[u32; 3]>);

/// `read_stl`: (vertices `[nv][3]` float32, faces `[nf][3]` u32), welded.
///
/// # Errors
///
/// The file cannot be read or is not an STL.
pub fn read_stl(path: &Path) -> Result<TriMesh, MeshError> {
    let bytes = std::fs::read(path).map_err(|e| MeshError(format!("{}: {e}", path.display())))?;
    read_stl_bytes(&bytes, path)
}

/// [`read_stl`] of an STL's bytes (a file's, or a container's member read
/// into memory, rung V.1), `path` naming it in a message.
///
/// # Errors
///
/// The bytes are not an STL.
pub fn read_stl_bytes(bytes: &[u8], path: &Path) -> Result<TriMesh, MeshError> {
    let tri: Vec<[f32; 3]> = match binary_count_of(bytes, bytes.len()) {
        Some(n) if n > involve_scene::stl::MAX_FACES => {
            return Err(MeshError(format!(
                "{}: a binary STL of {n} facets: more than the {} a mesh may have",
                path.display(),
                involve_scene::stl::MAX_FACES
            )));
        }
        Some(n) => {
            // n records after the header and the count (binary_count_of
            // checked the size): the normal, three vertices, the attribute
            let mut t = Vec::with_capacity(3 * n);
            let records = bytes.get(STL_HEADER + 4..).unwrap_or_default();
            for record in records.chunks_exact(STL_RECORD).take(n) {
                for k in 0..3 {
                    let o = 12 + 12 * k;
                    let c = |j: usize| f32_le(record, o + 4 * j).unwrap_or(f32::NAN);
                    t.push([c(0), c(1), c(2)]);
                }
            }
            t
        }
        None => ascii_triangles(path, bytes)?,
    };
    // rung V.3's rules, as the scene's reader has them: a mesh is facets,
    // each corner a finite point (NaN would weld, decimate and reach the
    // app as a vertex nowhere)
    if tri.is_empty() {
        return Err(MeshError(format!(
            "{}: an STL with no facets",
            path.display()
        )));
    }
    let far = involve_scene::stl::MAX_COORDINATE;
    if let Some(i) = tri
        .iter()
        .position(|v| !v.iter().all(|x| f64::from(*x).abs() <= far))
    {
        return Err(MeshError(format!(
            "{}: facet {}'s vertex {} is not finite or past {far:e} ({:?})",
            path.display(),
            i / 3,
            i % 3,
            tri[i]
        )));
    }
    Ok(weld(&tri))
}

/// The 12 bytes of a float32 triple, as `np.unique` compares them.
fn key(v: &[f32; 3]) -> [u8; 12] {
    let mut k = [0u8; 12];
    for j in 0..3 {
        k[4 * j..4 * j + 4].copy_from_slice(&v[j].to_le_bytes());
    }
    k
}

/// Welds triangle corners into a vertex list and faces (`np.unique` over
/// the corners' bytes with `return_inverse`): the unique triples in byte
/// order, each corner its triple's index there.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a mesh's face, vertex and node indices fit u32 below V.4's size cap (4 G faces is 200 GB of STL)"
)]
pub fn weld(tri: &[[f32; 3]]) -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
    let keys: Vec<[u8; 12]> = tri.iter().map(key).collect();
    let mut order: Vec<u32> = (0..tri.len() as u32).collect();
    order.sort_by(|&a, &b| keys[a as usize].cmp(&keys[b as usize]));
    let mut verts: Vec<[f32; 3]> = Vec::new();
    let mut inv = vec![0u32; tri.len()];
    for (k, &i) in order.iter().enumerate() {
        if k == 0 || keys[i as usize] != keys[order[k - 1] as usize] {
            verts.push(tri[i as usize]);
        }
        inv[i as usize] = (verts.len() - 1) as u32;
    }
    let faces = inv.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
    (verts, faces)
}

/// The `IVM1` bytes of a mesh.
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a mesh's face, vertex and node indices fit u32 below V.4's size cap (4 G faces is 200 GB of STL)"
)]
pub fn encode(verts: &[[f32; 3]], faces: &[[u32; 3]]) -> Vec<u8> {
    let mut out = Vec::with_capacity(12 + 12 * verts.len() + 12 * faces.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&(verts.len() as u32).to_le_bytes());
    out.extend_from_slice(&(faces.len() as u32).to_le_bytes());
    for v in verts {
        for c in v {
            out.extend_from_slice(&c.to_le_bytes());
        }
    }
    for f in faces {
        for c in f {
            out.extend_from_slice(&c.to_le_bytes());
        }
    }
    out
}

/// An `IVM1` buffer's (vertices, faces): the reference decoder's check.
#[must_use]
pub fn decode(buf: &[u8]) -> Option<TriMesh> {
    if buf.len() < 12 || &buf[..4] != MAGIC {
        return None;
    }
    let nv = u32::from_le_bytes(buf[4..8].try_into().ok()?) as usize;
    let nf = u32::from_le_bytes(buf[8..12].try_into().ok()?) as usize;
    if buf.len() != 12 + 12 * nv + 12 * nf {
        return None;
    }
    // the size is checked above, so every read is in range (`?` all the same)
    let f32_at = |o: usize| f32_le(buf, o);
    let u32_at = |o: usize| u32_le(buf, o);
    let v = (0..nv)
        .map(|i| {
            Some([
                f32_at(12 + 12 * i)?,
                f32_at(16 + 12 * i)?,
                f32_at(20 + 12 * i)?,
            ])
        })
        .collect::<Option<Vec<_>>>()?;
    let b = 12 + 12 * nv;
    let f = (0..nf)
        .map(|i| {
            Some([
                u32_at(b + 12 * i)?,
                u32_at(b + 4 + 12 * i)?,
                u32_at(b + 8 + 12 * i)?,
            ])
        })
        .collect::<Option<Vec<_>>>()?;
    Some((v, f))
}

/// The little-endian `u32` at byte `o` of `b`, or `None` past its end.
fn u32_le(b: &[u8], o: usize) -> Option<u32> {
    let bytes: [u8; 4] = b.get(o..o.checked_add(4)?)?.try_into().ok()?;
    Some(u32::from_le_bytes(bytes))
}

/// The little-endian `f32` at byte `o` of `b`, or `None` past its end.
fn f32_le(b: &[u8], o: usize) -> Option<f32> {
    u32_le(b, o).map(f32::from_bits)
}

/// The mesh at no more than `budget` faces (`decimate`); itself when the
/// budget is 0 or already met.
#[must_use]
pub fn at_budget(
    verts: Vec<[f32; 3]>,
    faces: Vec<[u32; 3]>,
    budget: usize,
) -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
    if budget == 0 || faces.len() <= budget {
        return (verts, faces);
    }
    crate::decimate::decimate(&verts, &faces, budget)
}

/// FNV-1a, 64 bit: the disk cache's file names.  A name, not the entry's
/// check: two keys of one name are told apart by the key stored in the
/// entry, and the entry's integrity is its SHA-256 ([`ENTRY_MAGIC`]).
fn fnv64(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// The magic of an entry of the disk cache (rung V.5):
///
/// ```text
/// entry := "IVC1"  u8 sha256[32]  u32 key_len  key[key_len]  IVM1 mesh
/// ```
///
/// The digest covers everything after it (the key and the mesh), and is
/// checked on every read: an entry whose digest, key length or mesh does
/// not check is corrupt (a disk's fault, a write another process
/// interleaved), is deleted and the level is computed again.  An entry
/// whose stored key is not the request's (two keys of one file name) is a
/// miss, replaced by the new level.  Entries are written whole
/// (`involve_atomic`: `NAME.part`, fsynced, renamed), so a kill mid-write
/// leaves a `.part` the cache never reads, and the next write of that
/// entry replaces.
pub const ENTRY_MAGIC: &[u8; 4] = b"IVC1";

/// An entry's bytes for `key` and the `IVM1` mesh `ivm` ([`ENTRY_MAGIC`]).
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a cache key is a path, a size, a time and a budget: far below 4 GB"
)]
pub fn entry_bytes(key: &str, ivm: &[u8]) -> Vec<u8> {
    let mut body = Vec::with_capacity(4 + key.len() + ivm.len());
    body.extend_from_slice(&(key.len() as u32).to_le_bytes());
    body.extend_from_slice(key.as_bytes());
    body.extend_from_slice(ivm);
    let mut out = Vec::with_capacity(36 + body.len());
    out.extend_from_slice(ENTRY_MAGIC);
    out.extend_from_slice(&involve_atomic::sha256::digest(&body));
    out.extend_from_slice(&body);
    out
}

/// What an entry of the disk cache holds, read back.
#[derive(Debug, PartialEq, Eq)]
pub enum Entry {
    /// The mesh of the key asked for.
    Mesh(Vec<u8>),
    /// A whole entry of another key (two keys of one file name).
    OtherKey,
    /// Not an entry (the reason): its digest, its layout or its mesh fails.
    Corrupt(String),
}

/// Reads an entry's bytes ([`ENTRY_MAGIC`]) for `key`.
#[must_use]
pub fn read_entry(bytes: &[u8], key: &str) -> Entry {
    if bytes.len() < 40 || &bytes[..4] != ENTRY_MAGIC {
        return Entry::Corrupt("not an IVC1 entry".into());
    }
    let body = &bytes[36..];
    if involve_atomic::sha256::digest(body)[..] != bytes[4..36] {
        return Entry::Corrupt("its SHA-256 is not the one it holds".into());
    }
    let Some(klen) = u32_le(body, 0).map(|n| n as usize) else {
        return Entry::Corrupt("no key length".into());
    };
    let Some(stored) = body.get(4..4 + klen) else {
        return Entry::Corrupt(format!("a key of {klen} bytes past its end"));
    };
    if stored != key.as_bytes() {
        return Entry::OtherKey;
    }
    let ivm = &body[4 + klen..];
    if decode(ivm).is_none() {
        return Entry::Corrupt("its mesh is not IVM1".into());
    }
    Entry::Mesh(ivm.to_vec())
}

/// How the decimations are bounded (rung V.5; `involve serve
/// --decimate-jobs`).  A decimation is the one answer that may take
/// seconds (the 0.2 M-face drum of the L5 cycle takes about 35 s to 50,000
/// faces on this machine), so it is exempt from the server's per-request
/// time and bounded here instead: how many run at once, how many faces they
/// hold together, how many requests may wait for one and how long, and how
/// long one may run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decimation {
    /// Decimations at once (default: half the cores, at least 1).
    pub jobs: usize,
    /// Requests that may wait - for a slot, or for the same level another
    /// request is computing; one more is answered 503 with `Retry-After`.
    pub queue: usize,
    /// How long a request may wait; past it 503 with `Retry-After`.
    pub wait: Duration,
    /// How long one decimation may run; past it the level is refused (503,
    /// nothing cached).
    pub timeout: Duration,
    /// The faces the running decimations may hold together (each face is
    /// a few hundred bytes of the decimation's state: the memory bound); a
    /// mesh larger than this runs alone.
    pub faces: usize,
}

/// Faces a decimation's state holds per face of its mesh, measured (rung
/// V.5: the drum, 218,763 faces, peaked at about 100 MB): for the record
/// and [`Decimation::faces`]' default.
pub const BYTES_PER_FACE: usize = 460;

/// A mesh read and welded without a decimation slot when it is at most this
/// many faces (estimated from its STL's size) and its level asks for no
/// decimation: a few milliseconds and a few megabytes.  A larger one takes
/// a slot before it is read, so the reads of large meshes are bounded with
/// their decimations.
pub const FREE_LOAD_FACES: usize = 1_000_000;

impl Decimation {
    /// The queue's default for `jobs` slots: two waiting requests a slot,
    /// at least 8 (a browser asks for a scene's bodies at once).
    #[must_use]
    pub fn queue_for(jobs: usize) -> usize {
        (2 * jobs).max(8)
    }
}

impl Default for Decimation {
    fn default() -> Decimation {
        let cores = std::thread::available_parallelism().map_or(2, std::num::NonZero::get);
        let jobs = (cores / 2).max(1);
        Decimation {
            jobs,
            queue: Decimation::queue_for(jobs),
            wait: Duration::from_secs(120),
            timeout: Duration::from_secs(300),
            // 2 M faces: about 0.9 GB of decimation state at once
            faces: 2_000_000,
        }
    }
}

/// Why a level was not served.
#[derive(Clone, Debug)]
pub enum ServeError {
    /// The mesh could not be read (its file or member, named).
    Mesh(MeshError),
    /// The decimation queue is full, or the wait passed its bound: 503
    /// with `Retry-After` (seconds).
    Busy(String, u64),
    /// The decimation passed its time bound: 503, nothing cached.
    Overtime(String),
}

impl From<MeshError> for ServeError {
    fn from(e: MeshError) -> ServeError {
        ServeError::Mesh(e)
    }
}

/// A mesh served: (IVM1 bytes, face count), or why not.
pub type Served = Result<(Arc<Vec<u8>>, usize), ServeError>;

/// The in-memory cache: (IVM1 bytes and last use by key, bytes held, use
/// counter).
type Memory = (HashMap<String, (Arc<Vec<u8>>, u64)>, u64, u64);

/// The decimation gate's state.
#[derive(Default)]
struct GateState {
    /// The levels being computed now (one request each; the others wait).
    building: HashSet<String>,
    /// Decimation slots taken, and the faces their meshes hold.
    running: usize,
    faces: usize,
    /// Requests waiting (for a slot or a level being computed).
    waiting: usize,
    /// Requests answered 503 by the gate since the server started.
    refused: u64,
}

/// The decimation gate ([`Decimation`]).
pub(crate) struct Gate {
    cfg: Decimation,
    state: Mutex<GateState>,
    cond: Condvar,
}

/// A level this request computes: released (and its waiters woken) when
/// dropped, whatever the outcome.
pub(crate) struct Claim<'a> {
    gate: &'a Gate,
    key: String,
}

impl Drop for Claim<'_> {
    fn drop(&mut self) {
        let mut s = self.gate.lock();
        s.building.remove(&self.key);
        self.gate.cond.notify_all();
    }
}

/// A decimation slot held, with its mesh's faces.
pub(crate) struct Slot<'a> {
    gate: &'a Gate,
    faces: usize,
}

impl Drop for Slot<'_> {
    fn drop(&mut self) {
        let mut s = self.gate.lock();
        s.running -= 1;
        s.faces -= self.faces;
        self.gate.cond.notify_all();
    }
}

impl Gate {
    fn new(cfg: Decimation) -> Gate {
        Gate {
            cfg,
            state: Mutex::new(GateState::default()),
            cond: Condvar::new(),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, GateState> {
        // counters and a set of keys: a panic elsewhere (caught at the
        // request boundary) cannot leave them half-changed, since every
        // change is one statement under this lock; a poisoned lock is
        // therefore used as it is, never reset (a reset would forget the
        // slots other requests hold)
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Waits, as one of the queue's requests, until `ready` (under the
    /// lock) or the wait's bound; `what` names the wait in a refusal.
    fn wait_for(
        &self,
        what: &str,
        mut ready: impl FnMut(&mut GateState) -> bool,
    ) -> Result<(), ServeError> {
        let deadline = Instant::now() + self.cfg.wait;
        let mut s = self.lock();
        if ready(&mut s) {
            return Ok(());
        }
        if s.waiting >= self.cfg.queue {
            s.refused += 1;
            return Err(ServeError::Busy(
                format!(
                    "{what}: the decimation queue is full ({} running, {} waiting, at most {} \
                     waiting)",
                    s.running, s.waiting, self.cfg.queue
                ),
                RETRY_AFTER_FULL,
            ));
        }
        s.waiting += 1;
        loop {
            let now = Instant::now();
            if now >= deadline {
                s.waiting -= 1;
                s.refused += 1;
                return Err(ServeError::Busy(
                    format!(
                        "{what}: waited {} s for the decimations before it, the server's bound",
                        self.cfg.wait.as_secs()
                    ),
                    RETRY_AFTER_WAITED,
                ));
            }
            s = self
                .cond
                .wait_timeout(s, deadline - now)
                .map_or_else(|p| p.into_inner().0, |(g, _)| g);
            if ready(&mut s) {
                s.waiting -= 1;
                return Ok(());
            }
        }
    }

    /// The level `key` for this request to compute, waiting (in the queue)
    /// while another request computes it; the caller then reads the cache
    /// again, since the other request has most likely cached it.
    fn claim(&self, key: &str, what: &str) -> Result<Claim<'_>, ServeError> {
        self.wait_for(what, |s| s.building.insert(key.to_string()))?;
        Ok(Claim {
            gate: self,
            key: key.to_string(),
        })
    }

    /// A decimation slot for a mesh of `faces`, waited for in the queue.
    fn slot(&self, faces: usize, what: &str) -> Result<Slot<'_>, ServeError> {
        let (jobs, most) = (self.cfg.jobs.max(1), self.cfg.faces);
        self.wait_for(what, |s| {
            let fits = s.running == 0 || s.faces.saturating_add(faces) <= most;
            if s.running < jobs && fits {
                s.running += 1;
                s.faces += faces;
                true
            } else {
                false
            }
        })?;
        Ok(Slot { gate: self, faces })
    }
}

/// `Retry-After` (seconds) when the queue was full: a decimation takes
/// seconds to tens of seconds.
pub const RETRY_AFTER_FULL: u64 = 5;
/// `Retry-After` after a wait passed its bound: the decimations before it
/// are long ones.
pub const RETRY_AFTER_WAITED: u64 = 30;

/// What the cache and the gate hold now, for `/api/status` (rung V.5).
#[derive(Clone, Debug)]
pub struct CacheStatus {
    /// Levels held in memory, and their bytes.
    pub entries: usize,
    /// The bytes they hold.
    pub bytes: u64,
    /// The in-memory bound ([`MEMORY_CACHE_BYTES`]).
    pub limit: u64,
    /// The disk cache's folder, if any.
    pub disk: Option<PathBuf>,
    /// Entries found corrupt on disk, deleted and recomputed, since start.
    pub corrupt: u64,
    /// Decimations running, the faces they hold, requests waiting, and
    /// requests the gate answered 503.
    pub running: usize,
    /// The faces the running decimations hold.
    pub faces: usize,
    /// Requests waiting.
    pub waiting: usize,
    /// Requests answered 503 since start.
    pub refused: u64,
    /// The gate's bounds.
    pub decimation: Decimation,
}

/// The meshes served: an in-memory cache (bounded by bytes, least recently
/// used out first), a disk cache when the server has a folder for one
/// (entries verified on every read: [`ENTRY_MAGIC`]), and the decimation
/// gate: one request computes a level however many ask for it at once, at
/// most [`Decimation::jobs`] decimations run, and the others wait in a
/// bounded queue for a bounded time.
pub struct MeshCache {
    dir: Option<PathBuf>,
    mem: Mutex<Memory>,
    pub(crate) gate: Gate,
    limit: u64,
    corrupt: AtomicU64,
}

/// The in-memory cache's size: a few 0.3 M-face meshes at every level.
pub const MEMORY_CACHE_BYTES: u64 = 512 << 20;

impl MeshCache {
    /// A cache, on disk under `dir/meshes-rs` when given (a folder of its
    /// own: the Python server's `meshes/` beside it holds VTK's decimations,
    /// which this server must not serve as its own), its decimations
    /// bounded by `decimation`.
    #[must_use]
    pub fn new(dir: Option<PathBuf>, decimation: Decimation) -> MeshCache {
        MeshCache {
            dir: dir.map(|d| d.join("meshes-rs")),
            mem: Mutex::new((HashMap::new(), 0, 0)),
            gate: Gate::new(decimation),
            limit: MEMORY_CACHE_BYTES,
            corrupt: AtomicU64::new(0),
        }
    }

    /// What the cache and the decimation gate hold now.
    #[must_use]
    pub fn status(&self) -> CacheStatus {
        let (entries, bytes) = {
            let m = crate::sync::lock_or_reset(&self.mem, |m| *m = (HashMap::new(), 0, 0));
            (m.0.len(), m.1)
        };
        let g = self.gate.lock();
        CacheStatus {
            entries,
            bytes,
            limit: self.limit,
            disk: self.dir.clone(),
            corrupt: self.corrupt.load(Ordering::Relaxed),
            running: g.running,
            faces: g.faces,
            waiting: g.waiting,
            refused: g.refused,
            decimation: self.gate.cfg.clone(),
        }
    }

    fn mem_get(&self, k: &str) -> Option<Arc<Vec<u8>>> {
        let mut m = crate::sync::lock_or_reset(&self.mem, |m| *m = (HashMap::new(), 0, 0));
        m.2 += 1;
        let tick = m.2;
        let e = m.0.get_mut(k)?;
        e.1 = tick;
        Some(e.0.clone())
    }

    fn mem_put(&self, k: &str, buf: Arc<Vec<u8>>) {
        let mut m = crate::sync::lock_or_reset(&self.mem, |m| *m = (HashMap::new(), 0, 0));
        m.2 += 1;
        let tick = m.2;
        let size = buf.len() as u64;
        if let Some(old) = m.0.insert(k.to_string(), (buf, tick)) {
            m.1 -= old.0.len() as u64;
        }
        m.1 += size;
        while m.1 > self.limit && m.0.len() > 1 {
            let Some(oldest) = m.0.iter().min_by_key(|(_, v)| v.1).map(|(k, _)| k.clone()) else {
                break;
            };
            if let Some((b, _)) = m.0.remove(&oldest) {
                m.1 -= b.len() as u64;
            }
        }
    }

    /// `mesh_bytes`: (IVM1 bytes, face count) of the STL at `path` (under a
    /// root) at a face budget, from a cache when it is there.
    ///
    /// # Errors
    ///
    /// The path is outside the roots; inside, the [`ServeError`]: the file
    /// cannot be read or is not an STL, or the decimation's bounds refused.
    pub fn mesh_bytes(
        &self,
        path: &Path,
        roots: &[PathBuf],
        budget: usize,
    ) -> Result<Served, Refused> {
        check(path, roots)?;
        let st = match std::fs::metadata(path) {
            Ok(m) => m,
            Err(e) => {
                return Ok(Err(MeshError(format!("{}: {e}", path.display())).into()));
            }
        };
        let k = format!(
            "{}|{}|{}|{}",
            text(&real(path)),
            st.len(),
            mtime_ns(&st),
            budget
        );
        let what = format!("{} at {budget} faces", path.display());
        Ok(self.serve(&k, &what, budget, st.len(), || read_stl(path)))
    }

    /// [`MeshCache::mesh_bytes`] of a container's member (rung V.1): the
    /// container at `file` (under a root: it is a run the index found),
    /// the member `name` of `size` bytes, its bytes read by `bytes` only
    /// when no cache has the level.  Keyed on the container's real path,
    /// size and mtime and the member's name, so a re-packed file is never
    /// served stale.
    ///
    /// # Errors
    ///
    /// The [`ServeError`]: the member cannot be read or is not an STL, or
    /// the decimation's bounds refused.
    pub fn member_bytes(
        &self,
        file: &Path,
        name: &str,
        size: u64,
        budget: usize,
        bytes: impl FnOnce() -> Result<Vec<u8>, String>,
    ) -> Served {
        let st = match std::fs::metadata(file) {
            Ok(m) => m,
            Err(e) => return Err(MeshError(format!("{}: {e}", file.display())).into()),
        };
        let k = format!(
            "{}[{name}]|{}|{}|{}",
            text(&real(file)),
            st.len(),
            mtime_ns(&st),
            budget
        );
        let label = PathBuf::from(format!("{}[{name}]", file.display()));
        let what = format!("{} at {budget} faces", label.display());
        self.serve(&k, &what, budget, size, || {
            read_stl_bytes(&bytes().map_err(MeshError)?, &label)
        })
    }

    /// The disk entry's path for key `k`.
    fn entry_path(&self, k: &str) -> Option<PathBuf> {
        self.dir
            .as_ref()
            .map(|d| d.join(format!("{:016x}.ivc", fnv64(k))))
    }

    /// The level `k` from the disk cache, if a whole entry for it is
    /// there; a corrupt entry is deleted (and said so on stderr: a disk's
    /// fault is the operator's to know).
    fn disk_get(&self, k: &str) -> Option<Arc<Vec<u8>>> {
        let cp = self.entry_path(k)?;
        let bytes = std::fs::read(&cp).ok()?;
        match read_entry(&bytes, k) {
            Entry::Mesh(ivm) => Some(Arc::new(ivm)),
            Entry::OtherKey => None,
            Entry::Corrupt(why) => {
                let _ = std::fs::remove_file(&cp);
                self.corrupt.fetch_add(1, Ordering::Relaxed);
                eprintln!(
                    "involve serve: {}: a corrupt cache entry ({why}): removed, the level is \
                     computed again",
                    cp.display()
                );
                None
            }
        }
    }

    /// Writes the level `k` to the disk cache, whole or not at all; a
    /// failure (a full disk, a read-only folder) leaves the level in memory
    /// only.
    fn disk_put(&self, k: &str, ivm: &[u8]) {
        let Some(cp) = self.entry_path(k) else {
            return;
        };
        let (Some(dir), Some(name)) = (cp.parent(), cp.file_name()) else {
            return;
        };
        let _ = std::fs::create_dir_all(dir);
        let bytes = entry_bytes(k, ivm);
        let mut batch = involve_atomic::Batch::new(dir);
        let written = batch.write_with(&name.to_string_lossy(), |w| {
            use std::io::Write;
            let half = bytes.len() / 2;
            w.write_all(&bytes[..half])?;
            pause_in_cache_write(&cp);
            w.write_all(&bytes[half..])
        });
        if written.is_ok() {
            let _ = batch.commit();
        }
    }

    /// The level `budget` of the mesh `load` reads (an STL of `size` bytes),
    /// under the cache key `k`; `what` names it in a refusal.
    fn serve(
        &self,
        k: &str,
        what: &str,
        budget: usize,
        size: u64,
        load: impl FnOnce() -> Result<TriMesh, MeshError>,
    ) -> Served {
        // an IVM1 buffer's face count (encode wrote it, or decode checked it)
        let faces_of = |b: &[u8]| u32_le(b, 8).map_or(0, |n| n as usize);
        let cached = || {
            if let Some(b) = self.mem_get(k) {
                return Some(b);
            }
            let b = self.disk_get(k)?;
            self.mem_put(k, b.clone());
            Some(b)
        };
        if let Some(b) = cached() {
            let n = faces_of(&b);
            return Ok((b, n));
        }
        // one request computes the level; the others wait for it (bounded)
        // and then find it cached (or, when the one before failed, compute
        // it themselves)
        let _claim = self.gate.claim(k, what)?;
        if let Some(b) = cached() {
            let n = faces_of(&b);
            return Ok((b, n));
        }
        // read whole into memory below: bounded first by the size the file
        // system or the zip's directory gives (rung V.5)
        if size > crate::config::STL_BYTES_MAX {
            return Err(MeshError(format!(
                "{what}: an STL of {size} bytes: more than the {} the server reads",
                crate::config::STL_BYTES_MAX
            ))
            .into());
        }
        // the faces an STL of this size holds at most (a binary STL's
        // exact count; an ASCII one has fewer)
        let est = usize::try_from(size.saturating_sub(84) / 50).unwrap_or(usize::MAX);
        let decimates = |faces: usize| budget != 0 && faces > budget;
        let mut slot = if est > FREE_LOAD_FACES || decimates(est) {
            Some(self.gate.slot(est, what)?)
        } else {
            None
        };
        let (v, f) = load()?;
        let (v, f) = if decimates(f.len()) {
            if slot.is_none() {
                slot = Some(self.gate.slot(f.len(), what)?);
            }
            let deadline = Instant::now() + self.gate.cfg.timeout;
            let stop = || Instant::now() >= deadline;
            crate::decimate::decimate_until(
                &v,
                &f,
                budget,
                &crate::decimate::Options::default(),
                &stop,
            )
            .ok_or_else(|| {
                ServeError::Overtime(format!(
                    "{what}: the decimation of {} faces did not finish within the server's {} s \
                     (ask for fewer faces, or faces=0 for the mesh as written)",
                    f.len(),
                    self.gate.cfg.timeout.as_secs()
                ))
            })?
        } else {
            (v, f)
        };
        drop(slot);
        let buf = Arc::new(encode(&v, &f));
        self.disk_put(k, &buf);
        self.mem_put(k, buf.clone());
        Ok((buf, f.len()))
    }
}

/// The hidden test hook `INVOLVE_TEST_PAUSE_IN_CACHE_WRITE` (rung V.5, as
/// `involve run`'s `INVOLVE_TEST_PAUSE_IN_WRITE`): set, a cache entry's
/// write holds after its first half until the process is killed (two
/// minutes at most), having said so on stderr - the test of a kill
/// mid-write.
fn pause_in_cache_write(entry: &Path) {
    if std::env::var_os("INVOLVE_TEST_PAUSE_IN_CACHE_WRITE").is_none() {
        return;
    }
    eprintln!("involve: test pause in the cache write {}", entry.display());
    std::thread::sleep(Duration::from_secs(120));
}

/// A file's modification time in nanoseconds since the epoch (`st_mtime_ns`).
#[must_use]
#[expect(
    clippy::cast_possible_wrap,
    reason = "nanoseconds since 1970: an i128 holds them until long after the sun"
)]
pub fn mtime_ns(m: &std::fs::Metadata) -> i128 {
    match m.modified() {
        Ok(t) => match t.duration_since(std::time::UNIX_EPOCH) {
            Ok(d) => d.as_nanos() as i128,
            Err(e) => -(e.duration().as_nanos() as i128),
        },
        Err(_) => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weld_orders_by_bytes_and_keeps_signed_zero_apart() {
        let tri = [
            [1.0f32, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [-0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
        ];
        let (v, f) = weld(&tri);
        // bytes: 0.0 = 00 00 00 00, 1.0 = 00 00 80 3f, -0.0 = 00 00 00 80;
        // so 0.0 < -0.0 < 1.0 by the first differing byte:
        // [0,0,0] < [0,1,0] < [-0,0,0] < [1,0,0]
        assert_eq!(
            v,
            vec![
                [0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [-0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0]
            ]
        );
        assert_eq!(v[2][0].to_bits(), (-0.0f32).to_bits());
        assert_eq!(f, vec![[3, 1, 2], [3, 0, 1]]);
        let b = encode(&v, &f);
        assert_eq!(decode(&b).unwrap(), (v, f));
    }

    /// Rung V.3: the viewer's reader refuses what the scene's does - no
    /// facets, a corner not finite or past `MAX_COORDINATE` (the
    /// `viewer_mesh` target: 1e35 made a decimation take 10 s) - naming
    /// the file.
    #[test]
    fn a_mesh_that_is_not_one_is_refused() {
        let stl = |tris: &[[[f32; 3]; 3]]| {
            let mut b = vec![0u8; 80];
            b.extend_from_slice(&u32::try_from(tris.len()).unwrap().to_le_bytes());
            for t in tris {
                b.extend_from_slice(&[0u8; 12]);
                for v in t {
                    for x in v {
                        b.extend_from_slice(&x.to_le_bytes());
                    }
                }
                b.extend_from_slice(&[0u8; 2]);
            }
            b
        };
        let tri = [[0f32, 0., 0.], [1., 0., 0.], [0., 1., 0.]];
        let p = Path::new("m.stl");
        assert!(read_stl_bytes(&stl(&[tri]), p).is_ok());
        for (bytes, says) in [
            (stl(&[]), "m.stl: an STL with no facets"),
            (
                stl(&[tri, [[0., 0., 0.], [f32::NAN, 0., 0.], [0., 1., 0.]]]),
                "m.stl: facet 1's vertex 1 is not finite or past 1e6",
            ),
            (
                stl(&[[[0., 0., 1e35], [1., 0., 0.], [0., 1., 0.]]]),
                "m.stl: facet 0's vertex 0 is not finite or past 1e6",
            ),
        ] {
            let e = read_stl_bytes(&bytes, p).unwrap_err();
            assert!(e.0.contains(says), "{e:?} does not say {says:?}");
        }
    }

    // ---- rung V.5: the decimation gate and the cache's integrity ----

    /// A grid of `n` x `n` squares, two faces each: a mesh to decimate.
    fn grid(n: u32) -> TriMesh {
        let mut v = Vec::new();
        for j in 0..=n {
            for i in 0..=n {
                #[expect(clippy::cast_precision_loss, reason = "a small grid's indices")]
                v.push([i as f32, j as f32, ((i * j) % 7) as f32 * 0.01]);
            }
        }
        let mut f = Vec::new();
        let at = |i: u32, j: u32| j * (n + 1) + i;
        for j in 0..n {
            for i in 0..n {
                f.push([at(i, j), at(i + 1, j), at(i + 1, j + 1)]);
                f.push([at(i, j), at(i + 1, j + 1), at(i, j + 1)]);
            }
        }
        (v, f)
    }

    fn bounds(jobs: usize, queue: usize, wait_ms: u64) -> Decimation {
        Decimation {
            jobs,
            queue,
            wait: Duration::from_millis(wait_ms),
            timeout: Duration::from_secs(60),
            faces: 1_000,
        }
    }

    /// Waits (two seconds at most) until `n` requests wait at the gate.
    fn until_waiting(g: &Gate, n: usize) {
        let t0 = Instant::now();
        while g.lock().waiting != n {
            assert!(
                t0.elapsed() < Duration::from_secs(2),
                "{} waiting",
                g.lock().waiting
            );
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    #[test]
    fn a_full_queue_is_refused_with_retry_after() {
        let g = Gate::new(bounds(1, 1, 10_000));
        let held = g.slot(10, "a").unwrap();
        std::thread::scope(|sc| {
            let waiter = sc.spawn(|| g.slot(10, "b").map(|_| ()));
            until_waiting(&g, 1);
            match g.slot(10, "c") {
                Err(ServeError::Busy(why, after)) => {
                    assert_eq!(after, RETRY_AFTER_FULL);
                    assert!(why.contains("c: the decimation queue is full"), "{why}");
                }
                _ => panic!("the third request was not refused"),
            }
            drop(held);
            // the one waiting gets the slot once it is released
            assert!(waiter.join().unwrap().is_ok());
        });
        let s = g.lock();
        assert_eq!((s.running, s.faces, s.waiting, s.refused), (0, 0, 0, 1));
    }

    #[test]
    fn a_wait_past_its_bound_is_refused_with_retry_after() {
        let g = Gate::new(bounds(1, 4, 150));
        let _held = g.slot(10, "a").unwrap();
        let t0 = Instant::now();
        match g.slot(10, "b") {
            Err(ServeError::Busy(why, after)) => {
                assert_eq!(after, RETRY_AFTER_WAITED);
                assert!(why.contains("b: waited"), "{why}");
            }
            _ => panic!("the wait was not bounded"),
        }
        let took = t0.elapsed();
        assert!(
            took >= Duration::from_millis(150) && took < Duration::from_secs(2),
            "{took:?}"
        );
        assert_eq!(g.lock().waiting, 0);
    }

    #[test]
    fn the_running_faces_are_bounded_and_a_larger_mesh_runs_alone() {
        let g = Gate::new(bounds(4, 4, 10_000));
        let a = g.slot(600, "a").unwrap();
        std::thread::scope(|sc| {
            // 600 + 600 > 1000: the second waits though slots are free
            let b = sc.spawn(|| g.slot(600, "b").map(|s| s.faces));
            until_waiting(&g, 1);
            assert_eq!(g.lock().running, 1);
            drop(a);
            assert_eq!(b.join().unwrap().ok(), Some(600));
        });
        // nothing running: a mesh past the bound takes a slot, alone
        let big = g.slot(5_000, "big").unwrap();
        {
            // one guard: the lock is not reentrant
            let s = g.lock();
            assert_eq!((s.running, s.faces), (1, 5_000));
        }
        drop(big);
    }

    #[test]
    fn one_request_computes_a_level_however_many_ask() {
        let cache = MeshCache::new(None, bounds(2, 16, 10_000));
        let loads = AtomicU64::new(0);
        let answers: Vec<Arc<Vec<u8>>> = std::thread::scope(|sc| {
            let hs: Vec<_> = (0..8)
                .map(|_| {
                    sc.spawn(|| {
                        cache
                            .serve("k|1|2|100", "the grid at 100 faces", 100, 10_000, || {
                                loads.fetch_add(1, Ordering::SeqCst);
                                std::thread::sleep(Duration::from_millis(100));
                                Ok(grid(20))
                            })
                            .map(|(b, _)| b)
                            .ok()
                            .unwrap()
                    })
                })
                .collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        assert_eq!(loads.load(Ordering::SeqCst), 1);
        // every answer is the one buffer, shared
        assert!(answers.iter().all(|a| Arc::ptr_eq(a, &answers[0])));
        let st = cache.status();
        assert_eq!((st.running, st.waiting, st.refused), (0, 0, 0));
    }

    #[test]
    fn a_decimation_past_its_time_is_refused_and_not_cached() {
        let mut b = bounds(1, 4, 10_000);
        b.timeout = Duration::ZERO;
        let cache = MeshCache::new(None, b);
        let r = cache.serve("k|grid|0", "the grid", 100, 10_000, || Ok(grid(20)));
        match r {
            Err(ServeError::Overtime(why)) => {
                assert!(
                    why.contains("the grid: the decimation of 800 faces"),
                    "{why}"
                );
            }
            _ => panic!("the decimation was not stopped"),
        }
        assert!(cache.mem_get("k|grid|0").is_none());
        // the slot and the claim were released
        assert_eq!(cache.gate.lock().running, 0);
        assert!(cache.gate.lock().building.is_empty());
    }

    #[test]
    fn a_corrupt_or_truncated_disk_entry_is_removed_and_computed_again() {
        let dir = std::env::temp_dir().join(format!("involve-cache-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let key = "k|grid|100";
        let first = MeshCache::new(Some(dir.clone()), bounds(1, 4, 10_000));
        let want = first
            .serve(key, "grid", 100, 10_000, || Ok(grid(20)))
            .ok()
            .unwrap()
            .0;
        let path = first.entry_path(key).unwrap();
        let whole = std::fs::read(&path).unwrap();
        assert_eq!(read_entry(&whole, key), Entry::Mesh(want.to_vec()));
        let flipped = {
            let mut b = whole.clone();
            let i = b.len() - 3;
            b[i] ^= 0x40;
            b
        };
        for (what, bytes) in [
            ("a flipped byte", flipped),
            ("truncated", whole[..whole.len() / 2].to_vec()),
            ("empty", Vec::new()),
        ] {
            std::fs::write(&path, &bytes).unwrap();
            // a new server: nothing in memory
            let cache = MeshCache::new(Some(dir.clone()), bounds(1, 4, 10_000));
            let loads = AtomicU64::new(0);
            let got = cache
                .serve(key, "grid", 100, 10_000, || {
                    loads.fetch_add(1, Ordering::SeqCst);
                    Ok(grid(20))
                })
                .ok()
                .unwrap()
                .0;
            assert_eq!(got, want, "{what}: served other bytes");
            assert_eq!(
                loads.load(Ordering::SeqCst),
                1,
                "{what}: not computed again"
            );
            assert_eq!(cache.status().corrupt, 1, "{what}: not counted");
            // the entry written again, whole
            assert_eq!(
                read_entry(&std::fs::read(&path).unwrap(), key),
                Entry::Mesh(want.to_vec())
            );
        }
        // an entry another key wrote (a hash collision) is not served
        let other = MeshCache::new(Some(dir.clone()), bounds(1, 4, 10_000));
        assert!(other.disk_get(key).is_some());
        std::fs::write(&path, entry_bytes("another key", &want)).unwrap();
        assert!(other.disk_get(key).is_none());
        assert_eq!(other.status().corrupt, 0);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
