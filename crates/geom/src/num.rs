//! Three-vectors and 3 x 3 matrices, with each operation summed in the
//! order the first engine's NumPy summed it, and the few scalar functions
//! whose results differ from Rust's: a compensated hypotenuse, floored
//! modulo, round half to even, and a min / max that keep the first argument
//! unless the second is strictly beyond it.
//!
//! Why the order matters.  When the port was made (0.2.0), every result of
//! the geometry was compared with the first engine's at 1e-12 relative, and
//! the trajectories at 1e-6; the geometry oracle still holds the first as a
//! regression fixture (kept when 1.4.0 pruned the reference set).  Any order
//! of a three-term sum is within an ulp or two of any other, so neither needs
//! this.  But a route's tangent points are a fixed point iterated to
//! `TANGENT_TOL`, a wrap's angle passes through `acos` near 1 when a
//! neighbour sits close to its circle, and a mesh query picks the nearer of
//! two faces sharing an edge by the last bit of their distances: in each, an
//! ulp in an input becomes a much larger difference, or a different face.
//! Summing as NumPy does makes the port bit-identical to the first engine
//! wherever it can be, so what differences remain are the ones the arithmetic
//! cannot avoid.  Measured on NumPy 2.4.0 with OpenBLAS, on the inputs of the
//! first engine's oracle tool (0.2.0):
//!
//! - a 1-D `a @ b` (BLAS `ddot`) and a vector's norm sum in order,
//!   `(a0 b0 + a1 b1) + a2 b2`: [`dot`], [`norm`];
//! - a matrix times a vector, `R @ x` (BLAS `dgemv`, transposed kernel, with
//!   FMA), is `fma(r2, x2, fma(r0, x0, r1 x1))` a row: [`matvec`];
//! - a matrix product `A @ B` (`dgemm`), and a row of points times a matrix,
//!   is `fma(a2, b2, fma(a1, b1, a0 b0))` an element: [`matmul`],
//!   [`rowmat`];
//! - a vector times a matrix, `x @ M` with `M` 3 x n, is NumPy's own loop, in
//!   order: [`vecmat`];
//! - a row-wise `einsum("ij,ij->i", a, b)` (the mesh queries' dot) is
//!   `(a0 b0 + a2 b2) + a1 b1`: [`dot_ein`];
//! - the cross product is the textbook formula, each product rounded on its own:
//!   [`cross`].
//!
//! Elementwise arithmetic (`a + s * b`) rounds each operation, as NumPy's
//! ufuncs do; Rust never fuses a multiply and an add unless told to
//! (`mul_add`), so it is written as the first engine wrote it.  The FMA orders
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

/// The dot product summed even lanes first, `(a0 b0 + a2 b2) + a1 b1`: the
/// order of NumPy's row-wise `einsum("ij,ij->i", a, b)`, the mesh queries' dot.
#[inline]
#[must_use]
pub fn dot_ein(a: V3, b: V3) -> f64 {
    (a[0] * b[0] + a[2] * b[2]) + a[1] * b[1]
}

/// The length of a 3-vector (of one row of a row-wise norm as well): the
/// square root of the in-order sum of squares.
#[inline]
#[must_use]
pub fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}

/// The cross product `a x b`, the textbook formula, each product rounded on its own.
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
    let mut out = Vec::new();
    vecmat_into(x, m, &mut out);
    out
}

/// [`vecmat`] written into `out` (cleared first): the same sums, in
/// storage the caller keeps (1.26.0, a drum's `dpsi` row).
pub fn vecmat_into(x: V3, m: [&[f64]; 3], out: &mut Vec<f64>) {
    out.clear();
    out.reserve_exact(m[0].len());
    out.extend((0..m[0].len()).map(|c| (x[0] * m[0][c] + x[1] * m[1][c]) + x[2] * m[2][c]));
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

/// The smaller of two: `a` unless `b < a` (so a tie is `a`, a NaN `b` never
/// wins, and a NaN `a` always does).
#[inline]
#[must_use]
pub fn py_min(a: f64, b: f64) -> f64 {
    if b < a { b } else { a }
}

/// The larger of two: `a` unless `b > a`.
#[inline]
#[must_use]
pub fn py_max(a: f64, b: f64) -> f64 {
    if b > a { b } else { a }
}

/// The larger of two, NaN if either is NaN.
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

/// Floored modulo: the remainder takes the divisor's sign (`fmod`, then
/// moved into the divisor's range; a zero takes the divisor's sign).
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

/// Round half to even: to the nearest integer, a tie to the even one
/// (returned as a float, exact at these sizes).
#[inline]
#[must_use]
pub fn py_round(x: f64) -> f64 {
    x.round_ties_even()
}

/// `x` rounded to 15 decimals: multiplied by 10^15, rounded to the nearest
/// (a tie to even) and divided back.
#[inline]
#[must_use]
pub fn np_round15(x: f64) -> f64 {
    (x * 1e15).round_ties_even() / 1e15
}

/// The hypotenuse `sqrt(x^2 + y^2)` by the first engine's method (`vector_norm`
/// in its runtime's `mathmodule.c`, 3.11): scaled to the binade of the larger,
/// the squares split exactly (Dekker, with the 2^27 + 1 splitter) and summed
/// with compensation, then one Newton correction of the square root.  It is
/// correctly rounded in nearly every case and differs from the C library's
/// `hypot` in the last bit in about 1 case in 6, so the port keeps this
/// method (tested on 200 000 random pairs against the first engine's when it
/// was written).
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
        // subnormals: scaled up into the normals first, as the method does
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

/// Pairwise summation, in NumPy's order (its `add.reduce` of a float64 array):
/// blocks of up to 128 summed with eight accumulators, larger arrays split in
/// two at a multiple of eight.
#[must_use]
pub fn pairwise_sum(a: &[f64]) -> f64 {
    let n = a.len();
    if n < 8 {
        // from +0.0, so a sum of -0.0s is +0.0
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

/// `num` evenly spaced values from `start` to `stop`, endpoint included, as
/// NumPy 2.x's linspace computes them: `i * step + start` with
/// `step = (stop - start) / (num - 1)` (`i * delta / div`, in that order, when
/// the step underflows to 0), the last element set to `stop`.  One element is
/// `[start]`; none is empty.
#[must_use]
#[expect(
    clippy::similar_names,
    reason = "the formula's own names (start, step, stop)"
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

// The rotations of a ball's and a free body's turn (1.19.0): the rotation vector's exponential
// and logarithm and the left Jacobian of the exponential.  The quaternion is the arithmetic's
// carrier inside these alone; a coordinate is the rotation vector, so a body's q is as long as
// its v.

/// The rotation vector's unit quaternion (x, y, z, w): `(phi sin(th / 2) / th, cos(th / 2))`,
/// th = |phi| (1.19.0).  `sin(th / 2) / th` is accurate to an ulp or two at every th > 0
/// (nothing cancels); th = 0 is its limit, the identity.
#[must_use]
pub fn exp_quat(phi: V3) -> [f64; 4] {
    let th = norm(phi);
    if th == 0.0 {
        return [0.0, 0.0, 0.0, 1.0];
    }
    let s = (0.5 * th).sin() / th;
    [phi[0] * s, phi[1] * s, phi[2] * s, (0.5 * th).cos()]
}

/// `exp(phi)`: the rotation by |phi| about `phi / |phi|` (1.19.0), the identity at zero;
/// `I + (sin th / th) [phi]x + ((1 - cos th) / th^2) [phi]x^2`, computed through
/// [`exp_quat`] and the pose's quaternion matrix.
#[must_use]
pub fn exp(phi: V3) -> M3 {
    crate::pose::quat_mat(exp_quat(phi))
}

/// The rotation vector of the unit quaternion (x, y, z, w) (1.19.0): its sign taken with
/// w >= 0, then `2 atan2(|v|, w) v / |v|`, so `|phi| <= pi`; at w = 0 the branch is |phi| = pi
/// with v's sign.  Zero at v = 0.
#[must_use]
pub fn log_quat(u: [f64; 4]) -> V3 {
    let u = if u[3] < 0.0 {
        [-u[0], -u[1], -u[2], -u[3]]
    } else {
        u
    };
    let v = [u[0], u[1], u[2]];
    let n = norm(v);
    if n == 0.0 {
        return [0.0; 3];
    }
    scale(2.0 * n.atan2(u[3]) / n, v)
}

/// The unit quaternion (x, y, z, w) of the rotation matrix r (1.19.0), by Shepperd's choice:
/// the largest of the trace and the three diagonal elements decides which component is taken
/// from a square root, so the root is never of a small number and the other three come from
/// the off-diagonal sums divided by it.
#[must_use]
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (a quaternion's components as its formulas name them)"
)]
pub fn mat_quat(r: &M3) -> [f64; 4] {
    let tr = r[0][0] + r[1][1] + r[2][2];
    let q = if tr >= r[0][0] && tr >= r[1][1] && tr >= r[2][2] {
        let w = 0.5 * (1.0 + tr).sqrt();
        let f = 0.25 / w;
        [
            (r[2][1] - r[1][2]) * f,
            (r[0][2] - r[2][0]) * f,
            (r[1][0] - r[0][1]) * f,
            w,
        ]
    } else if r[0][0] >= r[1][1] && r[0][0] >= r[2][2] {
        let x = 0.5 * (1.0 + r[0][0] - r[1][1] - r[2][2]).sqrt();
        let f = 0.25 / x;
        [
            x,
            (r[0][1] + r[1][0]) * f,
            (r[0][2] + r[2][0]) * f,
            (r[2][1] - r[1][2]) * f,
        ]
    } else if r[1][1] >= r[2][2] {
        let y = 0.5 * (1.0 - r[0][0] + r[1][1] - r[2][2]).sqrt();
        let f = 0.25 / y;
        [
            (r[0][1] + r[1][0]) * f,
            y,
            (r[1][2] + r[2][1]) * f,
            (r[0][2] - r[2][0]) * f,
        ]
    } else {
        let z = 0.5 * (1.0 - r[0][0] - r[1][1] + r[2][2]).sqrt();
        let f = 0.25 / z;
        [
            (r[0][2] + r[2][0]) * f,
            (r[1][2] + r[2][1]) * f,
            z,
            (r[1][0] - r[0][1]) * f,
        ]
    };
    let [x, y, z, w] = q;
    let n = (x * x + y * y + z * z + w * w).sqrt();
    [x / n, y / n, z / n, w / n]
}

/// `log(r)`: the rotation vector of the rotation matrix r, `|phi| <= pi` (1.19.0):
/// [`log_quat`] of [`mat_quat`].  `log(exp(phi)) = phi` for |phi| < pi.
#[must_use]
pub fn log(r: &M3) -> V3 {
    log_quat(mat_quat(r))
}

/// The cross-product matrix `[a]x`, `[a]x b = a x b`.
#[must_use]
pub fn skew(a: V3) -> M3 {
    [[0.0, -a[2], a[1]], [a[2], 0.0, -a[0]], [-a[1], a[0], 0.0]]
}

/// Below this angle (rad) `(th - sin th) / th^3` is summed as its Taylor series (1.19.0):
/// the direct formula's subtraction loses `~ 6 eps / th^2` of its value relative, a few ulps
/// from here up, and the series' terms fall by at least `th^2 / 20` each below it.
pub const JL_SERIES_BELOW: f64 = 1.0;

/// `(th - sin th) / th^3`: `sum_k (-1)^k th^(2k) / (2k + 3)!` below [`JL_SERIES_BELOW`],
/// summed until a term is under an ulp of the sum, the direct formula above.
fn jl_b(th: f64) -> f64 {
    if th >= JL_SERIES_BELOW {
        return (th - th.sin()) / (th * th * th);
    }
    let t2 = th * th;
    let mut term: f64 = 1.0 / 6.0;
    let mut sum = term;
    let mut k: f64 = 3.0;
    while term.abs() > f64::EPSILON * sum.abs() {
        // the next term: the last times -th^2 / ((k + 1)(k + 2)), k the last term's factorial
        // index (3, 5, 7, ...)
        term *= -t2 / ((k + 1.0) * (k + 2.0));
        k += 2.0;
        sum += term;
    }
    sum
}

/// `J_l(phi)`, the left Jacobian of the exponential (1.19.0):
/// `I + ((1 - cos th) / th^2) [phi]x + ((th - sin th) / th^3) [phi]x^2`, so that
/// `exp(phi + d) = exp(J_l(phi) d) exp(phi) + O(d^2)`: a ball's turn moved by d in its
/// rotation vector turns the body by `J_l d` in the world.  `(1 - cos th) / th^2` is written `2 (sin(th / 2) / th)^2`, which cancels at no th; it
/// is 1/2 at th = 0.
#[must_use]
pub fn jl(phi: V3) -> M3 {
    let th = norm(phi);
    let a = if th == 0.0 {
        0.5
    } else {
        let s = (0.5 * th).sin() / th;
        2.0 * s * s
    };
    let b = jl_b(th);
    let k = skew(phi);
    let kk = matmul(&k, &k);
    let mut out = [[0.0; 3]; 3];
    for r in 0..3 {
        for c in 0..3 {
            out[r][c] = (EYE[r][c] + a * k[r][c]) + b * kk[r][c];
        }
    }
    out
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
    /// The directions the rotation tests turn about: the axes, a diagonal and an
    /// off-axis one, each made unit.
    fn dirs() -> Vec<V3> {
        [
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [1.0, 1.0, 1.0],
            [0.3, -0.4, 0.86],
            [-0.9, 0.2, -0.1],
        ]
        .iter()
        .map(|&d| div(d, norm(d)))
        .collect()
    }

    /// The angles: eighths of pi below pi, the series' boundary either side, a tiny one and
    /// pi less 2^-20 of it (the branch's neighbourhood).
    fn angles() -> Vec<f64> {
        let pi = std::f64::consts::PI;
        let mut a: Vec<f64> = (0..8).map(|k| pi * f64::from(k) / 8.0).collect();
        a.extend([
            JL_SERIES_BELOW * (1.0 - f64::EPSILON),
            JL_SERIES_BELOW,
            1e-9,
            pi * (1.0 - 2f64.powi(-20)),
        ]);
        a
    }

    /// 1.19.0: `log(exp(v)) = v` for |v| < pi, and `exp` is the pose's `rot` about the
    /// same axis by the same angle.
    #[test]
    fn log_undoes_exp_below_pi() {
        for d in dirs() {
            for th in angles() {
                let v = scale(th, d);
                let r = exp(v);
                let back = log(&r);
                let err = norm(sub(back, v));
                assert!(
                    err <= 1e-13 * th + 1e-15,
                    "{v:?}: log gave {back:?}, {err:e} off"
                );
                let want = crate::pose::rot(d, th);
                for i in 0..3 {
                    for j in 0..3 {
                        assert!((r[i][j] - want[i][j]).abs() < 1e-15, "{v:?} [{i}][{j}]");
                    }
                }
                // the quaternion's own round trip
                let qb = log_quat(exp_quat(v));
                assert!(norm(sub(qb, v)) <= 1e-13 * th + 1e-15);
            }
        }
        // the branch at pi: the angle pi about the axis either way, |phi| = pi
        let pi = std::f64::consts::PI;
        let at = log(&exp([0.0, 0.0, pi]));
        assert!((norm(at) - pi).abs() < 1e-15 && at[0] == 0.0 && at[1] == 0.0);
        assert!(log(&EYE).iter().all(|c| c.to_bits() == 0));
    }

    /// 1.19.0: `J_l(phi) d` is the world turn of a change d in the rotation vector:
    /// `(exp(phi + e d) - exp(phi - e d)) exp(phi)^T / (2 e)` is the cross-product matrix of
    /// `J_l(phi) d`, column by column, at every derived angle; and the series and the direct
    /// formula of its second coefficient agree across their boundary.
    #[test]
    fn jl_is_exps_left_derivative() {
        let e = 1e-6;
        for d0 in dirs() {
            for th in angles() {
                let phi = scale(th, d0);
                let j = jl(phi);
                let rt = transpose(&exp(phi));
                for k in 0..3 {
                    let mut up = phi;
                    let mut down = phi;
                    up[k] += e;
                    down[k] -= e;
                    let (ru, rd) = (exp(up), exp(down));
                    let mut dr = [[0.0; 3]; 3];
                    for r in 0..3 {
                        for c in 0..3 {
                            dr[r][c] = (ru[r][c] - rd[r][c]) / (2.0 * e);
                        }
                    }
                    let w = matmul(&dr, &rt);
                    // the skew part's vector: (w21, w02, w10)
                    let got = [w[2][1], w[0][2], w[1][0]];
                    let want = [j[0][k], j[1][k], j[2][k]];
                    assert!(
                        norm(sub(got, want)) < 1e-8,
                        "phi {phi:?} column {k}: {got:?} against J_l's {want:?}"
                    );
                    // and it is skew: the difference of a rotation times its transpose
                    assert!((w[0][0]).abs() < 1e-8 && (w[0][1] + w[1][0]).abs() < 1e-8);
                }
            }
        }
        let below = jl_b(JL_SERIES_BELOW * (1.0 - f64::EPSILON));
        let at = jl_b(JL_SERIES_BELOW);
        assert!((below - at).abs() < 8.0 * f64::EPSILON * at, "{below} {at}");
        assert!((jl_b(0.0) - 1.0 / 6.0).abs() < f64::EPSILON);
    }
}
