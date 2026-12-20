//! The tendon mode's route monitor (`tendon.RouteMonitor`): its five
//! events, edge-triggered, checked at every output frame.
//!
//! - `route_unwrap`: a wrap whose cord has come off its circle (its angle
//!   in its plane negative, or a neighbour on or inside the circle), or a
//!   drum wound past its anchor (`wound < -TANGENT_TOL`: a winding whose
//!   anchor is cut at its take-off sits at it to the tangent points' own
//!   convergence) or with its neighbour inside its circle.
//! - `route_fold`: a via with a `normal` that a span reaches from the wrong
//!   side (either span's direction against the normal at or below 0), or a
//!   via without one whose spans fold back within `FOLD_MARGIN` of 180 deg.
//! - `cable_overload`: a segment's tension over the cord's breaking load
//!   over its safety factor.
//! - `joint_past_stop`: a stop's gap below `-STOP_PAST`.
//! - `contact_close`, `contact_open` and `contact_past` (rung Y.6,
//!   goal-v1.15.0's item 4): a contact's normal force rising above zero and
//!   falling back to it, once a spell each, and its gap below `-STOP_PAST`
//!   as a stop's; on its `body_a` (`RouteMonitor`'s `contacts`).
//! - `law_open`, `law_close` and `law_past` (rung Z.5, goal-v1.16.0's
//!   item 4): a law's follower lifting off its table and landing back on
//!   it, once a spell each, found at the step by the solver
//!   (`Solver::law_watch`) and written at the step's time, a close with the
//!   `tooth` it landed on; and its gap below `-STOP_PAST` as a stop's; on
//!   its `body_b` (`RouteMonitor`'s `laws`).
//! - `twist_slack` (rung J.3, 1.9.0): a twisted segment's helix shorter
//!   than its rest length (the fabric bunching: its strain below zero, so
//!   a cord laid at rest is not slack at its lay), one event a spell, on
//!   its cable and its first node's body, with `segment`, `length`, `rest`
//!   and `slack` (m, rest less length).  Since rung K.6 (1.10.0) each
//!   segment of a sleeve too (a cord over runners), its `segment` the
//!   segment's index in the route and its body the segment's first
//!   node's, one key a segment.
//! - `runner_end` (rung K.6, 1.10.0's item 5): a runner at its track's
//!   end, `z0` or `z1` of its guide, where the end carries the rest of the
//!   force along the axis; one event a spell, on its cable and its guide's
//!   body, with `node`, `runner` (`cord:k:body:guide`, `meta.runners`'s
//!   name), `end` (`z0` or `z1`), `z` (m), `friction` and `normal` (N).
//!   At the end is within `involve_tendon::run::runner_end_tol` of it
//!   (`involve_tendon::run::runner_end`).
//! - `coupling_band` (rung U.5, 1.12.0's item 4): a coupling's teeth
//!   come to the far edge of its backlash's band, the one opposite the edge
//!   they last stood at (`involve_tendon::run::coupling_edge`, within
//!   `newton_tol` times the coupling's own row's gam since rung AI.6): one event a
//!   crossing of the dead band, a reversal that takes the slack up the
//!   other way.  The first edge reached from the lay (the band is centred
//!   there) is no crossing, and a coupling with no backlash has no band
//!   and no event.  On b's body, its values `coupling` (its name,
//!   `meta.couplings`'), `edge` (`upper`, d = backlash / 2, or `lower`),
//!   `d` (b's units) and `force` (the multiplier, N or N m on b).  Judged
//!   at the output frames, as every event here: a reversal and its return
//!   within one frame's interval are not seen.
//! - `loop_singular` (rung W.4, 1.13.0's item 5): a closed loop (the pins
//!   and slots joined by a coordinate their rows read) at a singular pose,
//!   its rows' least singular value over its free coordinates, scaled, under
//!   its `sigma_s` = sqrt(`eps_p` / L), or the step's Newton direction
//!   least-norm with a loop row present; one event a spell.  Found by the
//!   solver at the clock step it begins (`involve_tendon::solver::LoopWatch`),
//!   at that step's time, and taken at the next output frame, or, when the
//!   run fails or stops before one, at the run's closing call (the watch's
//!   `closing`, which judges nothing else); on its first
//!   loop's `body_a`, its values `pins` (the loop's pins' and slots' names,
//!   `|`-joined, the model's order), `sigma`, `bound` (`sigma_s`) and
//!   `least_norm` (True when the step took a least-norm direction).
//! - `spring_travel` (rung E.3, 1.6.0): a spring's length beyond its
//!   travel, under its `min_length` or over its `max_length`
//!   (`involve_scene::tendons::beyond_travel`, the design check's rule):
//!   the model does not hold a spring to its travel, so the run goes on and
//!   says when it left it.  On the spring's first body, its values `spring`
//!   (its name), `length`, `min_length` and `max_length` (m; None where the
//!   scene gives no end).  Since rung X.5 (1.14.0's item 5) a joint spring
//!   too: its deflection from its rest, |q - q0|, over its `max_deflection`
//!   ([`joint_beyond_travel`]; NaN beyond it), once a spell, on its joint's
//!   body, its values `spring` (its name), `q` (rad or m), `deflection` (q -
//!   q0) and `max_deflection`.
//! - `magnet_release` and `bumper_strike` (rung AD.5, goal-v1.20.0's item 4;
//!   the owner's ruling 6 (a)): a magnet's pull falling under
//!   [`MAGNET_RELEASE_SHARE`] of its F0 (its pull at no gap; a table's first
//!   force) from at or above it, once a spell, re-armed when it is back at or
//!   above; a bumper closing, its length falling under its free length L0
//!   from at or past it, once a closing, with `speed`, the rate its length
//!   closed at the last frame it was open (the approach, before its own push
//!   acts).  Each on its `body_a`; judged at the output frames, frame 0
//!   setting the state without an event (a magnet laid under the share is not
//!   armed, a bumper laid pressed did not strike), so a spell or a closing
//!   shorter than an output interval is not seen.
//! - `route_run_out` (rung S.1, 1.3.0's item 3): a segment that ran out,
//!   its span through zero length or the step failing with it within one
//!   step of zero ([`involve_tendon::RunOut`]).  Found by the solver at the
//!   step it happens, not at a frame: the run stops there, and the event
//!   is the run's last ([`RouteMonitor::ran_out`]).
//! - `motor_stall` and `motor_current` (rung S.3, 1.3.0's item 6): a
//!   motor stalled for its `stall_window`, its current over its limit
//!   ([`crate::motor`]), checked at every frame with the rest.
//! - `route_through_body`: a span's centre line more than
//!   `ROUTE_CLEARANCE_RADII` cord radii inside a body's mesh, the run at a
//!   span's own ends in the body it starts or ends on excepted.  Checked
//!   every `settings.route_interval` s of the run (every frame by default),
//!   at its first frame and at its last; each span against each body's mesh
//!   in the body's own frame (`_through`).  A twisted segment (rung J.3) is
//!   judged along its fibre's helix, piece by piece, not its chord.
//!
//! Edge-triggered: an event is recorded when its condition starts to hold
//! (a key not active before), and the key is active while it holds, so a
//! fault that lasts is one event at its first frame and a fault that
//! clears and comes back is two.  A `route_through_body` key is cleared
//! only when the span check runs and finds the span clear (or not near the
//! body at all).
//!
//! Frames: the spans, poses and stop gaps are the solver's (world, m); each
//! mesh is in its body's own frame, and a span is taken into it by the
//! body's pose (`(P - p) R`).  A signed distance is positive outside.

use std::collections::{BTreeMap, HashSet};

use involve_geom::consts::{
    FOLD_MARGIN, ROUTE_CLEARANCE_RADII, ROUTE_DEPTH_RADII, ROUTE_REACH, STOP_PAST, TANGENT_TOL,
};
use involve_geom::mesh::{KeptFaces, MeshQuery};
use involve_geom::num::{V3, add, dot, norm, np_round15, py_max, py_min, rowmat, scale, sub};
use involve_tendon::Solver;

use crate::event::{Event, Value};
use crate::motor::MotorMonitor;

/// An event's identity while it holds (`RouteMonitor.active`'s keys).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Key {
    /// ("unwrap", cable, node): a wrap's or a drum's.  The cables and
    /// bodies are named by their indices in the model (rung AL.9: a name
    /// cloned into a key at every frame was a block a key; the names are
    /// unique, the scene's check, so an index is the same identity).
    Unwrap(usize, usize),
    /// ("fold", cable, node).
    Fold(usize, usize),
    /// ("over", cable, segment).
    Over(usize, usize),
    /// ("stop", stop index).
    Stop(usize),
    /// A spring beyond its travel (rung E.3), by its index.
    Spring(usize),
    /// A joint spring beyond its travel (rung X.5), by its index in the
    /// model's joint springs.
    JointSpring(usize),
    /// ("through", cable, segment, body).
    Through(usize, usize, usize),
    /// A twisted segment slack (rung J.3), by its cable and segment.
    TwistSlack(usize, usize),
    /// A runner at its track's end (rung K.6), by its cable and node.
    RunnerEnd(usize, usize),
    /// A contact past its gap (rung Y.6, `contact_past`), by its index in
    /// the model's contacts.
    ContactPast(usize),
    /// A law past its gap (rung Z.5, `law_past`), by its index in the
    /// model's laws.
    LawPast(usize),
    /// A closed cord's node slipping over its pulley (rung AB.5,
    /// `route_slip`), by its cable and node.
    Slip(usize, usize),
}

/// The share of a magnet's F0 (its pull at no gap: the closed form's `F0`,
/// a table's first force) its pull falls under for `magnet_release` (the
/// owner's ruling 6 (a) of goal-v1.20.0: half).  A magnet seated at a gap
/// where its pull is already under it, a gap past g0 (sqrt(2) - 1) on the
/// closed form, is never armed, and so never released.
pub const MAGNET_RELEASE_SHARE: f64 = 0.5;

/// A force law's state between two frames (rung AD.5), for its events.
#[derive(Clone, Copy, Debug, Default)]
struct ForceState {
    /// A magnet's pull at or above [`MAGNET_RELEASE_SHARE`] of its F0 at the
    /// last frame (armed); None before the first frame and for another kind.
    armed: Option<bool>,
    /// A bumper's length under its free length at the last frame; None
    /// before the first frame and for another kind.
    closed: Option<bool>,
    /// A bumper's closing speed at the last frame, -dL/dt (m/s).
    closing: f64,
}

/// One contact as the route monitor reads it at a frame (rung AF.2): its
/// name, its `body_a`'s name, its gap (m), its normal force (N) and the size
/// of its friction vector (N).
struct ContactAt<'a> {
    contact: &'a str,
    body: &'a str,
    gap: f64,
    normal: f64,
    friction: f64,
}

/// The route monitor of one run (`RouteMonitor`).
pub struct RouteMonitor {
    /// Every event so far, in the order found.
    pub events: Vec<Event>,
    active: HashSet<Key>,
    /// Each (cable, segment, body)'s deepest reach into the body over the
    /// run (m; summary.md's "route ... deepest" lines), in key order.
    pub worst: BTreeMap<(String, usize, String), f64>,
    /// Each body's mesh (its own frame), by body index, for the bodies
    /// that have one on disk.
    meshes: Vec<(usize, MeshQuery)>,
    /// Each mesh's kept candidate lists (rung AL.9), one a row position of
    /// the route check's spans, kept from one check to the next.
    kept: Vec<Vec<KeptFaces>>,
    t_route: Option<f64>,
    /// How many times the spans were checked against the meshes.
    pub route_checks: usize,
    /// Seconds spent in the span checks (summary.md's "s CPU": one thread,
    /// so its wall time is its CPU time).
    pub cpu: f64,
    /// The motor monitors (`motor_stall`, `motor_current`; rung S.3),
    /// checked with the route's events at every frame.
    motors: MotorMonitor,
    /// Each coupling's band edge its teeth last stood at (rung U.5,
    /// `coupling_band`: 1 the upper, -1 the lower), None before the first;
    /// empty until a frame of a model with a coupling.
    band: Vec<Option<i8>>,
    /// How many of the solver's loop spells (rung W.4,
    /// `LoopWatch::spells`) are events already.
    loop_seen: usize,
    /// How many of the solver's law spells (rung Z.5,
    /// `LawWatch::spells`) are events already.
    law_seen: usize,
    /// Each joint spring's `max_deflection` by its name (rung X.5), from
    /// the scene: the model's `JointSpring` carries its law, not its
    /// travel, which only this monitor and the design check judge.  Empty
    /// for a scene with no joint spring that gives one.
    joint_travel: BTreeMap<String, f64>,
    /// Each contact closed at the last frame (rung Y.6: its normal force
    /// above the solver's zero, since rung AM.13
    /// `involve_tendon::Solver::contact_zero`, rung AF.2's
    /// `contact_force_tol` before it), the model's order; empty until a
    /// frame of a model with a contact, and every contact open before its
    /// first frame.
    closed: Vec<bool>,
    /// Each force law's state (rung AD.5: `magnet_release`, `bumper_strike`),
    /// the model's order; empty until a frame of a model with one.
    forces: Vec<ForceState>,
}

/// Whether a joint spring's deflection from its rest, `q - q0`, is beyond
/// its travel `max_deflection` (rung X.5; the owner's ruling 9 (a)): its
/// size over it, at it within; NaN beyond it, as [`involve_scene::tendons::beyond_travel`]
/// holds a NaN length beyond a point spring's.
#[must_use]
#[expect(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "a negated comparison holds NaN beyond the travel too"
)]
pub fn joint_beyond_travel(deflection: f64, max_deflection: f64) -> bool {
    !(deflection.abs() <= max_deflection)
}

/// Why the monitor could not be built: a body's mesh file that exists but
/// does not read (Python's trimesh raises there and the run never starts).
#[derive(Clone, Debug, PartialEq)]
pub struct MonitorError(pub String);

impl std::fmt::Display for MonitorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for MonitorError {}

impl RouteMonitor {
    /// The monitor of a run of `sc`: every body's mesh loaded (its own
    /// frame) when the scene's `route_check` is on (the default), a body
    /// whose mesh file is missing skipped, as `os.path.exists` skips it.
    ///
    /// # Errors
    ///
    /// A body's mesh file that exists but does not read.
    pub fn new(sc: &involve_scene::Scene) -> Result<RouteMonitor, MonitorError> {
        let mut meshes = Vec::new();
        let route_check = sc.tendons.as_ref().is_none_or(|t| t.settings.route_check);
        if route_check {
            for (i, b) in sc.bodies.iter().enumerate() {
                // a file, or a container's member read from memory (rung V.1)
                if !sc.mesh_exists(b) {
                    continue;
                }
                let Some(m) = sc.load_mesh(b) else { continue };
                let m = m.map_err(|e| MonitorError(e.to_string()))?;
                meshes.push((i, MeshQuery::from_arrays(&m.vertices, &m.faces)));
            }
        }
        Ok(RouteMonitor {
            events: Vec::new(),
            active: HashSet::new(),
            worst: BTreeMap::new(),
            kept: vec![Vec::new(); meshes.len()],
            meshes,
            t_route: None,
            route_checks: 0,
            cpu: 0.0,
            motors: MotorMonitor::default(),
            band: Vec::new(),
            loop_seen: 0,
            law_seen: 0,
            joint_travel: sc
                .tendons
                .iter()
                .flat_map(|t| &t.joint_springs)
                .filter_map(|j| Some((j.name.clone(), j.max_deflection?)))
                .collect(),
            closed: Vec::new(),
            forces: Vec::new(),
        })
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "an event's key, state and fields; a struct would have this one use"
    )]
    fn fire(
        &mut self,
        key: Key,
        on: bool,
        t: f64,
        monitor: &str,
        cable: Option<&str>,
        body: Option<&str>,
        detail: impl FnOnce() -> Vec<(&'static str, Value)>,
    ) {
        // the detail is made only for an event (rung AL.9: made at every
        // frame for every key, it was 335 k of mk2's 4.71 M blocks)
        if on && !self.active.contains(&key) {
            self.events.push(Event {
                t,
                monitor: monitor.into(),
                cable: cable.map(Into::into),
                body: body.map(Into::into),
                detail: detail()
                    .into_iter()
                    .map(|(k, v)| (k.to_string(), v))
                    .collect(),
            });
        }
        if on {
            self.active.insert(key);
        } else {
            self.active.remove(&key);
        }
    }

    /// The contacts' events at one frame (rung Y.6; goal-v1.15.0's item 4),
    /// each on the contact's `body_a` (the convex patch's body: the point's,
    /// as `joint_past_stop` is on the stop's `body_b`, its point's):
    ///
    /// - `contact_close` when a contact's normal force rises above zero,
    ///   `contact_open` when it falls back to zero, once a spell each (the
    ///   peers: Bullet's contact started and ended callbacks, a collision's
    ///   enter and exit).  Closed is the force, not the gap: an open row
    ///   solves to a force of exactly zero, while a pair touching with no
    ///   load carries nothing, as a stop's touch is no event.  Frame 0's
    ///   force is zero (the outputs' rule), so a contact loaded from the
    ///   start closes at the first frame after it.  Values: `contact` (its
    ///   name), `gap` (m), and on a close `normal` and `friction` (N, the
    ///   friction vector's size).
    /// - `contact_past`: its gap below `-STOP_PAST`, the limits'
    ///   `solver.stop_past`, edge-triggered as `joint_past_stop`.  Values:
    ///   `contact`, `gap`.  A pair open by its behind flag reads its column,
    ///   which is never past (Y.0's section 10).
    ///
    /// Judged at the output frames, as every event here: a spell shorter
    /// than an output interval is not seen.
    fn contacts(&mut self, sol: &Solver, t: f64) {
        let md = &sol.model;
        self.closed.resize(md.contacts.len(), false);
        let (gap, normal, friction, zero) = (
            sol.contact_gap(),
            sol.contact_force(),
            sol.contact_friction(),
            sol.contact_zeros(),
        );
        for (k, c) in md.contacts.iter().enumerate() {
            let g = gap.get(k).copied().unwrap_or(f64::NAN);
            let body = md.bodies[c.a].name.as_str();
            let at = ContactAt {
                contact: &c.name,
                body,
                gap: g,
                normal: normal.get(k).copied().unwrap_or(0.0),
                friction: friction.get(k).map_or(0.0, |f| norm(*f)),
            };
            let zero = zero.get(k).copied().unwrap_or_else(|| sol.contact_zero(k));
            self.contact_spell(k, t, zero, &at);
            self.fire(
                Key::ContactPast(k),
                g < -STOP_PAST,
                t,
                "contact_past",
                None,
                Some(body),
                || {
                    vec![
                        ("contact", Value::Str(c.name.clone())),
                        ("gap", Value::Float(g)),
                    ]
                },
            );
        }
    }

    /// Contact `k`'s `contact_close` or `contact_open` at a frame, if its
    /// spell changed (rung Y.6; the rule rung AF.2's, 1.21.1's item 1): closed
    /// is its normal force above `zero`, the solver's zero for it at the
    /// frame ([`involve_tendon::Solver::contact_zero`]): until rung AM.13
    /// [`involve_tendon::solver::contact_force_tol`] of the run's
    /// `newton_tol`, the force an open contact's converged row is zero to
    /// (`newton_tol / CONTACT_OPEN_SCALE`), not above 0, which read the
    /// solver's zero (3.7e-20 N in issue 0011, its gap open by 17.6 mm) as a
    /// close and wrote a spurious pair a frame apart; since AM.13 (GitHub
    /// #42) the force the step's rate resolution puts through the touch,
    /// `law_reach(newton_tol, gam) / gam`, never under that, so a touch
    /// carrying only the step's rate noise (#42's pad, 3.95e-8 N over a 1e-8
    /// N zero) writes no pair.
    fn contact_spell(&mut self, k: usize, t: f64, zero: f64, at: &ContactAt) {
        if self.closed.len() <= k {
            self.closed.resize(k + 1, false);
        }
        let closed = at.normal > zero;
        if closed == self.closed[k] {
            return;
        }
        let mut detail = vec![
            ("contact".to_string(), Value::Str(at.contact.to_string())),
            ("gap".to_string(), Value::Float(at.gap)),
        ];
        if closed {
            detail.push(("normal".into(), Value::Float(at.normal)));
            detail.push(("friction".into(), Value::Float(at.friction)));
        }
        self.events.push(Event {
            t,
            monitor: if closed {
                "contact_close"
            } else {
                "contact_open"
            }
            .into(),
            cable: None,
            body: Some(at.body.to_string()),
            detail,
        });
        self.closed[k] = closed;
    }

    /// The force laws' events at one frame (rung AD.5; goal-v1.20.0's item
    /// 4), each on the law's `body_a`, as `spring_travel` is on a spring's:
    ///
    /// - `magnet_release`: a magnet's pull P = F(L) falling under
    ///   [`MAGNET_RELEASE_SHARE`] of its F0 from at or above it at the last
    ///   frame, once a spell; back at or above it re-arms it.  Values:
    ///   `force_law` (its name, as `meta.forces` names it), `pull` (N, P there), `gap` (m, L there) and `threshold`
    ///   (N, the share of F0).
    /// - `bumper_strike`: a bumper closing, its length L falling under its
    ///   free length L0 from at or past it at the last frame, once a closing;
    ///   open is L back at or past L0 (a clamped bumper, its push 0 while still
    ///   pressed, has not opened).  Values: `force_law`, `speed` (m/s, the rate its
    ///   length closed at the last frame, -G v with G = dL/dq of the
    ///   evaluation and v the rates: the approach, before its push acts, so
    ///   within |a| dt of the speed at contact under an approach acceleration
    ///   a, dt the output interval, and exact for a coast), `length` (m, L at
    ///   this frame) and `rest_length` (m, L0).
    ///
    /// The first frame sets the state (None before it) and raises nothing; a
    /// damper raises none.
    fn force_laws(&mut self, sol: &Solver, t: f64) {
        use involve_tendon::model::PairLaw;
        let md = &sol.model;
        self.forces.resize(md.forces.len(), ForceState::default());
        for (k, (f, fe)) in md.forces.iter().zip(&sol.last.forces).enumerate() {
            let body = md.bodies[f.a].name.as_str();
            let st = self.forces[k];
            match &f.law {
                PairLaw::Magnet(m) => {
                    let threshold = MAGNET_RELEASE_SHARE * m.f0();
                    let armed = fe.p >= threshold;
                    if st.armed == Some(true) && !armed {
                        self.events.push(Event {
                            t,
                            monitor: "magnet_release".into(),
                            cable: None,
                            body: Some(body.into()),
                            detail: vec![
                                ("force_law".into(), Value::Str(f.name.clone())),
                                ("pull".into(), Value::Float(fe.p)),
                                ("gap".into(), Value::Float(fe.len)),
                                ("threshold".into(), Value::Float(threshold)),
                            ],
                        });
                    }
                    self.forces[k].armed = Some(armed);
                }
                PairLaw::Bumper { l0, .. } => {
                    let closed = fe.len < *l0;
                    if st.closed == Some(false) && closed {
                        self.events.push(Event {
                            t,
                            monitor: "bumper_strike".into(),
                            cable: None,
                            body: Some(body.into()),
                            detail: vec![
                                ("force_law".into(), Value::Str(f.name.clone())),
                                ("speed".into(), Value::Float(st.closing)),
                                ("length".into(), Value::Float(fe.len)),
                                ("rest_length".into(), Value::Float(*l0)),
                            ],
                        });
                    }
                    let rate: f64 = fe.g.iter().zip(&sol.v).map(|(g, v)| g * v).sum();
                    self.forces[k].closed = Some(closed);
                    self.forces[k].closing = -rate;
                }
                PairLaw::Damper { .. } => {}
            }
        }
    }

    /// The laws' spells since the last call as events (rung Z.5;
    /// goal-v1.16.0's item 4), each at its step's time and on the law's
    /// `body_b` (the follower: the law's `point` is b's, as the stop's past
    /// is on its point's body):
    ///
    /// - `law_open`: the follower lifted off its table at a committed
    ///   step's end, as `involve_tendon::solver::law_open` judges it since
    ///   rung AJ.9 (GitHub #13): the law's gap above `GAP_HOLD` and either
    ///   its multiplier at the solver's zero or its gap past the step's
    ///   reach, `max(GAP_HOLD, newton_tol gam)`, gam the law's own rows'
    ///   since rung AI.6 (`involve_tendon::solver::Solver::law_gam`: h^2
    ///   over its follower's mass, or for a law with friction the heavier
    ///   of its two coordinates' since rung AM.3, not the scene's heaviest
    ///   coordinate's)
    ///   (a cam's follower thrown, a pawl riding off a tooth's crest);
    /// - `law_close`: it landed back on it (the follower's landing, the
    ///   pawl's click).
    ///
    /// Once a spell each, and found at the step, not at a frame
    /// (`Solver::law_watch`): a click is the same count at any output rate,
    /// and a spell begun after the last frame of a run that then fails or
    /// stops is written by the run's closing call.  Values: `law` (its
    /// name, as `meta.laws` names it), `q_a` (`body_a`'s coordinate there,
    /// rad or m), and on a close `tooth`: for a law with a `period`, the
    /// number of whole periods `q_a` is past the table's first row (the
    /// tooth it landed on, counted from the table's), None for a table
    /// without one.  A spell that opens and closes within one step is not
    /// seen (its gap is judged at the steps' ends).
    fn law_spells(&mut self, sol: &Solver) {
        let md = &sol.model;
        for sp in sol.law_watch.spells.iter().skip(self.law_seen) {
            let Some(l) = md.laws.get(sp.law) else {
                continue;
            };
            let mut detail = vec![
                ("law".to_string(), Value::Str(l.name.clone())),
                ("q_a".to_string(), Value::Float(sp.q_a)),
            ];
            if !sp.open {
                let tooth = match l.period {
                    Some(_) => Value::Int(l.wrap(sp.q_a).1),
                    None => Value::None,
                };
                detail.push(("tooth".to_string(), tooth));
            }
            self.events.push(Event {
                t: sp.t,
                monitor: if sp.open { "law_open" } else { "law_close" }.into(),
                cable: None,
                body: Some(md.bodies[l.bodies.1].name.clone()),
                detail,
            });
        }
        self.law_seen = sol.law_watch.spells.len();
    }

    /// The run-out that stopped the run (rung S.1): a `route_run_out`
    /// event at its time, on its cord and its node's body, with `segment`,
    /// `node`, `span`, `length` and `rest` (m) and `step_failed` (True when the
    /// step after it did not converge, False when its span was found
    /// passed through zero).
    #[expect(
        clippy::cast_possible_wrap,
        reason = "a segment's and a node's index, far below i64::MAX"
    )]
    pub fn ran_out(&mut self, r: &involve_tendon::RunOut) {
        self.events.push(Event {
            t: r.t,
            monitor: "route_run_out".into(),
            cable: Some(r.cable.clone()),
            body: Some(r.body.clone()),
            detail: vec![
                ("segment".into(), Value::Int(r.segment as i64)),
                ("node".into(), Value::Int(r.node as i64)),
                ("span".into(), Value::Float(r.span)),
                ("length".into(), Value::Float(r.length)),
                ("rest".into(), Value::Float(r.rest)),
                ("step_failed".into(), Value::Bool(r.step_failed)),
            ],
        });
    }

    /// This frame's checks (`check(last)`); returns how many events are
    /// new.  The spans against the meshes every `route_interval` s of the
    /// run (every frame when 0), at its first frame and, with `last`, its
    /// last.
    #[expect(
        clippy::too_many_lines,
        reason = "one procedure in the order of the original it ports; split, its parts would pass most of its locals between them"
    )]
    #[expect(
        clippy::cast_possible_wrap,
        reason = "counts and indices written into an event or a reply: far below i64::MAX"
    )]
    pub fn check(&mut self, sol: &Solver, route_interval: f64, last: bool) -> usize {
        let new0 = self.events.len();
        let md = &sol.model;
        let ev = &sol.last;
        let t = sol.t;
        // the closed loops' singular spells (rung W.4), found by the solver at their steps since
        // the last frame, so at or before this frame's time and first among its events; a model
        // without a loop (every golden run) has none
        for sp in sol.loop_watch.spells.iter().skip(self.loop_seen) {
            let Some(set) = sol.loop_watch.sets.get(sp.set) else {
                continue;
            };
            let names: Vec<&str> = set
                .loops
                .iter()
                .filter_map(|&k| md.loops.get(k).map(|l| l.name.as_str()))
                .collect();
            let body = set
                .loops
                .first()
                .and_then(|&k| md.loops.get(k))
                .map(|l| md.bodies[l.a].name.clone());
            self.events.push(Event {
                t: sp.t,
                monitor: "loop_singular".into(),
                cable: None,
                body,
                detail: vec![
                    ("pins".into(), Value::Str(names.join("|"))),
                    ("sigma".into(), Value::Float(sp.sigma)),
                    ("bound".into(), Value::Float(set.bound)),
                    ("least_norm".into(), Value::Bool(sp.least_norm)),
                ],
            });
        }
        self.loop_seen = sol.loop_watch.spells.len();
        // the laws' spells (rung Z.5), found by the solver at their steps since the last frame, as
        // the loops' are; a model without a law (every golden run) has none
        self.law_spells(sol);
        // the two kinds' spells in time order (rung Z.5, attempt 2: its first verify's question
        // 2): each is its step's, so a law's spell between two frames may come before a loop's
        // in the same interval; a stable sort by time keeps a loop's first at the same step, and
        // moves nothing in a run with one kind (each kind's spells are found in step order)
        self.events[new0..].sort_by(|a, b| a.t.total_cmp(&b.t));
        // the run's closing call (rung W.4, attempt 4: ended early with spells since its last
        // frame): no frame, so nothing else is judged at it
        if sol.loop_watch.closing {
            return self.events.len() - new0;
        }
        for (ci, ((c, gc), sg)) in md.cables.iter().zip(&ev.geo).zip(&ev.segs).enumerate() {
            let nm = c.name.as_str();
            for (k, n) in c.nodes.iter().enumerate() {
                let w = &gc.w[k];
                let body = md.bodies[n.body].name.as_str();
                match c.types[k] {
                    "wrap" => {
                        let bad = w.dth < 0.0 || w.inside;
                        let detail = || {
                            vec![
                                ("node", Value::Int(k as i64)),
                                ("wrap_deg", Value::Float(w.dth.to_degrees())),
                                ("inside", Value::Bool(w.inside)),
                            ]
                        };
                        self.fire(
                            Key::Unwrap(ci, k),
                            bad,
                            t,
                            "route_unwrap",
                            Some(nm),
                            Some(body),
                            detail,
                        );
                    }
                    "drum" => {
                        let wound = gc.drums.iter().find(|d| d.k == k).map_or(0.0, |d| d.wound);
                        // past its anchor: a winding whose anchor is cut at its take-off (a hub
                        // collapsed: wound 0) sits at it to the tangent points' own convergence
                        let bad = wound < -TANGENT_TOL || w.inside;
                        let detail = || {
                            vec![
                                ("node", Value::Int(k as i64)),
                                ("wound", Value::Float(wound)),
                                ("inside", Value::Bool(w.inside)),
                            ]
                        };
                        self.fire(
                            Key::Unwrap(ci, k),
                            bad,
                            t,
                            "route_unwrap",
                            Some(nm),
                            Some(body),
                            detail,
                        );
                    }
                    "via" => {
                        let cos = w.normal.map(|nrm| (dot(w.ui, nrm), dot(w.uo, nrm)));
                        let bad = match cos {
                            Some((ci, co)) => ci <= 0.0 || co <= 0.0,
                            None => w.bend > std::f64::consts::PI - FOLD_MARGIN,
                        };
                        let detail = || match cos {
                            Some((ci, co)) => {
                                let deg = |c: f64| py_max(-1.0, py_min(1.0, c)).acos().to_degrees();
                                vec![
                                    ("node", Value::Int(k as i64)),
                                    ("in_deg", Value::Float(deg(ci))),
                                    ("out_deg", Value::Float(deg(co))),
                                ]
                            }
                            None => vec![
                                ("node", Value::Int(k as i64)),
                                ("bend_deg", Value::Float(w.bend.to_degrees())),
                            ],
                        };
                        self.fire(
                            Key::Fold(ci, k),
                            bad,
                            t,
                            "route_fold",
                            Some(nm),
                            Some(body),
                            detail,
                        );
                    }
                    _ => {}
                }
            }
            // a twisted segment's slack (rung J.3, goal-v1.9.0's item 4): its helix shorter than
            // its rest length, the fabric bunching, one event a spell on its first node's body; a
            // cable without a twist (every golden run) makes no key and no event
            // a sleeve's segments (rung K.6): each its own key and event, on its first node's body
            if let Some(sl) = &c.sleeve {
                for j in 0..c.k {
                    let body = md.bodies[sl.bodies[j]].name.as_str();
                    let detail = || {
                        vec![
                            ("segment", Value::Int(j as i64)),
                            ("length", Value::Float(sg.ell[j])),
                            ("rest", Value::Float(sg.l0[j])),
                            ("slack", Value::Float(sg.l0[j] - sg.ell[j])),
                        ]
                    };
                    self.fire(
                        Key::TwistSlack(ci, j),
                        sg.l0[j] - sg.ell[j]
                            > involve_tendon::run::sleeve_slack_tol(c, j, sg.ell[j], md.newton_tol),
                        t,
                        "twist_slack",
                        Some(nm),
                        Some(body),
                        detail,
                    );
                }
            }
            if gc.twist.is_some() {
                let (j, body) = (0, md.bodies[c.nodes[0].body].name.as_str());
                let detail = || {
                    vec![
                        ("segment", Value::Int(j)),
                        ("length", Value::Float(sg.ell[0])),
                        ("rest", Value::Float(sg.l0[0])),
                        ("slack", Value::Float(sg.l0[0] - sg.ell[0])),
                    ]
                };
                self.fire(
                    Key::TwistSlack(ci, 0),
                    sg.eps[0] < 0.0,
                    t,
                    "twist_slack",
                    Some(nm),
                    Some(body),
                    detail,
                );
            }
            if let Some(brk) = c.break_load {
                let lim = brk / c.sf;
                for (j, &tj) in sg.p.iter().enumerate() {
                    let detail = || {
                        vec![
                            ("segment", Value::Int(j as i64)),
                            ("tension", Value::Float(tj)),
                            ("limit", Value::Float(lim)),
                        ]
                    };
                    self.fire(
                        Key::Over(ci, j),
                        tj > lim,
                        t,
                        "cable_overload",
                        Some(nm),
                        None,
                        detail,
                    );
                }
            }
        }
        // a belt slipping on its pulley (rung AB.5, goal-v1.18.0's item 4; the owner's ruling 6
        // (a)): a closed cord's node whose last step slid past its held row's resolution, once a
        // spell, on the cord and the node's body; a model without a closed cord (every golden
        // run) makes no key and no event, and an open cord's capstan none
        for ns in involve_tendon::run::route_slips(sol) {
            let c = &md.cables[ns.cable];
            let body = md.bodies[c.nodes[ns.node].body].name.as_str();
            let detail = || {
                vec![
                    ("node", Value::Int(ns.node as i64)),
                    ("ratio", Value::Float(ns.ratio)),
                    ("bound", Value::Float(ns.bound)),
                    ("slide", Value::Float(ns.slide)),
                ]
            };
            self.fire(
                Key::Slip(ns.cable, ns.node),
                ns.slipping,
                t,
                "route_slip",
                Some(&c.name),
                Some(body),
                detail,
            );
        }
        // the runners at their tracks' ends (rung K.6): a model without one (every golden run)
        // makes no key and no event
        if !md.runners.is_empty() {
            let names = involve_tendon::run::runner_names(sol);
            let rf = involve_tendon::run::runner_frame(sol);
            for (ri, rr) in md.runners.iter().enumerate() {
                let c = &md.cables[rr.cable];
                let Some(sl) = &c.sleeve else { continue };
                let z = rf.z[ri];
                let end = involve_tendon::run::runner_end(sol, ri);
                let detail = || {
                    vec![
                        ("node", Value::Int(rr.node as i64)),
                        ("runner", Value::Str(names[ri].clone())),
                        ("end", Value::Str(end.unwrap_or("").into())),
                        ("z", Value::Float(z)),
                        ("friction", Value::Float(rf.friction[ri])),
                        ("normal", Value::Float(rf.normal[ri])),
                    ]
                };
                let body = md.bodies[sl.body].name.as_str();
                self.fire(
                    Key::RunnerEnd(rr.cable, rr.node),
                    end.is_some(),
                    t,
                    "runner_end",
                    Some(&c.name),
                    Some(body),
                    detail,
                );
            }
        }
        // the couplings' band (rung U.5): an event when the teeth reach the edge opposite the one
        // they last stood at; a model without a coupling (every golden run) holds no state and
        // makes no event
        if !md.couplings.is_empty() {
            self.band.resize(md.couplings.len(), None);
            for (k, c) in md.couplings.iter().enumerate() {
                let Some(edge) = involve_tendon::run::coupling_edge(sol, k) else {
                    continue;
                };
                if self.band[k] == Some(-edge) {
                    self.events.push(Event {
                        t,
                        monitor: "coupling_band".into(),
                        cable: None,
                        body: Some(md.bodies[md.dofs[c.b]].name.clone()),
                        detail: vec![
                            ("coupling".into(), Value::Str(c.name.clone())),
                            (
                                "edge".into(),
                                Value::Str(if edge > 0 { "upper" } else { "lower" }.into()),
                            ),
                            (
                                "d".into(),
                                Value::Float(involve_tendon::run::coupling_d(sol, k)),
                            ),
                            (
                                "force".into(),
                                Value::Float(sol.lc.get(k).copied().unwrap_or(0.0)),
                            ),
                        ],
                    });
                }
                self.band[k] = Some(edge);
            }
        }
        for (i, st) in md.stops.iter().enumerate() {
            let g = ev.g[i];
            let detail = || {
                vec![
                    ("stop", Value::Str(st.name.clone())),
                    ("gap", Value::Float(g)),
                ]
            };
            let body = md.bodies[st.b].name.as_str();
            self.fire(
                Key::Stop(i),
                g < -STOP_PAST,
                t,
                "joint_past_stop",
                None,
                Some(body),
                detail,
            );
        }
        // the contacts (rung Y.6, goal-v1.15.0's item 4): a model without one (every golden run)
        // holds no state and makes no event
        if !md.contacts.is_empty() {
            self.contacts(sol, t);
        }
        // a law past its table (rung Z.5, goal-v1.16.0's item 4), the stop's rule: a model
        // without a law (every golden run) makes no key and no event
        for (k, (l, g)) in md.laws.iter().zip(sol.law_gap()).enumerate() {
            let body = md.bodies[l.bodies.1].name.as_str();
            self.fire(
                Key::LawPast(k),
                g < -STOP_PAST,
                t,
                "law_past",
                None,
                Some(body),
                || {
                    vec![
                        ("law", Value::Str(l.name.clone())),
                        ("gap", Value::Float(g)),
                    ]
                },
            );
        }
        // the force laws (rung AD.5, goal-v1.20.0's item 4): a model without one (every golden run)
        // holds no state and makes no event
        if !md.forces.is_empty() {
            self.force_laws(sol, t);
        }
        // the springs' travel (rung E.3): judged only for a spring that has one, so a run without
        // (every golden run) makes no key and no event
        for (i, (sp, se)) in md.springs.iter().zip(&ev.springs).enumerate() {
            if sp.travel == (None, None) {
                continue;
            }
            let end = |x: Option<f64>| x.map_or(Value::None, Value::Float);
            let detail = || {
                vec![
                    ("spring", Value::Str(sp.name.clone())),
                    ("length", Value::Float(se.len)),
                    ("min_length", end(sp.travel.0)),
                    ("max_length", end(sp.travel.1)),
                ]
            };
            let body = md.bodies[sp.a].name.as_str();
            self.fire(
                Key::Spring(i),
                involve_scene::tendons::beyond_travel(se.len, sp.travel),
                t,
                "spring_travel",
                None,
                Some(body),
                detail,
            );
        }
        // the joint springs' travel (rung X.5): judged only for one whose scene gives a
        // `max_deflection`, so a run without (every golden run) makes no key and no event
        for (i, (js, je)) in md.joint_springs.iter().zip(&ev.jsprings).enumerate() {
            let Some(&max) = self.joint_travel.get(&js.name) else {
                continue;
            };
            let deflection = je.q - js.q0;
            let detail = || {
                vec![
                    ("spring", Value::Str(js.name.clone())),
                    ("q", Value::Float(je.q)),
                    ("deflection", Value::Float(deflection)),
                    ("max_deflection", Value::Float(max)),
                ]
            };
            let body = md.bodies[js.body].name.as_str();
            self.fire(
                Key::JointSpring(i),
                joint_beyond_travel(deflection, max),
                t,
                "spring_travel",
                None,
                Some(body),
                detail,
            );
        }
        let due = match self.t_route {
            None => true,
            Some(tr) => t >= tr + route_interval - 1e-12 || last,
        };
        if !self.meshes.is_empty() && due {
            let t0 = std::time::Instant::now();
            self.through(sol);
            self.cpu += t0.elapsed().as_secs_f64();
            self.t_route = Some(t);
            self.route_checks += 1;
        }
        // the run's last check: the kept lists are read by no later one, so
        // their memory goes back before the outputs are written (rung AL.9:
        // r4's stroke peaks in its writers, where the lists held 66 kB)
        if last {
            for k in &mut self.kept {
                *k = Vec::new();
            }
        }
        // the motors' stall and current (rung S.3, 1.3.0's item 6)
        self.motors.check(sol, &mut self.events);
        self.events.len() - new0
    }

    /// Every span against every body's mesh, in the body's frame
    /// (`_through`).  The span's crossings with the mesh split it into
    /// intervals; its start is classed inside or outside once (the nearest
    /// face's side within `ROUTE_REACH`, else a ray) and the intervals
    /// alternate from it.  The runs at its ends on that body are dropped (a
    /// span leaving a hole starts in its own body's resin only as far as
    /// its node), and each interval left inside is sampled at half a cord
    /// radius for its depth: the distance to the nearest face, or "more
    /// than `ROUTE_DEPTH_RADII` (4) cord radii" (inf) where none is that near.
    #[expect(
        clippy::float_cmp,
        reason = "the interval ends are the clamped 0 and 1 themselves, set and not computed"
    )]
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
    #[expect(
        clippy::too_many_lines,
        reason = "one procedure in the order of the original it ports; split, its parts would pass most of its locals between them"
    )]
    #[expect(
        clippy::cast_possible_wrap,
        reason = "segment indices far below i64::MAX"
    )]
    fn through(&mut self, sol: &Solver) {
        struct Row<'a> {
            cable: &'a str,
            ci: usize,
            j: usize,
            a: V3,
            b: V3,
            body_a: usize,
            body_b: usize,
            r: f64,
        }
        let md = &sol.model;
        let geo = &sol.last;
        let mut rows = Vec::new();
        for (ci, (c, gc)) in md.cables.iter().zip(&geo.geo).enumerate() {
            for sp in &gc.spans {
                // a twisted segment (rung J.3, the owner's ruling 2 of 2026-11-25): judged along
                // the fibre's helix, at this frame's own twist (`TwistEval::pieces`), not along
                // the chord between its tie points, which runs through what the fabric wraps; its
                // first piece leaves the first node's body and its last reaches the second's (the
                // runs at a span's own ends excepted as a span's are), the pieces between belong
                // to no body
                if let Some(tw) = gc.twist.as_ref().filter(|_| sp.j == 0) {
                    let pts = tw.helix(tw.pieces());
                    let last = pts.len() - 2;
                    for (m, w) in pts.windows(2).enumerate() {
                        rows.push(Row {
                            cable: &c.name,
                            ci,
                            j: sp.j,
                            a: w[0],
                            b: w[1],
                            body_a: if m == 0 { sp.body_a } else { usize::MAX },
                            body_b: if m == last { sp.body_b } else { usize::MAX },
                            r: c.r,
                        });
                    }
                    continue;
                }
                rows.push(Row {
                    cable: &c.name,
                    ci,
                    j: sp.j,
                    a: sp.a,
                    b: sp.b,
                    body_a: sp.body_a,
                    body_b: sp.body_b,
                    r: c.r,
                });
            }
        }
        if rows.is_empty() {
            return;
        }
        // Python's max() over the radii
        let rad = rows.iter().skip(1).fold(rows[0].r, |m, r| py_max(m, r.r));
        let t = sol.t;
        // (cable, segment, body) by index: the names are unique (rung AL.9)
        let mut found: BTreeMap<(usize, usize, usize), f64> = BTreeMap::new();
        let mut fires = Vec::new();
        for ((bi, mq), kept) in self.meshes.iter().zip(&mut self.kept) {
            let (bi, body) = (*bi, md.bodies[*bi].name.as_str());
            let pose = &geo.joints.poses[bi];
            let a: Vec<V3> = rows
                .iter()
                .map(|r| rowmat(sub(r.a, pose.p), &pose.r))
                .collect();
            let b: Vec<V3> = rows
                .iter()
                .map(|r| rowmat(sub(r.b, pose.p), &pose.r))
                .collect();
            let (lo, hi) = mq.bbox;
            let near: Vec<usize> = (0..rows.len())
                .filter(|&i| {
                    (0..3).all(|k| {
                        let (mn, mx) = (np_min(a[i][k], b[i][k]), np_max(a[i][k], b[i][k]));
                        mn <= hi[k] + rad && mx >= lo[k] - rad
                    })
                })
                .collect();
            if near.is_empty() {
                continue;
            }
            let an: Vec<V3> = near.iter().map(|&i| a[i]).collect();
            let bn: Vec<V3> = near.iter().map(|&i| b[i]).collect();
            let mut ts: Vec<Vec<f64>> = vec![Vec::new(); near.len()];
            // each row's candidate faces from the list it kept since the last check (rung AL.9:
            // the crossings `segment_hits_chunked` finds, bit for bit, without its walk from the
            // root for every piece); a list is a row position's, and whatever span holds that
            // position now, the list stands only while the span's ends stay within its skin
            kept.resize_with(rows.len(), KeptFaces::default);
            let mut kn: Vec<KeptFaces> =
                near.iter().map(|&i| std::mem::take(&mut kept[i])).collect();
            for (m, _, tt) in mq.segment_hits_kept(&an, &bn, &mut kn) {
                ts[m].push(np_round15(tt));
            }
            for (&i, k) in near.iter().zip(kn) {
                kept[i] = k;
            }
            let start_in = mq.inside(&an, ROUTE_REACH);
            for (m, &i) in near.iter().enumerate() {
                let row = &rows[i];
                let tm = &mut ts[m];
                // np.unique: sorted, a crossing on a shared edge counted once
                tm.sort_by(f64::total_cmp);
                tm.dedup();
                // the edges 0, the crossings, 1 (read in place, rung AL.9: not a Vec a row)
                let edge = |q: usize| match q {
                    0 => 0.0,
                    q if q > tm.len() => 1.0,
                    q => tm[q - 1],
                };
                // the intervals [f0, f1] of the span inside, by parity from its start
                let mut ins: Vec<(f64, f64)> = (0..=tm.len())
                    .filter(|q| (q % 2 == 0) == start_in[m])
                    .map(|q| (edge(q), edge(q + 1)))
                    .collect();
                if ins.is_empty() {
                    continue;
                }
                // the runs at its own ends in this body: the first interval if it starts at 0
                // and the span starts on this body, the last if it ends at 1 and ends on it
                if row.body_a == bi && ins.first().is_some_and(|x| x.0 == 0.0) {
                    ins.remove(0);
                }
                if row.body_b == bi && ins.last().is_some_and(|x| x.1 == 1.0) {
                    ins.pop();
                }
                if ins.is_empty() {
                    continue;
                }
                let d = sub(b[i], a[i]);
                let len = norm(d);
                let r = row.r;
                let mut depth = -1e300;
                for &(f0, f1) in &ins {
                    // max(2, int(math.ceil((f1 - f0) * L / (0.5 * r))) + 1); an
                    // interval longer than 2^31 cord radii (an infinite span
                    // after a step gone wrong, a cord of 1e-300 m) has no
                    // count to sample at: it is reckoned inside by more than
                    // ROUTE_DEPTH_RADII radii, as a point with no face in reach is below
                    let Some(ns) = crate::guides::count((f1 - f0) * len / (0.5 * r), 2) else {
                        depth = py_max(depth, f64::INFINITY);
                        continue;
                    };
                    let f: Vec<f64> = if ns > 2 {
                        let l = involve_geom::num::np_linspace(f0, f1, ns);
                        l[1..ns - 1].to_vec()
                    } else {
                        vec![0.5 * (f0 + f1)]
                    };
                    // np.max(np.where(ok, -sd, inf)): a NaN never arises (a point's distance
                    // is finite or inf)
                    let mut deepest = f64::NEG_INFINITY;
                    for &fk in &f {
                        let x = add(a[i], scale(fk, d));
                        let sd = mq.nearest(x, ROUTE_DEPTH_RADII * r).sd;
                        // no face within the reach (or only a "big" one past it): deeper than
                        // ROUTE_DEPTH_RADII cord radii, the threshold far exceeded
                        let ok = sd.is_finite() && sd.abs() <= ROUTE_DEPTH_RADII * r;
                        let v = if ok { -sd } else { f64::INFINITY };
                        deepest = np_max(deepest, v);
                    }
                    depth = py_max(depth, deepest);
                }
                let fv = found.entry((row.ci, row.j, bi)).or_insert(-1e300);
                *fv = py_max(*fv, depth);
                let key = (row.cable.to_string(), row.j, body.to_string());
                let wv = self.worst.entry(key).or_insert(-1e300);
                *wv = py_max(*wv, depth);
                let clearance = ROUTE_CLEARANCE_RADII * r;
                if depth > clearance {
                    fires.push((row.ci, row.j, bi, depth, clearance));
                }
            }
        }
        // (fired in the order found; a key is fired once a body and segment, so firing after
        // the loop is the Python's interleaving)
        for (ci, j, bi, depth, clearance) in fires {
            let detail = || {
                vec![
                    ("segment", Value::Int(j as i64)),
                    ("depth", Value::Float(depth)),
                    ("clearance", Value::Float(clearance)),
                ]
            };
            self.fire(
                Key::Through(ci, j, bi),
                true,
                t,
                "route_through_body",
                Some(&md.cables[ci].name),
                Some(&md.bodies[bi].name),
                detail,
            );
        }
        // clear the ones that no longer go through
        let gone: Vec<Key> = self
            .active
            .iter()
            .filter(|k| match k {
                Key::Through(ci, j, bi) => {
                    let r = md.cables.get(*ci).map_or(0.0, |c| c.r);
                    let d = found.get(&(*ci, *j, *bi)).copied().unwrap_or(-1.0);
                    d <= ROUTE_CLEARANCE_RADII * r
                }
                _ => false,
            })
            .cloned()
            .collect();
        for k in gone {
            self.active.remove(&k);
        }
    }
}

/// `np.minimum` of two floats (NaN wins).
fn np_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a <= b {
        a
    } else {
        b
    }
}

/// `np.maximum` of two floats (NaN wins).
fn np_max(a: f64, b: f64) -> f64 {
    involve_geom::num::np_maximum(a, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 0.1 kg weight on a vertical slide hung from the world by a damped
    /// spring (k = 50 N/m, c = 3 N s/m) laid 0.1 m long at a preload of
    /// 0.5 N, so its rest length is 0.1 - 0.5 / 50 = 0.09 m and it settles
    /// m g / k = 0.981 / 50 = 0.01962 m past that, at 0.10962 m; its travel
    /// given as `{TRAVEL}`.  A frame cord between two fixed bodies, which
    /// nothing moves: a tendon section needed a cord before 2.0.0 (rung AN.4).
    fn hung(travel: &str) -> involve_scene::Scene {
        let text = r#"{"involve_scene": 4,
         "bodies": [{"name": "Top", "kind": "fixed"},
                    {"name": "Frame", "kind": "fixed", "position": [0.05, 0, 0]},
                    {"name": "Weight", "kind": "slide", "position": [0, 0, -0.1], "axis": [0, 0, -1], "mass": 0.1}],
         "scenario": {"gravity": [0, 0, -9.81], "duration": 0.6, "output_rate": 100},
         "solver": {"mode": "tendon"},
         "tendons": {"cables": [{"name": "frame", "EA": 2000, "diameter": 0.001,
                                 "nodes": [{"type": "end", "body": "Top", "point": [0, 0, 0]},
                                           {"type": "end", "body": "Frame", "point": [0, 0, 0]}]}],
                     "springs": [{"name": "spring", "body_a": "Weight", "point_a": [0, 0, 0], "point_b": [0, 0, 0],
                                  "stiffness": 50, "damping": 3, "preload": 0.5 {TRAVEL}}],
                     "settings": {"step": 0.0005}}}"#
            .replace("{TRAVEL}", travel);
        involve_scene::Scene::parse(&text, None).unwrap()
    }

    fn events(sc: &involve_scene::Scene) -> Vec<Event> {
        let mut mon = RouteMonitor::new(sc).unwrap();
        let run = involve_tendon::run::run_with(sc, None, None, &mut |sol, last| {
            mon.check(sol, 0.0, last);
        })
        .unwrap();
        assert!(run.error.is_none(), "{:?}", run.error);
        mon.events
    }

    /// Rung E.3's `spring_travel`: the hung spring passes a `max_length` of
    /// 0.105 m (between its lay's 0.1 and its rest's 0.10962) once and
    /// stays past it, one event, on its first body, with its values; a
    /// travel it stays inside, or none, gives none.
    #[test]
    fn a_spring_past_its_travel_is_one_event_and_one_inside_none() {
        let ev = events(&hung(r#", "max_length": 0.105"#));
        assert_eq!(ev.len(), 1, "{ev:?}");
        let e = &ev[0];
        assert_eq!(e.monitor, "spring_travel");
        assert_eq!(e.body.as_deref(), Some("Weight"));
        assert!(e.t > 0.0, "{e:?}");
        let get = |k: &str| {
            e.detail
                .iter()
                .find(|(n, _)| n == k)
                .map(|(_, v)| v.clone())
        };
        assert_eq!(get("spring"), Some(Value::Str("spring".into())));
        let len = get("length").and_then(|v| v.as_f64()).unwrap();
        assert!(len > 0.105 && len < 0.1100, "{len}");
        assert_eq!(get("min_length"), Some(Value::None));
        assert_eq!(get("max_length"), Some(Value::Float(0.105)));
        assert!(events(&hung(r#", "min_length": 0.05, "max_length": 0.2"#)).is_empty());
        assert!(events(&hung("")).is_empty());
    }

    /// `torsion_lid`'s lid (m 0.1 kg, its centre c = 0.08 m out, a
    /// torsion spring of k 0.2 N m/rad, c 0.02 N m s/rad) laid at its rest,
    /// q0 = 0, its travel given as `{TRAVEL}`: its weight's moment m g c cos
    /// q turns it down to the root of k q = -m g c cos q, about -0.36 rad
    /// (|q| under m g c / k = 0.39), well damped (its overshoot a few
    /// hundredths of that).
    fn lid(travel: &str) -> involve_scene::Scene {
        let text = r#"{"involve_scene": 10,
         "bodies": [{"name": "Frame", "kind": "fixed"},
                    {"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]},
                    {"name": "Lid", "kind": "hinge", "axis": [0, -1, 0], "mass": 0.1, "com": [0.08, 0, 0],
                     "inertia": [[1e-5, 0, 0], [0, 1e-4, 0], [0, 0, 1e-4]]}],
         "scenario": {"gravity": [0, 0, -9.81], "duration": 1, "output_rate": 100},
         "solver": {"mode": "tendon"},
         "tendons": {"cables": [{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                                 "nodes": [{"type": "end", "body": "Frame", "point": [0, 0, 0.1]},
                                           {"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}]}],
                     "springs": [{"name": "torsion", "joint": "Lid", "stiffness": 0.2, "damping": 0.02 {TRAVEL}}],
                     "settings": {"step": 0.0005}}}"#
            .replace("{TRAVEL}", travel);
        let sc = involve_scene::Scene::parse(&text, None).unwrap();
        sc.validate().unwrap();
        sc
    }

    /// Rung X.5's `spring_travel` on a joint spring: the lid passes a
    /// `max_deflection` of 0.3 rad on its way down to its rest's -0.36 and
    /// stays past it, one event, on its body, with its values (`deflection`
    /// q - q0, here q itself, past -0.3 and short of m g c / k); a travel of
    /// 0.5 rad it never reaches, or none, gives none.  The rule itself
    /// (`joint_beyond_travel`) holds at the end and NaN beyond it.
    #[test]
    fn a_joint_spring_past_its_travel_is_one_event_and_one_inside_none() {
        let ev = events(&lid(r#", "max_deflection": 0.3"#));
        assert_eq!(ev.len(), 1, "{ev:?}");
        let e = &ev[0];
        assert_eq!(e.monitor, "spring_travel");
        assert_eq!(e.body.as_deref(), Some("Lid"));
        assert!(e.t > 0.0, "{e:?}");
        let get = |k: &str| {
            e.detail
                .iter()
                .find(|(n, _)| n == k)
                .map(|(_, v)| v.clone())
        };
        assert_eq!(get("spring"), Some(Value::Str("torsion".into())));
        let q = get("q").and_then(|v| v.as_f64()).unwrap();
        let d = get("deflection").and_then(|v| v.as_f64()).unwrap();
        assert_eq!(q.to_bits(), d.to_bits(), "q0 = 0");
        let bound = 0.1 * 9.81 * 0.08 / 0.2;
        assert!(d < -0.3 && d > -bound, "{d}");
        assert_eq!(get("max_deflection"), Some(Value::Float(0.3)));
        println!("spring_travel at t = {}: q {q}", e.t);
        assert!(events(&lid(r#", "max_deflection": 0.5"#)).is_empty());
        assert!(events(&lid("")).is_empty());
        assert!(!joint_beyond_travel(-0.3, 0.3) && !joint_beyond_travel(0.3, 0.3));
        assert!(joint_beyond_travel(f64::NAN, 0.3));
    }

    /// An event's value `k`.
    fn value(e: &Event, k: &str) -> Option<Value> {
        e.detail
            .iter()
            .find(|(n, _)| n == k)
            .map(|(_, v)| v.clone())
    }

    /// The ladder's `magnet_latch` made quick (rung AD.5): a 0.1 kg door on
    /// a slide along +x seated against `Frame` by a stop, held by a magnet
    /// of F0 12.5 N and g0 4 mm from its back to a plate `{PLATE}` behind
    /// the seat, a load along the opening ramping at `{RATE}` N/s from 0.
    /// Seated 1 mm from the plate its pull is 12.5 (4 / 5)^2 = 8 N, so the
    /// load opens it at 8 / rate s.
    fn latch(plate: f64, rate: f64) -> involve_scene::Scene {
        let text = r#"{"involve_scene": 16, "mesh_deflection": 1e-06,
         "bodies": [{"name": "Frame", "kind": "fixed",
                     "guides": [{"kind": "face", "name": "seat", "point": [0, 0, 0], "normal": [1, 0, 0], "u": [0, 1, 0],
                                 "u0": -0.01, "u1": 0.01, "v0": -0.01, "v1": 0.01}]},
                    {"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]},
                    {"name": "Door", "kind": "slide", "axis": [1, 0, 0], "mass": 0.1,
                     "guides": [{"kind": "face", "name": "back", "point": [0, 0, 0], "normal": [-1, 0, 0], "u": [0, 1, 0],
                                 "u0": -0.01, "u1": 0.01, "v0": -0.01, "v1": 0.01}]}],
         "scenario": {"gravity": [0, 0, -9.81], "duration": 0.3, "output_rate": 1000,
                      "loads": [{"body": "Door", "force": [[0, 0, 0, 0], [1, {RATE}, 0, 0]]}],
                      "stops": [{"body_a": "Frame", "face_a": "seat", "body_b": "Door", "face_b": "back"}]},
         "solver": {"mode": "tendon"},
         "tendons": {"cables": [{"name": "tie", "EA": 2000, "diameter": 0.001, "damping": 0.002, "slack": 0.05,
                                 "nodes": [{"type": "end", "body": "Frame", "point": [0, 0, 0.1]},
                                           {"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}]}],
                     "forces": [{"kind": "magnet", "name": "catch", "body_a": "Door", "point_a": [0, 0, 0],
                                 "body_b": "Frame", "point_b": [{PLATE}, 0, 0], "F0": 12.5, "g0": 0.004}],
                     "settings": {"step": 0.000125}}}"#
            .replace("{PLATE}", &format!("{}", -plate))
            .replace("{RATE}", &format!("{rate}"));
        let sc = involve_scene::Scene::parse(&text, None).unwrap();
        sc.validate().unwrap();
        sc
    }

    /// Rung AD.5's `magnet_release` (goal-v1.20.0's item 4, the owner's
    /// ruling 6 (a)): the latch's door pulled open by a load ramping at 40
    /// N/s, past the seat's hold `F(L_s)` = 8 N at 0.2 s, is one event, on the
    /// door, after the hold is passed, where the pull has fallen under half of
    /// F0 (`threshold` 6.25 N), so the gap is past g0 (sqrt(2) - 1); a load
    /// ramping to 6 N in the run (20 N/s, under the hold) gives none, nor
    /// does a magnet laid 3 mm from its plate, whose pull 12.5 (4 / 7)^2 =
    /// 4.08 N is under the share at the lay: never armed, though the load
    /// opens it.
    #[test]
    fn a_magnet_pulled_off_is_one_release_and_one_holding_none() {
        let (f0, g0) = (12.5, 0.004);
        let hold = f0 * (g0 / (g0 + 0.001)) * (g0 / (g0 + 0.001));
        let ev = events(&latch(0.001, 40.0));
        assert_eq!(ev.len(), 1, "{ev:?}");
        let e = &ev[0];
        assert_eq!(e.monitor, "magnet_release");
        assert_eq!(e.body.as_deref(), Some("Door"));
        assert!(e.t >= hold / 40.0, "{e:?}");
        assert_eq!(value(e, "force_law"), Some(Value::Str("catch".into())));
        let threshold = MAGNET_RELEASE_SHARE * f0;
        assert_eq!(value(e, "threshold"), Some(Value::Float(threshold)));
        let pull = value(e, "pull").and_then(|v| v.as_f64()).unwrap();
        let gap = value(e, "gap").and_then(|v| v.as_f64()).unwrap();
        assert!(pull < threshold, "{pull}");
        assert!(gap > g0 * (2f64.sqrt() - 1.0), "{gap}");
        let pull_at_gap = f0 * (g0 / (g0 + gap)) * (g0 / (g0 + gap));
        assert!(
            (pull - pull_at_gap).abs() <= 1e-12 * f0,
            "{pull} {pull_at_gap}"
        );
        println!("magnet_release at t = {}: pull {pull} N, gap {gap} m", e.t);
        assert!(
            events(&latch(0.001, 20.0)).is_empty(),
            "the hold is never passed"
        );
        let far = f0 * (g0 / (g0 + 0.003)) * (g0 / (g0 + 0.003));
        assert!(far < threshold && hold >= threshold);
        let opened = events(&latch(0.003, 40.0));
        assert!(opened.is_empty(), "laid under the share: {opened:?}");
    }

    /// The ladder's `bumper_settle` (rung AD.5): a 0.1 kg part on a vertical
    /// slide dropped onto a bumper (k 1000 N/m, c `{C}` N s/m) between it and
    /// a point of `Frame` 11 mm below, its free length `{LAY}`, for `{T}` s
    /// at an output frame of 1 ms and a step of 0.5 ms.
    fn drop(c: f64, lay: &str, t: f64) -> involve_scene::Scene {
        let text = r#"{"involve_scene": 16,
         "bodies": [{"name": "Frame", "kind": "fixed"},
                    {"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]},
                    {"name": "Part", "kind": "slide", "axis": [0, 0, -1], "mass": 0.1}],
         "scenario": {"gravity": [0, 0, -9.81], "duration": {T}, "output_rate": 1000},
         "solver": {"mode": "tendon"},
         "tendons": {"cables": [{"name": "tie", "EA": 2000, "diameter": 0.001, "damping": 0.002, "slack": 0.05,
                                 "nodes": [{"type": "end", "body": "Frame", "point": [0, 0, 0.1]},
                                           {"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}]}],
                     "forces": [{"kind": "bumper", "name": "pad", "body_a": "Part", "point_a": [0, 0, 0],
                                 "body_b": "Frame", "point_b": [0, 0, -0.011],
                                 "stiffness": 1000, "damping": {C}, {LAY}}],
                     "settings": {"step": 0.0005}}}"#
            .replace("{C}", &format!("{c}"))
            .replace("{LAY}", lay)
            .replace("{T}", &format!("{t}"));
        let sc = involve_scene::Scene::parse(&text, None).unwrap();
        sc.validate().unwrap();
        sc
    }

    /// Rung AD.5's `bumper_strike` (goal-v1.20.0's item 4): `bumper_settle`'s
    /// critically damped drop (c = 2 m sqrt(k / m) = 20 N s/m; AD.0-derive's
    /// section 4.3: struck once at `t_s` = sqrt(2 d / g) = 14.28 ms, never
    /// reopened) is one event, on the part, at the first frame after `t_s`,
    /// its `speed` the approach's at the last open frame, the step's free
    /// fall there exactly: backward Euler's v after n steps under g alone is
    /// n h g, g t at the frame t (to the solve's resolution); the same
    /// bumper laid pressed by a 1 N preload (the part's weight 0.981 N does
    /// not open it: it settles 0.019 mm up, critically damped) gives none,
    /// and one laid 3 mm open over a 20 ms fall of 1.96 mm none.  Undamped
    /// (c 0), the part bounces, and each closing is one event: as many as
    /// the frames' lengths cross under L0 from at or past it.
    #[test]
    fn a_bumper_struck_is_one_event_a_closing_and_one_pressed_none() {
        let (g, d, l0): (f64, f64, f64) = (9.81, 0.001, 0.01);
        let t_s = (2.0 * d / g).sqrt();
        let ev = events(&drop(20.0, r#""rest_length": 0.01"#, 0.1));
        assert_eq!(ev.len(), 1, "{ev:?}");
        let e = &ev[0];
        assert_eq!(e.monitor, "bumper_strike");
        assert_eq!(e.body.as_deref(), Some("Part"));
        assert!(e.t > t_s && e.t <= t_s + 0.001 + 0.0005, "{e:?}");
        assert_eq!(value(e, "force_law"), Some(Value::Str("pad".into())));
        assert_eq!(value(e, "rest_length"), Some(Value::Float(l0)));
        let len = value(e, "length").and_then(|v| v.as_f64()).unwrap();
        assert!(len < l0, "{len}");
        let speed = value(e, "speed").and_then(|v| v.as_f64()).unwrap();
        let t_open = e.t - 0.001;
        let fall = g * t_open;
        println!(
            "bumper_strike at t = {}: speed {speed} m/s, g t_open {fall}, v0 {}",
            e.t,
            g * t_s
        );
        assert!((speed - fall).abs() <= 1e-9, "{speed} against {fall}");
        assert!(speed < g * t_s, "the approach, under the speed at contact");
        assert!(events(&drop(20.0, r#""preload": 1"#, 0.1)).is_empty());
        let short = events(&drop(20.0, r#""rest_length": 0.008"#, 0.02));
        assert!(short.is_empty(), "{short:?}");
        // undamped: the bounces, one event a closing
        let sc = drop(0.0, r#""rest_length": 0.01"#, 0.2);
        let mut mon = RouteMonitor::new(&sc).unwrap();
        let run = involve_tendon::run::run_with(&sc, None, None, &mut |sol, last| {
            mon.check(sol, 0.0, last);
        })
        .unwrap();
        assert!(run.error.is_none(), "{:?}", run.error);
        let lens: Vec<f64> = run.forces.iter().map(|f| f.length[0]).collect();
        let closings = lens.windows(2).filter(|w| w[0] >= l0 && w[1] < l0).count();
        let strikes = mon
            .events
            .iter()
            .filter(|e| e.monitor == "bumper_strike")
            .count();
        println!("undamped: {strikes} strikes, {closings} closings in the frames");
        assert!(closings >= 2, "it bounces: {closings}");
        assert_eq!(strikes, closings);
        assert_eq!(strikes, mon.events.len(), "{:?}", mon.events);
    }

    /// An ASCII STL of the box [lo, hi], its faces wound outward.
    fn box_stl(lo: V3, hi: V3) -> String {
        let v = |i: usize, j: usize, k: usize| {
            [[lo[0], hi[0]][i], [lo[1], hi[1]][j], [lo[2], hi[2]][k]]
        };
        let quads = [
            [v(0, 0, 0), v(0, 0, 1), v(0, 1, 1), v(0, 1, 0)],
            [v(1, 0, 0), v(1, 1, 0), v(1, 1, 1), v(1, 0, 1)],
            [v(0, 0, 0), v(1, 0, 0), v(1, 0, 1), v(0, 0, 1)],
            [v(0, 1, 0), v(0, 1, 1), v(1, 1, 1), v(1, 1, 0)],
            [v(0, 0, 0), v(0, 1, 0), v(1, 1, 0), v(1, 0, 0)],
            [v(0, 0, 1), v(1, 0, 1), v(1, 1, 1), v(0, 1, 1)],
        ];
        let mut out = String::from("solid rod\n");
        for q in quads {
            for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                out.push_str("facet normal 0 0 0\nouter loop\n");
                for p in t {
                    let line = format!("vertex {} {} {}\n", p[0], p[1], p[2]);
                    out.push_str(&line);
                }
                out.push_str("endloop\nendfacet\n");
            }
        }
        out.push_str("endsolid rod\n");
        out
    }

    /// Rung J.3's pass line, "the chord raises no `route_through_body`": a
    /// ring and a weight on one cord twisted half a turn about z at a 10 mm
    /// radius round a square rod 8 mm across on the axis, the tie points
    /// half a turn apart, so the chord between them crosses the axis
    /// through the rod 4 mm deep while the fibre's helix stays 10 - 4
    /// sqrt(2) = 4.3 mm clear of its corners.  The plain cord's twin (the
    /// twist taken off: its route is the chord) is one `route_through_body`
    /// on the rod; the twisted segment, judged along its helix, none; and
    /// the same helix inside a rod 24 mm across is one (its rows are judged).
    #[test]
    fn a_twisted_segments_chord_through_a_rod_raises_no_route_through_body() {
        let dir = std::env::temp_dir().join(format!("involve-twist-rod-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("rod.stl"),
            box_stl([-0.004, -0.004, -0.12], [0.004, 0.004, 0.02]),
        )
        .unwrap();
        std::fs::write(
            dir.join("fat.stl"),
            box_stl([-0.012, -0.012, -0.12], [0.012, 0.012, 0.02]),
        )
        .unwrap();
        let scene = |twist: &str, mesh: &str| {
            format!(
                r#"{{"involve_scene": 6,
                 "bodies": [{{"name": "Ring", "kind": "hinge", "axis": [0, 0, 1], "mass": 0.05,
                              "inertia": [[1e-5, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]]}},
                            {{"name": "Load", "kind": "slide", "position": [0, 0, -0.1], "axis": [0, 0, -1], "mass": 0.2}},
                            {{"name": "Rod", "kind": "fixed", "mesh": "{mesh}"}}],
                 "drives": [{{"body": "Ring", "type": "angle", "angle": [[0, 0], [0.05, 0]]}}],
                 "scenario": {{"gravity": [0, 0, -9.81], "duration": 0.05, "output_rate": 100}},
                 "solver": {{"mode": "tendon"}},
                 "tendons": {{"cables": [{{"name": "string", "EA": 500, "diameter": 0.0004, "damping": 0.01,
                                          "nodes": [{{"type": "end", "body": "Ring", "point": [0.01, 0, 0]{twist}}},
                                                    {{"type": "end", "body": "Load", "point": [-0.01, 0, 0]}}]}}],
                              "settings": {{"step": 0.0001}}}}}}"#
            )
        };
        let through = |twist: &str, mesh: &str, name: &str| {
            let path = dir.join(name);
            std::fs::write(&path, scene(twist, mesh)).unwrap();
            let sc = involve_scene::Scene::load(&path).unwrap();
            let ev = events(&sc);
            println!("{name}: {ev:?}");
            ev.iter()
                .filter(|e| e.monitor == "route_through_body")
                .map(|e| e.body.clone().unwrap_or_default())
                .collect::<Vec<_>>()
        };
        let twist = r#", "twist": {"radius": 0.01, "turns": 0.5, "axis": [0, 0, 1]}"#;
        let chord = through("", "rod.stl", "plain.json");
        let helix = through(twist, "rod.stl", "twisted.json");
        let fat = through(twist, "fat.stl", "fat.json");
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(chord, ["Rod"], "the plain cord's chord crosses the rod");
        assert!(
            helix.is_empty(),
            "the twisted segment's helix clears the rod: {helix:?}"
        );
        assert_eq!(
            fat,
            ["Rod"],
            "a helix inside a rod 24 mm across is judged and found"
        );
    }

    /// Rung J.4's "one event a spell": `twist_stroke`'s sleeve (a ring
    /// untwisting a cord laid 5 turns at 10 mm and pretensioned while its
    /// tip is drawn out, both by tables) taken out and back, so its helix
    /// is shorter than its rest length twice, once each way.  The monitor's
    /// events are the frames' spells, each at the spell's first frame (a
    /// frame whose strain is below zero after one whose is not), on the
    /// cable and the ring, its `slack` that frame's rest less length.
    #[test]
    fn twist_slack_is_one_event_a_spell() {
        let text = r#"{"involve_scene": 6,
         "bodies": [{"name": "Ring", "kind": "hinge", "axis": [0, 0, 1], "mass": 0.05,
                     "inertia": [[1e-5, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]]},
                    {"name": "Tip", "kind": "slide", "position": [0, 0, 0.05], "axis": [0, 0, 1], "mass": 0.01}],
         "drives": [{"body": "Ring", "type": "angle",
                     "angle": [[0, 0], [0.1, 0], [0.9, -30], [1, -30], [1.8, 0]]},
                    {"body": "Tip", "type": "angle",
                     "angle": [[0, 0], [0.1, 0], [0.9, 0.35], [1, 0.35], [1.8, 0]]}],
         "scenario": {"gravity": [0, 0, -9.81], "duration": 1.8, "output_rate": 100},
         "solver": {"mode": "tendon"},
         "tendons": {"cables": [{"name": "sleeve", "EA": 100, "diameter": 0.0004, "pretension": 6,
                                 "nodes": [{"type": "end", "body": "Ring", "point": [0.01, 0, 0],
                                            "twist": {"radius": 0.01, "turns": 5, "axis": [0, 0, 1]}},
                                           {"type": "end", "body": "Tip", "point": [0.01, 0, 0]}]}],
                     "settings": {"step": 0.0001}}}"#;
        let sc = involve_scene::Scene::parse(text, None).unwrap();
        let mut mon = RouteMonitor::new(&sc).unwrap();
        let mut frames: Vec<(f64, bool, f64)> = Vec::new();
        let run = involve_tendon::run::run_with(&sc, None, None, &mut |sol, last| {
            mon.check(sol, 0.0, last);
            let sg = &sol.last.segs[0];
            frames.push((sol.t, sg.eps[0] < 0.0, sg.l0[0] - sg.ell[0]));
        })
        .unwrap();
        assert!(run.error.is_none(), "{:?}", run.error);
        let starts: Vec<&(f64, bool, f64)> = frames
            .iter()
            .enumerate()
            .filter(|&(i, f)| f.1 && (i == 0 || !frames[i - 1].1))
            .map(|(_, f)| f)
            .collect();
        assert_eq!(starts.len(), 2, "out and back: two spells");
        let ev: Vec<&Event> = mon
            .events
            .iter()
            .filter(|e| e.monitor == "twist_slack")
            .collect();
        assert_eq!(ev.len(), starts.len(), "{ev:?}");
        for (e, f) in ev.iter().zip(&starts) {
            assert_eq!(e.t.to_bits(), f.0.to_bits(), "{e:?}");
            assert_eq!(
                (e.cable.as_deref(), e.body.as_deref()),
                (Some("sleeve"), Some("Ring"))
            );
            let slack = e.detail.iter().find(|(k, _)| k == "slack").unwrap();
            assert_eq!(slack.1, Value::Float(f.2), "{e:?}");
        }
        assert!(mon.events.iter().all(|e| e.monitor == "twist_slack"));
    }

    /// A ladder case's scene (`tests/cases/<case>/scene.json`), its text
    /// edited by `edit`.  The text `edit` gets is [`case_text`]'s, on one
    /// line.
    fn ladder(case: &str, edit: impl Fn(String) -> String) -> involve_scene::Scene {
        let text = edit(case_text(case));
        involve_scene::Scene::parse(&text, None).unwrap()
    }

    /// Rung K.6's `runner_end`: `sleeve_friction` (four twisted segments
    /// over three runners, the tip drawn 2 mm by its table) on its own
    /// track, which no runner reaches, raises none; with the track cut
    /// short 0.1 mm past the tip-side runner's laid place (K.3's
    /// `a_runner_stops_at_its_tracks_end_and_the_end_carries_the_rest`,
    /// short of the 0.32 mm it slides on the open track) that runner
    /// reaches z1 and stays: one event, at the first frame its place is
    /// within `runner_end_tol` of z1, on the sleeve and the core, naming
    /// the runner as `meta.runners` does, its friction at its bound mu N
    /// and the cords' pull along the axis past it (the end carries the
    /// rest).
    #[test]
    fn runner_end_is_one_event_a_spell_at_its_tracks_end() {
        let watch = |sc: &involve_scene::Scene| {
            let mut mon = RouteMonitor::new(sc).unwrap();
            let mut frames: Vec<(f64, f64, f64, f64)> = Vec::new();
            let run = involve_tendon::run::run_with(sc, None, None, &mut |sol, last| {
                mon.check(sol, 0.0, last);
                let c = &sol.model.cables[0];
                let tol = involve_tendon::run::runner_end_tol(c, 3, sol.model.newton_tol);
                frames.push((sol.t, sol.rz[4], tol, sol.last.runner_f[2][0]));
            })
            .unwrap();
            assert!(run.error.is_none(), "{:?}", run.error);
            (mon.events, frames)
        };
        let (open, _) = watch(&ladder("sleeve_friction", |t| t));
        assert!(
            open.iter().all(|e| e.monitor != "runner_end"),
            "no runner reaches the open track's end: {open:?}"
        );
        let z1 = 0.3 + 1e-4;
        let (ev, frames) = watch(&ladder("sleeve_friction", |t| {
            assert!(t.contains(r#""z1": 0.5"#), "the case's track");
            t.replace(r#""z1": 0.5"#, &format!(r#""z1": {z1}"#))
        }));
        let at: Vec<&(f64, f64, f64, f64)> = frames.iter().filter(|f| f.1 >= z1 - f.2).collect();
        let first = at.first().expect("the tip-side runner reaches z1");
        println!(
            "the runner at z1 from t = {} s ({} of {} frames), its place {} m, the tolerance {:e} m",
            first.0,
            at.len(),
            frames.len(),
            first.1,
            first.2
        );
        // it stays: every frame from the first at z1 is at z1
        let i0 = frames
            .iter()
            .position(|f| f.0.to_bits() == first.0.to_bits())
            .unwrap();
        assert_eq!(at.len(), frames.len() - i0, "one spell");
        let ends: Vec<&Event> = ev.iter().filter(|e| e.monitor == "runner_end").collect();
        assert_eq!(ends.len(), 1, "{ends:?}");
        let e = ends[0];
        println!("{} {} {}", e.t, e.place(), e.values());
        assert_eq!(e.t.to_bits(), first.0.to_bits());
        assert_eq!(e.place(), "sleeve/Core");
        assert_eq!(e.get("node"), Some(&Value::Int(3)));
        assert_eq!(
            e.get("runner"),
            Some(&Value::Str("sleeve:3:Core:sleeve".into()))
        );
        assert_eq!(e.get("end"), Some(&Value::Str("z1".into())));
        assert_eq!(e.get("z"), Some(&Value::Float(first.1)));
        let (f, n) = (
            e.get("friction").and_then(Value::as_f64).unwrap(),
            e.get("normal").and_then(Value::as_f64).unwrap(),
        );
        // the end carries what friction does not: the cords' pull along the axis is past mu N
        // (mu the table's 0.3 for fabric on rough), and the runner's friction is its bound
        let fz = first.3;
        println!("the cords' pull along the axis {fz} N, mu N {} N", 0.3 * n);
        assert!(n > 0.0 && fz > 0.3 * n, "{fz} {n}");
        assert!((f + 0.3 * n).abs() <= 1e-12 * n, "{f} {n}");
    }

    /// Rung K.6: a sleeve's slack is `twist_slack` named by its segment.
    /// `sleeve_bunch`'s three sleeves (four segments each), whose last
    /// segments go slack as their tips retreat or their ring feeds them:
    /// each (cable, segment)'s events are its frames' spells (a frame whose
    /// strain is below zero after one whose is not), each at the spell's
    /// first frame on the segment's first node's body, its `segment` the
    /// segment's index and its `slack` that frame's rest less length.
    #[test]
    fn a_sleeves_slack_is_one_event_a_spell_named_by_its_segment() {
        type Seg = (f64, String, usize, bool, f64, String);
        let sc = ladder("sleeve_bunch", |t| t);
        let mut mon = RouteMonitor::new(&sc).unwrap();
        // (t, cable, segment, slack?, rest less length, the segment's first node's body)
        let mut frames: Vec<Vec<Seg>> = Vec::new();
        let run = involve_tendon::run::run_with(&sc, None, None, &mut |sol, last| {
            mon.check(sol, 0.0, last);
            let md = &sol.model;
            let mut row = Vec::new();
            for (c, sg) in md.cables.iter().zip(&sol.last.segs) {
                let sl = c.sleeve.as_ref().unwrap();
                for j in 0..c.k {
                    row.push((
                        sol.t,
                        c.name.clone(),
                        j,
                        sg.l0[j] - sg.ell[j]
                            > involve_tendon::run::sleeve_slack_tol(c, j, sg.ell[j], md.newton_tol),
                        sg.l0[j] - sg.ell[j],
                        md.bodies[sl.bodies[j]].name.clone(),
                    ));
                }
            }
            frames.push(row);
        })
        .unwrap();
        assert!(run.error.is_none(), "{:?}", run.error);
        let mut want = Vec::new();
        for (i, row) in frames.iter().enumerate() {
            for (m, f) in row.iter().enumerate() {
                if f.3 && (i == 0 || !frames[i - 1][m].3) {
                    want.push(f.clone());
                }
            }
        }
        let got: Vec<&Event> = mon
            .events
            .iter()
            .filter(|e| e.monitor == "twist_slack")
            .collect();
        for e in &got {
            println!("{} {} {}", e.t, e.place(), e.values());
        }
        assert!(!want.is_empty(), "the bunch goes slack");
        assert_eq!(got.len(), want.len(), "{got:?}");
        for f in &want {
            let e = got
                .iter()
                .find(|e| {
                    e.t.to_bits() == f.0.to_bits()
                        && e.cable.as_deref() == Some(f.1.as_str())
                        && e.get("segment") == Some(&Value::Int(i64::try_from(f.2).unwrap()))
                })
                .unwrap_or_else(|| panic!("no event for {f:?}"));
            assert_eq!(e.body.as_deref(), Some(f.5.as_str()));
            assert_eq!(e.get("slack"), Some(&Value::Float(f.4)));
        }
    }

    /// Rung U.5's `coupling_band` on `coupling_backlash`'s run (U.1's
    /// `backlash_reversal`: a driven hinge on an angle table through a mesh
    /// of backlash 0.05 rad, the band centred at the lay): an event a
    /// reversal of the drive's table, each at the first frame the teeth
    /// stand at the far edge (`coupling_edge`), naming the coupling on the
    /// driven body, its d at that edge (within the row's own resolution,
    /// `run::coupling_edge_tol`, which the monitor reads) and its force: since
    /// rung AI.7's determined-row rule the catch step's force carries the
    /// impulse that brings the driven up to the driver's rate plus the drag
    /// (on the case, -0.006 = 0.004 + 0.002), still against the edge's side;
    /// the first edge the teeth reach from the lay is no crossing.  The reversals
    /// are counted from the table (a change of its slope's sign), so the
    /// case's one turn gives one event, and a table turned twice
    /// (forward, back, forward) two, upper then lower.  At backlash 0 the
    /// same runs raise none.
    #[test]
    fn coupling_band_is_one_event_a_reversal_and_none_at_backlash_zero() {
        // the case's table and one turned twice, as rows: the scene's text is built from them
        const ONCE: [(f64, f64); 3] = [(0.0, 0.0), (1.0, 1.0), (2.2, 0.4)];
        const TWICE: [(f64, f64); 4] = [(0.0, 0.0), (1.0, 1.0), (1.6, 0.4), (2.4, 1.0)];
        const BAND: &str = r#""backlash": 0.05"#;
        let text = |rows: &[(f64, f64)]| {
            let r: Vec<String> = rows.iter().map(|(t, q)| format!("[{t}, {q}]")).collect();
            format!(r#""angle": [{}]"#, r.join(", "))
        };
        let reversals = |rows: &[(f64, f64)]| {
            let slopes: Vec<f64> = rows.windows(2).map(|w| w[1].1 - w[0].1).collect();
            slopes
                .windows(2)
                .filter(|w| w[0].signum() != w[1].signum())
                .count()
        };
        let table = text(&ONCE);
        let watch = |tab: &str, band: &str| {
            let sc = ladder("coupling_backlash", |t| {
                assert!(t.contains(&table) && t.contains(BAND), "the case's scene");
                t.replace(&table, tab).replace(BAND, band)
            });
            let mut mon = RouteMonitor::new(&sc).unwrap();
            let mut frames: Vec<(f64, Option<i8>, f64, f64, f64)> = Vec::new();
            let run = involve_tendon::run::run_with(&sc, None, None, &mut |sol, last| {
                mon.check(sol, 0.0, last);
                frames.push((
                    sol.t,
                    involve_tendon::run::coupling_edge(sol, 0),
                    involve_tendon::run::coupling_d(sol, 0),
                    sol.lc[0],
                    involve_tendon::run::coupling_edge_tol(sol, 0),
                ));
            })
            .unwrap();
            assert!(run.error.is_none(), "{:?}", run.error);
            let ev: Vec<Event> = mon
                .events
                .into_iter()
                .filter(|e| e.monitor == "coupling_band")
                .collect();
            (ev, frames)
        };
        for rows in [&ONCE[..], &TWICE[..]] {
            let n = reversals(rows);
            let (ev, frames) = watch(&text(rows), BAND);
            for e in &ev {
                println!("{n} reversal(s): {} {} {}", e.t, e.place(), e.values());
            }
            assert_eq!(ev.len(), n, "{ev:?}");
            // each at the first frame at the edge opposite the last one stood at
            let mut last = None;
            let mut want = Vec::new();
            for f in &frames {
                if let Some(edge) = f.1 {
                    if last == Some(-edge) {
                        want.push(*f);
                    }
                    last = Some(edge);
                }
            }
            assert_eq!(want.len(), n);
            // the band's half width, the case's backlash over two
            let beta = ladder("coupling_backlash", |t| t)
                .tendons
                .map_or(f64::NAN, |td| td.couplings[0].backlash / 2.0);
            for (e, f) in ev.iter().zip(&want) {
                assert_eq!(e.t.to_bits(), f.0.to_bits(), "{e:?}");
                assert_eq!(e.place(), "Driven");
                assert_eq!(e.get("coupling"), Some(&Value::Str("mesh".into())));
                let edge = f.1.unwrap();
                assert_eq!(
                    e.get("edge"),
                    Some(&Value::Str(if edge > 0 { "upper" } else { "lower" }.into()))
                );
                assert_eq!(e.get("d"), Some(&Value::Float(f.2)));
                // at the edge within the row's own resolution (newton_tol x its gam), the
                // tolerance coupling_edge itself reads (the owner's ruling on AI.7)
                assert!((f.2 - f64::from(edge) * beta).abs() <= f.4, "{f:?}");
                // the teeth carry the driven up to its rate and against its drag: lam opposes the
                // edge's side
                assert_eq!(e.get("force"), Some(&Value::Float(f.3)));
                assert!(f.3 * f64::from(edge) < 0.0, "{f:?}");
            }
            if n == 2 {
                assert_eq!(ev[0].get("edge"), Some(&Value::Str("upper".into())));
                assert_eq!(ev[1].get("edge"), Some(&Value::Str("lower".into())));
            }
            let (none, frames) = watch(&text(rows), r#""backlash": 0"#);
            assert!(none.is_empty(), "no band at backlash 0: {none:?}");
            assert!(frames.iter().all(|f| f.1.is_none()));
        }
    }

    /// Rung W.4's `loop_singular` (goal-v1.13.0's item 5) through a change
    /// point: the `parallelogram` ladder case (crank and rocker of one
    /// length, the coupler as long as the ground), its crank driven by its
    /// table from upright through a half turn and more at a steady rate, so
    /// it passes the flat pose (crank, coupler and rocker on the ground's
    /// line, at a quarter turn) where its branch and the antiparallelogram's
    /// meet.  There the rows over the two free coordinates (coupler and
    /// rocker) lose rank: one event, on the coupler (the pin's `body_a`),
    /// naming the pin, at the first of the steps whose scaled sigma (read
    /// at every step through the step hook) is under the bound, those
    /// steps one run about the flat pose; every step a tenth of a radian or
    /// more from it is above the bound.  The spell is shorter than an
    /// output interval (asserted), so only the step watch sees it.  The
    /// case as the ladder has it (a quarter turn either way of upright)
    /// raises none, its least sigma above the bound.
    #[test]
    fn loop_singular_is_one_event_through_a_change_point() {
        const TABLE: &str = r#""angle": [[0, 0], [1, -0.7853981633974483], [2, 0.39269908169872414], [3, 0.7853981633974483]]"#;
        // a steady turn of OMEGA rad/s for DURATION s, past the flat pose at a quarter turn
        const OMEGA: f64 = 2.0;
        const DURATION: f64 = 1.0;
        let flat = std::f64::consts::FRAC_PI_2;
        assert!(
            OMEGA * DURATION > flat + 0.1,
            "the drive passes the flat pose"
        );
        let sc_rate = || ladder("parallelogram", |t| t).scenario.output_rate;
        // the run's events, and at every clock step its time, crank angle and loop's sigma, and
        // the loop's bound (the watch's own measure, read from the step hook)
        let watch = |edit: &dyn Fn(String) -> String| {
            let sc = ladder("parallelogram", |t| {
                assert!(t.contains(TABLE), "the case's table");
                edit(t)
            });
            let mut mon = RouteMonitor::new(&sc).unwrap();
            let mut steps: Vec<(f64, f64, f64, f64)> = Vec::new();
            let run = involve_tendon::prepare(&sc, None, None).unwrap().run(
                &mut |sol, last| {
                    mon.check(sol, 0.0, last);
                },
                &mut |sol| {
                    let w = &sol.loop_watch;
                    let s = w.sigmas(&sol.model, &sol.last.joints, sol.t)[0];
                    steps.push((sol.t, sol.q[0], s, w.sets[0].bound));
                    None
                },
            );
            assert!(run.error.is_none(), "{:?}", run.error);
            let ev: Vec<Event> = mon
                .events
                .into_iter()
                .filter(|e| e.monitor == "loop_singular")
                .collect();
            (ev, steps)
        };
        let (none, steps) = watch(&|t| t);
        assert!(none.is_empty(), "the ladder's stroke: {none:?}");
        let least = steps.iter().map(|f| f.2).fold(f64::INFINITY, f64::min);
        println!(
            "the ladder's stroke: least sigma {least:e} against {:e}",
            steps[0].3
        );
        assert!(least > steps[0].3);
        let (ev, steps) = watch(&|t: String| {
            assert!(t.contains(r#""duration": 3"#), "the case's duration");
            t.replace(
                TABLE,
                &format!(r#""angle": [[0, 0], [{DURATION}, {}]]"#, OMEGA * DURATION),
            )
            .replace(r#""duration": 3"#, &format!(r#""duration": {DURATION}"#))
        });
        for e in &ev {
            println!("{} {} {}", e.t, e.place(), e.values());
        }
        assert_eq!(ev.len(), 1, "{ev:?}");
        let e = &ev[0];
        assert_eq!(e.place(), "Coupler");
        assert!(
            e.values().starts_with("pins=coupler_rocker sigma=")
                && e.values().contains(" bound=")
                && e.values().ends_with(" least_norm=False"),
            "{}",
            e.values()
        );
        let bound = steps[0].3;
        // the spell as the steps see it: the steps under the bound are one run about the flat
        // pose, and the event is at the first of them, its sigma that step's
        let under: Vec<usize> = (0..steps.len()).filter(|&k| steps[k].2 < bound).collect();
        let (Some(&first), Some(&end)) = (under.first(), under.last()) else {
            panic!("no step under the bound")
        };
        println!(
            "{} steps under the bound {bound:e}, from {} s (crank {} rad) to {} s (crank {} rad); \
             the flat pose at {flat} rad",
            under.len(),
            steps[first].0,
            steps[first].1,
            steps[end].0,
            steps[end].1
        );
        assert_eq!(end - first + 1, under.len(), "one run of steps");
        let interval = 1.0 / sc_rate();
        assert!(
            steps[end].0 - steps[first].0 < interval,
            "the spell inside an output interval of {interval} s"
        );
        assert_eq!(e.t.to_bits(), steps[first].0.to_bits());
        let Some((_, Value::Float(sigma))) = e.detail.iter().find(|d| d.0 == "sigma") else {
            panic!("no sigma")
        };
        assert_eq!(sigma.to_bits(), steps[first].2.to_bits());
        assert!(
            steps[first].1 < flat && flat < steps[end].1,
            "about the flat pose"
        );
        for f in &steps {
            if (f.1 - flat).abs() >= 0.1 {
                assert!(f.2 > bound, "a tenth of a radian from the flat pose: {f:?}");
            }
        }
    }

    /// Rung W.4, attempt 4 (its verifier's defect 1): a spell found at a
    /// step after the run's last output frame is the run's event when the
    /// run ends there.  The `parallelogram` change point of
    /// [`loop_singular_is_one_event_through_a_change_point`], stopped by the
    /// step hook at the step its spell begins (between two frames, asserted):
    /// the run is stopped, no frame follows, and the event is there, at that
    /// step's time, through the run's closing call; nothing else is judged
    /// at it (the closing call's events are the spells alone).
    #[test]
    fn a_spell_after_the_last_frame_is_the_stopped_runs_event() {
        const TABLE: &str = r#""angle": [[0, 0], [1, -0.7853981633974483], [2, 0.39269908169872414], [3, 0.7853981633974483]]"#;
        let sc = ladder("parallelogram", |t| {
            assert!(t.contains(TABLE), "the case's table");
            assert!(t.contains(r#""duration": 3"#), "the case's duration");
            t.replace(TABLE, r#""angle": [[0, 0], [1, 2]]"#)
                .replace(r#""duration": 3"#, r#""duration": 1"#)
        });
        let rate = sc.scenario.output_rate;
        let mut mon = RouteMonitor::new(&sc).unwrap();
        let mut frames = Vec::new();
        let mut at = None;
        let run = involve_tendon::prepare(&sc, None, None).unwrap().run(
            &mut |sol, last| {
                let before = mon.events.len();
                mon.check(sol, 0.0, last);
                frames.push((sol.t, sol.loop_watch.closing, mon.events.len() - before));
            },
            &mut |sol| {
                if sol.loop_watch.spells.is_empty() {
                    return None;
                }
                at = Some(sol.t);
                Some("the spell began".into())
            },
        );
        let Some(t) = at else { panic!("no spell") };
        println!("stopped at {t} s; calls {frames:?}");
        let stopped = run.stopped.as_ref().map(|s| s.t);
        assert_eq!(stopped, Some(t), "the run stopped at the spell's step");
        // between frames: the step is not on the output grid
        assert!(((t * rate).round() / rate - t).abs() > 1e-9, "{t}");
        let ev: Vec<&Event> = mon
            .events
            .iter()
            .filter(|e| e.monitor == "loop_singular")
            .collect();
        assert_eq!(ev.len(), 1, "{:?}", mon.events);
        assert_eq!(ev[0].t.to_bits(), t.to_bits());
        assert_eq!(ev[0].place(), "Coupler");
        // the closing call is the last, past every frame, and brought the spell alone
        let Some(&(tc, closing, new)) = frames.last() else {
            panic!("no call")
        };
        assert!(
            closing && new == 1 && tc.to_bits() == t.to_bits(),
            "{frames:?}"
        );
        assert!(frames[..frames.len() - 1].iter().all(|f| !f.1 && f.0 < t));
        assert!(!run.solver.loop_watch.closing, "reset after the call");
        assert_eq!(mon.events.len(), 1, "{:?}", mon.events);
    }

    /// A ladder case's text (`tests/cases/<case>/scene.json`), on one line
    /// (`json.dumps`'s defaults), each object `{"key": value, ...}`: rung
    /// AN.6 wrote the cases a field to a line, and the tests' edits name a
    /// field beside its neighbour.
    fn case_text(case: &str) -> String {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/cases")
            .join(case)
            .join("scene.json");
        let doc = involve_scene::json::loads(&std::fs::read_to_string(p).unwrap()).unwrap();
        involve_scene::json::dumps(&doc, &involve_scene::json::DumpOptions::compact())
    }

    fn case_scene(text: &str) -> involve_scene::Scene {
        let sc = involve_scene::Scene::parse(text, None).unwrap();
        sc.validate().unwrap();
        sc
    }

    fn detail(e: &Event, k: &str) -> Option<Value> {
        e.detail
            .iter()
            .find(|(n, _)| n == k)
            .map(|(_, v)| v.clone())
    }

    /// Rung Y.6's `contact_close` and `contact_open`: the ladder's pin in
    /// its slot (`contact_pin_slot`: a driver's pin in a follower's bore
    /// with 0.5 mm of clearance, R - r, the driver turned on an angle table
    /// that reverses at 0.5 s, the follower held by a drag).  The pin bears
    /// on the forward wall from the first step (its force from 0 at frame
    /// 0), lets go at the reversal and crosses the dead travel 2 (R - r),
    /// then bears on the other wall: close, open, close, each once, on the
    /// driver (`body_a`), nothing past.  Each close carries its normal and
    /// friction forces (the pin's friction rows are null rows, Y.4: 0).
    #[test]
    fn contact_close_and_open_are_one_event_a_spell() {
        let ev = events(&case_scene(&case_text("contact_pin_slot")));
        let kinds: Vec<&str> = ev.iter().map(|e| e.monitor.as_str()).collect();
        assert_eq!(
            kinds,
            ["contact_close", "contact_open", "contact_close"],
            "{ev:?}"
        );
        for e in &ev {
            assert_eq!(e.body.as_deref(), Some("Driver"));
            assert_eq!(detail(e, "contact"), Some(Value::Str("pin_in_slot".into())));
        }
        let (close, open, back) = (&ev[0], &ev[1], &ev[2]);
        // the first frame after 0 (the scene's 1000 frames a second)
        assert!((close.t - 1e-3).abs() <= 1e-12, "{close:?}");
        assert!(open.t > 0.5 && back.t > open.t, "{ev:?}");
        for e in [close, back] {
            let n = detail(e, "normal").and_then(|v| v.as_f64()).unwrap();
            let g = detail(e, "gap").and_then(|v| v.as_f64()).unwrap();
            assert!(n > 0.0 && g.abs() <= 1e-9, "{e:?}");
            assert_eq!(detail(e, "friction"), Some(Value::Float(0.0)), "{e:?}");
        }
        // open: the gap opened, no force named
        let g = detail(open, "gap").and_then(|v| v.as_f64()).unwrap();
        assert!(g > 0.0 && g < 1e-3, "{open:?}");
        assert_eq!(detail(open, "normal"), None);
        println!(
            "pin_in_slot: close at {} s, open at {} s (gap {g:e} m), close at {} s",
            close.t, open.t, back.t
        );
    }

    /// One contact's frames through [`RouteMonitor::contact_spell`] (rung
    /// AF.2), its normal force `column[i]` at frame i (output interval 1 ms)
    /// and its gap 17.6 mm open, as issue 0011's spurious pair read, at the
    /// binary's default `newton_tol`: the events it writes.
    fn spells(column: &[f64]) -> Vec<Event> {
        let mut mon = RouteMonitor::new(&hung("")).unwrap();
        for (i, &n) in column.iter().enumerate() {
            let at = ContactAt {
                contact: "seat",
                body: "Gate",
                gap: 0.0176,
                normal: n,
                friction: 0.0,
            };
            #[expect(clippy::cast_precision_loss, reason = "a frame index")]
            let t = i as f64 * 1e-3;
            let zero = involve_tendon::solver::contact_force_tol(involve_geom::consts::NEWTON_TOL);
            mon.contact_spell(0, t, zero, &at);
        }
        mon.events
    }

    /// Rung AF.2 (1.21.1's item 1): a contact's normal force at the
    /// solver's zero, a column of 1e-20 N (issue 0011's cam dispenser closed
    /// and opened a spell a frame apart at 3.7e-20 N with its gap open by
    /// 17.6 mm), writes no event, nor does one at the tolerance itself
    /// (`contact_force_tol`: `newton_tol / CONTACT_OPEN_SCALE`, the force an
    /// open contact's converged row is zero to).  Before AF.2 the rule was
    /// `n > 0.0` and the 1e-20 N column wrote a close at its first frame.
    #[test]
    fn a_contacts_force_at_the_solvers_zero_writes_no_event() {
        let tol = involve_tendon::solver::contact_force_tol(involve_geom::consts::NEWTON_TOL);
        let zero = [0.0, 1e-20, 1e-20, 1e-20, 0.0, 1e-20, 0.0];
        let ev = spells(&zero);
        assert!(ev.is_empty(), "{ev:?}");
        let at = [0.0, tol, tol, 0.0];
        let ev = spells(&at);
        assert!(ev.is_empty(), "{ev:?}");
        println!("1e-20 N and {tol:e} N (the tolerance): no event");
    }

    /// Rung AF.2: a force above the tolerance (twice it, then a real load of
    /// a million times it) closes once and, back at the solver's zero, opens
    /// once, the close carrying its normal.
    #[test]
    fn a_contacts_force_above_the_tolerance_closes_and_opens_once() {
        let tol = involve_tendon::solver::contact_force_tol(involve_geom::consts::NEWTON_TOL);
        let column = [0.0, 1e-20, 2.0 * tol, 1e6 * tol, 2.0 * tol, 1e-20, 0.0];
        let ev = spells(&column);
        let kinds: Vec<&str> = ev.iter().map(|e| e.monitor.as_str()).collect();
        assert_eq!(kinds, ["contact_close", "contact_open"], "{ev:?}");
        assert_eq!(detail(&ev[0], "normal"), Some(Value::Float(2.0 * tol)));
        assert!((ev[0].t - 2e-3).abs() <= 1e-15, "{ev:?}");
        assert!((ev[1].t - 5e-3).abs() <= 1e-15, "{ev:?}");
        assert_eq!(detail(&ev[1], "normal"), None);
        println!(
            "{:?}",
            ev.iter()
                .map(|e| (e.t, e.monitor.as_str()))
                .collect::<Vec<_>>()
        );
    }

    /// Rung Y.6's `contact_past`: `contact_lever_hold` (a lever's tip on a
    /// block's top, the lever's motor pressing it down) with the block
    /// raised 1.5 um into the tip at the scene's pose, past `STOP_PAST`:
    /// one event at frame 0 with the gap, as `joint_past_stop` is, on the
    /// lever (`body_a`), before its close; 0.5 um, within it, none.
    #[test]
    fn contact_past_is_one_event_below_stop_past() {
        let at = r#""position": [0.06, 0, -0.01]"#;
        let raised = |z: &str| {
            let t = case_text("contact_lever_hold");
            assert!(t.contains(at));
            case_scene(&t.replacen(at, &format!(r#""position": [0.06, 0, {z}]"#), 1))
        };
        let ev = events(&raised("-0.0099985"));
        let past: Vec<&Event> = ev.iter().filter(|e| e.monitor == "contact_past").collect();
        assert_eq!(past.len(), 1, "{ev:?}");
        assert_eq!(past[0].t.to_bits(), 0, "at frame 0");
        assert_eq!(past[0].body.as_deref(), Some("Lever"));
        let g = detail(past[0], "gap").and_then(|v| v.as_f64()).unwrap();
        assert!((g + 1.5e-6).abs() <= 1e-12, "{g}");
        assert_eq!(ev[0].monitor, "contact_past", "{ev:?}");
        let within = events(&raised("-0.0099995"));
        assert!(
            within.iter().all(|e| e.monitor != "contact_past"),
            "{within:?}"
        );
        // the lever pressed on from the first step: closed once in each
        for e in [&ev, &within] {
            let closes = e.iter().filter(|x| x.monitor == "contact_close").count();
            assert_eq!(closes, 1, "{e:?}");
        }
    }

    /// The events of a run of `sc` with the solver's law spells beside them
    /// (rung Z.5): the run's own record of each spell's step.
    fn law_run(sc: &involve_scene::Scene) -> (Vec<Event>, involve_tendon::run::Run) {
        let mut mon = RouteMonitor::new(sc).unwrap();
        let run = involve_tendon::run::run_with(sc, None, None, &mut |sol, last| {
            mon.check(sol, 0.0, last);
        })
        .unwrap();
        assert!(run.error.is_none(), "{:?}", run.error);
        (mon.events, run)
    }

    fn law_events<'a>(ev: &'a [Event], kind: &str) -> Vec<&'a Event> {
        ev.iter().filter(|e| e.monitor == kind).collect()
    }

    /// Rung Z.5's `law_open` and `law_close` on the ladder's `cam_liftoff`
    /// (two cams turned at `(1 -+ eps) omega*` on one table, each with its
    /// spring-returned follower): the slow follower rides its cam the whole
    /// half turn, no event; the fast one lifts off near the rise's top
    /// (theta* = pi / 2, the case's derivation) and lands again, its events
    /// one a spell, alternating open then close, on its follower, each at
    /// the time and `q_a` of the solver's own spell (found at the step, not
    /// at a frame), and as many as the run's `law_opens` and `law_closes`
    /// count; a table without a period has no tooth (None).
    #[test]
    fn law_open_and_close_are_one_event_a_spell_at_the_step() {
        let (ev, run) = law_run(&case_scene(&case_text("cam_liftoff")));
        let laws = run.solver.model.laws.iter().map(|l| l.name.as_str());
        assert_eq!(laws.collect::<Vec<_>>(), ["slow", "fast"]);
        let of = |e: &Event| match detail(e, "law") {
            Some(Value::Str(s)) => s,
            other => panic!("{e:?}: {other:?}"),
        };
        let kinds: Vec<&Event> = ev
            .iter()
            .filter(|e| e.monitor.starts_with("law_"))
            .collect();
        assert!(!kinds.is_empty(), "{ev:?}");
        assert!(kinds.iter().all(|e| of(e) == "fast"), "{kinds:?}");
        assert!(law_events(&ev, "law_past").is_empty(), "{ev:?}");
        let spells = &run.solver.law_watch.spells;
        assert_eq!(kinds.len(), spells.len(), "{kinds:?} {spells:?}");
        for (k, (e, sp)) in kinds.iter().zip(spells).enumerate() {
            let open = k % 2 == 0;
            assert_eq!(sp.open, open, "{spells:?}");
            assert_eq!(e.monitor, if open { "law_open" } else { "law_close" });
            assert_eq!(e.body.as_deref(), Some("Fast"));
            assert_eq!(e.t.to_bits(), sp.t.to_bits(), "{e:?} {sp:?}");
            assert_eq!(detail(e, "q_a"), Some(Value::Float(sp.q_a)));
            assert_eq!(
                detail(e, "tooth"),
                if open { None } else { Some(Value::None) },
                "{e:?}"
            );
        }
        // the first lift-off before the rise's top, within Z.4's ladder tolerance of it
        let first = detail(kinds[0], "q_a").and_then(|v| v.as_f64()).unwrap();
        let top = std::f64::consts::FRAC_PI_2;
        assert!(first < top && top - first < 0.192, "{first}");
        let lf = run.laws.last().unwrap();
        // the columns count as f64 (tendon.npz's): a count is exact in one
        let count = |kind: &str| law_events(&ev, kind).len();
        let counted = |k: usize| (lf.opens[k].to_bits(), lf.closes[k].to_bits());
        #[expect(clippy::cast_precision_loss, reason = "a few events, exact in an f64")]
        let as_f = |n: usize| (n as f64).to_bits();
        assert_eq!(
            counted(1),
            (as_f(count("law_open")), as_f(count("law_close")))
        );
        assert_eq!(counted(0), (as_f(0), as_f(0)));
        println!(
            "cam_liftoff: {} law_open, {} law_close on Fast; first open at q_a = {first} rad, t = \
             {} s",
            count("law_open"),
            count("law_close"),
            kinds[0].t
        );
    }

    /// Rung Z.5, attempt 2 (its first verify's question 2): events.csv is
    /// in time order in a run with both a loop and a law, whose spells are
    /// found at their steps and so between frames.  The `parallelogram`
    /// change point (its crank turned steadily past the flat pose, as
    /// [`loop_singular_is_one_event_through_a_change_point`] does) beside
    /// `cam_liftoff`'s fast cam and follower (copied from the case, the cam
    /// turned faster still, so its follower lifts off and lands early in
    /// the run), at one frame a second: the law's open and close come
    /// before the loop's spell between the same two frames, and each event
    /// is at or after the one before it.  Red without the sort: the
    /// loops' spells were pushed before the laws'.
    #[test]
    fn a_law_spell_before_a_loop_spell_between_two_frames_is_written_first() {
        use involve_scene::json::{DumpOptions, Json, dumps, loads};
        const TABLE: &str = r#""angle": [[0, 0], [1, -0.7853981633974483], [2, 0.39269908169872414], [3, 0.7853981633974483]]"#;
        fn field<'a>(j: &'a mut Json, k: &str) -> &'a mut Json {
            let Json::Object(v) = j else {
                panic!("an object: {j:?}")
            };
            if !v.iter().any(|(n, _)| n == k) {
                v.push((k.to_string(), Json::Array(Vec::new())));
            }
            &mut v.iter_mut().find(|(n, _)| n == k).unwrap().1
        }
        fn items(j: &mut Json) -> &mut Vec<Json> {
            let Json::Array(v) = j else {
                panic!("an array: {j:?}")
            };
            v
        }
        let named = |j: &Json, name: &str| j.get("name").and_then(Json::as_str) == Some(name);
        let text = case_text("parallelogram");
        assert!(text.contains(TABLE), "the case's table");
        assert!(
            text.contains(r#""duration": 3"#) && text.contains(r#""output_rate": 100"#),
            "the case's duration and rate"
        );
        let text = text
            .replace(TABLE, r#""angle": [[0, 0], [1, 2]]"#)
            .replace(r#""duration": 3"#, r#""duration": 1"#)
            .replace(r#""output_rate": 100"#, r#""output_rate": 1"#);
        let mut doc = loads(&text).unwrap();
        let mut cam = loads(&case_text("cam_liftoff")).unwrap();
        let fast = |j: &mut Json, key: &str, name: &str| {
            items(field(j, key))
                .iter()
                .find(|b| named(b, name))
                .cloned()
                .unwrap()
        };
        let bodies = [
            fast(&mut cam, "bodies", "CamFast"),
            fast(&mut cam, "bodies", "Fast"),
        ];
        // the springs and laws top-level sections since rung AN.6's version 19
        let spring = fast(&mut cam, "springs", "fast_return");
        let law = fast(&mut cam, "laws", "fast");
        let mut drive = items(field(&mut cam, "drives"))
            .iter()
            .find(|d| d.get("body").and_then(Json::as_str) == Some("CamFast"))
            .cloned()
            .unwrap();
        // a half turn in 0.04 s, 78.5 rad/s: past the case's own fast rate, so it lifts off
        *field(&mut drive, "angle") = loads(&format!(
            "[[0, 0], [0.02, {}], [0.04, {}]]",
            std::f64::consts::FRAC_PI_2,
            std::f64::consts::PI
        ))
        .unwrap();
        // the copied spring's `body_b` is the cam case's Frame, which `parallelogram` lost with
        // its stay (rung AN.6's migrate dropped the tie and the Frame and Anchor only it named):
        // the Frame copied too, first as it was laid before
        assert!(
            !items(field(&mut doc, "bodies"))
                .iter()
                .any(|b| named(b, "Frame")),
            "parallelogram's bodies"
        );
        let frame = fast(&mut cam, "bodies", "Frame");
        items(field(&mut doc, "bodies")).insert(0, frame);
        items(field(&mut doc, "bodies")).extend(bodies);
        items(field(&mut doc, "drives")).push(drive);
        items(field(&mut doc, "springs")).push(spring);
        items(field(&mut doc, "laws")).push(law);
        let sc = case_scene(&dumps(&doc, &DumpOptions::scene()));
        let (ev, run) = law_run(&sc);
        for e in &ev {
            println!("{} {} {} {}", e.t, e.monitor, e.place(), e.values());
        }
        let first = |kind: &str| {
            ev.iter()
                .position(|e| e.monitor == kind)
                .unwrap_or_else(|| panic!("no {kind}: {ev:?}"))
        };
        let (open, close, singular) = (
            first("law_open"),
            first("law_close"),
            first("loop_singular"),
        );
        // all three between the first two frames (0 and 1 s), the law's before the loop's
        assert!(
            ev[singular].t < 1.0 && ev[singular].t > ev[close].t,
            "{ev:?}"
        );
        assert!(open < close && close < singular, "{ev:?}");
        assert!(
            ev.windows(2).all(|w| w[0].t <= w[1].t),
            "in time order: {ev:?}"
        );
        assert!(run.error.is_none());
    }

    /// Rung Z.5's `law_close` and its `tooth` on the ladder's
    /// `ratchet_clicks` (a wheel of z = 12 teeth driven forward two whole
    /// turns, the pawl riding on its weight): the pawl clicks n z = 24
    /// times (Z.0's count, held by the ladder), each a `law_close` after a
    /// `law_open`, and each click lands on the next tooth: the `tooth`s are
    /// 24 consecutive whole numbers, one a click.  At a tenth of the output
    /// rate (`ratchet_clicks_tenth`) the events are the same rows: found at
    /// the step, not at the frames.
    #[test]
    fn a_pawls_clicks_are_law_closes_each_on_the_next_tooth() {
        let (ev, run) = law_run(&case_scene(&case_text("ratchet_clicks")));
        let z = 12;
        let turns = 2;
        let closes = law_events(&ev, "law_close");
        let opens = law_events(&ev, "law_open");
        assert_eq!(closes.len(), turns * z, "{ev:?}");
        assert_eq!(opens.len(), closes.len(), "{ev:?}");
        let teeth: Vec<i64> = closes
            .iter()
            .map(|e| match detail(e, "tooth") {
                Some(Value::Int(n)) => n,
                other => panic!("{e:?}: {other:?}"),
            })
            .collect();
        for w in teeth.windows(2) {
            assert_eq!(w[1], w[0] + 1, "{teeth:?}");
        }
        // each close after its open
        let law: Vec<&Event> = ev
            .iter()
            .filter(|e| e.monitor.starts_with("law_"))
            .collect();
        for pair in law.chunks(2) {
            assert_eq!(pair[0].monitor, "law_open", "{law:?}");
            assert_eq!(pair[1].monitor, "law_close", "{law:?}");
            assert!(pair[1].t > pair[0].t);
        }
        let body = &run.solver.model.bodies[run.solver.model.laws[0].bodies.1].name;
        assert!(law.iter().all(|e| e.body.as_ref() == Some(body)), "{law:?}");
        let (slow_rate, _) = law_run(&case_scene(&case_text("ratchet_clicks_tenth")));
        // the same rows: each at the same step (its time to the run's clock's rounding, the two
        // rates' frames reckoning t apart by an ulp: 0.688 against 0.6880000000000001) and on
        // the same tooth
        let rows = |v: &[Event]| -> Vec<(String, String, Option<Value>, f64, f64)> {
            v.iter()
                .filter(|e| e.monitor.starts_with("law_"))
                .map(|e| {
                    let qa = detail(e, "q_a").and_then(|v| v.as_f64()).unwrap();
                    (
                        e.monitor.clone(),
                        format!("{:.9}", e.t),
                        detail(e, "tooth"),
                        e.t,
                        qa,
                    )
                })
                .collect()
        };
        let (a, b) = (rows(&ev), rows(&slow_rate));
        assert_eq!(a.len(), b.len());
        for (x, y) in a.iter().zip(&b) {
            assert_eq!((&x.0, &x.1, &x.2), (&y.0, &y.1, &y.2), "{x:?} {y:?}");
            assert!(
                (x.3 - y.3).abs() <= 1e-12 && (x.4 - y.4).abs() <= 1e-12,
                "{x:?} {y:?}"
            );
        }
        println!(
            "ratchet_clicks: {} clicks, teeth {} to {}; the same {} rows at a tenth of the rate",
            closes.len(),
            teeth[0],
            teeth[teeth.len() - 1],
            law.len()
        );
    }

    /// Rung Z.5's `law_past`, the stop's rule: `cam_lift` with its table's
    /// first row raised 2 um, so the follower is laid 2 um past its table
    /// (its gap -2e-6 m, below `-STOP_PAST`): one event at frame 0 with the
    /// gap, on the follower, and none again once the step has pushed it out;
    /// raised 0.5 um, within `STOP_PAST`, none.
    #[test]
    fn law_past_is_one_event_below_stop_past() {
        let (head, row) = ("\"profile\": [", "[0, 0],");
        let raised = |y: &str| {
            let t = case_text("cam_lift");
            let at = t.find(head).unwrap() + head.len();
            assert!(
                t[at..].trim_start().starts_with(row),
                "the table's first row"
            );
            let rest = t[at..].replacen(row, &format!("[0, {y}],"), 1);
            case_scene(&format!("{}{rest}", &t[..at]))
        };
        let (ev, _) = law_run(&raised("2e-6"));
        let past = law_events(&ev, "law_past");
        assert_eq!(past.len(), 1, "{ev:?}");
        assert_eq!(past[0].t.to_bits(), 0, "at frame 0");
        assert_eq!(past[0].body.as_deref(), Some("Follower"));
        assert_eq!(detail(past[0], "law"), Some(Value::Str("profile".into())));
        let g = detail(past[0], "gap").and_then(|v| v.as_f64()).unwrap();
        assert!((g + 2e-6).abs() <= 1e-15, "{g}");
        let (within, _) = law_run(&raised("5e-7"));
        assert!(law_events(&within, "law_past").is_empty(), "{within:?}");
    }

    /// Rung Z.5: a law's spell found at a step after the run's last output
    /// frame is the run's event when the run ends there, through the closing
    /// call the loops' spells take (W.4's precedent).  `ratchet_clicks`
    /// stopped by the step hook at the step its pawl first rides off a
    /// tooth (0.1655 s, between two of its 1000 frames a second, asserted):
    /// its `law_open` is there at that step's time, the closing call's only
    /// event.
    #[test]
    fn a_law_spell_after_the_last_frame_is_the_stopped_runs_event() {
        let sc = case_scene(&case_text("ratchet_clicks"));
        let rate = sc.scenario.output_rate;
        let mut mon = RouteMonitor::new(&sc).unwrap();
        let mut frames = Vec::new();
        let mut at = None;
        let run = involve_tendon::prepare(&sc, None, None).unwrap().run(
            &mut |sol, last| {
                let before = mon.events.len();
                mon.check(sol, 0.0, last);
                frames.push((sol.t, sol.loop_watch.closing, mon.events.len() - before));
            },
            &mut |sol| {
                if sol.law_watch.spells.is_empty() {
                    return None;
                }
                at = Some(sol.t);
                Some("the spell began".into())
            },
        );
        let Some(t) = at else { panic!("no spell") };
        assert_eq!(run.stopped.as_ref().map(|s| s.t), Some(t));
        assert!(((t * rate).round() / rate - t).abs() > 1e-9, "{t}");
        let ev = law_events(&mon.events, "law_open");
        assert_eq!(ev.len(), 1, "{:?}", mon.events);
        assert_eq!(ev[0].t.to_bits(), t.to_bits());
        let Some(&(tc, closing, new)) = frames.last() else {
            panic!("no call")
        };
        assert!(
            closing && new == 1 && tc.to_bits() == t.to_bits(),
            "{frames:?}"
        );
        assert!(frames[..frames.len() - 1].iter().all(|f| !f.1 && f.0 < t));
        assert!(!run.solver.loop_watch.closing, "reset after the call");
        assert_eq!(mon.events.len(), 1, "{:?}", mon.events);
        println!("ratchet_clicks stopped at {t} s: its law_open by the closing call");
    }

    /// A number of a ladder scene's JSON at `path` (object keys and array
    /// indices).
    fn number_at(j: &involve_scene::json::Json, path: &[&str]) -> f64 {
        use involve_scene::json::Json;
        let mut at = j;
        for k in path {
            at = match at {
                Json::Array(a) => &a[k.parse::<usize>().unwrap()],
                _ => at.get(k).unwrap(),
            };
        }
        at.as_f64().unwrap()
    }

    /// Rung AB.5's `route_slip` (goal-v1.18.0's item 4; the owner's ruling
    /// 6 (a)): `belt_slip`'s two belts, each two pulleys on fixed centres
    /// at `pretension` T0, Small's motor ramped to a duty under (`hold`) and
    /// over (`slip`) the capstan limit at rest.  The pulley that slips is
    /// the one with the smaller mu theta (AB.0-derive section 6): Small,
    /// theta = pi - 2 asin((r2 - r1) / C) from the scene's radii and
    /// centres.  `slip` raises exactly one event, a spell, on `slip` and
    /// Small's body, node 0, its `bound` e^(mu theta) of that theta, its
    /// `ratio` at it or past it, its `slide` the node's slide that frame;
    /// at its first frame the node's `slide` has moved and at the frame
    /// before it has not.  It comes no earlier than the derived onset,
    /// the time the ramp's stall torque reaches 2 T0 r1 (e - 1) / (e + 1)
    /// (a motor turning gives less than its stall torque, so the onset is
    /// at or after it).  `hold` raises none.
    #[test]
    fn route_slip_is_one_event_a_spell_at_the_derived_pulley_and_none_held() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/cases/belt_slip/scene.json");
        let text = std::fs::read_to_string(&path).unwrap();
        let doc = involve_scene::json::loads(&text).unwrap();
        let num = |at: &[&str]| number_at(&doc, at);
        let (r1, r2) = (
            num(&["cords", "1", "nodes", "0", "radius"]),
            num(&["cords", "1", "nodes", "1", "radius"]),
        );
        let c = num(&["bodies", "4", "position", "0"]) - num(&["bodies", "3", "position", "0"]);
        let mu = num(&["friction", "0", "2"]);
        let t0 = num(&["cords", "1", "pretension"]);
        let th1 = std::f64::consts::PI - 2.0 * ((r2 - r1) / c).asin();
        let th2 = std::f64::consts::PI + 2.0 * ((r2 - r1) / c).asin();
        assert!(mu * th1 < mu * th2, "Small has the smaller grip");
        let ex = (mu * th1).exp();
        let tau = 2.0 * t0 * r1 * (ex - 1.0) / (ex + 1.0);
        let stall = num(&["drives", "2", "stall_torque"]);
        let (t_ramp, u1) = (
            num(&["drives", "2", "duty", "1", "0"]),
            num(&["drives", "2", "duty", "1", "1"]),
        );
        let onset = t_ramp * tau / (stall * u1);
        let sc = involve_scene::Scene::parse(&text, None).unwrap();
        let mut mon = RouteMonitor::new(&sc).unwrap();
        // (t, the slip cord's node 0's slide, the smaller of its two segments' tensions)
        let mut frames: Vec<(f64, f64, f64)> = Vec::new();
        let run = involve_tendon::run::run_with(&sc, None, None, &mut |sol, last| {
            mon.check(sol, 0.0, last);
            let i = sol.model.cables[1].sidx[0];
            let p = &sol.last.segs[1].p;
            frames.push((sol.t, sol.s[i] - sol.s_lay[i], p[0].min(p[1])));
        })
        .unwrap();
        assert!(run.error.is_none(), "{:?}", run.error);
        let ev: Vec<&Event> = mon
            .events
            .iter()
            .filter(|e| e.monitor == "route_slip")
            .collect();
        assert_eq!(ev.len(), 1, "one spell, on the slip belt alone: {ev:?}");
        let e = ev[0];
        println!(
            "{} {} {}; the derived onset {onset:.6} s, bound e^(mu theta) {ex:.10}",
            e.t,
            e.place(),
            e.values()
        );
        assert_eq!(e.place(), "slip/SmallSlip");
        assert_eq!(e.get("node"), Some(&Value::Int(0)));
        let f = |k: &str| e.get(k).and_then(Value::as_f64).unwrap();
        assert!(
            (f("bound") - ex).abs() <= 1e-12 * ex,
            "{} against {ex}",
            f("bound")
        );
        assert!(e.t >= onset, "{} before the derived onset {onset}", e.t);
        let at = frames
            .iter()
            .position(|fr| fr.0.to_bits() == e.t.to_bits())
            .unwrap();
        // at the bound: the sliding row holds P_a - e P_b = drag ds to the solve's residual,
        // newton_tol (N), so the ratio is under e by at most newton_tol / T_low
        let under = run.solver.model.newton_tol / frames[at].2;
        println!(
            "ratio - bound = {:e}, within newton_tol / T_low = {under:e}",
            f("ratio") - f("bound")
        );
        assert!(
            f("ratio") >= f("bound") - under,
            "{} {}",
            f("ratio"),
            f("bound")
        );
        assert_eq!(f("slide").to_bits(), frames[at].1.to_bits());
        assert!(frames[at].1 > frames[at - 1].1, "it slid into the frame");
        assert_eq!(
            frames[at - 1].1.to_bits(),
            frames[0].1.to_bits(),
            "and not before"
        );
    }

    /// Rung AB.5, the owner's ruling 6 (a): `route_slip` is a closed cord's
    /// alone.  `capstan_slip`'s open cord runs over its post's wrap (its
    /// node's `slide` moves) and raises no `route_slip`.
    #[test]
    fn an_open_cords_slipping_capstan_raises_no_route_slip() {
        let sc = ladder("capstan_slip", |t| t);
        let mut mon = RouteMonitor::new(&sc).unwrap();
        let mut slid = 0.0f64;
        let run = involve_tendon::run::run_with(&sc, None, None, &mut |sol, last| {
            mon.check(sol, 0.0, last);
            let i = sol.model.cables[0].sidx[0];
            slid = slid.max((sol.s[i] - sol.s_lay[i]).abs());
        })
        .unwrap();
        assert!(run.error.is_none(), "{:?}", run.error);
        println!("capstan_slip's node slid {slid:e} m");
        assert!(slid > 1e-4, "the cord runs over the post: {slid:e} m");
        assert!(
            mon.events.iter().all(|e| e.monitor != "route_slip"),
            "{:?}",
            mon.events
        );
    }
}
