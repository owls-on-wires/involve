//! A tendon scene's cords as laid, and their nodes' own geometry: what the
//! viewer draws for a scene alone and for a body with no mesh (rung
//! N.4, 1.1.0).
//!
//! **Why.**  A tendon scene's cords are under `tendons.cables`, as routes
//! of nodes; the top-level `cables` (the particle solver's polylines) is
//! empty.  Until N.4 the summary of a scene alone listed the top-level
//! list only, so a tendon scene opened alone showed "0 cables" and drew
//! none.  What a run's first frame draws for such a cord is its route's
//! polyline at the lay (`crates/tendon/src/traj.rs`: an end's or a via's
//! point, a wrap's in-tangent point, marker and out-tangent point, a
//! drum's take-off); [`laid`] gives exactly that polyline for the scene
//! alone, from the same geometry ([`involve_geom::route::cable_geometry`])
//! at the coordinates a run starts from (every coordinate 0 but a
//! prescribed one, at its drive's value at t = 0, as `Solver::new` sets
//! them).
//!
//! **When the model cannot be built.**  The tendon mode's model refuses
//! some scenes that are still worth looking at: a moving body with no
//! mass, a mass from a mesh's density (`involve run` refuses them too,
//! naming why).  The viewer is not the place to refuse them; for such a
//! scene the route is drawn through its nodes' own points at the scene's
//! poses (a wrap's or drum's centre for a curved node), and the summary
//! cannot tell the two apart - the drawing is a sketch of where the cord
//! goes, which is all a scene alone promises.  [`Laid::exact`] says which.
//!
//! **The nodes' geometry** ([`nodes_json`], `/api/nodes`): each cord's
//! nodes as the scene writes them, in their body's frame (a node is fixed
//! to its body), with what the viewer needs to draw a wrap or a drum where
//! the body has no mesh to show it: the circle's in-plane basis `e1` (the
//! scene's `ref` projected off the axis, or the solver's own perpendicular
//! without one) and, for a drum, the take-off's angle from its anchor at
//! the lay (`psi`, rad), so the drawn drum spans the cord wound on it.
//! Nothing is added to any output file: all of it is the scene's, or
//! computed from the scene as the solver computes it.
//!
//! **The springs** ([`springs_json`], `/api/nodes?springs=1`, rung E.3,
//! 1.6.0): each of `tendons.springs` with its two ends as the scene writes
//! them (a body's point in its frame, or the world's), its stiffness and
//! damping, its travel, and its rest length as the solver sets it at the
//! lay (`Solver::new`'s own `l0`, so a preload is read as the run reads
//! it).  The app draws a spring between its ends as it places a node, and
//! names it under the pointer.

use involve_geom::num::V3;
use involve_geom::pose::{Frame, Joint, Pose};
use involve_geom::route::{self, Circle, NodeGeom};
use involve_scene::json::Json;
use involve_scene::tendons::{NodeKind, SpringLay};
use involve_scene::{Mode, Scene};

/// The scene's tendon cords at the lay.
#[derive(Clone, Debug, PartialEq)]
pub struct Laid {
    /// Each cord's polyline in the world (m), in `tendons.cables` order.
    pub routes: Vec<Vec<V3>>,
    /// Each cord's nodes: a drum's take-off angle from its anchor at the
    /// lay (rad), `None` at the other nodes (and for a sketch).
    pub psi: Vec<Vec<Option<f64>>>,
    /// Whether the polylines are the solver's geometry (true) or a sketch
    /// through the nodes' points (false: the model refused the scene).
    pub exact: bool,
}

/// Whether the scene runs in the tendon mode with cords to draw: the
/// summary and the listing then count and show `tendons.cables`.
#[must_use]
pub fn is_tendon(sc: &Scene) -> bool {
    sc.solver.mode == Mode::Tendon && sc.tendons.is_some()
}

/// The coordinates a run starts from (`Solver::new`): 0, or a prescribed
/// coordinate's value at t = 0.
fn q0(md: &involve_tendon::Model) -> Vec<f64> {
    let mut q = vec![0.0; md.nq()];
    for (i, p) in md.pres.iter().enumerate() {
        if let Some(p) = p {
            q[i] = p.at(0.0);
        }
    }
    q
}

/// The scene's tendon cords at the lay (module doc), or `None` when the
/// scene has no `tendons` section.
#[must_use]
pub fn laid(sc: &Scene) -> Option<Laid> {
    let td = sc.tendons.as_ref()?;
    if let Ok(md) = involve_tendon::Model::new(sc, None) {
        let q = q0(&md);
        // every body's pose at the lay, a chain's composed with its parents' (rung M.4b)
        let joints = md.tree.at(&q);
        let kin = md.tree.kin(&joints);
        let nq = md.nq();
        let mut routes = Vec::with_capacity(md.cables.len());
        let mut psi = Vec::with_capacity(md.cables.len());
        for c in &md.cables {
            let g = route::cable_geometry(&c.nodes, &kin, &joints.poses, nq, None, None);
            psi.push(
                c.nodes
                    .iter()
                    .zip(&g.w)
                    .map(|(n, w)| match &n.geom {
                        NodeGeom::Drum { winding, .. } => Some(w.psi - winding.psi_a),
                        _ => None,
                    })
                    .collect(),
            );
            routes.push(g.pts);
        }
        return Some(Laid {
            routes,
            psi,
            exact: true,
        });
    }
    // the sketch: each node's point at its body's pose as the scene writes it
    let pose = |name: &str| -> Option<Pose> {
        let b = sc.body(name)?;
        Frame::new(Joint::Fixed, b.position, b.quaternion, None, None)
            .ok()
            .map(|f| f.pose(&[]))
    };
    let routes = td
        .cables
        .iter()
        .map(|c| {
            c.nodes
                .iter()
                .filter_map(|n| pose(&n.body).map(|p| p.point(n.point)))
                .collect()
        })
        .collect();
    let psi = td
        .cables
        .iter()
        .map(|c| vec![None; c.nodes.len()])
        .collect();
    Some(Laid {
        routes,
        psi,
        exact: false,
    })
}

fn vec3(v: V3) -> Json {
    Json::Array(v.iter().map(|&x| Json::Float(x)).collect())
}

fn opt3(v: Option<V3>) -> Json {
    v.map_or(Json::Null, vec3)
}

/// Whether `/api/nodes` gives each via's bend radius (rung N.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bends {
    /// Not asked (`/api/nodes` as rung N.4 answers it, byte for byte).
    Left,
    /// Each via's `bend_radius`: the radius its cord's centre line bends
    /// at as the scene gives it (an `edge` or `rim` guide of its body at
    /// the via, [`involve_design::routes::via_radius`]), or null where the
    /// scene gives none - a corner, as the model has it.
    Radii,
}

/// One cord's nodes for `/api/nodes` (module doc; `ui/PROTOCOL.md` has
/// the fields).  `psi` is [`Laid::psi`]'s row for the cord, if any.
fn cable_nodes(
    sc: &Scene,
    c: &involve_scene::tendons::TendonCable,
    psi: Option<&[Option<f64>]>,
    bends: Bends,
) -> Json {
    let body_index = |name: &str| {
        sc.bodies
            .iter()
            .position(|b| b.name == name)
            .map_or(Json::Null, |i| Json::Int(i64::try_from(i).unwrap_or(-1)))
    };
    let mut out = Vec::with_capacity(c.nodes.len());
    for (k, n) in c.nodes.iter().enumerate() {
        let mut o = vec![
            ("type".to_string(), Json::Str(n.kind.name().into())),
            ("body".to_string(), Json::Str(n.body.clone())),
            ("body_index".to_string(), body_index(&n.body)),
            ("point".to_string(), vec3(n.point)),
        ];
        // a curved node's basis, as the solver takes it (Circle::new: the
        // ref projected off the axis, or perp(axis)); none when the axis
        // or the ref is degenerate (the scene's validation refuses those
        // already: this is the viewer not trusting it)
        let basis = |axis: V3, reference: Option<V3>, radius: f64| {
            Circle::new(n.point, axis, reference, radius).ok()
        };
        match &n.kind {
            NodeKind::End { normal } => o.push(("normal".into(), opt3(*normal))),
            NodeKind::Via { normal, turns } => {
                o.push(("normal".into(), opt3(*normal)));
                o.push(("turns".into(), Json::Int(*turns)));
                if bends == Bends::Radii {
                    let rv = involve_design::routes::via_radius(
                        sc,
                        &n.body,
                        n.point,
                        c.diameter / 2.0,
                        c.diameter,
                    );
                    o.push(("bend_radius".into(), rv.map_or(Json::Null, Json::Float)));
                }
            }
            NodeKind::Wrap {
                axis,
                reference,
                radius,
                turns,
            } => {
                let ci = basis(*axis, *reference, *radius);
                o.push(("axis".into(), opt3(ci.map(|c| c.a))));
                o.push(("e1".into(), opt3(ci.map(|c| c.e1))));
                o.push(("radius".into(), Json::Float(*radius)));
                o.push(("turns".into(), Json::Int(*turns)));
            }
            NodeKind::Drum {
                axis,
                reference,
                radius,
                pitch,
                anchor,
                z,
                wound,
            } => {
                let ci = basis(*axis, *reference, *radius);
                o.push(("axis".into(), opt3(ci.map(|c| c.a))));
                o.push(("e1".into(), opt3(ci.map(|c| c.e1))));
                o.push(("radius".into(), Json::Float(*radius)));
                o.push(("pitch".into(), Json::Float(*pitch)));
                o.push(("anchor".into(), Json::Float(*anchor)));
                o.push(("z".into(), Json::Float(*z)));
                o.push(("wound".into(), Json::Float(*wound)));
                let p = psi.and_then(|r| r.get(k).copied().flatten());
                o.push(("psi".into(), p.map_or(Json::Null, Json::Float)));
            }
        }
        out.push(Json::Object(o));
    }
    Json::Object(vec![
        ("name".into(), Json::Str(c.name.clone())),
        ("diameter".into(), Json::Float(c.diameter)),
        ("nodes".into(), Json::Array(out)),
    ])
}

/// `/api/nodes`'s body: `{"cables": [...], "exact": bool}`, every tendon
/// cord of the scene with its nodes (an empty list for a scene with no
/// `tendons`), each via with its bend radius when `bends` asks for it.
#[must_use]
pub fn nodes_json(sc: &Scene, bends: Bends) -> Json {
    let lay = laid(sc);
    let cables = sc.tendons.as_ref().map_or(Vec::new(), |td| {
        td.cables
            .iter()
            .enumerate()
            .map(|(j, c)| {
                cable_nodes(
                    sc,
                    c,
                    lay.as_ref().and_then(|l| l.psi.get(j)).map(Vec::as_slice),
                    bends,
                )
            })
            .collect()
    });
    Json::Object(vec![
        ("cables".into(), Json::Array(cables)),
        ("exact".into(), Json::Bool(lay.is_some_and(|l| l.exact))),
    ])
}

/// Each spring's rest length at the lay (m), in `tendons.springs` order:
/// the solver's own (`Solver::new` lays the cords and then the springs at
/// the coordinates a run starts from, `Spring::l0`), or, when the tendon
/// model refuses the scene or its lay fails, the scene's `rest_length`
/// where it gives one and `None` for a preload (the length it is read
/// against is the lay's, which only the model knows).
fn rest_lengths(sc: &Scene, td: &involve_scene::tendons::Tendons) -> Vec<Option<f64>> {
    let laid = involve_tendon::Model::new(sc, None)
        .ok()
        .and_then(|md| involve_tendon::Solver::new(md).ok());
    if let Some(sol) = laid
        && sol.model.springs.len() == td.springs.len()
    {
        return sol.model.springs.iter().map(|sp| Some(sp.l0)).collect();
    }
    td.springs
        .iter()
        .map(|sp| match sp.lay {
            SpringLay::RestLength(l) => Some(l),
            SpringLay::Preload(_) => None,
        })
        .collect()
}

/// A springs' answer past its cap (rung E.3, [`springs_json`]): the
/// scene's springs, the values their answer would hold, and the cap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooManySprings {
    /// The scene's springs.
    pub springs: usize,
    /// The values (numbers, names and nulls) their answer would hold.
    pub values: usize,
    /// The most an answer may hold.
    pub cap: usize,
}

/// The values a JSON answer holds: its leaves (a number, a string, a bool
/// or a null), every array and object walked.
fn values(j: &Json) -> usize {
    match j {
        Json::Array(a) => a.iter().map(values).sum(),
        Json::Object(o) => o.iter().map(|(_, v)| values(v)).sum(),
        _ => 1,
    }
}

/// `/api/nodes`' `springs` (rung E.3, 1.6.0; `ui/PROTOCOL.md` has the
/// fields): every spring of the scene's `tendons` section in its order
/// (an empty list for a scene with none, or with no `tendons`), each with
/// its two ends as the scene writes them (`body_b` null: the world, its
/// point then the world's), its stiffness, damping and travel, and its
/// rest length at the lay (`rest_lengths`).
///
/// # Errors
///
/// The answer would hold more than `cap` values (its leaves, counted on
/// the answer as built, so the count is the fields' own): the format sets
/// no count of springs, and a scene file's size is not bounded, so the
/// answer is.  Counted before the lay, which a refused answer never pays.
pub fn springs_json(sc: &Scene, cap: usize) -> Result<Json, TooManySprings> {
    springs_json_with(sc, cap, false)
}

/// [`springs_json`], with `looks` (rung F.4, 1.7.0, `/api/nodes?looks=1`)
/// adding to each spring, after its other fields, the scene's optional
/// `diameter`, `wire_diameter`, `turns` and `color` (rung F.3), each null
/// where the scene leaves it out; the four count in the cap.  Without
/// `looks` it is [`springs_json`]'s answer.
///
/// # Errors
///
/// As [`springs_json`].
pub fn springs_json_with(sc: &Scene, cap: usize, looks: bool) -> Result<Json, TooManySprings> {
    let Some(td) = sc.tendons.as_ref().filter(|t| !t.springs.is_empty()) else {
        return Ok(Json::Array(Vec::new()));
    };
    let body_index = |name: &str| {
        sc.bodies
            .iter()
            .position(|b| b.name == name)
            .map_or(Json::Null, |i| Json::Int(i64::try_from(i).unwrap_or(-1)))
    };
    let num = |v: Option<f64>| v.map_or(Json::Null, Json::Float);
    // each spring with its rest length left null until the count is known
    let mut out: Vec<Vec<(String, Json)>> = td
        .springs
        .iter()
        .map(|sp| {
            let mut o = vec![
                ("name".into(), Json::Str(sp.name.clone())),
                ("body_a".into(), Json::Str(sp.body_a.clone())),
                ("body_a_index".into(), body_index(&sp.body_a)),
                ("point_a".into(), vec3(sp.point_a)),
                (
                    "body_b".into(),
                    sp.body_b.clone().map_or(Json::Null, Json::Str),
                ),
                (
                    "body_b_index".into(),
                    sp.body_b.as_deref().map_or(Json::Null, body_index),
                ),
                ("point_b".into(), vec3(sp.point_b)),
                ("stiffness".into(), Json::Float(sp.stiffness)),
                ("damping".into(), Json::Float(sp.damping)),
                ("rest_length".into(), Json::Null),
                ("min_length".into(), num(sp.min_length)),
                ("max_length".into(), num(sp.max_length)),
            ];
            if looks {
                o.extend([
                    ("diameter".into(), num(sp.diameter)),
                    ("wire_diameter".into(), num(sp.wire_diameter)),
                    ("turns".into(), num(sp.turns)),
                    (
                        "color".into(),
                        sp.color.clone().map_or(Json::Null, Json::Str),
                    ),
                ]);
            }
            o
        })
        .collect();
    let held: usize = out
        .iter()
        .flat_map(|o| o.iter().map(|(_, v)| values(v)))
        .sum();
    if held > cap {
        return Err(TooManySprings {
            springs: out.len(),
            values: held,
            cap,
        });
    }
    for (o, l0) in out.iter_mut().zip(rest_lengths(sc, td)) {
        for (k, v) in o.iter_mut() {
            if k == "rest_length" {
                *v = num(l0);
            }
        }
    }
    Ok(Json::Array(out.into_iter().map(Json::Object).collect()))
}

/// Each twisted segment's rest length at the lay (m), a value a cable of
/// `tendons.cables` (`None` for one without a twist): the solver's own
/// (`Solver::new` lays every segment, a twisted one at its helix less its
/// pretension's stretch or plus its slack; `Eval::segs`' `l0`, the length
/// the design check's `twist` class reads), or `None` throughout when the
/// tendon model refuses the scene or its lay fails: a twisted segment's
/// rest length always needs the lay (its helix at the scene's pose).
fn twist_rest_lengths(sc: &Scene, td: &involve_scene::tendons::Tendons) -> Vec<Option<f64>> {
    let laid = involve_tendon::Model::new(sc, None)
        .ok()
        .and_then(|md| involve_tendon::Solver::new(md).ok());
    match laid {
        Some(sol)
            if sol.model.cables.len() == td.cables.len()
                && sol.last.segs.len() == td.cables.len() =>
        {
            sol.model
                .cables
                .iter()
                .zip(&sol.last.segs)
                .map(|(c, seg)| c.twist.as_ref().and(seg.l0.first().copied()))
                .collect()
        }
        _ => vec![None; td.cables.len()],
    }
}

/// A twisted segments' answer past its cap (rung J.5, [`twists_json`]):
/// the scene's twisted segments, the values their answer would hold, and
/// the cap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooManyTwists {
    /// The scene's twisted segments.
    pub twists: usize,
    /// The values (numbers, names and nulls) their answer would hold.
    pub values: usize,
    /// The most an answer may hold.
    pub cap: usize,
}

/// `/api/nodes`' `twists` (rung J.5, 1.9.0; `ui/PROTOCOL.md` has the
/// fields): every twisted segment of the scene's `tendons.cables` in its
/// order (an empty list for a scene with none, or with no `tendons`), each
/// named as `tendon.npz`'s `meta.twists` names its columns (`cable:0`: the
/// first release twists a cable's segment 0, the segment its first node
/// starts), with its cord by name and index, its two nodes' bodies by name
/// and index, its surface (the twist's `point`, `axis` and `radius` as the
/// scene writes them, in the first node's body's frame), its laid `turns`,
/// its `max_stretch` (null when the scene gives none), its rest length at
/// the lay ([`twist_rest_lengths`]; null when the model refuses the scene)
/// and its cord's `color` (null when the scene gives none): what the app
/// draws the twisted tube from, a twist having no colour of its own.
///
/// # Errors
///
/// The answer would hold more than `cap` values (its leaves, counted on
/// the answer as built): the format sets no count of cords, and a scene
/// file's size is not bounded, so the answer is.  Counted before the lay,
/// which a refused answer never pays.
pub fn twists_json(sc: &Scene, cap: usize) -> Result<Json, TooManyTwists> {
    let Some(td) = sc
        .tendons
        .as_ref()
        .filter(|t| t.cables.iter().any(|c| twist_of(c).is_some()))
    else {
        return Ok(Json::Array(Vec::new()));
    };
    let body_index = |name: &str| {
        sc.bodies
            .iter()
            .position(|b| b.name == name)
            .map_or(Json::Null, |i| Json::Int(i64::try_from(i).unwrap_or(-1)))
    };
    let num = |v: Option<f64>| v.map_or(Json::Null, Json::Float);
    // each twisted segment with its cable's index and its rest length left
    // null until the count is known
    let mut out: Vec<(usize, Vec<(String, Json)>)> = td
        .cables
        .iter()
        .enumerate()
        .filter_map(|(ci, c)| {
            let tw = twist_of(c)?;
            let a = &c.nodes[0].body;
            let b = c.nodes.get(1).map(|n| n.body.as_str());
            Some((
                ci,
                vec![
                    ("name".into(), Json::Str(format!("{}:0", c.name))),
                    ("cable".into(), Json::Str(c.name.clone())),
                    (
                        "cable_index".into(),
                        Json::Int(i64::try_from(ci).unwrap_or(-1)),
                    ),
                    ("segment".into(), Json::Int(0)),
                    ("body".into(), Json::Str(a.clone())),
                    ("body_index".into(), body_index(a)),
                    (
                        "body_b".into(),
                        b.map_or(Json::Null, |b| Json::Str(b.to_string())),
                    ),
                    ("body_b_index".into(), b.map_or(Json::Null, body_index)),
                    ("point".into(), vec3(tw.point)),
                    ("axis".into(), vec3(tw.axis)),
                    ("radius".into(), Json::Float(tw.radius)),
                    ("turns".into(), Json::Float(tw.turns)),
                    ("max_stretch".into(), num(tw.max_stretch)),
                    ("rest_length".into(), Json::Null),
                    (
                        "color".into(),
                        c.color.clone().map_or(Json::Null, Json::Str),
                    ),
                ],
            ))
        })
        .collect();
    let held: usize = out
        .iter()
        .flat_map(|(_, o)| o.iter().map(|(_, v)| values(v)))
        .sum();
    if held > cap {
        return Err(TooManyTwists {
            twists: out.len(),
            values: held,
            cap,
        });
    }
    let rest = twist_rest_lengths(sc, td);
    for (ci, o) in &mut out {
        for (k, v) in o.iter_mut() {
            if k == "rest_length" {
                *v = num(rest.get(*ci).copied().flatten());
            }
        }
    }
    Ok(Json::Array(
        out.into_iter().map(|(_, o)| Json::Object(o)).collect(),
    ))
}

/// A cable's twist: its first node's (the reader takes one nowhere else).
fn twist_of(c: &involve_scene::tendons::TendonCable) -> Option<&involve_scene::tendons::Twist> {
    c.nodes.first().and_then(|n| n.twist.as_ref())
}

/// A polyline as the summary's `route`: `[[x, y, z], ...]`.
#[must_use]
pub fn route_json(pts: &[V3]) -> Json {
    Json::Array(pts.iter().map(|&p| vec3(p)).collect())
}
