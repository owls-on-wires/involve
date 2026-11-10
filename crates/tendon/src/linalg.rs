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
//! The pivot rows are chosen as getrf chooses them (the largest magnitude
//! in the column, the first of equals), so the ratio read is the same
//! ratio; the arithmetic of the elimination is not NumPy's to the bit
//! (the reference's is LAPACK's blocked kernel), which RUST-GOAL.md's
//! comparison tolerances cover: two correct solves of one Newton system
//! agree to roundoff, and the step converges to `NEWTON_TOL` either way.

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
pub fn newton_dir(j: &[f64], r: &[f64]) -> Result<(Vec<f64>, How), NoDirection> {
    let n = r.len();
    debug_assert_eq!(j.len(), n * n);
    if n == 0 {
        return Ok((Vec::new(), How::Lu));
    }
    let a = DMatrix::from_row_slice(n, n, j);
    let b = DVector::from_iterator(n, r.iter().map(|v| -v));
    if let Some(x) = lu_solve(&a, &b) {
        return Ok((x, How::Lu));
    }
    least_norm(a, &b).map(|x| (x, How::LeastNorm))
}

/// The LU solve, or None when the factor marks the matrix singular
/// (SINGULAR_PIVOT) or holds anything not finite (`np.all(np.isfinite(lu))`).
fn lu_solve(a: &DMatrix<f64>, b: &DVector<f64>) -> Option<Vec<f64>> {
    let n = a.nrows();
    // getrf: column by column, the row of the largest |a| at or below the
    // diagonal (the first of equals) swapped up, the column below scaled by
    // the pivot, the trailing block updated.
    let mut lu = a.clone();
    let mut perm: Vec<usize> = (0..n).collect();
    for k in 0..n {
        let mut p = k;
        let mut best = lu[(k, k)].abs();
        for i in k + 1..n {
            let v = lu[(i, k)].abs();
            if v > best || (best.is_nan() && !v.is_nan()) {
                best = v;
                p = i;
            }
        }
        if p != k {
            lu.swap_rows(p, k);
            perm.swap(p, k);
        }
        let piv = lu[(k, k)];
        if piv != 0.0 {
            for i in k + 1..n {
                lu[(i, k)] /= piv;
            }
        }
        for i in k + 1..n {
            let l = lu[(i, k)];
            if l != 0.0 {
                for c in k + 1..n {
                    let u = lu[(k, c)];
                    lu[(i, c)] -= l * u;
                }
            }
        }
    }
    if lu.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let (mut dmin, mut dmax) = (f64::INFINITY, 0.0f64);
    for k in 0..n {
        let d = lu[(k, k)].abs();
        dmin = dmin.min(d);
        dmax = dmax.max(d);
    }
    if !(dmin > SINGULAR_PIVOT * dmax) {
        return None;
    }
    // forward (unit lower) and back substitution on the permuted right side
    let mut x: Vec<f64> = perm.iter().map(|&i| b[i]).collect();
    for i in 0..n {
        let mut s = x[i];
        for c in 0..i {
            s -= lu[(i, c)] * x[c];
        }
        x[i] = s;
    }
    for i in (0..n).rev() {
        let mut s = x[i];
        for c in i + 1..n {
            s -= lu[(i, c)] * x[c];
        }
        x[i] = s / lu[(i, i)];
    }
    Some(x)
}

/// `np.linalg.lstsq(A, b, rcond=None)[0]`: the minimum-norm least-squares
/// solution, singular values at or under `eps max(m, n) s_max` dropped.
fn least_norm(a: DMatrix<f64>, b: &DVector<f64>) -> Result<Vec<f64>, NoDirection> {
    if a.iter().any(|v| !v.is_finite()) || b.iter().any(|v| !v.is_finite()) {
        return Err(NoDirection("SVD did not converge (the step's Jacobian is not finite)".into()));
    }
    let n = a.nrows().max(a.ncols());
    let svd = a.svd(true, true);
    let smax = svd.singular_values.iter().cloned().fold(0.0f64, f64::max);
    let cut = f64::EPSILON * n as f64 * smax;
    // SVD::solve keeps the singular values strictly greater than its eps;
    // LAPACK's gelsd zeroes those <= rcond s_max: the same set
    let x = svd.solve(b, cut).map_err(|e| NoDirection(format!("SVD solve failed: {e}")))?;
    Ok(x.iter().cloned().collect())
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
        assert!((dx[0] - 1.0).abs() < 1e-14 && (dx[1] - 1.0).abs() < 1e-14, "{dx:?}");
        let (_, how) = newton_dir(&[1.0, 0.0, 0.0, 1e-14], &[1.0, 1.0]).unwrap();
        assert_eq!(how, How::LeastNorm, "a pivot under SINGULAR_PIVOT x the largest");
        let (_, how) = newton_dir(&[1.0, 0.0, 0.0, 1e-12], &[1.0, 1.0]).unwrap();
        assert_eq!(how, How::Lu);
        assert!(newton_dir(&[f64::NAN, 0.0, 0.0, 1.0], &[1.0, 1.0]).is_err());
    }
}
