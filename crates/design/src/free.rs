//! `free_body` (rung AC.7, goal-v1.19.0's item 4): each free body of the
//! tendon mode (`bodies[]` of kind `free` beside a `tendons` section, six
//! coordinates, on the world: a free body with a `parent` is refused by the
//! reader) judged from the scene alone, before any stroke is posed.
//!
//! - **WARN** a free body that nothing can hold at rest: no cord's node, no
//!   spring's end, no stop's or contact's face and no pin or slot is on it,
//!   nor on any body it carries (a body whose chain of `parent`s reaches
//!   it, whose joint passes such a force on to it). Each of those is what
//!   puts a force on a free body; without one, its six coordinates answer
//!   to gravity and the scene's loads alone, so under gravity it falls from
//!   the first step and nothing catches it, and with none it stays where it
//!   is laid only because nothing pushes it. A WARN, not a REFUSE: a part
//!   in free fall may be the design (the run steps it, and its fall is
//!   exact), and a cord tied to it, slack at rest, counts as holding it: it
//!   catches the part when it comes taut (the ladder's `dropped_part`). Its
//!   adjustment names the ways to hold it: a cord or a spring to it, a stop
//!   or a contact it lands on.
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
        let what = if gravity {
            "under gravity it falls from the first step and nothing catches it"
        } else {
            "it stays where it is laid only because nothing pushes it"
        };
        found.add(
            Finding::new(
                Level::Warn,
                Class::FreeBody,
                format!("body {}: free", b.name),
                format!(
                    "nothing can hold it at rest: no cord, spring, stop, contact, pin or slot is \
                     on it or on a body it carries, so {what}"
                ),
            )
            .body(&b.name)
            .adjust(format!(
                "tie a cord or a spring to {}, or give it a stop or a contact to land on",
                b.name
            )),
        );
    }
}
