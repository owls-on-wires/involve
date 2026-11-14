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
use crate::read::{Obj, num, nums, table, unlisted};

/// The node types (`tendon.NODE_TYPES`).
pub const NODE_TYPES: [&str; 4] = ["end", "via", "wrap", "drum"];

/// The `tendons` section.
#[derive(Clone, Debug, PartialEq)]
pub struct Tendons {
    /// The cords, each a route of nodes (at least one).
    pub cables: Vec<TendonCable>,
    /// Joint friction, drag, thrust bearings, no-backs and duty caps.
    pub joints: Vec<TendonJoint>,
    /// The step and its tolerances.
    pub settings: TendonSettings,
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
    /// check (rung V.7 of GOAL.md) judges its guides against, if given;
    /// absent, the check uses its default (twice the diameter) and only
    /// warns.  The solver does not read it.
    pub min_bend_radius: Option<f64>,
    /// The route, first node to last.
    pub nodes: Vec<Node>,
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
    Ok(Node {
        body,
        point,
        material,
        kind,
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
    let nodes = raw_nodes
        .into_iter()
        .enumerate()
        .map(|(k, (p, n))| node(n, p, k, last, bodies, &name))
        .collect::<Result<Vec<_>, _>>()?;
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
        "the tendons section {cables, joints, settings}",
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
        settings,
    })
}
