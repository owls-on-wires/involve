//! The tendon mode's section of a scene (`tendons`, scene version 3, rung
//! T.1; the Python engine's `involve/tendon.py` reads it, `tendon.validate` checks
//! it at load).
//!
//! Each cable is a route of nodes fixed to bodies, every `point`, `axis`
//! and `ref` in its body's own frame: an `end` or a `drum` at each end of
//! the route, `via` and `wrap` nodes between.  A route is geometry: no node
//! says how far anything moves.  The defaults are the ones tendon.py
//! applies when it reads a field (`c.get("damping", 0.0)` ...).  A field
//! the format does not list (`crate::format`'s table for the section) is
//! refused by name, as a body's is (rung M.6: the stranger's walk 1 wrote
//! `slak` for `slack` and `brake_load` for `break_load`, and the cord was
//! laid taut and never judged; Python kept such a key and did not read
//! it, and so did this reader until then).  No scene of the reference
//! set, the tests, the examples or involve-examples carried one when the
//! refusal was added, so no run's bytes moved.
//!
//! What is checked here is what `Scene.load` checks (`tendon.validate`),
//! plus the types and shapes of every field tendon.py reads, so a scene
//! the solver would stop on with a Python `TypeError` is refused at load
//! with the field's name.  The checks that need the solver's model (a
//! `noback` only on a motor-driven hinge, a moving body's mass) stay with
//! the solver, as in Python (`TendonSolver.__init__`; rungs R.3, R.4).

use crate::error::{Path, SceneError};
use crate::format::{FIELDS, name_of, section_of};
use crate::json::Json;
use crate::read::{Obj, color, num, nums, table, unlisted};

/// The node types (`tendon.NODE_TYPES`).
pub const NODE_TYPES: [&str; 4] = ["end", "via", "wrap", "drum"];

/// The `tendons` section.
#[derive(Clone, Debug, PartialEq)]
pub struct Tendons {
    /// The cords, each a route of nodes (at least one).
    pub cables: Vec<TendonCable>,
    /// Joint friction, drag, thrust bearings, no-backs and duty caps.
    pub joints: Vec<TendonJoint>,
    /// The linear springs (rung E.2, 1.6.0): none when the section has no
    /// `springs`.
    pub springs: Vec<TendonSpring>,
    /// The step and its tolerances.
    pub settings: TendonSettings,
}

/// A linear spring with a damper (rung E.2, 1.6.0: the lightsaber's blade
/// carriage needs a return spring, its latch a preloaded one) between a
/// point of `body_a` and a point of `body_b`, or of the world when there is
/// no `body_b`.  Its force along the line between the two points is `P = k
/// (L - L0) + c dL/dt`, positive stretched: it pulls the points together
/// when stretched and pushes them apart when compressed (a cord only
/// pulls).  Its stored energy is `k (L - L0)^2 / 2`.
#[derive(Clone, Debug, PartialEq)]
pub struct TendonSpring {
    /// Its name, unique among the springs.
    pub name: String,
    /// The body at its first end.
    pub body_a: String,
    /// Its first end, in `body_a`'s frame (m).
    pub point_a: [f64; 3],
    /// The body at its second end; `None`: the world.
    pub body_b: Option<String>,
    /// Its second end, in `body_b`'s frame, or the world's without one (m).
    pub point_b: [f64; 3],
    /// Its stiffness k (N/m), > 0.
    pub stiffness: f64,
    /// Its damper's coefficient c (N s/m), >= 0 (default 0).
    pub damping: f64,
    /// How its rest length is given.
    pub lay: SpringLay,
    /// Its travel's shortest length (m), > 0, if the scene gives one (rung
    /// E.3, 1.6.0): a compression spring's solid length.  The model does
    /// not hold the spring to it; the design check refuses a spring laid
    /// or posed shorter, and a run's `spring_travel` event says when it
    /// goes shorter.
    pub min_length: Option<f64>,
    /// Its travel's longest length (m), > 0 and over `min_length`, if the
    /// scene gives one (rung E.3): an extension spring's longest before it
    /// yields.  Judged as `min_length` is.
    pub max_length: Option<f64>,
    /// Its coil's outer diameter (m), > 0, if the scene gives one (rung
    /// F.3, 1.7.0).  The solver does not read it (the stiffness is `k`, not
    /// one computed from the sizes); the viewer draws the coil at it and the
    /// design check judges the wire against it.
    pub diameter: Option<f64>,
    /// Its wire's diameter (m), > 0, if given (rung F.3): the design check's
    /// solid height and bore.  Not read by the solver.
    pub wire_diameter: Option<f64>,
    /// Its active coils, > 0 and possibly a fraction (7.5), if given (rung
    /// F.3): drawn by the viewer, and with the end coils
    /// (`involve_design::springs::END_COILS`) the solid height the design
    /// check judges `min_length` against.  Not read by the solver.
    pub turns: Option<f64>,
    /// The colour the viewer draws it in, `#rrggbb`, if given (rung F.3);
    /// absent, the viewer's spring colour.  Read by nothing else.
    pub color: Option<String>,
}

impl TendonSpring {
    /// Whether a length `len` (m) is beyond the travel ([`beyond_travel`]).
    #[must_use]
    pub fn beyond_travel(&self, len: f64) -> bool {
        beyond_travel(len, (self.min_length, self.max_length))
    }
}

/// Whether a spring's length `len` (m) is beyond its travel `(min_length,
/// max_length)` (rung E.3): under the shortest or over the longest, at
/// either end within; NaN is beyond it.  The one rule the design check and
/// the run's `spring_travel` monitor both judge by.
#[must_use]
#[expect(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "a negated comparison holds NaN beyond the travel too"
)]
pub fn beyond_travel(len: f64, (lo, hi): (Option<f64>, Option<f64>)) -> bool {
    lo.is_some_and(|lo| !(len >= lo)) || hi.is_some_and(|hi| !(len <= hi))
}

/// How a spring's rest length is given: its force at the lay (as a cord's
/// `pretension`), or the length itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SpringLay {
    /// The force at the lay (N, positive stretched; the default 0: laid at
    /// rest): the rest length is the lay's length less it over k.
    Preload(f64),
    /// The rest length (m), > 0.
    RestLength(f64),
}

/// One cord of the tendon mode.
#[derive(Clone, Debug, PartialEq)]
pub struct TendonCable {
    /// The cable's name (Python reads `c["name"]`).
    pub name: String,
    /// Axial stiffness EA (N), > 0.
    pub ea: f64,
    /// The cord's diameter (m), > 0: its radius sets a wrap's and a span's
    /// clearance.
    pub diameter: f64,
    /// The cord's material, for the friction table (default "default").
    pub material: String,
    /// Material damping (s): tension EA (strain + damping x strain rate).
    pub damping: f64,
    /// The tension it is laid at.
    pub pretension: TendonPretension,
    /// Laid slack by this much (m, default 0); not with a pretension.
    pub slack: f64,
    /// The breaking load (N) `cable_overload` judges against, if given.
    pub break_load: Option<f64>,
    /// `break_load` / `safety_factor` is the overload limit (default 1).
    pub safety_factor: f64,
    /// The least bend radius of the cord's centre line (m) the design
    /// check (rung V.7 of 1.0.0) judges its guides against, if given;
    /// absent, the check uses its default (twice the diameter) and only
    /// warns.  The solver does not read it.
    pub min_bend_radius: Option<f64>,
    /// The route, first node to last.
    pub nodes: Vec<Node>,
    /// The colour the viewer can draw it in, `#rrggbb`, if the scene gives
    /// one (rung F.3, 1.7.0); a run's tension stays the viewer's default
    /// colouring.  No solver, check or output reads it.
    pub color: Option<String>,
}

/// A tendon cable's pretension: one tension for every segment, or one a
/// segment (`tendon._lay`: `np.full(K, pre)` or `np.asarray(pre)`).
#[derive(Clone, Debug, PartialEq)]
pub enum TendonPretension {
    /// Every segment laid at this tension (N; 0, the default: at rest).
    Uniform(f64),
    /// Segment k laid at the k-th tension (N), one for each of the route's
    /// nodes - 1 segments.
    PerSegment(Vec<f64>),
}

/// One node of a route.
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    /// The body it is fixed to.
    pub body: String,
    /// The node's point in the body frame: an end's or via's point, a
    /// wrap's or drum's centre on its axis.
    pub point: [f64; 3],
    /// The node's material for the friction table (default: its body's).
    pub material: Option<String>,
    /// What kind of node it is, with its own fields.
    pub kind: NodeKind,
    /// The twist of the segment this node starts (rung J.1, 1.9.0), if the
    /// scene gives one: only on a route's first node, an `end`, of a route
    /// of two `end`s (the reader refuses it anywhere else, by name).
    pub twist: Option<Twist>,
}

/// A twisted segment's surface and lay (rung J.1, 1.9.0): the segment the
/// node starts runs as a helix of `radius` round `axis` through `point`,
/// twisted `turns` at the scene's pose.  The axis, the point and the radius
/// are a `cylinder` guide's in all but name (`bodies[].guides[]`: the same
/// names, the point's default and the `GUIDE` bound; the radius also > 0),
/// so that a later batch can let a twisted segment name a guide; the
/// segment's arithmetic takes them as the surface, not as constants of the
/// segment.  The node's own `point` stays where the fibre is tied.  Rung
/// J.3 gives it its law (`involve_geom::twist`; the tendon model's
/// `SegTwist`), its turns counted from the lay, where it has `turns`.
#[derive(Clone, Debug, PartialEq)]
pub struct Twist {
    /// The twist radius r (m), > 0: the cylinder the fibre lies on.
    pub radius: f64,
    /// The turns n0 laid at the scene's pose, signed and possibly a
    /// fraction (default 0).
    pub turns: f64,
    /// The cylinder's axis in the node's body's frame (not zero; made unit
    /// by what reads it).
    pub axis: [f64; 3],
    /// A point on the axis in the node's body's frame (m; default the
    /// body's origin).
    pub point: [f64; 3],
    /// The largest stretch (length over rest length) the design check
    /// allows (rung J.4), > 1, if given.
    pub max_stretch: Option<f64>,
}

/// A node's kind and its fields.
#[derive(Clone, Debug, PartialEq)]
pub enum NodeKind {
    /// `end`: the knot or ball, fixed to its body.
    End {
        /// A hole's axis, if the end sits in one (read for ends and vias).
        normal: Option<[f64; 3]>,
    },
    /// `via`: a hole or fairlead the cord slides through.
    Via {
        /// The hole's axis, if given: the fold monitor's reference.
        normal: Option<[f64; 3]>,
        /// Whole turns wrapped on it besides the bend (a capstan anchor,
        /// rung T.2; default 0).
        turns: i64,
    },
    /// `wrap`: round a cylinder or rounded edge, turning positively about
    /// `axis` from the route's first node to its last.
    Wrap {
        /// The cylinder's axis.
        axis: [f64; 3],
        /// Where the wrap's angles are measured from, if given.
        reference: Option<[f64; 3]>,
        /// The cord's centre radius (m), > 0.
        radius: f64,
        /// Whole turns besides the arc (default 0).
        turns: i64,
    },
    /// `drum`: a pitched winding paying out r x angle with the pitch (the
    /// route's first or last node).
    Drum {
        /// The drum's axis.
        axis: [f64; 3],
        /// Where `anchor` is measured from, if given.
        reference: Option<[f64; 3]>,
        /// The winding's centre radius (m), > 0.
        radius: f64,
        /// Axial advance a turn (m, default 0).
        pitch: f64,
        /// The anchor's angle (rad, default 0).
        anchor: f64,
        /// The anchor's axial place (m, default 0).
        z: f64,
        /// The angle wound at t = 0, from the anchor to the take-off (rad;
        /// documented as a length until the viewer batch's N.6).
        wound: f64,
    },
}

impl NodeKind {
    /// The node type as the scene names it.
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            NodeKind::End { .. } => "end",
            NodeKind::Via { .. } => "via",
            NodeKind::Wrap { .. } => "wrap",
            NodeKind::Drum { .. } => "drum",
        }
    }
}

/// A joint's friction and drive limits (`tendons.joints`).
#[derive(Clone, Debug, PartialEq)]
pub struct TendonJoint {
    /// The body on the joint.
    pub body: String,
    /// The body it slides on, if any: the friction table's other material
    /// and where the reaction goes back to.
    pub parent: Option<String>,
    /// False switches the joint's friction off (default true).
    pub friction: bool,
    /// The friction coefficient if given (a slide: else the table's; a
    /// hinge: the thrust bearing's, with `radius`).
    pub mu: Option<f64>,
    /// A constant Coulomb drag (N on a slide, N m on a hinge; default 0).
    pub drag: f64,
    /// A hinge thrust bearing's radius (m; default 0).
    pub radius: f64,
    /// The no-back law, if any.
    pub noback: Option<NoBack>,
    /// The duty capped by the joint's angle: rows [angle, cap out, cap in].
    pub duty_cap: Option<Vec<[f64; 3]>>,
}

/// A no-back law on a motor-driven hinge (rung 5.2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NoBack {
    /// `true`: held both ways while the duty is 0.
    Both,
    /// `+1` / `-1`: held while the duty is 0 except turning this way.
    OneWay(i8),
}

/// The step's settings (`tendons.settings`); `None` is the tendon crate's
/// named default (`STEP`, `NEWTON_TOL`, `NEWTON_MAX`).
#[derive(Clone, Debug, PartialEq)]
pub struct TendonSettings {
    /// The step (s).
    pub step: Option<f64>,
    /// The Newton residual a step is accepted at (N or N m).
    pub newton_tol: Option<f64>,
    /// Newton iterations before the step is halved.
    pub newton_max: Option<i64>,
    /// The spans checked against the meshes (default true).
    pub route_check: bool,
    /// The span checks at most this often (s; default 0: every frame).
    pub route_interval: f64,
}

/// Refuses a field of `o` that the format's table does not list for
/// `section` (`tendons.cables[]` ...), naming it and the section's
/// fields: the table is the one `docs/scene-format.md` is written from,
/// so what is refused is what the page does not list.
fn listed(o: &Obj, section: &str, what: &str) -> Result<(), SceneError> {
    let names: Vec<&str> = FIELDS
        .iter()
        .filter(|f| section_of(f.path) == section)
        .map(|f| name_of(f.path))
        .collect();
    unlisted(o.kv, &o.path, &names, what)
}

/// Python's `float(x) > 0` on a field read with a default of 0.
fn positive(o: &Obj, key: &str) -> Result<f64, SceneError> {
    Ok(o.f64_opt(key)?.unwrap_or(0.0))
}

fn turns(o: &Obj) -> Result<i64, SceneError> {
    Ok(o.int_strict("turns")?.unwrap_or(0))
}

/// `float(j.get(key, 0.0) or 0.0)`.
fn or_zero(o: &Obj, key: &str) -> Result<f64, SceneError> {
    match o.get(key) {
        None => Ok(0.0),
        Some(v) if !v.truthy() => Ok(0.0),
        Some(v) => num(v, &o.at(key)),
    }
}

#[expect(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "a negated comparison fails NaN too, as the Python rule (not x > y) does"
)]
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
fn node(
    v: &Json,
    path: Path,
    k: usize,
    last: usize,
    bodies: &[&str],
    cable: &str,
) -> Result<Node, SceneError> {
    let o = Obj::of(v, path, "a node {type, body, point, ...}")?;
    listed(&o, "tendons.cables[].nodes[]", "node")?;
    let t = match o.get("type") {
        Some(Json::Str(t)) if NODE_TYPES.contains(&t.as_str()) => t.as_str(),
        Some(x) => {
            return Err(SceneError::value(
                &o.at("type"),
                x,
                format!("a node type, one of {}", NODE_TYPES.join(", ")),
            ));
        }
        None => {
            return Err(SceneError::missing(
                &o.at("type"),
                format!("a node type, one of {}", NODE_TYPES.join(", ")),
            ));
        }
    };
    let body = match o.get("body") {
        Some(Json::Str(b)) if bodies.contains(&b.as_str()) => b.clone(),
        Some(x) => {
            return Err(SceneError::value(
                &o.at("body"),
                x,
                format!("the name of a body of the scene (cable {cable}, node {k})"),
            ));
        }
        None => {
            return Err(SceneError::missing(
                &o.at("body"),
                "the name of a body of the scene",
            ));
        }
    };
    let end = k == 0 || k == last;
    if end && !matches!(t, "end" | "drum") {
        return Err(SceneError::new(
            &o.at("type"),
            format!("{t:?} at an end of the route"),
            "'end' or 'drum' at a route's end",
        ));
    }
    if !end && !matches!(t, "via" | "wrap") {
        return Err(SceneError::new(
            &o.at("type"),
            format!("{t:?} inside the route"),
            "'via' or 'wrap' inside a route",
        ));
    }
    if matches!(t, "wrap" | "drum") && !(positive(&o, "radius")? > 0.0) {
        return Err(SceneError::new(
            &o.at("radius"),
            o.get("radius").map_or("nothing".to_string(), Json::brief),
            format!("a {t}'s radius > 0"),
        ));
    }
    let point = o.vec3("point")?;
    // n.get("material", b.material): a null would look up the friction table for None, which
    // has no entry, and give mu 0 silently - refused here instead of read as "the body's"
    let material = o.string_strict("material")?;
    let kind = match t {
        "end" => NodeKind::End {
            normal: o.vec3_opt("normal")?,
        },
        "via" => NodeKind::Via {
            normal: o.vec3_opt("normal")?,
            turns: turns(&o)?,
        },
        "wrap" => NodeKind::Wrap {
            axis: o.vec3("axis")?,
            reference: o.vec3_opt("ref")?,
            radius: o.f64("radius")?,
            turns: turns(&o)?,
        },
        _ => NodeKind::Drum {
            axis: o.vec3("axis")?,
            reference: o.vec3_opt("ref")?,
            radius: o.f64("radius")?,
            pitch: o.f64_or("pitch", 0.0)?,
            anchor: o.f64_or("anchor", 0.0)?,
            z: o.f64_or("z", 0.0)?,
            wound: o.f64("wound")?,
        },
    };
    let twist = node_twist(&o, t, k, last)?;
    Ok(Node {
        body,
        point,
        material,
        kind,
        twist,
    })
}

/// A node's `twist` (rung J.1), refused by name unless the node is the
/// route's first and an `end` (the route's two ends are checked by
/// `cable`, once every node is read).
fn node_twist(o: &Obj, t: &str, k: usize, last: usize) -> Result<Option<Twist>, SceneError> {
    match o.strict("twist")? {
        None => Ok(None),
        Some(v) => {
            if k != 0 || t != "end" {
                let place = if k == last {
                    format!("a twist on the route's last node, {t:?}")
                } else {
                    format!("a twist on {t:?}, node {k} of the route")
                };
                return Err(SceneError::new(&o.at("twist"), place, TWIST_PLACE));
            }
            Ok(Some(twist(v, o.at("twist"))?))
        }
    }
}

/// Where a twist may stand (rung J.1, 1.9.0), as a refusal says it: the
/// first release twists a segment between two `end` nodes only (a twisted
/// segment beside a `via`, a `wrap` or a `drum` is the goal's "Out").
const TWIST_PLACE: &str = "a twist on the first node of a route of two 'end' nodes (the \
                           segment between them is the one twisted)";

/// A node's `twist` (rung J.1): its fields listed by the format's table
/// for the section, `radius` and `axis` required (the radius > 0, the axis
/// not zero, as a wrap's radius and a guide's axis are refused), `point`
/// the body's origin and `turns` 0 when left out, `max_stretch` optional;
/// null refused for each as every optional field of the section's is.
/// The bounds are the validator's (`GUIDE` for the cylinder's three, as a
/// guide's; `TWIST_TURNS`, `STRETCH`).
#[expect(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "a negated comparison fails NaN too, as the Python rule (not x > y) does"
)]
fn twist(v: &Json, path: Path) -> Result<Twist, SceneError> {
    let o = Obj::of(v, path, "a twist {radius, axis, turns, point, max_stretch}")?;
    listed(&o, "tendons.cables[].nodes[].twist", "twist")?;
    let radius = o.f64("radius")?;
    if !(radius > 0.0) {
        return Err(SceneError::new(
            &o.at("radius"),
            radius.to_string(),
            "a twist's radius > 0 (m)",
        ));
    }
    let axis = o.vec3("axis")?;
    if !(axis.iter().map(|x| x * x).sum::<f64>() > 0.0) {
        return Err(SceneError::new(
            &o.at("axis"),
            format!("{axis:?}, a zero vector"),
            "a direction (not zero)",
        ));
    }
    Ok(Twist {
        radius,
        turns: o.f64_strict("turns")?.unwrap_or(0.0),
        axis,
        point: o.vec3_strict("point")?.unwrap_or([0.0; 3]),
        max_stretch: o.f64_strict("max_stretch")?,
    })
}

#[expect(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "a negated comparison fails NaN too, as the Python rule (not x > y) does"
)]
fn cable(v: &Json, path: Path, bodies: &[&str]) -> Result<TendonCable, SceneError> {
    let o = Obj::of(v, path, "a tendon cable {name, EA, diameter, nodes, ...}")?;
    listed(&o, "tendons.cables[]", "tendon cable")?;
    let name = o.string("name")?;
    let raw_nodes = o.list("nodes", "nodes")?;
    if raw_nodes.len() < 2 {
        return Err(SceneError::new(
            &o.at("nodes"),
            format!("{} node(s)", raw_nodes.len()),
            "a route of at least two nodes",
        ));
    }
    let last = raw_nodes.len() - 1;
    let first = raw_nodes[0].0.clone();
    let nodes = raw_nodes
        .into_iter()
        .enumerate()
        .map(|(k, (p, n))| node(n, p, k, last, bodies, &name))
        .collect::<Result<Vec<_>, _>>()?;
    // a twist (rung J.1) stands on the first node of a route of two ends: the first node is
    // checked by `node`, the route here
    if nodes[0].twist.is_some() && (nodes.len() != 2 || nodes[last].kind.name() != "end") {
        let kinds: Vec<&str> = nodes.iter().map(|n| n.kind.name()).collect();
        return Err(SceneError::new(
            &first.key("twist"),
            format!(
                "a twist on a route of {} nodes ({})",
                nodes.len(),
                kinds.join(", ")
            ),
            TWIST_PLACE,
        ));
    }
    for key in ["EA", "diameter"] {
        if !(positive(&o, key)? > 0.0) {
            return Err(SceneError::new(
                &o.at(key),
                o.get(key).map_or("nothing".into(), Json::brief),
                format!("{key} > 0"),
            ));
        }
    }
    if o.get("slack").is_some_and(Json::truthy) && o.get("pretension").is_some_and(Json::truthy) {
        return Err(SceneError::new(
            &o.at("slack"),
            "both slack and pretension",
            "laid either at a pretension or slack, not both",
        ));
    }
    let segments = nodes.len() - 1;
    // c.get("pretension", 0.0) or 0.0: a number, or one a segment
    let pretension = match o.get("pretension") {
        None => TendonPretension::Uniform(0.0),
        Some(p) if !p.truthy() => TendonPretension::Uniform(0.0),
        Some(p @ Json::Array(_)) => {
            let t = nums(
                p,
                &o.at("pretension"),
                None,
                "a tension (N), or one for each segment",
            )?;
            if t.len() != segments {
                return Err(SceneError::new(
                    &o.at("pretension"),
                    format!("{} tensions", t.len()),
                    format!("a tension for each of the route's {segments} segments"),
                ));
            }
            TendonPretension::PerSegment(t)
        }
        Some(p) => TendonPretension::Uniform(num(p, &o.at("pretension"))?),
    };
    Ok(TendonCable {
        name,
        ea: o.f64("EA")?,
        diameter: o.f64("diameter")?,
        material: o
            .string_strict("material")?
            .unwrap_or_else(|| "default".into()),
        damping: o.f64_or("damping", 0.0)?,
        pretension,
        slack: or_zero(&o, "slack")?,
        break_load: o.f64_opt("break_load")?,
        safety_factor: o.f64_or("safety_factor", 1.0)?,
        min_bend_radius: o.f64_opt("min_bend_radius")?,
        nodes,
        color: color_strict(&o)?,
    })
}

#[expect(
    clippy::float_cmp,
    reason = "the no-back's direction is exactly 1 or -1, as the format defines it"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "the no-back's direction is exactly 1 or -1 here"
)]
fn joint(v: &Json, path: Path, bodies: &[&str]) -> Result<TendonJoint, SceneError> {
    let o = Obj::of(v, path, "a joint {body, parent, mu, ...}")?;
    listed(&o, "tendons.joints[]", "tendon joint")?;
    let known = |key: &str, x: Option<&Json>| match x {
        Some(Json::Str(b)) if bodies.contains(&b.as_str()) => Ok(b.clone()),
        Some(x) => Err(SceneError::value(
            &o.at(key),
            x,
            "the name of a body of the scene",
        )),
        None => Err(SceneError::missing(
            &o.at(key),
            "the name of a body of the scene",
        )),
    };
    let body = known("body", o.get("body"))?;
    let parent = match o.get("parent") {
        None | Some(Json::Null) => None,
        x => Some(known("parent", x)?),
    };
    let noback = match o.get("noback") {
        None | Some(Json::Null | Json::Bool(false)) => None,
        Some(Json::Bool(true)) => Some(NoBack::Both),
        Some(x) => match x.as_f64() {
            Some(w) if w == 1.0 || w == -1.0 => Some(NoBack::OneWay(w as i8)),
            _ => {
                return Err(SceneError::value(
                    &o.at("noback"),
                    x,
                    "true (held both ways) or +1 / -1 (the way it lets turn)",
                ));
            }
        },
    };
    let duty_cap = match o.some("duty_cap") {
        None => None,
        Some(t) => {
            let what = "[[angle, cap out, cap in], ...], angles increasing, caps >= 0";
            let rows = table(t, &o.at("duty_cap"), 3, what)?;
            let ok = rows.windows(2).all(|w| w[1][0] - w[0][0] > 0.0)
                && rows.iter().all(|r| r[1] >= 0.0 && r[2] >= 0.0);
            if !ok {
                return Err(SceneError::value(&o.at("duty_cap"), t, what));
            }
            Some(rows.into_iter().map(|r| [r[0], r[1], r[2]]).collect())
        }
    };
    let drag = or_zero(&o, "drag")?;
    if drag < 0.0 {
        return Err(SceneError::new(
            &o.at("drag"),
            drag.to_string(),
            "a drag >= 0",
        ));
    }
    Ok(TendonJoint {
        body,
        parent,
        friction: o.get("friction").is_none_or(Json::truthy),
        // a slide reads float(j["mu"]) whenever the key is there, so null is refused
        mu: o.f64_strict("mu")?,
        drag,
        radius: or_zero(&o, "radius")?,
        noback,
        duty_cap,
    })
}

/// A spring (rung E.2): its fields' types, its bodies the scene's, its
/// stiffness positive, its damping not negative, its rest length positive,
/// and a preload or a rest length, not both.
#[expect(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "a negated comparison fails NaN too"
)]
fn spring(v: &Json, path: Path, bodies: &[&str]) -> Result<TendonSpring, SceneError> {
    let o = Obj::of(
        v,
        path,
        "a spring {name, body_a, point_a, point_b, stiffness, ...}",
    )?;
    listed(&o, "tendons.springs[]", "spring")?;
    let known = |key: &str, x: Option<&Json>| match x {
        Some(Json::Str(b)) if bodies.contains(&b.as_str()) => Ok(b.clone()),
        Some(x) => Err(SceneError::value(
            &o.at(key),
            x,
            "the name of a body of the scene",
        )),
        None => Err(SceneError::missing(
            &o.at(key),
            "the name of a body of the scene",
        )),
    };
    let name = o.string("name")?;
    let body_a = known("body_a", o.get("body_a"))?;
    let body_b = match o.get("body_b") {
        None | Some(Json::Null) => None,
        x => Some(known("body_b", x)?),
    };
    let point_a = o.vec3("point_a")?;
    let point_b = o.vec3("point_b")?;
    let stiffness = o.f64("stiffness")?;
    if !(stiffness > 0.0) {
        return Err(SceneError::new(
            &o.at("stiffness"),
            stiffness.to_string(),
            "a stiffness > 0 (N/m)",
        ));
    }
    let damping = o.f64_or("damping", 0.0)?;
    if !(damping >= 0.0) {
        return Err(SceneError::new(
            &o.at("damping"),
            damping.to_string(),
            "a damping coefficient >= 0 (N s/m)",
        ));
    }
    let preload = o.f64_strict("preload")?;
    let rest = o.f64_strict("rest_length")?;
    let lay = match (preload, rest) {
        (Some(_), Some(_)) => {
            return Err(SceneError::new(
                &o.at("rest_length"),
                "both preload and rest_length",
                "laid either at a preload or at a rest length, not both",
            ));
        }
        (_, Some(l)) if !(l > 0.0) => {
            return Err(SceneError::new(
                &o.at("rest_length"),
                l.to_string(),
                "a rest length > 0 (m)",
            ));
        }
        (_, Some(l)) => SpringLay::RestLength(l),
        (p, None) => SpringLay::Preload(p.unwrap_or(0.0)),
    };
    // its travel (rung E.3): each end > 0 (min_length under max_length is the validator's rule,
    // after both are in their bounds)
    let min_length = above_zero(&o, "min_length", "a length > 0 (m)")?;
    let max_length = above_zero(&o, "max_length", "a length > 0 (m)")?;
    // its sizes (rung F.3, 1.7.0): each > 0, bounded by the validator
    let diameter = above_zero(&o, "diameter", "a coil's outer diameter > 0 (m)")?;
    let wire_diameter = above_zero(&o, "wire_diameter", "a wire diameter > 0 (m)")?;
    let turns = above_zero(
        &o,
        "turns",
        "active coils > 0 (a count, which may be a fraction)",
    )?;
    Ok(TendonSpring {
        name,
        body_a,
        point_a,
        body_b,
        point_b,
        stiffness,
        damping,
        lay,
        min_length,
        max_length,
        diameter,
        wire_diameter,
        turns,
        color: color_strict(&o)?,
    })
}

/// An optional number of a spring that must be > 0 (its travel's ends,
/// rung E.3; its sizes, rung F.3): absent `None`, null refused
/// ([`Obj::strict`]), not > 0 (NaN included) refused saying `what`.
#[expect(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "a negated comparison fails NaN too"
)]
fn above_zero(o: &Obj, key: &str, what: &str) -> Result<Option<f64>, SceneError> {
    match o.f64_strict(key)? {
        Some(x) if !(x > 0.0) => Err(SceneError::new(&o.at(key), x.to_string(), what)),
        x => Ok(x),
    }
}

/// A tendon cable's or a spring's `color` (rung F.3, 1.7.0): absent
/// `None`, null refused as every optional field of the section's is
/// ([`Obj::strict`]), else a colour [`crate::is_color`] takes.
fn color_strict(o: &Obj) -> Result<Option<String>, SceneError> {
    o.strict("color")?
        .map(|v| color(v, &o.at("color")))
        .transpose()
}

/// Reads and checks the `tendons` section at `path` against the scene's
/// body names (`tendon.validate`, and the types of every field tendon.py
/// reads).
///
/// # Errors
///
/// A field missing, of the wrong type or out of range, or a body name the scene does not have; the
/// error names its path.
pub fn parse_tendons(v: &Json, path: &Path, bodies: &[&str]) -> Result<Tendons, SceneError> {
    let o = Obj::of(
        v,
        path.clone(),
        "the tendons section {cables, joints, springs, settings}",
    )?;
    listed(&o, "tendons", "tendons section")?;
    if !o.get("cables").is_some_and(Json::truthy) {
        return Err(SceneError::new(
            &o.at("cables"),
            o.get("cables").map_or("nothing".into(), Json::brief),
            "a tendons section with at least one cable (a mechanism with no cord may carry one between two fixed bodies)",
        ));
    }
    let cables = o
        .list("cables", "tendon cables")?
        .into_iter()
        .map(|(p, c)| cable(c, p, bodies))
        .collect::<Result<_, _>>()?;
    let joints = o
        .list("joints", "joints")?
        .into_iter()
        .map(|(p, j)| joint(j, p, bodies))
        .collect::<Result<_, _>>()?;
    let springs: Vec<TendonSpring> = o
        .list("springs", "springs")?
        .into_iter()
        .map(|(p, sp)| spring(sp, p, bodies))
        .collect::<Result<_, _>>()?;
    // a spring's name is how a run's outputs and events will name it (rung E.3): one each
    for (i, sp) in springs.iter().enumerate() {
        if springs[..i].iter().any(|x| x.name == sp.name) {
            return Err(SceneError::new(
                &o.at("springs").item(i, Some(&sp.name)).key("name"),
                format!("{:?}, a second time", sp.name),
                "a name unique among the springs",
            ));
        }
    }
    let settings = match o.get("settings") {
        None => TendonSettings {
            step: None,
            newton_tol: None,
            newton_max: None,
            route_check: true,
            route_interval: 0.0,
        },
        Some(s) => {
            let s = Obj::of(
                s,
                o.at("settings"),
                "the tendon settings {step, newton_tol, ...}",
            )?;
            listed(&s, "tendons.settings", "tendon settings")?;
            TendonSettings {
                // float(st.get("step", STEP)) ...: absent the named default, null refused
                step: s.f64_strict("step")?,
                newton_tol: s.f64_strict("newton_tol")?,
                newton_max: s.int_strict("newton_max")?,
                route_check: s.get("route_check").is_none_or(Json::truthy),
                route_interval: s.f64_or("route_interval", 0.0)?,
            }
        }
    };
    Ok(Tendons {
        cables,
        joints,
        springs,
        settings,
    })
}
