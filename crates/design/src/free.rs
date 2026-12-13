//! `free_body` (rung AC.7, goal-v1.19.0's item 4): each free body of the
//! tendon mode (`bodies[]` of kind `free` beside a `tendons` section, six
//! coordinates, on the world: a free body with a `parent` is refused by the
//! reader) judged from the scene alone, before any stroke is posed.
//!
//! - **WARN** a free body that nothing can hold at rest: no cord's node, no
//!   spring's end, no force law's end (`tendons.forces[]`: a magnet, a
//!   damper, a bumper; since rung AJ.6), no stop's or contact's face and no
//!   pin or slot is on it, nor on any body it carries (a body whose chain
//!   of `parent`s reaches it, whose joint passes such a force on to it).
//!   Each of those is what puts a force on a free body; without one, its
//!   six coordinates answer to gravity and the scene's loads alone. The
//!   rule counts what is on the body, not whether it holds it, and does not
//!   weigh the loads: a load that bears the part up is not counted as a
//!   hold. A WARN, not a REFUSE: a part in free fall may be the design (the
//!   run steps it, and its fall is exact), and a cord tied to it, slack at
//!   rest, counts as holding it: it catches the part when it comes taut
//!   (the ladder's `dropped_part`). Its adjustment names the ways to hold
//!   it: a cord, a spring or a force law to it, a stop or a contact it
//!   lands on.
//!
//! Until 1.23.0 the force laws were not counted, so a load hung on a magnet
//! was warned, and the reason said "under gravity it falls from the first
//! step and nothing catches it" while the run lifted it on the magnet
//! (GitHub #30, triage 0034's `free.iscene`); the reason now says what is
//! on the body and what the rule does not weigh, and predicts no motion.
//!
//! The particle solver's `free` (a scene without `tendons`) is that
//! solver's, held by its contacts, and is not judged here. A ball joint
//! has no pose to refuse: its rotation vector is stepped by a product of
//! turns, so no pose of it is singular (`docs/model.md`, "Bodies and their
//! joints"), and this module has no rule for it. Regions: `body <name>:
//! free`.

use involve_scene::{Kind, Scene};

use crate::{Class, Finding, Findings, Level};

/// The `free_body` findings of `scene` (module doc).
pub fn check(scene: &Scene, found: &mut Findings) {
    let Some(t) = &scene.tendons else { return };
    let scn = &scene.scenario;
    // every body something can put a force on, by name
    let mut touched: Vec<&str> = Vec::new();
    for c in &t.cables {
        touched.extend(c.nodes.iter().map(|n| n.body.as_str()));
    }
    for s in &t.springs {
        touched.push(&s.body_a);
        touched.extend(s.body_b.as_deref());
    }
    // rung AJ.6 (GitHub #30): a force law's ends, as a spring's (a load hung on a magnet)
    for f in &t.forces {
        touched.push(&f.body_a);
        touched.extend(f.body_b.as_deref());
    }
    for p in &t.pins {
        touched.extend([p.body_a.as_str(), p.body_b.as_str()]);
    }
    for s in &t.slots {
        touched.extend([s.body_a.as_str(), s.body_b.as_str()]);
    }
    for s in &scn.stops {
        touched.extend([s.body_a.as_str(), s.body_b.as_str()]);
    }
    for c in &scn.contacts {
        touched.extend([c.body_a.as_str(), c.body_b.as_str()]);
    }
    let parent = |name: &str| {
        scene
            .bodies
            .iter()
            .find(|b| b.name == name)
            .and_then(|b| b.parent.as_deref())
    };
    // whether `name` is `free` or carried by it, through its parents (bounded by the bodies'
    // count: the reader refuses a cycle, so this only guards against reading one twice)
    let carried_by = |name: &str, free: &str| {
        let mut at = Some(name);
        for _ in 0..=scene.bodies.len() {
            match at {
                Some(n) if n == free => return true,
                Some(n) => at = parent(n),
                None => return false,
            }
        }
        false
    };
    let gravity = scn.gravity.iter().any(|g| *g != 0.0);
    for b in scene.bodies.iter().filter(|b| b.kind == Kind::Free) {
        if touched.iter().any(|n| carried_by(n, &b.name)) {
            continue;
        }
        // what acts on it, in the rule's count; no prediction of the run (rung AJ.6)
        let what = if gravity {
            "gravity and the scene's loads"
        } else {
            "the scene's loads"
        };
        found.add(
            Finding::new(
                Level::Warn,
                Class::FreeBody,
                format!("body {}: free", b.name),
                format!(
                    "nothing can hold it at rest: no cord, spring, force law, stop, contact, pin \
                     or slot is on it or on a body it carries, so only {what} act on it. Not \
                     counted: the loads, as a hold (the rule counts what is on the body, not \
                     whether it holds it); the run steps it"
                ),
            )
            .body(&b.name)
            .adjust(format!(
                "tie a cord, a spring or a force law to {}, or give it a stop or a contact to \
                 land on",
                b.name
            )),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::check;
    use crate::{Class, Findings, Level};

    /// A free part under gravity and a ball on it, the tie between two fixed bodies or, with
    /// `to`, from the frame to the body `to` names; `forces`, `tendons.forces[]`'s entries.
    fn scene_with(to: &str, forces: &str) -> involve_scene::Scene {
        let src = format!(
            r#"{{"involve_scene": 15,
             "bodies": [{{"name": "Frame", "kind": "fixed"}},
                        {{"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}},
                        {{"name": "Part", "kind": "free", "position": [0, 0, -0.1], "mass": 0.1,
                          "inertia": [[1e-5, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]]}},
                        {{"name": "Bob", "kind": "ball", "parent": "Part", "point": [0, 0, -0.1],
                          "position": [0, 0, -0.15], "mass": 0.05,
                          "inertia": [[2e-6, 0, 0], [0, 2e-6, 0], [0, 0, 2e-6]]}}],
             "scenario": {{"gravity": [0, 0, -9.81], "duration": 0.01, "output_rate": 100}},
             "solver": {{"mode": "tendon"}},
             "tendons": {{"cables": [{{"name": "c", "EA": 500, "diameter": 0.001,
               "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0]}},
                         {{"type": "end", "body": "{to}", "point": [0, 0, 0]}}]}}],
               "forces": [{forces}]}}}}"#
        );
        involve_scene::Scene::parse(&src, None).unwrap()
    }

    /// [`scene_with`] without force laws.
    fn scene(to: &str) -> involve_scene::Scene {
        scene_with(to, "")
    }

    /// Rung AC.7's `free_body`: a free part nothing reaches is one WARN on its body, named
    /// `body Part: free`; a cord to the part, or to the ball it carries (whose joint passes
    /// the cord's pull on to it), holds it, and so does nothing else: the ball itself, not a
    /// free body, is never judged.
    #[test]
    fn a_free_body_nothing_holds_is_warned_and_one_its_child_holds_is_not() {
        let found = |to: &str| {
            let mut f = Findings::default();
            check(&scene(to), &mut f);
            f.list().to_vec()
        };
        let loose = found("Anchor");
        assert_eq!(loose.len(), 1, "{loose:?}");
        assert_eq!(
            (loose[0].level, loose[0].class, loose[0].region.as_str()),
            (Level::Warn, Class::FreeBody, "body Part: free")
        );
        // rung AJ.6: what it counts and does not, and no prediction of the run
        assert!(
            loose[0]
                .reason
                .contains("only gravity and the scene's loads act on it")
                && loose[0]
                    .reason
                    .contains("Not counted: the loads, as a hold")
                && !loose[0].reason.contains("falls"),
            "{}",
            loose[0].reason
        );
        assert_eq!(loose[0].body.as_deref(), Some("Part"));
        assert!(found("Part").is_empty());
        assert!(found("Bob").is_empty());
    }

    /// Rung AJ.6 (GitHub #30, triage 0034's `free.iscene`): a force law on the free part, or on
    /// the ball it carries, counts as on it, as a spring's end does: a load hung on a magnet is
    /// not warned.  The world's end alone (no `body_b`) is on no body.
    #[test]
    fn a_force_law_on_a_free_body_counts_as_on_it() {
        let law = |on: &str| {
            format!(
                r#"{{"name": "m", "kind": "magnet", "body_a": "{on}", "point_a": [0, 0, 0],
                    "point_b": [0, 0, -0.099], "F0": 5, "g0": 0.002}}"#
            )
        };
        let found = |forces: &str| {
            let mut f = Findings::default();
            check(&scene_with("Anchor", forces), &mut f);
            f.list().to_vec()
        };
        assert!(found(&law("Part")).is_empty());
        assert!(found(&law("Bob")).is_empty());
        let off = found(&law("Anchor"));
        assert_eq!(off.len(), 1, "{off:?}");
        assert_eq!(off[0].region, "body Part: free");
    }
}
