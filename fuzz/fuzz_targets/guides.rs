//! `involve guides`' whole path on arbitrary bytes (rung AK.4 of 1.25.0,
//! the owner's ruling 3 on AK.2's verifier's note 4): the first byte picks
//! the deflection (inferred, or one of two given within the format's
//! bounds), the second the kinds (a bit each of the format's seven, none
//! set meaning all), the rest is the STL.  What `read_stl_valid` takes runs
//! through `involve_geom::fit`, each patch's `guides[]` entry written, read
//! back by `Scene::parse` and `Scene::validate`, judged by `MeshJudge::verdict` (the start
//! check's rule), as the command runs them, a candidate's first sampling
//! bounded at `MOST` (the command's bound is `FIT_SAMPLES_MAX`); an
//! inferred deflection past the format's bound is refused by name.
//! Neither panics; the `--json` document reads back as JSON; every printed
//! guide is of a kind asked for and was judged on the mesh; the deflection
//! is finite and positive; and the printed guides, read back as one scene
//! at the printed deflection, pass the format's validator (`Scene::validate`,
//! as `involve check` runs it before judging: AK.4 attempt 1's verifier
//! found guides past `validate::GUIDE`'s ±1000 m printed from a mesh the STL
//! reader takes, which this target did not then check); and a body's shape
//! offered (rung AK.7) reads back in a body with no mesh and passes the
//! validator, and the document has a `shape` exactly when one is offered.
//! Since rung AL.12 (1.26.0) each printed guide, read back, is sampled at
//! the scene's spacing halved until its total count passes the sampler's
//! bound (`guides::SAMPLES_MOST`, `start.guide_samples_most`): past it, or
//! uncountable, `sample` refuses by name with the cap before a sample is
//! made; under this target's `MOST` it samples no more than it reckoned.
#![no_main]

use involve_cli::guides::{document, guides_at_most, offer, scene_with, scene_with_shape};
use involve_monitors::guides::{SAMPLES_MOST, compile, sample, sample_count};
use involve_scene::guides::KINDS;
use involve_scene::json::loads;
use involve_scene::read_stl_valid;

/// The most samples a candidate's first judgement may make here (the
/// command's is `FIT_SAMPLES_MAX`, 2^24): a patch of the fitter's judged at
/// the command's bound takes seconds to tens of seconds under the fuzzing
/// build's instrumentation and up to gigabytes, past libFuzzer's 10 s and
/// 2 GB (two timeouts on the manual's post mutated to a face 71.5 m long,
/// 3.6 M samples, at AK.4), a cost the bound states, not a fault; here
/// every step of the path still runs, on candidates up to this size.
const MOST: usize = 1 << 16;

/// The deflections the first byte picks among (m): inferred, a fine
/// export's, a coarse one's (both within `DEFLECTION`'s bounds).
const GIVEN: [Option<f64>; 3] = [None, Some(1e-6), Some(1e-3)];

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let [pick, mask, stl @ ..] = data else {
        return;
    };
    let given = GIVEN[usize::from(*pick) % GIVEN.len()];
    let kinds: Vec<&str> = KINDS
        .iter()
        .enumerate()
        .filter(|&(i, _)| mask & (1 << i) != 0)
        .map(|(_, k)| *k)
        .collect();
    let Ok(m) = read_stl_valid(stl) else {
        return;
    };
    let Ok(g) = guides_at_most(&m, given, &kinds, MOST) else {
        // an inferred deflection past the format's bound: refused by name
        // (the message is the command's 65)
        return;
    };
    assert!(
        g.deflection.is_finite() && g.deflection > 0.0,
        "a deflection that is not a length: {}",
        g.deflection
    );
    for k in &g.kept {
        assert!(
            k.verdict.on_mesh,
            "a printed guide the rule refuses: {}",
            k.entry
        );
        assert!(
            kinds.is_empty() || kinds.contains(&k.patch.shape.kind()),
            "a guide of a kind not asked for: {}",
            k.entry
        );
    }
    let entries: Vec<&str> = g.kept.iter().map(|k| k.entry.as_str()).collect();
    let read_back = scene_with(&entries, g.deflection);
    assert!(
        read_back.is_ok(),
        "printed guides the format refuses: {:?}",
        read_back.err()
    );
    // the sampler's total bound (rung AL.12): each guide at ever finer steps, until refused
    if let Ok(sc) = &read_back {
        for guide in sc.bodies.iter().flat_map(|b| &b.guides) {
            let cg = compile(guide);
            let mut step = sc.solver.spacing;
            for _ in 0..64 {
                match sample_count(&cg, step, None) {
                    Some(k) if k <= MOST => {
                        let made = sample(&cg, step, None).map(|(x, _)| x.len());
                        assert!(
                            made.as_ref().is_ok_and(|&n| n <= k),
                            "{made:?} samples where {k} were reckoned"
                        );
                    }
                    Some(k) if k <= SAMPLES_MOST => {}
                    k => {
                        let e = sample(&cg, step, None).map(|_| ());
                        assert!(
                            e.as_ref().is_err_and(|e| e.0.contains("radius_out")
                                || e.0.contains("start.guide_samples_most")),
                            "{k:?} samples past the cap not refused by name: {e:?}"
                        );
                        break;
                    }
                }
                step /= 2.0;
            }
        }
    }
    let offered = offer(&g);
    assert!(
        offered.shape.is_none() || g.cover.closed,
        "a shape offered for an open mesh"
    );
    if let Some(w) = &offered.shape {
        let read_back = scene_with_shape(&w.entry);
        assert!(
            read_back.is_ok(),
            "an offered shape the format refuses: {:?}",
            read_back.err()
        );
    }
    let doc = document(&g);
    let read = loads(&doc);
    assert!(read.is_ok(), "the --json document does not read: {doc}");
    let Ok(read) = read else { return };
    assert_eq!(
        read.get("shape").is_some(),
        offered.shape.is_some(),
        "the document's shape is not the one offered: {doc}"
    );
});
