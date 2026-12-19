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
//! **The springs** (rung AM.17, 1.27.0's item 9): each point spring
//! (`tendons.springs[]` with two ends) and each force law
//! (`tendons.forces[]`: a magnet, a damper, a bumper), in the model's
//! order, which is `tendon.npz`'s `meta.springs` then `meta.forces`: its two
//! ends in the world (the same evaluation's poses at its points, as the
//! solver's own `spring_ends` reads them), its length, its rest length (a
//! spring's or a bumper's `l0` as the lay set it; a magnet and a damper have
//! none) and its tension, the npz's sign: positive a pull, a push negative
//! (a compressed spring, a bumper), a damper's zero (no rate at the lay).
//! So `length` and `tension` are `spring_length` and `spring_force`, or
//! `force_law_length` and `force_law_force`, at frame 0
//! (`crates/involve/tests/lay.rs`).
//! Joint springs are not here: they have no line and no length.
//!
//! **The keys** of `--json`'s document ([`KEYS`]) are written in `involve
//! help check` (and so `docs/cli.md`); a unit test fails on a key the
//! document writes that the help does not name.

use std::fmt::Write as _;
use std::io::Write;
use std::path::Path;

use involve_geom::num::V3;
use involve_geom::route::NodeGeom;
use involve_scene::Scene;
use involve_scene::json::{DumpOptions, Json, dumps};

/// The keys `--json`'s document writes, at every level: the document's,
/// a cable's, a node's, a segment's and a contact's.  The help names
/// each (a unit test holds it to [`crate::help::CHECK`]).
/// Rung AM.17 added `springs`, `kind` and `bodies` (a spring's), at the end,
/// none renamed.
pub const KEYS: [&str; 18] = [
    "scene", "tendons", "cables", "contacts", "name", "closed", "nodes", "segments", "body",
    "type", "places", "length", "rest", "tension", "gap", "springs", "kind", "bodies",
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
    /// A curved node's (a wrap's or a drum's) circle in the world at the
    /// lay; `None` for an end or a via (rung AK.12: what `--lay-svg`
    /// draws round the node).
    pub circle: Option<Ring>,
}

/// A curved node's circle in the world (rung AK.12): the same evaluation's
/// centre and basis (`NodeWorld`'s `c`, `a`, `e1`, `e2`) and its radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    /// Its centre on the axis (m).
    pub c: V3,
    /// Its unit axis.
    pub a: V3,
    /// Where its angles are measured from (unit, across the axis).
    pub e1: V3,
    /// `a x e1`.
    pub e2: V3,
    /// The cord's centre radius (m).
    pub r: f64,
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

/// One point spring or force law at the lay (rung AM.17; module doc).
#[derive(Clone, Debug, PartialEq)]
pub struct Spring {
    /// Its name as the scene gives it.
    pub name: String,
    /// `spring` for a point spring, else the force law's kind as
    /// `tendon.npz`'s `meta.forces` writes it (`magnet`, `damper`, `bumper`).
    pub kind: String,
    /// Its first end's body, and its second's (`None`: the world).
    pub bodies: (String, Option<String>),
    /// Its two ends in the world (m).
    pub places: [V3; 2],
    /// Its length, the distance between its ends (m).
    pub length: f64,
    /// Its rest length (m): a spring's or a bumper's; `None` for a magnet
    /// or a damper, which have none.
    pub rest: Option<f64>,
    /// Its tension (N): positive a pull, a push negative (a compressed
    /// spring, a bumper).
    pub tension: f64,
}

/// The scene at the lay.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lay {
    /// The cords, in `tendons.cables` order.
    pub cords: Vec<Cord>,
    /// The contacts, in `scenario.contacts` order.
    pub contacts: Vec<Contact>,
    /// The point springs, then the force laws, each in the scene's order
    /// (rung AM.17).
    pub springs: Vec<Spring>,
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
                circle: n.circle().map(|ci| Ring {
                    c: w.c,
                    a: w.a,
                    e1: w.e1,
                    e2: w.e2,
                    r: ci.r,
                }),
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
    let springs = springs(md, ev)?;
    Ok(Lay {
        cords,
        contacts,
        springs,
    })
}

/// The point springs and the force laws at the lay (rung AM.17; module
/// doc): each one's ends as the solver's `spring_ends` and `force_ends`
/// place them, and its evaluation's length and force.
///
/// # Errors
///
/// (Never seen: the solver evaluates every spring and force law.) A count
/// of evaluations that is not the model's, refused with both counts.
fn springs(
    md: &involve_tendon::model::Model,
    ev: &involve_tendon::solver::Eval,
) -> Result<Vec<Spring>, involve_tendon::Error> {
    let name = |b: usize| md.bodies.get(b).map(|x| x.name.clone()).unwrap_or_default();
    let at = |b: usize, p: V3| ev.joints.poses.get(b).map_or(p, |pose| pose.point(p));
    let ends =
        |a: usize, pa: V3, b: Option<usize>, pb: V3| [at(a, pa), b.map_or(pb, |b| at(b, pb))];
    // no silent fallback: a spring or a force law the lay did not evaluate is refused
    // (and a body without its pose, so `at` below never takes its point as it is)
    if ev.springs.len() != md.springs.len()
        || ev.forces.len() != md.forces.len()
        || ev.joints.poses.len() != md.bodies.len()
    {
        return Err(involve_tendon::Error::Tendon(format!(
            "the lay evaluated {} of {} springs, {} of {} force laws and {} of {} bodies' poses",
            ev.springs.len(),
            md.springs.len(),
            ev.forces.len(),
            md.forces.len(),
            ev.joints.poses.len(),
            md.bodies.len()
        )));
    }
    let mut out = Vec::with_capacity(md.springs.len() + md.forces.len());
    for (sp, e) in md.springs.iter().zip(&ev.springs) {
        out.push(Spring {
            name: sp.name.clone(),
            kind: "spring".into(),
            bodies: (name(sp.a), sp.b.map(name)),
            places: ends(sp.a, sp.pa, sp.b, sp.pb),
            length: e.len,
            rest: Some(sp.l0),
            tension: e.p,
        });
    }
    for (f, e) in md.forces.iter().zip(&ev.forces) {
        out.push(Spring {
            name: f.name.clone(),
            kind: involve_tendon::run::force_kind(&f.law).into(),
            bodies: (name(f.a), f.b.map(name)),
            places: ends(f.a, f.pa, f.b, f.pb),
            length: e.len,
            rest: match f.law {
                involve_tendon::model::PairLaw::Bumper { l0, .. } => Some(l0),
                _ => None,
            },
            tension: e.p,
        });
    }
    Ok(out)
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
    /// `segments` (each `length`, `rest`, `tension`)), `contacts` (each
    /// `name`, `gap`) and `springs` (rung AM.17: each `name`, `kind`,
    /// `bodies` (the second null for the world), `places` (its two ends),
    /// `length`, `rest` (null for a magnet or a damper) and `tension`),
    /// every float in its shortest form that reads back to the same number.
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
        let springs = self
            .springs
            .iter()
            .map(|sp| {
                obj(vec![
                    ("name", Json::Str(sp.name.clone())),
                    ("kind", Json::Str(sp.kind.clone())),
                    (
                        "bodies",
                        Json::Array(vec![
                            Json::Str(sp.bodies.0.clone()),
                            sp.bodies.1.clone().map_or(Json::Null, Json::Str),
                        ]),
                    ),
                    (
                        "places",
                        Json::Array(sp.places.iter().map(|&p| v3(p)).collect()),
                    ),
                    ("length", Json::Float(sp.length)),
                    ("rest", sp.rest.map_or(Json::Null, Json::Float)),
                    ("tension", Json::Float(sp.tension)),
                ])
            })
            .collect();
        let doc = obj(vec![
            ("scene", Json::Str(scene.to_string())),
            ("tendons", Json::Bool(true)),
            ("cables", Json::Array(cables)),
            ("contacts", Json::Array(contacts)),
            ("springs", Json::Array(springs)),
        ]);
        format!("{}\n", dumps(&doc, &options()))
    }

    /// The table: a block a cord (its nodes' places, a wrap's three named,
    /// then its segments), then the contacts, then the springs and force
    /// laws (rung AM.17: each its kind, its two ends' bodies, its length,
    /// rest length (`-` for none) and tension, then its two ends' places).
    #[must_use]
    pub fn table(&self, scene: &str) -> String {
        let mut s = String::new();
        let _ = writeln!(
            s,
            "{scene}: the lay (a run's frame 0): {}, {}, {}",
            crate::counted(self.cords.len(), "cord"),
            crate::counted(self.contacts.len(), "contact"),
            crate::counted(self.springs.len(), "spring")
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
        self.springs_table(&mut s);
        s
    }

    /// The table's springs section (rung AM.17): a row a spring or force
    /// law (its kind, its two ends' bodies, its length, rest length, `-`
    /// for none, and tension), then its two ends' places; nothing without
    /// one.  The name and body columns are [`SPRING_COLUMN`] wide, or as
    /// wide as their longest entry (rung AM.18, AM.17's verifier's note 3:
    /// a 31-character name pushed every later cell of its row out of
    /// line), so every row's cells stand under their headings.
    fn springs_table(&self, s: &mut String) {
        if self.springs.is_empty() {
            return;
        }
        let widest = |f: &dyn Fn(&Spring) -> &str| {
            self.springs
                .iter()
                .map(|sp| f(sp).chars().count())
                .fold(SPRING_COLUMN, usize::max)
        };
        let world =
            |sp: &Spring| -> String { sp.bodies.1.clone().unwrap_or_else(|| "(world)".into()) };
        let nw = widest(&|sp| &sp.name);
        let aw = widest(&|sp| &sp.bodies.0);
        let bw = self
            .springs
            .iter()
            .map(|sp| world(sp).chars().count())
            .fold(SPRING_COLUMN, usize::max);
        let _ = writeln!(
            s,
            "\n  {:<nw$} {:<7} {:<aw$} {:<bw$} {:>14} {:>14} {:>14}",
            "spring", "kind", "body a", "body b", "length (m)", "rest (m)", "tension (N)"
        );
        for sp in &self.springs {
            let rest = sp
                .rest
                .map_or_else(|| "-".to_string(), |r| format!("{r:.6e}"));
            let _ = writeln!(
                s,
                "  {:<nw$} {:<7} {:<aw$} {:<bw$} {:>14.6e} {rest:>14} {:>14.6e}",
                sp.name,
                sp.kind,
                sp.bodies.0,
                world(sp),
                sp.length,
                sp.tension
            );
        }
        let _ = writeln!(
            s,
            "  {:<nw$} {:<7} {:>14} {:>14} {:>14}",
            "spring", "end", "x (m)", "y (m)", "z (m)"
        );
        for sp in &self.springs {
            for (end, p) in ["a", "b"].iter().zip(&sp.places) {
                let _ = writeln!(
                    s,
                    "  {:<nw$} {end:<7} {:>14.6e} {:>14.6e} {:>14.6e}",
                    sp.name, p[0], p[1], p[2]
                );
            }
        }
    }
}

/// The springs section's name and body columns at their narrowest
/// (characters): rung AM.17's width, which every scene's names it was
/// tried on fit.
const SPRING_COLUMN: usize = 16;

/// The three views `--lay-svg` draws (rung AK.12), third-angle as a
/// drawing office lays them: each its name, the world axis drawn across
/// (to the right) and the one drawn up.  Front looks along +y, top down
/// -z, the right side along -x.
pub const VIEWS: [(&str, usize, usize); 3] = [("front", 0, 2), ("top", 0, 1), ("side", 1, 2)];

/// The axes' names, for the views' labels.
const AXES: [&str; 3] = ["x", "y", "z"];

/// The margin round the drawing, as a fraction of its largest extent: so
/// a cord on its bounds is not drawn on a view's frame.
const PAD: f64 = 0.08;

/// The band above each view that holds its label, and the gap between
/// views, as a fraction of the largest extent.
const BAND: f64 = 0.12;

/// A label's advance per character, in ems: sans-serif's widest lowercase
/// and digits run about 0.55 em on average (`DejaVu Sans`, Helvetica), so 0.6
/// bounds the label's run, and the label is written `textLength` long,
/// its characters at this advance, so every renderer draws it that long.
/// Its font is sized so that length fits its own view's width (rung
/// AK.13b, AK.12's verifier's note 1: sized to the whole lay, 5-drum's
/// narrow front view's label ran over the side view's and the top's off
/// the page).
const GLYPH: f64 = 0.6;

/// The smallest font a label is drawn at, in the picture's own pixels
/// (shown at its `width` and `height`) (rung AL.13): at CSS's 96 px to the
/// inch, 10 px is 10 * 72 / 96 = 7.5 pt, about the smallest type set to be
/// read (a footnote's 7-8 pt).  Sized only to its view, 5-drum's side
/// label was drawn at about 7 px (`each_views_label_fits_its_view`'s
/// font times the picture's pixels a metre, before this rung) and read
/// as specks.  A label that would be smaller is
/// written shorter instead ([`labels`]), never smaller.
pub const LABEL_FLOOR_PX: f64 = 10.0;

/// The extent of a lay with none (one point, or no cords): a centimetre,
/// so the picture still has a size.
const POINT_EXTENT: f64 = 0.01;

/// The picture's larger side in pixels (its `width` or `height`; the
/// drawing itself is in metres, its `viewBox`).
const PIXELS: f64 = 960.0;

/// A float in the picture: Python's repr, the shortest digits that read
/// back to the same number, as `--lay --json` writes its places.
fn num(x: f64) -> String {
    involve_scene::json::py_float_repr(x)
}

/// Text for an attribute or an element: `&`, `<`, `>`, `"`, `'` escaped.
fn xml(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&apos;"),
            c => o.push(c),
        }
    }
    o
}

/// A node's circle as `--lay-svg` draws it: a wrap's as laid; a drum's
/// moved along its axis to its take-off's station, so the take-off (on
/// the helix, not the drum's reference circle) lies on the circle drawn.
fn drawn(n: &Node) -> Option<Ring> {
    let ring = n.circle?;
    // a drum has its one place, the take-off; a wrap its three
    if let [p] = n.places.as_slice() {
        let d = involve_geom::num::sub(*p, ring.c);
        let s = involve_geom::num::dot(d, ring.a);
        return Some(Ring {
            c: involve_geom::num::add(ring.c, involve_geom::num::scale(s, ring.a)),
            ..ring
        });
    }
    Some(ring)
}

/// The picture's frame: the padded bounds (m), the band above each view,
/// and the page's width and height (m).
struct Frame {
    lo: V3,
    hi: V3,
    band: f64,
    page: (f64, f64),
}

impl Frame {
    /// The bounds of every place and every circle's extent along each
    /// axis, padded ([`PAD`]); a lay with no extent gets [`POINT_EXTENT`].
    fn new<'a>(places: impl Iterator<Item = &'a V3>, rings: &[(usize, usize, Ring)]) -> Frame {
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        let mut take = |p: V3, half: V3| {
            for k in 0..3 {
                lo[k] = lo[k].min(p[k] - half[k]);
                hi[k] = hi[k].max(p[k] + half[k]);
            }
        };
        for p in places {
            take(*p, [0.0; 3]);
        }
        for (_, _, ring) in rings {
            // a circle about the unit axis a reaches r sqrt(1 - a_k^2) along axis k
            take(
                ring.c,
                ring.a
                    .map(|ak| ring.r.abs() * (1.0 - ak * ak).max(0.0).sqrt()),
            );
        }
        if !lo[0].is_finite() {
            lo = [0.0; 3];
            hi = [0.0; 3];
        }
        let ext = (0..3).map(|k| hi[k] - lo[k]).fold(0.0, f64::max);
        let ext = if ext > 0.0 { ext } else { POINT_EXTENT };
        let (pad, band) = (PAD * ext, BAND * ext);
        let lo = lo.map(|x| x - pad);
        let hi = hi.map(|x| x + pad);
        let w = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
        Frame {
            lo,
            hi,
            band,
            page: (w[0] + band + w[1], band + w[1] + band + w[2]),
        }
    }

    /// The width of the drawing along axis `k` (m).
    fn width(&self, k: usize) -> f64 {
        self.hi[k] - self.lo[k]
    }

    /// Each view's box on the page (left, top) and the translation of its
    /// flip, world (across, up) going to (across + tx, ty - up): in
    /// [`VIEWS`]' order, the front below the top view (x in one column),
    /// the side right of the front (z in one row).
    fn boxes(&self) -> [(f64, f64, f64, f64); 3] {
        let (band, lo, hi) = (self.band, self.lo, self.hi);
        let (wx, wy) = (self.width(0), self.width(1));
        let row = 2.0 * band + wy;
        [
            (0.0, row, -lo[0], row + hi[2]),
            (0.0, band, -lo[0], band + hi[1]),
            (wx + band, row, wx + band - lo[1], row + hi[2]),
        ]
    }
}

/// A view's labels, longest first: "front: x across, z up (m)", then
/// "front: x, z up (m)", then "front (m)" (rung AL.13: a view too narrow
/// for the first at [`LABEL_FLOOR_PX`] takes the next; the view's axes
/// are its group's `data-across` and `data-up` whichever is written).
#[must_use]
pub fn labels(name: &str, h: usize, v: usize) -> [String; 3] {
    [
        format!("{name}: {} across, {} up (m)", AXES[h], AXES[v]),
        format!("{name}: {}, {} up (m)", AXES[h], AXES[v]),
        format!("{name} (m)"),
    ]
}

/// A view's label, its font size and its run (m): the longest of
/// [`labels`] whose font, 0.45 of the band or less so that its characters
/// at [`GLYPH`] ems each fit `width` (its view's), is at least
/// [`LABEL_FLOOR_PX`] at `shown` pixels a metre (rung AL.13).  The last
/// always is (`every_views_shortest_label_fits_at_the_floor`); were it
/// not, it is taken at the size that fits.
#[expect(
    clippy::cast_precision_loss,
    reason = "a label's few dozen characters, exact in f64"
)]
fn label_size(
    (name, h, v): (&str, usize, usize),
    band: f64,
    width: f64,
    shown: f64,
) -> (String, f64, f64) {
    let sized = |label: String| {
        let n = label.chars().count() as f64;
        let size = (0.45 * band).min(width / (n * GLYPH));
        let length = (n * GLYPH * size).min(width);
        (label, size, length)
    };
    let mut tried = labels(name, h, v).map(sized);
    let at = tried
        .iter()
        .position(|(_, size, _)| size * shown >= LABEL_FLOOR_PX)
        .unwrap_or(tried.len() - 1);
    std::mem::take(&mut tried[at])
}

/// The picture's pixels a metre as shown at its `width` and `height`
/// (each rounded to a pixel as written, so the smaller of the two
/// ratios to the `viewBox`, as SVG's default `xMidYMid meet` scales it).
fn shown(page_w: f64, page_h: f64, px: f64) -> f64 {
    ((page_w * px).round() / page_w).min((page_h * px).round() / page_h)
}

impl Lay {
    /// `--lay-svg`'s picture (rung AK.12): the cords' polylines through
    /// their places (a closed cord's first again at its end) and their
    /// curved nodes' circles, and (rung AM.17) each spring's and force
    /// law's `<line>` between its ends (`data-spring`, its index in
    /// `springs`), in three orthographic views at one scale,
    /// third-angle (the top view above the front, the side to its right).
    ///
    /// Each view is a group whose `transform` flips y and places it, so its
    /// points are written in world metres as they are: a `<polyline>` a
    /// cord (`data-cord`, its index in `cables`) whose points are its
    /// places' (across, up) coordinates in the digits `--lay --json`
    /// writes; a circle the unit `<circle>` under the `matrix` that maps it
    /// onto the projected circle (`data-cord`, `data-node`), or the
    /// `<line>` it projects to seen edge-on.  The bytes depend on the lay
    /// alone.
    ///
    /// # Errors
    ///
    /// A place or a circle that is not a finite number (a lay that has
    /// one draws nothing).
    pub fn svg(&self, scene: &str) -> Result<String, String> {
        let rings: Vec<(usize, usize, Ring)> = self
            .cords
            .iter()
            .enumerate()
            .flat_map(|(ci, c)| {
                c.nodes
                    .iter()
                    .enumerate()
                    .filter_map(move |(k, n)| drawn(n).map(|ring| (ci, k, ring)))
            })
            .collect();
        let finite = |v: &V3| v.iter().all(|x| x.is_finite());
        let places = self
            .cords
            .iter()
            .flat_map(|c| c.nodes.iter().flat_map(|n| n.places.iter()))
            .chain(self.springs.iter().flat_map(|sp| sp.places.iter()));
        if !places.clone().all(finite)
            || !rings.iter().all(|(_, _, ring)| {
                [ring.c, ring.a, ring.e1, ring.e2].iter().all(finite) && ring.r.is_finite()
            })
        {
            return Err(
                "the lay has a place or a circle that is not a finite number; \
                        no picture is drawn"
                    .into(),
            );
        }
        let frame = Frame::new(places, &rings);
        let (page_w, page_h) = frame.page;
        let px = PIXELS / page_w.max(page_h);
        let mut s = String::new();
        let _ = writeln!(s, "<?xml version=\"1.0\" encoding=\"UTF-8\"?>");
        let _ = writeln!(
            s,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{:.0}\" height=\"{:.0}\" \
             viewBox=\"0 0 {} {}\">",
            page_w * px,
            page_h * px,
            num(page_w),
            num(page_h)
        );
        let _ = writeln!(
            s,
            "<title>{}: the lay (a run's frame 0), front, top and side, in metres</title>",
            xml(scene)
        );
        let _ = writeln!(
            s,
            "<rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" fill=\"#ffffff\"/>",
            num(page_w),
            num(page_h)
        );
        let shown = shown(page_w, page_h, px);
        for (&view, &place) in VIEWS.iter().zip(&frame.boxes()) {
            self.view(&mut s, (&frame, shown), view, place, &rings);
        }
        let _ = writeln!(s, "</svg>");
        Ok(s)
    }

    /// One view: its label (sized at `shown` pixels a metre), its box,
    /// and in its flipping group the circles, the springs, then the cords
    /// over them.
    fn view(
        &self,
        s: &mut String,
        (frame, shown): (&Frame, f64),
        (name, h, v): (&str, usize, usize),
        (left, top, tx, ty): (f64, f64, f64, f64),
        rings: &[(usize, usize, Ring)],
    ) {
        let band = frame.band;
        let _ = writeln!(
            s,
            "<g data-view=\"{name}\" data-across=\"{}\" data-up=\"{}\">",
            AXES[h], AXES[v]
        );
        let (label, size, length) = label_size((name, h, v), band, frame.width(h), shown);
        let _ = writeln!(
            s,
            "<text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"{}\" \
             textLength=\"{}\" lengthAdjust=\"spacingAndGlyphs\" \
             fill=\"#333333\">{}</text>",
            num(left),
            num(top - 0.3 * band),
            num(size),
            num(length),
            label
        );
        let _ = writeln!(
            s,
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"none\" \
             stroke=\"#c8c8c8\" stroke-width=\"1\" vector-effect=\"non-scaling-stroke\"/>",
            num(left),
            num(top),
            num(frame.width(h)),
            num(frame.width(v))
        );
        let _ = writeln!(
            s,
            "<g transform=\"matrix(1 0 0 -1 {} {})\">",
            num(tx),
            num(ty)
        );
        for (ci, k, ring) in rings {
            circle(s, (*ci, *k), ring, (h, v));
        }
        for (i, sp) in self.springs.iter().enumerate() {
            spring(s, i, sp, (h, v));
        }
        for (ci, c) in self.cords.iter().enumerate() {
            let mut pts: Vec<&V3> = c.nodes.iter().flat_map(|n| n.places.iter()).collect();
            if c.closed
                && let Some(&p0) = pts.first()
            {
                pts.push(p0);
            }
            let points: Vec<String> = pts
                .iter()
                .map(|p| format!("{},{}", num(p[h]), num(p[v])))
                .collect();
            let _ = writeln!(
                s,
                "<polyline data-cord=\"{ci}\" points=\"{}\" fill=\"none\" stroke=\"#1f5fa8\" \
                 stroke-width=\"2\" stroke-linejoin=\"round\" \
                 vector-effect=\"non-scaling-stroke\"><title>cord {}</title></polyline>",
                points.join(" "),
                xml(&c.name)
            );
        }
        let _ = writeln!(s, "</g>\n</g>");
    }
}

/// One circle (cord `ci`'s node `k`) in a view whose across and up axes
/// are `h` and `v`: the unit circle under the matrix whose columns are the
/// projected `r e1`, `r e2` and the projected centre; seen edge-on (that
/// matrix singular, which SVG does not draw) the segment it projects to.
fn circle(s: &mut String, (ci, k): (usize, usize), ring: &Ring, (h, v): (usize, usize)) {
    let col1 = (ring.r * ring.e1[h], ring.r * ring.e1[v]);
    let col2 = (ring.r * ring.e2[h], ring.r * ring.e2[v]);
    let style = "fill=\"none\" stroke=\"#9a9a9a\" stroke-width=\"1\" \
                 vector-effect=\"non-scaling-stroke\"";
    if col1.0 * col2.1 - col1.1 * col2.0 != 0.0 {
        let _ = writeln!(
            s,
            "<circle data-cord=\"{ci}\" data-node=\"{k}\" cx=\"0\" cy=\"0\" r=\"1\" \
             transform=\"matrix({} {} {} {} {} {})\" {style}/>",
            num(col1.0),
            num(col1.1),
            num(col2.0),
            num(col2.1),
            num(ring.c[h]),
            num(ring.c[v])
        );
        return;
    }
    // edge-on: both columns along one line; the circle's points c' + cos t col1
    // + sin t col2 reach |(col1, col2)| either side of c' along it
    let along = if col1.0.hypot(col1.1) >= col2.0.hypot(col2.1) {
        col1
    } else {
        col2
    };
    let norm = along.0.hypot(along.1);
    if norm == 0.0 {
        return;
    }
    let reach = col1.0.hypot(col1.1).hypot(col2.0.hypot(col2.1));
    let (dx, dy) = (reach * along.0 / norm, reach * along.1 / norm);
    let _ = writeln!(
        s,
        "<line data-cord=\"{ci}\" data-node=\"{k}\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" \
         {style}/>",
        num(ring.c[h] - dx),
        num(ring.c[v] - dy),
        num(ring.c[h] + dx),
        num(ring.c[v] + dy)
    );
}

/// A spring's or a force law's stroke and dash (rung AM.17): a spring
/// and a bumper (elastic) in one colour, dashed as a coil is drawn; a
/// magnet and a damper each in its own, solid; colours apart from the
/// cords' blue and the circles' grey.
fn spring_style(kind: &str) -> (&'static str, &'static str) {
    match kind {
        "magnet" => ("#7b3fa0", "none"),
        "damper" => ("#2e7d4f", "none"),
        _ => ("#c0561a", "6 3"),
    }
}

/// One spring or force law (the lay's `i`th) in a view whose across and up
/// axes are `h` and `v`: the `<line>` between its two ends, round-capped so
/// one seen end-on is still a dot (rung AM.17).
fn spring(s: &mut String, i: usize, sp: &Spring, (h, v): (usize, usize)) {
    let (stroke, dash) = spring_style(&sp.kind);
    let [from, to] = sp.places;
    let _ = writeln!(
        s,
        "<line data-spring=\"{i}\" data-kind=\"{}\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" \
         fill=\"none\" stroke=\"{stroke}\" stroke-width=\"3\" stroke-dasharray=\"{dash}\" \
         stroke-linecap=\"round\" vector-effect=\"non-scaling-stroke\"><title>{} {}</title></line>",
        xml(&sp.kind),
        num(from[h]),
        num(from[v]),
        num(to[h]),
        num(to[v]),
        xml(&sp.kind),
        xml(&sp.name)
    );
}

/// `--lay` once the start checks pass: the lay on `out` (a table, or
/// under `json` the document) and 0, or the tendon mode's refusal on `err`
/// with `involve run`'s status for it (65 the scene, 1 a lay that fails
/// as a run's first evaluation would).  With `svg` (`--lay-svg FILE`,
/// rung AK.12) the picture is written to FILE whole first; a picture not
/// written is 74 with nothing on `out`.
pub fn print(
    sc: &Scene,
    scene: &str,
    json: bool,
    svg: Option<&Path>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    match lay(sc) {
        Ok(l) => {
            if let Some(file) = svg
                && let Err(code) = write_svg(&l, scene, file, err)
            {
                return code;
            }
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

/// `--lay-svg FILE`: the picture written whole (`involve_atomic`), or the
/// status and its line on `err` (1 a lay with a place that is not a
/// number, 74 a file not written).
///
/// # Errors
///
/// The exit status, its reason written on `err`.
pub fn write_svg(l: &Lay, scene: &str, file: &Path, err: &mut dyn Write) -> Result<(), i32> {
    let bytes = match l.svg(scene) {
        Ok(b) => b,
        Err(e) => {
            let _ = writeln!(err, "involve check: {scene}: {e}");
            return Err(crate::EXIT_STOPPED);
        }
    };
    involve_atomic::write_file(file, bytes.as_bytes()).map_err(|e| {
        let _ = writeln!(err, "involve check: --lay-svg: {e}");
        crate::EXIT_IO
    })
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
            ("springs", Json::Array(Vec::new())),
        ]);
        format!("{}\n", dumps(&doc, &options()))
    } else {
        format!("{scene}: no tendons section: nothing is laid\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every view's shortest label fits its view at [`LABEL_FLOOR_PX`]
    /// in the narrowest view a lay can have (rung AL.13), so no label is
    /// drawn below the floor: with the largest extent 1, a view is at
    /// least its two pads wide (`2 PAD`) and the page at most two bands
    /// and two padded extents long (`2 BAND + 2 (1 + 2 PAD)`, its height;
    /// its width a band less), and at least `BAND + 4 PAD` (its width)
    /// either way, so the picture shows at least `PIXELS` over the
    /// longest a metre, less the half pixel its `width` is rounded by
    /// over the shortest.
    #[test]
    fn every_views_shortest_label_fits_at_the_floor() {
        let longest = 2.0 * BAND + 2.0 * (1.0 + 2.0 * PAD);
        let shortest = BAND + 4.0 * PAD;
        let shown = (PIXELS * shortest / longest - 0.5) / shortest;
        for view in VIEWS {
            let (label, size, length) = label_size(view, BAND, 2.0 * PAD, shown);
            println!(
                "{}: {label:?} at {:.2} px, {length:.4} of {:.4}",
                view.0,
                size * shown,
                2.0 * PAD
            );
            assert!(size * shown >= LABEL_FLOOR_PX, "{label:?}");
            assert!(length <= 2.0 * PAD, "{label:?}");
        }
    }

    /// A long spring name or body widens its column, so every row's
    /// cells stand under their headings (rung AM.18, AM.17's verifier's
    /// note 3); names within [`SPRING_COLUMN`] keep its width.
    #[test]
    fn a_long_spring_name_widens_its_column() {
        let spring = |name: &str, body: &str| Spring {
            name: name.into(),
            kind: "spring".into(),
            bodies: (body.into(), None),
            places: [[0.0; 3], [0.0, 0.0, 1.0]],
            length: 1.0,
            rest: Some(1.0),
            tension: 0.5,
        };
        let long = "a_spring_with_a_31_char_name_xx";
        let longer_body = "the_lever_arm_of_the_pawl_body";
        for (springs, nw) in [
            (vec![spring("s", "B"), spring("t", "C")], SPRING_COLUMN),
            (
                vec![spring("s", "B"), spring(long, longer_body)],
                long.len(),
            ),
        ] {
            let lay = Lay {
                springs,
                ..Lay::default()
            };
            let mut s = String::new();
            lay.springs_table(&mut s);
            let rows: Vec<&str> = s.lines().filter(|l| !l.is_empty()).collect();
            // the left-aligned cells start under their headings, and the
            // right-aligned numbers end under theirs (every line of a part
            // as long as its heading)
            let (head, places) = (rows[0], rows[3]);
            let kind_at = head.find("kind").unwrap();
            assert_eq!(kind_at, 2 + nw + 1, "{s}");
            assert_eq!(places.find("end"), Some(kind_at), "{s}");
            for (i, sp) in lay.springs.iter().enumerate() {
                let row = rows[1 + i];
                assert_eq!(row.len(), head.len(), "{s}");
                assert!(row[kind_at..].starts_with(&sp.kind), "{s}");
                assert!(
                    row[head.find("body a").unwrap()..].starts_with(&sp.bodies.0),
                    "{s}"
                );
                assert!(
                    row[head.find("body b").unwrap()..].starts_with("(world)"),
                    "{s}"
                );
                for end in 0..2 {
                    let row = rows[4 + 2 * i + end];
                    assert_eq!(row.len(), places.len(), "{s}");
                    assert!(row[kind_at..].starts_with(["a", "b"][end]), "{s}");
                    assert!(row.starts_with(&format!("  {}", sp.name)), "{s}");
                }
            }
        }
    }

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
                    circle: None,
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
            springs: vec![Spring {
                name: "s".into(),
                kind: "bumper".into(),
                bodies: ("B".into(), None),
                places: [[0.0; 3], [0.0, 0.0, 1.0]],
                length: 1.0,
                rest: Some(1.0),
                tension: 0.0,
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
        assert_eq!(top, ["scene", "tendons", "cables", "contacts", "springs"]);
    }
}
