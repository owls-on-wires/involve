//! The viewer on a trajectory whose meta is forged (rung V.2, 1.0.0's
//! third pass): a run's `trajectory.npz` with `cables[0].end` rewritten
//! is refused by name (422, the file named), never a panic, served from
//! its folder and from its `.isim` (the file passed between people).
//!
//! The ends the verifier forged: 2^62, which overflowed the record size in
//! a checked build, and 2170205185142300184, which with three bodies
//! wrapped the record size to exactly 0 in a release build, then divided
//! by; and the honest end plus one, a meta that claims one particle more
//! than the particle fields hold.  The meta's ranges are checked against
//! the particle count the fields' headers hold when the file is opened.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::io::Write;
use std::path::Path;

use involve_scene::json::{DumpOptions, Json, dumps, loads};
use involve_viewer::app::App;
use involve_viewer::npz;

/// A 0-d `<U` npy holding `text` (as NumPy writes a trajectory's meta).
fn unicode_npy(text: &str) -> Vec<u8> {
    let units: Vec<u32> = text.chars().map(u32::from).collect();
    let mut h = format!(
        "{{'descr': '<U{}', 'fortran_order': False, 'shape': (), }}",
        units.len()
    );
    while (10 + h.len() + 1) % 64 != 0 {
        h.push(' ');
    }
    h.push('\n');
    let mut b = b"\x93NUMPY\x01\x00".to_vec();
    b.extend(u16::try_from(h.len()).unwrap().to_le_bytes());
    b.extend(h.as_bytes());
    for u in units {
        b.extend(u.to_le_bytes());
    }
    b
}

/// `meta` with its first cable's `end` replaced by `end(old)`.
fn forge(meta: &Json, end: &dyn Fn(i64) -> i64) -> Json {
    let Json::Object(top) = meta else {
        panic!("the meta is an object")
    };
    let mut top = top.clone();
    for (k, v) in &mut top {
        if k == "cables" {
            let Json::Array(cs) = v else { panic!("cables") };
            let Json::Object(c) = &mut cs[0] else {
                panic!("a cable")
            };
            for (ck, cv) in c.iter_mut() {
                if ck == "end" {
                    let Json::Int(old) = cv else { panic!("end") };
                    *cv = Json::Int(end(*old));
                }
            }
        }
    }
    Json::Object(top)
}

/// `src`'s run folder copied to `dst`, its trajectory's meta forged.
fn forged_run(src: &Path, dst: &Path, end: &dyn Fn(i64) -> i64) {
    std::fs::create_dir_all(dst).unwrap();
    for e in std::fs::read_dir(src).unwrap() {
        let p = e.unwrap().path();
        std::fs::copy(&p, dst.join(p.file_name().unwrap())).unwrap();
    }
    let f = std::fs::File::open(src.join("trajectory.npz")).unwrap();
    let mut z = zip::ZipArchive::new(f).unwrap();
    let mut out = zip::ZipWriter::new(std::fs::File::create(dst.join("trajectory.npz")).unwrap());
    for i in 0..z.len() {
        let m = z.by_index(i).unwrap();
        if m.name().unwrap() == "meta.npy" {
            drop(m);
            let mut nz = npz::Npz::open(&src.join("trajectory.npz")).unwrap();
            let text = nz.array("meta").unwrap().to_str().unwrap();
            let meta = forge(&loads(&text).unwrap(), end);
            out.start_file("meta.npy", zip::write::SimpleFileOptions::default())
                .unwrap();
            out.write_all(&unicode_npy(&dumps(&meta, &DumpOptions::compact())))
                .unwrap();
        } else {
            out.raw_copy_file(m).unwrap();
        }
    }
    out.finish().unwrap();
}

/// The answers to `/api/run` and `/api/frames` for `id` on `app`: each a
/// refusal naming the trajectory, never a 500.
fn refused(app: &App, id: &str, what: &str) {
    let q = format!("run={}", id.replace('/', "%2F"));
    for path in ["/api/run", "/api/frames"] {
        let r = app.handle("GET", path, &q);
        let body = String::from_utf8_lossy(&r.body).into_owned();
        assert_eq!(r.status, 422, "{what} {path}: {body}");
        assert!(
            body.contains("trajectory.npz"),
            "{what} {path}: the file named: {body}"
        );
        println!("{what} {path}: {} {body}", r.status);
    }
}

#[test]
fn a_forged_cable_range_is_refused_by_name_never_a_panic() {
    let src = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/stop");
    let scratch = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "viewer-forged");
    let cases: [(&str, &dyn Fn(i64) -> i64); 3] = [
        ("end 2^62", &|_| 1 << 62),
        ("end 2170205185142300184", &|_| 2_170_205_185_142_300_184),
        ("end + 1", &|e| e + 1),
    ];
    for (k, (what, end)) in cases.iter().enumerate() {
        let root = scratch.join(format!("case{k}"));
        let isims = scratch.join(format!("isim{k}"));
        std::fs::create_dir_all(&isims).unwrap();
        forged_run(&src, &root.join("stop"), end);
        involve_container::pack(&root.join("stop"), &isims.join("stop.isim"), None)
            .unwrap_or_else(|e| panic!("{what}: {e}"));
        let folder = App::new(&[root.canonicalize().unwrap()], None);
        refused(&folder, "0/stop/trajectory.npz", what);
        let sim = App::new(&[isims.canonicalize().unwrap()], None);
        refused(&sim, "0/stop.isim", what);
    }
    let _ = std::fs::remove_dir_all(&scratch);
}
