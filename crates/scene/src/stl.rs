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

#[expect(
    clippy::cast_possible_truncation,
    reason = "a mesh's face, vertex and node indices fit u32 below V.4's size cap (4 G faces is 200 GB of STL)"
)]
fn read_ascii(bytes: &[u8]) -> Result<Mesh, StlError> {
    // trimesh: decode_text (UTF-8, else a guessed encoding ignoring errors), strip(), lower()
    let text = String::from_utf8_lossy(bytes);
    let lower = text.trim().to_lowercase();
    let low = lower.as_bytes();
    let mut meshes = Vec::new();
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
        let v: Vec<[f64; 3]> = nums.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
        meshes.push(process(v));
    }
    // several solids: each processed on its own, then concatenated (trimesh's force="mesh")
    let mut out = Mesh::default();
    for m in meshes {
        let off = out.vertices.len() as u32;
        out.vertices.extend(m.vertices);
        out.faces.extend(
            m.faces
                .into_iter()
                .map(|f| [f[0] + off, f[1] + off, f[2] + off]),
        );
    }
    Ok(out)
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
