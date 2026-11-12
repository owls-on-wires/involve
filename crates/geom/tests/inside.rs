//! `MeshQuery::inside` from a point outside the mesh's box (GOAL.md, the
//! viewer batch: N.1's finding, fixed in N.6).
//!
//! The route monitor's inside test casts its parity ray `RAY_DIR` for the
//! box's diagonal plus 1 mm.  From a point in the box that is past the
//! box's far side; from a point outside it, the ray can stop inside the
//! mesh, cross one face, and call the point inside.  Seen building
//! involve-examples' relay: its drag cord, 20 mm clear of the drum, was
//! reported `route_through_body` (depth inf) at 0.66 s.
//!
//! The reduced case: a closed cube, and a point outside its box placed
//! back along the ray from the cube's centre by a little less than the
//! ray's length, so the old ray ended just inside the cube.  It is
//! outside, by the box alone.  The cube's own centre, and a point outside
//! on the far side (whose ray never meets the cube), keep their answers.

use involve_geom::MeshQuery;
use involve_geom::consts::ROUTE_REACH;
use involve_geom::mesh::RAY_DIR;

/// A closed cube of side `s` with its corner at the origin, outward faces.
fn cube(s: f64) -> MeshQuery {
    let v: Vec<[f64; 3]> = (0..8)
        .map(|k| {
            [
                if k & 1 == 1 { s } else { 0.0 },
                if k & 2 == 2 { s } else { 0.0 },
                if k & 4 == 4 { s } else { 0.0 },
            ]
        })
        .collect();
    let f: Vec<[u32; 3]> = vec![
        [0, 2, 1],
        [1, 2, 3],
        [4, 5, 6],
        [5, 7, 6],
        [0, 1, 4],
        [1, 5, 4],
        [2, 6, 3],
        [3, 6, 7],
        [0, 4, 2],
        [2, 4, 6],
        [1, 3, 5],
        [3, 7, 5],
    ];
    MeshQuery::new(v, f)
}

#[test]
fn a_point_outside_the_box_is_outside() {
    let s = 0.1;
    let mq = cube(s);
    let norm = RAY_DIR.iter().map(|x| x * x).sum::<f64>().sqrt();
    let dir: Vec<f64> = RAY_DIR.iter().map(|x| x / norm).collect();
    // the old ray's length: the box's diagonal plus 1 mm
    let len = s * 3f64.sqrt() + 1e-3;
    let centre = [s / 2.0; 3];
    // back from the centre along the ray by the ray's length less 10 mm: the
    // old ray from here ends 10 mm past the centre, inside the cube
    let back = len - 0.01;
    let p: [f64; 3] = std::array::from_fn(|k| centre[k] - dir[k] * back);
    assert!(p[0] < 0.0, "the point is outside the box: {p:?}");
    // no face within reach, so the parity ray is what decides
    assert!(
        mq.nearest(p, ROUTE_REACH).sd.is_infinite()
            || mq.nearest(p, ROUTE_REACH).sd.abs() > ROUTE_REACH
    );
    let far = [s * 3.0, s / 2.0, s / 2.0];
    let got = mq.inside(&[p, centre, far], ROUTE_REACH);
    assert_eq!(
        got,
        vec![false, true, false],
        "outside, the centre inside, the far side outside"
    );
    // contains (its own ray, long enough from anywhere) agrees
    assert_eq!(mq.contains(&[p, centre, far]), got);
}
