//! trajectory.npz, format version 1 (the Python engine's `involve/trajectory.py`'s
//! `Trajectory.save`), from a tendon run's frames: `involve_trajectory` (a
//! 0-d int64, the format version), `meta` (the JSON of the run's meta with
//! the writer's version, keys sorted, as a 0-d unicode array), `t` \[F\] and
//! the per-frame fields in `FIELDS`' order, each stacked over the F frames:
//! `X`, `V`, `W` [F, nb, 3], `Q` [F, nb, 4], `angle` [F, nb], `x` [F, n, 3],
//! `tension` [F, n], `ctype`, `cbody` [F, n] (int32), `reaction` [F, n, 3],
//! `bb_depth_end` [F, 0], `motor_torque`, `motor_current` [F, nb].  Every
//! other array is float64.  How the tendon mode fills the particle
//! solver's fields is `involve_tendon::traj`'s module doc.

use std::io::{Seek, Write};
use std::path::Path;

use involve_scene::json::{DumpOptions, Json, dumps};
use involve_tendon::run::Run;

use crate::npy::Array;
use crate::npz::NpzWriter;

/// The format version (`TRAJECTORY_VERSION`).
pub const TRAJECTORY_VERSION: i64 = 1;

/// The version the writer stamps into the meta (`"involve"`: the Python
/// engine writes its package's 0.1.0; this is the Rust workspace's: 1.0.0
/// from rung V.9, 1.1.0 from rung N.7, 1.2.0 from rung M.6, 1.2.1 from rung D.6, 1.3.0 from rung S.4, 1.3.1 from rung P.3).  It is the one byte of a trajectory that names the
/// program rather than the physics: [`write_trajectory_stamped`] takes
/// another, so the golden digests (made by 0.2.0) still hold every other
/// byte to the bit.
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
    meta_json_stamped(run, WRITER_VERSION)
}

/// The meta with `"involve"` = `writer` (see [`write_trajectory_stamped`]).
#[must_use]
pub fn meta_json_stamped(run: &Run, writer: &str) -> String {
    let mut m = run.traj_meta.clone();
    m.retain(|(k, _)| k != "involve");
    m.push(("involve".into(), Json::Str(writer.into())));
    dumps(&Json::Object(m), &sorted())
}

/// Writes `run`'s trajectory.npz to `path`, straight to the file (`involve
/// run` writes through [`write_trajectory`] into a `.part`).
///
/// # Errors
///
/// The file cannot be written.
pub fn write_trajectory_npz(path: &Path, run: &Run) -> std::io::Result<()> {
    let file = std::io::BufWriter::new(std::fs::File::create(path)?);
    write_trajectory(file, run).map(|_| ())
}

/// The members of trajectory.npz in the file's order (`FIELDS` of the
/// Python's `Trajectory.save` after its version and meta).
pub const MEMBERS: [&str; 16] = [
    "involve_trajectory",
    "meta",
    "t",
    "X",
    "Q",
    "V",
    "W",
    "angle",
    "x",
    "tension",
    "ctype",
    "cbody",
    "reaction",
    "bb_depth_end",
    "motor_torque",
    "motor_current",
];

/// Writes `run`'s trajectory.npz to `w`, one member at a time: each array
/// is gathered from the frames just before it is written and dropped after
/// (rung V.4), so the writing holds one array beside the frames, not all
/// of them - the bytes are those of gathering them all first.
///
/// # Errors
///
/// The writer fails.
pub fn write_trajectory<W: Write + Seek>(w: W, run: &Run) -> std::io::Result<W> {
    write_trajectory_stamped(w, run, WRITER_VERSION)
}

/// [`write_trajectory`] with the meta's `"involve"` = `writer` instead of
/// [`WRITER_VERSION`].  `involve run` passes another only for its hidden
/// test hook `INVOLVE_TEST_WRITER_VERSION` (rung V.9): the golden digests
/// were made by a binary that stamped 0.2.0, and the golden test asks the
/// binary (1.0.0, 1.1.0, 1.2.0, 1.2.1, 1.3.0, now 1.3.1) to stamp the same so that every other byte of the file is
/// still compared.
///
/// # Errors
///
/// The writer fails.
pub fn write_trajectory_stamped<W: Write + Seek>(
    w: W,
    run: &Run,
    writer: &str,
) -> std::io::Result<W> {
    let fr = &run.traj;
    let nf = fr.len();
    let nb = run.solver.model.bodies.len();
    let n = fr.first().map_or(0, |f| f.x.len());
    // each gathered into an array sized once (the estimate counts the
    // array and its .npy bytes, not a growing buffer's copies)
    let flat3 = |g: &dyn Fn(&involve_tendon::TrajFrame) -> &Vec<[f64; 3]>| -> Vec<f64> {
        let mut v = Vec::with_capacity(nf * fr.first().map_or(0, |f| g(f).len()) * 3);
        v.extend(
            fr.iter()
                .flat_map(|f| g(f).iter().flat_map(|p| p.iter().copied())),
        );
        v
    };
    let flat1 = |g: &dyn Fn(&involve_tendon::TrajFrame) -> &Vec<f64>| -> Vec<f64> {
        let mut v = Vec::with_capacity(nf * fr.first().map_or(0, |f| g(f).len()));
        v.extend(fr.iter().flat_map(|f| g(f).iter().copied()));
        v
    };
    let f64s = |shape: Vec<usize>, data: &[f64]| -> Vec<u8> {
        crate::npy::to_bytes(&Array::F64 { shape, data })
    };
    let mut z = NpzWriter::new(w);
    for name in MEMBERS {
        // each member's .npy bytes, built from an array that lives only
        // in this arm
        let bytes = match name {
            "involve_trajectory" => crate::npy::to_bytes(&Array::I64 {
                shape: vec![],
                data: &[TRAJECTORY_VERSION],
            }),
            "meta" => crate::npy::to_bytes(&Array::Str(&meta_json_stamped(run, writer))),
            "t" => f64s(vec![nf], &fr.iter().map(|f| f.t).collect::<Vec<f64>>()),
            "X" => f64s(vec![nf, nb, 3], &flat3(&|f| &f.x_body)),
            "Q" => {
                let mut q = Vec::with_capacity(nf * nb * 4);
                q.extend(
                    fr.iter()
                        .flat_map(|f| f.q_body.iter().flat_map(|v| v.iter().copied())),
                );
                f64s(vec![nf, nb, 4], &q)
            }
            "V" => f64s(vec![nf, nb, 3], &flat3(&|f| &f.v_body)),
            "W" => f64s(vec![nf, nb, 3], &flat3(&|f| &f.w_body)),
            "angle" => f64s(vec![nf, nb], &flat1(&|f| &f.angle)),
            "x" => f64s(vec![nf, n, 3], &flat3(&|f| &f.x)),
            "tension" => f64s(vec![nf, n], &flat1(&|f| &f.tension)),
            "ctype" => crate::npy::to_bytes(&Array::I32 {
                shape: vec![nf, n],
                data: &vec![0i32; nf * n],
            }),
            "cbody" => crate::npy::to_bytes(&Array::I32 {
                shape: vec![nf, n],
                data: &vec![-1i32; nf * n],
            }),
            "reaction" => f64s(vec![nf, n, 3], &vec![0.0; nf * n * 3]),
            "bb_depth_end" => f64s(vec![nf, 0], &[]),
            "motor_torque" => f64s(vec![nf, nb], &flat1(&|f| &f.motor_torque)),
            "motor_current" => f64s(vec![nf, nb], &flat1(&|f| &f.motor_current)),
            #[expect(
                clippy::unreachable,
                reason = "name is one of MEMBERS, the list this loop walks"
            )]
            _ => unreachable!("{name}"),
        };
        z.add_npy(name, &bytes)?;
    }
    z.finish()
}
