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

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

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

/// A triangle mesh: (vertices [nv][3] float32, faces [nf][3] u32).
pub type TriMesh = (Vec<[f32; 3]>, Vec<[u32; 3]>);

/// A mesh served: (IVM1 bytes, face count), or why the STL could not be read.
pub type Served = Result<(Arc<Vec<u8>>, usize), MeshError>;

/// The in-memory cache: (IVM1 bytes and last use by key, bytes held, use
/// counter).
type Memory = (HashMap<String, (Arc<Vec<u8>>, u64)>, u64, u64);

/// `read_stl`: (vertices [nv][3] float32, faces [nf][3] u32), welded.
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

/// FNV-1a, 64 bit: the disk cache's file names (a key, not a digest
/// anyone checks; the in-tree hash keeps the crate free of one).
fn fnv64(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// The meshes served: an in-memory cache (bounded by bytes, least
/// recently used out first), a disk cache when the server has a folder for
/// one, and one lock per mesh and budget so that a decimation is done once
/// however many requests ask for it at once.
pub struct MeshCache {
    dir: Option<PathBuf>,
    mem: Mutex<Memory>,
    locks: Mutex<HashMap<String, Arc<Mutex<()>>>>,
    limit: u64,
}

/// The in-memory cache's size: a few 0.3 M-face meshes at every level.
pub const MEMORY_CACHE_BYTES: u64 = 512 << 20;

impl MeshCache {
    /// A cache, on disk under `dir/meshes-rs` when given (a folder of its
    /// own: the Python server's `meshes/` beside it holds VTK's decimations,
    /// which this server must not serve as its own).
    #[must_use]
    pub fn new(dir: Option<PathBuf>) -> MeshCache {
        MeshCache {
            dir: dir.map(|d| d.join("meshes-rs")),
            mem: Mutex::new((HashMap::new(), 0, 0)),
            locks: Mutex::new(HashMap::new()),
            limit: MEMORY_CACHE_BYTES,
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
    /// The path is outside the roots, or the file cannot be read or is not an STL.
    pub fn mesh_bytes(
        &self,
        path: &Path,
        roots: &[PathBuf],
        budget: usize,
    ) -> Result<Served, Refused> {
        check(path, roots)?;
        let st = match std::fs::metadata(path) {
            Ok(m) => m,
            Err(e) => return Ok(Err(MeshError(format!("{}: {e}", path.display())))),
        };
        let k = format!(
            "{}|{}|{}|{}",
            text(&real(path)),
            st.len(),
            mtime_ns(&st),
            budget
        );
        Ok(self.serve(&k, budget, || read_stl(path)))
    }

    /// [`MeshCache::mesh_bytes`] of a container's member (rung V.1): the
    /// container at `file` (under a root: it is a run the index found),
    /// the member `name`, its bytes read by `bytes` only when no cache has
    /// the level.  Keyed on the container's real path, size and mtime and
    /// the member's name, so a re-packed file is never served stale.
    ///
    /// # Errors
    ///
    /// The file is outside the roots, or the member cannot be read or is not an STL.
    pub fn member_bytes(
        &self,
        file: &Path,
        name: &str,
        budget: usize,
        bytes: impl FnOnce() -> Result<Vec<u8>, String>,
    ) -> Served {
        let st = match std::fs::metadata(file) {
            Ok(m) => m,
            Err(e) => return Err(MeshError(format!("{}: {e}", file.display()))),
        };
        let k = format!(
            "{}[{name}]|{}|{}|{}",
            text(&real(file)),
            st.len(),
            mtime_ns(&st),
            budget
        );
        let label = PathBuf::from(format!("{}[{name}]", file.display()));
        self.serve(&k, budget, || {
            read_stl_bytes(&bytes().map_err(MeshError)?, &label)
        })
    }

    /// The level `budget` of the mesh `load` reads, under the cache key `k`.
    fn serve(
        &self,
        k: &str,
        budget: usize,
        load: impl FnOnce() -> Result<TriMesh, MeshError>,
    ) -> Served {
        let k = k.to_string();
        // an IVM1 buffer's face count (encode wrote it, or decode checked it)
        let faces_of = |b: &[u8]| u32_le(b, 8).map_or(0, |n| n as usize);
        let lock = {
            let mut l = crate::sync::lock_or_reset(&self.locks, HashMap::clear);
            l.entry(k.clone())
                .or_insert_with(|| Arc::new(Mutex::new(())))
                .clone()
        };
        let _held = crate::sync::lock_or_reset(&lock, |()| {});
        if let Some(b) = self.mem_get(&k) {
            let n = faces_of(&b);
            return Ok((b, n));
        }
        let cpath = self
            .dir
            .as_ref()
            .map(|d| d.join(format!("{:016x}.ivm", fnv64(&k))));
        if let Some(cp) = &cpath
            && let Ok(b) = std::fs::read(cp)
            && decode(&b).is_some()
        {
            let b = Arc::new(b);
            self.mem_put(&k, b.clone());
            let n = faces_of(&b);
            return Ok((b, n));
        }
        let (v, f) = load()?;
        let (v, f) = at_budget(v, f, budget);
        let buf = Arc::new(encode(&v, &f));
        if let Some(cp) = &cpath {
            // written whole then renamed, so a reader never sees half a file
            if let Some(dir) = cp.parent() {
                let _ = std::fs::create_dir_all(dir);
            }

            let tmp = cp.with_extension(format!("{}.tmp", std::process::id()));
            if std::fs::write(&tmp, &buf[..]).is_ok() {
                let _ = std::fs::rename(&tmp, cp);
            }
        }
        self.mem_put(&k, buf.clone());
        Ok((buf, f.len()))
    }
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
}
