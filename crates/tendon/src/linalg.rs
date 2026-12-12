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
//! (found at rung R.4, 0.2.0; the 0.2.0 section's R.6 line says the dense
//! algebra was made the reference's own).  Since v1.4 the binary's own previous output is the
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

/// Row i's own floor, `FLOOR_ULPS (sum_k |J_ik| ulp(x_k) + fixed_i)` (N, or
/// the row's unit), the measure [`at_float_floor`] holds `|r_i|` to (rung
/// AJ.1: the stop's message gives the worst row's residual over it).  None
/// where a shape does not fit or i is not a row.
#[must_use]
pub fn row_floor(j: &[f64], x: &[f64], fixed: &[f64], i: usize) -> Option<f64> {
    let n = x.len();
    if j.len() != n * n || fixed.len() != n || i >= n {
        return None;
    }
    let row = &j[i * n..(i + 1) * n];
    let reach: f64 = row.iter().zip(x).map(|(a, &v)| a.abs() * ulp(v)).sum();
    Some(FLOOR_ULPS * (reach + fixed[i]))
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
    let perm = lu_factor(&mut a, n);
    if a.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let (dmin, dmax) = pivots(&a, n);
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

/// The smallest and the largest |U[k][k]| on the factored `a`'s diagonal
/// (n x n, row-major, as [`lu_factor`] leaves it): the pivot ratio's two
/// ends, which [`lu_solve`] compares against `SINGULAR_PIVOT`.
fn pivots(a: &[f64], n: usize) -> (f64, f64) {
    let (mut dmin, mut dmax) = (f64::INFINITY, 0.0f64);
    for k in 0..n {
        let d = a[k * n + k].abs();
        dmin = dmin.min(d);
        dmax = dmax.max(d);
    }
    (dmin, dmax)
}

/// The pivot ratio `min |U[k][k]| / max |U[k][k]|` of the n x n row-major
/// `j`'s factor, the quantity [`lu_solve`] holds over `SINGULAR_PIVOT`
/// (rung AB.4: measured on a closed cord's Jacobian where its gauge, the
/// belt's run round its pulleys, rests on the node drag alone).
#[cfg(test)]
pub(crate) fn pivot_ratio(j: &[f64], n: usize) -> f64 {
    let mut a = j.to_vec();
    lu_factor(&mut a, n);
    let (dmin, dmax) = pivots(&a, n);
    dmin / dmax
}

/// [`lu_solve`]'s factor, in place on the n x n row-major `a`: on return
/// `a` holds U on and above the diagonal and L's multipliers below it (L's
/// unit diagonal implied), and the result is the row permutation, `perm[i]`
/// the row of the original matrix that factored row i came from, so that
/// `P A = L U` with `(P A)[i] = A[perm[i]]`.  A zero pivot leaves its
/// column's rows below as they are (the singular test reads it); nothing
/// here tests finiteness.  Its own function from rung C.3 (C.2's
/// verifier's fault 2), so the unit tests can read the factor itself; the
/// arithmetic is C.2's, unchanged.
fn lu_factor(a: &mut [f64], n: usize) -> Vec<usize> {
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
    perm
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

    /// splitmix64 (Steele, Lea and Flood 2014): a seeded stream of doubles
    /// in [-1, 1) for the random systems, so the test is the same every run.
    struct Stream(u64);

    impl Stream {
        fn next(&mut self) -> f64 {
            self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^= z >> 31;
            #[expect(
                clippy::cast_precision_loss,
                reason = "53 bits of the 64, exact in f64"
            )]
            let u = (z >> 11) as f64 / (1u64 << 53) as f64;
            2.0 * u - 1.0
        }

        #[expect(
            clippy::cast_possible_truncation,
            reason = "an index below n, from a double in [0, n)"
        )]
        #[expect(clippy::cast_sign_loss, reason = "a double in [0, n)")]
        #[expect(clippy::cast_precision_loss, reason = "a matrix order, exact in f64")]
        fn below(&mut self, n: usize) -> usize {
            ((f64::midpoint(self.next(), 1.0) * n as f64) as usize).min(n - 1)
        }
    }

    #[test]
    fn the_factor_pivots_as_the_hand_factor_does() {
        // (rung C.3; C.2's verifier's fault 2) every entry and multiplier
        // a binary fraction, so the factor is exact and compared to the bit.
        // Column 0: |4| (row 2) is the largest, rows 0 and 2 swap; the
        // multipliers 1/4 (A's row 0) and 1/2 (A's row 1) leave
        // [0, 1.5, 3] and [0, 0.75, 1].  Column 1: |1.5| is now in row 2,
        // rows 1 and 2 swap; its multiplier 0.75 / 1.5 = 0.5 leaves
        // 1 - 0.5 x 3 = -0.5.  Two swaps: perm [2, 1, 0], then [2, 0, 1].
        let a0 = [1.0, 2.0, 3.0, 2.0, 1.75, 1.0, 4.0, 2.0, 0.0];
        let mut a = a0.to_vec();
        let perm = lu_factor(&mut a, 3);
        assert_eq!(perm, [2, 0, 1]);
        let lu: [f64; 9] = [4.0, 2.0, 0.0, 0.25, 1.5, 3.0, 0.5, 0.5, -0.5];
        assert!(
            a.iter().zip(&lu).all(|(x, y)| x.to_bits() == y.to_bits()),
            "{a:?}"
        );
        // L U is P A, row by row
        for i in 0..3 {
            for c in 0..3 {
                let s: f64 = (0..3)
                    .map(|t| {
                        let l = match t.cmp(&i) {
                            std::cmp::Ordering::Less => lu[i * 3 + t],
                            std::cmp::Ordering::Equal => 1.0,
                            std::cmp::Ordering::Greater => 0.0,
                        };
                        let u = if t <= c { lu[t * 3 + c] } else { 0.0 };
                        l * u
                    })
                    .sum();
                assert!(
                    s.to_bits() == a0[perm[i] * 3 + c].to_bits(),
                    "(P A)[{i}][{c}] = {s}"
                );
            }
        }
        // the solve through it: A (1, 2, 3) = (14, 8.5, 8), back exactly
        // (forward 8, 12, -1.5; back 3, 2, 1)
        let x = lu_solve(a0.to_vec(), &[14.0, 8.5, 8.0]).unwrap();
        assert_eq!(x, [1.0, 2.0, 3.0]);
    }

    #[test]
    fn a_singular_or_not_finite_matrix_has_no_lu_solve() {
        // rank 2: row 1 is twice row 0, the last pivot exactly zero
        let a = [1.0, 2.0, 3.0, 2.0, 4.0, 6.0, 1.0, 1.0, 1.0];
        let mut f = a.to_vec();
        let _ = lu_factor(&mut f, 3);
        assert!(f[8] == 0.0, "{f:?}");
        assert!(lu_solve(a.to_vec(), &[1.0, 2.0, 3.0]).is_none());
        // the ratio test: a pivot at SINGULAR_PIVOT times the largest is
        // singular (the test is strict), at twice it is not
        let diag = |d: f64| vec![1.0, 0.0, 0.0, d];
        assert!(lu_solve(diag(SINGULAR_PIVOT), &[1.0, 1.0]).is_none());
        assert!(lu_solve(diag(-SINGULAR_PIVOT), &[1.0, 1.0]).is_none());
        let x = lu_solve(diag(2.0 * SINGULAR_PIVOT), &[1.0, 1.0]).unwrap();
        assert!(x[1] == 1.0 / (2.0 * SINGULAR_PIVOT), "{x:?}");
        // anything not finite, wherever it is, refuses the solve
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            for at in 0..4 {
                let mut a = vec![2.0, 1.0, 1.0, 3.0];
                a[at] = bad;
                assert!(lu_solve(a, &[1.0, 1.0]).is_none(), "{bad} at {at}");
            }
        }
        // a zero matrix: every pivot zero
        assert!(lu_solve(vec![0.0; 4], &[1.0, 1.0]).is_none());
    }

    #[test]
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the system it solves (A, b, M, n, x, y)"
    )]
    #[expect(clippy::cast_precision_loss, reason = "matrix orders, exact in f64")]
    fn the_lu_solve_is_nalgebras_on_random_well_conditioned_systems() {
        // M = E + n I with E's entries in [-1, 1): every row's off-diagonal
        // sum is under n - 1, so M is diagonally dominant by more than 1 and
        // its condition number (infinity norm) under (2n - 1) / 1.  The rows
        // are then shuffled (A = P M), so the factor must pivot back.  The
        // backward-stable bound for partial pivoting is of order n
        // cond(A) eps x the growth (1 here: dominant columns); the tolerance
        // is 8 n (2n - 1) eps of the solution's largest magnitude.
        let mut rng = Stream(0x00c3_1a5e_ed00_0001);
        let mut swapped = 0;
        for trial in 0..200 {
            let n = 1 + trial % 12;
            let mut m = vec![0.0; n * n];
            for (i, v) in m.iter_mut().enumerate() {
                *v = rng.next() + if i / n == i % n { n as f64 } else { 0.0 };
            }
            let mut rows: Vec<usize> = (0..n).collect();
            for i in (1..n).rev() {
                rows.swap(i, rng.below(i + 1));
            }
            let a: Vec<f64> = rows
                .iter()
                .flat_map(|&r| m[r * n..(r + 1) * n].iter().copied())
                .collect();
            let b: Vec<f64> = (0..n).map(|_| 10.0 * rng.next()).collect();
            let mut f = a.clone();
            let perm = lu_factor(&mut f, n);
            if perm.iter().enumerate().any(|(i, &p)| i != p) {
                swapped += 1;
            }
            // the factor undoes the shuffle: row i of the factor is M's row i
            assert!(
                perm.iter().enumerate().all(|(i, &p)| rows[p] == i),
                "trial {trial}: {perm:?} against {rows:?}"
            );
            let x = lu_solve(a.clone(), &b).unwrap();
            let y = DMatrix::from_row_slice(n, n, &a)
                .lu()
                .solve(&DVector::from_vec(b.clone()))
                .unwrap();
            let scale = y.iter().fold(0.0f64, |s, v| s.max(v.abs()));
            let tol = 8.0 * n as f64 * (2.0 * n as f64 - 1.0) * f64::EPSILON * scale;
            for (xi, yi) in x.iter().zip(y.iter()) {
                assert!(
                    (xi - yi).abs() <= tol,
                    "trial {trial} (n {n}): {xi} against {yi}"
                );
            }
            // and the residual of the system itself, to the same order
            let rmax = (0..n).fold(0.0f64, |r, i| {
                let s = inner(&a[i * n..(i + 1) * n], &x);
                r.max((s - b[i]).abs())
            });
            let bmax = b.iter().fold(0.0f64, |s, v| s.max(v.abs()));
            assert!(
                rmax <= tol * n as f64 + 4.0 * f64::EPSILON * bmax,
                "trial {trial}: {rmax}"
            );
        }
        // every order above 1 had its rows shuffled; a shuffle can be the identity
        assert!(swapped > 150, "{swapped} of 200 factors pivoted");
    }

    #[test]
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the products it checks (C, A, B, x, y, their sizes k, m, n)"
    )]
    #[expect(clippy::cast_precision_loss, reason = "small indices, exact in f64")]
    fn the_products_and_the_dot_are_their_plain_sums() {
        // inner: the sum from 0 in increasing order, to the bit
        let x = [0.1, -2.5, 3.25, 1e-3, 7.0];
        let y = [3.0, 0.2, -1.5, 4e2, 0.3];
        let mut s = 0.0;
        for i in 0..5 {
            s += x[i] * y[i];
        }
        assert!(inner(&x, &y).to_bits() == s.to_bits());
        assert!(inner(&[], &[]) == 0.0);
        // sub_tn_product: C (m x n) -= A^T B on cols 1..3 only, A k x m, B k x n
        let (k, m, n) = (3, 2, 4);
        let a = |t: usize, r: usize| 0.5 + t as f64 * 1.25 - r as f64 * 0.75;
        let b = |t: usize, c: usize| (c as f64 + 1.0) * 0.1 - t as f64 * 0.3;
        let c0: Vec<f64> = (0..m * n).map(|i| 10.0 + i as f64 * 0.5).collect();
        let mut c = c0.clone();
        sub_tn_product(&mut c, k, m, n, 1..3, a, b);
        for row in 0..m {
            for col in 0..n {
                let got = c[row * n + col];
                let want = if (1..3).contains(&col) {
                    let mut s = 0.0;
                    for t in 0..k {
                        s += a(t, row) * b(t, col);
                    }
                    c0[row * n + col] - s
                } else {
                    c0[row * n + col]
                };
                assert!(
                    got.to_bits() == want.to_bits(),
                    "C[{row}][{col}] {got} against {want}"
                );
            }
        }
        // the whole range is the whole product, and an empty range touches nothing
        let mut whole = c0.clone();
        sub_tn_product(&mut whole, k, m, n, 0..n, a, b);
        assert!(
            whole[0].to_bits() != c0[0].to_bits() && whole[n - 1].to_bits() != c0[n - 1].to_bits()
        );
        let mut none = c0.clone();
        sub_tn_product(&mut none, k, m, n, 2..2, a, b);
        assert!(none == c0);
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
