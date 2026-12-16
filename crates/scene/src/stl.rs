//! STL meshes, read as the Python engine reads them: `trimesh.load(path,
//! force="mesh")` (trimesh 4.10.1), into an indexed triangle mesh whose
//! vertices and faces are, number for number and in the same order, the
//! arrays `proximity.MeshQuery` is built from (`tm.vertices`, `tm.faces`).
//! The order matters: `MeshQuery`'s candidate lists, its face indices and its
//! pseudo-normals (summed over a vertex's faces) all follow it, and rung
//! R.2's queries must equal `MeshQuery`'s.
//!
//! What trimesh does, and so what this does:
//!
//! 1. **Binary or ASCII.** A file is binary when it has the 84-byte header
//!    and its length after the header is exactly the header's face count
//!    times 50 bytes; otherwise it is read as ASCII.  Binary vertices are
//!    little-endian float32, widened to float64.  Each facet's normal and
//!    attribute bytes are not used (`MeshQuery` computes its own normals).
//! 2. **ASCII** is read as trimesh reads it: the text lower-cased and
//!    stripped; each `solid` ... `endsolid` chunk a mesh of its own; in a
//!    chunk, the text after each `vertex` up to the end of its line, all of
//!    those joined and read as whitespace-separated floats, every three a
//!    vertex and every three vertices a face.  A chunk with fewer than three
//!    numbers is skipped.  Several chunks are each merged on their own
//!    (step 4) and then concatenated, without merging across them.
//! 3. **Non-finite vertices** (`remove_infinite_values`): a vertex with a
//!    NaN or infinite coordinate is dropped, and - trimesh's behaviour,
//!    kept - a face that used it is re-pointed at vertex 0 rather than
//!    dropped.
//! 4. **Merging** (`merge_vertices`, with trimesh's `tol.merge` = 1e-8, 8
//!    digits): every vertex a face uses is multiplied by 1e8 and rounded to
//!    the nearest integer, ties to even (`np.round`); vertices whose three
//!    integers are equal are one vertex, kept at the FIRST occurrence's
//!    exact float coordinates, numbered in order of first occurrence; faces
//!    are renumbered onto them; a vertex no face uses is dropped.  Faces are
//!    kept as they are, degenerate ones (two corners merged) included.
//!
//! Units are the file's; Involve's meshes are in metres, in the body's own
//! frame.

use std::collections::HashMap;
use std::fmt;
use std::path::Path;

/// An indexed triangle mesh: vertices (float64) and faces (three vertex
/// indices each, counter-clockwise seen from outside, as the file has them).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    /// The vertices, in trimesh's order.
    pub vertices: Vec<[f64; 3]>,
    /// The faces, each three indices into `vertices`.
    pub faces: Vec<[u32; 3]>,
}

/// A mesh file that could not be read.
#[derive(Clone, Debug, PartialEq)]
pub struct StlError {
    /// The file, when there is one.
    pub file: Option<String>,
    /// What was wrong with it.
    pub message: String,
    /// Whose fault: the bytes, or the system that would not hand them
    /// over (the command line's exit 65 or 74, rung V.2).
    pub cause: Cause,
}

/// The two kinds of [`StlError`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// The bytes were read and are not a mesh this reader takes.
    Data,
    /// The file could not be opened or read (missing, a folder, no
    /// permission).
    Io,
}

impl fmt::Display for StlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.file {
            Some(p) => write!(f, "{p}: {}", self.message),
            None => f.write_str(&self.message),
        }
    }
}

impl std::error::Error for StlError {}

fn err(message: impl Into<String>) -> StlError {
    StlError {
        file: None,
        message: message.into(),
        cause: Cause::Data,
    }
}

/// `trimesh.tol.merge`'s digits: vertices are one when they agree to 1e-8
/// (of the file's unit) after rounding.
pub const MERGE_DIGITS: i32 = 8;

/// The binary format: an 80-byte header, a u32 face count, then 50 bytes a
/// face (normal, three vertices, all f32, and a u16 attribute).
const HEADER: usize = 84;
const FACE: usize = 50;

/// Reads the STL file at `path` (see the module docs).
///
/// # Errors
///
/// The file cannot be read, or is neither a binary STL of its size nor ASCII STL.
pub fn load_stl(path: impl AsRef<Path>) -> Result<Mesh, StlError> {
    let path = path.as_ref();
    let shown = path.display().to_string();
    let bytes = std::fs::read(path).map_err(|e| StlError {
        file: Some(shown.clone()),
        message: format!("could not be read: {e}"),
        cause: Cause::Io,
    })?;
    read_stl(&bytes).map_err(|mut e| {
        e.file = Some(shown);
        e
    })
}

/// Reads an STL from its bytes (see the module docs).
///
/// # Errors
///
/// Bytes that are neither a binary STL of their size nor ASCII STL.
pub fn read_stl(bytes: &[u8]) -> Result<Mesh, StlError> {
    if bytes.len() >= HEADER {
        let n = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]) as usize;
        if (bytes.len() - HEADER) as u128 == n as u128 * FACE as u128 {
            return Ok(read_binary(&bytes[HEADER..], n));
        }
    }
    read_ascii(bytes)
}

fn read_binary(data: &[u8], n: usize) -> Mesh {
    if n == 0 {
        return Mesh::default();
    }
    let mut v = Vec::with_capacity(3 * n);
    // each record: the normal (12 bytes, unused), three vertices of three
    // little-endian f32, the attribute count (2 bytes)
    for record in data.chunks_exact(FACE).take(n) {
        let coord = |o: usize| {
            f64::from(f32::from_le_bytes([
                record[o],
                record[o + 1],
                record[o + 2],
                record[o + 3],
            ]))
        };
        for c in 0..3 {
            let o = 12 + 12 * c;
            v.push([coord(o), coord(o + 4), coord(o + 8)]);
        }
    }

    process(v)
}

/// Python's `str.find(sub, start)` on byte strings (-1 as None).
fn find(h: &[u8], needle: &[u8], start: usize) -> Option<usize> {
    if start > h.len() {
        return None;
    }
    h[start..]
        .windows(needle.len())
        .position(|w| w == needle)
        .map(|i| i + start)
}

fn read_ascii(bytes: &[u8]) -> Result<Mesh, StlError> {
    Ok(assemble(ascii_soups(bytes)?))
}

/// The triangle soups of an ASCII STL, one a `solid` ... `endsolid` chunk
/// that has at least three numbers (trimesh's parse, step 2 of the module
/// docs), each before [`process`].
fn ascii_soups(bytes: &[u8]) -> Result<Vec<Vec<[f64; 3]>>, StlError> {
    // trimesh: decode_text (UTF-8, else a guessed encoding ignoring errors), strip(), lower()
    let text = String::from_utf8_lossy(bytes);
    let lower = text.trim().to_lowercase();
    let low = lower.as_bytes();
    let mut soups = Vec::new();
    let mut position = 0usize;
    for _ in 0..low.len() {
        let start = find(low, b"solid", position);
        let end = find(low, b"endsolid", position);
        let (Some(s), Some(e)) = (start, end) else {
            break;
        };
        position = e + "endsolid".len();
        if s > e {
            return Err(err("`endsolid` precedes `solid`"));
        }
        let solid = &lower[s..e];
        // the text after each "vertex" up to its line's end; line[:line.find("\n")], so a
        // piece with no newline loses its last character, as in trimesh
        let mut nums = Vec::new();
        for piece in solid.split("vertex").skip(1) {
            let line = match piece.find('\n') {
                Some(i) => &piece[..i],
                None => {
                    &piece[..piece
                        .len()
                        .saturating_sub(piece.chars().last().map_or(0, char::len_utf8))]
                }
            };
            for tok in line.split_ascii_whitespace() {
                nums.push(tok.parse::<f64>().map_err(|_| {
                    err(format!("ASCII STL: {tok:?} is not a number after `vertex`"))
                })?);
            }
        }
        if nums.len() < 3 {
            continue;
        }
        if nums.len() % 3 != 0 {
            return Err(err(
                "ASCII STL: incorrect number of vertices (the coordinates are not a multiple of three)",
            ));
        }
        if (nums.len() / 3) % 3 != 0 {
            return Err(err(
                "ASCII STL: the vertices are not a multiple of three (whole triangles)",
            ));
        }
        soups.push(nums.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect());
    }
    Ok(soups)
}

/// Several solids: each processed on its own, then concatenated
/// (trimesh's `force="mesh"`).
#[expect(
    clippy::cast_possible_truncation,
    reason = "a mesh's face, vertex and node indices fit u32 below V.4's size cap (4 G faces is 200 GB of STL)"
)]
fn assemble(soups: Vec<Vec<[f64; 3]>>) -> Mesh {
    let mut out = Mesh::default();
    for v in soups {
        let m = process(v);
        let off = out.vertices.len() as u32;
        out.vertices.extend(m.vertices);
        out.faces.extend(
            m.faces
                .into_iter()
                .map(|f| [f[0] + off, f[1] + off, f[2] + off]),
        );
    }
    out
}

/// The most faces a mesh a scene names may have (rung V.3): ten million,
/// 30 times the golden set's largest (310,000) and 500 MB of binary STL;
/// reading one holds about 200 bytes a face (the soup, the weld's table,
/// the faces), so 2 GB at the bound.  Past it a mesh is refused by its
/// count before it is read.
pub const MAX_FACES: usize = 10_000_000;

/// The largest coordinate a mesh a scene names may have, in the file's
/// unit (rung V.3): a million, a kilometre in millimetres, where the golden
/// set's meshes reach 0.2 m.  Past it a mesh is not a part (the scene's own
/// coordinates are bounded at 1 km, `validate::LENGTH`), and a float32 at
/// 1e30 squares to infinity: the viewer's decimation then doubled its error
/// bound a thousand times, for seconds a mesh (the `viewer_mesh` fuzz target).
pub const MAX_COORDINATE: f64 = 1e6;

/// The bytes a facet of a scene's mesh holds in memory once read and
/// indexed (rung AL.11, 1.26.0's item 4): what
/// [`Scene::mesh_bytes`](crate::Scene::mesh_bytes) multiplies a mesh's
/// facet count by.  A run holds each body's mesh as the route monitor's
/// tree (`involve_geom::mesh::MeshQuery::from_arrays`), and the scene's
/// own `Mesh` is dropped once its tree is built.  Measured by DHAT
/// (`involve run --dry-run --no-check`, the release binary, the sites by
/// the profiling build's lines), a facet's bytes in the tree:
///
/// - the seven feature normals (`pn`), 7 x 3 x 8 = 168;
/// - the corners (`tri`), 3 x 3 x 8 = 72;
/// - each face's box, its low and high corners and its centre, 3 x 24 = 72;
/// - the nodes, 64 bytes each (two corners of 24 and three `u32`, 60,
///   aligned to 8), one per two facets (a leaf holds at most four), 32;
/// - the vertices, 24 each, half a vertex a facet (a closed surface's
///   count), 12; the faces, three `u32`, 12;
/// - the box's radius, 8; the small or big list, 4; `is_small`, 1; the
///   order, 4.
///
/// That is 385, held through the run; and beside the mesh whose tree is
/// being built, which is when the heap peaks, its signed volumes, 8, and
/// the scene's `Mesh` it is built from, its vertices as the reader holds
/// them (24, a vertex a facet of capacity) and its faces (12): 44.  385 +
/// 44 = 429, DHAT's slope to the byte: 28,139,245 and 112,484,082 bytes at
/// t-gmax on the scale ladder's mesh family at 65,536 and 262,144 facets,
/// (112,484,082 - 28,139,245) / 196,608 = 429.0.  On mk2's cycle the same
/// sites sum to 424.4 a facet (its nodes 38.7, the scene's copy its drum's
/// alone) and the whole process to 425.5 (100,249,378 bytes over its
/// 235,602 facets).  Counting the 44 for every mesh, where only the one
/// being built holds it, puts a scene of many meshes at most 44 / 429 =
/// 10 % high.
pub const FACET_BYTES: u64 = (168 + 72 + 72 + 32 + 12 + 12 + 8 + 4 + 1 + 4) + (8 + 24 + 12);

/// The most bytes a scene's meshes may take together, as
/// [`FACET_BYTES`] reckons them (rung AL.11, the owner's Q2 (a)): a fixed
/// 4 GiB, equal to `involve run`'s `--max-memory` default and separate
/// from it (that one is the frames'), so the same scene is refused or run
/// alike on every machine.  Past it a scene is refused before any mesh is
/// read (exit 2), naming its total and this cap.  At [`FACET_BYTES`] it is
/// 10,011,578 facets (`(4 << 30) / 429`, rounded down), about [`MAX_FACES`], one mesh's
/// most: two meshes near that bound pass it.
pub const MESHES_MOST: u64 = 4 << 30;

/// The facets the STL `bytes` holds, counted without building its mesh
/// (rung AL.11): a binary STL's header count, when the bytes are a binary
/// STL of that count (as [`read_stl`] decides it); otherwise the ASCII
/// text's `vertex` keywords (any case) over three, which is the reader's
/// face count for an ASCII STL whose every corner is one `vertex` line, and
/// a count the reader then refuses for one that is not an STL at all.
#[must_use]
pub fn count_facets(bytes: &[u8]) -> u64 {
    if let Some(n) = binary_count(bytes.len() as u64, bytes) {
        return n;
    }
    let mut seen = VertexWords::default();
    seen.feed(bytes);
    seen.facets()
}

/// [`count_facets`] of the file at `path`, read no further than it needs: a
/// binary STL's header and its length, or an ASCII STL's text streamed.
///
/// # Errors
///
/// The file cannot be opened or read ([`Cause::Io`]), named.
pub fn count_facets_file(path: impl AsRef<Path>) -> Result<u64, StlError> {
    use std::io::Read;
    let path = path.as_ref();
    let fail = |e: std::io::Error| StlError {
        file: Some(path.display().to_string()),
        message: format!("could not be read: {e}"),
        cause: Cause::Io,
    };
    let mut f = std::fs::File::open(path).map_err(fail)?;
    let len = f.metadata().map_err(fail)?.len();
    let mut head = Vec::with_capacity(HEADER);
    (&mut f)
        .take(HEADER as u64)
        .read_to_end(&mut head)
        .map_err(fail)?;
    if let Some(n) = binary_count(len, &head) {
        return Ok(n);
    }
    let mut seen = VertexWords::default();
    seen.feed(&head);
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let k = f.read(&mut buf).map_err(fail)?;
        if k == 0 {
            return Ok(seen.facets());
        }
        seen.feed(&buf[..k]);
    }
}

/// A binary STL's facet count from its length and its first bytes: the
/// header's count when the length is exactly the header and that many
/// records, as [`read_stl`] decides binary.
fn binary_count(len: u64, head: &[u8]) -> Option<u64> {
    let c = head.get(80..HEADER)?;
    let n = u64::from(u32::from_le_bytes([c[0], c[1], c[2], c[3]]));
    let body = u128::from(len).checked_sub(HEADER as u128)?;
    (body == u128::from(n) * FACE as u128).then_some(n)
}

/// The `vertex` keywords of a text fed in pieces, in any case (the reader
/// lower-cases the text before it splits it at them).  The word has no
/// proper prefix that is also its suffix, so a mismatch restarts the match
/// at the byte itself.
#[derive(Default)]
struct VertexWords {
    /// The bytes of `vertex` matched so far.
    at: usize,
    /// The words seen.
    words: u64,
}

impl VertexWords {
    const WORD: &'static [u8] = b"vertex";

    fn feed(&mut self, bytes: &[u8]) {
        for &b in bytes {
            let b = b.to_ascii_lowercase();
            if b == Self::WORD[self.at] {
                self.at += 1;
                if self.at == Self::WORD.len() {
                    self.words += 1;
                    self.at = 0;
                }
            } else {
                self.at = usize::from(b == Self::WORD[0]);
            }
        }
    }

    /// Three corners a facet.
    fn facets(&self) -> u64 {
        self.words / 3
    }
}

/// [`load_stl`] with the input rules of rung V.3 ([`read_stl_valid`]):
/// what the program reads a scene's mesh with.
///
/// # Errors
///
/// The file cannot be read ([`Cause::Io`]), or [`read_stl_valid`] refuses it.
pub fn load_stl_valid(path: impl AsRef<Path>) -> Result<Mesh, StlError> {
    let path = path.as_ref();
    let shown = path.display().to_string();
    let bytes = std::fs::read(path).map_err(|e| StlError {
        file: Some(shown.clone()),
        message: format!("could not be read: {e}"),
        cause: Cause::Io,
    })?;
    read_stl_valid(&bytes).map_err(|mut e| {
        e.file = Some(shown);
        e
    })
}

/// [`read_stl`] with the input rules of rung V.3: the same mesh for every
/// file it takes, and refused, by what is wrong, where [`read_stl`] (as
/// trimesh) would make a mesh no part is:
///
/// - bytes that are neither a binary STL of their size nor an ASCII STL
///   with a facet (trimesh reads them as an empty mesh: a text file, a
///   binary STL whose header claims 1e9 facets it does not hold);
/// - a mesh with no facets (a binary count of 0, solids without vertices);
/// - a vertex that is not finite (trimesh drops it and re-points its faces
///   at vertex 0, a mesh with a spike to the origin), or a coordinate past
///   [`MAX_COORDINATE`];
/// - more than [`MAX_FACES`] facets.
///
/// # Errors
///
/// Each case above, in words that say which.
pub fn read_stl_valid(bytes: &[u8]) -> Result<Mesh, StlError> {
    valid(bytes, MAX_FACES)
}

/// [`read_stl_valid`] with the face bound a parameter (so a test can
/// reach it without 500 MB of STL).
fn valid(bytes: &[u8], max_faces: usize) -> Result<Mesh, StlError> {
    let claim = (bytes.len() >= HEADER)
        .then(|| u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]) as usize);
    if let Some(n) = claim
        && (bytes.len() - HEADER) as u128 == n as u128 * FACE as u128
    {
        if n == 0 {
            return Err(err("a binary STL with no facets (its header's count is 0)"));
        }
        if n > max_faces {
            return Err(err(format!(
                "a binary STL of {n} facets: more than the {max_faces} a mesh may have"
            )));
        }
        for (k, record) in bytes[HEADER..].chunks_exact(FACE).enumerate() {
            for c in 0..3 {
                for j in 0..3 {
                    let o = 12 + 12 * c + 4 * j;
                    let x = f32::from_le_bytes([
                        record[o],
                        record[o + 1],
                        record[o + 2],
                        record[o + 3],
                    ]);
                    if !x.is_finite() {
                        return Err(err(format!(
                            "facet {k}'s vertex {c} has a coordinate that is not finite ({x})"
                        )));
                    }
                    if f64::from(x).abs() > MAX_COORDINATE {
                        return Err(err(format!(
                            "facet {k}'s vertex {c} has a coordinate of {x:e}, past the \
                             {MAX_COORDINATE:e} a mesh may reach"
                        )));
                    }
                }
            }
        }
        return Ok(read_binary(&bytes[HEADER..], n));
    }
    let soups = ascii_soups(bytes)?;
    if soups.is_empty() {
        return Err(err(match claim {
            Some(n) => format!(
                "not an STL: neither binary (its header claims {n} facets, which is 84 + 50 x \
                 {n} = {} bytes; the file has {}) nor ASCII (no `solid` ... `endsolid` with a \
                 facet)",
                84u128 + 50 * n as u128,
                bytes.len()
            ),
            None => format!(
                "not an STL: {} bytes, too short for a binary STL's header, and no ASCII \
                 `solid` ... `endsolid` with a facet",
                bytes.len()
            ),
        }));
    }
    let faces: usize = soups.iter().map(|v| v.len() / 3).sum();
    if faces > max_faces {
        return Err(err(format!(
            "an ASCII STL of {faces} facets: more than the {max_faces} a mesh may have"
        )));
    }
    for (s, v) in soups.iter().enumerate() {
        if let Some(i) = v.iter().position(|p| !p.iter().all(|x| x.is_finite())) {
            return Err(err(format!(
                "ASCII STL: solid {s}'s vertex {i} is not finite ({:?})",
                v[i]
            )));
        }
        if let Some(i) = v
            .iter()
            .position(|p| p.iter().any(|x| x.abs() > MAX_COORDINATE))
        {
            return Err(err(format!(
                "ASCII STL: solid {s}'s vertex {i} {:?} is past the {MAX_COORDINATE:e} a mesh \
                 may reach",
                v[i]
            )));
        }
    }
    Ok(assemble(soups))
}

/// A triangle soup (every three vertices a face) as trimesh processes it:
/// `remove_infinite_values`, then `merge_vertices` (see the module docs).
#[expect(
    clippy::cast_possible_truncation,
    reason = "a mesh's face, vertex and node indices fit u32 below V.4's size cap (4 G faces is 200 GB of STL)"
)]
fn process(soup: Vec<[f64; 3]>) -> Mesh {
    let mut faces: Vec<[u32; 3]> = (0..soup.len() as u32 / 3)
        .map(|k| [3 * k, 3 * k + 1, 3 * k + 2])
        .collect();
    let mut vertices = soup;
    // remove_infinite_values -> update_vertices(mask): kept vertices renumbered in order,
    // a dropped one's index mapped to 0 (inverse is zeros where the mask is false)
    if vertices.iter().any(|v| !v.iter().all(|x| x.is_finite())) {
        let mut inverse = vec![0u32; vertices.len()];
        let mut kept = Vec::with_capacity(vertices.len());
        for (i, v) in vertices.iter().enumerate() {
            if v.iter().all(|x| x.is_finite()) {
                inverse[i] = kept.len() as u32;
                kept.push(*v);
            }
        }
        for f in &mut faces {
            *f = [
                inverse[f[0] as usize],
                inverse[f[1] as usize],
                inverse[f[2] as usize],
            ];
        }
        vertices = kept;
    }
    merge(vertices, faces)
}

/// trimesh's `merge_vertices` (see the module docs).
#[expect(
    clippy::cast_possible_truncation,
    reason = "a mesh's face, vertex and node indices fit u32 below V.4's size cap (4 G faces is 200 GB of STL); a vertex's weld key saturates for an absurd coordinate, which then only welds with its like"
)]
fn merge(vertices: Vec<[f64; 3]>, faces: Vec<[u32; 3]>) -> Mesh {
    if vertices.is_empty() {
        return Mesh { vertices, faces };
    }
    let mut referenced = vec![false; vertices.len()];
    for f in &faces {
        for &i in f {
            referenced[i as usize] = true;
        }
    }
    let scale = 10f64.powi(MERGE_DIGITS);
    // (vertices * 10**digits).round().astype(int64): round half to even, as np.round
    let key = |v: &[f64; 3]| v.map(|x| (x * scale).round_ties_even() as i64);
    let mut first: HashMap<[i64; 3], u32> = HashMap::with_capacity(vertices.len());
    let mut inverse = vec![0u32; vertices.len()];
    let mut kept = Vec::new();
    for (i, v) in vertices.iter().enumerate() {
        if !referenced[i] {
            continue;
        }
        let k = key(v);
        let n = kept.len() as u32;
        let j = *first.entry(k).or_insert(n);
        if j == n {
            kept.push(*v);
        }
        inverse[i] = j;
    }
    if kept.is_empty() {
        // update_vertices with an empty mask returns early: nothing changes
        return Mesh { vertices, faces };
    }
    let faces = faces
        .into_iter()
        .map(|f| f.map(|i| inverse[i as usize]))
        .collect();
    Mesh {
        vertices: kept,
        faces,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[expect(
        clippy::float_cmp,
        reason = "a value read back or computed by the same arithmetic must equal its expectation to the bit"
    )]
    fn binary_or_ascii_by_length() {
        // a "solid" header on a binary file of the right length is still binary (trimesh's test)
        let mut b = b"solid looks like ascii".to_vec();
        b.resize(80, b' ');
        b.extend(1u32.to_le_bytes());
        b.extend([0u8; 12]);
        for v in [[0f32, 0., 0.], [1., 0., 0.], [0., 1., 0.]] {
            for x in v {
                b.extend(x.to_le_bytes());
            }
        }
        b.extend([0u8; 2]);
        let m = read_stl(&b).unwrap();
        assert_eq!(m.faces, vec![[0, 1, 2]]);
        assert_eq!(m.vertices[1], [1.0, 0.0, 0.0]);
        // one byte more and it is read as ASCII: no `endsolid`, so no mesh
        b.push(b'\n');
        assert_eq!(read_stl(&b).unwrap(), Mesh::default());
    }

    /// A binary STL of the given triangles.
    fn binary(tris: &[[[f32; 3]; 3]]) -> Vec<u8> {
        let mut b = vec![b' '; 80];
        b.extend(u32::try_from(tris.len()).unwrap().to_le_bytes());
        for t in tris {
            b.extend([0u8; 12]);
            for v in t {
                for x in v {
                    b.extend(x.to_le_bytes());
                }
            }
            b.extend([0u8; 2]);
        }
        b
    }

    /// The valid reader's refusal of `b`, which must say `says`.
    fn refused(b: &[u8], max: usize, says: &str) -> String {
        let e = valid(b, max).expect_err("not refused");
        assert_eq!(e.cause, Cause::Data);
        assert!(
            e.message.contains(says),
            "{:?} does not say {says:?}",
            e.message
        );
        e.message
    }

    /// Rung V.3: what trimesh reads as an empty or spiked mesh, refused by
    /// what is wrong; every mesh the plain reader makes of a good file the
    /// valid one makes the same.
    #[test]
    fn the_valid_reader_refuses_what_is_not_a_mesh() {
        let tri = [[0f32, 0., 0.], [1., 0., 0.], [0., 1., 0.]];
        let good = binary(&[tri, tri]);
        assert_eq!(valid(&good, MAX_FACES).unwrap(), read_stl(&good).unwrap());
        let ascii = b"solid t\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 1 0 0\n\
                      vertex 0 1 0\nendloop\nendfacet\nendsolid t\n";
        assert_eq!(valid(ascii, MAX_FACES).unwrap(), read_stl(ascii).unwrap());
        let mut rows = Vec::new();
        // text that is not an STL (V.2 found it read as an empty mesh)
        rows.push(refused(
            b"this is not a mesh\n",
            MAX_FACES,
            "not an STL: 19 bytes",
        ));
        // a binary header claiming 1e9 facets it does not hold
        let mut lie = good.clone();
        lie[80..84].copy_from_slice(&1_000_000_000u32.to_le_bytes());
        rows.push(refused(
            &lie,
            MAX_FACES,
            "its header claims 1000000000 facets, which is 84 + 50 x 1000000000 = 50000000084 bytes; the file has 184",
        ));
        // no facets
        rows.push(refused(
            &binary(&[]),
            MAX_FACES,
            "a binary STL with no facets",
        ));
        rows.push(refused(
            b"solid empty\nendsolid empty\n",
            MAX_FACES,
            "not an STL",
        ));
        // a vertex that is not finite, binary and ASCII
        let nan = binary(&[tri, [[0., 0., 0.], [f32::NAN, 0., 0.], [0., 1., 0.]]]);
        rows.push(refused(
            &nan,
            MAX_FACES,
            "facet 1's vertex 1 has a coordinate that is not finite (NaN)",
        ));
        let inf = binary(&[[[0., 0., f32::INFINITY], [1., 0., 0.], [0., 1., 0.]]]);
        rows.push(refused(
            &inf,
            MAX_FACES,
            "facet 0's vertex 0 has a coordinate that is not finite (inf)",
        ));
        let text = String::from_utf8_lossy(ascii).replace("vertex 1 0 0", "vertex nan 0 0");
        rows.push(refused(
            text.as_bytes(),
            MAX_FACES,
            "solid 0's vertex 1 is not finite",
        ));
        // a coordinate past MAX_COORDINATE (the viewer_mesh target: 1e35
        // made one decimation take 10 s), binary and ASCII
        let far = binary(&[tri, [[0., 0., 0.], [0., -1e7, 0.], [0., 1., 0.]]]);
        rows.push(refused(
            &far,
            MAX_FACES,
            "facet 1's vertex 1 has a coordinate of -1e7, past the 1e6 a mesh may reach",
        ));
        let text = String::from_utf8_lossy(ascii).replace("vertex 0 1 0", "vertex 0 1 3e6");
        rows.push(refused(text.as_bytes(), MAX_FACES, "is past the 1e6"));
        // more facets than the bound (the bound lowered to 1 for the test)
        rows.push(refused(
            &good,
            1,
            "a binary STL of 2 facets: more than the 1",
        ));
        let two = String::from_utf8_lossy(ascii).replace("endsolid t", "facet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 1 0\nendloop\nendfacet\nendsolid t");
        rows.push(refused(
            two.as_bytes(),
            1,
            "an ASCII STL of 2 facets: more than the 1",
        ));
        for r in rows {
            println!("{r}");
        }
    }

    #[test]
    fn merge_keeps_first_occurrence_and_degenerate_faces() {
        let m = process(vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [1.0 + 4e-9, 0.0, 0.0],
        ]);
        assert_eq!(
            m.vertices,
            vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]
        );
        assert_eq!(m.faces, vec![[0, 1, 2], [1, 0, 1]]);
    }
}
