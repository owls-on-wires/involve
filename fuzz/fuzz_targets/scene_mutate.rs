//! Structure-aware scenes (rung V.3): a seed scene from the smoke subset
//! with up to three edits (a value replaced by a special number, a string,
//! another type, a name; a value removed or repeated), so that most inputs
//! are a scene the reader takes but for the edit.  The reader and the
//! rules never panic; a scene they take builds its model and, when asked,
//! runs a few steps without a panic (the solver's own refusals are
//! errors, not crashes).  The viewer's lay of a valid scene (rung N.4:
//! a scene alone's cords as laid and `/api/nodes`, which read the same
//! scene; `involve_viewer::lay`) never panics either, nor its springs
//! (rung E.3, 1.6.0: `/api/nodes?springs=1`), nor its couplings' pitch
//! circles (rung U.9, 1.12.0: `/api/nodes?couplings=1`).
#![no_main]

use involve_fuzz::Mutation;
use involve_scene::Scene;

libfuzzer_sys::fuzz_target!(|m: Mutation| {
    let Some((text, file)) = m.apply() else {
        return;
    };
    let Ok(s) = Scene::parse(&text, Some(file)) else {
        return;
    };
    if s.validate().is_err() {
        return;
    }
    let step = s
        .tendons
        .as_ref()
        .and_then(|t| t.settings.step)
        .unwrap_or(1e-3);
    // what the viewer draws of it (`/api/run` of the scene alone, `/api/nodes`,
    // with each via's bend radius as rung N.3 asks for it)
    let _ = involve_viewer::lay::nodes_json(&s, involve_viewer::lay::Bends::Radii);
    // and its springs (rung E.3, 1.6.0: `/api/nodes?springs=1`, each rest
    // length the solver's lay)
    let _ = involve_viewer::lay::springs_json(&s, involve_viewer::app::TURNS_VALUES_MAX);
    // and its couplings (rung U.9, 1.12.0: `/api/nodes?couplings=1`, the
    // pitch circles and the rack's line at the pose)
    let _ = involve_viewer::lay::couplings_json(&s, involve_viewer::app::TURNS_VALUES_MAX);
    if !m.run {
        let _ = involve_tendon::model::Model::new(&s, None);
        return;
    }
    // a few output frames at most, and no more than a few dozen steps
    let duration = (2.0 / s.scenario.output_rate)
        .min(20.0 * step)
        .min(s.scenario.duration)
        .min(0.01);
    let _ = involve_tendon::run::run(&s, Some(duration), None);
});
