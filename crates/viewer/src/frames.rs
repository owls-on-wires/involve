//! The frame chunk encoding, `IVF1` (`ui/PROTOCOL.md`, "Frames";
//! `ui/server/frames.py`'s `encode_record` / `encode_chunk`), byte for byte.
//!
//! ```text
//! chunk   := "IVF1"  u32 H  header[H]  u32 offsets[count + 1]  record*count
//! header  := UTF-8 JSON, space-padded to a multiple of 4:
//!            {"protocol":1,"first":I,"count":N,"bodies":nb,"cables":nc}
//! record  := u32 frame  f32 t  f32 X[nb][3]  f32 Q[nb][4]  f32 angle[nb]  cable*nc
//! cable   := u32 m  f32 P[m][3]  f32 T[m-1]  u8 state[m]  pad to 4
//! ```
//!
//! All little-endian.  A record carries one frame in a source-neutral
//! form: each body's centre-of-mass position, orientation (x y z w) and
//! hinge angle, then each cable as a polyline of m points with its m - 1
//! segment tensions (segment i joins points i and i + 1, newtons) and a
//! contact-state byte per point.  The time is the trajectory's float64 time
//! rounded to float32, as `struct.pack("<f", t)` rounds it.

use crate::traj::{TrajectoryError, TrajectoryView};

/// The frame protocol's version (`frames.PROTOCOL`).
pub const PROTOCOL: i64 = 1;
/// Every binary block is aligned to this (`frames.ALIGN`).
pub const ALIGN: usize = 4;
/// The chunk's magic.
pub const MAGIC: &[u8; 4] = b"IVF1";

fn pad(n: usize) -> usize {
    (ALIGN - n % ALIGN) % ALIGN
}

/// The size of one record with fixed-length cables (`record_bytes`):
/// sizing chunks.  `None` when the size overflows `usize`: the counts are
/// a trajectory's word, and a forged one must be refused, not wrapped (a
/// panic in a checked build; in a release build a wrapped size, 0 among
/// them, divided by; rung V.2).  Never 0 when it is `Some`: a record holds
/// at least its frame number and time.
#[must_use]
pub fn record_bytes(nb: usize, points_per_cable: &[usize]) -> Option<usize> {
    // 4 + 12 m + 4 (m - 1) + m + pad(m): 17 m + pad(m), or 4 when m = 0
    let cable = |m: usize| {
        if m == 0 {
            Some(4)
        } else {
            m.checked_mul(17)?.checked_add(pad(m))
        }
    };
    points_per_cable
        .iter()
        .try_fold(nb.checked_mul(32)?.checked_add(8)?, |acc, &m| {
            acc.checked_add(cable(m)?)
        })
}

fn put_f32s(out: &mut Vec<u8>, v: &[f32]) {
    for x in v {
        out.extend_from_slice(&x.to_le_bytes());
    }
}

/// Frame `i` of the view as one record (`encode_record(view.record(i))`).
///
/// # Errors
///
/// A field of the trajectory cannot be read.
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a frame index: a trajectory holds far fewer than 2^32 frames"
)]
pub fn encode_record(
    v: &TrajectoryView,
    i: usize,
    out: &mut Vec<u8>,
) -> Result<(), TrajectoryError> {
    let (nb, n) = (v.nb, v.n);
    let xb = v.field("X")?;
    let qb = v.field("Q")?;
    let ang = v.field("angle")?;
    let x = v.field("x")?;
    let ten = v.field("tension")?;
    let ct = v.field("ctype")?;
    out.extend_from_slice(&(i as u32).to_le_bytes());
    out.extend_from_slice(&(v.t[i] as f32).to_le_bytes());
    put_f32s(out, &xb.f32()[i * nb * 3..(i + 1) * nb * 3]);
    put_f32s(out, &qb.f32()[i * nb * 4..(i + 1) * nb * 4]);
    put_f32s(out, &ang.f32()[i * nb..(i + 1) * nb]);
    for &(s, e) in &v.cables {
        let m = e.saturating_sub(s);
        out.extend_from_slice(&(m as u32).to_le_bytes());
        put_f32s(out, &x.f32()[(i * n + s) * 3..(i * n + e.max(s)) * 3]);
        // a cable's tension entries: one per particle, segment j joining j
        // and j + 1, the last 0 (trajectory.py): its m - 1 segments
        put_f32s(
            out,
            &ten.f32()[i * n + s..i * n + e.saturating_sub(1).max(s)],
        );
        out.extend_from_slice(&ct.u8()[i * n + s..i * n + e.max(s)]);
        out.extend(std::iter::repeat_n(0u8, pad(m)));
    }
    Ok(())
}

/// Frames `first .. first + count - 1` of the view (clamped to its length)
/// as one chunk (`encode_chunk`).
///
/// # Errors
///
/// A field of the trajectory cannot be read.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a frame index and count: a trajectory holds far fewer than 2^32 frames"
)]
pub fn encode_chunk(
    v: &TrajectoryView,
    first: usize,
    count: usize,
) -> Result<Vec<u8>, TrajectoryError> {
    let count = count.min(v.len().saturating_sub(first));
    let mut recs: Vec<u8> = Vec::new();
    let mut offsets: Vec<u32> = Vec::with_capacity(count + 1);
    offsets.push(0);
    for i in first..first + count {
        encode_record(v, i, &mut recs)?;
        offsets.push(recs.len() as u32);
    }
    let (nb, nc) = if count > 0 {
        (v.nb, v.cables.len())
    } else {
        (0, 0)
    };
    // json.dumps(..., separators=(",", ":")): the five ints in this order
    let mut head =
        format!("{{\"protocol\":{PROTOCOL},\"first\":{first},\"count\":{count},\"bodies\":{nb},\"cables\":{nc}}}")
            .into_bytes();
    head.extend(std::iter::repeat_n(b' ', pad(head.len())));
    let mut out = Vec::with_capacity(8 + head.len() + 4 * offsets.len() + recs.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&(head.len() as u32).to_le_bytes());
    out.extend_from_slice(&head);
    for o in &offsets {
        out.extend_from_slice(&o.to_le_bytes());
    }
    out.extend_from_slice(&recs);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_size_as_python() {
        // record_bytes(1, [3]) = 8 + 32 + (4 + 36 + 8 + 3 + 1)
        assert_eq!(record_bytes(1, &[3]), Some(92));
        assert_eq!(record_bytes(2, &[]), Some(72));
        assert_eq!(record_bytes(0, &[0]), Some(12));
        // rung V.2: sizes a forged meta asks for overflow and are refused,
        // never wrapped (2170205185142300184 points and 3 bodies wrapped to
        // exactly 0 in a release build, which the chunk sizing divided by)
        assert_eq!(record_bytes(0, &[1 << 62]), None);
        assert_eq!(record_bytes(3, &[2_170_205_185_142_300_184]), None);
        assert_eq!(record_bytes(usize::MAX / 32 + 1, &[]), None);
        assert_eq!(record_bytes(0, &[usize::MAX / 17, usize::MAX / 17]), None);
    }
}
