//! The route check's kept candidate lists (1.26.0): a span's faces
//! taken from the list it kept since the last check are a fresh query's,
//! after a check with no motion, after one with motion inside the list's
//! skin (the list kept) and after one past it (the list rebuilt).
//!
//! Held on mk2's nine meshes (the golden L5 runs' own, the scene the
//! route check spends 7.74 % of its cycle in, measured in 1.26.0), with
//! segments of every kind the check makes: through a body and clear of
//! it, from a face's centre (a span leaving its hole), along an edge and
//! through a vertex (where a slab test grazes a box), and as long as the
//! mesh's box.  Equal means the same faces in the same order for every
//! piece, and the same crossings, bit for bit, as
//! `segment_hits_chunked`'s walk from the root.
#![allow(
    clippy::expect_used,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::PathBuf;

use involve_geom::mesh::KEPT_SKIN_PIECES;
use involve_geom::{KeptFaces, MeshQuery};
use involve_scene::load_stl;

type V3 = [f64; 3];

/// mk2's meshes, as the route monitor loads them (`from_arrays`).
fn meshes() -> Vec<(String, MeshQuery)> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/golden/L5/meshes");
    let mut names: Vec<PathBuf> = std::fs::read_dir(&dir)
        .expect("the L5 meshes")
        .map(|e| e.expect("an entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "stl"))
        .collect();
    names.sort();
    assert_eq!(names.len(), 9, "mk2's nine meshes in {}", dir.display());
    names
        .iter()
        .map(|p| {
            let m = load_stl(p).expect("the STL loads");
            (
                p.file_name()
                    .map_or(String::new(), |n| n.to_string_lossy().into()),
                MeshQuery::from_arrays(&m.vertices, &m.faces),
            )
        })
        .collect()
}

/// A fixed sequence of numbers in [0, 1) (a 64-bit LCG, Knuth's MMIX).
struct Lcg(u64);

impl Lcg {
    #[expect(clippy::cast_precision_loss, reason = "53 random bits, exact in f64")]
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    fn in_box(&mut self, lo: V3, hi: V3, pad: f64) -> V3 {
        std::array::from_fn(|k| lo[k] - pad + self.next() * (hi[k] - lo[k] + 2.0 * pad))
    }

    /// A move of at most `r` on each axis.
    fn moved(&mut self, p: V3, r: f64) -> V3 {
        std::array::from_fn(|k| p[k] + r * (2.0 * self.next() - 1.0))
    }
}

/// The segments the test asks of a mesh: random through its box, from
/// face centres, along edges, through vertices, and the box's diagonal.
#[expect(
    clippy::many_single_char_names,
    reason = "segments, faces and their corners, as the mesh query names them"
)]
fn segments(mq: &MeshQuery, rng: &mut Lcg) -> Vec<(V3, V3)> {
    let (lo, hi) = mq.bbox;
    let diag = (0..3).map(|k| (hi[k] - lo[k]).powi(2)).sum::<f64>().sqrt();
    let mut s = Vec::new();
    for _ in 0..24 {
        s.push((
            rng.in_box(lo, hi, 0.2 * diag),
            rng.in_box(lo, hi, 0.2 * diag),
        ));
    }
    let n = mq.faces.len();
    for k in 0..12 {
        let f = &mq.tri[(k * 7919) % n];
        let c: V3 = std::array::from_fn(|i| (f[0][i] + f[1][i] + f[2][i]) / 3.0);
        s.push((c, rng.in_box(lo, hi, 0.1 * diag)));
        // along the face's edge, a little past both its ends
        let e: V3 = std::array::from_fn(|i| f[1][i] - f[0][i]);
        s.push((
            std::array::from_fn(|i| f[0][i] - 0.5 * e[i]),
            std::array::from_fn(|i| f[1][i] + 0.5 * e[i]),
        ));
        // through a vertex from outside the box
        s.push((f[2], rng.in_box(lo, hi, 0.5 * diag)));
    }
    s.push((lo, hi));
    s
}

#[test]
fn the_kept_candidates_are_a_fresh_querys_with_and_without_motion() {
    // the route monitor's lists (the default skin, none): kept through a
    // check with no motion, rebuilt at any motion
    assert!(
        KEPT_SKIN_PIECES.to_bits() == 0f64.to_bits(),
        "the default skin is none (D4)"
    );
    let mut rng = Lcg(0x05ee_da19);
    let (mut compared, mut nonempty) = (0usize, 0usize);
    for (name, mq) in meshes() {
        let tiny = 1e-3 * mq.piece();
        for (a, b) in segments(&mq, &mut rng) {
            let mut kept = KeptFaces::default();
            assert!(kept.skin(&mq).to_bits() == 0f64.to_bits());
            // the first check: the list built
            let got = mq.kept_piece_faces(a, b, &mut kept);
            assert_eq!(got, mq.piece_faces(a, b), "{name}: built, {a:?} -> {b:?}");
            assert_eq!(kept.builds, 1, "{name}: built once");
            // a check with no motion: the list kept, the same candidates
            let got = mq.kept_piece_faces(a, b, &mut kept);
            assert_eq!(got, mq.piece_faces(a, b), "{name}: no motion");
            assert_eq!(kept.builds, 1, "{name}: no motion keeps the list");
            // a check with motion (a thousandth of a piece): rebuilt, a fresh
            // query's candidates
            let (a1, b1) = (rng.moved(a, tiny), rng.moved(b, tiny));
            let got = mq.kept_piece_faces(a1, b1, &mut kept);
            let fresh = mq.piece_faces(a1, b1);
            assert_eq!(got, fresh, "{name}: moved");
            assert_eq!(kept.builds, 2, "{name}: motion rebuilds the list");
            // and no motion again: kept
            let got = mq.kept_piece_faces(a1, b1, &mut kept);
            assert_eq!(got, fresh, "{name}: no motion after motion");
            assert_eq!(kept.builds, 2, "{name}: no motion keeps the rebuilt list");
            compared += fresh.len();
            nonempty += fresh.iter().filter(|p| !p.is_empty()).count();
        }
    }
    // the comparison is not empty: pieces with candidates were met
    assert!(
        compared > 5_000 && nonempty > 100,
        "{compared} pieces, {nonempty} with a face"
    );
}

#[test]
fn a_list_kept_through_motion_inside_its_skin_is_a_fresh_querys() {
    // the mechanism with a skin (one piece, D4's widest): kept through
    // motion inside it, rebuilt past it, every piece's faces a fresh query's
    let mut rng = Lcg(0x05ee_da1a);
    let (mut compared, mut nonempty) = (0usize, 0usize);
    for (name, mq) in meshes() {
        for (a, b) in segments(&mq, &mut rng) {
            let mut kept = KeptFaces::with_skin(1.0);
            let skin = kept.skin(&mq);
            assert!(skin > 0.0);
            let got = mq.kept_piece_faces(a, b, &mut kept);
            assert_eq!(got, mq.piece_faces(a, b), "{name}: built");
            // checks with motion inside the skin: each end within it of the
            // built ends (a fresh move from them each time), the list kept
            for _ in 0..4 {
                let (a1, b1) = (rng.moved(a, 0.999 * skin), rng.moved(b, 0.999 * skin));
                let got = mq.kept_piece_faces(a1, b1, &mut kept);
                let fresh = mq.piece_faces(a1, b1);
                assert_eq!(got, fresh, "{name}: moved inside the skin");
                assert_eq!(
                    kept.builds, 1,
                    "{name}: motion inside the skin keeps the list"
                );
                compared += fresh.len();
                nonempty += fresh.iter().filter(|p| !p.is_empty()).count();
            }
            // a check with motion past the skin: the list rebuilt
            let (a2, b2) = (
                std::array::from_fn(|k| a[k] + 1.5 * skin),
                std::array::from_fn(|k| b[k] - 1.5 * skin),
            );
            let got = mq.kept_piece_faces(a2, b2, &mut kept);
            assert_eq!(got, mq.piece_faces(a2, b2), "{name}: moved past the skin");
            assert_eq!(
                kept.builds, 2,
                "{name}: motion past the skin rebuilds the list"
            );
        }
        // a list built on one mesh and asked of another is rebuilt
        let mut kept = KeptFaces::with_skin(1.0);
        let (lo, hi) = mq.bbox;
        let _ = mq.kept_piece_faces(lo, hi, &mut kept);
        let (_, other) = meshes()
            .into_iter()
            .find(|(n, _)| *n != name)
            .expect("another mesh");
        let got = other.kept_piece_faces(lo, hi, &mut kept);
        assert_eq!(got, other.piece_faces(lo, hi), "{name}: another mesh");
        assert_eq!(kept.builds, 2, "{name}: another mesh rebuilds the list");
    }
    assert!(
        compared > 10_000 && nonempty > 500,
        "{compared} pieces, {nonempty} with a face"
    );
}

#[test]
fn the_kept_crossings_are_segment_hits_chunked_bit_for_bit() {
    let mut rng = Lcg(0x0a19_c405);
    let mut hits = 0usize;
    for pieces in [KEPT_SKIN_PIECES, 0.5] {
        for (name, mq) in meshes() {
            let segs = segments(&mq, &mut rng);
            let mut kept = vec![KeptFaces::with_skin(pieces); segs.len()];
            let skin = kept[0].skin(&mq);
            let drift = if skin > 0.0 {
                skin / 3.0
            } else {
                1e-3 * mq.piece()
            };
            let (mut p0, mut p1): (Vec<V3>, Vec<V3>) = segs.iter().copied().unzip();
            // eight checks, the even segments drifting a third of the skin
            // (a thousandth of a piece with none) a check and the odd ones
            // still: some lists kept, some rebuilt
            for check in 0..8 {
                let got = mq.segment_hits_kept(&p0, &p1, &mut kept);
                let want = mq.segment_hits_chunked(&p0, &p1);
                let bits = |h: &[(usize, u32, f64)]| -> Vec<(usize, u32, u64)> {
                    h.iter().map(|&(i, f, t)| (i, f, t.to_bits())).collect()
                };
                assert_eq!(
                    bits(&got),
                    bits(&want),
                    "{name}, skin {pieces}: check {check}"
                );
                hits += want.len();
                for (i, (a, b)) in p0.iter_mut().zip(p1.iter_mut()).enumerate() {
                    if i % 2 == 0 {
                        *a = rng.moved(*a, drift);
                        *b = rng.moved(*b, drift);
                    }
                }
            }
            assert!(
                kept.iter().any(|k| k.builds > 1) && kept.iter().any(|k| k.builds == 1),
                "{name}, skin {pieces}: some lists kept through all eight checks, some rebuilt"
            );
        }
    }
    assert!(hits > 100, "{hits} crossings compared");
}

#[test]
fn a_segment_that_is_not_finite_is_walked_as_today() {
    let (_, mq) = meshes().remove(0);
    let (lo, hi) = mq.bbox;
    let p0 = vec![lo, [f64::NAN, 0.0, 0.0], lo];
    let p1 = vec![hi, hi, [0.0, f64::NAN, 0.0]];
    let mut kept = vec![KeptFaces::default(); 3];
    let got = mq.segment_hits_kept(&p0, &p1, &mut kept);
    let want = mq.segment_hits_chunked(&p0, &p1);
    assert_eq!(format!("{got:?}"), format!("{want:?}"));
    assert_eq!(kept[0].builds, 1);
    assert_eq!((kept[1].builds, kept[2].builds), (0, 0), "no list for them");
    // a list shorter than the segments: the rest walked from the root
    let got = mq.segment_hits_kept(&p0, &p1, &mut []);
    assert_eq!(format!("{got:?}"), format!("{want:?}"));
}
