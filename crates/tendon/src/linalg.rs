//! The Newton direction of a step: `tendon._newton_dir`, and the step's
//! dense products and dots.
//!
//! The step's Jacobian is small and dense (a few dozen unknowns on mk2), so
//! it is factored whole: LU with partial pivoting, and the solve `-J^-1 R`.
//! When the factor shows the Jacobian singular - a pivot under
//! `SINGULAR_PIVOT` times the largest, or anything not finite - the
//! direction is the least-norm one, as `np.linalg.lstsq(J, -R, rcond=None)`
//! gives it (an SVD; singular values under `eps max(m, n)` times the largest
//! taken as zero).  Why (rung 5.2, attempt 3; `consts::SINGULAR_PIVOT`): a
//! seated stop and a stuck slide friction on the same coordinate are a
//! statically indeterminate pair, and the plain solve's arbitrary split of
//! the load between them was of order 1e7 N; the least-norm direction keeps
//! the split where the predictor left it.
//!
//! **Involve's own arithmetic** (rung C.2, goal-v1.4.0 item 2).  The factor
//! is the textbook right-looking elimination with partial pivoting (rung
//! R.3's, `lu_solve`), the products `Gh^T W` and the dots plain loops
//! summed in one stated order ([`sub_tn_product`], [`inner`]), with no
//! `mul_add`: each operation is whatever the compiler emits for it under
//! the x86-64-v3 ruling (`.cargo/config.toml`), as for the rest of the
//! binary, and Rust never contracts or reorders floating point on its own.
//! From rung R.6 to C.2 they were OpenBLAS 0.3.29's Haswell kernels
//! emulated operation for operation (`openblas.rs`, held by
//! `lu_oracle.rs` against `reference/oracles/lu`), so that a Newton
//! direction's last bit was SciPy's and mk2's level 5 runs followed the
//! Python engine step for step: on mk2's steps, which run close to
//! `NEWTON_MAX`, that bit decided whether a step converged or was halved
//! (rung R.4's record).  Since v1.4 the binary's own previous output is the
//! standard, not the Python engine's, and a dependency's version (or a
//! library's kernel) must never move a golden byte (goal-v1.4.0, rule 5),
//! so the arithmetic that decides a step is this module's.  nalgebra's SVD
//! stays for the least-norm solve (pinned in `Cargo.toml`): it agrees with
//! NumPy's `gelsd` to roundoff only, as it always did.

/// The floor's factor, re-exported for the run's notes (summary.md names it).
pub use involve_geom::consts::FLOOR_ULPS;
use involve_geom::consts::SINGULAR_PIVOT;
use nalgebra::{DMatrix, DVector};

/// Why there is no direction: the least-norm solve did not converge (the
/// Jacobian not finite), as `np.linalg.lstsq`'s `LinAlgError("SVD did not
/// converge")`, which the Python lets stop the run.
#[derive(Clone, Debug, PartialEq)]
pub struct NoDirection(pub String);

/// How a direction was found (for the run's record).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// By the LU factor.
    Lu,
    /// By the least-norm (SVD) solve: the Jacobian singular.
    LeastNorm,
}

/// `-J^-1 R` for the n x n row-major Jacobian `j` and residual `r`, by LU,
/// or the least-norm solution of `J dx = -R` when a pivot is under
/// `SINGULAR_PIVOT` times the largest (`_newton_dir`).
///
/// # Errors
///
/// No direction: the LU marks `j` singular and the least-norm solve fails
/// (a Jacobian or residual not finite, or the SVD not converging).
pub fn newton_dir(j: &[f64], r: &[f64]) -> Result<(Vec<f64>, How), NoDirection> {
    let n = r.len();
    debug_assert_eq!(j.len(), n * n);
    if n == 0 {
        return Ok((Vec::new(), How::Lu));
    }
    // the row-major copy the factor works in place; the DMatrix is made only for the least-norm
    // solve, from J itself
    let b: Vec<f64> = r.iter().map(|v| -v).collect();
    if let Some(x) = lu_solve(j.to_vec(), &b) {
        return Ok((x, How::Lu));
    }
    least_norm(DMatrix::from_row_slice(n, n, j), &DVector::from_vec(b)).map(|x| (x, How::LeastNorm))
}

/// Whether Newton's residual `r` is at float64's floor at `x` for the
/// row-major Jacobian `j` (rung M.4a; the positions' part, M.4b): every
/// row's residual no larger than `FLOOR_ULPS x (sum_k |J_ik| ulp(x_k) +
/// fixed_i)`, a few times the most that one representable double of each
/// quantity the row depends on could change it.  The first term is the
/// unknowns' reach (moving each by one double); `fixed` is the reach of
/// what the step holds fixed but computes in float64 all the same, the
/// solver's [`crate::solver`] measure of the body positions (a cord's
/// length is a difference of world points, so it resolves no finer than
/// one double of their coordinates: 1.1e-13 m at 900 m, which times a
/// cord's 2.4e8 N/m is 2.7e-5 N, where the unknowns' reach alone was
/// 1.8e-12 N; M.4a's verifier's scene moved 900 m stopped there).  The
/// factor is the rounding of the row's own arithmetic on top (a cord's
/// strain `l / L0 - 1` resolves to ulp(1), which times `EA (1 + beta /
/// h)` is itself about one reach: the counterweight's node read 1.54e-8 N
/// on the nearest double against a reach of 1.32e-8).
///
/// What this proves: the residual is at float64's resolution, within
/// `FLOOR_ULPS` times one double's reach of every quantity it depends on.
/// It does not prove that no double nearer the root exists.  False when
/// anything is not finite, or a shape does not fit.
#[must_use]
pub fn at_float_floor(j: &[f64], r: &[f64], x: &[f64], fixed: &[f64]) -> bool {
    let n = r.len();
    if j.len() != n * n
        || x.len() != n
        || fixed.len() != n
        || !x
            .iter()
            .chain(r)
            .chain(j)
            .chain(fixed)
            .all(|v| v.is_finite())
    {
        return false;
    }
    let ulp: Vec<f64> = x.iter().map(|&v| ulp(v)).collect();
    j.chunks_exact(n)
        .zip(r)
        .zip(fixed)
        .all(|((row, &ri), &fi)| {
            let reach: f64 = row.iter().zip(&ulp).map(|(a, u)| a.abs() * u).sum();
            ri.abs() <= FLOOR_ULPS * (reach + fi)
        })
}

/// How far Newton's residual `r` is from float64's floor (telemetry's, rung
/// C.2): the largest over the rows of `|r_i| / (FLOOR_ULPS (sum_k |J_ik|
/// ulp(x_k) + fixed_i))`, the measure [`at_float_floor`] holds to one, with
/// its row, and that row's floor itself (N).  None where a shape does not
/// fit or nothing is finite.
#[must_use]
pub fn floor_ratio(j: &[f64], r: &[f64], x: &[f64], fixed: &[f64]) -> Option<(f64, usize, f64)> {
    let n = r.len();
    if j.len() != n * n || x.len() != n || fixed.len() != n {
        return None;
    }
    let ulp: Vec<f64> = x.iter().map(|&v| ulp(v)).collect();
    let mut worst: Option<(f64, usize, f64)> = None;
    for (i, ((row, &ri), &fi)) in j.chunks_exact(n).zip(r).zip(fixed).enumerate() {
        let reach: f64 = row.iter().zip(&ulp).map(|(a, u)| a.abs() * u).sum();
        let floor = FLOOR_ULPS * (reach + fi);
        let ratio = ri.abs() / floor;
        if ratio.is_finite() && worst.is_none_or(|w| ratio > w.0) {
            worst = Some((ratio, i, floor));
        }
    }
    worst
}

/// The distance from `v` to the next double away from zero (its unit in
/// the last place; the smallest subnormal at 0), finite for every finite
/// `v` (at `f64::MAX` the next double is infinite, so `|v| x EPSILON`
/// bounds it).
#[must_use]
pub fn ulp(v: f64) -> f64 {
    let a = v.abs();
    (f64::from_bits(a.to_bits() + 1) - a)
        .min(a * f64::EPSILON)
        .max(f64::from_bits(1))
}

/// The LU solve, or None when the factor marks the matrix singular
/// (`SINGULAR_PIVOT`) or holds anything not finite.  `a` is the n x n
/// row-major Jacobian, factored in place.
///
/// The factor is the textbook right-looking elimination with partial
/// pivoting (rung C.2; R.3's, before R.6 replaced it with OpenBLAS's
/// recursive `getrf`): for each column k the row of the largest |a| at or
/// below the diagonal (the first of equal ones) is swapped up whole, each
/// row below takes its multiplier `l = a[i][k] / a[k][k]` (a division, as
/// the textbook writes it) and subtracts `l` times row k from its trailing
/// part, column by column in increasing order.  A row whose multiplier is
/// exactly zero is skipped: its trailing part would subtract zeros (the
/// cords' Jacobian is mostly zeros, a node row touching only its own
/// cable's columns).  The solve: the right side permuted as the rows were,
/// forward substitution through the unit lower factor, back substitution
/// through the upper, each row's sum taken in increasing column order.  No
/// `mul_add`: the arithmetic is whatever the compiler emits for `a - l * u`
/// (Rust never contracts it to a fused multiply-add on its own).
///
/// The pivot ratio read, `min |U[k][k]| / max |U[k][k]|` over the diagonal, is the
/// same quantity as on OpenBLAS's factor: partial pivoting with the same
/// rule picks the same pivot rows in exact arithmetic (the blocked and
/// recursive orders of `getrf` only reorder the same updates), so U's
/// diagonal holds the same pivots, each equal to roundoff, and the ratio
/// against `SINGULAR_PIVOT` means what it meant.
#[expect(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "a negated comparison fails NaN too, as the Python rule (not x > y) does"
)]
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (A, b, n, the pivot row p, the solution x)"
)]
fn lu_solve(mut a: Vec<f64>, b: &[f64]) -> Option<Vec<f64>> {
    let n = b.len();
    debug_assert_eq!(a.len(), n * n);
    let mut perm: Vec<usize> = (0..n).collect();
    for k in 0..n {
        let mut p = k;
        let mut best = a[k * n + k].abs();
        for i in k + 1..n {
            let v = a[i * n + k].abs();
            if v > best {
                best = v;
                p = i;
            }
        }
        if p != k {
            for c in 0..n {
                a.swap(k * n + c, p * n + c);
            }
            perm.swap(k, p);
        }
        let piv = a[k * n + k];
        if piv == 0.0 {
            continue;
        }
        let (top, below) = a.split_at_mut((k + 1) * n);
        let urow = &top[k * n + k + 1..k * n + n];
        for row in below.chunks_exact_mut(n) {
            let l = row[k] / piv;
            row[k] = l;
            if l == 0.0 {
                continue;
            }
            for (x, u) in row[k + 1..].iter_mut().zip(urow) {
                *x -= l * u;
            }
        }
    }
    if a.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let (mut dmin, mut dmax) = (f64::INFINITY, 0.0f64);
    for k in 0..n {
        let d = a[k * n + k].abs();
        dmin = dmin.min(d);
        dmax = dmax.max(d);
    }
    if !(dmin > SINGULAR_PIVOT * dmax) {
        return None;
    }
    let mut x: Vec<f64> = perm.iter().map(|&i| b[i]).collect();
    for i in 0..n {
        let row = &a[i * n..i * n + i];
        let mut s = x[i];
        for (l, xc) in row.iter().zip(&x[..i]) {
            s -= l * xc;
        }
        x[i] = s;
    }
    for i in (0..n).rev() {
        let row = &a[i * n + i + 1..(i + 1) * n];
        let mut s = x[i];
        for (u, xc) in row.iter().zip(&x[i + 1..]) {
            s -= u * xc;
        }
        x[i] = s / a[i * n + i];
    }
    Some(x)
}

/// `x . y`, summed from 0 in increasing index order (rung C.2: Newton's
/// merit `R . R` and the energy accounts' work; before C.2 NumPy's `ddot`
/// as OpenBLAS sums it).
#[must_use]
pub fn inner(x: &[f64], y: &[f64]) -> f64 {
    debug_assert_eq!(x.len(), y.len());
    let mut s = 0.0;
    for (a, b) in x.iter().zip(y) {
        s += a * b;
    }
    s
}

/// `C -= A^T B` on the columns `cols` of the m x n row-major `c`, for the k x
/// m matrix `a(t, row)` and the k x n `b(t, col)` (rung C.2: the step's `Kqq
/// -= Gh^T (kk Gh)` and `Kqs -= Gh^T dP/ds`; before C.2 OpenBLAS's `dgemm`
/// and `dgemv` kernels).  Each element's product is summed from 0 over t in
/// increasing order, then subtracted.  Only `cols` is touched: a caller whose
/// B is exactly zero elsewhere and whose A is finite skips products that
/// would subtract a zero (rung R.8: a node's cable's own columns of `Kqs`);
/// `0..n` is the whole product.
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the product it computes (C, A, B and their sizes k, m, n)"
)]
pub fn sub_tn_product(
    c: &mut [f64],
    k: usize,
    m: usize,
    n: usize,
    cols: std::ops::Range<usize>,
    a: impl Fn(usize, usize) -> f64,
    b: impl Fn(usize, usize) -> f64,
) {
    debug_assert_eq!(c.len(), m * n);
    debug_assert!(cols.end <= n);
    for row in 0..m {
        for col in cols.clone() {
            let mut s = 0.0;
            for t in 0..k {
                s += a(t, row) * b(t, col);
            }
            c[row * n + col] -= s;
        }
    }
}

/// `np.linalg.lstsq(A, b, rcond=None)[0]`: the minimum-norm least-squares
/// solution, singular values at or under `eps max(m, n) s_max` dropped.
#[expect(
    clippy::cast_precision_loss,
    reason = "counts, indices and whole turns far below 2^53: exact in f64"
)]
fn least_norm(a: DMatrix<f64>, b: &DVector<f64>) -> Result<Vec<f64>, NoDirection> {
    if a.iter().any(|v| !v.is_finite()) || b.iter().any(|v| !v.is_finite()) {
        return Err(NoDirection(
            "SVD did not converge (the step's Jacobian is not finite)".into(),
        ));
    }
    let n = a.nrows().max(a.ncols());
    let svd = a.svd(true, true);
    let smax = svd.singular_values.iter().copied().fold(0.0f64, f64::max);
    let cut = f64::EPSILON * n as f64 * smax;
    // SVD::solve keeps the singular values strictly greater than its eps;
    // LAPACK's gelsd zeroes those <= rcond s_max: the same set
    let x = svd
        .solve(b, cut)
        .map_err(|e| NoDirection(format!("SVD solve failed: {e}")))?;
    Ok(x.iter().copied().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regular_system_by_lu() {
        let j = [4.0, 1.0, 0.0, 1.0, 3.0, 1.0, 0.0, 1.0, 2.0];
        let r = [1.0, 2.0, 3.0];
        let (dx, how) = newton_dir(&j, &r).unwrap();
        assert_eq!(how, How::Lu);
        for i in 0..3 {
            let s: f64 = (0..3).map(|c| j[i * 3 + c] * dx[c]).sum();
            assert!((s + r[i]).abs() < 1e-14, "{s}");
        }
    }

    #[test]
    fn indeterminate_pair_takes_the_least_norm_step() {
        // two unknowns with one equation twice (a stop and a stuck friction on
        // one coordinate): rank 1; the least-norm solution splits evenly
        let j = [1.0, 1.0, 1.0, 1.0];
        let r = [-2.0, -2.0];
        let (dx, how) = newton_dir(&j, &r).unwrap();
        assert_eq!(how, How::LeastNorm);
        assert!(
            (dx[0] - 1.0).abs() < 1e-14 && (dx[1] - 1.0).abs() < 1e-14,
            "{dx:?}"
        );
        let (_, how) = newton_dir(&[1.0, 0.0, 0.0, 1e-14], &[1.0, 1.0]).unwrap();
        assert_eq!(
            how,
            How::LeastNorm,
            "a pivot under SINGULAR_PIVOT x the largest"
        );
        let (_, how) = newton_dir(&[1.0, 0.0, 0.0, 1e-12], &[1.0, 1.0]).unwrap();
        assert_eq!(how, How::Lu);
        assert!(newton_dir(&[f64::NAN, 0.0, 0.0, 1.0], &[1.0, 1.0]).is_err());
    }

    #[test]
    fn a_residual_within_one_double_of_its_root_is_at_the_floor() {
        // the counterweight's node (rung M.4a): a stiffness of 2.38e8 N/m on s = 0.3228 m,
        // whose ulp is 5.55e-17 m: one double moves the row 1.32e-8 N; it stood at 1.54e-8
        let (k, s) = (2.379_136_098_867_694e8, 0.322_831_660_842_085_87);
        assert!((ulp(s) - 2f64.powi(-54)).abs() == 0.0, "{}", ulp(s));
        let reach = k * ulp(s);
        assert!(at_float_floor(&[k], &[1.54e-8], &[s], &[0.0]));
        assert!(at_float_floor(&[k], &[FLOOR_ULPS * reach], &[s], &[0.0]));
        assert!(!at_float_floor(
            &[k],
            &[FLOOR_ULPS * reach * 1.001],
            &[s],
            &[0.0]
        ));
        // every row must be at its floor; a row of a far smaller stiffness is not
        let j = [k, 0.0, 0.0, 1.0];
        assert!(at_float_floor(&j, &[1e-8, 1e-17], &[s, 1.0], &[0.0, 0.0]));
        assert!(!at_float_floor(&j, &[1e-8, 1e-12], &[s, 1.0], &[0.0, 0.0]));
        // a fixed quantity's reach counts with the unknowns' (rung M.4b): the same cord with its
        // ends 900 m out resolves its length to ulp(900 m), so the row's floor is k ulp(900)
        let far = k * ulp(900.0);
        assert!(!at_float_floor(&[k], &[0.5 * far], &[s], &[0.0]));
        assert!(at_float_floor(&[k], &[0.5 * far], &[s], &[far]));
        assert!(!at_float_floor(
            &[k],
            &[FLOOR_ULPS * (reach + far) * 1.001],
            &[s],
            &[far]
        ));
        // not finite, or shapes that do not fit: never at the floor
        assert!(!at_float_floor(&[f64::NAN], &[0.0], &[s], &[0.0]));
        assert!(!at_float_floor(&[k], &[f64::INFINITY], &[s], &[0.0]));
        assert!(!at_float_floor(&[k], &[0.0], &[s], &[f64::NAN]));
        assert!(!at_float_floor(&[k, 0.0], &[0.0], &[s], &[0.0]));
        assert!(!at_float_floor(&[k], &[0.0], &[s], &[]));
        // ulp at its ends: the smallest subnormal at 0, finite at f64::MAX
        assert!(ulp(0.0) > 0.0 && ulp(f64::MAX).is_finite());
        assert!((ulp(1.0) - f64::EPSILON).abs() == 0.0);
    }
}
