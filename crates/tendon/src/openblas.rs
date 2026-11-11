//! The reference's dense algebra, operation for operation (rung R.6):
//! `scipy.linalg.lu_factor` and `lu_solve` (LAPACK `dgetrf` / `dgetrs`) as
//! the OpenBLAS SciPy ships computes them on this workspace's machine
//! ([`getrf`], [`getrs`]), and the products and dots of the step that NumPy
//! hands to its own OpenBLAS: `Gh.T @ W` ([`matmul_tn`]: `dgemm`, or
//! `dgemv` / `ddot` for a shape with a 1 in it, as NumPy's matmul
//! chooses) and a 1-D `x @ y` ([`ddot`]).
//!
//! WHY.  Rung R.4 found ten of level 5's 22 runs leaving the reference
//! after a step that one engine halves and the other does not: mk2's
//! steps run close to `NEWTON_MAX` (20 - 30 iterations where a duty starts
//! or a stall begins), so the last bit of one Newton direction decides
//! whether a step converges in 30 iterations or is halved, and from there
//! the two runs are different runs.  The Newton direction is the one place
//! where the port's arithmetic was not the reference's: R.3's LU was the
//! textbook right-looking elimination, while SciPy's is OpenBLAS's
//! recursive, blocked `getrf` with its own kernels, each with its own
//! summation order and fused multiply-adds.  Matching the reference's
//! direction to the bit removes that source of divergence, so the port
//! follows the reference step for step wherever the rest of its arithmetic
//! is already the reference's (rung R.2's geometry is, to the bit).
//!
//! WHAT IS EMULATED.  OpenBLAS 0.3.29 (`scipy_openblas32`, `DYNAMIC_ARCH`;
//! the Haswell kernels on this machine's CPU, `threadpoolctl` reports
//! "Haswell"), single-threaded (an 85 x 85 factor is under its threading
//! threshold, m n < 10000):
//!
//! - `getrf_single` (`lapack/getrf/getrf_single.c`): recursive blocking,
//!   `blocking = round_up(mn / 2, GEMM_UNROLL_N)`; at or under
//!   `2 GEMM_UNROLL_N` the unblocked `getf2`.  Above it: the left panel
//!   recursively, the row panel by `TRSM_KERNEL_LT` in column chunks of
//!   `GEMM_UNROLL_N`, the trailing block by `GEMM_KERNEL_N`.
//! - `getf2` (`lapack/getf2/getf2_k.c`): left-looking; the column's upper
//!   part by strided `DOT`s, its lower part by `GEMV_N`, the pivot by
//!   `IAMAX` (the first of equal magnitudes), the column scaled by the
//!   pivot's reciprocal (a multiply, not a division).
//! - the kernels (`kernel/x86_64/KERNEL.HASWELL`): `ddot.c`'s strided loop
//!   (two partial sums over pairs of products), `dgemv_n_4.c` with the
//!   Haswell micro-kernels (four columns as `fma(a2, x2, a0 x0) + fma(a3,
//!   x3, a1 x1)`, two as `a0 x0 + a1 x1`, one as `a0 (-x0)`; the rows past
//!   a multiple of four by a plain loop), `daxpy.c` (fused for the first
//!   multiple of 16 elements, plain after), `dgemm_kernel_4x8_haswell.S`
//!   (each element a chain of fused multiply-adds over k, but the 4 x 1
//!   tile's four interleaved partial sums), the generic `trsm_kernel_LT.c`
//!   (its triangular `solve` in plain arithmetic).  The C parts are plain
//!   arithmetic, never contracted to FMAs: rung R.2 measured NumPy's
//!   OpenBLAS `ddot` tail as unfused.
//! - `getrs` (`lapack/getrs/getrs_single.c`) for one right-hand side: the
//!   row swaps, then `trsv_NLU` and `trsv_NUN` (`driver/level2/trsv_L.c`,
//!   `trsv_U.c`) in blocks of `DTB_ENTRIES` with `GEMV_N` between blocks.
//!
//! The parameters (`GEMM_UNROLL_M` 4, `GEMM_UNROLL_N` 8, `GEMM_P` 512,
//! `GEMM_Q` 256, `DTB_ENTRIES` 64) are Haswell's.  NumPy's OpenBLAS
//! (0.3.30, `scipy_openblas64`, the same Haswell kernels) is a separate
//! build; its `dgemv_n` tail is plain arithmetic too, with the C code's
//! own branch for a matrix of under four rows (columns in pairs).
//!
//! The emulation is held to SciPy and NumPy bit for bit: on all 645
//! Newton systems of a level 5 run's first 30 ms and on random systems
//! (rung R.6's scratch), and in the tests
//! on the Python engine's `tools/lu_oracle.py`'s random systems of every size to 100
//! and 3456 products of every shape the step forms (`tests/lu_oracle.rs`).
//! Another machine's OpenBLAS (another kernel set) rounds differently in
//! the last bits, and RUST-GOAL.md's tolerances still judge the port there.
//!
//! Every `mul_add` here is a correctly rounded fused multiply-add, so the
//! numbers are the same on any CPU; without the `fma` target feature
//! (the default x86-64 target) each one is a call into the C library's
//! `fma`, which is what costs the time (the design record, R.6).
//!
//! Matrices are column-major (`a[r + c n]`), as LAPACK's; a pivot row is
//! swapped across the whole row at once, which gives the same numbers as
//! OpenBLAS's deferred `LASWP` (every column is swapped before any
//! arithmetic reads it in its new place).  One difference is left on
//! purpose: OpenBLAS neither swaps nor scales a panel's column whose pivot
//! is subnormal (`|p| < DBL_MIN`); here the swap is made.  Such a factor
//! has a pivot ratio far under `SINGULAR_PIVOT`, and the step takes the
//! least-norm direction from the Jacobian itself, never from this factor.

/// `GEMM_UNROLL_M`: the GEMM micro-tile's rows (Haswell).
const UNROLL_M: usize = 4;
/// `GEMM_UNROLL_N`: the GEMM micro-tile's columns and the TRSM column chunk.
const UNROLL_N: usize = 8;
/// `GEMM_Q`: the largest `getrf` block.
const GEMM_Q: usize = 256;
/// `DTB_ENTRIES`: the triangular solves' block.
const DTB: usize = 64;

/// A square column-major matrix's element (r, c).
#[inline(always)]
#[expect(
    clippy::inline_always,
    reason = "the innermost index of the LU's loops: inlined in every build, the debug tier's included"
)]
fn ix(n: usize, r: usize, c: usize) -> usize {
    r + c * n
}

/// `dgetrf` of the n x n column-major `a` in place: L (unit, below the
/// diagonal) and U; `ipiv[k]` the row swapped with row k at step k
/// (0-based).
pub fn getrf(a: &mut [f64], n: usize, ipiv: &mut [usize]) {
    debug_assert_eq!(a.len(), n * n);
    debug_assert_eq!(ipiv.len(), n);
    getrf_single(a, n, 0, n, ipiv);
}

/// `getrf_single` on the block from (off, off), `ncols` columns, every row
/// below: the recursion of `lapack/getrf/getrf_single.c`.
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
fn getrf_single(a: &mut [f64], n: usize, off: usize, ncols: usize, ipiv: &mut [usize]) {
    let m = n - off;
    let nn = ncols;
    if m == 0 || nn == 0 {
        return;
    }
    let mn = m.min(nn);
    let blocking = ((mn / 2).div_ceil(UNROLL_N) * UNROLL_N).min(GEMM_Q);
    if blocking <= UNROLL_N * 2 {
        getf2(a, n, off, ncols, ipiv);
        return;
    }
    let mut j = 0;
    while j < mn {
        let jb = (mn - j).min(blocking);
        getrf_single(a, n, off + j, jb, ipiv);
        if j + jb < nn {
            // the row panel U12 = L11^-1 A12, chunk by chunk
            let mut jjs = j + jb;
            while jjs < nn {
                let w = (nn - jjs).min(UNROLL_N);
                trsm_lt(a, n, off + j, jb, off + jjs, w);
                jjs += w;
            }
            // the trailing block A22 -= L21 U12 (GEMM_P = 512 rows a pass: one pass here)
            let is = j + jb;
            if is < m {
                let (r0, c0, k0) = (off + is, off + j + jb, off + j);
                gemm_sub(a, n, r0, m - is, c0, nn - (j + jb), k0, off + j, jb);
            }
        }
        j += jb;
    }
}

/// `getf2_k.c` on the panel from (off, off), `ncols` wide.
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
fn getf2(a: &mut [f64], n: usize, off: usize, ncols: usize, ipiv: &mut [usize]) {
    let m = n - off;
    let mut x = Vec::with_capacity(ncols);
    for j in 0..ncols {
        let cj = off + j;
        let len = j.min(m);
        // the column's upper part: b[i] -= L[i, 0..i] . b[0..i] (strided DOT)
        for i in 1..len {
            let d = ddot_strided(i, |k| a[ix(n, off + i, off + k)], |k| a[ix(n, off + k, cj)]);
            a[ix(n, off + i, cj)] -= d;
        }
        if j < m {
            // the lower part: b[j..m] -= L[j..m, 0..j] b[0..j] (GEMV_N, alpha -1)
            x.clear();
            x.extend((0..j).map(|k| a[ix(n, off + k, cj)]));
            {
                let (head, col) = a.split_at_mut(ix(n, 0, cj));
                let y = &mut col[off + j..n];
                gemv_n_sub_cm(head, n, off + j, off, m - j, j, &x, y);
            }
            // the pivot: the first largest magnitude (IAMAX)
            let mut jp = j;
            let mut best = a[ix(n, off + j, cj)].abs();
            for i in j + 1..m {
                let v = a[ix(n, off + i, cj)].abs();
                if v > best {
                    best = v;
                    jp = i;
                }
            }
            ipiv[off + j] = off + jp;
            let p = a[ix(n, off + jp, cj)];
            if p != 0.0 {
                if jp != j {
                    for c in 0..n {
                        a.swap(ix(n, off + j, c), ix(n, off + jp, c));
                    }
                }
                if p.abs() >= f64::MIN_POSITIVE {
                    let r = 1.0 / p;
                    for i in j + 1..m {
                        a[ix(n, off + i, cj)] *= r;
                    }
                }
            }
        }
    }
}

/// Haswell `ddot.c`'s strided loop: products in fours, the first and third
/// added to one partial sum and the second and fourth to another, the rest
/// to the first; the two partial sums added at the end.
#[inline]
fn ddot_strided(len: usize, x: impl Fn(usize) -> f64, y: impl Fn(usize) -> f64) -> f64 {
    let (mut t1, mut t2) = (0.0f64, 0.0f64);
    let n1 = len & !3;
    let mut i = 0;
    while i < n1 {
        let m1 = y(i) * x(i);
        let m2 = y(i + 1) * x(i + 1);
        let m3 = y(i + 2) * x(i + 2);
        let m4 = y(i + 3) * x(i + 3);
        t1 += m1 + m3;
        t2 += m2 + m4;
        i += 4;
    }
    while i < len {
        t1 += y(i) * x(i);
        i += 1;
    }
    t1 + t2
}

/// `dgemv_n_4.c` with alpha = -1: y[r] -= `sum_k` a(r, k) x[k] over `rows` x
/// `cols`, in the Haswell kernels' order (the module doc).
fn gemv_n_sub(rows: usize, cols: usize, a: impl Fn(usize, usize) -> f64, x: &[f64], y: &mut [f64]) {
    gemv_n(-1.0, rows, cols, false, a, x, y);
}

/// [`gemv_n_sub`] on a column-major block of the matrix itself (getf2's
/// `b[j..m] -= L[j..m, 0..j] b[0..j]`): rows r0.., columns c0.., `rows` x
/// `cols`.  The same operations in the same order as [`gemv_n`] with
/// alpha -1 (rung R.8), but each of the four columns a kernel pass reads is
/// a slice, so the rows run as vector FMAs without a bounds check per
/// element; the last one to three rows go through [`gemv_n`]'s own loop.
#[allow(
    clippy::too_many_arguments,
    reason = "the operands and block ranges one BLAS call takes, as OpenBLAS's kernel is called"
)]
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
fn gemv_n_sub_cm(
    a: &[f64],
    n: usize,
    r0: usize,
    c0: usize,
    rows: usize,
    cols: usize,
    x: &[f64],
    y: &mut [f64],
) {
    if rows < 1 || cols < 1 {
        return;
    }
    let alpha = -1.0f64;
    let m3 = rows & 3;
    let nb = rows - m3;
    if nb > 0 {
        let col = |k: usize| &a[ix(n, r0, c0 + k)..ix(n, r0, c0 + k) + nb];
        let y = &mut y[..nb];
        let n1 = cols >> 2;
        let n2 = cols & 3;
        for g in 0..n1 {
            let k = 4 * g;
            let (a0, a1, a2, a3) = (col(k), col(k + 1), col(k + 2), col(k + 3));
            let (x0, x1, x2, x3) = (x[k], x[k + 1], x[k + 2], x[k + 3]);
            for r in 0..nb {
                let t4 = a2[r].mul_add(x2, a0[r] * x0);
                let t5 = a3[r].mul_add(x3, a1[r] * x1);
                y[r] = alpha.mul_add(t4 + t5, y[r]);
            }
        }
        if n2 & 2 != 0 {
            let k = 4 * n1;
            let (a0, a1, x0, x1) = (col(k), col(k + 1), x[k], x[k + 1]);
            for r in 0..nb {
                let t = a0[r] * x0 + a1[r] * x1;
                y[r] = alpha.mul_add(t, y[r]);
            }
        }
        if n2 & 1 != 0 {
            let k = cols - 1;
            let xa = x[k] * alpha;
            for (yr, &ar) in y.iter_mut().zip(col(k)) {
                *yr += ar * xa;
            }
        }
    }
    if m3 > 0 {
        // the last rows: gemv_n's plain loop (not `whole`: the matrix is a block of a larger one)
        gemv_n(
            alpha,
            m3,
            cols,
            false,
            |r, k| a[ix(n, r0 + nb + r, c0 + k)],
            x,
            &mut y[nb..rows],
        );
    }
}

/// `dgemv_n_4.c`: y[r] += alpha `sum_k` a(r, k) x[k] over `rows` x `cols`
/// (alpha +-1 here), in the Haswell kernels' order: four columns at a time
/// `y = fma(alpha, fma(a2, x2, a0 x0) + fma(a3, x3, a1 x1), y)`, then two
/// `fma(alpha, a0 x0 + a1 x1, y)`, then one `y + a0 (alpha x0)`, on the rows
/// in whole fours; the last one to three rows by a plain loop, `y + alpha
/// sum`; but when the matrix is all there is (`whole`: its leading dimension
/// is its row count, under four), the C code's own branch for it sums the
/// columns in pairs, `t + (a_k x_k + a_k+1 x_k+1)` (in fours for one row).
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
fn gemv_n(
    alpha: f64,
    rows: usize,
    cols: usize,
    whole: bool,
    a: impl Fn(usize, usize) -> f64,
    x: &[f64],
    y: &mut [f64],
) {
    if rows < 1 || cols < 1 {
        return;
    }
    let m3 = rows & 3;
    let nb = rows - m3;
    if nb > 0 {
        let n1 = cols >> 2;
        let n2 = cols & 3;
        for g in 0..n1 {
            let k = 4 * g;
            for (r, yr) in y.iter_mut().enumerate().take(nb) {
                let t4 = a(r, k + 2).mul_add(x[k + 2], a(r, k) * x[k]);
                let t5 = a(r, k + 3).mul_add(x[k + 3], a(r, k + 1) * x[k + 1]);
                *yr = alpha.mul_add(t4 + t5, *yr);
            }
        }
        if n2 & 2 != 0 {
            let k = 4 * n1;
            for (r, yr) in y.iter_mut().enumerate().take(nb) {
                let t = a(r, k) * x[k] + a(r, k + 1) * x[k + 1];
                *yr = alpha.mul_add(t, *yr);
            }
        }
        if n2 & 1 != 0 {
            let k = cols - 1;
            let xa = x[k] * alpha;
            for (r, yr) in y.iter_mut().enumerate().take(nb) {
                *yr += a(r, k) * xa;
            }
        }
    }
    for (r, yr) in y.iter_mut().enumerate().take(rows).skip(nb) {
        let mut t = 0.0f64;
        let mut k = 0;
        if whole && nb == 0 {
            let c4 = cols & !3;
            while k < c4 {
                if rows == 1 {
                    t += ((a(r, k) * x[k] + a(r, k + 1) * x[k + 1]) + a(r, k + 2) * x[k + 2])
                        + a(r, k + 3) * x[k + 3];
                } else {
                    t += a(r, k) * x[k] + a(r, k + 1) * x[k + 1];
                    t += a(r, k + 2) * x[k + 2] + a(r, k + 3) * x[k + 3];
                }
                k += 4;
            }
        }
        while k < cols {
            t += a(r, k) * x[k];
            k += 1;
        }
        *yr += alpha * t;
    }
}

/// Haswell `daxpy.c`: y += alpha x, fused for the first multiple of 16
/// elements (the micro-kernel), plain for the rest (the C loop).
#[inline]
fn daxpy(len: usize, alpha: f64, x: impl Fn(usize) -> f64, y: &mut [f64]) {
    let n1 = len & !15;
    for (i, yi) in y.iter_mut().enumerate().take(n1) {
        *yi = alpha.mul_add(x(i), *yi);
    }
    for (i, yi) in y.iter_mut().enumerate().take(len).skip(n1) {
        *yi += alpha * x(i);
    }
}

/// `dgemm_kernel_4x8_haswell.S` with alpha = -1, on the matrix itself:
/// C[r0 + i, c0 + j] -= `sum_k` A[r0 + i, ka + k] B[kb + k, c0 + j] for i <
/// mm, j < nn, k < kk.  Each element's sum is a chain of FMAs over k
/// (the first a plain product) - except in a 4 x 1 tile (the last column
/// of an odd-width call, rows in whole fours), whose kernel keeps four
/// partial sums, k mod 4 over the k unrolled by 8 and the rest in the
/// first, added (s0 + s1) + (s2 + s3).
///
/// Computed a column of C at a time (rung R.8): each element's chain is
/// the same operations in the same order as above, but the k loop runs
/// outside the row loop, so each step is an FMA down a contiguous column of
/// A into a vector of the column's running sums (which the compiler turns
/// into vector FMAs) instead of a strided walk along a row of A per
/// element.  The bits are the same because every element's sum is its own
/// chain: interchanging the loops changes when each FMA is made, never
/// which or in what order for that element.  The column is written once its
/// sums are complete; C never overlaps A (A's columns lie left of C's) or
/// B (B's rows lie above C's) in either caller (getrf's trailing update,
/// trsm's block update), so a sum never reads an element this call writes.
#[allow(
    clippy::too_many_arguments,
    reason = "the operands and block ranges one BLAS call takes, as OpenBLAS's kernel is called"
)]
#[expect(
    clippy::similar_names,
    reason = "a column of A (colk) beside its index k, as the BLAS loop names them"
)]
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
fn gemm_sub(
    a: &mut [f64],
    n: usize,
    r0: usize,
    mm: usize,
    c0: usize,
    nn: usize,
    ka: usize,
    kb: usize,
    kk: usize,
) {
    if mm == 0 || nn == 0 || kk == 0 {
        return;
    }
    let four = mm & !(UNROLL_M - 1);
    let k8 = kk & !7;
    // the plain columns (all but a 4 x 1 tile's) four at a time: each column of A read once for
    // four columns of C, each of the four sums still its own chain over k
    let plain = if nn % 2 == 1 { nn - 1 } else { nn };
    let mut sums = vec![0.0f64; 4 * mm];
    let mut bq = vec![[0.0f64; 4]; kk];
    let mut j = 0;
    while j + 4 <= plain {
        for (k, b) in bq.iter_mut().enumerate() {
            for (q, bk) in b.iter_mut().enumerate() {
                *bk = a[ix(n, kb + k, c0 + j + q)];
            }
        }
        let (s0, rest) = sums.split_at_mut(mm);
        let (s1, rest) = rest.split_at_mut(mm);
        let (s2, s3) = rest.split_at_mut(mm);
        let s3 = &mut s3[..mm];
        let col0 = &a[ix(n, r0, ka)..ix(n, r0, ka) + mm];
        let b0 = bq[0];
        for i in 0..mm {
            let x = col0[i];
            s0[i] = x * b0[0];
            s1[i] = x * b0[1];
            s2[i] = x * b0[2];
            s3[i] = x * b0[3];
        }
        for (k, bk) in bq.iter().enumerate().skip(1) {
            let colk = &a[ix(n, r0, ka + k)..ix(n, r0, ka + k) + mm];
            for i in 0..mm {
                let x = colk[i];
                s0[i] = x.mul_add(bk[0], s0[i]);
                s1[i] = x.mul_add(bk[1], s1[i]);
                s2[i] = x.mul_add(bk[2], s2[i]);
                s3[i] = x.mul_add(bk[3], s3[i]);
            }
        }
        for (q, sq) in [&*s0, &*s1, &*s2, &*s3].into_iter().enumerate() {
            let sc = ix(n, r0, c0 + j + q);
            for (y, &sum) in a[sc..sc + mm].iter_mut().zip(sq) {
                *y += -sum;
            }
        }
        j += 4;
    }
    let sums = &mut sums[..mm];
    let mut bcol = vec![0.0f64; kk];
    for j in j..nn {
        let c = c0 + j;
        let tile1 = nn % 2 == 1 && j == nn - 1;
        for (k, b) in bcol.iter_mut().enumerate() {
            *b = a[ix(n, kb + k, c)];
        }
        // the 4 x 1 tile's rows: four partial sums each
        let lo = if tile1 { four } else { 0 };
        for (i, sum) in sums.iter_mut().enumerate().take(lo) {
            let r = r0 + i;
            let mut acc = [0.0f64; 4];
            for k in 0..k8 {
                acc[k % 4] = a[ix(n, r, ka + k)].mul_add(bcol[k], acc[k % 4]);
            }
            for k in k8..kk {
                acc[0] = a[ix(n, r, ka + k)].mul_add(bcol[k], acc[0]);
            }
            *sum = (acc[0] + acc[1]) + (acc[2] + acc[3]);
        }
        // every other row: one chain, the first term a plain product
        let len = mm - lo;
        if len > 0 {
            let out = &mut sums[lo..];
            let s0 = ix(n, r0 + lo, ka);
            for (o, &x) in out.iter_mut().zip(&a[s0..s0 + len]) {
                *o = x * bcol[0];
            }
            for (k, &bk) in bcol.iter().enumerate().skip(1) {
                let sk = ix(n, r0 + lo, ka + k);
                for (o, &x) in out.iter_mut().zip(&a[sk..sk + len]) {
                    *o = x.mul_add(bk, *o);
                }
            }
        }
        let sc = ix(n, r0, c);
        for (y, &sum) in a[sc..sc + mm].iter_mut().zip(sums.iter()) {
            *y += -sum;
        }
    }
}

/// `trsm_kernel_LT.c` (generic) for getrf's row panel: the `w` columns from
/// c0, rows r0 .. r0 + jb, solved against the unit lower triangle at
/// (r0, r0): column blocks of `UNROLL_N` then 4, 2, 1; in each, row blocks
/// of `UNROLL_M` then 2, 1, each first updated by the GEMM kernel with the
/// rows solved above it, then solved in plain arithmetic.
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
fn trsm_lt(a: &mut [f64], n: usize, r0: usize, jb: usize, c0: usize, w: usize) {
    let mut widths = vec![UNROLL_N; w / UNROLL_N];
    let mut j = UNROLL_N >> 1;
    while j > 0 {
        if w & j != 0 {
            widths.push(j);
        }
        j >>= 1;
    }
    let mut heights = vec![UNROLL_M; jb / UNROLL_M];
    let mut i = UNROLL_M >> 1;
    while i > 0 {
        if jb & i != 0 {
            heights.push(i);
        }
        i >>= 1;
    }
    let mut cb = c0;
    for &wb in &widths {
        let mut kk = 0;
        for &mb in &heights {
            if kk > 0 {
                gemm_sub(a, n, r0 + kk, mb, cb, wb, r0, r0, kk);
            }
            // solve: for each row i of the block, its value is final (unit
            // diagonal: bb *= 1); the rows below in the block lose bb L[k, i]
            for ii in 0..mb {
                for jj in 0..wb {
                    let bb = a[ix(n, r0 + kk + ii, cb + jj)];
                    for k in ii + 1..mb {
                        let l = a[ix(n, r0 + kk + k, r0 + kk + ii)];
                        a[ix(n, r0 + kk + k, cb + jj)] -= bb * l;
                    }
                }
            }
            kk += mb;
        }
        cb += wb;
    }
}

/// `dgetrs` with one right-hand side on getrf's factor: b becomes A^-1 b.
#[expect(
    clippy::needless_range_loop,
    reason = "the index addresses several parallel arrays, as the Python it ports does"
)]
pub fn getrs(lu: &[f64], n: usize, ipiv: &[usize], b: &mut [f64]) {
    for k in 0..n {
        b.swap(k, ipiv[k]);
    }
    // trsv_NLU: unit lower, forward, in DTB blocks
    let mut x = Vec::with_capacity(DTB);
    let mut is = 0;
    while is < n {
        let min_i = (n - is).min(DTB);
        for i in 0..min_i {
            if i + 1 < min_i {
                let r = is + i;
                let alpha = -b[r];
                daxpy(
                    min_i - i - 1,
                    alpha,
                    |k| lu[ix(n, r + 1 + k, r)],
                    &mut b[r + 1..],
                );
            }
        }
        if n - is > min_i {
            x.clear();
            x.extend_from_slice(&b[is..is + min_i]);
            let r1 = is + min_i;
            gemv_n_sub(
                n - r1,
                min_i,
                |r, k| lu[ix(n, r1 + r, is + k)],
                &x,
                &mut b[r1..],
            );
        }
        is += DTB;
    }
    // trsv_NUN: upper, backward, in DTB blocks from the bottom
    let mut is = n;
    while is > 0 {
        let min_i = is.min(DTB);
        let top = is - min_i;
        for i in 0..min_i {
            let r = is - i - 1;
            b[r] /= lu[ix(n, r, r)];
            if i + 1 < min_i {
                let alpha = -b[r];
                daxpy(
                    min_i - i - 1,
                    alpha,
                    |k| lu[ix(n, top + k, r)],
                    &mut b[top..],
                );
            }
        }
        if top > 0 {
            x.clear();
            x.extend_from_slice(&b[top..is]);
            gemv_n_sub(top, min_i, |r, k| lu[ix(n, r, top + k)], &x, &mut b[..top]);
        }
        is -= min_i;
    }
}

/// One element of a NumPy matrix product `A @ B` (BLAS `dgemm`, alpha 1,
/// beta 0) over `k` terms `x(j) y(j)`, as the Haswell GEMM kernel sums it:
/// a chain of FMAs from the first product, or - in a 4 x 1 tile, `tile1`
/// ([`gemm_tile1`]) - four partial sums over the k unrolled by 8 (k mod 4),
/// the rest in the first, added (s0 + s1) + (s2 + s3).  NumPy's `A @ B` on
/// C-ordered arrays is the column-major product `B^T A^T`, so the kernel's
/// rows are the product's columns.
#[inline]
pub fn gemm_sum(k: usize, x: impl Fn(usize) -> f64, y: impl Fn(usize) -> f64, tile1: bool) -> f64 {
    if k == 0 {
        return 0.0;
    }
    if tile1 && k >= 8 {
        let k8 = k & !7;
        let mut acc = [0.0f64; 4];
        for j in 0..k8 {
            acc[j % 4] = x(j).mul_add(y(j), acc[j % 4]);
        }
        for j in k8..k {
            acc[0] = x(j).mul_add(y(j), acc[0]);
        }
        return (acc[0] + acc[1]) + (acc[2] + acc[3]);
    }
    let mut s = x(0) * y(0);
    for j in 1..k {
        s = x(j).mul_add(y(j), s);
    }
    s
}

/// Whether element (row, col) of NumPy's `m x n` product `A @ B` falls in
/// the GEMM kernel's 4 x 1 tile: the kernel computes `B^T A^T`, whose
/// columns are the product's rows; with an odd number of them the last is
/// a 1-wide tile, and its rows in whole fours (the product's columns below
/// `4 floor(n / 4)`) take the four-sum kernel.
#[inline]
#[must_use]
pub fn gemm_tile1(m: usize, n: usize, row: usize, col: usize) -> bool {
    m % 2 == 1 && row == m - 1 && col < (n & !(UNROLL_M - 1))
}

/// NumPy's 1-D `x @ y` on contiguous float64 (BLAS `ddot`, Haswell): the
/// first multiple of 16 elements in 16 FMA partial sums (element i in
/// lane i mod 16), reduced pairwise as the micro-kernel's register halves
/// fold - lanes l and l + 2, then l and l + 4, then l and l + 8, then the
/// even and odd halves - and the rest added on in order, unfused.
#[must_use]
pub fn ddot(x: &[f64], y: &[f64]) -> f64 {
    let n = x.len().min(y.len());
    let n1 = n & !15;
    let mut dot = 0.0f64;
    if n1 > 0 {
        let mut acc = [0.0f64; 16];
        for i in 0..n1 {
            acc[i % 16] = x[i].mul_add(y[i], acc[i % 16]);
        }
        // ymm4..7 hold lanes 0-3, 4-7, 8-11, 12-15: each folded high onto low
        // (l + l2), the four then added (4 + 5) and (6 + 7), then those two,
        // then the two lanes (vhaddpd)
        let h = |r: usize, l: usize| acc[4 * r + l] + acc[4 * r + l + 2];
        let lane = |l: usize| (h(0, l) + h(1, l)) + (h(2, l) + h(3, l));
        dot = lane(0) + lane(1);
    }
    for i in n1..n {
        dot += y[i] * x[i];
    }
    dot
}

/// NumPy's `A.T @ B` for A (k x m) and B (k x n) given elementwise
/// (`a(t, row)`, `b(t, col)`): the m x n product, row-major, by the BLAS
/// call NumPy's matmul makes for its shape - `ddot` for 1 x 1, `dgemv`
/// (the no-transpose kernel over k columns) when m or n is 1, `dgemm`
/// otherwise ([`gemm_sum`]) - each summed as this machine's OpenBLAS sums
/// it.  This is how the step forms `Gh.T @ (kk Gh)` and `Gh.T @ dPds`.
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
pub fn matmul_tn(
    k: usize,
    m: usize,
    n: usize,
    a: impl Fn(usize, usize) -> f64,
    b: impl Fn(usize, usize) -> f64,
) -> Vec<f64> {
    let mut c = vec![0.0f64; m * n];
    if m == 0 || n == 0 {
        return c;
    }
    if k == 0 {
        return c;
    }
    if k == 1 {
        // an outer product (or a scalar times a vector): NumPy's own loop, no BLAS
        for row in 0..m {
            for col in 0..n {
                c[row * n + col] = a(0, row) * b(0, col);
            }
        }
        return c;
    }
    if m == 1 && n == 1 {
        let x: Vec<f64> = (0..k).map(|t| a(t, 0)).collect();
        let y: Vec<f64> = (0..k).map(|t| b(t, 0)).collect();
        c[0] = ddot(&x, &y);
    } else if m == 1 {
        let x: Vec<f64> = (0..k).map(|t| a(t, 0)).collect();
        gemv_n(1.0, n, k, true, |r, t| b(t, r), &x, &mut c);
    } else if n == 1 {
        let x: Vec<f64> = (0..k).map(|t| b(t, 0)).collect();
        gemv_n(1.0, m, k, true, |r, t| a(t, r), &x, &mut c);
    } else {
        for row in 0..m {
            for col in 0..n {
                c[row * n + col] =
                    gemm_sum(k, |t| a(t, row), |t| b(t, col), gemm_tile1(m, n, row, col));
            }
        }
    }
    c
}

/// `c -= A.T @ B`: [`matmul_tn`]'s product subtracted element by element
/// from the m x n row-major `c` in place (rung R.8: the step's `Kqq -=
/// Gh.T @ (kk Gh)` and `Kqs -= Gh.T @ dPds` without a product matrix
/// allocated and cleared per cable).  Each element is the same product,
/// rounded as [`matmul_tn`] rounds it, then subtracted: the same bits as
/// forming the product first.
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
pub fn matmul_tn_sub(
    c: &mut [f64],
    k: usize,
    m: usize,
    n: usize,
    a: impl Fn(usize, usize) -> f64,
    b: impl Fn(usize, usize) -> f64,
) {
    debug_assert_eq!(c.len(), m * n);
    if m == 0 || n == 0 || k == 0 {
        return;
    }
    if k == 1 {
        for row in 0..m {
            for col in 0..n {
                c[row * n + col] -= a(0, row) * b(0, col);
            }
        }
    } else if m == 1 || n == 1 {
        // ddot / dgemv: their own summation, into a product vector first
        for (y, p) in c.iter_mut().zip(matmul_tn(k, m, n, a, b)) {
            *y -= p;
        }
    } else {
        for row in 0..m {
            for col in 0..n {
                c[row * n + col] -=
                    gemm_sum(k, |t| a(t, row), |t| b(t, col), gemm_tile1(m, n, row, col));
            }
        }
    }
}

/// [`matmul_tn_sub`] on the columns `cols` of the m x n product only, for a
/// B whose every other column is exactly zero and an A that is finite (the
/// caller's to know; rung R.8).  Each element computed is the very one
/// [`matmul_tn_sub`] computes (its 4 x 1 tile decided by the whole shape,
/// m x n); each element skipped is, there, a chain of `fma(a, 0, s)` from
/// `a 0`: a zero (A finite), and subtracting a zero of either sign from an
/// element of C leaves its bits - unless the element is -0.0, which `C -=`
/// on a C that starts at +0.0 never makes (x - x is +0.0 when rounding to
/// nearest).  So the result is [`matmul_tn_sub`]'s to the bit, for k x
/// |cols| products in place of k x n.
#[allow(
    clippy::too_many_arguments,
    reason = "matmul_tn_sub's arguments and the column range: one product's operands"
)]
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
pub fn matmul_tn_sub_cols(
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
    if m == 0 || n == 0 || k == 0 {
        return;
    }
    if k == 1 || m == 1 || n == 1 {
        // the small shapes keep their own paths, whole
        return matmul_tn_sub(c, k, m, n, a, b);
    }
    for row in 0..m {
        for col in cols.clone() {
            c[row * n + col] -=
                gemm_sum(k, |t| a(t, row), |t| b(t, col), gemm_tile1(m, n, row, col));
        }
    }
}
