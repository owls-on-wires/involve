//! Rung AM.7's tests of the determined rule's rest band (GitHub #34, triage 0039): a row the
//! fixers' span holds is read back as a combination of the rows added, and its rate resolved to
//! the sum of their resolutions through that combination (`Span::resolution`), whatever the
//! columns' weights; a span that does not keep them (every scene without a fixer, the golden
//! scenes among them) answers 0, the rule of before.

use super::determined::Span;

/// `|a - b|` within a relative `1e-12` of `b`: a few roundings of a two-row Gram-Schmidt.
fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-12 * b.abs()
}

#[test]
fn a_determined_rows_rest_band_is_its_fixers_resolutions_through_its_combination() {
    // two fixers on two free rates, u1 = (1, 0) resolved to d1 and u2 = (1, 1) to d2, the
    // columns weighted (1, 3); the row v = (0, 2) is 2 u2 - 2 u1, so its rate is resolved to
    // 2 d2 + 2 d1
    let (d1, d2) = (1e-3, 1e-2);
    let w = vec![1.0, 3.0];
    let row = |r: [f64; 2]| vec![r[0] * w[0], r[1] * w[1]];
    let mut sp = Span::tracked(w.clone());
    assert!(sp.add_res(row([1.0, 0.0]), 1e-9, d1));
    assert!(sp.add_res(row([1.0, 1.0]), 1e-9, d2));
    let v = row([0.0, 2.0]);
    assert!(sp.spans(v.clone(), 1e-9));
    let band = sp.resolution(v.clone());
    assert!(
        close(band, 2.0 * d2 + 2.0 * d1),
        "{band} against {}",
        2.0 * d2 + 2.0 * d1
    );
    // a row along a fixer reads that fixer's alone, scaled by its share
    let along = sp.resolution(row([3.0, 3.0]));
    assert!(close(along, 3.0 * d2), "{along} against {}", 3.0 * d2);
    // a row the span already holds adds nothing, and leaves the band as it was
    assert!(!sp.add_res(row([2.0, 1.0]), 1e-9, 1.0));
    assert!(close(sp.resolution(v.clone()), band));
    // the same rows in a span that keeps no resolutions: 0, the stick's band and the floor alone
    let mut plain = Span::new(w.clone());
    let _ = plain.add(row([1.0, 0.0]), 1e-9);
    let _ = plain.add(row([1.0, 1.0]), 1e-9);
    assert!(plain.spans(v.clone(), 1e-9));
    assert_eq!(plain.resolution(v).to_bits(), 0.0f64.to_bits());
}

/// GitHub #37 (rung AM.8, triage 0042): the ladder's `determined_pair_at_bound`, two pads on a
/// part's one rate, one at its bound and the other stuck with the rest, run whole through the
/// solver.  A row at its bound is judged again against the fixers and every kept row, and clamped
/// at its bound at its force's sign, so no stick repeats the kept pad's: no least-norm direction
/// (1.26.0: 4292) and no `loop_singular` spell (551).  The pull falls under the bound of the pad at
/// it after the slip (2.0 to 2.02 s), and there the pad at its bound is kept first and its peer
/// determined (the rule's second round).
#[test]
fn a_pad_at_its_bound_beside_a_stuck_peer_takes_no_least_norm_direction() {
    let text = include_str!("../../../../tests/ladders/determined_pair_at_bound/scene.json");
    let sc = involve_scene::Scene::parse(text, None).unwrap();
    let prep = crate::run::prepare(&sc, None, None).unwrap();
    let r = prep.run(
        &mut |_: &super::Solver, _: bool| {},
        &mut |_: &super::Solver| None,
    );
    assert!(r.error.is_none(), "{:?}", r.error);
    let c = r.solver.counters;
    println!(
        "{} steps, {} halved, {} least-norm, {} loop spells",
        c.steps,
        c.halvings,
        c.least_norm,
        r.solver.loop_watch.spells.len()
    );
    assert_eq!(c.least_norm, 0);
    assert!(r.solver.loop_watch.spells.is_empty());
}

/// The combinations kept sparse (1.27.0's close, `Span::combination`): a row with no share in
/// the basis before it, one with one share (the list scaled beside it) and one with two (the
/// dense scratch row) each read back as the rows added combine, against the combination solved
/// by hand.  Over four free rates weighted (1, 2, 1, 0.5): u1 = e0, u2 = e1 (no share), u3 =
/// (1, 1, 1, 0) (shares in both), u4 = (1, 0, 0, 1) (a share in u1's alone); a row (x0, x1,
/// x2, x3) is `(x0 - x2 - x3) u1 + (x1 - x2) u2 + x2 u3 + x3 u4`.
#[test]
fn a_sparse_combination_reads_each_row_as_the_rows_added_combine() {
    let res: [f64; 4] = [1e-3, 2e-3, 5e-3, 7e-3];
    let w = vec![1.0, 2.0, 1.0, 0.5];
    let row = |r: [f64; 4]| r.iter().zip(&w).map(|(x, s)| x * s).collect::<Vec<f64>>();
    let mut sp = Span::tracked(w.clone());
    for (u, dj) in [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [1.0, 1.0, 1.0, 0.0],
        [1.0, 0.0, 0.0, 1.0],
    ]
    .into_iter()
    .zip(res)
    {
        assert!(sp.add_res(row(u), 1e-9, dj));
    }
    for v in [
        [0.0f64, 0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0, 0.0],
        [3.0, -1.0, 2.0, 0.5],
        [-2.0, 4.0, 0.0, -1.5],
    ] {
        let [x0, x1, x2, x3] = v;
        let want = (x0 - x2 - x3).abs() * res[0]
            + (x1 - x2).abs() * res[1]
            + x2.abs() * res[2]
            + x3.abs() * res[3];
        let band = sp.resolution(row(v));
        assert!(close(band, want), "{v:?}: {band} against {want}");
    }
}
