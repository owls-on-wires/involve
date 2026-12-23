//! `np.interp` for one abscissa: the piecewise-linear tables of the
//! scene (an `angle` drive, a load's force), clamped at their ends.
//!
//! Written as NumPy's C loop (`arr_interp`, numpy/_core/src/multiarray/
//! `compiled_base.c`) so a table read at a knot, past an end or across a
//! repeated abscissa gives what the first engine's tables gave: the knot found
//! by binary search is the last `j` with `xp[j] <= x`; at `x == xp[j]` the
//! value is `fp[j]` itself; between knots `slope (x - xp[j]) + fp[j]`, and
//! should that be NaN (an infinite slope) the other end's form, then
//! `fp[j]` when the two values agree.

/// `np.interp(x, xp, fp)` (NumPy's defaults: `left = fp[0]`, `right =
/// fp[-1]`).  `xp` must be increasing and as long as `fp` (and not empty),
/// as NumPy requires; a NaN `x` gives NaN.
#[must_use]
#[expect(
    clippy::float_cmp,
    reason = "NumPy's interp's exact tests: a sample on a knot, equal neighbours"
)]
pub fn interp(x: f64, xp: &[f64], fp: &[f64]) -> f64 {
    let n = xp.len();
    debug_assert!(n > 0 && n == fp.len());
    if x.is_nan() {
        return x;
    }
    if n == 1 {
        // NumPy's one-point table: fp[0] at or past its abscissa either way
        return fp[0];
    }
    if x > xp[n - 1] {
        return fp[n - 1];
    }
    if x < xp[0] {
        return fp[0];
    }
    // the last j with xp[j] <= x
    let (mut lo, mut hi) = (0usize, n);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if xp[mid] <= x {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    let j = lo - 1;
    if j == n - 1 || xp[j] == x {
        return fp[j];
    }
    let slope = (fp[j + 1] - fp[j]) / (xp[j + 1] - xp[j]);
    let mut r = slope * (x - xp[j]) + fp[j];
    if r.is_nan() {
        r = slope * (x - xp[j + 1]) + fp[j + 1];
        if r.is_nan() && fp[j] == fp[j + 1] {
            r = fp[j];
        }
    }
    r
}

/// The index `np.searchsorted(a, x)` returns (side `left`): the first `i`
/// with `a[i] >= x` (`a.len()` if none).
#[must_use]
pub fn searchsorted(a: &[f64], x: f64) -> usize {
    a.partition_point(|&v| v < x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[expect(
        clippy::float_cmp,
        reason = "a value read back or computed by the same arithmetic must equal its expectation to the bit"
    )]
    fn as_numpy() {
        let xp = [0.0, 1.0, 1.0, 3.0];
        let fp = [0.0, 2.0, 5.0, 9.0];
        assert_eq!(interp(-1.0, &xp, &fp), 0.0);
        assert_eq!(interp(4.0, &xp, &fp), 9.0);
        assert_eq!(interp(3.0, &xp, &fp), 9.0);
        assert_eq!(interp(0.5, &xp, &fp), 1.0);
        // at a repeated abscissa NumPy takes the last knot's value
        assert_eq!(interp(1.0, &xp, &fp), 5.0);
        assert_eq!(interp(2.0, &xp, &fp), 7.0);
        assert!(interp(f64::NAN, &xp, &fp).is_nan());
        assert_eq!(interp(7.0, &[1.0], &[4.0]), 4.0);
        assert_eq!(searchsorted(&[0.0, 1.0, 2.0], 1.0), 1);
        assert_eq!(searchsorted(&[0.0, 1.0, 2.0], 1.5), 2);
        assert_eq!(searchsorted(&[0.0, 1.0, 2.0], 9.0), 3);
    }
}
