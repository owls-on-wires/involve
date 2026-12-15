//! A law between two joint coordinates (rung Z.3, 1.16.0; goal-v1.16.0's
//! item 1, `.external` rung Z.0's derivation, sections 3 and 5): its table
//! read between rows, wrapped by its period, and the two lines the step's
//! two rows hold.
//!
//! The law is `g = s (q_b - f(q_a)) >= 0`, `s` its sense (+1 for `">="`,
//! -1 for `"<="`), `f` the table `profile`: linear between its rows, or the
//! cubic spline through them (natural, or periodic under a `period`), whose
//! moments `M_i = f''(x_i)` are solved once here by Involve's own
//! elimination (rule 6) and whose pieces are then evaluated in closed form.
//! Past the ends of a table without a period, its end piece's tangent line
//! is extended (Z.0 section 3).
//!
//! **The two rows** (Z.0's M4, the polyhedral reading of contact, Stewart
//! and Trinkle's): at a convex knot of a linear table (a ratchet's foot, the
//! bottom of a V; convex for the law's side, `s (f'_right - f'_left) > 0`)
//! the feasible set `{s (q_b - max(L_l, L_r)) >= 0}` is two half-planes, and
//! one row with one multiplier and one slope cannot hold a load there (the
//! wheel's moment must lie between the two slopes' times the force).  So a
//! law has two rows, assigned by the **parity of the piece's global index**
//! (its index plus the table's piece count times the periodic wraps): the
//! piece holding `q_a` gives its parity's row the table itself, and the
//! other row the line of the neighbouring piece across the nearer of the
//! piece's ends that is a convex knot (none: the row has no line, and its
//! multiplier is zero).  Across a convex knot that line lies below the
//! table on the whole of the current piece, so it engages only at the
//! knot, where `max(L_l, L_r)` is the table; and because each line keeps its
//! row whichever side of the knot an iterate lands on, Newton sees the two
//! multipliers carried, not swapped (an assignment by "current" and
//! "other" swaps them each time an iterate crosses the knot, the period-2
//! cycle M4 names).  A spline is C^2: it has no convex knot and its second
//! row never has a line.

#![expect(
    clippy::many_single_char_names,
    reason = "the derivation's symbols (Z.0-derive sections 3 and 5): x, y, f, s, n, w, g, a, b"
)]

use crate::Error;

/// Relative: a linear table's knot whose two slopes differ by no more than
/// this times the larger's size is no knot (neither convex nor concave;
/// rung AJ.9, GitHub #12, triage 0016).  A row written to `d` significant
/// digits moves by up to `0.5e-(d-1)` of itself, so a piece's chord slope
/// moves by about that times `|y| / |dy| + |x| / |dx|`: #12's seam, rows to
/// 12 digits on a piece 0.015 rad long at `q_a` 0.19, is 2.13e-11, under
/// this by 47 times; 12-digit rows (5e-12 of themselves) stay under it on
/// pieces down to a hundredth of their coordinate and their value (`2 x
/// 100 x 5e-12`).  A real corner it reads as none turns by under
/// 1e-9 of its slope: its two lines part by under `1e-9 |f'| dx` across a
/// piece `dx`, 3e-10 rad on #12's slope-20 face, under any part's
/// tolerance.  No shipped table has a knot in (0, 1e-9] (AJ.0's audit,
/// query (c)), so none reads differently.
pub const KNOT_SLOPE_ROUNDOFF: f64 = 1e-9;

/// A law compiled for the step (rung Z.3): the table, its moments, its
/// two coordinates and its sense.
#[derive(Clone, Debug)]
pub struct Law {
    /// The scene's name.
    pub name: String,
    /// Body a's coordinate (its index in q): the cam, the wheel.
    pub a: usize,
    /// Body b's coordinate: the follower, the pawl.
    pub b: usize,
    /// The sense, s: +1 for `">="`, -1 for `"<="`.
    pub s: f64,
    /// The knots `x_i` (`q_a`), strictly increasing, two or more.
    pub x: Vec<f64>,
    /// The values `y_i` (f).
    pub y: Vec<f64>,
    /// The moments `M_i = f''(x_i)`: zero on a linear table; the spline's
    /// (natural, or periodic with `M_n = M_0`).
    pub m: Vec<f64>,
    /// The period (the table's span, its ends equal), or none.
    pub period: Option<f64>,
    /// Whether the table is the spline through its rows.
    pub spline: bool,
    /// Body a's and body b's indices among the model's bodies (rung Z.4):
    /// whose columns carry the point (`Model::laws` sets them; 0 and 0 for
    /// a law built alone, which has no friction).
    pub bodies: (usize, usize),
    /// The contact's point on body b, in its frame (rung Z.4, the owner's
    /// ruling 4 (a)): what the friction row's direction and its bound read.
    pub point: Option<involve_geom::num::V3>,
    /// The friction coefficient at the point (rung Z.4): the law's own
    /// `mu`, else the friction table's for the two bodies' materials
    /// (`Scene::law_mu`); 0 without a point, and then the law has no
    /// friction.
    pub mu: f64,
}

/// One row's line at an evaluation: the piece (its global index), its
/// value and slope at `q_a`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    /// The piece's global index: its index in the table plus the piece
    /// count times the periodic wraps (0 for a table without a period; -1
    /// below its first row and n past its last, the end pieces extended).
    pub piece: i64,
    /// The line's (or the table's) value at `q_a`: f.
    pub f: f64,
    /// Its slope there: f'.
    pub fp: f64,
    /// The table's f'' there (zero on a line, and on a linear table).
    pub fpp: f64,
}

/// A law at `(q_a, q_b)`: the piece holding `q_a`, the table there, and
/// the two rows' lines (by the parity of their pieces, [`Law`]'s module doc).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LawAt {
    /// The table at `q_a`: the piece holding it, f, f', f''.
    pub at: Line,
    /// The law's gap, `s (q_b - f(q_a))`.
    pub gap: f64,
    /// Each row's line, the even piece's then the odd's: the table's
    /// piece's at its parity, the neighbour across a convex knot (or none)
    /// at the other.
    pub rows: [Option<Line>; 2],
}

impl LawAt {
    /// Row j's gap, `s (q_b - L_j(q_a))`, and its slope `f'_j` (None: no
    /// line).
    #[must_use]
    pub fn row(&self, j: usize, s: f64, q_b: f64) -> Option<(f64, f64)> {
        self.rows[j].map(|l| (s * (q_b - l.f), l.fp))
    }
}

impl Law {
    /// A law from its scene entry, its two coordinates given (rung Z.3):
    /// the spline's moments solved once.
    ///
    /// # Errors
    ///
    /// A table the reader would refuse (fewer than two rows, `q_a` not
    /// strictly increasing, an open periodic table), for a scene built in
    /// code; each named at the law.
    pub fn new(
        l: &involve_scene::tendons::TendonLaw,
        at: &str,
        a: usize,
        b: usize,
    ) -> Result<Law, Error> {
        let x: Vec<f64> = l.profile.iter().map(|r| r[0]).collect();
        let y: Vec<f64> = l.profile.iter().map(|r| r[1]).collect();
        // the reader's form (rung AK.10): the profile's path, what it holds, and the fix
        let refuse = |found: String, why: &str, adjust: String| {
            Err(crate::refuse(format!("{at}.profile"), found, why, adjust))
        };
        if x.len() < 2 {
            return refuse(
                format!("{} rows", x.len()),
                "a table of two rows or more",
                "give `profile` two rows [q_a, q_b] or more".to_string(),
            );
        }
        if let Some(k) = x
            .windows(2)
            .position(|w| w[1].partial_cmp(&w[0]) != Some(std::cmp::Ordering::Greater))
        {
            return refuse(
                format!(
                    "row {} at q_a {} after row {k} at {}",
                    k + 1,
                    x[k + 1],
                    x[k]
                ),
                "q_a strictly increasing down the table",
                format!(
                    "order the rows by q_a and drop a repeated one (rows {k} and {})",
                    k + 1
                ),
            );
        }
        let n = x.len() - 1;
        if l.period.is_some() && (y[n] - y[0]).abs() > 0.0 {
            return refuse(
                format!("a last row's f {} and a first's {}", y[n], y[0]),
                "a periodic table that closes, its last row's f its first's",
                format!(
                    "set the last row's q_b to {}, the first's, or remove `period`",
                    y[0]
                ),
            );
        }
        let spline = l.interp == involve_scene::tendons::LawInterp::Spline;
        let m = match (spline, l.period) {
            (false, _) => vec![0.0; n + 1],
            (true, None) => natural_moments(&x, &y),
            (true, Some(_)) => periodic_moments(&x, &y),
        };
        Ok(Law {
            name: l.name.clone(),
            a,
            b,
            s: l.sense.sign(),
            x,
            y,
            m,
            // the span itself: the reader holds the period to it within a rounding, and the
            // wrap must close the table exactly
            period: l.period.map(|_| l.span()),
            spline,
            bodies: (0, 0),
            point: l.point,
            mu: 0.0,
        })
    }

    /// The table's piece count, n (its rows less one).
    #[must_use]
    pub fn pieces(&self) -> usize {
        self.x.len() - 1
    }

    /// `q_a` wrapped into the table, and the wraps taken (0 without a
    /// period): `x = q - w P` in `[x_0, x_0 + P)` but for the rounding of
    /// the subtraction, which lands on the seam's other side by an ulp at
    /// most (f and f' are continuous there, the table being closed).
    #[must_use]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a wrap count from floor of a finite ratio; `as` saturates"
    )]
    pub fn wrap(&self, q: f64) -> (f64, i64) {
        match self.period {
            None => (q, 0),
            Some(p) => {
                let w = ((q - self.x[0]) / p).floor();
                (q - w * p, w as i64)
            }
        }
    }

    /// The piece of the table holding the wrapped `x`: i with `x_i <= x <
    /// x_{i+1}`, the last piece holding its own end; -1 below the first row
    /// and n past the last, for a table without a period.
    #[must_use]
    #[expect(
        clippy::cast_possible_wrap,
        reason = "a piece index, under LAW_ROWS (1024)"
    )]
    pub fn local_piece(&self, x: f64) -> i64 {
        let n = self.pieces();
        if self.period.is_none() {
            if x < self.x[0] {
                return -1;
            }
            if x > self.x[n] {
                return n as i64;
            }
        }
        let k = self.x.partition_point(|&xi| xi <= x);
        k.saturating_sub(1).min(n - 1) as i64
    }

    /// Piece i's polynomial at x (past its ends too: a linear piece's
    /// line extended): f, f', f'' (Z.0 section 5).
    #[must_use]
    pub fn on(&self, i: usize, x: f64) -> (f64, f64, f64) {
        let (x0, x1) = (self.x[i], self.x[i + 1]);
        self.on_from(i, (x1 - x, x - x0))
    }

    /// Piece i's polynomial at the point `(x_{i+1} - x, x - x_i)` from its
    /// two ends (rung Z.4, attempt 3: the periodic line reads them from the
    /// reduced `q_a` and its rounding error, [`Law::line`]).
    fn on_from(&self, i: usize, (a, b): (f64, f64)) -> (f64, f64, f64) {
        let (x0, x1, y0, y1) = (self.x[i], self.x[i + 1], self.y[i], self.y[i + 1]);
        let (m0, m1) = (self.m[i], self.m[i + 1]);
        let d = x1 - x0;
        let f = m0 * a * a * a / (6.0 * d)
            + m1 * b * b * b / (6.0 * d)
            + (y0 / d - m0 * d / 6.0) * a
            + (y1 / d - m1 * d / 6.0) * b;
        let fp =
            -m0 * a * a / (2.0 * d) + m1 * b * b / (2.0 * d) + (y1 - y0) / d - (m1 - m0) * d / 6.0;
        let fpp = (m0 * a + m1 * b) / d;
        (f, fp, fpp)
    }

    /// The line of global piece `g` at `q_a` (unwrapped by its own wraps):
    /// within the table, piece `g mod n`'s polynomial at `q - w P`; below
    /// or past a table without a period, its end piece's tangent at the end
    /// row, extended.
    #[must_use]
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap,
        clippy::cast_precision_loss,
        reason = "piece indices under LAW_ROWS and wrap counts, each exact in an f64"
    )]
    pub fn line(&self, g: i64, q: f64) -> Line {
        let n = self.pieces() as i64;
        let piece = g;
        match self.period {
            Some(p) => {
                let (i, w) = (g.rem_euclid(n), g.div_euclid(n));
                let i = i as usize;
                // Cody and Waite's reduction (rung Z.4, attempt 3): `q - w P` as the pair (x,
                // e) whose sum is it exactly (Knuth's TwoSum on q and -w P, the product's own
                // error by fma), and the piece's two distances from the pair, each exact
                // where x is within a factor of two of its knot (Sterbenz).  Rounded to x
                // alone, the line read q_a in steps of ulp(x), not of ulp(q_a): ratchet_hold's
                // wheel at -0.00473 rad (ulp 8.7e-19) reduced to 0.51887 (ulp 1.1e-16), and
                // the face's slope of 40 over gam made a staircase of 2.8e-8 in the row that
                // no double of the rate could step under (attempt 2's chain B, stopped at the
                // halvings' floor with its residual on that staircase)
                let wp = w as f64 * p;
                let wp_err = (w as f64).mul_add(p, -wp);
                let x = q - wp;
                let back = x - q;
                let e = (q - (x - back)) + (-wp - back) - wp_err;
                let (x0, x1) = (self.x[i], self.x[i + 1]);
                let (f, fp, fpp) = self.on_from(i, ((x1 - x) - e, (x - x0) + e));
                Line { piece, f, fp, fpp }
            }
            None if g < 0 || g >= n => {
                let (i, k) = if g < 0 { (0, 0) } else { (n - 1, n) };
                let xk = self.x[k as usize];
                let (f, fp, _) = self.on(i as usize, xk);
                Line {
                    piece,
                    f: f + fp * (q - xk),
                    fp,
                    fpp: 0.0,
                }
            }
            None => {
                let (f, fp, fpp) = self.on(g as usize, q);
                Line { piece, f, fp, fpp }
            }
        }
    }

    /// Knot `g`, the one between global pieces `g - 1` and `g`: its row's
    /// index in the table and its `q_a` (unwrapped by its wraps under a
    /// period); None past the ends of a table without a period, which has
    /// knots 0 to n only (rung Z.4: rung Z.3's verify, note 6, found knot n
    /// of such a table read as knot 0, `n mod n`).
    #[must_use]
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap,
        clippy::cast_precision_loss,
        reason = "piece indices under LAW_ROWS and wrap counts, each exact in an f64"
    )]
    pub fn knot(&self, g: i64) -> Option<(usize, f64)> {
        let n = self.pieces() as i64;
        match self.period {
            Some(p) => {
                let (i, w) = (g.rem_euclid(n) as usize, g.div_euclid(n));
                Some((i, self.x[i] + w as f64 * p))
            }
            None if (0..=n).contains(&g) => Some((g as usize, self.x[g as usize])),
            None => None,
        }
    }

    /// Whether the knot between global pieces `g - 1` and `g` is convex for
    /// the law's side: a linear table's corner where `s (f'_right -
    /// f'_left) > 0`, both pieces the table's (a table without a period
    /// has no knot at its ends), and the change more than roundoff
    /// (`Law::turn`, rung AJ.9).  A spline has none (it is C^1).
    #[must_use]
    pub fn convex(&self, g: i64) -> bool {
        self.turn(g) > 0.0
    }

    /// Whether the knot between global pieces `g - 1` and `g` is a crest
    /// for the law's side: a linear table's corner where `s (f'_right -
    /// f'_left) < 0`, the follower's side of it a convex region's outside
    /// (a ratchet tooth's tip, a polyline cam's corner), which a chord
    /// between two points on the follower's side can pass below; the
    /// change more than roundoff (`Law::turn`, rung AJ.9).
    #[must_use]
    pub fn concave(&self, g: i64) -> bool {
        self.turn(g) < 0.0
    }

    /// The knot between global pieces `g - 1` and `g` for the law's side:
    /// `s (f'_right - f'_left)`, or 0 where there is no knot: on a spline,
    /// at a table's ends without a period, and (rung AJ.9, GitHub #12) where
    /// the slopes differ by no more than [`KNOT_SLOPE_ROUNDOFF`] of the
    /// larger's size.  Two rows written to 12 digits on one straight face
    /// differ there by roundoff (#12's seam: 19.99999999957395 against 20,
    /// 2.13e-11 relative), and the sign test read it as a convex knot,
    /// whose second row, the next piece's line, lay 1.78e-12 rad under the
    /// table: two rows nearly coincident, the step's residual growing with
    /// each halving to its stop (triage 0016).  Under the threshold the
    /// knot is neither convex nor concave, as rows exactly collinear always
    /// were: the table and its value are as written, only the knot's
    /// reading moves.
    #[expect(clippy::cast_possible_wrap, reason = "a piece count under LAW_ROWS")]
    fn turn(&self, g: i64) -> f64 {
        let n = self.pieces() as i64;
        if self.spline || (self.period.is_none() && (g <= 0 || g >= n)) {
            return 0.0;
        }
        let (l, r) = (self.slope(g - 1), self.slope(g));
        if (r - l).abs() <= KNOT_SLOPE_ROUNDOFF * l.abs().max(r.abs()) {
            return 0.0;
        }
        self.s * (r - l)
    }

    /// A linear table's global piece's slope, its chord's.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        reason = "piece indices under LAW_ROWS"
    )]
    fn slope(&self, g: i64) -> f64 {
        let i = g.rem_euclid(self.pieces() as i64) as usize;
        (self.y[i + 1] - self.y[i]) / (self.x[i + 1] - self.x[i])
    }

    /// The law at `(q_a, q_b)` ([`LawAt`]).
    #[must_use]
    #[expect(
        clippy::cast_possible_wrap,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "piece indices under LAW_ROWS and wrap counts"
    )]
    pub fn at(&self, qa: f64, qb: f64) -> LawAt {
        let n = self.pieces() as i64;
        let (x, w) = self.wrap(qa);
        let g = self.local_piece(x) + n * w;
        let at = self.line(g, qa);
        // the neighbour across the nearer convex end of the piece (none on a spline)
        let other = if self.spline {
            None
        } else {
            let (lo, hi) = (self.convex(g), self.convex(g + 1));
            // the piece's own index in the table (a table without a period: its end piece's
            // past either end)
            let i = if self.period.is_some() {
                g.rem_euclid(n)
            } else {
                g.clamp(0, n - 1)
            } as usize;
            let near_lo = (x - self.x[i]).abs() <= (self.x[i + 1] - x).abs();
            match (lo, hi) {
                (true, true) if near_lo => Some(g - 1),
                (true | false, true) => Some(g + 1),
                (true, false) => Some(g - 1),
                (false, false) => None,
            }
        };
        let mut rows = [None, None];
        let parity = |g: i64| g.rem_euclid(2) as usize;
        rows[parity(g)] = Some(at);
        if let Some(o) = other {
            rows[parity(o)] = Some(self.line(o, qa));
        }
        LawAt {
            at,
            gap: self.s * (qb - at.f),
            rows,
        }
    }
}

/// A natural cubic spline's moments through `(x, y)` (Z.0 section 5): `M_0
/// = M_n = 0` and, at each interior knot, `h_{i-1} M_{i-1} + 2 (h_{i-1} +
/// h_i) M_i + h_i M_{i+1} = 6 (s_i - s_{i-1})`, `s_i` piece i's chord
/// slope; tridiagonal and diagonally dominant, so the elimination down and
/// back needs no pivoting.  Two rows: a line, every moment zero.
#[must_use]
pub fn natural_moments(x: &[f64], y: &[f64]) -> Vec<f64> {
    let n = x.len() - 1;
    let w: Vec<f64> = x.windows(2).map(|p| p[1] - p[0]).collect();
    let s: Vec<f64> = (0..n).map(|i| (y[i + 1] - y[i]) / w[i]).collect();
    let mut m = vec![0.0; n + 1];
    if n < 2 {
        return m;
    }
    // the interior unknowns M_1..M_{n-1}: sub w[i-1], diagonal 2 (w[i-1] + w[i]), super w[i]
    let sub: Vec<f64> = (1..n).map(|i| w[i - 1]).collect();
    let diag: Vec<f64> = (1..n).map(|i| 2.0 * (w[i - 1] + w[i])).collect();
    let sup: Vec<f64> = (1..n).map(|i| w[i]).collect();
    let rhs: Vec<f64> = (1..n).map(|i| 6.0 * (s[i] - s[i - 1])).collect();
    let inner = thomas(&sub, &diag, &sup, &rhs);
    m[1..n].copy_from_slice(&inner);
    m
}

/// A periodic cubic spline's moments through a closed table `(x, y)`, `y_n
/// = y_0` (Z.0 section 5): the interior equations at every knot i = 0..n-1,
/// indices mod n (`h_{-1} = h_{n-1}`), a cyclic tridiagonal system that is
/// diagonally dominant; `M_n = M_0`.  Solved by Sherman and Morrison over
/// `thomas` (the corners as one rank-one update: Press et al., *Numerical
/// Recipes*, section 2.7), and directly for one or two pieces, where the
/// corners fall on the band.
#[must_use]
pub fn periodic_moments(x: &[f64], y: &[f64]) -> Vec<f64> {
    let n = x.len() - 1;
    let w: Vec<f64> = x.windows(2).map(|p| p[1] - p[0]).collect();
    let s: Vec<f64> = (0..n).map(|i| (y[i + 1] - y[i]) / w[i]).collect();
    let prev = |i: usize| (i + n - 1) % n;
    let rhs: Vec<f64> = (0..n).map(|i| 6.0 * (s[i] - s[prev(i)])).collect();
    let diag: Vec<f64> = (0..n).map(|i| 2.0 * (w[prev(i)] + w[i])).collect();
    let mut m = vec![0.0; n + 1];
    match n {
        // one piece of a closed table is a constant: f'' = 0
        1 => {}
        // two pieces: M_0 (2 (w1 + w0)) + M_1 (w1 + w0) = r_0, M_0 (w0 + w1) + M_1 (2 (w0 + w1)) =
        // r_1, the corners on the band
        2 => {
            let (a, b) = (diag[0], w[0] + w[1]);
            let (c, d) = (w[0] + w[1], diag[1]);
            let det = a * d - b * c;
            m[0] = (rhs[0] * d - b * rhs[1]) / det;
            m[1] = (a * rhs[1] - c * rhs[0]) / det;
        }
        _ => {
            // row i: w[i-1] M_{i-1} + diag[i] M_i + w[i] M_{i+1}; the corners: row 0's M_{n-1}
            // (w[n-1]) and row n-1's M_0 (w[n-1])
            let corner = w[n - 1];
            let gamma = -diag[0];
            let mut d = diag.clone();
            d[0] -= gamma;
            d[n - 1] -= corner * corner / gamma;
            let sub: Vec<f64> = (1..n).map(|i| w[i - 1]).collect();
            let sup: Vec<f64> = (0..n - 1).map(|i| w[i]).collect();
            let mut below = vec![0.0];
            below.extend_from_slice(&sub);
            let mut above = sup;
            above.push(0.0);
            let xs = thomas(&below, &d, &above, &rhs);
            let mut u = vec![0.0; n];
            u[0] = gamma;
            u[n - 1] = corner;
            let z = thomas(&below, &d, &above, &u);
            // v = (1, 0, ..., 0, corner / gamma)
            let fact =
                (xs[0] + corner * xs[n - 1] / gamma) / (1.0 + z[0] + corner * z[n - 1] / gamma);
            for i in 0..n {
                m[i] = xs[i] - fact * z[i];
            }
        }
    }
    m[n] = m[0];
    m
}

/// A tridiagonal system's solution by elimination down and back (Thomas):
/// row i is `sub[i] u_{i-1} + diag[i] u_i + sup[i] u_{i+1} = rhs[i]`,
/// `sub[0]` and `sup[n-1]` unread.  No pivoting: every system here is
/// diagonally dominant.
fn thomas(sub: &[f64], diag: &[f64], sup: &[f64], rhs: &[f64]) -> Vec<f64> {
    let n = diag.len();
    let (mut c, mut r) = (vec![0.0; n], vec![0.0; n]);
    for i in 0..n {
        let (below_c, below_r) = if i == 0 {
            (0.0, 0.0)
        } else {
            (c[i - 1], r[i - 1])
        };
        let lo = if i == 0 { 0.0 } else { sub[i] };
        let piv = diag[i] - lo * below_c;
        c[i] = if i + 1 < n { sup[i] / piv } else { 0.0 };
        r[i] = (rhs[i] - lo * below_r) / piv;
    }
    let mut u = vec![0.0; n];
    for i in (0..n).rev() {
        u[i] = r[i] - if i + 1 < n { c[i] * u[i + 1] } else { 0.0 };
    }
    u
}

/// The friction row's geometry at a law's point (rung Z.4; Z.0's sections
/// 4.1 and 4.3), over the law's two coordinates `(q_a, q_b)`: b's point
/// slides on a's surface along `t = f' e - u` (the profile's tangent in a's
/// frame), `e = dp/dq_b` b's motion there per unit `q_b`, u a's material
/// motion there per unit `q_a`; the slip rate `v_t = t^ . (e qdot_b - u
/// qdot_a) = J_t . qdot`, and the contact's normal force per unit of the
/// law's multiplier `kappa = |t| / |e x u|` (`1 / cos` of the pressure
/// angle).  Each with its derivatives over `(q_a, q_b)`, in closed form:
/// f' moves with `q_a` by f'', and e and u with `q_b` by e' and u' (each
/// body's column is affine in the point, so its derivative along b's
/// motion is its linear part applied to e).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Slip {
    /// `J_t = (-t^.u, t^.e)`: the slip rate per unit rate of each
    /// coordinate (m per rad or m per m).
    pub j: [f64; 2],
    /// `dj[i][k] = dJ_t[i] / dq[k]`, i and k over (`q_a`, `q_b`).
    pub dj: [[f64; 2]; 2],
    /// `kappa = |t| / |e x u|`: the normal force per unit multiplier.
    pub kappa: f64,
    /// `dkappa / dq[k]`.
    pub dkappa: [f64; 2],
    /// The unit tangent `t^` in the world: the friction force on b is `f
    /// t^`, on a `-f t^`.
    pub t: involve_geom::num::V3,
    /// `T = |t| = J_t[a] + f' J_t[b]` (rung Z.4, attempt 2): the slip per
    /// unit rate of `q_a` with b held on the profile (`v_b = f' v_a`), the
    /// kinematic slip's factor where one coordinate alone is free.
    pub tn: f64,
    /// `dT / dq[k]`: `f'' J_t[b]` over `q_a`, `t^ . (f' e' - u')` over `q_b`.
    pub dtn: [f64; 2],
    /// The f' and f'' it was made from (rung Z.4, attempt 3): the slope of
    /// the line the contact is on, which the kinematic slip's factor reads.
    pub fp: f64,
    /// f'' there.
    pub fpp: f64,
}

/// [`Slip`] at a law's point from the table's f' and f'' there, b's
/// motion e and a's u at the point, and their derivatives along `q_b`
/// (`de`, `du`; neither moves with `q_a`: the point is b's, and a's own
/// axis does not turn with a's coordinate).
#[must_use]
#[expect(
    clippy::similar_names,
    reason = "the derivation's symbols (Z.0-derive section 4): e, u, t, c, their norms and the \
              four dJ_i/dq_k"
)]
pub fn slip(
    (fp, fpp): (f64, f64),
    (e, u): (involve_geom::num::V3, involve_geom::num::V3),
    (de, du): (involve_geom::num::V3, involve_geom::num::V3),
) -> Slip {
    use involve_geom::num::{add, cross, dot, norm, scale, sub};
    let t = sub(scale(fp, e), u);
    let tn = norm(t);
    let th = scale(1.0 / tn, t);
    let c = cross(e, u);
    let cn = norm(c);
    let ch = scale(1.0 / cn, c);
    let (ja, jb) = (-dot(th, u), dot(th, e));
    // over q_a: t moves by f'' e
    let dja_a = -fpp * (dot(e, u) + ja * jb) / tn;
    let djb_a = fpp * (dot(e, e) - jb * jb) / tn;
    let dk_a = fpp * jb / cn;
    // over q_b: e by de, u by du, t by f' de - du
    let tp = sub(scale(fp, de), du);
    let dtn = dot(th, tp);
    let dth = scale(1.0 / tn, sub(tp, scale(dtn, th)));
    let dja_b = -(dot(dth, u) + dot(th, du));
    let djb_b = dot(dth, e) + dot(th, de);
    let dcn = dot(ch, add(cross(de, u), cross(e, du)));
    let dk_b = (dtn * cn - tn * dcn) / (cn * cn);
    Slip {
        j: [ja, jb],
        dj: [[dja_a, dja_b], [djb_a, djb_b]],
        kappa: tn / cn,
        dkappa: [dk_a, dk_b],
        t: th,
        tn,
        dtn: [fpp * jb, dtn],
        fp,
        fpp,
    }
}

#[cfg(test)]
mod tests {
    use super::{KNOT_SLOPE_ROUNDOFF, Law};

    /// A linear law of sense `s` on `rows`, alone (no bodies, no point),
    /// with a period of the rows' span or none.
    fn linear(rows: &[[f64; 2]], s: f64, periodic: bool) -> Law {
        let x: Vec<f64> = rows.iter().map(|r| r[0]).collect();
        let span = x[x.len() - 1] - x[0];
        Law {
            name: "law".into(),
            a: 0,
            b: 1,
            s,
            y: rows.iter().map(|r| r[1]).collect(),
            m: vec![0.0; x.len()],
            x,
            period: periodic.then_some(span),
            spline: false,
            bodies: (0, 0),
            point: None,
            mu: 0.0,
        }
    }

    /// The relative slope change at knot `g` (`|r - l| / max(|l|, |r|)`).
    fn change(l: &Law, g: i64) -> f64 {
        let (a, b) = (l.slope(g - 1), l.slope(g));
        (b - a).abs() / a.abs().max(b.abs())
    }

    /// Rung AJ.9 (GitHub #12, triage 0016): the probe's `entry` law, a
    /// periodic table whose seam lies in the middle of its slope-20 lock
    /// face, its last row written to 12 digits, has no knot at the seam
    /// (it read as convex, its second row 1.78e-12 rad under the table, and
    /// the run stopped at 0.688 s); the scene's `exit` law's roundoff knot
    /// at row 2 is none either.  A real corner at the seam (slope 25 or 15,
    /// the triage's probes that ran) is still a knot, and the table's own
    /// corners keep their kinds.
    #[test]
    fn a_law_knot_whose_slope_changes_by_roundoff_is_no_knot() {
        let period = 0.209_439_510_239_319_53;
        let entry = linear(
            &[
                [0.0, 0.0],
                [0.0015, 0.03],
                [0.0815, 0.08],
                [0.1005, -0.3],
                [0.194_439_510_239, -0.3],
                [period, 0.0],
            ],
            1.0,
            true,
        );
        let n = 5;
        // the seam is knot 0 (and n, a wrap on): pieces n - 1 and 0
        let seam = change(&entry, 0);
        println!(
            "entry's seam: slopes {} and {}, change {seam:.3e} relative",
            entry.slope(-1),
            entry.slope(0)
        );
        assert!(seam > 0.0 && seam <= KNOT_SLOPE_ROUNDOFF, "{seam:e}");
        for g in [0, n, -n] {
            assert!(
                !entry.convex(g) && !entry.concave(g),
                "the seam at knot {g}"
            );
        }
        // the table's own corners: 1 and 3 are crests (the slope falls), 2 and 4 feet
        assert!(entry.concave(1) && entry.concave(2) && entry.convex(3) && entry.convex(4));
        // no second row across the seam: on piece 0 (its other end a crest) one row holds the
        // face; on the last piece the other row is the foot's, across its lower end
        for qa in [0.0, 1e-4, 1e-3] {
            let at = entry.at(qa, 0.0);
            assert_eq!(
                at.rows.iter().filter(|r| r.is_some()).count(),
                1,
                "q_a {qa}"
            );
        }
        for qa in [-1e-4, period - 1e-4] {
            let at = entry.at(qa, 0.0);
            let other: Vec<i64> = at
                .rows
                .iter()
                .flatten()
                .map(|r| r.piece)
                .filter(|&p| p != at.at.piece)
                .collect();
            assert_eq!(other, [at.at.piece - 1], "q_a {qa}");
        }
        // a real corner at the seam: the first piece's slope 25 or 15 against 20
        for (f1, kind) in [(0.0375, "convex"), (0.0225, "concave")] {
            let mut real = entry.clone();
            real.y[1] = f1;
            let c = change(&real, 0);
            println!("seam with slope {}: change {c:.3e}, {kind}", real.slope(0));
            assert_eq!(
                (real.convex(0), real.concave(0)),
                (kind == "convex", kind == "concave")
            );
        }
        // the scene's exit law ("<="), row 2 within its slope -20 face by roundoff
        let exit = linear(
            &[
                [0.0, 0.3],
                [0.089_719_755_12, 0.3],
                [0.104_719_755_12, 0.0],
                [0.106_219_755_12, -0.03],
                [0.186_219_755_12, -0.08],
                [0.205_219_755_12, 0.3],
                [period, 0.3],
            ],
            -1.0,
            true,
        );
        let row2 = change(&exit, 2);
        println!(
            "exit's row 2: slopes {} and {}, change {row2:.3e} relative",
            exit.slope(1),
            exit.slope(2)
        );
        assert!(row2 > 0.0 && row2 <= KNOT_SLOPE_ROUNDOFF, "{row2:e}");
        assert!(!exit.convex(2) && !exit.concave(2));
        // "<=": the high flat's edge (slope 0 to -20) is a foot for its side, the face's top a crest
        assert!(exit.convex(1) && exit.concave(4));
    }
}
