//! Three-vectors and 3 x 3 matrices, with each operation summed in the
//! order the Python reference's NumPy sums it, and the few Python scalar
//! functions whose results differ from Rust's (`math.hypot`, float `%`,
//! `round`, `min` / `max`).
//!
//! Why the order matters.  When the port was made, every result of the
//! geometry was compared with Python's at 1e-12 relative (RUST-GOAL.md,
//! rung R.2), and the trajectories at 1e-6 (R.3 on); the geometry oracle
//! still holds the first as a regression fixture (goal-v1.4.0, item 3).
//! Any order of a three-term sum is within an ulp or two of any other, so
//! neither needs this.  But a route's tangent points are a
//! fixed point iterated to `TANGENT_TOL`, a wrap's angle passes through
//! `acos` near 1 when a neighbour sits close to its circle, and a mesh query
//! picks the nearer of two faces sharing an edge by the last bit of their
//! distances: in each, an ulp in an input becomes a much larger difference,
//! or a different face.  Summing as NumPy does makes the port bit-identical
//! to the reference wherever it can be, so what differences remain are the
//! ones the arithmetic cannot avoid.  Measured on this workspace's NumPy
//! 2.4.0 with OpenBLAS (`tools/geom_oracle.py`'s inputs; the design record of
//! RUST-GOAL.md, rung R.2):
//!
//! - a 1-D `a @ b` (BLAS `ddot`) and `np.linalg.norm(a)` sum in order,
//!   `(a0 b0 + a1 b1) + a2 b2`: [`dot`], [`norm`];
//! - a matrix times a vector, `R @ x` (BLAS `dgemv`, transposed kernel, with
//!   FMA), is `fma(r2, x2, fma(r0, x0, r1 x1))` a row: [`matvec`];
//! - a matrix product `A @ B` (`dgemm`), and a row of points times a matrix,
//!   is `fma(a2, b2, fma(a1, b1, a0 b0))` an element: [`matmul`],
//!   [`rowmat`];
//! - a vector times a matrix, `x @ M` with `M` 3 x n, is NumPy's own loop, in
//!   order: [`vecmat`];
//! - `np.einsum("ij,ij->i", a, b)` (the mesh queries' dot) is
//!   `(a0 b0 + a2 b2) + a1 b1`: [`dot_ein`];
//! - `np.cross` is the textbook formula, each product rounded on its own:
//!   [`cross`].
//!
//! Elementwise arithmetic (`a + s * b`) rounds each operation, as NumPy's
//! ufuncs do; Rust never fuses a multiply and an add unless told to
//! (`mul_add`), so it is written as the Python writes it.  The FMA orders
//! are those of this machine's OpenBLAS kernels: another BLAS may round
//! differently in the last bit, which the comparison's 1e-12 covers.

/// A 3-vector (m, or a unit direction).
pub type V3 = [f64; 3];
/// A 3 x 3 matrix, row-major: `m[row][col]`.
pub type M3 = [[f64; 3]; 3];

/// The identity.
pub const EYE: M3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// `a + b`.
#[inline]
#[must_use]
pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// `a - b`.
#[inline]
#[must_use]
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// `s * a` (a scalar times a vector, each element rounded once).
#[inline]
#[must_use]
pub fn scale(s: f64, a: V3) -> V3 {
    [s * a[0], s * a[1], s * a[2]]
}

/// `a / s`, each element divided (NumPy's `v / n`, not `v * (1 / n)`).
#[inline]
#[must_use]
pub fn div(a: V3, s: f64) -> V3 {
    [a[0] / s, a[1] / s, a[2] / s]
}

/// `-a`.
#[inline]
#[must_use]
pub fn neg(a: V3) -> V3 {
    [-a[0], -a[1], -a[2]]
}

/// The 1-D dot product as BLAS `ddot` sums three terms: in order.
#[inline]
#[must_use]
pub fn dot(a: V3, b: V3) -> f64 {
    (a[0] * b[0] + a[1] * b[1]) + a[2] * b[2]
}

/// `np.einsum("ij,ij->i", a, b)` for one row: NumPy's einsum sums the even
/// lanes before the odd ones.
#[inline]
#[must_use]
pub fn dot_ein(a: V3, b: V3) -> f64 {
    (a[0] * b[0] + a[2] * b[2]) + a[1] * b[1]
}

/// `np.linalg.norm(a)` of a 3-vector (and each row of `norm(.., axis=1)`):
/// the square root of the in-order sum of squares.
#[inline]
#[must_use]
pub fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}

/// `np.cross(a, b)`.
#[inline]
#[must_use]
pub fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// `m @ x`: OpenBLAS's `dgemv` order, `fma(m_r2, x2, fma(m_r0, x0, m_r1 x1))`.
#[inline]
#[must_use]
pub fn matvec(m: &M3, x: V3) -> V3 {
    let row = |r: &[f64; 3]| r[2].mul_add(x[2], r[0].mul_add(x[0], r[1] * x[1]));
    [row(&m[0]), row(&m[1]), row(&m[2])]
}

/// `a @ b` for two 3 x 3 matrices: OpenBLAS's `dgemm` order,
/// `fma(a_r2, b_2c, fma(a_r1, b_1c, a_r0 b_0c))`.
#[must_use]
pub fn matmul(a: &M3, b: &M3) -> M3 {
    let mut out = [[0.0; 3]; 3];
    for (r, row) in out.iter_mut().enumerate() {
        for (c, v) in row.iter_mut().enumerate() {
            *v = a[r][2].mul_add(b[2][c], a[r][1].mul_add(b[1][c], a[r][0] * b[0][c]));
        }
    }
    out
}

/// One row of `P @ m` (points as rows times a matrix, as `(P - p) @ R`
/// takes points into a body's frame): `dgemm`'s order, as [`matmul`].
#[inline]
#[must_use]
pub fn rowmat(x: V3, m: &M3) -> V3 {
    let col = |c: usize| x[2].mul_add(m[2][c], x[1].mul_add(m[1][c], x[0] * m[0][c]));
    [col(0), col(1), col(2)]
}

/// `x @ M` for a 3 x n matrix given as its three rows: NumPy's own loop,
/// summed in order, a column at a time.
#[must_use]
pub fn vecmat(x: V3, m: [&[f64]; 3]) -> Vec<f64> {
    (0..m[0].len())
        .map(|c| (x[0] * m[0][c] + x[1] * m[1][c]) + x[2] * m[2][c])
        .collect()
}

/// The transpose.
#[must_use]
pub fn transpose(m: &M3) -> M3 {
    [
        [m[0][0], m[1][0], m[2][0]],
        [m[0][1], m[1][1], m[2][1]],
        [m[0][2], m[1][2], m[2][2]],
    ]
}

/// Python's `min(a, b)`: `a` unless `b < a` (so a NaN `b` never wins, and a
/// NaN `a` always does).
#[inline]
#[must_use]
pub fn py_min(a: f64, b: f64) -> f64 {
    if b < a { b } else { a }
}

/// Python's `max(a, b)`: `a` unless `b > a`.
#[inline]
#[must_use]
pub fn py_max(a: f64, b: f64) -> f64 {
    if b > a { b } else { a }
}

/// `np.maximum(a, b)`: NaN if either is NaN, else the larger.
#[inline]
#[must_use]
pub fn np_maximum(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a >= b {
        a
    } else {
        b
    }
}

/// Python's float `%`: the remainder with the divisor's sign
/// (CPython's `float_rem`: `fmod`, then moved into the divisor's range;
/// a zero takes the divisor's sign).
#[must_use]
pub fn py_mod(x: f64, y: f64) -> f64 {
    let m = x % y; // fmod
    if m == 0.0 {
        0.0f64.copysign(y)
    } else if (y < 0.0) == (m < 0.0) {
        m
    } else {
        m + y
    }
}

/// Python's `round(x)` for a float: to the nearest integer, a tie to the
/// even one (returned as a float; Python's int is exact at these sizes).
#[inline]
#[must_use]
pub fn py_round(x: f64) -> f64 {
    x.round_ties_even()
}

/// `np.round(x, 15)`: NumPy multiplies by 10^15, rounds to the nearest
/// (a tie to even) and divides back.
#[inline]
#[must_use]
pub fn np_round15(x: f64) -> f64 {
    (x * 1e15).round_ties_even() / 1e15
}

/// CPython 3.11's `math.hypot(x, y)` (`vector_norm` in mathmodule.c):
/// scaled to the binade of the larger, the squares split exactly
/// (Dekker, with the 2^27 + 1 splitter) and summed with compensation, then
/// one Newton correction of the square root.  It is correctly rounded in
/// nearly every case and differs from the C library's `hypot` in the last
/// bit in about 1 case in 6, so the port uses Python's own (tested on
/// 200 000 random pairs against `math.hypot` when it was written).
#[must_use]
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
pub fn py_hypot(x: f64, y: f64) -> f64 {
    const T27: f64 = 134_217_729.0; // 2^27 + 1
    let (x, y) = (x.abs(), y.abs());
    let max = py_max(x, y);
    if max.is_infinite() {
        return max;
    }
    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    if max == 0.0 {
        return max;
    }
    let max_e = frexp_exp(max);
    if max_e < -1023 {
        // subnormals: scaled up into the normals first, as CPython does
        let m = f64::MIN_POSITIVE;
        return m * py_hypot(x / m, y / m);
    }
    let scale = ldexp1(-max_e);
    let (mut csum, mut frac1, mut frac2, mut frac3) = (1.0f64, 0.0f64, 0.0f64, 0.0f64);
    for v in [x, y] {
        let x = v * scale;
        let t = x * T27;
        let hi = t - (t - x);
        let lo = x - hi;
        let sq = hi * hi;
        let old = csum;
        csum += sq;
        frac1 += (old - csum) + sq;
        let cr = 2.0 * hi * lo;
        let old = csum;
        csum += cr;
        frac2 += (old - csum) + cr;
        frac3 += lo * lo;
    }
    let h = (csum - 1.0 + (frac1 + frac2 + frac3)).sqrt();
    let x = h;
    let t = x * T27;
    let hi = t - (t - x);
    let lo = x - hi;
    let v = -hi * hi;
    let old = csum;
    csum += v;
    frac1 += (old - csum) + v;
    let v = -2.0 * hi * lo;
    let old = csum;
    csum += v;
    frac2 += (old - csum) + v;
    let v = -lo * lo;
    let old = csum;
    csum += v;
    frac3 += (old - csum) + v;
    let x = csum - 1.0 + (frac1 + frac2 + frac3);
    (h + x / (2.0 * h)) / scale
}

/// The exponent `e` of C's `frexp(x)`: `x = m 2^e`, `0.5 <= |m| < 1`
/// (x finite and nonzero).
#[expect(clippy::cast_possible_wrap, reason = "leading_zeros is at most 64")]
fn frexp_exp(x: f64) -> i32 {
    let bits = x.abs().to_bits();
    let e = ((bits >> 52) & 0x7ff) as i32;
    if e == 0 {
        // subnormal, x = m 2^-1074 with m of 64 - lz bits
        let m = bits & ((1u64 << 52) - 1);
        -1010 - m.leading_zeros() as i32
    } else {
        e - 1022
    }
}

/// `ldexp(1.0, e)` for `-1022 <= e <= 1023` (the normal range; the callers
/// stay in it).
#[expect(
    clippy::cast_sign_loss,
    reason = "e + 1023 is a biased f64 exponent, 1..=2046 for the exponents used"
)]
fn ldexp1(e: i32) -> f64 {
    f64::from_bits(((e + 1023) as u64) << 52)
}

/// NumPy's pairwise summation (`add.reduce` of a float64 array, and so
/// `.sum()`): blocks of up to 128 summed with eight accumulators, larger
/// arrays split in two at a multiple of eight.
#[must_use]
pub fn pairwise_sum(a: &[f64]) -> f64 {
    let n = a.len();
    if n < 8 {
        // from +0.0, so a sum of -0.0s is +0.0 (as `np.sum` gives)
        let mut s = 0.0;
        for &x in a {
            s += x;
        }
        s
    } else if n <= 128 {
        let mut r = [a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]];
        let mut i = 8;
        while i < n - (n % 8) {
            for k in 0..8 {
                r[k] += a[i + k];
            }
            i += 8;
        }
        let mut res = ((r[0] + r[1]) + (r[2] + r[3])) + ((r[4] + r[5]) + (r[6] + r[7]));
        while i < n {
            res += a[i];
            i += 1;
        }
        res
    } else {
        let mut n2 = n / 2;
        n2 -= n2 % 8;
        pairwise_sum(&a[..n2]) + pairwise_sum(&a[n2..])
    }
}

/// `np.linspace(start, stop, num)` (endpoint included), as NumPy 2.x
/// computes it: `i * step + start` with `step = (stop - start) / (num - 1)`
/// (`i * delta / div`, in that order, when the step underflows to 0), the
/// last element set to `stop`.  One element is `[start]`; none is empty.
#[must_use]
#[expect(
    clippy::similar_names,
    reason = "NumPy's own names in linspace (start, step, stop)"
)]
#[expect(
    clippy::cast_precision_loss,
    reason = "counts, indices and whole turns far below 2^53: exact in f64"
)]
pub fn np_linspace(start: f64, stop: f64, num: usize) -> Vec<f64> {
    if num == 0 {
        return Vec::new();
    }
    if num == 1 {
        return vec![start];
    }
    let div = (num - 1) as f64;
    let delta = stop - start;
    let step = delta / div;
    let mut y: Vec<f64> = if step == 0.0 {
        (0..num).map(|i| (i as f64 / div) * delta + start).collect()
    } else {
        (0..num).map(|i| i as f64 * step + start).collect()
    };
    y[num - 1] = stop;
    y
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[expect(
        clippy::float_cmp,
        reason = "a value read back or computed by the same arithmetic must equal its expectation to the bit"
    )]
    fn python_mod_and_round() {
        assert_eq!(
            py_mod(-1.0, 2.0 * std::f64::consts::PI),
            2.0 * std::f64::consts::PI - 1.0
        );
        assert_eq!(py_mod(7.0, 3.0), 1.0);
        assert_eq!(py_mod(-7.0, 3.0), 2.0);
        assert_eq!(py_mod(7.0, -3.0), -2.0);
        assert!(py_mod(-6.0, 3.0).is_sign_positive());
        assert_eq!(py_round(2.5), 2.0);
        assert_eq!(py_round(-0.5), -0.0);
        assert_eq!(py_round(3.5), 4.0);
    }

    #[test]
    #[expect(
        clippy::float_cmp,
        reason = "a value read back or computed by the same arithmetic must equal its expectation to the bit"
    )]
    fn hypot_edges() {
        assert_eq!(py_hypot(3.0, 4.0), 5.0);
        assert_eq!(py_hypot(0.0, -2.0), 2.0);
        assert_eq!(py_hypot(0.0, 0.0), 0.0);
        assert!(py_hypot(f64::NAN, 1.0).is_nan());
        assert_eq!(py_hypot(f64::INFINITY, f64::NAN), f64::INFINITY);
        let t = 5e-324;
        assert_eq!(py_hypot(t, 0.0), t);
        assert_eq!(frexp_exp(1.0), 1);
        assert_eq!(frexp_exp(0.75), 0);
        assert_eq!(frexp_exp(f64::MIN_POSITIVE), -1021);
    }

    #[test]
    #[expect(
        clippy::float_cmp,
        reason = "a value read back or computed by the same arithmetic must equal its expectation to the bit"
    )]
    fn pairwise_matches_small_cases() {
        let a: Vec<f64> = (0..300).map(|i| f64::from(i).sin()).collect();
        let s: f64 = pairwise_sum(&a);
        let plain: f64 = a.iter().sum();
        assert!((s - plain).abs() < 1e-12);
        assert_eq!(pairwise_sum(&[]), 0.0);
        assert_eq!(pairwise_sum(&[1.5]), 1.5);
    }
}
