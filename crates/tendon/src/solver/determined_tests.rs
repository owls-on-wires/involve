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
