//! `twist` (rung J.4, 1.9.0): each twisted segment's stretch, its helix's
//! length over its rest length, at rest and at every pose of the stroke,
//! against the `max_stretch` its twist declares
//! (`tendons.cables[].nodes[0].twist`).  The model holds a twisted segment
//! to the cord's law and nothing more: a fabric sleeve or a twisted string
//! has an elongation it breaks or creeps at, which is the part's, not the
//! step's, so a design that poses one past its `max_stretch` cannot work as
//! the model says: REFUSE, at the pose where it is stretched most, as
//! `spring` refuses a spring beyond its travel.
//!
//! Its slack is noted, not refused: a sleeve whose path is shorter than its
//! relaxed length mid-stroke bunches by design (goal-v1.9.0's sheath, slack
//! over about half its stroke), so the report says where the judged poses
//! find it slack and how deep, and a run's `twist_slack` event says when.
//!
//! The length and the rest length are the run's own: the solver lays the
//! model (`Solver::new`, the rest length from the route at the lay and the
//! cable's pretension or slack, the twist's turns counted from the lay's
//! coordinates) and the segment's helix at a pose is its
//! [`involve_geom::twist::Twist::eval`] there, so the check and a run judge
//! one length by one law.  The solver is built only for a scene with a
//! twisted segment: no other scene's check changes.  The stroke poses only
//! the scene's drives (`crate::stroke`): a slack spell or a stretch between
//! two judged poses is the run's to find.
//!
//! A sleeve (rung K.6, goal-v1.10.0's item 5: a cord of twisted segments
//! over runners on a `cylinder` guide) is judged segment by segment as
//! above, each against its own `max_stretch`, its region `cable/segment
//! j`, and two things more are reported, as notes:
//!
//! - **its pressure profile** at rest and at each judged pose: each
//!   runner's normal force on the core, `N_k = T_{k-1} th_{k-1} + T_k
//!   th_k`, `th = r phi^2 / (2 P)` (K.0 §4, `involve_tendon::runner`), at
//!   its place along the guide, and each end's half segment's;
//! - **the friction it adds** to each node a `bears_on` names: `mu N`, mu
//!   the node's own capstan coefficient (the friction table's for its cord
//!   and its body) and N the pressures that bear on it (a 1.9.0 twisted
//!   segment's whole `T r phi^2 / P`, a sleeve segment's, a runner's
//!   `N_k`), the term a run's node row adds to its holding bound (K.4).
//!
//! The check does not solve, so it cannot move a runner: at every pose
//! the runners stand where they were laid (`Solver::rz` at the lay) and
//! each segment's tension is the cord's static law on its helix, `EA
//! max(0, P - L0) / L0`.  That is the sleeve held by friction everywhere
//! (the stick a rough core gives); where a run's runners slide, a run's
//! `runner_normal` is the solved profile.  At rest the two agree: the
//! laid state is the solver's own.

use involve_tendon::Solver;
use involve_tendon::model::Bearer;

use crate::stroke::Stroke;
use crate::{Class, Finding, Findings, Level, mm};

/// One twisted segment's stretch at one judged pose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TwistPose {
    /// The stroke's time (s; 0 at rest).
    pub t: f64,
    /// The helix's length P there (m).
    pub len: f64,
    /// Its rest length L0 (m), the lay's.
    pub rest: f64,
}

impl TwistPose {
    /// The stretch, P / L0.
    #[must_use]
    pub fn stretch(&self) -> f64 {
        self.len / self.rest
    }
}

/// Each twisted segment over the stroke's poses: its cable's index and
/// name, its first node's body, its `max_stretch` and its stretch at
/// each pose (rest first).  Empty for a scene without one.
///
/// # Errors
///
/// The run's lay cannot be made from the model (the solver's message):
/// a run of the scene would stop there too.
pub fn poses(s: &Stroke) -> Result<Vec<TwistSeries>, String> {
    Ok(judge(s)?.series)
}

/// One sleeve's pressure on its core at one judged pose (rung K.6).
#[derive(Clone, Debug, PartialEq)]
pub struct PressurePose {
    /// The stroke's time (s; 0 at rest).
    pub t: f64,
    /// Each runner's place along the guide's axis from its point (m), in
    /// route order (the lay's: the check does not move a runner).
    pub z: Vec<f64>,
    /// Each runner's normal force on the core (N).
    pub n: Vec<f64>,
    /// Each end's: half its segment's pressure, `T th` (N), the first
    /// end's then the last's.
    pub ends: [f64; 2],
}

/// One sleeve over the stroke (rung K.6, [`judge`]): its cable, its
/// guide's body and name, and its pressure profile at each judged pose,
/// rest first.
#[derive(Clone, Debug, PartialEq)]
pub struct SleevePressure {
    /// Its cable's name.
    pub cable: String,
    /// Its guide's body.
    pub body: String,
    /// Its guide's name.
    pub guide: String,
    /// Each runner's node index in the route.
    pub nodes: Vec<usize>,
    /// The profile at each judged pose, rest first.
    pub at: Vec<PressurePose>,
}

/// The friction a `bears_on` adds to one node over the stroke (rung K.6,
/// [`judge`]): every pressure that bears on the node, summed.
#[derive(Clone, Debug, PartialEq)]
pub struct AddedFriction {
    /// The node's cable.
    pub cable: String,
    /// The node's index in its route.
    pub node: usize,
    /// The node's kind (`via`, `wrap`).
    pub kind: String,
    /// The node's body.
    pub body: String,
    /// What bears on it, as the scene names it (`cable/segment j`,
    /// `cable/node k`), in the model's order.
    pub by: Vec<String>,
    /// The node's capstan mu (the friction table's for its cord and body).
    pub mu: f64,
    /// (the stroke's time (s), the pressure N bearing on the node there
    /// (N)), rest first; the friction added is `mu N`.
    pub at: Vec<(f64, f64)>,
}

/// What the check judges of the twisted segments and the sleeves
/// ([`judge`]).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Judged {
    /// Each twisted segment's stretch over the stroke: a 1.9.0 cord's
    /// segment 0, then a sleeve's each, in the model's cable order.
    pub series: Vec<TwistSeries>,
    /// Each sleeve's pressure profile over the stroke (rung K.6).
    pub sleeves: Vec<SleevePressure>,
    /// The friction each `bears_on`'s node gains over the stroke (rung K.6).
    pub added: Vec<AddedFriction>,
}

/// A segment's tension by the cord's static law on its helix of length
/// `p` (m), rest length `l0` (m): `EA (P - L0) / L0`, 0 slack.
fn law(ea: f64, p: f64, l0: f64) -> f64 {
    if p > l0 { ea * (p - l0) / l0 } else { 0.0 }
}

/// The twisted segments and sleeves of the stroke's model judged at each
/// pose (the module docs): each segment's helix length against its rest
/// length, each sleeve's pressure profile with its runners at the lay, and
/// the pressure on each node a `bears_on` names.  Empty for a scene with
/// neither a twisted segment nor a sleeve, which builds no solver.
///
/// # Errors
///
/// The run's lay cannot be made from the model (the solver's message):
/// a run of the scene would stop there too.
#[expect(
    clippy::too_many_lines,
    reason = "one pass over the poses, each part reading the pose's evaluation of the one before"
)]
pub fn judge(s: &Stroke) -> Result<Judged, String> {
    if s.model
        .cables
        .iter()
        .all(|c| c.twist.is_none() && c.sleeve.is_none())
    {
        return Ok(Judged::default());
    }
    let sol = Solver::new(s.model.clone()).map_err(|e| e.to_string())?;
    let md = &sol.model;
    let nq = md.nq();
    let mut out = Judged::default();
    // the per-cable slots: a 1.9.0 twist's series index, a sleeve's first series and its
    // pressure index
    let mut first = vec![None; md.cables.len()];
    let mut press = vec![None; md.cables.len()];
    for (ci, c) in md.cables.iter().enumerate() {
        if let Some(st) = &c.twist {
            first[ci] = Some(out.series.len());
            out.series.push(TwistSeries {
                cable: c.name.clone(),
                segment: 0,
                body: md.bodies[st.twist.bodies[0]].name.clone(),
                max_stretch: st.max_stretch,
                slack_tol: 0.0,
                at: Vec::new(),
            });
        }
        if let Some(sl) = &c.sleeve {
            first[ci] = Some(out.series.len());
            for j in 0..c.k {
                out.series.push(TwistSeries {
                    cable: c.name.clone(),
                    segment: j,
                    body: md.bodies[sl.bodies[j]].name.clone(),
                    max_stretch: sl.max_stretch.get(j).copied().flatten(),
                    slack_tol: involve_tendon::run::sleeve_slack_tol(
                        c,
                        j,
                        sol.last.segs[ci].l0[j],
                        md.newton_tol,
                    ),
                    at: Vec::new(),
                });
            }
            press[ci] = Some(out.sleeves.len());
            out.sleeves.push(SleevePressure {
                cable: c.name.clone(),
                body: md.bodies[sl.body].name.clone(),
                guide: sl.guide.clone(),
                nodes: (0..sl.runner.len())
                    .filter(|&k| sl.runner[k].is_some())
                    .collect(),
                at: Vec::new(),
            });
        }
    }
    for b in &md.bears {
        let c = &md.cables[b.cable];
        let by = match b.by {
            Bearer::Twist { cable } => format!("{}/segment 0", md.cables[cable].name),
            Bearer::Segment { cable, seg } => format!("{}/segment {seg}", md.cables[cable].name),
            Bearer::Runner { cable, node } => format!("{}/node {node}", md.cables[cable].name),
        };
        if let Some(a) = out
            .added
            .iter_mut()
            .find(|a| a.cable == c.name && a.node == b.node)
        {
            a.by.push(by);
            continue;
        }
        out.added.push(AddedFriction {
            cable: c.name.clone(),
            node: b.node,
            kind: c.types[b.node].to_string(),
            body: md.bodies[c.nodes[b.node].body].name.clone(),
            by: vec![by],
            mu: c.mu[b.node],
            at: Vec::new(),
        });
    }
    for pr in &s.poses {
        let joints = md.tree.at(&pr.q);
        let kin = md.tree.kin(&joints);
        // each cable's (T, r phi^2 / P) a segment: its tension and its whole pressure per unit
        // tension; empty for a cable with neither
        let mut segs: Vec<Vec<(f64, f64)>> = vec![Vec::new(); md.cables.len()];
        for (ci, c) in md.cables.iter().enumerate() {
            let l0 = &sol.last.segs[ci].l0;
            if let Some(st) = &c.twist {
                let [a, b] = st.twist.bodies;
                let tw = st.twist.eval(
                    &st.surface,
                    [&kin, &kin],
                    [&joints.poses[a], &joints.poses[b]],
                    [&pr.q, &pr.q],
                    nq,
                );
                let t = law(c.ea, tw.len, l0[0]);
                let th = if tw.len > 0.0 {
                    tw.radius * tw.theta * tw.theta / tw.len
                } else {
                    0.0
                };
                segs[ci].push((t, th));
                if let Some(i) = first[ci] {
                    out.series[i].at.push(TwistPose {
                        t: pr.t,
                        len: tw.len,
                        rest: l0[0],
                    });
                }
            }
            if let Some(sl) = &c.sleeve {
                let sev = sl.eval(&kin, &joints.poses, &pr.q, &sol.rz, nq);
                for (j, sg) in sev.segs.iter().enumerate() {
                    segs[ci].push((law(c.ea, sg.p, l0[j]), 2.0 * sg.th(sev.r)));
                    if let Some(i) = first[ci] {
                        out.series[i + j].at.push(TwistPose {
                            t: pr.t,
                            len: sg.p,
                            rest: l0[j],
                        });
                    }
                }
                if let Some(i) = press[ci] {
                    let half = |j: usize| segs[ci][j].0 * segs[ci][j].1 / 2.0;
                    let nodes = out.sleeves[i].nodes.clone();
                    out.sleeves[i].at.push(PressurePose {
                        t: pr.t,
                        z: nodes
                            .iter()
                            .map(|&k| sl.runner[k].map_or(0.0, |ri| sol.rz[2 * ri]))
                            .collect(),
                        n: nodes.iter().map(|&k| half(k - 1) + half(k)).collect(),
                        ends: [half(0), half(c.k - 1)],
                    });
                }
            }
        }
        let mut sums = vec![0.0; out.added.len()];
        for b in &md.bears {
            let whole = |ci: usize, j: usize| segs[ci].get(j).map_or(0.0, |&(t, th)| t * th);
            let n = match b.by {
                Bearer::Twist { cable } => whole(cable, 0),
                Bearer::Segment { cable, seg } => whole(cable, seg),
                Bearer::Runner { cable, node } => {
                    f64::midpoint(whole(cable, node - 1), whole(cable, node))
                }
            };
            let name = &md.cables[b.cable].name;
            if let Some(i) = out
                .added
                .iter()
                .position(|a| &a.cable == name && a.node == b.node)
            {
                sums[i] += n;
            }
        }
        for (a, n) in out.added.iter_mut().zip(sums) {
            a.at.push((pr.t, n));
        }
    }
    Ok(out)
}

/// One twisted segment over the stroke ([`poses`]).
#[derive(Clone, Debug, PartialEq)]
pub struct TwistSeries {
    /// Its cable's name.
    pub cable: String,
    /// Its index in the cable's route (0 for a 1.9.0 twisted segment;
    /// a sleeve's segment j, rung K.6).
    pub segment: usize,
    /// Its first node's body (the one the twist's axis is in).
    pub body: String,
    /// The largest stretch its twist allows, if declared.
    pub max_stretch: Option<f64>,
    /// How much shorter than its rest length it must be to be slack (m):
    /// 0 for a 1.9.0 twisted segment (strict, as 1.9.0 judged it), a
    /// sleeve segment's rounding and its runners' resolution
    /// (`involve_tendon::run::sleeve_slack_tol` at its rest length) for a
    /// sleeve's (rung K.6).
    pub slack_tol: f64,
    /// Its stretch at each judged pose, rest first.
    pub at: Vec<TwistPose>,
}

/// `twist` over the stroke: a REFUSE for each twisted segment stretched
/// past its `max_stretch` at rest or at a pose, its worst pose kept (the
/// severity is how far past, in stretch); a note for each that is slack
/// at a judged pose (its helix shorter than its rest length): the first
/// and last such pose and the deepest slack.
pub fn check(s: &Stroke, found: &mut Findings, notes: &mut Vec<String>) {
    let judged = match judge(s) {
        Ok(v) => v,
        Err(e) => {
            notes.push(format!(
                "the twisted segments are not judged: the run's lay cannot be made ({e})"
            ));
            return;
        }
    };
    for sr in &judged.series {
        let region = format!("{}/segment {}", sr.cable, sr.segment);
        if let Some(m) = sr.max_stretch {
            for p in &sr.at {
                let x = p.stretch();
                // a NaN stretch (a zero rest length cannot be laid) is past any bound
                if x <= m {
                    continue;
                }
                let at = if p.t == 0.0 {
                    "at rest".to_string()
                } else {
                    format!("at t = {:.4} s of the stroke", p.t)
                };
                let reason = format!(
                    "cable {}'s twisted segment{} is stretched {x:.4} {at} (its helix {} over its \
                     rest length {}), past its max_stretch {m} (the model does not hold a cord \
                     to its stretch: a run would go past what the fabric or string allows)",
                    sr.cable,
                    if sr.segment == 0 {
                        String::new()
                    } else {
                        format!(" {}", sr.segment)
                    },
                    mm(p.len),
                    mm(p.rest),
                );
                let adjust = format!(
                    "a rest length of at least {} (less pretension, or slack, at the lay), fewer \
                     turns or less reach there, or a max_stretch of at least {x:.4}",
                    mm(p.len / m),
                );
                found.add(
                    Finding::new(Level::Refuse, Class::Twist, region.clone(), reason)
                        .cable(&sr.cable)
                        .body(&sr.body)
                        .at(p.t)
                        .adjust(adjust)
                        .severity(x - m),
                );
            }
        }
        if let Some(note) = slack_note(sr, s.poses.len()) {
            notes.push(note);
        }
    }
    // a sleeve's pressure on its core and the friction it adds (rung K.6): notes, nothing for a
    // scene without a sleeve or a bears_on
    for sp in &judged.sleeves {
        notes.extend(pressure_notes(sp));
    }
    for a in &judged.added {
        notes.push(added_note(a));
    }
}

/// A pose as a note names it: "at rest", or "at t = 0.1250 s".
fn pose_name(t: f64) -> String {
    if t == 0.0 {
        "at rest".to_string()
    } else {
        format!("at t = {t:.4} s")
    }
}

/// Forces as a note lists them: each to four decimals of a newton.
fn newtons(v: &[f64]) -> String {
    v.iter()
        .map(|x| format!("{x:.4}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// A sleeve's pressure profile's notes (rung K.6): one a judged pose, rest
/// first, each runner's normal force at its place and each end's.
#[must_use]
pub fn pressure_notes(sp: &SleevePressure) -> Vec<String> {
    sp.at
        .iter()
        .map(|p| {
            format!(
                "pressure {} on {}/{} {}: the runners' normal force {} N at {} along the guide \
                 (nodes {}), the ends' {} N (the runners as laid: the check does not solve, a \
                 run's runner_normal is the solved profile)",
                sp.cable,
                sp.body,
                sp.guide,
                pose_name(p.t),
                newtons(&p.n),
                p.z.iter()
                    .map(|&z| crate::mm(z))
                    .collect::<Vec<_>>()
                    .join(", "),
                sp.nodes
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", "),
                newtons(&p.ends),
            )
        })
        .collect()
}

/// The note for the friction a `bears_on` adds to a node (rung K.6): mu N
/// at rest and at each judged pose, and the largest.
#[must_use]
pub fn added_note(a: &AddedFriction) -> String {
    let f: Vec<f64> = a.at.iter().map(|&(_, n)| a.mu * n).collect();
    let (tmax, fmax) =
        a.at.iter()
            .zip(&f)
            .fold((0.0, f64::NEG_INFINITY), |acc, (&(t, _), &x)| {
                if x > acc.1 { (t, x) } else { acc }
            });
    format!(
        "friction {}/node {} ({} on {}): the pressure of {} adds mu N = {:.4} N to its holding \
         bound at rest, up to {fmax:.4} N at t = {tmax:.4} s (mu {}; at the {} poses judged: {} N)",
        a.cable,
        a.node,
        a.kind,
        a.body,
        a.by.join(" and "),
        f.first().copied().unwrap_or(0.0),
        a.mu,
        f.len(),
        newtons(&f),
    )
}

/// The note for a twisted segment slack at a judged pose (its helix
/// shorter than its rest length), or None: the first and last slack pose,
/// how many of the `judged` poses, and the deepest slack and where.
#[must_use]
pub fn slack_note(sr: &TwistSeries, judged: usize) -> Option<String> {
    let slack: Vec<&TwistPose> = sr
        .at
        .iter()
        .filter(|p| p.rest - p.len > sr.slack_tol)
        .collect();
    let (first, last) = (slack.first()?, slack.last()?);
    let deepest = slack
        .iter()
        .copied()
        .max_by(|x, y| (x.rest - x.len).total_cmp(&(y.rest - y.len)))?;
    Some(format!(
        "twist {}/segment {} is slack at {} of the {judged} poses judged, t = {:.4} to {:.4} s: \
         its helix shorter than its rest length {}, by up to {} at t = {:.4} s (the fabric or \
         string bunches there; a run's twist_slack event says when)",
        sr.cable,
        sr.segment,
        slack.len(),
        first.t,
        last.t,
        mm(first.rest),
        mm(deepest.rest - deepest.len),
        deepest.t,
    ))
}

#[cfg(test)]
mod tests {
    use super::{TwistPose, TwistSeries, slack_note};

    fn series(lens: &[(f64, f64)]) -> TwistSeries {
        TwistSeries {
            cable: "sleeve".into(),
            segment: 0,
            body: "Ring".into(),
            max_stretch: None,
            slack_tol: 0.0,
            at: lens
                .iter()
                .map(|&(t, len)| TwistPose { t, len, rest: 0.3 })
                .collect(),
        }
    }

    /// The slack note names the first and last slack pose and the deepest
    /// slack; a segment at its rest length is not slack (the run's
    /// `twist_slack` is strict too: a cord laid at rest is not slack at its
    /// lay), and one never shorter has no note.
    #[test]
    fn the_slack_note_names_the_slack_poses_and_the_deepest() {
        assert!(slack_note(&series(&[(0.0, 0.3), (0.5, 0.31)]), 2).is_none());
        let n = slack_note(
            &series(&[
                (0.0, 0.3),
                (0.25, 0.29),
                (0.5, 0.27),
                (0.75, 0.295),
                (1.0, 0.33),
            ]),
            5,
        )
        .unwrap();
        assert!(
            n.starts_with(
                "twist sleeve/segment 0 is slack at 3 of the 5 poses judged, t = 0.2500 to \
                 0.7500 s: its helix shorter than its rest length 300.000 mm, by up to 30.000 mm \
                 at t = 0.5000 s"
            ),
            "{n}"
        );
        let p = TwistPose {
            t: 1.0,
            len: 0.33,
            rest: 0.3,
        };
        assert!((p.stretch() - 1.1).abs() < 1e-15);
    }

    /// A ladder case's scene (`tests/cases/<case>/scene.json`), its text
    /// edited by `edit`, and its stroke.  The text `edit` gets is the
    /// scene on one line (`json.dumps`'s defaults), each object `{"key":
    /// value, ...}`: rung AN.6 wrote the cases a field to a line.
    fn ladder(case: &str, edit: impl Fn(String) -> String) -> crate::stroke::Stroke {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/cases")
            .join(case)
            .join("scene.json");
        let doc = involve_scene::json::loads(&std::fs::read_to_string(&p).unwrap()).unwrap();
        let text = edit(involve_scene::json::dumps(
            &doc,
            &involve_scene::json::DumpOptions::compact(),
        ));
        let sc = involve_scene::Scene::parse(&text, None).unwrap();
        crate::stroke::Stroke::new(&sc).unwrap().unwrap()
    }

    /// Rung K.6: a sleeve's pressure profile, from the scene's constants.
    /// `sleeve_bunch`'s rough sleeve: four segments of reach 0.1 m on a
    /// 10 mm core, turns `n_j`, laid at 25 N (`EA` 500 N), its tip retreating
    /// by its table.  At rest each segment carries 25 N on its helix `P_j =
    /// sqrt(0.1^2 + (r 2 pi n_j)^2)` and runner k's normal force is
    /// `25 (th_{k-1} + th_k)`, `th = r phi^2 / (2 P)` (K.0 §4) - and the
    /// solver's own at its lay (`runner_f`, the run's frame 0).  At each
    /// judged pose the runners stand as laid, so only the last segment's
    /// reach moves, to 0.1 m plus the tip's coordinate there, its tension
    /// `EA (P_3 - L0) / L0` (L0 = `P_3,lay` / (1 + 25 / EA), 0 slack): runner 3's
    /// N follows it, runners 1 and 2's stay.
    #[test]
    #[expect(
        clippy::needless_range_loop,
        reason = "runner k indexes the judged, the derived and the solver's alike"
    )]
    fn a_sleeves_pressure_profile_is_its_tensions_over_its_helices() {
        let st = ladder("sleeve_bunch", |t| t);
        let j = super::judge(&st).unwrap();
        let sp = j.sleeves.iter().find(|s| s.cable == "rough").unwrap();
        assert_eq!(sp.nodes, [1, 2, 3]);
        assert_eq!(
            (sp.body.as_str(), sp.guide.as_str()),
            ("CoreRough", "sleeve")
        );
        let (r, ea, t0) = (0.01_f64, 500.0, 25.0);
        let turns = [
            1.432_394_487_827_058,
            1.432_394_487_827_058,
            1.273_239_544_735_162_8,
            1.114_084_601_643_267_5,
        ];
        let phi: Vec<f64> = turns.iter().map(|n| std::f64::consts::TAU * n).collect();
        let helix = |s: f64, ph: f64| s.hypot(r * ph);
        let th = |s: f64, ph: f64| r * ph * ph / (2.0 * helix(s, ph));
        let rest: Vec<f64> = (0..3)
            .map(|k| t0 * (th(0.1, phi[k]) + th(0.1, phi[k + 1])))
            .collect();
        let sol = involve_tendon::Solver::new(st.model.clone()).unwrap();
        let tip = st
            .model
            .dofs
            .iter()
            .position(|&b| st.model.bodies[b].name == "TipRough")
            .unwrap();
        let l0 = helix(0.1, phi[3]) / (1.0 + t0 / ea);
        for (p, pr) in sp.at.iter().zip(&st.poses) {
            let s3 = 0.1 + pr.q[tip];
            let p3 = helix(s3, phi[3]);
            let t3 = if p3 > l0 { ea * (p3 - l0) / l0 } else { 0.0 };
            let want = [rest[0], rest[1], t0 * th(0.1, phi[2]) + t3 * th(s3, phi[3])];
            for k in 0..3 {
                assert!(
                    (p.n[k] - want[k]).abs() <= 1e-12 * want[k].max(1.0),
                    "t {}: runner {}: {} against {}",
                    p.t,
                    k + 1,
                    p.n[k],
                    want[k]
                );
            }
            assert_eq!(p.z, [0.1, 0.2, 0.3].map(|z| z + 0.0));
            if p.t == 0.0 {
                // the solver's own at its lay: the run's frame 0
                for k in 0..3 {
                    let n = sol.last.runner_f[k][2];
                    println!(
                        "runner {}: at rest {} N, the solver's {n} N, derived {}",
                        k + 1,
                        p.n[k],
                        rest[k]
                    );
                    assert!((p.n[k] - n).abs() <= 1e-12 * n, "{} against {n}", p.n[k]);
                }
            }
        }
        let last = sp.at.last().unwrap();
        println!(
            "at t = {}: {:?} N, the ends {:?} N",
            last.t, last.n, last.ends
        );
        assert!(last.n[2] < rest[2], "the retreat unloads runner 3");
        let notes = super::pressure_notes(sp);
        assert_eq!(notes.len(), st.poses.len());
        assert!(
            notes[0].starts_with(&format!(
                "pressure rough on CoreRough/sleeve at rest: the runners' normal force {:.4}, {:.4}, {:.4} N at 100.000 mm, 200.000 mm, 300.000 mm along the guide (nodes 1, 2, 3)",
                rest[0], rest[1], rest[2]
            )),
            "{}",
            notes[0]
        );
    }

    /// Rung K.6: the friction a `bears_on` adds, from the scene's
    /// constants.  `sleeve_strings`: a 1.9.0 sleeve of reach S = 0.168 m on
    /// a 13.7 mm core, laid untwisted at rest (L0 = S, no pretension),
    /// bearing on the strings' via, whose mu is the table's 0.3 (thread on
    /// rough); the ring (the sleeve's second body) turns by its table, so
    /// at a pose its twist is phi = -q and its pressure `T r phi^2 / P`, T =
    /// `EA (P - S) / S` on P = sqrt(S^2 + (r phi)^2).  The via gains mu
    /// times it: 0 at rest.
    #[test]
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the law the doc states"
    )]
    fn the_friction_a_sleeve_adds_is_mu_times_its_pressure() {
        let st = ladder("sleeve_strings", |t| t);
        let j = super::judge(&st).unwrap();
        assert!(j.sleeves.is_empty(), "a 1.9.0 twist is not a sleeve");
        assert_eq!(j.added.len(), 1);
        let a = &j.added[0];
        assert_eq!(
            (a.cable.as_str(), a.node, a.kind.as_str(), a.body.as_str()),
            ("strings", 1, "via", "Core")
        );
        assert_eq!(a.by, ["sleeve/segment 0"]);
        assert!((a.mu - 0.3).abs() <= f64::EPSILON);
        let (s, r, ea) = (0.168_f64, 0.0137, 500.0);
        let ring = st
            .model
            .dofs
            .iter()
            .position(|&b| st.model.bodies[b].name == "Ring")
            .unwrap();
        for (&(t, n), pr) in a.at.iter().zip(&st.poses) {
            let phi = -pr.q[ring];
            let p = s.hypot(r * phi);
            let tt = if p > s { ea * (p - s) / s } else { 0.0 };
            let want = if p > 0.0 { tt * r * phi * phi / p } else { 0.0 };
            assert!(
                (n - want).abs() <= 1e-12 * want.max(1.0),
                "t {t}: {n} against {want}"
            );
        }
        assert!(a.at[0].1.abs() <= f64::EPSILON, "untwisted at rest");
        let note = super::added_note(a);
        println!("{note}");
        let (tmax, nmax) =
            a.at.iter()
                .copied()
                .fold((0.0, 0.0), |m, x| if x.1 > m.1 { x } else { m });
        assert!(note.starts_with(&format!(
            "friction strings/node 1 (via on Core): the pressure of sleeve/segment 0 adds mu N = 0.0000 N to its holding bound at rest, up to {:.4} N at t = {tmax:.4} s (mu 0.3; at the {} poses judged:",
            0.3 * nmax,
            st.poses.len()
        )), "{note}");
    }

    /// Rung K.6: a sleeve's stretch is judged segment by segment.
    /// `sleeve_friction` (four segments of 0.1 m on a 10 mm core, turns
    /// n each, laid at rest) has its tip drawn 2 mm out by its table, so
    /// with its runners as laid only segment 3 stretches, to P / L0 =
    /// sqrt(0.102^2 + (r 2 pi n)^2) / sqrt(0.1^2 + (r 2 pi n)^2) at the
    /// stroke's end.  A `max_stretch` on segment 3's twist just under that
    /// refuses it, at the stroke's end, region `sleeve/segment 3`; just over,
    /// nothing; and the same bound on segment 2 (which never stretches)
    /// nothing.
    #[test]
    fn a_sleeves_stretch_is_judged_by_its_segment() {
        let n = 1.114_084_601_643_267_5_f64;
        let rphi = 0.01 * std::f64::consts::TAU * n;
        let x = 0.102_f64.hypot(rphi) / 0.1_f64.hypot(rphi);
        let judged = |node: usize, m: f64| {
            let st = ladder("sleeve_friction", |t| {
                // node `node`'s twist: the n-th `"turns": n}` (node 0's ends its object too)
                let key = format!(r#""turns": {n}}}"#);
                let at = t.match_indices(&key).nth(node).unwrap().0;
                format!(
                    "{}{}, \"max_stretch\": {m}}}{}",
                    &t[..at],
                    &key[..key.len() - 1],
                    &t[at + key.len()..]
                )
            });
            let mut found = crate::Findings::default();
            let mut notes = Vec::new();
            super::check(&st, &mut found, &mut notes);
            found.list().to_vec()
        };
        let past = judged(3, x - 1e-6);
        println!("{past:?}");
        assert_eq!(past.len(), 1);
        assert_eq!(past[0].region, "sleeve/segment 3");
        assert_eq!(past[0].level, crate::Level::Refuse);
        assert!(
            (past[0].severity - 1e-6).abs() < 1e-12,
            "{}",
            past[0].severity
        );
        assert!(judged(3, x + 1e-6).is_empty());
        assert!(judged(2, x - 1e-6).is_empty());
    }
}
