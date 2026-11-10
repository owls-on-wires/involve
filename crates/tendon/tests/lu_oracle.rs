//! The Newton step's dense algebra against SciPy and NumPy to the bit
//! (rung R.6): `openblas::getrf` / `getrs` against `scipy.linalg.lu_factor`
//! / `lu_solve` (the factor, the pivots and the solution), and
//! `openblas::gemm_sum` against NumPy's `A.T @ B`, on the random cases
//! `involve-py/tools/lu_oracle.py` records (into `involve-py/out/rust/
//! lu-oracle`, git-ignored; `INVOLVE_LU_ORACLE` points elsewhere).  Missing,
//! the test fails with how to make it, unless `INVOLVE_NO_ORACLE` is set
//! (CI: no Python there), when it skips.  The bits are those of the
//! OpenBLAS kernels on the machine that made the oracle (its index names
//! them); another machine's kernels round differently.

use std::path::{Path, PathBuf};

use involve_tendon::openblas::{gemm_tile1, getrf, getrs, matmul_tn};

fn oracle_dir() -> PathBuf {
    std::env::var_os("INVOLVE_LU_ORACLE")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../involve-py/out/rust/lu-oracle"))
}

fn read(name: &str) -> Option<Vec<u8>> {
    let p = oracle_dir().join(name);
    match std::fs::read(&p) {
        Ok(b) => Some(b),
        Err(e) if std::env::var_os("INVOLVE_NO_ORACLE").is_some() => {
            println!("SKIPPED: no LU oracle at {} ({e}) and INVOLVE_NO_ORACLE is set", p.display());
            None
        }
        Err(e) => panic!(
            "no LU oracle at {} ({e}).  Make it with\n    cd involve-py && python3 tools/lu_oracle.py\n\
             (seconds), or set INVOLVE_NO_ORACLE=1 where there is no Python reference (CI)",
            p.display()
        ),
    }
}

/// A little-endian reader over the oracle's records.
struct Rd<'a>(&'a [u8], usize);

impl Rd<'_> {
    fn more(&self) -> bool {
        self.1 < self.0.len()
    }
    fn i(&mut self) -> usize {
        let v = i64::from_le_bytes(self.0[self.1..self.1 + 8].try_into().unwrap());
        self.1 += 8;
        usize::try_from(v).unwrap()
    }
    fn f(&mut self, n: usize) -> Vec<f64> {
        let v = (0..n)
            .map(|k| f64::from_le_bytes(self.0[self.1 + 8 * k..self.1 + 8 * k + 8].try_into().unwrap()))
            .collect();
        self.1 += 8 * n;
        v
    }
}

fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits()
}

#[test]
fn lu_factor_and_solve_are_scipys_to_the_bit() {
    let Some(buf) = read("lu.bin") else { return };
    let mut rd = Rd(&buf, 0);
    let mut cases = 0;
    while rd.more() {
        let n = rd.i();
        let (j, r, lu_ref) = (rd.f(n * n), rd.f(n), rd.f(n * n));
        let piv_ref: Vec<usize> = (0..n).map(|_| rd.i()).collect();
        let x_ref = rd.f(n);
        // LAPACK's column-major from the row-major J
        let mut a = vec![0.0; n * n];
        for row in 0..n {
            for col in 0..n {
                a[row + col * n] = j[row * n + col];
            }
        }
        let mut ipiv = vec![0; n];
        getrf(&mut a, n, &mut ipiv);
        assert_eq!(ipiv, piv_ref, "case {cases} (n {n}): the pivots");
        for row in 0..n {
            for col in 0..n {
                assert!(
                    same(a[row + col * n], lu_ref[row * n + col]),
                    "case {cases} (n {n}): lu[{row}, {col}] {} against SciPy's {}",
                    a[row + col * n],
                    lu_ref[row * n + col]
                );
            }
        }
        // the singular cases' solution is whatever LAPACK makes of a zero pivot: compared too
        let mut x: Vec<f64> = r.iter().map(|v| -v).collect();
        getrs(&a, n, &ipiv, &mut x);
        for k in 0..n {
            assert!(
                same(x[k], x_ref[k]) || (x[k].is_nan() && x_ref[k].is_nan()),
                "case {cases} (n {n}): x[{k}] {} against SciPy's {}",
                x[k],
                x_ref[k]
            );
        }
        cases += 1;
    }
    assert!(cases >= 146, "{cases} LU cases");
}

#[test]
fn products_are_numpys_to_the_bit() {
    let Some(buf) = read("gemm.bin") else { return };
    let mut rd = Rd(&buf, 0);
    let (mut cases, mut four_sums) = (0, 0);
    while rd.more() {
        let (k, m, n) = (rd.i(), rd.i(), rd.i());
        let (a, b, c) = (rd.f(k * m), rd.f(k * n), rd.f(m * n));
        let got = matmul_tn(k, m, n, |t, row| a[t * m + row], |t, col| b[t * n + col]);
        for row in 0..m {
            for col in 0..n {
                let tile1 = gemm_tile1(m, n, row, col);
                four_sums += usize::from(m > 1 && n > 1 && tile1 && k >= 8);
                let s = got[row * n + col];
                assert!(
                    same(s, c[row * n + col]),
                    "K {k}, {m} x {n}: C[{row}, {col}] {s} against NumPy's {} (tile1 {tile1})",
                    c[row * n + col]
                );
            }
        }
        cases += 1;
    }
    assert!(cases >= 3456 && four_sums > 0, "{cases} products, {four_sums} four-sum elements");
}
