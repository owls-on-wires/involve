//! Path safety through the whole server (`App::handle`), on an escape an
//! early server (0.2.0) let through: a scene's mesh path that goes through
//! a symlink and then `..` (`lnk/../A.stl`, `lnk -> ../../outside/sub`).
//! The link is resolved before the `..` (as the first engine's server
//! resolved it), so the server sees `<outside>/A.stl` and refuses it: `/api/run` lists the body's
//! mesh as `{"error": "outside the server's roots"}` and `/api/mesh` answers
//! 403.  A mesh beside the scene, plainly under the root, is served.  The
//! folder is built here, in a temporary directory, so the test needs no
//! reference set.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]
#![cfg(unix)]

use std::path::Path;

use involve_scene::json::{Json, loads};
use involve_viewer::app::App;

/// A binary STL of one triangle: enough for `stl_face_count` and the IVM1
/// encoder.
fn one_triangle(p: &Path) {
    let mut b = vec![0u8; 80];
    b.extend(1u32.to_le_bytes());
    for v in [0f32, 0., 1., 0., 0., 0., 1., 0., 0., 0., 1., 0.] {
        b.extend(v.to_le_bytes());
    }
    b.extend([0u8, 0]);
    std::fs::write(p, b).unwrap();
}

fn body(name: &str, mesh: &str) -> String {
    format!(
        r#"{{"name": "{name}", "kind": "hinge", "axis": [0, 0, 1], "mass": 1,
            "inertia": [1, 0, 0, 0, 1, 0, 0, 0, 1], "mesh": "{mesh}"}}"#
    )
}

#[test]
fn a_mesh_through_a_symlink_then_dotdot_is_refused() {
    let d = std::env::temp_dir().join(format!("involve-viewer-pathtrap-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("root/run")).unwrap();
    std::fs::create_dir_all(d.join("outside/sub")).unwrap();
    one_triangle(&d.join("outside/A.stl"));
    one_triangle(&d.join("root/run/A.stl"));
    std::os::unix::fs::symlink("../../outside/sub", d.join("root/run/lnk")).unwrap();
    let scene = format!(
        r#"{{"involve_scene": 2, "bodies": [{}, {}],
            "solver": {{"iterations": 3, "spacing": 1e-05}},
            "scenario": {{"duration": 2, "gravity": [0, -9.81, 0]}}}}"#,
        body("A", "lnk/../A.stl"),
        body("B", "A.stl")
    );
    std::fs::write(d.join("root/run/scene.json"), scene).unwrap();

    let app = App::new(&[d.join("root")], None);
    let rid = "0/run/scene.json";
    let r = app.handle("GET", "/api/run", &format!("run={rid}"));
    assert_eq!(r.status, 200, "{}", String::from_utf8_lossy(&r.body));
    let doc = loads(std::str::from_utf8(&r.body).unwrap()).unwrap();
    let Some(Json::Array(bodies)) = doc.get("bodies") else {
        panic!("no bodies: {doc:?}")
    };
    let mesh = |i: usize| bodies[i].get("mesh").cloned().unwrap_or(Json::Null);
    assert_eq!(
        mesh(0).get("error").and_then(Json::as_str),
        Some("outside the server's roots"),
        "{:?}",
        mesh(0)
    );
    assert!(mesh(0).get("url").is_none());
    assert_eq!(mesh(1).get("faces"), Some(&Json::Int(1)), "{:?}", mesh(1));

    let a = app.handle("GET", "/api/mesh", &format!("run={rid}&body=A&faces=0"));
    assert_eq!(a.status, 403, "{}", String::from_utf8_lossy(&a.body));
    let detail = String::from_utf8_lossy(&a.body).into_owned();
    assert!(
        detail.contains("outside the server's roots") && detail.contains("lnk/../A.stl"),
        "{detail}"
    );
    let b = app.handle("GET", "/api/mesh", &format!("run={rid}&body=B&faces=0"));
    assert_eq!(b.status, 200);
    std::fs::remove_dir_all(&d).unwrap();
}
