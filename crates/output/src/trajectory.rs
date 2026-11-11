//! trajectory.npz, format version 1 (the Python engine's `involve/trajectory.py`'s
//! `Trajectory.save`), from a tendon run's frames: `involve_trajectory` (a
//! 0-d int64, the format version), `meta` (the JSON of the run's meta with
//! the writer's version, keys sorted, as a 0-d unicode array), `t` [F] and
//! the per-frame fields in `FIELDS`' order, each stacked over the F frames:
//! `X`, `V`, `W` [F, nb, 3], `Q` [F, nb, 4], `angle` [F, nb], `x` [F, n, 3],
//! `tension` [F, n], `ctype`, `cbody` [F, n] (int32), `reaction` [F, n, 3],
//! `bb_depth_end` [F, 0], `motor_torque`, `motor_current` [F, nb].  Every
//! other array is float64.  How the tendon mode fills the particle
//! solver's fields is `involve_tendon::traj`'s module doc.

use std::path::Path;

use involve_scene::json::{DumpOptions, Json, dumps};
use involve_tendon::run::Run;

use crate::npy::Array;

/// The format version (`TRAJECTORY_VERSION`).
pub const TRAJECTORY_VERSION: i64 = 1;

/// The version the writer stamps into the meta (`"involve"`: the Python
/// engine writes its package's 0.1.0; this is the Rust workspace's).
pub const WRITER_VERSION: &str = env!("CARGO_PKG_VERSION");

/// `json.dumps(meta, sort_keys=True)`.
fn sorted() -> DumpOptions {
    DumpOptions {
        indent: None,
        sort_keys: true,
        item_sep: ", ".into(),
        key_sep: ": ".into(),
        ensure_ascii: true,
    }
}

/// The meta as written: the run's, with `"involve"` the writer's version.
#[must_use]
pub fn meta_json(run: &Run) -> String {
    let mut m = run.traj_meta.clone();
    m.retain(|(k, _)| k != "involve");
    m.push(("involve".into(), Json::Str(WRITER_VERSION.into())));
    dumps(&Json::Object(m), &sorted())
}

/// Writes `run`'s trajectory.npz to `path`.
///
/// # Errors
///
/// The file cannot be written.
#[expect(
    clippy::too_many_lines,
    reason = "one procedure in the order of the original it ports; split, its parts would pass most of its locals between them"
)]
pub fn write_trajectory_npz(path: &Path, run: &Run) -> std::io::Result<()> {
    let fr = &run.traj;
    let nf = fr.len();
    let nb = run.solver.model.bodies.len();
    let n = fr.first().map_or(0, |f| f.x.len());
    let flat3 = |g: &dyn Fn(&involve_tendon::TrajFrame) -> &Vec<[f64; 3]>| -> Vec<f64> {
        fr.iter()
            .flat_map(|f| g(f).iter().flat_map(|v| v.iter().copied()))
            .collect()
    };
    let flat1 = |g: &dyn Fn(&involve_tendon::TrajFrame) -> &Vec<f64>| -> Vec<f64> {
        fr.iter().flat_map(|f| g(f).iter().copied()).collect()
    };
    let version = [TRAJECTORY_VERSION];
    let meta = meta_json(run);
    let t: Vec<f64> = fr.iter().map(|f| f.t).collect();
    let xb = flat3(&|f| &f.x_body);
    let qb: Vec<f64> = fr
        .iter()
        .flat_map(|f| f.q_body.iter().flat_map(|v| v.iter().copied()))
        .collect();
    let vb = flat3(&|f| &f.v_body);
    let wb = flat3(&|f| &f.w_body);
    let angle = flat1(&|f| &f.angle);
    let x = flat3(&|f| &f.x);
    let tension = flat1(&|f| &f.tension);
    let ctype = vec![0i32; nf * n];
    let cbody = vec![-1i32; nf * n];
    let reaction = vec![0.0; nf * n * 3];
    let mt = flat1(&|f| &f.motor_torque);
    let mc = vec![f64::NAN; nf * nb];
    let arrays: Vec<(&str, Array)> = vec![
        (
            "involve_trajectory",
            Array::I64 {
                shape: vec![],
                data: &version,
            },
        ),
        ("meta", Array::Str(&meta)),
        (
            "t",
            Array::F64 {
                shape: vec![nf],
                data: &t,
            },
        ),
        (
            "X",
            Array::F64 {
                shape: vec![nf, nb, 3],
                data: &xb,
            },
        ),
        (
            "Q",
            Array::F64 {
                shape: vec![nf, nb, 4],
                data: &qb,
            },
        ),
        (
            "V",
            Array::F64 {
                shape: vec![nf, nb, 3],
                data: &vb,
            },
        ),
        (
            "W",
            Array::F64 {
                shape: vec![nf, nb, 3],
                data: &wb,
            },
        ),
        (
            "angle",
            Array::F64 {
                shape: vec![nf, nb],
                data: &angle,
            },
        ),
        (
            "x",
            Array::F64 {
                shape: vec![nf, n, 3],
                data: &x,
            },
        ),
        (
            "tension",
            Array::F64 {
                shape: vec![nf, n],
                data: &tension,
            },
        ),
        (
            "ctype",
            Array::I32 {
                shape: vec![nf, n],
                data: &ctype,
            },
        ),
        (
            "cbody",
            Array::I32 {
                shape: vec![nf, n],
                data: &cbody,
            },
        ),
        (
            "reaction",
            Array::F64 {
                shape: vec![nf, n, 3],
                data: &reaction,
            },
        ),
        (
            "bb_depth_end",
            Array::F64 {
                shape: vec![nf, 0],
                data: &[],
            },
        ),
        (
            "motor_torque",
            Array::F64 {
                shape: vec![nf, nb],
                data: &mt,
            },
        ),
        (
            "motor_current",
            Array::F64 {
                shape: vec![nf, nb],
                data: &mc,
            },
        ),
    ];
    crate::npz::write(path, &arrays)
}
