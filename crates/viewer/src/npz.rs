//! Reading `.npz` files (a zip of `.npy` members, stored or deflated) as
//! `np.load` does, for the members the viewer reads: numeric arrays of any
//! shape, 0-d integers, and the 0-d unicode string a trajectory's `meta`
//! is.  The `.npy` header is the dict literal NumPy writes
//! (`{'descr': '<f8', 'fortran_order': False, 'shape': (351, 1, 3), }`);
//! data in Fortran order is returned in C order, as NumPy's indexing would
//! see it.

use std::fs::File;
use std::io::{Read, Seek};
use std::path::Path;
use std::sync::Arc;

/// An element type the viewer reads (`descr`, little-endian or
/// byte-order-free).  A big-endian array is not the dtype the trajectory
/// format names (NumPy's `dtype('>f8') != float64` there too), so it is kept
/// apart as `Other` and refused by the caller's dtype check.
#[derive(Clone, Debug, PartialEq)]
pub enum Dtype {
    /// `<f8`
    F8,
    /// `<f4`
    F4,
    /// `<i8`
    I8,
    /// `<i4`
    I4,
    /// `|u1`
    U1,
    /// `<U{n}`: n UTF-32 code units per element.
    Unicode(usize),
    /// Anything else, as written in the header.
    Other(String),
}

impl Dtype {
    fn parse(d: &str) -> Dtype {
        match d {
            "<f8" => Dtype::F8,
            "<f4" => Dtype::F4,
            "<i8" => Dtype::I8,
            "<i4" => Dtype::I4,
            "|u1" | "<u1" => Dtype::U1,
            _ => match d.strip_prefix("<U").and_then(|n| n.parse().ok()) {
                Some(n) => Dtype::Unicode(n),
                None => Dtype::Other(d.to_string()),
            },
        }
    }

    /// Bytes per element.
    fn size(&self) -> Option<usize> {
        Some(match self {
            Dtype::F8 | Dtype::I8 => 8,
            Dtype::F4 | Dtype::I4 => 4,
            Dtype::U1 => 1,
            Dtype::Unicode(n) => 4 * n,
            Dtype::Other(_) => return None,
        })
    }

    /// NumPy's name for it, for messages (`float64`, `int32`, ...).
    pub fn name(&self) -> String {
        match self {
            Dtype::F8 => "float64".into(),
            Dtype::F4 => "float32".into(),
            Dtype::I8 => "int64".into(),
            Dtype::I4 => "int32".into(),
            Dtype::U1 => "uint8".into(),
            Dtype::Unicode(n) => format!("<U{n}"),
            Dtype::Other(s) => s.clone(),
        }
    }
}

/// One array: its dtype, its shape and its data in C order (raw
/// little-endian bytes).
#[derive(Clone, Debug)]
pub struct Array {
    /// The element type.
    pub dtype: Dtype,
    /// The shape (empty for a 0-d array).
    pub shape: Vec<usize>,
    /// The elements' bytes, C order.
    pub data: Vec<u8>,
}

impl Array {
    /// The number of elements.
    pub fn len(&self) -> usize {
        self.shape.iter().product()
    }

    /// Whether it has no elements.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The elements as f64 (`np.asarray(a, np.float64)`), for a numeric dtype.
    pub fn to_f64(&self) -> Option<Vec<f64>> {
        let d = &self.data;
        Some(match self.dtype {
            Dtype::F8 => d
                .chunks_exact(8)
                .map(|c| f64::from_le_bytes(c.try_into().unwrap()))
                .collect(),
            Dtype::F4 => d
                .chunks_exact(4)
                .map(|c| f32::from_le_bytes(c.try_into().unwrap()) as f64)
                .collect(),
            Dtype::I8 => d
                .chunks_exact(8)
                .map(|c| i64::from_le_bytes(c.try_into().unwrap()) as f64)
                .collect(),
            Dtype::I4 => d
                .chunks_exact(4)
                .map(|c| i32::from_le_bytes(c.try_into().unwrap()) as f64)
                .collect(),
            Dtype::U1 => d.iter().map(|&b| b as f64).collect(),
            _ => return None,
        })
    }

    /// The elements as i64, for an integer dtype.
    pub fn to_i64(&self) -> Option<Vec<i64>> {
        let d = &self.data;
        Some(match self.dtype {
            Dtype::I8 => d
                .chunks_exact(8)
                .map(|c| i64::from_le_bytes(c.try_into().unwrap()))
                .collect(),
            Dtype::I4 => d
                .chunks_exact(4)
                .map(|c| i32::from_le_bytes(c.try_into().unwrap()) as i64)
                .collect(),
            Dtype::U1 => d.iter().map(|&b| b as i64).collect(),
            _ => return None,
        })
    }

    /// `str(a)` of a 0-d unicode array: its code points, trailing NULs
    /// dropped (NumPy pads a shorter string with them).
    pub fn to_str(&self) -> Option<String> {
        let Dtype::Unicode(_) = self.dtype else {
            return None;
        };
        if !self.shape.is_empty() {
            return None;
        }
        let mut s: String = self
            .data
            .chunks_exact(4)
            .map(|c| char::from_u32(u32::from_le_bytes(c.try_into().unwrap())))
            .collect::<Option<String>>()?;
        while s.ends_with('\0') {
            s.pop();
        }
        Some(s)
    }
}

/// What an npz is read from: a file, or bytes in memory (a container's
/// member, rung V.1: read through the container's zip reader, never
/// extracted).
trait Source: Read + Seek + Send {}
impl<T: Read + Seek + Send> Source for T {}

/// Shared bytes as a reader's buffer.
#[derive(Clone)]
pub struct Shared(pub Arc<Vec<u8>>);

impl AsRef<[u8]> for Shared {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

/// An open `.npz` file.
pub struct Npz {
    zip: zip::ZipArchive<Box<dyn Source>>,
}

/// Why a file could not be read as an npz or a member as an npy array.
#[derive(Clone, Debug)]
pub struct NpzError(pub String);

impl std::fmt::Display for NpzError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl Npz {
    /// Opens `path` (`np.load` of an npz: the zip's directory only).
    pub fn open(path: &Path) -> Result<Npz, NpzError> {
        let f = File::open(path).map_err(|e| NpzError(format!("{}: {e}", path.display())))?;
        let zip = zip::ZipArchive::new(Box::new(f) as Box<dyn Source>)
            .map_err(|e| NpzError(format!("{}: not an npz ({e})", path.display())))?;
        Ok(Npz { zip })
    }

    /// Opens an npz held in memory (`label` names it in a message).
    pub fn from_bytes(bytes: Shared, label: &Path) -> Result<Npz, NpzError> {
        let r = std::io::Cursor::new(bytes);
        let zip = zip::ZipArchive::new(Box::new(r) as Box<dyn Source>)
            .map_err(|e| NpzError(format!("{}: not an npz ({e})", label.display())))?;
        Ok(Npz { zip })
    }

    /// The members' names without `.npy` (`NpzFile.files`).
    pub fn files(&self) -> Vec<String> {
        self.zip
            .file_names()
            .flatten()
            .map(|n| n.strip_suffix(".npy").unwrap_or(&n).to_string())
            .collect()
    }

    /// Whether the file has the member `name`.
    pub fn has(&self, name: &str) -> bool {
        self.zip.index_for_name(&format!("{name}.npy")).is_some()
            || self.zip.index_for_name(name).is_some()
    }

    /// The array `name` (`z[name]`).
    pub fn array(&mut self, name: &str) -> Result<Array, NpzError> {
        let key = if self.zip.index_for_name(&format!("{name}.npy")).is_some() {
            format!("{name}.npy")
        } else {
            name.to_string()
        };
        let mut m = self
            .zip
            .by_name(&key)
            .map_err(|_| NpzError(format!("{name} is not a file in the archive")))?;
        let mut buf = Vec::with_capacity(m.size() as usize);
        m.read_to_end(&mut buf)
            .map_err(|e| NpzError(format!("{name}: {e}")))?;
        parse_npy(&buf).map_err(|e| NpzError(format!("{name}: {e}")))
    }
}

/// A `.npy` file's bytes as an array.
pub fn parse_npy(b: &[u8]) -> Result<Array, String> {
    if b.len() < 10 || &b[..6] != b"\x93NUMPY" {
        return Err("not a .npy array".into());
    }
    let (hl, start) = match b[6] {
        1 => (u16::from_le_bytes([b[8], b[9]]) as usize, 10),
        2 | 3 => {
            if b.len() < 12 {
                return Err("truncated .npy header".into());
            }
            (u32::from_le_bytes([b[8], b[9], b[10], b[11]]) as usize, 12)
        }
        v => return Err(format!(".npy version {v}")),
    };
    let head = std::str::from_utf8(b.get(start..start + hl).ok_or("truncated .npy header")?)
        .map_err(|_| "a .npy header that is not text")?;
    let descr = dict_str(head, "descr").ok_or("no descr in the .npy header")?;
    let fortran = dict_raw(head, "fortran_order")
        .ok_or("no fortran_order")?
        .starts_with("True");
    let shape_txt = dict_raw(head, "shape").ok_or("no shape in the .npy header")?;
    let inner = shape_txt.trim_start_matches('(');
    let inner = &inner[..inner.find(')').ok_or("bad shape")?];
    let shape: Vec<usize> = inner
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| {
            s.parse::<usize>()
                .map_err(|_| format!("bad shape {shape_txt}"))
        })
        .collect::<Result<_, _>>()?;
    let dtype = Dtype::parse(&descr);
    let size = dtype
        .size()
        .ok_or_else(|| format!("dtype {descr} is not read here"))?;
    let n: usize = shape.iter().product();
    let data = b
        .get(start + hl..start + hl + n * size)
        .ok_or("truncated .npy data")?
        .to_vec();
    let data = if fortran && shape.len() > 1 {
        to_c_order(&data, &shape, size)
    } else {
        data
    };
    Ok(Array { dtype, shape, data })
}

/// The raw text of `key`'s value in the header dict (up to the next
/// top-level comma or the closing brace).
fn dict_raw<'a>(head: &'a str, key: &str) -> Option<&'a str> {
    let k = head.find(&format!("'{key}':"))? + key.len() + 3;
    Some(head[k..].trim_start())
}

/// `key`'s value when it is a quoted string.
fn dict_str(head: &str, key: &str) -> Option<String> {
    let v = dict_raw(head, key)?;
    let q = v.chars().next()?;
    if q != '\'' && q != '"' {
        return None;
    }
    let end = v[1..].find(q)?;
    Some(v[1..1 + end].to_string())
}

/// Fortran-order element bytes reordered to C order.
fn to_c_order(data: &[u8], shape: &[usize], size: usize) -> Vec<u8> {
    let n: usize = shape.iter().product();
    let nd = shape.len();
    // Fortran strides (in elements): the first index fastest.
    let mut fstride = vec![1usize; nd];
    for k in 1..nd {
        fstride[k] = fstride[k - 1] * shape[k - 1];
    }
    let mut out = vec![0u8; n * size];
    let mut idx = vec![0usize; nd];
    for c in 0..n {
        let f: usize = idx.iter().zip(&fstride).map(|(i, s)| i * s).sum();
        out[c * size..(c + 1) * size].copy_from_slice(&data[f * size..(f + 1) * size]);
        // advance the C index (last fastest)
        for k in (0..nd).rev() {
            idx[k] += 1;
            if idx[k] < shape[k] {
                break;
            }
            idx[k] = 0;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn npy(descr: &str, fortran: bool, shape: &str, data: &[u8]) -> Vec<u8> {
        let mut h = format!(
            "{{'descr': '{descr}', 'fortran_order': {}, 'shape': {shape}, }}",
            if fortran { "True" } else { "False" }
        );
        while (10 + h.len() + 1) % 64 != 0 {
            h.push(' ');
        }
        h.push('\n');
        let mut b = b"\x93NUMPY\x01\x00".to_vec();
        b.extend((h.len() as u16).to_le_bytes());
        b.extend(h.as_bytes());
        b.extend(data);
        b
    }

    #[test]
    fn reads_shapes_orders_and_strings() {
        let d: Vec<u8> = [1.0f64, 2.0, 3.0, 4.0, 5.0, 6.0]
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect();
        let a = parse_npy(&npy("<f8", false, "(2, 3)", &d)).unwrap();
        assert_eq!(a.shape, vec![2, 3]);
        assert_eq!(a.to_f64().unwrap(), vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        // the same matrix stored column-major
        let f: Vec<u8> = [1.0f64, 4.0, 2.0, 5.0, 3.0, 6.0]
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect();
        let b = parse_npy(&npy("<f8", true, "(2, 3)", &f)).unwrap();
        assert_eq!(b.to_f64().unwrap(), vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        let s: Vec<u8> = "ab\0\0"
            .chars()
            .flat_map(|c| (c as u32).to_le_bytes())
            .collect();
        let u = parse_npy(&npy("<U4", false, "()", &s)).unwrap();
        assert_eq!(u.to_str().unwrap(), "ab");
        let i = parse_npy(&npy("<i8", false, "()", &7i64.to_le_bytes())).unwrap();
        assert_eq!(i.to_i64().unwrap(), vec![7]);
        assert!(parse_npy(&npy(">f8", false, "(1,)", &[0; 8])).is_err());
    }
}
