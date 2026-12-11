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
    #[must_use]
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
    #[must_use]
    pub fn len(&self) -> usize {
        self.shape.iter().product()
    }

    /// Whether it has no elements.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The elements as f64 (`np.asarray(a, np.float64)`), for a numeric dtype.
    #[must_use]
    #[expect(
        clippy::cast_precision_loss,
        reason = "np.asarray(int64, float64): rounded to the nearest double, as NumPy does"
    )]
    pub fn to_f64(&self) -> Option<Vec<f64>> {
        let d = &self.data;
        Some(match self.dtype {
            Dtype::F8 => d
                .as_chunks::<8>()
                .0
                .iter()
                .map(|c| f64::from_le_bytes(*c))
                .collect(),
            Dtype::F4 => d
                .as_chunks::<4>()
                .0
                .iter()
                .map(|c| f64::from(f32::from_le_bytes(*c)))
                .collect(),
            Dtype::I8 => d
                .as_chunks::<8>()
                .0
                .iter()
                .map(|c| i64::from_le_bytes(*c) as f64)
                .collect(),
            Dtype::I4 => d
                .as_chunks::<4>()
                .0
                .iter()
                .map(|c| f64::from(i32::from_le_bytes(*c)))
                .collect(),
            Dtype::U1 => d.iter().map(|&b| f64::from(b)).collect(),
            _ => return None,
        })
    }

    /// The elements as i64, for an integer dtype.
    #[must_use]
    pub fn to_i64(&self) -> Option<Vec<i64>> {
        let d = &self.data;
        Some(match self.dtype {
            Dtype::I8 => d
                .as_chunks::<8>()
                .0
                .iter()
                .map(|c| i64::from_le_bytes(*c))
                .collect(),
            Dtype::I4 => d
                .as_chunks::<4>()
                .0
                .iter()
                .map(|c| i64::from(i32::from_le_bytes(*c)))
                .collect(),
            Dtype::U1 => d.iter().map(|&b| i64::from(b)).collect(),
            _ => return None,
        })
    }

    /// `str(a)` of a 0-d unicode array: its code points, trailing NULs
    /// dropped (NumPy pads a shorter string with them).
    #[must_use]
    pub fn to_str(&self) -> Option<String> {
        let Dtype::Unicode(_) = self.dtype else {
            return None;
        };
        if !self.shape.is_empty() {
            return None;
        }
        let mut s: String = self
            .data
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| char::from_u32(u32::from_le_bytes(*c)))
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
    ///
    /// # Errors
    ///
    /// The file cannot be read or is not a zip.
    pub fn open(path: &Path) -> Result<Npz, NpzError> {
        let f = File::open(path).map_err(|e| NpzError(format!("{}: {e}", path.display())))?;
        let zip = zip::ZipArchive::new(Box::new(f) as Box<dyn Source>)
            .map_err(|e| NpzError(format!("{}: not an npz ({e})", path.display())))?;
        Ok(Npz { zip })
    }

    /// Opens an npz held in memory (`label` names it in a message).
    ///
    /// # Errors
    ///
    /// The bytes are not a zip.
    pub fn from_bytes(bytes: Shared, label: &Path) -> Result<Npz, NpzError> {
        let r = std::io::Cursor::new(bytes);
        let zip = zip::ZipArchive::new(Box::new(r) as Box<dyn Source>)
            .map_err(|e| NpzError(format!("{}: not an npz ({e})", label.display())))?;
        Ok(Npz { zip })
    }

    /// The members' names without `.npy` (`NpzFile.files`).
    #[must_use]
    pub fn files(&self) -> Vec<String> {
        self.zip
            .file_names()
            .flatten()
            .map(|n| n.strip_suffix(".npy").unwrap_or(&n).to_string())
            .collect()
    }

    /// Whether the file has the member `name`.
    #[must_use]
    pub fn has(&self, name: &str) -> bool {
        self.zip.index_for_name(&format!("{name}.npy")).is_some()
            || self.zip.index_for_name(name).is_some()
    }

    /// The array `name` (`z[name]`).
    ///
    /// # Errors
    ///
    /// No such member, or it is not an `.npy` this reader takes (the dtype or header named).
    pub fn array(&mut self, name: &str) -> Result<Array, NpzError> {
        self.array_most(name, u64::MAX)
    }

    /// [`Npz::array`], reading at most `most` bytes of the member (its
    /// `.npy` header and data): a member longer is refused by name, never
    /// read whole.  `involve export` reads a run someone else made through
    /// it (rung AG.4): a zip's directory states a member's size, and a
    /// deflated member can inflate past what it states, so the bound is on
    /// the bytes read, not on the directory's word.
    ///
    /// # Errors
    ///
    /// As [`Npz::array`], or the member is longer than `most` bytes.
    pub fn array_most(&mut self, name: &str, most: u64) -> Result<Array, NpzError> {
        let key = if self.zip.index_for_name(&format!("{name}.npy")).is_some() {
            format!("{name}.npy")
        } else {
            name.to_string()
        };
        let mut m = self
            .zip
            .by_name(&key)
            .map_err(|_| NpzError(format!("{name} is not a file in the archive")))?;
        // the directory's size is the file's word, not a fact: reserve at
        // most RESERVE_MAX up front and let the read grow the buffer (a
        // forged size must not ask for an allocation that aborts)
        let reserve = usize::try_from(m.size().min(RESERVE_MAX).min(most)).unwrap_or(0);
        let mut buf = Vec::with_capacity(reserve);
        (&mut m)
            .take(most.saturating_add(1))
            .read_to_end(&mut buf)
            .map_err(|e| NpzError(format!("{name}: {e}")))?;
        if buf.len() as u64 > most {
            return Err(NpzError(format!(
                "{name}: longer than {most} bytes, the most this read takes"
            )));
        }
        parse_npy_vec(buf).map_err(|e| NpzError(format!("{name}: {e}")))
    }

    /// The dtype and shape of the array `name`, from its header alone (the
    /// data is not read): what a reader checks a file's word against before
    /// it sizes anything by that word (rung V.2).
    ///
    /// # Errors
    ///
    /// No such member, or its header is not an `.npy` header this reader takes.
    pub fn header(&mut self, name: &str) -> Result<(Dtype, Vec<usize>), NpzError> {
        let key = if self.zip.index_for_name(&format!("{name}.npy")).is_some() {
            format!("{name}.npy")
        } else {
            name.to_string()
        };
        let m = self
            .zip
            .by_name(&key)
            .map_err(|_| NpzError(format!("{name} is not a file in the archive")))?;
        // the magic, the version and the header's length (12 bytes at most),
        // then the header, which NumPy pads to a multiple of 64 bytes; one
        // longer than HEADER_MAX is not a header NumPy writes
        let mut m = m.take(12);
        let mut buf = Vec::with_capacity(12);
        m.read_to_end(&mut buf)
            .map_err(|e| NpzError(format!("{name}: {e}")))?;
        let lengths = match (buf.get(6), buf.get(8..10), buf.get(8..12)) {
            (Some(1), Some(&[b0, b1]), _) => Some((u64::from(u16::from_le_bytes([b0, b1])), 10)),
            (Some(2 | 3), _, Some(&[b0, b1, b2, b3])) => {
                Some((u64::from(u32::from_le_bytes([b0, b1, b2, b3])), 12))
            }
            _ => None,
        };
        if let Some((hl, start)) = lengths {
            if hl > HEADER_MAX {
                return Err(NpzError(format!("{name}: a .npy header of {hl} bytes")));
            }
            // buf holds `start` bytes (12 read, 10 of them the v1 prefix)
            let want = (start + hl).saturating_sub(12);
            m.into_inner()
                .take(want)
                .read_to_end(&mut buf)
                .map_err(|e| NpzError(format!("{name}: {e}")))?;
        }
        // too short, not the magic, or a version not read here: parse_header
        // names which
        let h = parse_header(&buf).map_err(|e| NpzError(format!("{name}: {e}")))?;
        Ok((h.dtype, h.shape))
    }
}

/// The longest `.npy` header [`Npz::header`] reads (NumPy's are a few
/// hundred bytes; a header is the file's word on its own length).
pub const HEADER_MAX: u64 = 1 << 20;

/// The most a member's read reserves before reading (the container
/// reader's bound, rung V.1): an npz's arrays are read whole, but what a
/// zip directory says of a member's size is not trusted with an allocation.
const RESERVE_MAX: u64 = 64 << 20;

/// A `.npy` file's bytes as an array.
///
/// # Errors
///
/// Not an `.npy`, or a dtype, order or shape this reader does not take.
pub fn parse_npy(b: &[u8]) -> Result<Array, String> {
    parse_npy_vec(b.to_vec())
}

/// [`parse_npy`] of a member read into `b`, its data kept in place (rung
/// V.5: the header cut off the front, not the data copied out, so a
/// member's load holds its bytes once).
///
/// # Errors
///
/// As [`parse_npy`].
pub fn parse_npy_vec(mut b: Vec<u8>) -> Result<Array, String> {
    let h = parse_header(&b)?;
    let size = h
        .dtype
        .size()
        .ok_or_else(|| format!("dtype {} is not read here", h.descr))?;
    // the header's shape is the file's word: a product or a byte count
    // that overflows is a shape no file holds (rung V.2: an overflow in a
    // checked build is a panic, in a release one a wrong slice)
    let bytes = h
        .shape
        .iter()
        .try_fold(size, |acc, &d| acc.checked_mul(d))
        .ok_or_else(|| format!("shape {} is too large", h.shape_txt))?;
    // a header that lies about its shape: refused by what it claims
    // against what is there (rung V.3)
    let end = h
        .data_start
        .checked_add(bytes)
        .filter(|&end| end <= b.len())
        .ok_or_else(|| {
            format!(
                "truncated .npy data: its header's shape {} of {} asks for {bytes} bytes, \
                 the member holds {}",
                tuple(&h.shape),
                h.descr,
                b.len().saturating_sub(h.data_start)
            )
        })?;
    b.truncate(end);
    b.drain(..h.data_start);
    let data = b;
    let data = if h.fortran && h.shape.len() > 1 {
        to_c_order(&data, &h.shape, size)
    } else {
        data
    };
    Ok(Array {
        dtype: h.dtype,
        shape: h.shape,
        data,
    })
}

/// A shape as NumPy prints it: `(n,)`, `(a, b)`, `()`.
fn tuple(shape: &[usize]) -> String {
    match shape {
        [n] => format!("({n},)"),
        _ => format!(
            "({})",
            shape
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// A `.npy` member's header: what [`parse_npy`] reads before the data.
struct Header {
    descr: String,
    dtype: Dtype,
    fortran: bool,
    shape: Vec<usize>,
    shape_txt: String,
    /// The byte the data starts at.
    data_start: usize,
}

/// The header of the `.npy` whose first bytes are `b` (the data need not
/// follow).
fn parse_header(b: &[u8]) -> Result<Header, String> {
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
        // Python 2's NumPy printed a shape's longs with their suffix,
        // `(41L, 3L)` (rung V.5: NumPy reads such a file, so this does)
        .map(|s| s.strip_suffix(['L', 'l']).unwrap_or(s))
        .map(|s| {
            s.parse::<usize>()
                .map_err(|_| format!("bad shape {shape_txt}"))
        })
        .collect::<Result<_, _>>()?;
    Ok(Header {
        dtype: Dtype::parse(&descr),
        descr,
        fortran,
        shape,
        shape_txt: shape_txt.to_string(),
        data_start: start + hl,
    })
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
    Some(v[1..=end].to_string())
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

    #[test]
    fn a_forged_shape_is_refused_not_overflowed() {
        // rung V.2: the header's shape multiplied out overflows usize (a
        // panic in a checked build); and one that fits but outruns the
        // bytes is a truncation, both by name
        let huge = npy("<f8", false, "(4294967296, 4294967296, 16)", &[]);
        let e = parse_npy(&huge).unwrap_err();
        assert!(e.contains("too large"), "{e}");
        let big = npy("<f8", false, "(1000000,)", &[0; 16]);
        let e = parse_npy(&big).unwrap_err();
        // rung V.3: the lie named, the claim against what is there
        assert!(
            e.contains(
                "truncated .npy data: its header's shape (1000000,) of <f8 asks for 8000000 \
                 bytes, the member holds 16"
            ),
            "{e}"
        );
    }

    /// Rung AG.4: a member read through `array_most` is refused by name
    /// past its bound, whatever the zip's directory says, and read as
    /// `array` reads it within it.
    #[test]
    fn a_member_past_its_bound_is_refused_by_name() {
        use std::io::Write as _;
        let data: Vec<u8> = [1.0f64, 2.0].iter().flat_map(|x| x.to_le_bytes()).collect();
        let member = npy("<f8", false, "(2,)", &data);
        let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        writer
            .start_file("a.npy", zip::write::SimpleFileOptions::default())
            .unwrap();
        writer.write_all(&member).unwrap();
        let bytes = writer.finish().unwrap().into_inner();
        let mut npz = Npz::from_bytes(Shared(Arc::new(bytes)), Path::new("t.npz")).unwrap();
        let most = member.len() as u64;
        assert_eq!(
            npz.array_most("a", most).unwrap().to_f64().unwrap(),
            vec![1.0, 2.0]
        );
        let e = npz.array_most("a", most - 1).unwrap_err().0;
        assert_eq!(
            e,
            format!(
                "a: longer than {} bytes, the most this read takes",
                most - 1
            )
        );
    }

    #[expect(clippy::cast_possible_truncation, reason = "a test's small header")]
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
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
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
