//! NumPy's `.npy` format, version 1.0, as `numpy.lib.format.write_array`
//! writes it: the magic `\x93NUMPY`, the version 1.0, the header's length
//! (u16, little-endian), the header - the repr of a dict with sorted keys,
//! `{'descr': '<f8', 'fortran_order': False, 'shape': (61, 3), }`, then 21
//! less the digits of the first axis spaces of room to grow it, padded with
//! spaces and a newline to a multiple of 64 bytes in all - and the data,
//! C order, little-endian.

/// An array to write: float64, int32 or int64 data of a shape, or a 0-d
/// unicode string (NumPy's `<U{n}`, UTF-32 little-endian, as
/// `np.array(json.dumps(meta))` holds an npz's meta).
pub enum Array<'a> {
    /// float64 data of the given shape (C order; the product of the shape is
    /// the data's length; an empty shape is a 0-d scalar).
    F64 {
        /// The shape.
        shape: Vec<usize>,
        /// The data.
        data: &'a [f64],
    },
    /// int32 data of the given shape (trajectory.npz's `ctype`, `cbody`).
    I32 {
        /// The shape.
        shape: Vec<usize>,
        /// The data.
        data: &'a [i32],
    },
    /// int64 data of the given shape (`involve_trajectory`, a 0-d
    /// `np.int64`).
    I64 {
        /// The shape.
        shape: Vec<usize>,
        /// The data.
        data: &'a [i64],
    },
    /// A 0-d unicode string.
    Str(&'a str),
}

/// numpy.lib.format's `GROWTH_AXIS_MAX_DIGITS`.
const GROWTH_AXIS_MAX_DIGITS: usize = 21;
/// numpy.lib.format's `ARRAY_ALIGN`.
const ARRAY_ALIGN: usize = 64;

/// The header's shape, written as a tuple literal: `()`, `(3,)`, `(3, 4)`.
fn shape_repr(shape: &[usize]) -> String {
    match shape.len() {
        0 => "()".into(),
        1 => format!("({},)", shape[0]),
        _ => format!(
            "({})",
            shape
                .iter()
                .map(std::string::ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// The bytes of a `.npy` file holding `a`.
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    reason = "an npy 1.0 header (a dtype and a shape of a few numbers) is far under 2^16 bytes"
)]
pub fn to_bytes(a: &Array) -> Vec<u8> {
    let (descr, shape): (String, Vec<usize>) = match a {
        Array::F64 { shape, data } => {
            debug_assert_eq!(shape.iter().product::<usize>(), data.len());
            ("<f8".into(), shape.clone())
        }
        Array::I32 { shape, data } => {
            debug_assert_eq!(shape.iter().product::<usize>(), data.len());
            ("<i4".into(), shape.clone())
        }
        Array::I64 { shape, data } => {
            debug_assert_eq!(shape.iter().product::<usize>(), data.len());
            ("<i8".into(), shape.clone())
        }
        Array::Str(s) => (format!("<U{}", s.chars().count()), Vec::new()),
    };
    let mut header = format!(
        "{{'descr': '{descr}', 'fortran_order': False, 'shape': {}, }}",
        shape_repr(&shape)
    );
    if let Some(&first) = shape.first() {
        header
            .push_str(&" ".repeat(GROWTH_AXIS_MAX_DIGITS.saturating_sub(first.to_string().len())));
    }
    // magic (6) + version (2) + length (2) + header + "\n", padded to ARRAY_ALIGN
    let pad = ARRAY_ALIGN - ((10 + header.len() + 1) % ARRAY_ALIGN);
    let pad = if pad == ARRAY_ALIGN { 0 } else { pad };
    header.push_str(&" ".repeat(pad));
    header.push('\n');
    // sized once for the header and the data (the memory estimate counts
    // one copy of the array's bytes, not a doubling's slack)
    let data_bytes = match a {
        Array::F64 { data, .. } => data.len() * 8,
        Array::I32 { data, .. } => data.len() * 4,
        Array::I64 { data, .. } => data.len() * 8,
        Array::Str(s) => s.chars().count() * 4,
    };
    let mut out = Vec::with_capacity(10 + header.len() + data_bytes);
    out.extend_from_slice(b"\x93NUMPY\x01\x00");
    out.extend_from_slice(&(header.len() as u16).to_le_bytes());
    out.extend_from_slice(header.as_bytes());
    match a {
        Array::F64 { data, .. } => {
            for v in *data {
                out.extend_from_slice(&v.to_le_bytes());
            }
        }
        Array::I32 { data, .. } => {
            for v in *data {
                out.extend_from_slice(&v.to_le_bytes());
            }
        }
        Array::I64 { data, .. } => {
            for v in *data {
                out.extend_from_slice(&v.to_le_bytes());
            }
        }
        Array::Str(s) => {
            for c in s.chars() {
                out.extend_from_slice(&(c as u32).to_le_bytes());
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
    fn header_as_numpy() {
        // np.save of np.zeros((61, 3)): header length 118, total header 128 bytes
        let d = vec![0.0; 183];
        let b = to_bytes(&Array::F64 {
            shape: vec![61, 3],
            data: &d,
        });
        assert_eq!(&b[..8], b"\x93NUMPY\x01\x00");
        let hl = u16::from_le_bytes([b[8], b[9]]) as usize;
        assert_eq!((10 + hl) % 64, 0);
        let h = std::str::from_utf8(&b[10..10 + hl]).unwrap();
        assert!(
            h.starts_with("{'descr': '<f8', 'fortran_order': False, 'shape': (61, 3), }"),
            "{h}"
        );
        assert!(h.ends_with('\n'));
        assert_eq!(b.len(), 10 + hl + 183 * 8);
        let s = to_bytes(&Array::Str("ab"));
        let hl = u16::from_le_bytes([s[8], s[9]]) as usize;
        assert!(
            std::str::from_utf8(&s[10..10 + hl])
                .unwrap()
                .starts_with("{'descr': '<U2', 'fortran_order': False, 'shape': (), }")
        );
        assert_eq!(&s[10 + hl..], &[b'a', 0, 0, 0, b'b', 0, 0, 0]);
        // np.save of np.int64(1): '<i8', shape ()
        let i = to_bytes(&Array::I64 {
            shape: vec![],
            data: &[1],
        });
        let hl = u16::from_le_bytes([i[8], i[9]]) as usize;
        assert!(
            std::str::from_utf8(&i[10..10 + hl])
                .unwrap()
                .starts_with("{'descr': '<i8', 'fortran_order': False, 'shape': (), }")
        );
        assert_eq!(&i[10 + hl..], &1i64.to_le_bytes());
        let j = to_bytes(&Array::I32 {
            shape: vec![2, 0],
            data: &[],
        });
        let hl = u16::from_le_bytes([j[8], j[9]]) as usize;
        assert!(
            std::str::from_utf8(&j[10..10 + hl])
                .unwrap()
                .starts_with("{'descr': '<i4', 'fortran_order': False, 'shape': (2, 0), }")
        );
    }
}
