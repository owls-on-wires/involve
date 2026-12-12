//! The motor monitors (rung S.3, 1.3.0's item 6), as the particle
//! solver's `Monitors._motors` (rung P.5 of the Python engine) defines
//! them, checked at every output frame with the route monitor's events:
//!
//! - `motor_stall`: a motor whose duty (its table's value at the frame) is
//!   not 0 turning slower than its `stall_fraction` of the no-load speed
//!   times |duty|, continuously for its `stall_window`: the firmware's own
//!   stall (mk2's: no encoder progress for `stall_ms` while driven).  The
//!   spell starts at the first stalled frame and the event fires at the
//!   first frame at least `stall_window` after it, once a spell: a frame
//!   not stalled ends the spell and re-arms it.  Judged only for a drive
//!   with a `stall_window`.
//! - `motor_current`: a motor's current on its current line
//!   ([`involve_tendon::Solver::motor_current`]) above its `current.limit`,
//!   strictly; re-armed when it falls back to the limit or under it.
//!   Judged only for a drive with a current line and a limit.  A motor
//!   held at its `torque_limit` draws that torque's current exactly, so a
//!   limit declared at that current is never crossed; without a torque
//!   limit a stalled motor's current is `i_stall` only to rounding, and a
//!   limit declared at `i_stall` is passed by a rounding's width at frame
//!   after frame, an event each (as the particle solver's own definition
//!   does: rung S.4, S.3's verifier's fault 4).  The rating a run is
//!   judged against is declared, the driver's continuous current for one.
//!
//! The speed is the rate the motor's shaft turns at, the rate its line
//! reads: the joint's own rate `|v|` (rad/s; relative to its parent for a
//! hinge in a chain) and on a screw its rate of turn `|k v|`, k its turn
//! per metre ([`involve_tendon::model::Body::turn`]), never the travel's
//! m/s (rung AJ.2, GitHub #11: a screw lifting at 29 rad/s of turn moved
//! 0.0185 m/s, under a 1.5 rad/s threshold, and was called stalled); and
//! the torque the motor's own on its line
//! ([`involve_tendon::Solver::motor_applied`]; rung S.4: while a no-back
//! holds the joint, the hold's reaction is not the motor's torque, and a
//! false `motor_current` at duty 0 came of reading it).
//! A monitor sees only the frames: a stall shorter than a frame's
//! interval is caught only if a frame falls in it, so a run that must time
//! one finely writes more frames.  Each event's values, in this order:
//! `motor_stall` speed, threshold, noload (rad/s), duty, since, window (s),
//! torque (N m), current (A, NaN without a current line); `motor_current`
//! current, limit (A), torque (N m), duty, speed (rad/s).

use involve_tendon::Solver;

use crate::event::{Event, Value};

/// One motor's watch: its coordinate, its body, and the spell it is in.
#[derive(Clone, Debug)]
struct Watch {
    dof: usize,
    body: usize,
    /// When the stalled spell began (s), while it lasts.
    since: Option<f64>,
    /// The spell's event fired.
    stalled: bool,
    /// The current is over its limit.
    over: bool,
}

/// The motor monitors of one run: a watch for each motor drive.
#[derive(Clone, Debug, Default)]
pub struct MotorMonitor {
    watches: Option<Vec<Watch>>,
}

impl MotorMonitor {
    /// This frame's motor checks, each event pushed onto `events`.
    pub fn check(&mut self, sol: &Solver, events: &mut Vec<Event>) {
        let md = &sol.model;
        let watches = self.watches.get_or_insert_with(|| {
            md.bodies
                .iter()
                .filter_map(|b| {
                    let dof = b.dof()?;
                    md.motor[dof].as_ref()?;
                    Some(Watch {
                        dof,
                        body: b.i,
                        since: None,
                        stalled: false,
                        over: false,
                    })
                })
                .collect()
        });
        if watches.is_empty() {
            return;
        }
        let t = sol.t;
        let tau = sol.motor_applied();
        let current = sol.motor_current();
        for w in watches.iter_mut() {
            let Some(m) = md.motor[w.dof].as_ref() else {
                continue;
            };
            let body = &md.bodies[w.body].name;
            let duty = m.duty(t);
            // the motor's line on a screw reads its turn k v (rung X.3), so the stall and the
            // current's speed do too (rung AJ.2, #11); a hinge or a slide has no turn
            let k = md.bodies[w.body].turn().unwrap_or(1.0);
            let speed = (k * sol.v[w.dof]).abs();
            let (tq, cur) = (tau[w.body], current[w.body]);
            let thresh = m.stall_fraction * m.w0.abs() * duty.abs();
            let stalled = duty != 0.0 && speed < thresh;
            if let Some(window) = m.stall_window {
                if stalled {
                    let since = *w.since.get_or_insert(t);
                    if t - since >= window - 1e-12 && !w.stalled {
                        w.stalled = true;
                        events.push(Event {
                            t,
                            monitor: "motor_stall".into(),
                            cable: None,
                            body: Some(body.clone()),
                            detail: vec![
                                ("speed".into(), Value::Float(speed)),
                                ("threshold".into(), Value::Float(thresh)),
                                ("noload".into(), Value::Float(m.w0)),
                                ("duty".into(), Value::Float(duty)),
                                ("since".into(), Value::Float(since)),
                                ("window".into(), Value::Float(window)),
                                ("torque".into(), Value::Float(tq)),
                                ("current".into(), Value::Float(cur)),
                            ],
                        });
                    }
                } else {
                    w.since = None;
                    w.stalled = false;
                }
            }
            if let Some(limit) = m.current.as_ref().and_then(|c| c.limit)
                && cur.is_finite()
            {
                let over = cur > limit;
                if over && !w.over {
                    events.push(Event {
                        t,
                        monitor: "motor_current".into(),
                        cable: None,
                        body: Some(body.clone()),
                        detail: vec![
                            ("current".into(), Value::Float(cur)),
                            ("limit".into(), Value::Float(limit)),
                            ("torque".into(), Value::Float(tq)),
                            ("duty".into(), Value::Float(duty)),
                            ("speed".into(), Value::Float(speed)),
                        ],
                    });
                }
                w.over = over;
            }
        }
    }
}
