//! `involve check --lay` (rung AK.11 of 1.25.0, the batch's item 9): the
//! laid scene as text, so an agent, or anyone without a browser, inspects
//! where the cords go before a run.
//!
//! **What is printed.**  Each cord's nodes (in `tendons.cables` order, then
//! route order) with their world places, each segment's length, rest length
//! and tension, and each contact's gap, all at the lay: the coordinates a
//! run starts from, before its first step.
//!
//! **Where it comes from.**  Nothing here is computed twice.  The lay is
//! `involve_tendon::prepare`'s solver, the one `involve run` steps, read
//! before its first step, which is exactly what a run records as frame 0
//! (`Prepared::run` pushes `tstate()` before it steps: the owner's Q9 (a),
//! no static solve).  So the segments' numbers are `tendon.npz`'s
//! `length`, `rest` and `tension` at frame 0, and the contacts' gaps its
//! `contact_gap`.  A node's places are its world data from the same
//! evaluation, by its kind as `involve_geom::route::cable_geometry` lays
//! its polyline: an end's or a via's point; a wrap's in-tangent point,
//! marker and out-tangent point; a drum's take-off.  The viewer's lay
//! (`involve_viewer::lay::laid`) is that polyline; `crates/involve/tests/
//! lay.rs` holds both equalities for every docs example with tendons.
//!
//! **The keys** of `--json`'s document ([`KEYS`]) are written in `involve
//! help check` (and so `docs/cli.md`); a unit test fails on a key the
//! document writes that the help does not name.

use std::fmt::Write as _;
use std::io::Write;

use involve_geom::num::V3;
use involve_geom::route::NodeGeom;
use involve_scene::Scene;
use involve_scene::json::{DumpOptions, Json, dumps};

/// The keys `--json`'s document writes, at every level: the document's,
/// a cable's, a node's, a segment's and a contact's.  The help names
/// each (a unit test holds it to [`crate::help::CHECK`]).
pub const KEYS: [&str; 15] = [
    "scene", "tendons", "cables", "contacts", "name", "closed", "nodes", "segments", "body",
    "type", "places", "length", "rest", "tension", "gap",
];

/// One node at the lay.
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    /// Its body's name.
    pub body: String,
    /// Its type as the scene names it (`end`, `via`, `wrap`, `drum`, ...).
    pub kind: String,
    /// Its places in the world (m): one, or a wrap's three (in-tangent
    /// point, marker, out-tangent point).
    pub places: Vec<V3>,
}

/// One segment at the lay: segment j runs from node j to node j + 1 (a
/// closed cord's last back to its first).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    /// Its length (m): its span and its wraps' arcs to their markers.
    pub length: f64,
    /// Its rest length (m).
    pub rest: f64,
    /// Its tension (N).
    pub tension: f64,
}

/// One cord at the lay.
#[derive(Clone, Debug, PartialEq)]
pub struct Cord {
    /// Its name.
    pub name: String,
    /// Whether it closes on itself (a belt).
    pub closed: bool,
    /// Its nodes in route order.
    pub nodes: Vec<Node>,
    /// Its segments in route order.
    pub segments: Vec<Segment>,
}

/// One contact at the lay.
#[derive(Clone, Debug, PartialEq)]
pub struct Contact {
    /// Its name as tendon.npz's meta writes it.
    pub name: String,
    /// Its gap (m, positive open), as its column reads it.
    pub gap: f64,
}

/// The scene at the lay.
#[derive(Clone, Debug, PartialEq)]
pub struct Lay {
    /// The cords, in `tendons.cables` order.
    pub cords: Vec<Cord>,
    /// The contacts, in `scenario.contacts` order.
    pub contacts: Vec<Contact>,
}

/// A node's places by its kind, as `route::cable_geometry` lays its
/// polyline (module doc).
fn places(geom: &NodeGeom, w: &involve_geom::route::NodeWorld) -> Vec<V3> {
    match geom {
        NodeGeom::End { .. } | NodeGeom::Via { .. } => vec![w.x],
        NodeGeom::Wrap { .. } => vec![w.inp, w.m, w.out],
        NodeGeom::Drum { .. } => vec![w.inp],
    }
}

/// The scene laid as `involve run` lays it (module doc); the tendon
/// mode's refusal when it cannot be.  A scene with no `tendons` section is
/// the caller's to say so of.
///
/// # Errors
///
/// What `involve_tendon::prepare` refuses, and (never seen: the solver
/// makes one evaluation a cord) a cord whose evaluation is missing.
pub fn lay(sc: &Scene) -> Result<Lay, involve_tendon::Error> {
    let prepared = involve_tendon::prepare(sc, None, None)?;
    let sol = prepared.solver();
    let md = &sol.model;
    let ev = &sol.last;
    let mut cords = Vec::with_capacity(md.cables.len());
    for (ci, c) in md.cables.iter().enumerate() {
        // no silent fallback: a cord the lay did not evaluate is refused by name
        let (Some(g), Some(s)) = (ev.geo.get(ci), ev.segs.get(ci)) else {
            return Err(involve_tendon::Error::Tendon(format!(
                "cord {}: the lay has no evaluation of it",
                c.name
            )));
        };
        let nodes = c
            .nodes
            .iter()
            .zip(&g.w)
            .enumerate()
            .map(|(k, (n, w))| Node {
                body: md
                    .bodies
                    .get(n.body)
                    .map(|b| b.name.clone())
                    .unwrap_or_default(),
                kind: c.types.get(k).copied().unwrap_or_default().to_string(),
                places: places(&n.geom, w),
            })
            .collect();
        let segments = s
            .ell
            .iter()
            .zip(&s.l0)
            .zip(&s.p)
            .map(|((&length, &rest), &tension)| Segment {
                length,
                rest,
                tension,
            })
            .collect();
        cords.push(Cord {
            name: c.name.clone(),
            closed: c.closed,
            nodes,
            segments,
        });
    }
    let contacts = md
        .contacts
        .iter()
        .zip(sol.contact_gap())
        .map(|(c, gap)| Contact {
            name: c.name.clone(),
            gap,
        })
        .collect();
    Ok(Lay { cords, contacts })
}

fn obj(pairs: Vec<(&str, Json)>) -> Json {
    Json::Object(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn v3(v: V3) -> Json {
    Json::Array(v.iter().map(|&x| Json::Float(x)).collect())
}

/// The options `--json` writes with: two spaces a level, keys in the
/// order written.
fn options() -> DumpOptions {
    DumpOptions {
        indent: Some(2),
        ..DumpOptions::scene()
    }
}

impl Lay {
    /// `--json`'s document: `scene`, `tendons` (true), `cables` (each
    /// `name`, `closed`, `nodes` (each `body`, `type`, `places`) and
    /// `segments` (each `length`, `rest`, `tension`)) and `contacts` (each
    /// `name`, `gap`), every float in its shortest form that reads back to
    /// the same number.
    #[must_use]
    pub fn json(&self, scene: &str) -> String {
        let cables = self
            .cords
            .iter()
            .map(|c| {
                let nodes = c
                    .nodes
                    .iter()
                    .map(|n| {
                        obj(vec![
                            ("body", Json::Str(n.body.clone())),
                            ("type", Json::Str(n.kind.clone())),
                            (
                                "places",
                                Json::Array(n.places.iter().map(|&p| v3(p)).collect()),
                            ),
                        ])
                    })
                    .collect();
                let segments = c
                    .segments
                    .iter()
                    .map(|s| {
                        obj(vec![
                            ("length", Json::Float(s.length)),
                            ("rest", Json::Float(s.rest)),
                            ("tension", Json::Float(s.tension)),
                        ])
                    })
                    .collect();
                obj(vec![
                    ("name", Json::Str(c.name.clone())),
                    ("closed", Json::Bool(c.closed)),
                    ("nodes", Json::Array(nodes)),
                    ("segments", Json::Array(segments)),
                ])
            })
            .collect();
        let contacts = self
            .contacts
            .iter()
            .map(|c| {
                obj(vec![
                    ("name", Json::Str(c.name.clone())),
                    ("gap", Json::Float(c.gap)),
                ])
            })
            .collect();
        let doc = obj(vec![
            ("scene", Json::Str(scene.to_string())),
            ("tendons", Json::Bool(true)),
            ("cables", Json::Array(cables)),
            ("contacts", Json::Array(contacts)),
        ]);
        format!("{}\n", dumps(&doc, &options()))
    }

    /// The table: a block a cord (its nodes' places, a wrap's three named,
    /// then its segments), then the contacts.
    #[must_use]
    pub fn table(&self, scene: &str) -> String {
        let mut s = String::new();
        let _ = writeln!(
            s,
            "{scene}: the lay (a run's frame 0): {}, {}",
            crate::counted(self.cords.len(), "cord"),
            crate::counted(self.contacts.len(), "contact")
        );
        for c in &self.cords {
            let _ = writeln!(
                s,
                "\ncord {}{}: {}, {}",
                c.name,
                if c.closed { " (closed)" } else { "" },
                crate::counted(c.nodes.len(), "node"),
                crate::counted(c.segments.len(), "segment")
            );
            let _ = writeln!(
                s,
                "  {:>4}  {:<16} {:<7} {:<9} {:>14} {:>14} {:>14}",
                "node", "body", "type", "place", "x (m)", "y (m)", "z (m)"
            );
            for (k, n) in c.nodes.iter().enumerate() {
                let labels: &[&str] = if n.places.len() == 3 {
                    &["in", "marker", "out"]
                } else if n.kind == "drum" {
                    &["take-off"]
                } else {
                    &["point"]
                };
                for (i, p) in n.places.iter().enumerate() {
                    let (kk, body, kind) = if i == 0 {
                        (k.to_string(), n.body.as_str(), n.kind.as_str())
                    } else {
                        (String::new(), "", "")
                    };
                    let _ = writeln!(
                        s,
                        "  {kk:>4}  {body:<16} {kind:<7} {:<9} {:>14.6e} {:>14.6e} {:>14.6e}",
                        labels.get(i).copied().unwrap_or(""),
                        p[0],
                        p[1],
                        p[2]
                    );
                }
            }
            let n = c.nodes.len();
            let _ = writeln!(
                s,
                "  {:>7}  {:>4}  {:>4} {:>14} {:>14} {:>14}",
                "segment", "from", "to", "length (m)", "rest (m)", "tension (N)"
            );
            for (j, g) in c.segments.iter().enumerate() {
                let to = if n == 0 { 0 } else { (j + 1) % n };
                let _ = writeln!(
                    s,
                    "  {j:>7}  {j:>4}  {to:>4} {:>14.6e} {:>14.6e} {:>14.6e}",
                    g.length, g.rest, g.tension
                );
            }
        }
        if !self.contacts.is_empty() {
            let _ = writeln!(s, "\n  {:<40} {:>14}", "contact", "gap (m)");
            for c in &self.contacts {
                let _ = writeln!(s, "  {:<40} {:>14.6e}", c.name, c.gap);
            }
        }
        s
    }
}

/// `--lay` once the start checks pass: the lay on `out` (a table, or
/// under `json` the document) and 0, or the tendon mode's refusal on `err`
/// with `involve run`'s status for it (65 the scene, 1 a lay that fails
/// as a run's first evaluation would).
pub fn print(sc: &Scene, scene: &str, json: bool, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    match lay(sc) {
        Ok(l) => {
            let text = if json { l.json(scene) } else { l.table(scene) };
            let _ = write!(out, "{text}");
            0
        }
        Err(e) => {
            let _ = writeln!(err, "involve check: {scene}: {e}");
            crate::setup_status(&e)
        }
    }
}

/// What `--lay` prints for a scene with no `tendons` section: the line,
/// or under `--json` the document with `tendons` false and empty lists.
#[must_use]
pub fn untendoned(scene: &str, json: bool) -> String {
    if json {
        let doc = obj(vec![
            ("scene", Json::Str(scene.to_string())),
            ("tendons", Json::Bool(false)),
            ("cables", Json::Array(Vec::new())),
            ("contacts", Json::Array(Vec::new())),
        ]);
        format!("{}\n", dumps(&doc, &options()))
    } else {
        format!("{scene}: no tendons section: nothing is laid\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every key of `v`, at every level, into `found`.
    fn keys(v: &Json, found: &mut Vec<String>) {
        match v {
            Json::Object(o) => {
                for (k, x) in o {
                    found.push(k.clone());
                    keys(x, found);
                }
            }
            Json::Array(a) => a.iter().for_each(|x| keys(x, found)),
            _ => {}
        }
    }

    /// Every key the document writes is one [`KEYS`] lists, and every
    /// one of [`KEYS`] is named in `involve help check` as a quoted key
    /// (the pass line: the keys are written
    /// in the help, and so in docs/cli.md, which is the help).
    #[test]
    fn every_key_the_document_writes_is_in_the_help() {
        let lay = Lay {
            cords: vec![Cord {
                name: "c".into(),
                closed: false,
                nodes: vec![Node {
                    body: "B".into(),
                    kind: "end".into(),
                    places: vec![[0.0; 3]],
                }],
                segments: vec![Segment {
                    length: 1.0,
                    rest: 1.0,
                    tension: 0.0,
                }],
            }],
            contacts: vec![Contact {
                name: "A.f|B.g".into(),
                gap: 0.5,
            }],
        };
        let doc = involve_scene::json::loads(&lay.json("s.json")).unwrap();
        let mut found = Vec::new();
        keys(&doc, &mut found);
        found.sort();
        found.dedup();
        let mut want: Vec<String> = KEYS.iter().map(ToString::to_string).collect();
        want.sort();
        assert_eq!(found, want, "the document's keys and KEYS differ");
        let help = crate::help::CHECK
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        for k in KEYS {
            assert!(
                help.contains(&format!("\"{k}\"")),
                "involve help check does not name the --lay key \"{k}\""
            );
        }
        // the empty document writes the same top-level keys
        let none = involve_scene::json::loads(&untendoned("s.json", true)).unwrap();
        let Json::Object(top) = none else {
            panic!("not an object")
        };
        let top: Vec<&str> = top.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(top, ["scene", "tendons", "cables", "contacts"]);
    }
}
