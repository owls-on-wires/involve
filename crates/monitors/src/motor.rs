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
//! torque (N m), current (A; left out without a current line, rung AM.13); `motor_current`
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
                        let mut detail = vec![
                            ("speed".into(), Value::Float(speed)),
                            ("threshold".into(), Value::Float(thresh)),
                            ("noload".into(), Value::Float(m.w0)),
                            ("duty".into(), Value::Float(duty)),
                            ("since".into(), Value::Float(since)),
                            ("window".into(), Value::Float(window)),
                            ("torque".into(), Value::Float(tq)),
                        ];
                        // the current only for a motor with a current line (rung AM.13, GitHub
                        // #43, triage 0049): without one its column is NaN, which a row wrote
                        // as `current=nan` until 1.26.0; left out as `contact_open` leaves out
                        // its normal
                        if m.current.is_some() {
                            detail.push(("current".into(), Value::Float(cur)));
                        }
                        events.push(Event {
                            t,
                            monitor: "motor_stall".into(),
                            cable: None,
                            body: Some(body.clone()),
                            detail,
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

#[cfg(test)]
mod tests {
    use super::*;

    /// An arm on a hinge whose motor (stall 0.5 N m, no-load 10 rad/s, duty 1 from 0.11 s)
    /// winds a cord taut and stalls against it, judged with a `stall_window` of 0.05 s and
    /// `extra` (a current line, or none): the run's motor events.
    fn stalled(extra: &str) -> Vec<Event> {
        let text = r#"{"involve_scene": 3,
         "bodies": [{"name": "Hook", "kind": "fixed"},
          {"name": "Arm", "kind": "hinge", "axis": [0, 1, 0], "mass": 0.1, "com": [0.1, 0, 0],
            "inertia": [[1e-5, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]]}],
         "drives": [{"body": "Arm", "type": "motor", "stall_torque": 0.5, "noload_speed": 10,
           "duty": [[0, 0], [0.1, 0], [0.11, 1]], "stall_window": 0.05 {EXTRA}}],
         "scenario": {"duration": 0.5, "output_rate": 100, "gravity": [0, 0, 0]},
         "solver": {"mode": "tendon"},
         "tendons": {"cables": [{"name": "c", "EA": 2000, "diameter": 0.001, "slack": 0.002,
          "nodes": [{"type": "end", "body": "Arm", "point": [0.1, 0, 0]},
                    {"type": "end", "body": "Hook", "point": [0.1, 0, 0.1]}]}]}}"#
            .replace("{EXTRA}", extra);
        let sc = involve_scene::Scene::parse(&text, None).unwrap();
        let mut mon = MotorMonitor::default();
        let mut events = Vec::new();
        let run = involve_tendon::run::run_with(&sc, None, None, &mut |sol, _| {
            mon.check(sol, &mut events);
        })
        .unwrap();
        assert!(run.error.is_none(), "{:?}", run.error);
        events
    }

    /// Rung AM.13 (GitHub #43, triage 0049): a stall of a motor with no current line writes
    /// its row without `current` (1.26.0 wrote `current=nan`), its other seven values in their
    /// order; with a current line the stall writes `current`, last, a finite number past the
    /// line's `i0` (the cord holding the motor near its stall torque, `i_stall`).
    #[test]
    fn a_stall_without_a_current_line_writes_no_current() {
        let keys = |e: &Event| e.detail.iter().map(|(k, _)| k.clone()).collect::<Vec<_>>();
        let bare = stalled("");
        let stall: Vec<&Event> = bare.iter().filter(|e| e.monitor == "motor_stall").collect();
        assert_eq!(stall.len(), 1, "{bare:?}");
        let want = [
            "speed",
            "threshold",
            "noload",
            "duty",
            "since",
            "window",
            "torque",
        ];
        assert_eq!(keys(stall[0]), want, "{bare:?}");
        let lined = stalled(r#", "current": {"i0": 0.1, "i_stall": 2.0}"#);
        let stall: Vec<&Event> = lined
            .iter()
            .filter(|e| e.monitor == "motor_stall")
            .collect();
        assert_eq!(stall.len(), 1, "{lined:?}");
        let mut with = want.to_vec();
        with.push("current");
        assert_eq!(keys(stall[0]), with, "{lined:?}");
        let cur = stall[0]
            .detail
            .last()
            .and_then(|(_, v)| v.as_f64())
            .unwrap();
        assert!(cur.is_finite() && cur > 0.1, "{cur}");
        println!(
            "no current line: {:?}; a current line: current={cur}",
            keys(&bare[0])
        );
    }
}
