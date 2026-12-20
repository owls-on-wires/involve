//! The npz reader on arbitrary bytes (rung V.3): every member's header and
//! array, the trajectory view over the same bytes, each display field, the
//! tension range and a chunk of frames (the IVF1 encoder); and the same
//! bytes read as a run's `tendon.npz` against a seed scene with a wrap
//! (rung N.3, `/api/turns`) and as its joints (rung N.6, `&joints=1`),
//! with a frame count the bytes choose; and as its springs' series (rung
//! F.4, `&springs=1`) against the faults scene (no spring: the meta alone)
//! and the smoke spring run's (one spring: the arrays); and as its twisted
//! segments' series (rung J.5, `&twists=1`) against the faults scene (no
//! twist: the meta alone) and the ladder's `twist_statics` (one twisted
//! segment, `string:0`: the arrays); and as its force laws' series (rung
//! AD.6, `&forces=1`) against the faults scene (no force law: the meta
//! alone) and the ladder's `bumper_settle` (one bumper, `pad`: `meta.forces`'
//! `{name, kind}` entries and the arrays); never a panic, whatever the
//! headers claim.
#![no_main]

use std::path::Path;
use std::sync::{Arc, OnceLock};

use involve_scene::Scene;

use involve_viewer::npz::{Npz, Shared};
use involve_viewer::traj::TrajectoryView;
use involve_viewer::turns::{Forces, Joints, Rates, Springs, Src, Turns, Twists};

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    // the turns reader's scene, read once (below)
    static SCENE: OnceLock<Option<Scene>> = OnceLock::new();
    // the springs reader's second scene (rung F.4): one with a spring
    static SPRING: OnceLock<Option<Scene>> = OnceLock::new();
    // the twists reader's second scene (rung J.5): one with a twisted segment
    static TWIST: OnceLock<Option<Scene>> = OnceLock::new();
    // the force laws' reader's second scene (rung AD.6): one with a bumper
    static FORCE: OnceLock<Option<Scene>> = OnceLock::new();
    let bytes = Arc::new(data.to_vec());
    if let Ok(mut z) = Npz::from_bytes(Shared(bytes.clone()), Path::new("fuzz.npz")) {
        for name in z.files() {
            let _ = z.header(&name);
            if let Ok(a) = z.array(&name) {
                let _ = a.to_f64();
                let _ = a.to_i64();
                let _ = a.to_str();
            }
        }
    }
    // the turns reader: the smoke subset's faults scene (a wrap, a via,
    // four cords), any frame count from the data's first byte
    if let Some(sc) = SCENE
        .get_or_init(|| Scene::load(involve_fuzz::golden().join("T1/faults/scene.json")).ok())
        .as_ref()
    {
        let frames = usize::from(data.first().copied().unwrap_or(0) % 8);
        if let Ok(t) = Turns::read(Src::Bytes(bytes.clone()), Path::new("fuzz.npz"), sc, frames) {
            let _ = t.json(0, 8);
            let _ = t.json(frames.saturating_sub(1), usize::MAX);
        }
        // the joints' rates (rung M.6), joined to the joints as the server joins them
        let rates = Rates::read(Src::Bytes(bytes.clone()), Path::new("fuzz.npz"), sc, frames).ok();
        if let Some(r) = &rates {
            let _ = r.per_frame();
        }
        if let Ok(j) = Joints::read(Src::Bytes(bytes.clone()), Path::new("fuzz.npz"), sc, frames) {
            let _ = j.json(0, 8, None);
            let _ = j.json(frames.saturating_sub(1), usize::MAX, None);
            let _ = j.json(0, usize::MAX, rates.as_ref());
            let _ = j.per_frame();
        }
        // the spring's scene reads or the target refuses to start, naming it (AN.3's verifier's
        // note 8: until rung AN.4 a scene that stopped loading dropped the spring with no word)
        let spring = SPRING.get_or_init(|| {
            let f = involve_fuzz::spring_scene();
            #[expect(
                clippy::panic,
                reason = "the target without its spring scene must not start: stop at once, naming it"
            )]
            let s = Scene::load(&f).unwrap_or_else(|e| panic!("the fuzz seed scene {}: {e}", f.display()));
            Some(s)
        });
        for sc in [Some(sc), spring.as_ref()].into_iter().flatten() {
            if let Ok(s) =
                Springs::read(Src::Bytes(bytes.clone()), Path::new("fuzz.npz"), sc, frames)
            {
                let _ = s.json(0, 8);
                let _ = s.json(frames.saturating_sub(1), usize::MAX);
                let _ = s.per_frame();
            }
        }
        let twist = TWIST.get_or_init(|| {
            Scene::load(involve_fuzz::ladders().join("twist_statics/scene.json")).ok()
        });
        for sc in [Some(sc), twist.as_ref()].into_iter().flatten() {
            if let Ok(t) =
                Twists::read(Src::Bytes(bytes.clone()), Path::new("fuzz.npz"), sc, frames)
            {
                let _ = t.json(0, 8);
                let _ = t.json(frames.saturating_sub(1), usize::MAX);
                let _ = t.per_frame();
            }
        }
        let force = FORCE.get_or_init(|| {
            Scene::load(involve_fuzz::ladders().join("bumper_settle/scene.json")).ok()
        });
        for sc in [Some(sc), force.as_ref()].into_iter().flatten() {
            if let Ok(f) =
                Forces::read(Src::Bytes(bytes.clone()), Path::new("fuzz.npz"), sc, frames)
            {
                let _ = f.json(0, 8);
                let _ = f.json(frames.saturating_sub(1), usize::MAX);
                let _ = f.per_frame();
            }
        }
    }
    let Ok(v) = TrajectoryView::open_bytes(bytes, Path::new("fuzz.npz")) else {
        return;
    };
    for k in ["X", "Q", "angle", "x", "tension", "ctype"] {
        let _ = v.field(k);
    }
    let _ = v.tension_range();
    let _ = involve_viewer::frames::encode_chunk(&v, 0, 8);
    let _ = involve_viewer::frames::encode_chunk(&v, v.len().saturating_sub(1), 8);
});
