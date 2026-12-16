//! Rung AL.8's test of the evaluations' store (1.26.0's item 3, `Store`): the storage a
//! discarded evaluation leaves is refilled by the next, value for value, so a run's bits do not
//! depend on what the store held.  Two solvers step one scene side by side, one as a run steps
//! it and one with its store emptied before every step (each evaluation of that step's first
//! Newton iterate then allocates afresh, as before AL.8); their states agree to the bit at every
//! step.  The scenes: a drum paying out over a wrap with a slide's friction handing over
//! (`friction_handover`: the drums' Jacobians and take-off rows refilled, line searches
//! replacing trials), and three closed cords on their pulleys (`belt_ratio`: a closed route,
//! which allocates as it did, beside the open rows refilled).

use super::Solver;
use crate::model::Model;

/// The scenes stepped, each to this many steps of its own h.
const STEPS: usize = 400;

fn solver(text: &str) -> Solver {
    let sc = involve_scene::Scene::parse(text, None).unwrap_or_else(|e| panic!("{e}"));
    sc.validate().unwrap_or_else(|e| panic!("{e:?}"));
    let md = Model::new(&sc, None).unwrap_or_else(|e| panic!("{e}"));
    Solver::new(md).unwrap_or_else(|e| panic!("{e}"))
}

fn bits(s: &Solver) -> Vec<u64> {
    [&s.q, &s.v, &s.s, &s.lam, &s.ff, &s.rz]
        .into_iter()
        .flatten()
        .chain(std::iter::once(&s.t))
        .map(|v| v.to_bits())
        .collect()
}

#[test]
#[expect(
    clippy::cast_precision_loss,
    reason = "a step count far below 2^53: exact in f64"
)]
fn a_run_is_the_same_with_its_store_emptied_at_every_step() {
    for (name, text) in [
        (
            "friction_handover",
            include_str!("../../../../tests/ladders/friction_handover/scene.json"),
        ),
        (
            "belt_ratio",
            include_str!("../../../../tests/ladders/belt_ratio/scene.json"),
        ),
    ] {
        let (mut kept, mut emptied) = (solver(text), solver(text));
        let h = kept.model.h;
        for i in 1..=STEPS {
            let t1 = i as f64 * h;
            kept.step(h, t1, 0)
                .unwrap_or_else(|e| panic!("{name}: {e}"));
            emptied.release_store();
            emptied
                .step(h, t1, 0)
                .unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(bits(&kept), bits(&emptied), "{name}: step {i}");
        }
        let c = kept.counters;
        assert_eq!(c.newton_iters, emptied.counters.newton_iters, "{name}");
        println!(
            "{name}: {STEPS} steps the same with the store kept and emptied ({} Newton \
             iterations, {} halved)",
            c.newton_iters, c.halvings
        );
    }
}
