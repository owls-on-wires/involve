//! A chained run in the viewer (rung M.4b, 1.2.0, the viewer's item).
//!
//! The scene, `tests/fixtures/chain/moved_start.json`, is a chain of three: Arm, a
//! hinge on the world; Carriage, a slide on Arm; Tip, a hinge on Carriage;
//! each driven by an angle table that is not 0 at t = 0, so every body of
//! the chain starts away from its scene pose.  The test runs it with the
//! tendon mode and writes its trajectory.npz with the run's own writer.
//!
//! - `/api/run`'s `com` of a body of a chain is the scene's (the tendon
//!   mode's com, the origin when left out), not one worked out from frame 0
//!   as if the body were at its scene pose there: placed by it, each body
//!   frame's origin is where its parent's motion carries its joint (a
//!   hinge's origin fixed in its parent, a slide's along its axis by its
//!   coordinate, tendon.npz's `q`).  The com worked out from frame 0 is
//!   millimetres off for this scene, the fault this corrects.
//! - `chain=1` adds each body's `parent` (a name, or null for the world)
//!   as its last field; without it, or with `chain=0`, the answer is what
//!   it was, byte for byte; refused by name as `bends` is.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp,
    clippy::many_single_char_names,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::PathBuf;

use involve_scene::Scene;
use involve_scene::json::{Json, loads};
use involve_viewer::app::App;

type V3 = [f64; 3];
type Q4 = [f64; 4];

/// The run's poses are float64 here (the run's own, not the file's
/// float32), so a place agrees with its chain's to the arithmetic's
/// rounding.
const TOL: f64 = 1e-9;

/// The scene run, its trajectory.npz in a scratch folder beside a copy of
/// the scene: (the folder, the run).
fn chained_run(name: &str) -> (PathBuf, involve_tendon::run::Run) {
    let src = involve_testkit::repo_root().join("tests/fixtures/chain/moved_start.json");
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name);
    std::fs::copy(&src, dir.join("scene.json")).unwrap();
    let sc = Scene::load(dir.join("scene.json")).unwrap();
    let run = involve_tendon::run(&sc, None, None).unwrap();
    assert!(run.error.is_none(), "{:?}", run.error);
    involve_output::trajectory::write_trajectory_npz(&dir.join("trajectory.npz"), &run).unwrap();
    (dir, run)
}

fn answer(app: &App, query: &str) -> (u16, String) {
    let r = app.handle("GET", "/api/run", query);
    (r.status, String::from_utf8_lossy(&r.body).into_owned())
}

/// The run's id (its trajectory's), escaped for a query.
fn run_id(app: &App) -> String {
    let r = app.handle("GET", "/api/runs", "");
    let runs = loads(&String::from_utf8_lossy(&r.body)).unwrap();
    let Some(Json::Array(list)) = runs.get("runs") else {
        panic!("{runs:?}")
    };
    list.iter()
        .filter(|r| r.get("kind").and_then(Json::as_str) == Some("trajectory"))
        .find_map(|r| r.get("id").and_then(Json::as_str))
        .unwrap()
        .replace('/', "%2F")
}

fn bodies(summary: &str) -> Vec<Json> {
    match loads(summary).unwrap().get("bodies") {
        Some(Json::Array(b)) => b.clone(),
        other => panic!("{other:?}"),
    }
}

fn v3(j: &Json) -> V3 {
    let Json::Array(a) = j else { panic!("{j:?}") };
    [0, 1, 2].map(|k| a[k].as_f64().unwrap())
}

fn rotate(q: Q4, v: V3) -> V3 {
    let [x, y, z, w] = q;
    let c = [
        y * v[2] - z * v[1],
        z * v[0] - x * v[2],
        x * v[1] - y * v[0],
    ];
    [
        v[0] + 2.0 * (w * c[0] + (y * c[2] - z * c[1])),
        v[1] + 2.0 * (w * c[1] + (z * c[0] - x * c[2])),
        v[2] + 2.0 * (w * c[2] + (x * c[1] - y * c[0])),
    ]
}

fn conj(q: Q4) -> Q4 {
    [-q[0], -q[1], -q[2], q[3]]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn dist(a: V3, b: V3) -> f64 {
    let d = sub(a, b);
    d[0].hypot(d[1]).hypot(d[2])
}

/// A body's scene pose and the summary's com.
struct Posed {
    position: V3,
    quaternion: Q4,
    com: V3,
}

impl Posed {
    /// Its body frame's origin at a frame whose com is `x` and rotation
    /// `q`, placed as PROTOCOL.md places a mesh (X - R(Q) com).
    fn origin(&self, x: V3, q: Q4) -> V3 {
        sub(x, rotate(q, self.com))
    }

    /// Where its motion since the scene pose takes the scene-pose point
    /// `y`, its origin there being `o` and its turn since the scene pose
    /// `r` (Q times the scene quaternion's inverse).
    fn carry(&self, y: V3, o: V3, r: Q4) -> V3 {
        add(rotate(r, sub(y, self.position)), o)
    }
}

#[test]
fn a_chained_bodys_com_is_the_scenes_and_places_it_on_its_parent() {
    let (dir, run) = chained_run("chain-com");
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = run_id(&app);
    let (status, body) = answer(&app, &format!("run={id}"));
    assert_eq!(status, 200, "{body}");
    let served = bodies(&body);
    let sc = Scene::load(dir.join("scene.json")).unwrap();
    let posed: Vec<Posed> = sc
        .bodies
        .iter()
        .zip(&served)
        .map(|(b, s)| {
            let com = v3(s.get("com").unwrap());
            // a body of the chain: the tendon mode's com, number for number (Anchor, on the
            // world and carrying nothing, keeps protocol 1's com from frame 0)
            if b.name != "Anchor" {
                assert_eq!(com, b.com.unwrap_or([0.0; 3]), "{}'s com", b.name);
            }
            Posed {
                position: b.position,
                quaternion: b.quaternion,
                com,
            }
        })
        .collect();
    let (arm, carriage, tip) = (0, 1, 2);
    let axis = {
        let a = sc.bodies[carriage].axis.unwrap();
        let n = a[0].hypot(a[1]).hypot(a[2]);
        [a[0] / n, a[1] / n, a[2] / n]
    };
    let mut worst: f64 = 0.0;
    for (f, tf) in run.traj.iter().enumerate() {
        let o: Vec<V3> = (0..3)
            .map(|i| posed[i].origin(tf.x_body[i], tf.q_body[i]))
            .collect();
        let r = |i: usize| quat_mul(tf.q_body[i], conj(posed[i].quaternion));
        // Arm turns about its axis through its position: its origin stays
        let e_arm = dist(o[arm], posed[arm].position);
        // Carriage: Arm's motion carries the point its coordinate puts it at (tendon.npz's `q`
        // a moving body, in the scene's order: Carriage is the second, as it is the second body)
        let q = run.frames[f].q[carriage];
        let on = add(posed[carriage].position, axis.map(|a| a * q));
        let e_car = dist(o[carriage], posed[arm].carry(on, o[arm], r(arm)));
        // Tip turns about its axis through its position, fixed in Carriage
        let e_tip = dist(
            o[tip],
            posed[carriage].carry(posed[tip].position, o[carriage], r(carriage)),
        );
        worst = worst.max(e_arm).max(e_car).max(e_tip);
    }
    println!(
        "chain: every body frame's origin on its parent within {worst:.3e} m over {} frames",
        run.traj.len()
    );
    assert!(worst < TOL, "{worst}");
    // the com worked out from frame 0 as if the body were at its scene pose (protocol 1's rule
    // for a body on the world) is millimetres off here: the fault corrected
    let x0 = run.traj[0].x_body[carriage];
    let derived = rotate(
        conj(posed[carriage].quaternion),
        sub(x0, posed[carriage].position),
    );
    let off = dist(derived, posed[carriage].com);
    println!(
        "chain: Carriage's com from frame 0 would be {:.3} mm off",
        off * 1e3
    );
    assert!(off > 1e-3, "{off}");
}

fn quat_mul(a: Q4, b: Q4) -> Q4 {
    let [ax, ay, az, aw] = a;
    let [bx, by, bz, bw] = b;
    [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ]
}

#[test]
fn chain_names_each_bodys_parent() {
    let (dir, _) = chained_run("chain-parent");
    let app = App::new(&[dir], None);
    let id = run_id(&app);
    let (s0, plain) = answer(&app, &format!("run={id}"));
    let (s1, zero) = answer(&app, &format!("run={id}&chain=0"));
    let (s2, with) = answer(&app, &format!("run={id}&chain=1"));
    let (s3, many) = answer(&app, &format!("run={id}&chain=7"));
    assert_eq!((s0, s1, s2, s3), (200, 200, 200, 200), "{with}");
    assert_eq!(zero, plain, "chain=0 is the plain answer");
    assert_eq!(many, with, "any whole number above 0 is 1, as bends");
    let (got, old) = (bodies(&with), bodies(&plain));
    let parents: Vec<Option<&str>> = got
        .iter()
        .map(|b| match b {
            Json::Object(kv) => {
                let (k, v) = kv.last().unwrap();
                assert_eq!(k, "parent", "the last field");
                v.as_str()
            }
            other => panic!("{other:?}"),
        })
        .collect();
    println!("chain: parents {parents:?}");
    assert_eq!(parents, [None, Some("Arm"), Some("Carriage"), None]);
    // every other field as it was, and the rest of the answer
    for (b, o) in got.iter().zip(&old) {
        let (Json::Object(b), Json::Object(o)) = (b, o) else {
            panic!("{b:?}")
        };
        assert_eq!(&b[..b.len() - 1], &o[..]);
    }
    let (Json::Object(w), Json::Object(p)) = (loads(&with).unwrap(), loads(&plain).unwrap()) else {
        panic!()
    };
    let rest = |kv: &[(String, Json)]| -> Vec<(String, Json)> {
        kv.iter().filter(|(k, _)| k != "bodies").cloned().collect()
    };
    assert_eq!(rest(&w), rest(&p));
}

#[test]
fn chain_refused_by_name() {
    let (dir, _) = chained_run("chain-refused");
    let app = App::new(&[dir], None);
    let id = run_id(&app);
    for bad in ["-1", "x", "", "1.5"] {
        let (status, body) = answer(&app, &format!("run={id}&chain={bad}"));
        assert_eq!(status, 422, "chain={bad}: {body}");
        assert!(body.contains("chain"), "chain={bad}: {body}");
    }
}
