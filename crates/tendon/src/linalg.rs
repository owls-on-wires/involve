//! The Newton direction of a step: `tendon._newton_dir`.
//!
//! The step's Jacobian is small and dense (a few dozen unknowns on mk2), so
//! it is factored whole: LU with partial pivoting, as SciPy's `lu_factor`
//! (LAPACK `getrf`) does it, and the solve `-J^-1 R`.  When the factor
//! shows the Jacobian singular - a pivot under `SINGULAR_PIVOT` times the
//! largest, or anything not finite - the direction is the least-norm one,
//! as `np.linalg.lstsq(J, -R, rcond=None)` gives it (an SVD; singular
//! values under `eps max(m, n)` times the largest taken as zero).  Why
//! (rung 5.2, attempt 3; `consts::SINGULAR_PIVOT`): a seated stop and a
//! stuck slide friction on the same coordinate are a statically
//! indeterminate pair, and the plain solve's arbitrary split of the load
//! between them was of order 1e7 N; the least-norm direction keeps the
//! split where the predictor left it.
//!
//! The LU is SciPy's to the bit ([`crate::openblas`], rung R.6): the same
//! pivots, the same factor, the same solution, so the pivot ratio read is
//! the same ratio and the direction the same direction.  Before R.6 it was
//! the textbook elimination, equal to roundoff only; on mk2's steps, which
//! run close to `NEWTON_MAX`, that roundoff decided whether a step was
//! halved (rung R.4's record).  The least-norm solve is nalgebra's SVD,
//! not LAPACK's `gelsd`: it agrees with NumPy's to roundoff only, and a
//! run that takes it can leave the reference's path (the design record,
//! R.6).

use crate::openblas;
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
    // the column-major copy getrf factors in place (LAPACK's order), made straight from the
    // row-major J (rung R.8: it went through a DMatrix and a second copy); the DMatrix is made
    // only for the least-norm solve, from J itself, as before
    let mut lu = vec![0.0f64; n * n];
    for (r_, row) in j.chunks_exact(n).enumerate() {
        for (c, &v) in row.iter().enumerate() {
            lu[r_ + c * n] = v;
        }
    }
    let b: Vec<f64> = r.iter().map(|v| -v).collect();
    if let Some(x) = lu_solve(lu, &b) {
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
/// (`SINGULAR_PIVOT`) or holds anything not finite (`np.all(np.isfinite(lu))`).
/// The factor and the solve are `openblas::getrf` / `getrs`: SciPy's own
/// arithmetic, to the bit (rung R.6), so the pivot ratio read and the
/// direction returned are the reference's.
#[expect(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "a negated comparison fails NaN too, as the Python rule (not x > y) does"
)]
fn lu_solve(mut lu: Vec<f64>, b: &[f64]) -> Option<Vec<f64>> {
    let n = b.len();
    let mut ipiv = vec![0usize; n];
    openblas::getrf(&mut lu, n, &mut ipiv);
    if lu.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let (mut dmin, mut dmax) = (f64::INFINITY, 0.0f64);
    for k in 0..n {
        let d = lu[k + k * n].abs();
        dmin = dmin.min(d);
        dmax = dmax.max(d);
    }
    if !(dmin > SINGULAR_PIVOT * dmax) {
        return None;
    }
    let mut x: Vec<f64> = b.to_vec();
    openblas::getrs(&lu, n, &ipiv, &mut x);
    Some(x)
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
