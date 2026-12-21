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
//! **A belt** (rung AB.6, 1.18.0): a closed cord's entry ends with
//! `closed: true` and a toothed wrap's with `teeth: true` (after its
//! `turns`), each only where it holds, so a scene with neither answers byte
//! for byte as before.  Its polyline at the lay closes (its last point is its
//! first's place), the sketch's too.
//!
//! **The springs** ([`springs_json`], `/api/nodes?springs=1`, rung E.3,
//! 1.6.0): each of `tendons.springs` with its two ends as the scene writes
//! them (a body's point in its frame, or the world's), its stiffness and
//! damping, its travel, and its rest length as the solver sets it at the
//! lay (`Solver::new`'s own `l0`, so a preload is read as the run reads
//! it).  The app draws a spring between its ends as it places a node, and
//! names it under the pointer.
//!
//! **The pins and slots** ([`pins_json`], `/api/nodes?pins=1`, rung W.6,
//! 1.13.0): each of `tendons.pins` and `tendons.slots` with its bodies, its
//! points in their frames as the scene writes them, its axis and a slot's
//! line made unit, only in a scene with one: what the app draws a pin and a
//! slot from.
//!
//! **The contacts** ([`contacts_json`], `/api/nodes?contacts=1`, rung Y.7,
//! 1.15.0): each of `scenario.contacts` with its two bodies, each side's
//! guide as data in its body's frame (its kind, its shape and the
//! parameters that shape has, the reader's defaults applied, directions
//! made unit) and the friction coefficient the run uses: what the app
//! outlines a pair's patches from and names it with.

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
    /// Each cord's nodes: a runner's place along its guide's axis at the
    /// lay (m, rung K.7: the model's own `rz0`, the node's point projected
    /// on the axis), `None` at the other nodes (and for a sketch).
    pub runner_z: Vec<Vec<Option<f64>>>,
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
        // the runners' laid places (rung K.7): `Model::runners` is cable by
        // cable, each in route order, its z the runner block's `2 i`
        let mut runner_z: Vec<Vec<Option<f64>>> = md
            .cables
            .iter()
            .map(|c| vec![None; c.nodes.len()])
            .collect();
        for (ri, rr) in md.runners.iter().enumerate() {
            if let Some(slot) = runner_z.get_mut(rr.cable).and_then(|r| r.get_mut(rr.node)) {
                *slot = md.rz0.get(2 * ri).copied();
            }
        }
        return Some(Laid {
            routes,
            psi,
            runner_z,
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
            let mut pts: Vec<V3> = c
                .nodes
                .iter()
                .filter_map(|n| pose(&n.body).map(|p| p.point(n.point)))
                .collect();
            // a closed cord's sketch closes as its exact lay does (rung AB.6: the last point
            // the first's place, `route::closed_cable_geometry`); an open one ends at its end
            if c.closed
                && let Some(&p0) = pts.first()
            {
                pts.push(p0);
            }
            pts
        })
        .collect();
    let psi: Vec<Vec<Option<f64>>> = td
        .cables
        .iter()
        .map(|c| vec![None; c.nodes.len()])
        .collect();
    Some(Laid {
        routes,
        runner_z: psi.clone(),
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

/// A display length as `display=1` answers it (rung AH.4, 1.23.0): the
/// scene's number (rung AH.3's `DISPLAY_LENGTH`, already bounded by its
/// reader), or null where it gives none.
fn display_num(v: Option<f64>) -> Json {
    v.map_or(Json::Null, Json::Float)
}

/// A display colour as `display=1` answers it (rung AH.4): the scene's
/// `#rrggbb` (already checked by its reader), or null.
fn display_colour(v: Option<&str>) -> Json {
    v.map_or(Json::Null, |c| Json::Str(c.to_string()))
}

/// A cord's row of a per-node lay value ([`Laid::psi`], [`Laid::runner_z`]).
type Row<'a> = Option<&'a [Option<f64>]>;

/// A twisted segment's entry being built: its cable's and segment's index
/// and its fields.
type TwistEntry = (usize, usize, Vec<(String, Json)>);

/// One cord's nodes for `/api/nodes` (module doc; `ui/PROTOCOL.md` has
/// the fields).  `lay` is the cord's row of [`Laid::psi`] and of
/// [`Laid::runner_z`], if any; `bears` whether the scene names a
/// `bears_on` anywhere ([`has_bears_on`]): a runner then gives its list.
fn cable_nodes(
    sc: &Scene,
    c: &involve_scene::tendons::TendonCable,
    lay: (Row<'_>, Row<'_>),
    bends: Bends,
    flags: (bool, bool),
) -> Json {
    // `bears`: the scene names a `bears_on` anywhere; `display`: `display=1` (rung AH.4)
    let (bears, display) = flags;
    let (psi, runner_z) = lay;
    let body_index = |name: &str| {
        sc.bodies
            .iter()
            .position(|b| b.name == name)
            .map_or(Json::Null, |i| Json::Int(i64::try_from(i).unwrap_or(-1)))
    };
    let mut out = Vec::with_capacity(c.nodes.len());
    for (k, n) in c.nodes.iter().enumerate() {
        // a runner (rung K.7) is named by its own type: its `kind` is the
        // reader's placeholder (`involve_scene::tendons::Runner`)
        let mut o = vec![
            ("type".to_string(), Json::Str(n.type_name().into())),
            ("body".to_string(), Json::Str(n.body.clone())),
            ("body_index".to_string(), body_index(&n.body)),
            ("point".to_string(), vec3(n.point)),
        ];
        if let Some(r) = &n.runner {
            let z = runner_z.and_then(|row| row.get(k).copied().flatten());
            o.extend(runner_fields(sc, r, z, bears));
            out.push(Json::Object(o));
            continue;
        }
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
                // rung AB.6 (1.18.0): a toothed wrap (a timing belt's pulley, rung AB.2) says
                // so; a smooth one has no key, so a scene without teeth answers as it did
                if n.teeth {
                    o.push(("teeth".into(), Json::Bool(true)));
                }
                // rung AH.4 (1.23.0): `display=1` adds the sheave's width and colour, last
                if display {
                    o.push(("width".into(), display_num(n.looks.width)));
                    o.push(("color".into(), display_colour(n.looks.color.as_deref())));
                }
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
                // rung AH.4 (1.23.0): `display=1` adds the barrel's length and colour, last
                if display {
                    o.push(("length".into(), display_num(n.looks.length)));
                    o.push(("color".into(), display_colour(n.looks.color.as_deref())));
                }
            }
        }
        out.push(Json::Object(o));
    }
    let mut cable = vec![
        ("name".into(), Json::Str(c.name.clone())),
        ("diameter".into(), Json::Float(c.diameter)),
        ("nodes".into(), Json::Array(out)),
    ];
    // rung AB.6 (1.18.0): a closed cord (a belt, rung AB.2) says so as its last key: its last
    // node joins its first, and no node is an `end`.  An open cord has no key, so a scene
    // without a belt answers as it did
    if c.closed {
        cable.push(("closed".into(), Json::Bool(true)));
    }
    Json::Object(cable)
}

/// A runner node's own fields in `/api/nodes` (rung K.7, after the
/// node's `point`): its `guide`, `{name, axis, point, radius, z0, z1}` (the
/// cylinder guide it slides along as the scene reader's
/// [`involve_scene::tendons::Track`] holds it, in its body's frame, the
/// axis made unit as the solver takes it), its laid place `z` along that
/// axis from the guide's point (m; the model's own, null where the model
/// refuses the scene), and, when the scene names a `bears_on` anywhere,
/// its `bears_on` ([`bears_json`]).
fn runner_fields(
    sc: &Scene,
    r: &involve_scene::tendons::Runner,
    z: Option<f64>,
    bears: bool,
) -> Vec<(String, Json)> {
    let t = &r.track;
    let norm = t.axis.iter().map(|x| x * x).sum::<f64>().sqrt();
    // the reader refuses a zero axis; this is the viewer not trusting it
    let axis = if norm > 0.0 {
        vec3(t.axis.map(|x| x / norm))
    } else {
        Json::Null
    };
    let mut o = vec![
        (
            "guide".to_string(),
            Json::Object(vec![
                ("name".into(), Json::Str(r.guide.clone())),
                ("axis".into(), axis),
                ("point".into(), vec3(t.point)),
                ("radius".into(), Json::Float(t.radius)),
                ("z0".into(), Json::Float(t.z0)),
                ("z1".into(), Json::Float(t.z1)),
            ]),
        ),
        ("z".to_string(), z.map_or(Json::Null, Json::Float)),
    ];
    if bears {
        o.push(("bears_on".into(), bears_json(sc, &r.bears_on)));
    }
    o
}

/// A `bears_on` list in an answer (rung K.7): `[{cable, cable_index,
/// node}]`, the other cord by name and by its index in `tendons.cables`
/// (null if the scene has no such cord, which its reader refuses), and the
/// node's index in that cord's route.
fn bears_json(sc: &Scene, list: &[involve_scene::tendons::BearsOn]) -> Json {
    let cables = sc.tendons.as_ref().map_or(&[][..], |t| t.cables.as_slice());
    Json::Array(
        list.iter()
            .map(|b| {
                Json::Object(vec![
                    ("cable".into(), Json::Str(b.cable.clone())),
                    (
                        "cable_index".into(),
                        cables
                            .iter()
                            .position(|c| c.name == b.cable)
                            .map_or(Json::Null, |i| Json::Int(i64::try_from(i).unwrap_or(-1))),
                    ),
                    (
                        "node".into(),
                        Json::Int(i64::try_from(b.node).unwrap_or(-1)),
                    ),
                ])
            })
            .collect(),
    )
}

/// Whether the scene names a `bears_on` anywhere (rung K.7): a twist's or a
/// runner's, empty lists not counted.  Only then do `/api/nodes`' runners
/// and twisted segments give theirs, so every scene without one answers
/// byte for byte as before.
#[must_use]
pub fn has_bears_on(sc: &Scene) -> bool {
    sc.tendons.as_ref().is_some_and(|t| {
        t.cables.iter().flat_map(|c| &c.nodes).any(|n| {
            n.twist.as_ref().is_some_and(|w| !w.bears_on.is_empty())
                || n.runner.as_ref().is_some_and(|r| !r.bears_on.is_empty())
        })
    })
}

/// `/api/nodes`'s body: `{"cables": [...], "exact": bool}`, every tendon
/// cord of the scene with its nodes (an empty list for a scene with no
/// `tendons`), each via with its bend radius when `bends` asks for it, each
/// runner with its guide and laid place (rung K.7).
#[must_use]
pub fn nodes_json(sc: &Scene, bends: Bends) -> Json {
    nodes_json_with(sc, bends, false)
}

/// [`nodes_json`], with `display` (rung AH.4, 1.23.0, `/api/nodes?display=1`)
/// each `wrap` node's `width` and `color` and each `drum` node's `length`
/// and `color` (rung AH.3's display fields), null where the scene gives
/// none, after the node's other fields; without it the answer is
/// [`nodes_json`]'s, byte for byte.
#[must_use]
pub fn nodes_json_with(sc: &Scene, bends: Bends, display: bool) -> Json {
    let lay = laid(sc);
    let bears = has_bears_on(sc);
    let cables = sc.tendons.as_ref().map_or(Vec::new(), |td| {
        td.cables
            .iter()
            .enumerate()
            .map(|(j, c)| {
                cable_nodes(
                    sc,
                    c,
                    (
                        lay.as_ref().and_then(|l| l.psi.get(j)).map(Vec::as_slice),
                        lay.as_ref()
                            .and_then(|l| l.runner_z.get(j))
                            .map(Vec::as_slice),
                    ),
                    bends,
                    (bears, display),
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

/// Each twisted segment's rest length at the lay (m), a row a cable of
/// `tendons.cables` and a value a segment of its route (`None` for one
/// without a twist): the solver's own (`Solver::new` lays every segment, a
/// twisted one at its helix less its pretension's stretch or plus its
/// slack; `Eval::segs`' `l0`, the length the design check's `twist` class
/// reads; a sleeve's every segment since rung K.7), or `None` throughout
/// when the tendon model refuses the scene or its lay fails: a twisted
/// segment's rest length always needs the lay (its helix at the scene's
/// pose).
fn twist_rest_lengths(sc: &Scene, td: &involve_scene::tendons::Tendons) -> Vec<Vec<Option<f64>>> {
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
                .map(|(c, seg)| {
                    if c.twist.is_some() || c.sleeve.is_some() {
                        seg.l0.iter().copied().map(Some).collect()
                    } else {
                        Vec::new()
                    }
                })
                .collect()
        }
        _ => vec![Vec::new(); td.cables.len()],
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
/// order, cable by cable and each in route order (an empty list for a
/// scene with none, or with no `tendons`), each named as `tendon.npz`'s
/// `meta.twists` names its columns (`cable:k`, `k` the segment's index in
/// its route, the segment its node `k` starts: 1.9.0's one twisted
/// segment a cable is `cable:0`, a sleeve's segments since rung K.7
/// `cable:0` to `cable:M-1`), with its cord by name and index, its two
/// nodes' bodies by name and index, its surface (the twist's `point`,
/// `axis` and `radius` as the scene writes them, a runner's twist its
/// guide's, in the first node's body's frame), its laid `turns`, its
/// `max_stretch` (null when the scene gives none), its rest length at the
/// lay (`twist_rest_lengths`; null when the model refuses the scene) and
/// its cord's `color` (null when the scene gives none): what the app draws
/// the twisted tube from, a twist having no colour of its own.  When the
/// scene names a `bears_on` anywhere (rung K.7, [`has_bears_on`]), each
/// ends with its own `bears_on` (as `bears_json` writes it); otherwise
/// the answer is 1.9.0's byte for byte.
///
/// # Errors
///
/// The answer would hold more than `cap` values (its leaves, counted on
/// the answer as built): the format sets no count of cords, and a scene
/// file's size is not bounded, so the answer is.  Counted before the lay,
/// which a refused answer never pays.
pub fn twists_json(sc: &Scene, cap: usize) -> Result<Json, TooManyTwists> {
    let Some(td) = sc.tendons.as_ref().filter(|t| {
        t.cables
            .iter()
            .any(|c| c.nodes.iter().any(|n| n.twist.is_some()))
    }) else {
        return Ok(Json::Array(Vec::new()));
    };
    let body_index = |name: &str| {
        sc.bodies
            .iter()
            .position(|b| b.name == name)
            .map_or(Json::Null, |i| Json::Int(i64::try_from(i).unwrap_or(-1)))
    };
    let num = |v: Option<f64>| v.map_or(Json::Null, Json::Float);
    let bears = has_bears_on(sc);
    // each twisted segment with its cable's and segment's index and its
    // rest length left null until the count is known
    let mut out: Vec<TwistEntry> = Vec::new();
    for (ci, c) in td.cables.iter().enumerate() {
        for (k, n) in c.nodes.iter().enumerate() {
            let Some(tw) = n.twist.as_ref() else {
                continue;
            };
            let a = &n.body;
            let b = c.nodes.get(k + 1).map(|n| n.body.as_str());
            let mut o = vec![
                ("name".into(), Json::Str(format!("{}:{k}", c.name))),
                ("cable".into(), Json::Str(c.name.clone())),
                (
                    "cable_index".into(),
                    Json::Int(i64::try_from(ci).unwrap_or(-1)),
                ),
                ("segment".into(), Json::Int(i64::try_from(k).unwrap_or(-1))),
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
            ];
            if bears {
                o.push(("bears_on".into(), bears_json(sc, &tw.bears_on)));
            }
            out.push((ci, k, o));
        }
    }
    let held: usize = out
        .iter()
        .flat_map(|(_, _, o)| o.iter().map(|(_, v)| values(v)))
        .sum();
    if held > cap {
        return Err(TooManyTwists {
            twists: out.len(),
            values: held,
            cap,
        });
    }
    let rest = twist_rest_lengths(sc, td);
    for (ci, k, o) in &mut out {
        for (key, v) in o.iter_mut() {
            if key == "rest_length" {
                *v = num(rest.get(*ci).and_then(|r| r.get(*k)).copied().flatten());
            }
        }
    }
    Ok(Json::Array(
        out.into_iter().map(|(_, _, o)| Json::Object(o)).collect(),
    ))
}

/// A couplings' answer past its cap (rung U.6, [`couplings_json`]): the
/// scene's couplings, the values their answer would hold, and the cap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooManyCouplings {
    /// The scene's couplings.
    pub couplings: usize,
    /// The values (numbers, names and nulls) their answer would hold.
    pub values: usize,
    /// The most an answer may hold.
    pub cap: usize,
}

/// A coupled body's joint as the tendon mode moves it (`Model::new`'s
/// reading of its kind: a `driven` body is a hinge), its frame at the
/// scene's pose, or `None` for a body with no joint coordinate (a `fixed`
/// or `free` one, which the scene's reader refuses on a coupling: this is
/// the viewer not trusting it), a screw (rung X.2: the reader refuses a
/// coupling on one too), or one whose frame cannot be built.
fn coupled_frame(sc: &Scene, name: &str) -> Option<Frame> {
    use involve_scene::Kind;
    let b = sc.body(name)?;
    let joint = match b.kind {
        Kind::Slide => Joint::Slide,
        Kind::Hinge | Kind::Driven => Joint::Hinge,
        Kind::Fixed
        | Kind::Free
        | Kind::Screw
        | Kind::Ball
        | Kind::Cylindrical
        | Kind::Universal => return None,
    };
    Frame::new(joint, b.position, b.quaternion, b.axis, Some(0)).ok()
}

/// One side's pitch geometry in its body's own frame (rung U.6; the
/// owner's ruling 2 (a) on goal-v1.12.0): `{axis, point}`, the joint's unit
/// axis and a point of its pitch circle's centre (a hinge) or of its pitch
/// line (a slide), from `own` and the other side's frame `other` at the
/// scene's pose, as `Model::new` reads the mesh (U.3's `coupling_ratio`:
/// every length the scene's pose's, q = 0).  `first` is whether `own` is
/// `body_a`.
///
/// - A hinge's centre lies on its axis, in the mesh's plane: across its
///   axis through the other body's position when the other is a slide (a
///   rack's pinion: the slide's position lies on its pitch line) or when it
///   is `body_a` of two hinges; `body_b` of two hinges its own position
///   (the plane through it across `body_a`'s axis is the mesh's).
/// - A rack's slide (the other a hinge): the pitch line's point nearest the
///   pinion's axis, `p_s - ((p_s - p_h) . e_s) e_s`.
/// - A slide coupled to a slide: its own position.
fn pitch_json(own: &Frame, other: &Frame, first: bool) -> Json {
    use involve_geom::num::{add, dot, matvec, scale, sub, transpose};
    let world = match (own.joint, other.joint) {
        // a rack's pinion, or body_a of two hinges
        (Joint::Hinge, o) if o == Joint::Slide || first => add(
            own.p0,
            scale(dot(sub(other.p0, own.p0), own.axis), own.axis),
        ),
        (Joint::Slide, Joint::Hinge) => sub(
            own.p0,
            scale(dot(sub(own.p0, other.p0), own.axis), own.axis),
        ),
        _ => own.p0,
    };
    let rt = transpose(&own.r0);
    Json::Object(vec![
        ("axis".into(), vec3(matvec(&rt, own.axis))),
        ("point".into(), vec3(matvec(&rt, sub(world, own.p0)))),
    ])
}

/// `/api/nodes`' `couplings` (rung U.6, goal-v1.12.0's item 5, its server
/// half; `ui/PROTOCOL.md` has the fields): every coupling of the scene's
/// `tendons.couplings` in its order (an empty list for a scene with none,
/// or with no `tendons`), each with its two bodies by name and index and
/// their joints (`hinge` or `slide`: a `driven` body is a hinge; null for a
/// body with none), its `ratio` (`q_b` per `q_a`, signed, as the run reads
/// it: the model's own `rho`, a rack's and an internal mesh's sign from the
/// pose; where the tendon model refuses the scene, a typed `ratio` as
/// written and null for one the pitch radii give), its `efficiency` and
/// `backlash` as the scene gives them (their defaults 1 and 0 where it
/// leaves them out), its `pitch_radius_a` and `pitch_radius_b` as the scene
/// gives them (null where it gives none) and each side's pitch geometry in
/// its body's frame (`pitch_a`, `pitch_b`: `pitch_json`; null for a body
/// whose frame cannot be built): what the app draws a coupling's pitch
/// circles, or a rack's pitch line, from and names it with.
///
/// # Errors
///
/// The answer would hold more than `cap` values (its leaves, counted on
/// the answer as built): the format sets no count of couplings, and a
/// scene file's size is not bounded, so the answer is.  Counted before the
/// model is built, which a refused answer never pays.
pub fn couplings_json(sc: &Scene, cap: usize) -> Result<Json, TooManyCouplings> {
    couplings_json_with(sc, cap, false)
}

/// [`couplings_json`], with `display` (rung AH.4, 1.23.0,
/// `/api/nodes?couplings=1&display=1`) each coupling's display fields after
/// its others: `face_width`, `teeth_a`, `teeth_b`, `drawn_radius_a`,
/// `drawn_radius_b` (each side's pitch radius as the scene gives it,
/// deriving the ratio or drawn beside a typed one, ruling Q2 (a)) and
/// `color`, each null where the scene gives none, counted in the same cap.
///
/// # Errors
///
/// As [`couplings_json`]'s, the display fields counted.
pub fn couplings_json_with(
    sc: &Scene,
    cap: usize,
    display: bool,
) -> Result<Json, TooManyCouplings> {
    use involve_scene::tendons::CouplingRatio;
    let Some(td) = sc.tendons.as_ref().filter(|t| !t.couplings.is_empty()) else {
        return Ok(Json::Array(Vec::new()));
    };
    let body_index = |name: &str| {
        sc.bodies
            .iter()
            .position(|b| b.name == name)
            .map_or(Json::Null, |i| Json::Int(i64::try_from(i).unwrap_or(-1)))
    };
    let num = |v: Option<f64>| v.map_or(Json::Null, Json::Float);
    let joint = |f: Option<&Frame>| match f.map(|f| f.joint) {
        Some(Joint::Hinge) => Json::Str("hinge".into()),
        Some(Joint::Slide) => Json::Str("slide".into()),
        _ => Json::Null,
    };
    // each coupling with its ratio left as typed (or null) until the count
    // is known
    let mut out: Vec<Vec<(String, Json)>> = td
        .couplings
        .iter()
        .map(|c| {
            let fa = coupled_frame(sc, &c.body_a);
            let fb = coupled_frame(sc, &c.body_b);
            let (ratio, ra, rb) = match c.ratio {
                CouplingRatio::Given(r) => (Some(r), None, None),
                CouplingRatio::Radii { a, b } => (None, a, b),
            };
            let pitch = |own: Option<&Frame>, other: Option<&Frame>, first: bool| match (own, other)
            {
                (Some(o), Some(t)) => pitch_json(o, t, first),
                _ => Json::Null,
            };
            let mut o: Vec<(String, Json)> = vec![
                ("name".into(), Json::Str(c.name.clone())),
                ("body_a".into(), Json::Str(c.body_a.clone())),
                ("body_a_index".into(), body_index(&c.body_a)),
                ("joint_a".into(), joint(fa.as_ref())),
                ("body_b".into(), Json::Str(c.body_b.clone())),
                ("body_b_index".into(), body_index(&c.body_b)),
                ("joint_b".into(), joint(fb.as_ref())),
                ("ratio".into(), num(ratio)),
                ("efficiency".into(), Json::Float(c.efficiency)),
                ("backlash".into(), Json::Float(c.backlash)),
                ("pitch_radius_a".into(), num(ra)),
                ("pitch_radius_b".into(), num(rb)),
                ("pitch_a".into(), pitch(fa.as_ref(), fb.as_ref(), true)),
                ("pitch_b".into(), pitch(fb.as_ref(), fa.as_ref(), false)),
            ];
            if display {
                let l = &c.looks;
                let teeth = |t: Option<i64>| t.map_or(Json::Null, Json::Int);
                o.extend([
                    ("face_width".into(), display_num(l.face_width)),
                    ("teeth_a".into(), teeth(l.teeth_a)),
                    ("teeth_b".into(), teeth(l.teeth_b)),
                    (
                        "drawn_radius_a".into(),
                        display_num(ra.or(l.pitch_radius_a)),
                    ),
                    (
                        "drawn_radius_b".into(),
                        display_num(rb.or(l.pitch_radius_b)),
                    ),
                    ("color".into(), display_colour(l.color.as_deref())),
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
        return Err(TooManyCouplings {
            couplings: out.len(),
            values: held,
            cap,
        });
    }
    // the ratio as the run reads it: the model's own rho (U.3), matched by
    // name; where the model refuses the scene the typed ratio stays
    if let Ok(md) = involve_tendon::Model::new(sc, None) {
        for o in &mut out {
            let name = match o.first() {
                Some((_, Json::Str(n))) => n.clone(),
                _ => continue,
            };
            let Some(c) = md.couplings.iter().find(|c| c.name == name) else {
                continue;
            };
            for (k, v) in o.iter_mut() {
                if k == "ratio" {
                    *v = Json::Float(c.rho);
                }
            }
        }
    }
    Ok(Json::Array(out.into_iter().map(Json::Object).collect()))
}

/// A pins' answer past its cap (rung W.6, [`pins_json`]): the scene's pins
/// and slots, the values their answer would hold, and the cap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooManyPins {
    /// The scene's pins.
    pub pins: usize,
    /// The scene's slots.
    pub slots: usize,
    /// The values (numbers and names) their answer would hold.
    pub values: usize,
    /// The most an answer may hold.
    pub cap: usize,
}

/// A loop's direction made unit, as the model reads it (rung W.6): the
/// scene's reader refuses a zero one (`loop_direction`), so the length is
/// not 0 for a scene it read; the viewer not trusting it, a zero vector
/// stays zero.
fn unit3(v: [f64; 3]) -> [f64; 3] {
    let n = v.iter().map(|x| x * x).sum::<f64>().sqrt();
    if n > 0.0 { v.map(|x| x / n) } else { v }
}

/// `/api/nodes`' `pins` and `slots` (rung W.6, 1.13.0, goal-v1.13.0's item
/// 6, its server half; `ui/PROTOCOL.md` has the fields): the fields to add,
/// `pins` for a scene with a pin and `slots` for one with a slot, each in
/// the scene's order (none for a scene with neither, whose answer is then
/// what it was: the run's `meta.pins` and `meta.slots` follow the same
/// rule, `docs/outputs.md`).  A pin: its `name`, `body_a` by name and
/// index with `point_a` in its frame, `body_b` likewise with `point_b`, and
/// its `axis` in `body_a`'s frame, made unit; a slot: its `name`, `body_a`
/// by name and index with `point_a` in its frame, `body_b` likewise, and
/// its line (`line_point`, `line_dir` made unit) and `axis` (made unit),
/// in `body_b`'s frame, as the format declares them: what the app draws a
/// pin (a short pin along its axis at the joined point) and a slot (its
/// line on `body_b`) from and names them with.
///
/// # Errors
///
/// The answer would hold more than `cap` values (its leaves, counted on the
/// answer as built): the format bounds the count (`PINS`), a scene file's
/// size is not, and the answer is bounded as every other of this endpoint.
pub fn pins_json(sc: &Scene, cap: usize) -> Result<Vec<(String, Json)>, TooManyPins> {
    pins_json_with(sc, cap, false)
}

/// [`pins_json`], with `display` (rung AH.4, 1.23.0,
/// `/api/nodes?pins=1&display=1`) each pin's and slot's `diameter` (its
/// pin's, rung AH.3), null where the scene gives none, after its other
/// fields, counted in the same cap.
///
/// # Errors
///
/// As [`pins_json`]'s, the display fields counted.
pub fn pins_json_with(
    sc: &Scene,
    cap: usize,
    display: bool,
) -> Result<Vec<(String, Json)>, TooManyPins> {
    let Some(td) = sc.tendons.as_ref() else {
        return Ok(Vec::new());
    };
    let body_index = |name: &str| {
        sc.bodies
            .iter()
            .position(|b| b.name == name)
            .map_or(Json::Null, |i| Json::Int(i64::try_from(i).unwrap_or(-1)))
    };
    let ends = |a: &str, b: &str| {
        (
            vec![
                ("body_a".to_string(), Json::Str(a.to_string())),
                ("body_a_index".to_string(), body_index(a)),
            ],
            vec![
                ("body_b".to_string(), Json::Str(b.to_string())),
                ("body_b_index".to_string(), body_index(b)),
            ],
        )
    };
    let pins: Vec<Json> = td
        .pins
        .iter()
        .map(|p| {
            let (a, b) = ends(&p.body_a, &p.body_b);
            let mut o = vec![("name".to_string(), Json::Str(p.name.clone()))];
            o.extend(a);
            o.push(("point_a".into(), vec3(p.point_a)));
            o.extend(b);
            o.push(("point_b".into(), vec3(p.point_b)));
            o.push(("axis".into(), vec3(unit3(p.axis))));
            if display {
                o.push(("diameter".into(), display_num(p.looks.diameter)));
            }
            Json::Object(o)
        })
        .collect();
    let slots: Vec<Json> = td
        .slots
        .iter()
        .map(|s| {
            let (a, b) = ends(&s.body_a, &s.body_b);
            let mut o = vec![("name".to_string(), Json::Str(s.name.clone()))];
            o.extend(a);
            o.push(("point_a".into(), vec3(s.point_a)));
            o.extend(b);
            o.push(("line_point".into(), vec3(s.line_point)));
            o.push(("line_dir".into(), vec3(unit3(s.line_dir))));
            o.push(("axis".into(), vec3(unit3(s.axis))));
            if display {
                o.push(("diameter".into(), display_num(s.looks.diameter)));
            }
            Json::Object(o)
        })
        .collect();
    let held: usize = pins.iter().chain(&slots).map(values).sum();
    if held > cap {
        return Err(TooManyPins {
            pins: pins.len(),
            slots: slots.len(),
            values: held,
            cap,
        });
    }
    let mut out = Vec::new();
    if !pins.is_empty() {
        out.push(("pins".to_string(), Json::Array(pins)));
    }
    if !slots.is_empty() {
        out.push(("slots".to_string(), Json::Array(slots)));
    }
    Ok(out)
}

/// A polyline as the summary's `route`: `[[x, y, z], ...]`.
#[must_use]
pub fn route_json(pts: &[V3]) -> Json {
    Json::Array(pts.iter().map(|&p| vec3(p)).collect())
}

/// An answer of the joints' own items past its cap (rung X.6,
/// [`screws_json`] and [`joint_springs_json`]): the scene's items of the
/// kind, the values their answer would hold, and the cap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooManyItems {
    /// The scene's items (screws, or joint springs).
    pub items: usize,
    /// The values (numbers, names and nulls) their answer would hold.
    pub values: usize,
    /// The most an answer may hold.
    pub cap: usize,
}

/// A body's joint axis in its own frame (rung X.6): the scene's world axis
/// at its pose, `R0^T a`, made unit (zero for a body the reader gave none,
/// which it refuses on a moving body: the viewer not trusting it).
fn own_axis(b: &involve_scene::Body) -> [f64; 3] {
    use involve_geom::num::{matvec, transpose};
    let r0 = involve_geom::pose::quat_mat(b.quaternion);
    unit3(matvec(&transpose(&r0), b.axis.unwrap_or([0.0; 3])))
}

/// The point of a body's joint axis in its own frame (rung X.6): its
/// origin, as a hinge and a screw turn about their axis through the body's
/// position (`involve_geom::pose::Joint`).
const AXIS_POINT: [f64; 3] = [0.0; 3];

/// The items' fields, or the cap's refusal: the answer counted as built
/// (`values`), before anything else is paid for.
fn within(key: &str, items: Vec<Json>, cap: usize) -> Result<Vec<(String, Json)>, TooManyItems> {
    let held: usize = items.iter().map(values).sum();
    if held > cap {
        return Err(TooManyItems {
            items: items.len(),
            values: held,
            cap,
        });
    }
    Ok(if items.is_empty() {
        Vec::new()
    } else {
        vec![(key.to_string(), Json::Array(items))]
    })
}

/// `/api/nodes`' `screws` (rung X.6, 1.14.0, goal-v1.14.0's item 6, its
/// server half; `ui/PROTOCOL.md` has the fields): the field to add,
/// `screws`, for a scene with a `kind: "screw"` body (none for a scene
/// without one, whose answer is then what it was: the run's
/// `meta.screws` follows the same rule, `docs/outputs.md`), each screw in
/// the scene's body order with its `name` and `index` (the body's), its
/// `axis` (unit) and a `point` of it (the body's origin) in the body's own
/// frame, its `pitch` (m a turn) and `hand` (`right` or `left`) as the
/// scene gives them, and its thread's mean `radius` (m; its
/// `tendons.joints[]` entry's, null where none gives one): what the app
/// draws a screw's pitch line (a helix of its pitch about its axis, in the
/// body's frame, so the body's pose turns and carries it) from and names
/// it with.
///
/// # Errors
///
/// The answer would hold more than `cap` values (its leaves, counted on the
/// answer as built): a scene file's size is not bounded, so the answer is,
/// as every other of this endpoint.
pub fn screws_json(sc: &Scene, cap: usize) -> Result<Vec<(String, Json)>, TooManyItems> {
    screws_json_with(sc, cap, false)
}

/// [`screws_json`], with `display` (rung AH.4, 1.23.0,
/// `/api/nodes?screws=1&display=1`) each screw's thread `diameter` (its
/// `tendons.joints[]` entry's, rung AH.3's ruling Q7 (a)), null where the
/// scene gives none, after its other fields, counted in the same cap.
///
/// # Errors
///
/// As [`screws_json`]'s, the display fields counted.
pub fn screws_json_with(
    sc: &Scene,
    cap: usize,
    display: bool,
) -> Result<Vec<(String, Json)>, TooManyItems> {
    let num = |v: Option<f64>| v.map_or(Json::Null, Json::Float);
    let entry = |name: &str| {
        sc.tendons
            .as_ref()
            .and_then(|t| t.joints.iter().find(|j| j.body == name))
    };
    let radius = |name: &str| entry(name).map(|j| j.radius).filter(|r| *r > 0.0);
    let items = sc
        .bodies
        .iter()
        .enumerate()
        .filter(|(_, b)| b.kind == involve_scene::Kind::Screw)
        .map(|(i, b)| {
            let mut o: Vec<(String, Json)> = vec![
                ("name".into(), Json::Str(b.name.clone())),
                ("index".into(), Json::Int(i64::try_from(i).unwrap_or(-1))),
                ("axis".into(), vec3(own_axis(b))),
                ("point".into(), vec3(AXIS_POINT)),
                ("pitch".into(), num(b.pitch)),
                (
                    "hand".into(),
                    b.hand.map_or(Json::Null, |h| Json::Str(h.name().into())),
                ),
                ("radius".into(), num(radius(&b.name))),
            ];
            if display {
                o.push((
                    "diameter".into(),
                    display_num(entry(&b.name).and_then(|j| j.looks.diameter)),
                ));
            }
            Json::Object(o)
        })
        .collect();
    within("screws", items, cap)
}

/// Each joint spring's rest q0 (rad or m), in `tendons.joint_springs`
/// order: the model's own (`Model::new` resolves it, `JointSpring::q0`),
/// or, where the tendon model refuses the scene, the model's rule on the
/// scene's fields: its `rest`, else `-preload / k`, 0 for a pure damper.
fn joint_rests(sc: &Scene, td: &involve_scene::tendons::Tendons) -> Vec<f64> {
    use involve_scene::tendons::JointSpringLay;
    let md = involve_tendon::Model::new(sc, None).ok();
    td.joint_springs
        .iter()
        .map(|js| {
            md.as_ref()
                .and_then(|m| m.joint_springs.iter().find(|m| m.name == js.name))
                .map_or_else(
                    || match js.lay {
                        JointSpringLay::Rest(r) => r,
                        JointSpringLay::Preload(p) if js.stiffness > 0.0 => -p / js.stiffness,
                        JointSpringLay::Preload(_) => 0.0,
                    },
                    |m| m.q0,
                )
        })
        .collect()
}

/// `/api/nodes`' `joint_springs` (rung X.6, 1.14.0, goal-v1.14.0's item 6,
/// its server half; `ui/PROTOCOL.md` has the fields): the field to add,
/// `joint_springs`, for a scene with a spring on a joint (none for a scene
/// without one, whose answer is then what it was), each in the scene's
/// order with its `name`, its `body` by name and `body_index`, its body's
/// `joint` (`hinge`, `slide` or `screw`: a `driven` body is a hinge), the
/// joint's `axis` (unit) and a `point` of it in the body's own frame, its
/// `stiffness` (N m/rad on a hinge, N/m on a slide or a screw) and
/// `damping`, its `rest` q0 (rad or m: `joint_rests`), its `travel` (the
/// scene's `max_deflection`, null where none), and the coil's `diameter`,
/// `wire_diameter`, `turns` and `color` (null where the scene leaves one
/// out): what the app draws a joint spring's coil about its axis from and
/// names it with.
///
/// # Errors
///
/// As [`screws_json`].  Counted before the model is built, which a refused
/// answer never pays.
pub fn joint_springs_json(sc: &Scene, cap: usize) -> Result<Vec<(String, Json)>, TooManyItems> {
    use involve_scene::Kind;
    let Some(td) = sc.tendons.as_ref().filter(|t| !t.joint_springs.is_empty()) else {
        return Ok(Vec::new());
    };
    let num = |v: Option<f64>| v.map_or(Json::Null, Json::Float);
    let mut items: Vec<Json> = td
        .joint_springs
        .iter()
        .map(|js| {
            let at = sc.bodies.iter().position(|b| b.name == js.joint);
            let b = at.and_then(|i| sc.bodies.get(i));
            let joint = match b.map(|b| b.kind) {
                Some(Kind::Hinge | Kind::Driven) => Json::Str("hinge".into()),
                Some(Kind::Slide) => Json::Str("slide".into()),
                Some(Kind::Screw) => Json::Str("screw".into()),
                _ => Json::Null,
            };
            Json::Object(vec![
                ("name".into(), Json::Str(js.name.clone())),
                ("body".into(), Json::Str(js.joint.clone())),
                (
                    "body_index".into(),
                    at.map_or(Json::Null, |i| Json::Int(i64::try_from(i).unwrap_or(-1))),
                ),
                ("joint".into(), joint),
                ("axis".into(), b.map_or(Json::Null, |b| vec3(own_axis(b)))),
                ("point".into(), vec3(AXIS_POINT)),
                ("stiffness".into(), Json::Float(js.stiffness)),
                ("damping".into(), Json::Float(js.damping)),
                ("rest".into(), Json::Null),
                ("travel".into(), num(js.max_deflection)),
                ("diameter".into(), num(js.diameter)),
                ("wire_diameter".into(), num(js.wire_diameter)),
                ("turns".into(), num(js.turns)),
                (
                    "color".into(),
                    js.color.clone().map_or(Json::Null, Json::Str),
                ),
            ])
        })
        .collect();
    // the rest left null until the count is known (a number in its place
    // is one value, as the null is)
    let rests = if items.iter().map(values).sum::<usize>() <= cap {
        joint_rests(sc, td)
    } else {
        Vec::new()
    };
    for (o, q0) in items.iter_mut().zip(rests) {
        if let Json::Object(o) = o {
            for (k, v) in o.iter_mut() {
                if k == "rest" {
                    *v = Json::Float(q0);
                }
            }
        }
    }
    within("joint_springs", items, cap)
}

/// `v`'s part off the unit direction `k`, made unit, as the solver takes a
/// face's `u` and a guide's `ref` (`involve_tendon::model`'s rectangle arms
/// and `arc_of`: `unit(v - (v.k) k)`; rung Y.7, attempt 2: attempt 1
/// answered the scene's vector made unit, which the reader accepts tilted
/// off the plane, so the outline it implied left the face).  Null where
/// the part is zero (the reader refuses it; the viewer not trusting it).
fn in_plane(v: [f64; 3], k: [f64; 3]) -> Json {
    let d = v.iter().zip(&k).map(|(a, b)| a * b).sum::<f64>();
    let t = [v[0] - d * k[0], v[1] - d * k[1], v[2] - d * k[2]];
    if t.iter().map(|x| x * x).sum::<f64>() > 0.0 {
        vec3(unit3(t))
    } else {
        Json::Null
    }
}

/// A guide's angle origin `e1` as the solver takes it (`arc_of`, rung
/// Y.7): the scene's `ref` off the unit axis `k` made unit, else
/// `pose::perp(k)`, the default the solver and `guides.default_ref` have.
fn origin(k: [f64; 3], reference: Option<[f64; 3]>) -> Json {
    match reference {
        Some(r) => in_plane(r, k),
        None => vec3(involve_geom::pose::perp(k)),
    }
}

/// A span's end as the solver takes it (`arc_of` and the torus's tube
/// span, rung Y.7): `a0 + min(a1 - a0, 2 pi)`, at most a turn.
fn span_end(a: &involve_scene::guides::Span) -> Json {
    Json::Float(a.a0 + (a.a1 - a.a0).min(2.0 * std::f64::consts::PI))
}

/// A guide as data (rung Y.7, `/api/nodes?contacts=1`): `{name, kind,
/// shape, point, ...}`, `kind` the scene's word ([`involve_scene::guides::Guide::kind`]),
/// `shape` the reader's ([`involve_scene::guides::Shape`]: `annulus` or
/// `rectangle` for a face, `cylinder` for a cylinder and a bore, `torus` or
/// `fillet` for an edge), then that shape's parameters as the reader holds
/// them (its defaults applied: what the solver reads), in the body's own
/// frame (a guide is fixed to its body; `guides.rs`), each direction as
/// the solver takes it: a normal or axis made unit, a face's `u` and a
/// guide's `ref` their part off it made unit (`ref` the solver's default
/// where the scene gives none), each span's end at most a turn past its
/// start.  Angles in rad, lengths in m; a face's
/// unbounded `radius_out` is the reader's `HUGE`, 1e30.  The kinds no
/// contact pairs (`helix`, `aperture`, `rim`) answer their name, kind,
/// shape and point alone: the validator refuses them on a contact.
fn guide_json(g: &involve_scene::guides::Guide) -> Json {
    let mut o = vec![
        (
            "name".to_string(),
            g.name.clone().map_or(Json::Null, Json::Str),
        ),
        ("kind".to_string(), Json::Str(g.kind().into())),
    ];
    let (shape, rest) = shape_fields(g);
    o.push(("shape".into(), Json::Str(shape.into())));
    o.push(("point".into(), vec3(g.point)));
    o.extend(rest.into_iter().map(|(k, v)| (k.to_string(), v)));
    Json::Object(o)
}

/// A guide's shape by the reader's word and its parameters, in the order
/// [`guide_json`] answers them (rung Y.7); a kind no contact pairs (its
/// shape's word its kind's) none.
fn shape_fields(g: &involve_scene::guides::Guide) -> (&'static str, Vec<(&'static str, Json)>) {
    use involve_scene::guides::Shape;
    let f = Json::Float;
    match &g.shape {
        Shape::Cylinder {
            axis,
            reference,
            radius,
            z0,
            z1,
            a,
            ..
        } => (
            "cylinder",
            vec![
                ("axis", vec3(unit3(*axis))),
                ("ref", origin(unit3(*axis), *reference)),
                ("radius", f(*radius)),
                ("z0", f(*z0)),
                ("z1", f(*z1)),
                ("a0", f(a.a0)),
                ("a1", span_end(a)),
            ],
        ),
        Shape::Torus {
            axis,
            reference,
            radius_major,
            radius_minor,
            a,
            b,
        } => (
            "torus",
            vec![
                ("axis", vec3(unit3(*axis))),
                ("ref", origin(unit3(*axis), *reference)),
                ("radius_major", f(*radius_major)),
                ("radius_minor", f(*radius_minor)),
                ("a0", f(a.a0)),
                ("a1", span_end(a)),
                ("b0", f(b.a0)),
                ("b1", span_end(b)),
            ],
        ),
        Shape::Fillet {
            axis,
            reference,
            radius_minor,
            z0,
            z1,
            b,
        } => (
            "fillet",
            vec![
                ("axis", vec3(unit3(*axis))),
                ("ref", origin(unit3(*axis), *reference)),
                ("radius_minor", f(*radius_minor)),
                ("z0", f(*z0)),
                ("z1", f(*z1)),
                ("b0", f(b.a0)),
                ("b1", span_end(b)),
            ],
        ),
        Shape::Annulus {
            normal,
            reference,
            radius_in,
            radius_out,
            a,
        } => (
            "annulus",
            vec![
                ("normal", vec3(unit3(*normal))),
                ("ref", origin(unit3(*normal), *reference)),
                ("radius_in", f(*radius_in)),
                ("radius_out", f(*radius_out)),
                ("a0", f(a.a0)),
                ("a1", span_end(a)),
            ],
        ),
        Shape::Rectangle {
            normal,
            u,
            u0,
            u1,
            v0,
            v1,
        } => (
            "rectangle",
            vec![
                ("normal", vec3(unit3(*normal))),
                ("u", in_plane(*u, unit3(*normal))),
                ("u0", f(*u0)),
                ("u1", f(*u1)),
                ("v0", f(*v0)),
                ("v1", f(*v1)),
            ],
        ),
        Shape::Helix { .. } | Shape::Aperture { .. } | Shape::Rim { .. } => (g.kind(), Vec::new()),
    }
}

/// `/api/nodes`' `contacts` (rung Y.7, 1.15.0, goal-v1.15.0's item 5, its
/// server half; `ui/PROTOCOL.md` has the fields): the field to add,
/// `contacts`, every contact of `scenario.contacts` in the scene's order
/// (an empty list for a scene with none, as `springs` answers), each with
/// its `name`, `body_a` by name and `body_a_index`, `guide_a` as data
/// (`guide_json`, in `body_a`'s frame), `body_b` and `body_b_index`,
/// `guide_b` (in `body_b`'s frame), its `mu` as the run reads it
/// ([`Scene::contact_mu`]: its own, else the friction table's for the two
/// bodies' materials) and `mu_given` (whether the scene gave it).  A body
/// the scene does not have answers a null index, and a guide not exactly
/// one of its body's patches a null guide (the validator refuses both,
/// by name; the viewer not trusting it).
///
/// # Errors
///
/// The answer would hold more than `cap` values (its leaves, counted on the
/// answer as built): the format bounds no count of contacts and a scene
/// file's size is not bounded, so the answer is, as every other of this
/// endpoint.
pub fn contacts_json(sc: &Scene, cap: usize) -> Result<Vec<(String, Json)>, TooManyItems> {
    contacts_json_with(sc, cap, false)
}

/// [`contacts_json`], with `display` (rung AH.4, 1.23.0,
/// `/api/nodes?contacts=1&display=1`) each contact's mark's `color` (rung
/// AH.3; its size stays its force's), null where the scene gives none,
/// after its other fields, counted in the same cap.
///
/// # Errors
///
/// As [`contacts_json`]'s, the display fields counted.
pub fn contacts_json_with(
    sc: &Scene,
    cap: usize,
    display: bool,
) -> Result<Vec<(String, Json)>, TooManyItems> {
    let body_index = |name: &str| {
        sc.bodies
            .iter()
            .position(|b| b.name == name)
            .map_or(Json::Null, |i| Json::Int(i64::try_from(i).unwrap_or(-1)))
    };
    // the one guide of that name on that body, as `Scene::contact_pair`
    // finds it
    let guide = |body: &str, name: &str| {
        let mut it = sc
            .body(body)
            .into_iter()
            .flat_map(|b| &b.guides)
            .filter(|g| g.name.as_deref() == Some(name));
        match (it.next(), it.next()) {
            (Some(g), None) => guide_json(g),
            _ => Json::Null,
        }
    };
    let items: Vec<Json> = sc
        .scenario
        .contacts
        .iter()
        .map(|c| {
            let mut o: Vec<(String, Json)> = vec![
                ("name".into(), Json::Str(c.name.clone())),
                ("body_a".into(), Json::Str(c.body_a.clone())),
                ("body_a_index".into(), body_index(&c.body_a)),
                ("guide_a".into(), guide(&c.body_a, &c.guide_a)),
                ("body_b".into(), Json::Str(c.body_b.clone())),
                ("body_b_index".into(), body_index(&c.body_b)),
                ("guide_b".into(), guide(&c.body_b, &c.guide_b)),
                ("mu".into(), Json::Float(sc.contact_mu(c))),
                ("mu_given".into(), Json::Bool(c.mu.is_some())),
            ];
            if display {
                o.push(("color".into(), display_colour(c.looks.color.as_deref())));
            }
            Json::Object(o)
        })
        .collect();
    let held: usize = items.iter().map(values).sum();
    if held > cap {
        return Err(TooManyItems {
            items: items.len(),
            values: held,
            cap,
        });
    }
    Ok(vec![("contacts".to_string(), Json::Array(items))])
}

/// The most a drawn law's profile turns a hinge coordinate between two of
/// its points (rung Z.6): a degree, `PI / 180` rad, so a cam's polar plot
/// over a turn is 360 chords and reads round at any zoom the app offers.
pub const LAW_DRAW_TURN: f64 = std::f64::consts::PI / 180.0;

/// The fewest chords a spline table's piece is drawn with (rung Z.6): the
/// spline bends inside a piece (its overshoot, Z.5's WARN, is there), so a
/// piece is never drawn as its two rows' chord alone.
pub const LAW_SPLINE_CHORDS: usize = 8;

/// The values one point of a drawn profile takes (x, y, z).
const POINT_VALUES: usize = 3;

/// Whether a body's joint coordinate is an angle (a `hinge` or a `driven`
/// hinge): the one the drawing's step is bounded on.
fn angular(sc: &Scene, name: &str) -> bool {
    sc.body(name).is_some_and(|b| {
        matches!(
            b.kind,
            involve_scene::Kind::Hinge | involve_scene::Kind::Driven
        )
    })
}

/// The chords piece by piece a law's profile is drawn with (rung Z.6): each
/// piece split so no chord turns a hinge coordinate (a's, or b's through
/// the table) by more than [`LAW_DRAW_TURN`], a spline's into at least
/// [`LAW_SPLINE_CHORDS`]; known from the table alone, so the answer's size
/// is reckoned before any pose is laid.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a chord count from ceil of a finite, non-negative ratio; `as` saturates, and the \
              count is held to the cap before anything is laid"
)]
fn law_chords(sc: &Scene, l: &involve_scene::tendons::TendonLaw) -> Vec<usize> {
    let (ra, rb) = (angular(sc, &l.body_a), angular(sc, &l.body_b));
    let least = if l.interp == involve_scene::tendons::LawInterp::Spline {
        LAW_SPLINE_CHORDS
    } else {
        1
    };
    l.profile
        .windows(2)
        .map(|w| {
            let da = if ra { (w[1][0] - w[0][0]).abs() } else { 0.0 };
            let db = if rb { (w[1][1] - w[0][1]).abs() } else { 0.0 };
            ((da.max(db) / LAW_DRAW_TURN).ceil() as usize).max(least)
        })
        .collect()
}

/// A law's profile as drawn (rung Z.6, `.external` Z.0's derivation,
/// section 4.4): the locus of `body_b`'s `point` (its origin where the
/// scene gives none) in `body_a`'s frame as `q_a` runs over the table's
/// rows with `q_b = f(q_a)` (the solver's own table, [`involve_tendon::law::Law::at`]),
/// every other coordinate held where a run starts; each piece split into
/// `chords` (the last row closing the polyline).  `None` where the law is
/// not the model's (the model refused the scene, or holds no law of that
/// name at that place).
fn law_profile(
    md: &involve_tendon::Model,
    k: usize,
    l: &involve_scene::tendons::TendonLaw,
    chords: &[usize],
) -> Option<Json> {
    use involve_geom::num::{matvec, sub, transpose};
    let law = md.laws.get(k).filter(|m| m.name == l.name)?;
    let point = l.point.unwrap_or(AXIS_POINT);
    let (ba, bb) = law.bodies;
    let mut q = q0(md);
    let mut pts = Vec::with_capacity(chords.iter().sum::<usize>() + 1);
    let mut lay = |x: f64| -> Option<()> {
        *q.get_mut(law.a)? = x;
        *q.get_mut(law.b)? = law.at(x, 0.0).at.f;
        let joints = md.tree.at(&q);
        let (pa, pb) = (joints.poses.get(ba)?, joints.poses.get(bb)?);
        let p = pb.point(point);
        pts.push(vec3(matvec(&transpose(&pa.r), sub(p, pa.p))));
        Some(())
    };
    for (w, &n) in law.x.windows(2).zip(chords) {
        for j in 0..n {
            #[expect(
                clippy::cast_precision_loss,
                reason = "a chord's index and count, far under 2^52"
            )]
            let s = j as f64 / n as f64;
            lay(w[0] + (w[1] - w[0]) * s)?;
        }
    }
    lay(*law.x.last()?)?;
    Some(Json::Array(pts))
}

/// `/api/nodes`' `laws` (rung Z.6, 1.16.0, goal-v1.16.0's item 5, its
/// server half; `ui/PROTOCOL.md` has the fields): every law of the scene's
/// `tendons.laws` in its order (`[]` for a scene with none, as `springs`
/// answers), each with its `name`, `body_a` and `body_b` by name and index,
/// `body_a`'s joint `axis` (unit) and a point of it (`axis_point`, the
/// body's origin) in `body_a`'s own frame, its `sense` and `interp` as the
/// format's words, its `period` (null for none), the follower's `point` on
/// `body_b` in its frame as the scene gives it (null for none), its `mu` as
/// the run reads it ([`Scene::law_mu`]) and its `profile` as drawn
/// (`law_profile`: points in `body_a`'s frame, so the body's pose turns
/// and carries it; null where the tendon model refuses the scene).  What the
/// app draws a cam's polar plot or a ratchet's sawtooth from, with the
/// follower's point on it, and names a law with.
///
/// # Errors
///
/// The answer would hold more than `cap` values (its leaves, counted with
/// every profile laid, its points reckoned from the tables before any is):
/// a table has at most `LAW_ROWS` rows but spans up to the format's bounds,
/// so a hinge's profile at a degree a chord is bounded only here, and a
/// scene file's size is not bounded either.
pub fn laws_json(sc: &Scene, cap: usize) -> Result<Vec<(String, Json)>, TooManyItems> {
    let list = sc.tendons.as_ref().map_or(&[][..], |t| t.laws.as_slice());
    let body_index = |name: &str| {
        sc.bodies
            .iter()
            .position(|b| b.name == name)
            .map_or(Json::Null, |i| Json::Int(i64::try_from(i).unwrap_or(-1)))
    };
    let num = |v: Option<f64>| v.map_or(Json::Null, Json::Float);
    let chords: Vec<Vec<usize>> = list.iter().map(|l| law_chords(sc, l)).collect();
    let fields = |l: &involve_scene::tendons::TendonLaw| {
        vec![
            ("name".to_string(), Json::Str(l.name.clone())),
            ("body_a".into(), Json::Str(l.body_a.clone())),
            ("body_a_index".into(), body_index(&l.body_a)),
            ("body_b".into(), Json::Str(l.body_b.clone())),
            ("body_b_index".into(), body_index(&l.body_b)),
            (
                "axis".into(),
                vec3(sc.body(&l.body_a).map_or([0.0; 3], own_axis)),
            ),
            ("axis_point".into(), vec3(AXIS_POINT)),
            ("sense".into(), Json::Str(l.sense.word().into())),
            ("interp".into(), Json::Str(l.interp.word().into())),
            ("period".into(), num(l.period)),
            ("point".into(), opt3(l.point)),
            ("mu".into(), Json::Float(sc.law_mu(l))),
        ]
    };
    // the answer's size, every profile counted laid: its fields' leaves and
    // three a point, before any pose is computed
    let held = list.iter().zip(&chords).fold(0usize, |n, (l, c)| {
        let points = c.iter().fold(1usize, |p, &k| p.saturating_add(k));
        n.saturating_add(values(&Json::Object(fields(l))))
            .saturating_add(points.saturating_mul(POINT_VALUES))
    });
    if held > cap {
        return Err(TooManyItems {
            items: list.len(),
            values: held,
            cap,
        });
    }
    let md = if list.is_empty() {
        None
    } else {
        involve_tendon::Model::new(sc, None).ok()
    };
    let items = list
        .iter()
        .zip(&chords)
        .enumerate()
        .map(|(k, (l, c))| {
            let mut o = fields(l);
            let profile = md.as_ref().and_then(|md| law_profile(md, k, l, c));
            o.push(("profile".into(), profile.unwrap_or(Json::Null)));
            Json::Object(o)
        })
        .collect();
    Ok(vec![("laws".to_string(), Json::Array(items))])
}

/// Each force law's colour (rung AD.6, 1.20.0, `/api/nodes?forces=1&looks=1`),
/// by its kind, in `involve_scene::tendons::FORCE_KINDS`' order: the scene
/// format gives a force law no `color` (its fields are the law's alone), so
/// the server sets one a kind here, the one place, as [`crate::app::KIND_COLOURS`]
/// sets the bodies' kinds' and the app reads them from the answer.  A
/// magnet red (a pull), a damper violet, a bumper a rubber's brown; each
/// apart from the kinds' body colours and readable on both themes.
pub const FORCE_COLOURS: [(&str, &str); 3] = [
    ("magnet", "#d0453a"),
    ("damper", "#8a6fc8"),
    ("bumper", "#a8643a"),
];

/// Each bumper's free length at the lay (m), a value a force law in
/// `tendons.forces` order (`None` for a magnet and a damper, which have no
/// length of their own): the solver's own (`Solver::new` lays each bumper's
/// `l0` from its `preload` or its `rest_length`, refusing one laid
/// compressed without a preload), or `None` throughout where the tendon
/// model refuses the scene or its lay fails (rung AD.6, the pass line's
/// "null where the model refuses the scene": a bumper the lay refuses is
/// most often refused for its rest length, so the scene's number is not a
/// length at the lay).  The lay is paid only for a scene with a bumper.
fn force_rest_lengths(
    sc: &Scene,
    list: &[involve_scene::tendons::TendonForce],
) -> Vec<Option<f64>> {
    use involve_scene::tendons::ForceLaw;
    use involve_tendon::model::PairLaw;
    let none = vec![None; list.len()];
    if !list
        .iter()
        .any(|f| matches!(f.law, ForceLaw::Bumper { .. }))
    {
        return none;
    }
    let Some(sol) = involve_tendon::Model::new(sc, None)
        .ok()
        .and_then(|md| involve_tendon::Solver::new(md).ok())
    else {
        return none;
    };
    let forces = &sol.model.forces;
    if forces.len() != list.len() || forces.iter().zip(list).any(|(m, f)| m.name != f.name) {
        return none;
    }
    forces
        .iter()
        .map(|m| match m.law {
            PairLaw::Bumper { l0, .. } => Some(l0),
            _ => None,
        })
        .collect()
}

/// `/api/nodes`' `forces` (rung AD.6, 1.20.0, goal-v1.20.0's item 5, its
/// server half; `ui/PROTOCOL.md` has the fields): every force law of the
/// scene's `tendons.forces` in its order (`[]` for a scene with none, as
/// `springs` answers), each with its `name`, its `kind` (one of
/// `involve_scene::tendons::FORCE_KINDS`), its two ends as the scene writes
/// them (`body_a`, `body_a_index`, `point_a`, `body_b`, `body_b_index`,
/// `point_b`; `body_b` null: the world, its point then the world's), and its
/// kind's own fields under the scene format's names: a magnet's `F0`, `g0`
/// and `table` (the closed form's two numbers with `table` null, or `F0`
/// and `g0` null and `table` its `[gap, force]` rows), a damper's
/// `damping`, a bumper's `stiffness`, `damping` and `rest_length`, its free
/// length at the lay (`force_rest_lengths`: the solver's, null where the
/// model refuses the scene).  `looks` (`&looks=1`) adds, last, its `color`
/// ([`FORCE_COLOURS`], its kind's).  What the app draws a magnet's two
/// faces, a damper's dashpot and a bumper's pad from, between the two
/// points, and names each with.
///
/// # Errors
///
/// The answer would hold more than `cap` values (its leaves, counted on the
/// answer as built, before the lay, which a refused answer never pays): a
/// magnet's table is the one part not of a fixed size, and a loose scene
/// file's size is not bounded.
pub fn forces_json(
    sc: &Scene,
    cap: usize,
    looks: bool,
) -> Result<Vec<(String, Json)>, TooManyItems> {
    forces_json_with(sc, cap, looks, false)
}

/// [`forces_json`], with `display` (rung AH.4, 1.23.0,
/// `/api/nodes?forces=1&display=1`) each force law's glyph's `size` and
/// the scene's own colour as `scene_color` (rung AH.3), each null where the
/// scene gives none, after its other fields (after `looks`' `color` when
/// both are asked), counted in the same cap.  Named apart from `color`,
/// which `looks=1` already gives a force law: its kind's palette colour
/// ([`FORCE_COLOURS`]), which stays.
///
/// # Errors
///
/// As [`forces_json`]'s, the display fields counted.
pub fn forces_json_with(
    sc: &Scene,
    cap: usize,
    looks: bool,
    display: bool,
) -> Result<Vec<(String, Json)>, TooManyItems> {
    use involve_scene::tendons::{ForceLaw, MagnetLaw};
    let list = sc.tendons.as_ref().map_or(&[][..], |t| t.forces.as_slice());
    let body_index = |name: &str| {
        sc.bodies
            .iter()
            .position(|b| b.name == name)
            .map_or(Json::Null, |i| Json::Int(i64::try_from(i).unwrap_or(-1)))
    };
    let colour = |kind: &str| {
        FORCE_COLOURS
            .iter()
            .find(|(k, _)| *k == kind)
            .map_or(Json::Null, |(_, c)| Json::Str((*c).to_string()))
    };
    // each law with a bumper's rest length left null until the count is known
    let mut items: Vec<Vec<(String, Json)>> = list
        .iter()
        .map(|f| {
            let mut o = vec![
                ("name".to_string(), Json::Str(f.name.clone())),
                ("kind".into(), Json::Str(f.law.kind().into())),
                ("body_a".into(), Json::Str(f.body_a.clone())),
                ("body_a_index".into(), body_index(&f.body_a)),
                ("point_a".into(), vec3(f.point_a)),
                (
                    "body_b".into(),
                    f.body_b.clone().map_or(Json::Null, Json::Str),
                ),
                (
                    "body_b_index".into(),
                    f.body_b.as_deref().map_or(Json::Null, body_index),
                ),
                ("point_b".into(), vec3(f.point_b)),
            ];
            match &f.law {
                ForceLaw::Magnet(MagnetLaw::Closed { f0, g0 }) => o.extend([
                    ("F0".into(), Json::Float(*f0)),
                    ("g0".into(), Json::Float(*g0)),
                    ("table".into(), Json::Null),
                ]),
                ForceLaw::Magnet(MagnetLaw::Table(rows)) => o.extend([
                    ("F0".into(), Json::Null),
                    ("g0".into(), Json::Null),
                    (
                        "table".into(),
                        Json::Array(
                            rows.iter()
                                .map(|r| Json::Array(r.iter().map(|&x| Json::Float(x)).collect()))
                                .collect(),
                        ),
                    ),
                ]),
                ForceLaw::Damper { damping } => o.push(("damping".into(), Json::Float(*damping))),
                ForceLaw::Bumper {
                    stiffness, damping, ..
                } => o.extend([
                    ("stiffness".into(), Json::Float(*stiffness)),
                    ("damping".into(), Json::Float(*damping)),
                    ("rest_length".into(), Json::Null),
                ]),
            }
            if looks {
                o.push(("color".into(), colour(f.law.kind())));
            }
            if display {
                o.push(("size".into(), display_num(f.looks.size)));
                o.push((
                    "scene_color".into(),
                    display_colour(f.looks.color.as_deref()),
                ));
            }
            o
        })
        .collect();
    let held: usize = items
        .iter()
        .flat_map(|o| o.iter().map(|(_, v)| values(v)))
        .sum();
    if held > cap {
        return Err(TooManyItems {
            items: items.len(),
            values: held,
            cap,
        });
    }
    for (o, l0) in items.iter_mut().zip(force_rest_lengths(sc, list)) {
        if let Some(l0) = l0 {
            for (k, v) in o.iter_mut() {
                if k == "rest_length" {
                    *v = Json::Float(l0);
                }
            }
        }
    }
    Ok(vec![(
        "forces".to_string(),
        Json::Array(items.into_iter().map(Json::Object).collect()),
    )])
}

/// `/api/nodes`' `stops` (rung AH.1, 1.23.0, goal-v1.23.0's item 1, its
/// server half; `ui/PROTOCOL.md` has the fields): the field to add,
/// `stops`, every stop of `scenario.stops` in the scene's order (an empty
/// list for a scene with none, as `contacts` answers), each with its
/// `name` as the run names it (`A.fa|B.fb`: tendon.npz's `meta.stops` and
/// `/api/turns?joints=1`'s `joints.stops`, which carry its force), `body_a`
/// by name and `body_a_index`, `face_a` as data (the contact's guide data,
/// in `body_a`'s frame: an annulus's `point`, `normal`, `ref`,
/// `radius_in`, `radius_out` (the reader's `HUGE`, 1e30, when unbounded)
/// and span, or a rectangle's `point`, `normal`, `u` and spans), then
/// `body_b`, `body_b_index` and `face_b`.  Each face is the first face
/// guide of its name on its body, the one the solver takes
/// (`involve_tendon::Model::new`'s stops); a body the scene does not have
/// answers a null index, and a face it has no face guide of a null face
/// (the validator refuses both, by name; the viewer not trusting it).
/// What the app draws each face's block behind it from, placed by its
/// body's pose (rung AH.1: before it a stop had no drawing).
///
/// # Errors
///
/// The answer would hold more than `cap` values (its leaves, counted on the
/// answer as built): the format bounds no count of stops and a scene
/// file's size is not bounded, so the answer is, as every other of this
/// endpoint.
pub fn stops_json(sc: &Scene, cap: usize) -> Result<Vec<(String, Json)>, TooManyItems> {
    stops_json_with(sc, cap, false)
}

/// [`stops_json`], with `display` (rung AH.4, 1.23.0,
/// `/api/nodes?stops=1&display=1`) each stop's drawn block's `depth` behind
/// its face and its `color` (rung AH.3), each null where the scene gives
/// none, after its other fields, counted in the same cap.
///
/// # Errors
///
/// As [`stops_json`]'s, the display fields counted.
pub fn stops_json_with(
    sc: &Scene,
    cap: usize,
    display: bool,
) -> Result<Vec<(String, Json)>, TooManyItems> {
    let body_index = |name: &str| {
        sc.bodies
            .iter()
            .position(|b| b.name == name)
            .map_or(Json::Null, |i| Json::Int(i64::try_from(i).unwrap_or(-1)))
    };
    // the first face guide of that name on that body, as the solver takes it
    let face = |body: &str, name: &str| {
        sc.body(body)
            .and_then(|b| {
                b.guides
                    .iter()
                    .find(|g| g.name.as_deref() == Some(name) && g.is_face())
            })
            .map_or(Json::Null, guide_json)
    };
    let items: Vec<Json> = sc
        .scenario
        .stops
        .iter()
        .map(|s| {
            let mut o: Vec<(String, Json)> = vec![
                (
                    "name".into(),
                    Json::Str(format!(
                        "{}.{}|{}.{}",
                        s.body_a, s.face_a, s.body_b, s.face_b
                    )),
                ),
                ("body_a".into(), Json::Str(s.body_a.clone())),
                ("body_a_index".into(), body_index(&s.body_a)),
                ("face_a".into(), face(&s.body_a, &s.face_a)),
                ("body_b".into(), Json::Str(s.body_b.clone())),
                ("body_b_index".into(), body_index(&s.body_b)),
                ("face_b".into(), face(&s.body_b, &s.face_b)),
            ];
            if display {
                o.push(("depth".into(), display_num(s.looks.depth)));
                o.push(("color".into(), display_colour(s.looks.color.as_deref())));
            }
            Json::Object(o)
        })
        .collect();
    let held: usize = items.iter().map(values).sum();
    if held > cap {
        return Err(TooManyItems {
            items: items.len(),
            values: held,
            cap,
        });
    }
    Ok(vec![("stops".to_string(), Json::Array(items))])
}

/// `/api/nodes`' `loads` (rung AN.11, 2.0.0's item 4, `&loads=1`;
/// `ui/PROTOCOL.md` has the fields): each of the scene's loads in its order,
/// what the app draws its arrow from.  `name` is `load <k>` by its place
/// (1 first: the scene names no load), `body` by name and `body_index`
/// (null for a body the scene does not have: the validator refuses it, the
/// viewer not trusting it), `point` in the body's frame, the scene's or,
/// left out, the body's centre of mass as the solver takes it (its `com`,
/// else its frame's origin: `involve_tendon`'s model), `at_com` true for
/// the latter, and `force` the table as the scene gives it, `[t, fx, fy,
/// fz]` rows (N, world).  With `display` (`&display=1`) its `color` after
/// them, null where the scene gives none.
///
/// # Errors
///
/// The answer would hold more than `cap` values (its leaves, counted on the
/// answer as built): the format bounds no count of loads nor of a table's
/// rows, and a scene file's size is not bounded, so the answer is, as every
/// other of this endpoint.
pub fn loads_json_with(
    sc: &Scene,
    cap: usize,
    display: bool,
) -> Result<Vec<(String, Json)>, TooManyItems> {
    let floats = |v: &[f64]| Json::Array(v.iter().map(|&x| Json::Float(x)).collect());
    let items: Vec<Json> = sc
        .scenario
        .loads
        .iter()
        .enumerate()
        .map(|(k, l)| {
            let index = sc.bodies.iter().position(|b| b.name == l.body);
            let com = index.and_then(|i| sc.bodies[i].com).unwrap_or([0.0; 3]);
            let mut o: Vec<(String, Json)> = vec![
                ("name".into(), Json::Str(format!("load {}", k + 1))),
                ("body".into(), Json::Str(l.body.clone())),
                (
                    "body_index".into(),
                    index.map_or(Json::Null, |i| Json::Int(i64::try_from(i).unwrap_or(-1))),
                ),
                ("point".into(), floats(&l.point.unwrap_or(com))),
                ("at_com".into(), Json::Bool(l.point.is_none())),
                (
                    "force".into(),
                    Json::Array(l.force.iter().map(|r| floats(r)).collect()),
                ),
            ];
            if display {
                o.push(("color".into(), display_colour(l.looks.color.as_deref())));
            }
            Json::Object(o)
        })
        .collect();
    let held: usize = items.iter().map(values).sum();
    if held > cap {
        return Err(TooManyItems {
            items: items.len(),
            values: held,
            cap,
        });
    }
    Ok(vec![("loads".to_string(), Json::Array(items))])
}

/// `/api/nodes`' `draw` (rung AN.8, 2.0.0's item 4, `&draw=1`): what each
/// entry of every kind the answer `j` holds says of its own `draw`, as its
/// last field: `true` or `false` as the scene gives it, null where it gives
/// none (the app's default for the kind then holds, `docs/viewer.md`, "What
/// the scene controls").  A cord's (`cables[]`), a `wrap` or a `drum` node's
/// (`cables[].nodes[]`, the other nodes draw no sheave or barrel and take
/// none), a spring's, a joint spring's, a screw's (its `joints[]` entry's), a
/// coupling's, a pin's, a slot's, a law's, a force law's, a stop's, a
/// contact's and a load's (rung AN.11).  A twisted segment (`twists`) draws with its cord and takes
/// none.  Each entry is matched to the scene's element by its `name` (a
/// screw's is its body's), a cord, a stop and a load by their place: every builder
/// above answers in the scene's order.  Without it the answer is what it was.
///
/// # Errors
///
/// A kind's list would hold more than `cap` values with the field added
/// (counted on the answer as built, as each list's own cap): the error's
/// `items` is the list's entries.
pub fn with_draws(j: &mut Json, sc: &Scene, cap: usize) -> Result<(), (String, TooManyItems)> {
    let Json::Object(fields) = j else {
        return Ok(());
    };
    // a scene with no element in the tendons model still has its stops and contacts
    let td = sc.tendons.as_ref();
    for (key, v) in fields.iter_mut() {
        let Json::Array(items) = v else {
            continue;
        };
        for (i, item) in items.iter_mut().enumerate() {
            let Json::Object(o) = item else {
                continue;
            };
            let name = o
                .iter()
                .find(|(k, _)| k == "name")
                .and_then(|(_, n)| n.as_str())
                .unwrap_or("")
                .to_string();
            let draw = match key.as_str() {
                "cables" => {
                    let c = td.and_then(|t| t.cables.get(i));
                    if let Some(c) = c
                        && let Some((_, Json::Array(nodes))) =
                            o.iter_mut().find(|(k, _)| k == "nodes")
                    {
                        for (n, node) in nodes.iter_mut().zip(&c.nodes) {
                            if let Json::Object(no) = n
                                && no.iter().any(|(k, t)| {
                                    k == "type" && matches!(t.as_str(), Some("wrap" | "drum"))
                                })
                            {
                                no.push(("draw".into(), opt_bool(node.looks.draw)));
                            }
                        }
                    }
                    c.and_then(|c| c.looks.draw)
                }
                "springs" => td
                    .and_then(|t| t.springs.iter().find(|s| s.name == name))
                    .and_then(|s| s.draw),
                "joint_springs" => td
                    .and_then(|t| t.joint_springs.iter().find(|s| s.name == name))
                    .and_then(|s| s.draw),
                "screws" => td
                    .and_then(|t| t.joints.iter().find(|x| x.body == name))
                    .and_then(|x| x.looks.draw),
                "couplings" => td
                    .and_then(|t| t.couplings.iter().find(|x| x.name == name))
                    .and_then(|x| x.looks.draw),
                "pins" => td
                    .and_then(|t| t.pins.iter().find(|x| x.name == name))
                    .and_then(|x| x.looks.draw),
                "slots" => td
                    .and_then(|t| t.slots.iter().find(|x| x.name == name))
                    .and_then(|x| x.looks.draw),
                "laws" => td.and_then(|t| {
                    let k = t.laws.iter().position(|x| x.name == name)?;
                    t.law_looks.get(k).and_then(|l| l.draw)
                }),
                "forces" => td
                    .and_then(|t| t.forces.iter().find(|x| x.name == name))
                    .and_then(|x| x.looks.draw),
                "stops" => sc.scenario.stops.get(i).and_then(|x| x.looks.draw),
                "contacts" => sc
                    .scenario
                    .contacts
                    .iter()
                    .find(|x| x.name == name)
                    .and_then(|x| x.looks.draw),
                // rung AN.11: a load by its place, as a stop (the scene names none)
                "loads" => sc.scenario.loads.get(i).and_then(|x| x.looks.draw),
                // `twists`: a twisted segment draws with its cord
                _ => break,
            };
            o.push(("draw".into(), opt_bool(draw)));
        }
    }
    capped(fields, cap)
}

/// Each list of the answer within `cap` values, or the first past it with
/// its key.
fn capped(fields: &[(String, Json)], cap: usize) -> Result<(), (String, TooManyItems)> {
    for (key, v) in fields {
        if let Json::Array(items) = v {
            let held = values(v);
            if held > cap {
                return Err((
                    key.clone(),
                    TooManyItems {
                        items: items.len(),
                        values: held,
                        cap,
                    },
                ));
            }
        }
    }
    Ok(())
}

/// `/api/nodes`' `form` (rung AN.9, 2.0.0's item 4, `&form=1`): each spring's
/// and each joint spring's drawn form, as its last fields (after `draw` when
/// both are asked): `form` (`"helical"`, `"spiral"`, `"leaf"` or `"strut"`),
/// `length`, `width` and `rod` (m), each null where the scene gives none (the
/// app's rule then draws it: a helical coil, or a damper on a joint spring of
/// stiffness 0).  Each entry is matched to the scene's spring by its `name`.
/// Every other list of the answer is what it was.
///
/// # Errors
///
/// The springs' or the joint springs' list would hold more than `cap` values
/// with the fields added: the error's key is the list's.
pub fn with_forms(j: &mut Json, sc: &Scene, cap: usize) -> Result<(), (String, TooManyItems)> {
    let Json::Object(fields) = j else {
        return Ok(());
    };
    let Some(td) = sc.tendons.as_ref() else {
        return Ok(());
    };
    let num = |v: Option<f64>| v.map_or(Json::Null, Json::Float);
    for (key, v) in fields.iter_mut() {
        let Json::Array(items) = v else {
            continue;
        };
        for item in items.iter_mut() {
            let Json::Object(o) = item else {
                continue;
            };
            let name = o
                .iter()
                .find(|(k, _)| k == "name")
                .and_then(|(_, n)| n.as_str())
                .unwrap_or("")
                .to_string();
            let shape = match key.as_str() {
                "springs" => td.springs.iter().find(|s| s.name == name).map(|s| &s.shape),
                "joint_springs" => td
                    .joint_springs
                    .iter()
                    .find(|s| s.name == name)
                    .map(|s| &s.shape),
                _ => break,
            };
            let d = involve_scene::tendons::SpringShape::default();
            let x = shape.unwrap_or(&d);
            o.extend([
                (
                    "form".into(),
                    x.form.map_or(Json::Null, |f| Json::Str(f.name().into())),
                ),
                ("length".into(), num(x.length)),
                ("width".into(), num(x.width)),
                ("rod".into(), num(x.rod)),
            ]);
        }
    }
    capped(fields, cap)
}

/// `/api/nodes`' `sizes` (rung AN.10, 2.0.0's item 4, `&sizes=1`): the sizes
/// the scene gives each element the viewer would otherwise size by its rule,
/// as its last fields (after `draw` when both are asked), each null where the
/// scene gives none (the app's rule then sizes it, and its read-out says
/// "the rule's"): a slot's `length` (its drawn line), a contact's and a law's
/// `size` (their marks' diameter), a force law's `length` (a damper's
/// barrel), and a coupling's `kind` (`"gear"`, `"rack"`, `"worm"`, `"bevel"`
/// or `"belt"`), `length` (a rack's line, a worm's cylinder), `z` (its gears'
/// plane along its first hinge's axis) and `point` (a point of that plane in
/// `body_a`'s frame).  Each entry is matched to the scene's element by its
/// `name`.  Every other list of the answer is what it was.
///
/// # Errors
///
/// A list would hold more than `cap` values with the fields added: the
/// error's key is the list's.
pub fn with_sizes(j: &mut Json, sc: &Scene, cap: usize) -> Result<(), (String, TooManyItems)> {
    let Json::Object(fields) = j else {
        return Ok(());
    };
    let td = sc.tendons.as_ref();
    let num = |v: Option<f64>| v.map_or(Json::Null, Json::Float);
    for (key, v) in fields.iter_mut() {
        let Json::Array(items) = v else {
            continue;
        };
        for item in items.iter_mut() {
            let Json::Object(o) = item else {
                continue;
            };
            let name = o
                .iter()
                .find(|(k, _)| k == "name")
                .and_then(|(_, n)| n.as_str())
                .unwrap_or("")
                .to_string();
            let added: Vec<(String, Json)> = match key.as_str() {
                "slots" => {
                    let l = td
                        .and_then(|t| t.slots.iter().find(|x| x.name == name))
                        .and_then(|x| x.looks.length);
                    vec![("length".into(), num(l))]
                }
                "contacts" => {
                    let l = sc
                        .scenario
                        .contacts
                        .iter()
                        .find(|x| x.name == name)
                        .and_then(|x| x.looks.size);
                    vec![("size".into(), num(l))]
                }
                "laws" => {
                    let l = td.and_then(|t| {
                        let k = t.laws.iter().position(|x| x.name == name)?;
                        t.law_looks.get(k).and_then(|l| l.size)
                    });
                    vec![("size".into(), num(l))]
                }
                "forces" => {
                    let l = td
                        .and_then(|t| t.forces.iter().find(|x| x.name == name))
                        .and_then(|x| x.looks.length);
                    vec![("length".into(), num(l))]
                }
                "couplings" => {
                    let c = td.and_then(|t| t.couplings.iter().find(|x| x.name == name));
                    let p = c.map(|c| &c.place);
                    vec![
                        (
                            "kind".into(),
                            p.and_then(|p| p.kind)
                                .map_or(Json::Null, |k| Json::Str(k.name().into())),
                        ),
                        ("length".into(), num(c.and_then(|c| c.looks.length))),
                        ("z".into(), num(p.and_then(|p| p.z))),
                        (
                            "point".into(),
                            p.and_then(|p| p.point).map_or(Json::Null, vec3),
                        ),
                    ]
                }
                // the pins, the springs, the stops and the rest: no size of this rung's
                _ => break,
            };
            o.extend(added);
        }
    }
    capped(fields, cap)
}

/// `true`, `false`, or null for a field the scene leaves out.
fn opt_bool(v: Option<bool>) -> Json {
    v.map_or(Json::Null, Json::Bool)
}
