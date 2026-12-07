//! The joints of more than one coordinate (rung AC.3, 1.19.0's item 1; AC.0-derive sections 4
//! and 5): each kind's pose, its own motion, and its point and spin columns per coordinate,
//! against the pose's central differences.  The inputs are the ladder's own scenes
//! (`tests/ladders/gimbal`, `conical_pendulum` and `dropped_part`, their bodies read with the
//! scene crate's JSON reader: the cases are on the ladder's `RED` list, and the conical
//! pendulum's joint damping is a field the scene reads from a later rung) and poses built from
//! fractions of pi; a cylindrical joint, which no ladder case has yet,
//! is the gimbal's platform with its `axis_a` for its axis.
#![expect(
    clippy::unwrap_used,
    clippy::panic,
    clippy::float_cmp,
    clippy::cast_precision_loss,
    clippy::many_single_char_names,
    clippy::needless_range_loop,
    reason = "a test: a failure is the finding, a bit compared is meant to the bit, an index under \
              ten as a float exact; quantities and indices named as in their derivation"
)]

use std::f64::consts::PI;
use std::path::PathBuf;

use involve_geom::chain::{Motion, Tree};
use involve_geom::num::{M3, V3, add, dot, exp, jl, matmul, matvec, norm, scale, sub, transpose};
use involve_geom::pose::{Rotation, Turn};
use involve_geom::{Frame, Joint};
use involve_scene::json::{Json, loads};
use involve_scene::{KINDS, Kind};

/// The step of every central difference here: its truncation `~ H^2 |x'''|` and its rounding
/// `~ eps |x| / H` are both under 1e-10 m for the scenes' sizes (a tenth of a metre).
const H: f64 = 1e-6;
/// A column against its difference: well above both errors, far below any wrong column.
const TOL: f64 = 1e-8;

/// Every body kind, in `KINDS`' order.
const ALL: [Kind; 9] = [
    Kind::Fixed,
    Kind::Free,
    Kind::Slide,
    Kind::Hinge,
    Kind::Driven,
    Kind::Screw,
    Kind::Ball,
    Kind::Cylindrical,
    Kind::Universal,
];

/// A scene body's kinematic fields, as the scene names them.
struct Body {
    name: String,
    kind: Kind,
    position: V3,
    quaternion: [f64; 4],
    axis: Option<V3>,
    axis_a: Option<V3>,
    axis_b: Option<V3>,
    point: Option<V3>,
    com: Option<V3>,
    parent: Option<String>,
}

fn nums(v: &Json) -> Vec<f64> {
    match v {
        Json::Array(a) => a.iter().map(|x| x.as_f64().unwrap()).collect(),
        _ => panic!("expected an array of numbers, found {v:?}"),
    }
}

fn v3(b: &Json, key: &str) -> Option<V3> {
    b.get(key).map(|v| {
        let n = nums(v);
        [n[0], n[1], n[2]]
    })
}

/// The bodies of a ladder case's scene.
fn scene(case: &str) -> Vec<Body> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/ladders")
        .join(case)
        .join("scene.json");
    let doc = loads(&std::fs::read_to_string(p).unwrap()).unwrap();
    let Some(Json::Array(bodies)) = doc.get("bodies") else {
        panic!("{case}: no bodies")
    };
    bodies
        .iter()
        .map(|b| {
            let kind = b.get("kind").and_then(Json::as_str).unwrap();
            Body {
                name: b.get("name").and_then(Json::as_str).unwrap().to_owned(),
                kind: ALL.into_iter().find(|k| k.name() == kind).unwrap(),
                position: v3(b, "position").unwrap_or([0.0; 3]),
                quaternion: b.get("quaternion").map_or([0.0, 0.0, 0.0, 1.0], |v| {
                    let n = nums(v);
                    [n[0], n[1], n[2], n[3]]
                }),
                axis: v3(b, "axis"),
                axis_a: v3(b, "axis_a"),
                axis_b: v3(b, "axis_b"),
                point: v3(b, "point"),
                com: v3(b, "com"),
                parent: b.get("parent").and_then(Json::as_str).map(str::to_owned),
            }
        })
        .collect()
}

/// The geometry's joint of a scene body's kind (the tendon model's map, with the new kinds).
fn joint(k: Kind) -> Joint {
    match k {
        Kind::Fixed => Joint::Fixed,
        Kind::Slide => Joint::Slide,
        Kind::Hinge | Kind::Driven => Joint::Hinge,
        Kind::Ball => Joint::Ball,
        Kind::Cylindrical => Joint::Cylindrical,
        Kind::Universal => Joint::Universal,
        Kind::Free => Joint::Free,
        // a screw's turn per metre is the model's to derive; its coordinate's count and name
        // are what this file reads of it
        Kind::Screw => Joint::Screw(Turn::new(0.0)),
    }
}

/// A scene's bodies as frames in a tree, every joint's coordinates contiguous in the bodies'
/// order, each body's point and second axis from its fields (a free body's point its centre
/// of mass, `p0 + R0 com`).
fn tree(sc: &[Body]) -> Tree {
    let mut next = 0;
    let mut frames = Vec::new();
    let mut parent = Vec::new();
    for b in sc {
        let j = joint(b.kind);
        let dof = (j.n() > 0).then_some(next);
        next += j.n();
        let axis = b.axis.or(b.axis_a);
        let mut f = Frame::new(j, b.position, b.quaternion, axis, dof).unwrap();
        if let Some(c) = b.point {
            f = f.at_point(c);
        }
        if j == Joint::Free {
            let com = b.com.unwrap_or([0.0; 3]);
            let c = add(f.p0, matvec(&f.r0, com));
            f = f.at_point(c);
        }
        if let Some(bb) = b.axis_b {
            f = f.with_axis_b(bb).unwrap();
        }
        frames.push(f);
        parent.push(
            b.parent
                .as_ref()
                .map(|p| sc.iter().position(|o| &o.name == p).unwrap()),
        );
    }
    Tree::new(frames, parent).unwrap()
}

fn nq(t: &Tree) -> usize {
    t.frames().iter().map(|f| f.coords.end).max().unwrap_or(0)
}

/// A pose off every axis: coordinate i at `(-1)^i pi / (5 + i)` rad (or metres / 10 on a
/// travel; a free body's and a cylindrical's travel), so no two coordinates are alike.
fn pose_q(t: &Tree) -> Vec<f64> {
    let mut q = vec![0.0; nq(t)];
    for f in t.frames() {
        for (k, name) in f.joint.coord_names().iter().enumerate() {
            let i = f.coords.start + k;
            let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
            let a = sign * PI / (5.0 + i as f64);
            q[i] = if matches!(*name, "travel" | "x" | "y" | "z") {
                a / 10.0
            } else {
                a
            };
        }
    }
    q
}

fn diff(t: &Tree, q: &[f64], b: usize, local: V3, i: usize) -> V3 {
    let mut up = q.to_vec();
    let mut down = q.to_vec();
    up[i] += H;
    down[i] -= H;
    let (xu, xd) = (
        t.at(&up).poses[b].point(local),
        t.at(&down).poses[b].point(local),
    );
    scale(1.0 / (2.0 * H), sub(xu, xd))
}

/// The body's angular velocity per unit rate of coordinate i, from its rotation's central
/// difference: the axial vector of `dR R^T`.
fn spin_diff(t: &Tree, q: &[f64], b: usize, i: usize) -> V3 {
    let mut up = q.to_vec();
    let mut down = q.to_vec();
    up[i] += H;
    down[i] -= H;
    let (ru, rd) = (t.at(&up).poses[b].r, t.at(&down).poses[b].r);
    let r = t.at(q).poses[b].r;
    let mut dr = [[0.0; 3]; 3];
    for a in 0..3 {
        for c in 0..3 {
            dr[a][c] = (ru[a][c] - rd[a][c]) / (2.0 * H);
        }
    }
    let w = matmul(&dr, &transpose(&r));
    [
        0.5 * (w[2][1] - w[1][2]),
        0.5 * (w[0][2] - w[2][0]),
        0.5 * (w[1][0] - w[0][1]),
    ]
}

fn close(a: V3, b: V3, what: &str) {
    assert!(norm(sub(a, b)) < TOL, "{what}: {a:?} against {b:?}");
}

/// Every body's columns at the derived pose, per coordinate: an additive coordinate's point
/// and spin columns against the pose's central difference in it; a ball's and a free body's
/// turn's through `J_l`, `d x / d phi_k = sum_j col_j J_l(phi)_jk`, and directly against the
/// difference through [`Rotation::turned`], the step's own update.
fn check_columns(case: &str) {
    let t = tree(&scene(case));
    let q = pose_q(&t);
    let st = t.at(&q);
    let k = t.kin(&st);
    let local = [0.013, -0.021, 0.034];
    let n = nq(&t);
    let mut checked = 0;
    for b in 0..t.frames().len() {
        let x = st.poses[b].point(local);
        let jac = k.jac(b, x, n);
        // each_col's columns are jac's, coord_col's and each_vel's
        let mut seen = vec![[0.0; 3]; n];
        k.each_col(b, x, &mut |i, c| seen[i] = add(seen[i], c));
        let u = [0.3, -0.4, 0.5];
        let mut vel = vec![0.0; n];
        k.each_vel(b, x, u, &mut |i, v| vel[i] += v);
        for i in 0..n {
            let c = seen[i];
            assert_eq!([jac[0][i], jac[1][i], jac[2][i]], c, "{case} body {b} q{i}");
            assert!((vel[i] - dot(u, c)).abs() < 1e-15, "{case} body {b} q{i}");
        }
        for &a in t.chain(b) {
            let f = &t.frames()[a];
            let turn = f.turn_coords();
            for kk in 0..f.joint.n() {
                let i = f.coords.start + kk;
                let col = k.coord_col(a, kk, x);
                let spin = k.coord_spin(a, kk);
                close(col, seen[i], &format!("{case} body {b} q{i}: each_col"));
                match &turn {
                    Some(r) if r.contains(&i) => {
                        // the multiplicative coordinate: through J_l of the turn's phi
                        let phi = Rotation::of(f, &q).unwrap().phi;
                        let j = jl(phi);
                        let m = i - r.start;
                        let (mut via_col, mut via_spin) = ([0.0; 3], [0.0; 3]);
                        for jj in 0..3 {
                            via_col = add(
                                via_col,
                                scale(j[jj][m], k.coord_col(a, r.start - f.coords.start + jj, x)),
                            );
                            via_spin = add(
                                via_spin,
                                scale(j[jj][m], k.coord_spin(a, r.start - f.coords.start + jj)),
                            );
                        }
                        close(
                            diff(&t, &q, b, local, i),
                            via_col,
                            &format!("{case} body {b} phi{m}"),
                        );
                        close(
                            spin_diff(&t, &q, b, i),
                            via_spin,
                            &format!("{case} body {b} phi{m} spin"),
                        );
                        // the step's own update: turned by d e_m, the world point moves by col d
                        let rot = Rotation::of(f, &q).unwrap();
                        let mut e = [0.0; 3];
                        e[m] = H;
                        let (mut up, mut down) = (q.clone(), q.clone());
                        let (pu, pd) = (rot.turned(e).phi, rot.turned(scale(-1.0, e)).phi);
                        for c in 0..3 {
                            up[r.start + c] = pu[c];
                            down[r.start + c] = pd[c];
                        }
                        let fd = scale(
                            1.0 / (2.0 * H),
                            sub(
                                t.at(&up).poses[b].point(local),
                                t.at(&down).poses[b].point(local),
                            ),
                        );
                        close(fd, col, &format!("{case} body {b} phi{m}: turned"));
                    }
                    _ => {
                        close(
                            diff(&t, &q, b, local, i),
                            col,
                            &format!("{case} body {b} q{i}"),
                        );
                        close(
                            spin_diff(&t, &q, b, i),
                            spin,
                            &format!("{case} body {b} q{i} spin"),
                        );
                    }
                }
                checked += 1;
            }
        }
        // the body's angular velocity at the unit rates is the spins' sum
        let ones = vec![1.0; n];
        let mut w = [0.0; 3];
        for &a in t.chain(b) {
            let f = &t.frames()[a];
            for kk in 0..f.joint.n() {
                w = add(w, k.coord_spin(a, kk));
            }
        }
        close(k.omega(b, &ones), w, &format!("{case} body {b}: omega"));
    }
    assert!(checked > 0, "{case}: no column checked");
}

#[test]
fn a_universals_columns_are_its_poses_differences() {
    check_columns("gimbal");
}

/// The bob's ball under the driven spindle: a ball carried by a parent, its spins the
/// spindle's carried axes.
#[test]
fn a_balls_columns_are_its_poses_differences_through_jl() {
    check_columns("conical_pendulum");
}

#[test]
fn a_free_bodys_columns_are_its_poses_differences_through_jl() {
    check_columns("dropped_part");
}

/// A cylindrical joint (the gimbal's platform with its `axis_a` for its axis, its `point` its
/// position): its columns against its pose's differences, and its two motions commuting, a
/// turn about the axis then a travel along it the travel then the turn, and its columns at q
/// unchanged by the other coordinate (the turn's `a x (x - p0)` drops the travel's part).
#[test]
fn a_cylindricals_motions_commute_and_its_columns_are_its_differences() {
    let sc = scene("gimbal");
    let b = sc.iter().find(|b| b.kind == Kind::Universal).unwrap();
    let f = Frame::new(
        Joint::Cylindrical,
        b.point.unwrap(),
        b.quaternion,
        b.axis_a,
        Some(0),
    )
    .unwrap();
    assert_eq!(f.coords, 0..2);
    let t = Tree::flat(vec![f.clone()]);
    let (th, s) = (PI / 5.0, -PI / 60.0);
    let turn = Motion::own(&f, &[th, 0.0]);
    let travel = Motion::own(&f, &[0.0, s]);
    let both = Motion::own(&f, &[th, s]);
    for (m, what) in [
        (turn.then(&travel), "travel o turn"),
        (travel.then(&turn), "turn o travel"),
    ] {
        for r in 0..3 {
            close(m.r[r], both.r[r], what);
        }
        close(m.t, both.t, what);
    }
    let local = [0.013, -0.021, 0.034];
    let q = [th, s];
    let st = t.at(&q);
    let k = t.kin(&st);
    let x = st.poses[0].point(local);
    for i in 0..2 {
        close(
            diff(&t, &q, 0, local, i),
            k.coord_col(0, i, x),
            &format!("cylindrical q{i}"),
        );
        close(
            spin_diff(&t, &q, 0, i),
            k.coord_spin(0, i),
            &format!("cylindrical q{i} spin"),
        );
    }
    // neither coordinate moves the other's column at the body's point: the turn's is the same
    // travelled or not (`a x (x - p0)` drops the travel's part), the travel's the same turned
    // or not (the axis)
    let (turned, travelled) = (t.at(&[th, 0.0]), t.at(&[0.0, s]));
    close(
        k.coord_col(0, 0, x),
        t.kin(&turned).coord_col(0, 0, turned.poses[0].point(local)),
        "the turn's column, travelled or not",
    );
    close(
        k.coord_col(0, 1, x),
        t.kin(&travelled)
            .coord_col(0, 1, travelled.poses[0].point(local)),
        "the travel's column, turned or not",
    );
}

/// The gimbal's platform: its two spin columns perpendicular at the scene's pose (q = 0,
/// `axis_a . axis_b = 0` the scene's rule, `AXES_PARALLEL`) and at every derived pose (the
/// second axis turned about the first stays across it), so the joint's own map has no
/// singular pose.
#[test]
fn a_universals_two_columns_are_perpendicular_at_the_scenes_pose() {
    let t = tree(&scene("gimbal"));
    let a = t
        .frames()
        .iter()
        .position(|f| f.joint == Joint::Universal)
        .unwrap();
    let n = nq(&t);
    let mut poses = vec![vec![0.0; n], pose_q(&t)];
    for m in 1..=4 {
        let mut q = vec![0.0; n];
        q[t.frames()[a].coords.start] = f64::from(m) * PI / 3.0;
        q[t.frames()[a].coords.start + 1] = -f64::from(m) * PI / 7.0;
        poses.push(q);
    }
    for q in poses {
        let st = t.at(&q);
        let k = t.kin(&st);
        let (sa, sb) = (k.coord_spin(a, 0), k.coord_spin(a, 1));
        assert!((norm(sa) - 1.0).abs() < 1e-15 && (norm(sb) - 1.0).abs() < 1e-15);
        assert!(dot(sa, sb).abs() < 1e-15, "at {q:?}: {sa:?} . {sb:?}");
    }
}

/// A free body's travel moves its centre of mass by the travel exactly (its point the com),
/// and its turn about the com leaves the com where it is: the 6 x 6 block's travel and turn
/// do not couple.
#[test]
fn a_free_bodys_travel_moves_its_com_and_its_turn_does_not() {
    let sc = scene("dropped_part");
    let t = tree(&sc);
    let b = t
        .frames()
        .iter()
        .position(|f| f.joint == Joint::Free)
        .unwrap();
    let body = &sc[b];
    let com = body.com.unwrap();
    let c0 = t.at(&vec![0.0; nq(&t)]).poses[b].point(com);
    close(c0, t.frames()[b].point, "the com at the scene's pose");
    let q = pose_q(&t);
    let i = t.frames()[b].coords.start;
    let cq = t.at(&q).poses[b].point(com);
    close(sub(cq, c0), [q[i], q[i + 1], q[i + 2]], "the com's travel");
    let mut turned_only = vec![0.0; nq(&t)];
    turned_only[i + 3..i + 6].copy_from_slice(&q[i + 3..i + 6]);
    close(
        t.at(&turned_only).poses[b].point(com),
        c0,
        "the turn about the com",
    );
}

/// [`Rotation::turned`] is the left product `exp(d) exp(phi)`, and [`Rotation::turned_jac`]
/// its world turn per unit d, against the product's central difference.
#[test]
fn a_rotations_step_is_a_left_product_and_its_derivative_is_jl() {
    let phi = [PI / 3.0, -PI / 7.0, PI / 5.0];
    let rot = Rotation { phi };
    for d in [[0.0; 3], [PI / 11.0, PI / 13.0, -PI / 17.0]] {
        let want = matmul(&exp(d), &exp(phi));
        let got = rot.turned(d).matrix();
        for r in 0..3 {
            close(got[r], want[r], "turned");
        }
        let j: M3 = Rotation::turned_jac(d);
        for m in 0..3 {
            let mut e = d;
            let mut f = d;
            e[m] += H;
            f[m] -= H;
            let (ru, rd) = (rot.turned(e).matrix(), rot.turned(f).matrix());
            let mut dr = [[0.0; 3]; 3];
            for a in 0..3 {
                for c in 0..3 {
                    dr[a][c] = (ru[a][c] - rd[a][c]) / (2.0 * H);
                }
            }
            let w = matmul(&dr, &transpose(&got));
            let w = [w[2][1], w[0][2], w[1][0]];
            close(w, [j[0][m], j[1][m], j[2][m]], "J_l's column");
        }
    }
}

/// The geometry's coordinate names and counts are the scene's (`Kind::coordinates`), kind by
/// kind, so `meta.coords` and the reader name the same coordinates; and a one-coordinate
/// kind's frame carries `dof .. dof + 1`, its point its position.
#[test]
fn the_coordinates_are_the_scenes_kind_by_kind() {
    assert_eq!(ALL.map(Kind::name), KINDS);
    for k in ALL {
        assert_eq!(joint(k).coord_names(), k.coordinates(), "{k:?}");
        assert_eq!(joint(k).n(), k.coordinates().len(), "{k:?}");
    }
    let f = Frame::new(
        Joint::Hinge,
        [0.1, 0.2, 0.3],
        [0.0, 0.0, 0.0, 1.0],
        Some([0.0, 0.0, 1.0]),
        Some(4),
    )
    .unwrap();
    assert_eq!((f.coords.clone(), f.point), (4..5, f.p0));
    let f = Frame::new(
        Joint::Fixed,
        [0.1, 0.2, 0.3],
        [0.0, 0.0, 0.0, 1.0],
        None,
        Some(4),
    )
    .unwrap();
    assert!(f.coords.is_empty());
}

/// A one-coordinate body in a tree that has a joint of more than one coordinate keeps its
/// pose's and its columns' bits: the tree makes every body's joints at q then (rung AC.3),
/// and a body on the world takes its frame's own arithmetic as before.
#[test]
fn a_one_coordinate_body_beside_a_new_kind_keeps_its_bits() {
    let sc = scene("conical_pendulum");
    let t = tree(&sc);
    let s = t
        .frames()
        .iter()
        .position(|f| f.joint == Joint::Hinge)
        .unwrap();
    let alone = Tree::flat(vec![t.frames()[s].clone()]);
    let q = pose_q(&t);
    let qs = [q[t.frames()[s].coords.start]];
    let (a, b) = (t.at(&q), alone.at(&qs));
    assert_eq!(a.poses[s], b.poses[0]);
    let x = [0.03, -0.02, 0.01];
    assert_eq!(t.kin(&a).col(s, x), alone.kin(&b).col(0, x));
    assert_eq!(t.kin(&a).spin(s), alone.kin(&b).spin(0));
}
