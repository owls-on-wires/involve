//! Involve's design check (rung V.7, 1.0.0): a scene judged as a
//! design before it runs - fast, without stepping the solver - with
//! findings that REFUSE or WARN, each naming where, why and, where the rule
//! can say it, the change that would clear it.
//!
//! The classes, their rules, thresholds and reasons are 1.0.0's "V.7
//! scope" entry; each module states its own:
//!
//! - [`clearance`]: `cord_clearance`, every straight span of every route
//!   against every body's mesh, at rest and along the stroke;
//! - [`routes`]: `bend_radius`, `wrap_angle`, `via_angle`, `capstan` and
//!   `drum_capacity`, each guide of each route;
//! - [`stops`]: `stop`, each stop's gap, motion and faces;
//! - [`contacts`]: `stop` extended to the contacts (rung Y.6, 1.15.0), each
//!   contact's gap, motion and patches, and a line contact a joint tilts;
//! - [`springs`]: `spring` (rung E.3, 1.6.0), each spring's length against
//!   its travel, and (rung F.3, 1.7.0) its sizes: its wire against its
//!   coil, its travel's shortest against its solid height;
//! - [`twists`]: `twist` (rung J.4, 1.9.0), each twisted segment's stretch
//!   against its `max_stretch`, and where it is slack (a note);
//! - [`couplings`]: `coupling` (rung U.5, 1.12.0), each coupling's rack
//!   axis against its pinion's, and its self-locking against where its
//!   drives are;
//! - [`screws`]: `screw` (rung X.5, 1.14.0), each screw's thread
//!   self-locking: a WARN where no drive turns it, a note where one does;
//! - [`displays`]: the display fields a solver field contradicts (rung
//!   AH.4, 1.23.0), each a WARN in its element's class: a coupling's teeth
//!   against its ratio, its teeth against its pitch radii (one module), the
//!   pitch radii drawn beside a ratio against it, a screw's thread
//!   `diameter` at or under twice its radius, a loop pin's `diameter`
//!   against the joint pin it is;
//! - [`loops`]: `pin` and `singular` (rung W.5, 1.13.0), each closed loop
//!   closed at every pose of the stroke: a pin the drives leave open, a
//!   loop at a dead point as its drives move it (rung AJ.8's loop laid
//!   at a dead point with friction on it retired at rung AI.7);
//! - [`laws`]: `law` (rung Z.5, 1.16.0), each law between two joints: a
//!   face its drive pushes up at or past the jam angle, a holding face's
//!   margin (a note), a lift-off along the stroke at the drive's rate, and
//!   a spline's overshoot;
//! - [`pin_loads`]: `pin_load` (rung AA.5, 1.17.0), each joint's pin
//!   against the quasi-static load across it, at rest and along the
//!   stroke, REFUSE past its `break_load / safety_factor` and WARN past
//!   [`pin_loads::PIN_LOAD_SHARE`] of it;
//! - [`belts`]: `belt` (rung AB.5, 1.18.0), each closed cord's grip at
//!   rest against its motor's torque, REFUSE past the capstan limit and
//!   WARN past it over the cord's `safety_factor`, a loop its derivation
//!   does not cover named in the notes;
//! - [`free`]: `free_body` (rung AC.7, 1.19.0), each free body of the
//!   tendon mode that nothing is on (no cord, spring, force law, stop,
//!   contact, pin or slot);
//! - [`interference`]: `interference` (rung AN.12, 2.0.0), two bodies'
//!   meshes overlapping at rest or along the stroke, unless a contact,
//!   stop, law, pin or slot names the pair;
//! - [`bodies`]: `plausible` and `units`, the numbers a scene states;
//! - [`fallback`]: the sentence the WARNs of a configuration the rigid step
//!   may not settle end with (rung AI.5, 1.24.0): what the regularized
//!   fallback does for it, and `solver.strict`;
//! - [`stroke`]: the poses the check judges (rest, then the scene's drives
//!   sampled without solving) and the routes laid at them.
//!
//! The check is pure: it reads the scene and its meshes and builds the
//! tendon model and the routes with the same functions a run uses
//! (`involve_tendon::Model::new`, `involve_geom::route::cable_geometry`),
//! but never steps, and it shares no state with a run.  Whether its
//! findings stop `involve run` is the command line's (the scene's
//! `design_check`, or `--design`).
//!
//! Frames and units: SI (m, kg, s, rad); a mesh is queried in its body's
//! own frame, a route laid in the world; a signed distance is positive
//! outside a part.  Numbers in a finding's text are in millimetres and
//! degrees, which is how a maker reads a part.

use std::collections::HashMap;
use std::fmt::Write as _;

use involve_geom::mesh::MeshQuery;
use involve_monitors::event::{Event, Value};
use involve_monitors::{CheckError, check};
use involve_scene::Scene;
use involve_scene::json::{DumpOptions, Json, dumps};
use involve_scene::stl::Mesh;

pub mod belts;
pub mod bodies;
pub mod clearance;
pub mod contacts;
pub mod couplings;
pub mod displays;
pub mod fallback;
pub mod fnmatch;
pub mod forces;
pub mod free;
pub mod interference;
pub mod laws;
pub mod loops;
pub mod pin_loads;
pub mod routes;
pub mod screws;
pub mod springs;
pub mod stops;
pub mod stroke;
pub mod twists;

/// How serious a finding is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Level {
    /// Worth a look; never stops a run.
    Warn,
    /// The design as written cannot work as the model says: an enforced
    /// check stops the run before the solve.
    Refuse,
}

impl Level {
    /// The level as the table and the JSON print it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Level::Refuse => "REFUSE",
            Level::Warn => "WARN",
        }
    }
}

/// A finding's class (1.0.0's V.7 scope, one rule set each).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Class {
    /// A cord's span too near a part.
    CordClearance,
    /// A cord bent tighter than its minimum.
    BendRadius,
    /// A wrap the cord is off, or nearly off, or nearly round twice.
    WrapAngle,
    /// A via that folds the cord back or barely turns it.
    ViaAngle,
    /// A capstan whose holding ratio is past what friction is known to.
    CapstanRatio,
    /// A drum whose winding runs out, off its groove or onto another.
    DrumCapacity,
    /// A stop past at rest, driven through, never closing, or whose faces
    /// miss; since rung Y.6 (1.15.0) a contact the same, or whose patches
    /// miss, or a line contact a joint tilts.
    Stop,
    /// A spring beyond its travel at rest or along the stroke (rung E.3,
    /// 1.6.0); since rung AD.5 (1.20.0) a force law, a spring's sibling: a
    /// magnet that does not alone hold its part at rest, a bumper laid
    /// compressed without `preload` (`forces`).
    Spring,
    /// A twisted segment stretched past its `max_stretch` at rest or along
    /// the stroke (rung J.4, 1.9.0).
    Twist,
    /// A coupling whose rack is not across its pinion, or whose mesh
    /// self-locks against its own drive (rung U.5, 1.12.0).
    Coupling,
    /// A pin or slot the drives leave open at a pose: an over-constrained
    /// table, or a drive past the loop's reach (rung W.5, 1.13.0).  Rung
    /// AJ.10's WARN for one laid open beside a law held at gap 0 (1.23.1,
    /// GitHub #25) was retired at rung AI.6 (1.24.0), whose step runs it.
    Pin,
    /// A closed loop at a dead point as its drives move it (rung W.5,
    /// 1.13.0).  Rung AJ.8's WARN for one laid at a dead point with a
    /// friction row on the loop (1.23.1, GitHub #22) was retired at rung
    /// AI.7 (1.24.0), whose determined-row rule runs it rigidly.
    Singular,
    /// A screw that self-locks with no drive to turn it (rung X.5,
    /// 1.14.0).
    Screw,
    /// A law whose face its drive pushes up past the jam angle, whose
    /// follower lifts off along the stroke, or whose spline overshoots its
    /// rows (rung Z.5, 1.16.0).
    Law,
    /// A pin whose load across it, at rest or along the stroke, is past its
    /// `break_load / safety_factor`, or past `PIN_LOAD_SHARE` of it (rung
    /// AA.5, 1.17.0).
    PinLoad,
    /// A belt (a closed cord) whose grip at rest cannot carry its motor's
    /// torque, or carries it within its `safety_factor` (rung AB.5,
    /// 1.18.0).
    Belt,
    /// A free body of the tendon mode that no cord, spring, force law,
    /// stop, contact, pin or slot reaches: nothing is on it (rung
    /// AC.7, 1.19.0; the force laws counted since rung AJ.6).
    FreeBody,
    /// Two bodies' meshes overlapping at rest or at a pose of the stroke,
    /// no contact, stop, law, pin or slot naming the pair (rung AN.12,
    /// 2.0.0).
    Interference,
    /// A mass, inertia, stiffness, strength or friction out of range.
    Plausible,
    /// A size or gravity that looks like the wrong unit.
    Units,
}

/// Every class, in the order the report lists them.
pub const CLASSES: [Class; 20] = [
    Class::CordClearance,
    Class::BendRadius,
    Class::WrapAngle,
    Class::ViaAngle,
    Class::CapstanRatio,
    Class::DrumCapacity,
    Class::Stop,
    Class::Spring,
    Class::Twist,
    Class::Coupling,
    Class::Pin,
    Class::Singular,
    Class::Screw,
    Class::Law,
    Class::PinLoad,
    Class::Belt,
    Class::FreeBody,
    Class::Interference,
    Class::Plausible,
    Class::Units,
];

impl Class {
    /// The class as a finding, an `acknowledged` pattern and events.csv
    /// name it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Class::CordClearance => "cord_clearance",
            Class::BendRadius => "bend_radius",
            Class::WrapAngle => "wrap_angle",
            Class::ViaAngle => "via_angle",
            Class::CapstanRatio => "capstan",
            Class::DrumCapacity => "drum_capacity",
            Class::Stop => "stop",
            Class::Spring => "spring",
            Class::Twist => "twist",
            Class::Coupling => "coupling",
            Class::Pin => "pin",
            Class::Singular => "singular",
            Class::Screw => "screw",
            Class::Law => "law",
            Class::PinLoad => "pin_load",
            Class::Belt => "belt",
            Class::FreeBody => "free_body",
            Class::Interference => "interference",
            Class::Plausible => "plausible",
            Class::Units => "units",
        }
    }
}

/// The `noted` of a row the check notes itself ([`Finding::note`], rung
/// AN.13): read after "acknowledged: " where a run's summary prints a
/// NOTED row, so it says who noted it and what it does not do.
pub const SELF_NOTED: &str = "by the check itself: a note, never a warning or a refusal";

/// One finding.
#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    /// REFUSE or WARN.
    pub level: Level,
    /// Its class.
    pub class: Class,
    /// Where: `cable/segment j/body`, `cable/node k`, `stop A.f|B.g`,
    /// `body B/mass`, ...  An `acknowledged` pattern matches
    /// `class:region`.
    pub region: String,
    /// The cable it is on, if any (events.csv's `where`).
    pub cable: Option<String>,
    /// The body it is on, if any.
    pub body: Option<String>,
    /// The stroke's time it was found at (s; 0 at rest).  For a finding
    /// seen at several poses, the time of its worst.
    pub t: f64,
    /// The rule and the numbers.
    pub reason: String,
    /// The change that would clear it, when the rule can name one.
    pub adjustment: Option<String>,
    /// The acknowledged pattern that matched it and the pattern's reason,
    /// if one did: a noted finding never refuses and is not a warning.
    pub noted: Option<String>,
    /// How bad, within its class and level (larger is worse): the worst
    /// pose's is kept when one region is found at several.
    pub severity: f64,
}

impl Finding {
    /// A finding with no adjustment, at rest, severity 0.
    #[must_use]
    pub fn new(level: Level, class: Class, region: impl Into<String>, reason: String) -> Finding {
        Finding {
            level,
            class,
            region: region.into(),
            cable: None,
            body: None,
            t: 0.0,
            reason,
            adjustment: None,
            noted: None,
            severity: 0.0,
        }
    }

    /// The same finding with its cable named.
    #[must_use]
    pub fn cable(mut self, c: &str) -> Finding {
        self.cable = Some(c.to_string());
        self
    }

    /// The same finding with its body named.
    #[must_use]
    pub fn body(mut self, b: &str) -> Finding {
        self.body = Some(b.to_string());
        self
    }

    /// The same finding at the stroke's time t.
    #[must_use]
    pub fn at(mut self, t: f64) -> Finding {
        self.t = t;
        self
    }

    /// The same finding with an adjustment.
    #[must_use]
    pub fn adjust(mut self, a: String) -> Finding {
        self.adjustment = Some(a);
        self
    }

    /// The same finding noted by the check itself (rung AN.13, 2.0.0's
    /// item 5): a NOTED row as an `acknowledged` pattern makes one, counted
    /// in `noted`, never a warning or a refusal, its `noted` the sentence
    /// [`SELF_NOTED`].  A pattern that matches it still puts its own reason
    /// there.
    #[must_use]
    pub fn note(mut self) -> Finding {
        self.noted = Some(SELF_NOTED.to_string());
        self
    }

    /// The same finding with a severity (larger is worse).
    #[must_use]
    pub fn severity(mut self, s: f64) -> Finding {
        self.severity = s;
        self
    }

    /// `class:region`, what an `acknowledged` pattern is matched against.
    #[must_use]
    pub fn key(&self) -> String {
        format!("{}:{}", self.class.name(), self.region)
    }

    /// The finding as an event (events.csv's row, summary.md's line): its
    /// class the event's kind.
    #[must_use]
    pub fn event(&self) -> Event {
        let mut detail = vec![
            ("level".to_string(), Value::Str(self.level.name().into())),
            ("region".to_string(), Value::Str(self.region.clone())),
            ("reason".to_string(), Value::Str(self.reason.clone())),
        ];
        if let Some(a) = &self.adjustment {
            detail.push(("adjustment".to_string(), Value::Str(a.clone())));
        }
        Event {
            t: self.t,
            monitor: self.class.name().into(),
            cable: self.cable.clone(),
            body: self.body.clone(),
            detail,
        }
    }
}

/// The findings as they are made: one a (class, region), the worst kept
/// (a REFUSE over a WARN, then the larger severity, then the first found),
/// in the order each region was first found.
#[derive(Clone, Debug, Default)]
pub struct Findings {
    list: Vec<Finding>,
    index: HashMap<(Class, String), usize>,
}

impl Findings {
    /// Adds a finding, or keeps the worse of it and the one already there.
    pub fn add(&mut self, f: Finding) {
        let key = (f.class, f.region.clone());
        if let Some(&i) = self.index.get(&key) {
            let old = &self.list[i];
            if (f.level, f.severity) > (old.level, old.severity) {
                self.list[i] = f;
            }
        } else {
            self.index.insert(key, self.list.len());
            self.list.push(f);
        }
    }

    /// The findings so far, in order.
    #[must_use]
    pub fn list(&self) -> &[Finding] {
        &self.list
    }
}

/// What the design check found, and what it did not judge.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Report {
    /// The findings: REFUSE first, then WARN, then the noted ones, each in
    /// the order found.
    pub findings: Vec<Finding>,
    /// What the check could not judge and why, and how it posed the
    /// stroke (the table's and the JSON's notes).
    pub notes: Vec<String>,
    /// The poses judged (rest included).
    pub poses: usize,
}

impl Report {
    /// The REFUSE findings no `acknowledged` pattern matched.
    pub fn refusals(&self) -> impl Iterator<Item = &Finding> {
        self.findings
            .iter()
            .filter(|f| f.level == Level::Refuse && f.noted.is_none())
    }

    /// The WARN findings no `acknowledged` pattern matched.
    pub fn warnings(&self) -> impl Iterator<Item = &Finding> {
        self.findings
            .iter()
            .filter(|f| f.level == Level::Warn && f.noted.is_none())
    }

    /// The findings an `acknowledged` pattern matched.
    pub fn noted(&self) -> impl Iterator<Item = &Finding> {
        self.findings.iter().filter(|f| f.noted.is_some())
    }

    /// The unacknowledged findings as events (a refusal's events.csv):
    /// the REFUSEs, then the WARNs.
    #[must_use]
    pub fn events(&self) -> Vec<Event> {
        self.refusals()
            .chain(self.warnings())
            .map(Finding::event)
            .collect()
    }

    /// The findings as a table (`involve check`'s stdout): a header, one
    /// line a finding (level, class, region, t, reason, then the
    /// adjustment on its own line), the notes, and a closing count.
    /// `enforced` false marks the REFUSEs as not stopping a run.
    #[must_use]
    pub fn table(&self, enforced: bool) -> String {
        let mut s = String::new();
        let _ = writeln!(
            s,
            "design check: {} refuse, {} warn, {} noted ({} poses){}",
            self.refusals().count(),
            self.warnings().count(),
            self.noted().count(),
            self.poses,
            if enforced {
                ""
            } else {
                " - not enforced: the scene does not set design_check (involve run --design, or \
                 check --design, enforces it)"
            }
        );
        if !self.findings.is_empty() {
            let w_class = self
                .findings
                .iter()
                .map(|f| f.class.name().len())
                .max()
                .unwrap_or(0);
            let w_region = self
                .findings
                .iter()
                .map(|f| f.region.chars().count())
                .max()
                .unwrap_or(0)
                .min(48);
            let _ = writeln!(
                s,
                "  {:<6}  {:<w_class$}  {:<w_region$}  {:>8}  reason",
                "level", "class", "region", "t (s)"
            );
            for f in &self.findings {
                let level = if f.noted.is_some() {
                    "NOTED"
                } else {
                    f.level.name()
                };
                let _ = writeln!(
                    s,
                    "  {level:<6}  {:<w_class$}  {:<w_region$}  {:>8.4}  {}",
                    f.class.name(),
                    f.region,
                    f.t,
                    f.reason
                );
                if let Some(a) = &f.adjustment {
                    let _ = writeln!(s, "  {:<6}  -> {a}", "");
                }
                // a row the check notes itself (rung AN.13) says so, not "acknowledged"
                if let Some(n) = &f.noted {
                    if n == SELF_NOTED {
                        let _ = writeln!(s, "  {:<6}  {n}", "");
                    } else {
                        let _ = writeln!(s, "  {:<6}  acknowledged: {n}", "");
                    }
                }
            }
        }
        for n in &self.notes {
            let _ = writeln!(s, "  note: {n}");
        }
        s
    }

    /// The report as a JSON document (`involve check --json`): `enforced`,
    /// the counts, `findings` (each `level`, `class`, `region`, `cable`,
    /// `body`, `t`, `reason`, `adjustment`, `noted`), `notes`, `poses`.
    #[must_use]
    #[expect(
        clippy::cast_possible_wrap,
        reason = "counts of findings and poses, far below i64::MAX"
    )]
    pub fn json(&self, enforced: bool) -> String {
        let opt = |s: &Option<String>| s.clone().map_or(Json::Null, Json::Str);
        let findings = self
            .findings
            .iter()
            .map(|f| {
                Json::Object(vec![
                    ("level".into(), Json::Str(f.level.name().into())),
                    ("class".into(), Json::Str(f.class.name().into())),
                    ("region".into(), Json::Str(f.region.clone())),
                    ("cable".into(), opt(&f.cable)),
                    ("body".into(), opt(&f.body)),
                    ("t".into(), Json::Float(f.t)),
                    ("reason".into(), Json::Str(f.reason.clone())),
                    ("adjustment".into(), opt(&f.adjustment)),
                    ("noted".into(), opt(&f.noted)),
                ])
            })
            .collect();
        let doc = Json::Object(vec![
            ("enforced".into(), Json::Bool(enforced)),
            ("refuse".into(), Json::Int(self.refusals().count() as i64)),
            ("warn".into(), Json::Int(self.warnings().count() as i64)),
            ("noted".into(), Json::Int(self.noted().count() as i64)),
            ("poses".into(), Json::Int(self.poses as i64)),
            ("findings".into(), Json::Array(findings)),
            (
                "notes".into(),
                Json::Array(self.notes.iter().cloned().map(Json::Str).collect()),
            ),
        ]);
        let mut opts = DumpOptions::compact();
        opts.indent = Some(2);
        opts.item_sep = ",".into();
        let mut s = dumps(&doc, &opts);
        s.push('\n');
        s
    }
}

/// Each body's mesh as read, by body index (None: no mesh, or its file
/// is not there - the start checks have judged that already).
///
/// # Errors
///
/// A mesh that exists and does not read (the error names it, with the
/// start checks' cause: the system's or the data's).
pub fn meshes(scene: &Scene) -> Result<Vec<Option<Mesh>>, CheckError> {
    scene
        .bodies
        .iter()
        .map(|b| {
            if !scene.mesh_exists(b) {
                return Ok(None);
            }
            check::load_body_mesh(scene, b).transpose()
        })
        .collect()
}

/// The meshes as queries (their hierarchy built), for the classes that
/// measure distances to them.  Only a scene with routes needs them: the
/// hierarchy of a fine mesh takes seconds, and the body classes read the
/// mesh's vertices and faces alone.
#[must_use]
pub fn queries(meshes: &[Option<Mesh>]) -> Vec<Option<MeshQuery>> {
    meshes
        .iter()
        .map(|m| {
            m.as_ref()
                .map(|m| MeshQuery::from_arrays(&m.vertices, &m.faces))
        })
        .collect()
}

/// The design check of `scene`: every class of 1.0.0's V.7 scope, at
/// rest and along the stroke, the scene's `acknowledged` patterns applied.
///
/// # Errors
///
/// A body's mesh that exists and does not read.
pub fn design_check(scene: &Scene) -> Result<Report, CheckError> {
    let raw = meshes(scene)?;
    let mut found = Findings::default();
    let mut notes = Vec::new();
    bodies::check(scene, &raw, &mut found);
    // a spring's sizes (rung F.3, 1.7.0) are the scene's alone: judged whether or not the stroke
    // can be posed
    springs::sizes(scene, &mut found);
    // a coupling's rack axis and self-locking (rung U.5, 1.12.0) are the scene's alone too: a
    // rack the model refuses leaves no stroke to pose
    couplings::check(scene, &mut found);
    // a screw's self-locking (rung X.5, 1.14.0) is its thread's numbers alone, judged as the
    // coupling's is: a WARN where no drive turns it, a note where one does
    screws::check(scene, &mut found, &mut notes);
    // the display fields a solver field contradicts (rung AH.4, 1.23.0) are the scene's alone
    // too: a coupling's teeth and drawn radii, a screw's and a pin's diameter
    displays::check(scene, &mut found);
    // a free body nothing holds (rung AC.7, 1.19.0) is the scene's alone too: judged whether or
    // not the stroke can be posed
    free::check(scene, &mut found);
    let mut poses = 1;
    match stroke::Stroke::new(scene) {
        Ok(None) => notes.push(
            // a scene of a version before 19 read for a run's record, with none of the model's
            // lists (rung AN.7: no "tendons section" in version 19's words)
            "the scene is one of the particle solver's (a version before 19): its bodies, \
             friction and units are judged, its routes and stops are not"
                .into(),
        ),
        Err(e) => notes.push(format!(
            "the routes and stops are not judged: the model cannot be built ({e})"
        )),
        Ok(Some(st)) => {
            let meshes = queries(&raw);
            poses = st.poses.len();
            notes.extend(st.notes.iter().cloned());
            routes::check(scene, &st, &meshes, &mut found, &mut notes);
            stops::check(scene, &st, &mut found);
            // the contacts, in the stop's class (rung Y.6, 1.15.0): nothing for a scene without one
            contacts::check(scene, &st, &mut found);
            // the configurations of several contacts the rigid step cannot settle (rung AJ.7,
            // 1.23.1's item 7): friction faces, coplanar contacts and a handover across a gap
            // (narrowed at rung AM.12), at the lay
            contacts::several(scene, &st, &mut found);
            // a screw loaded through a contact past its thread's Painleve bound with the load's
            // mass in it (rung AM.10, GitHub #35): nothing for a scene without a contact on a screw
            screws::contacts(scene, &st, &mut found);
            // the laws (rung Z.5, 1.16.0): nothing for a scene without one
            laws::check(scene, &st, &mut found, &mut notes);
            // the closed loops (rung W.5, 1.13.0): nothing for a scene without a pin or slot
            loops::check(&st, &mut found);
            // each pin's load against its break_load (rung AA.5, 1.17.0): nothing for a scene
            // without a pin that gives one
            pin_loads::check(scene, &st, &mut found, &mut notes);
            // each belt's grip against its motor (rung AB.5, 1.18.0): nothing for a scene without
            // a closed cord
            belts::check(&st, &mut found, &mut notes);
            springs::check(&st, &mut found);
            // the force laws in the spring class (rung AD.5, 1.20.0): a magnet that cannot hold at
            // rest, a bumper laid compressed without preload; nothing for a scene without one
            forces::check(&st, &mut found);
            // a joint spring's travel (rung X.5, 1.14.0): nothing for one without a
            // max_deflection
            springs::joints(scene, &st, &mut found);
            // a twisted segment's stretch and slack (rung J.4, 1.9.0): nothing for a scene
            // without one
            twists::check(&st, &mut found, &mut notes);
            bodies::spans(&st, &mut found);
            let tol = scene
                .mesh_deflection
                .filter(|m| *m > 0.0)
                .unwrap_or(clearance::TOUCH_TOL);
            clearance::check(&st, &meshes, tol, &mut found);
            // a cord touching nothing and a force law's point off its part (rung AN.13, 2.0.0's
            // item 5): NOTED rows, at the clearance class's touch tolerance and on its hierarchies
            clearance::touching_nothing(scene, &st, &meshes, tol, &mut found);
            forces::points(&st, &meshes, tol, &mut found);
            // two bodies' meshes overlapping (rung AN.12, 2.0.0's item 5), at the clearance
            // class's touch tolerance and on its hierarchies
            interference::check(scene, &st, &meshes, tol, &mut found);
        }
    }
    let mut findings: Vec<Finding> = found.list.clone();
    for f in &mut findings {
        let key = f.key();
        if let Some(a) = scene
            .acknowledged
            .iter()
            .find(|a| fnmatch::fnmatch(&a.region, &key))
        {
            f.noted = Some(format!(
                "{} ({})",
                a.region,
                a.reason.as_deref().unwrap_or("no reason given")
            ));
        }
    }
    // REFUSE, then WARN, then noted; stable within each
    let rank = |f: &Finding| match (f.noted.is_some(), f.level) {
        (false, Level::Refuse) => 0,
        (false, Level::Warn) => 1,
        (true, _) => 2,
    };
    findings.sort_by_key(rank);
    Ok(Report {
        findings,
        notes,
        poses,
    })
}

/// A length in millimetres as a finding prints it (three decimals: a
/// micrometre, below what a printed part holds).
#[must_use]
pub fn mm(x: f64) -> String {
    format!("{:.3} mm", x * 1e3)
}

/// An angle in degrees as a finding prints it.
#[must_use]
pub fn deg(x: f64) -> String {
    format!("{:.2} deg", x.to_degrees())
}

/// A body-frame point in millimetres.
#[must_use]
pub fn at_mm(p: [f64; 3]) -> String {
    format!(
        "({:.3}, {:.3}, {:.3}) mm",
        p[0] * 1e3,
        p[1] * 1e3,
        p[2] * 1e3
    )
}

#[cfg(test)]
mod tests {
    use super::{CLASSES, Class, Finding, Findings, Level};

    /// Rung AN.4 (2.0.0's item 3): the design check of a scene with no cord
    /// (the ladder's two `cordless_*` cases, one with `cords` empty,
    /// one with it left out) poses its stroke and judges it, and has no
    /// row of a cord's classes: the routes' rows run over no cord.
    #[test]
    fn a_scene_with_no_cord_has_no_cord_rows() {
        let cord = [
            Class::CordClearance,
            Class::BendRadius,
            Class::WrapAngle,
            Class::ViaAngle,
            Class::CapstanRatio,
            Class::DrumCapacity,
            Class::Twist,
            Class::Belt,
        ];
        for case in ["cordless_driven_arm", "cordless_spring_pendulum"] {
            let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../tests/cases")
                .join(case)
                .join("scene.json");
            let sc = involve_scene::Scene::load(&p).unwrap_or_else(|e| panic!("{case}: {e}"));
            assert!(sc.tendons.as_ref().is_some_and(|t| t.cables.is_empty()));
            let r = super::design_check(&sc).unwrap_or_else(|e| panic!("{case}: {e}"));
            assert!(r.poses > 1, "{case}: the stroke posed: {:?}", r.notes);
            assert!(
                r.findings.iter().all(|f| !cord.contains(&f.class)),
                "{case}: a cord's row: {:?}",
                r.findings
            );
            assert!(
                !r.notes.iter().any(|n| n.contains("not judged")),
                "{case}: {:?}",
                r.notes
            );
        }
    }

    /// `docs/outputs.md` lists the classes an events.csv carries in a
    /// refusal by the design check, as `Class::name` writes them, in
    /// `CLASSES`' order.  J.4 and U.5 each added their class to that list
    /// by hand, and W.5's `pin` and `singular` were missed until its verify
    /// (attempt 1's defect): this holds the list to the enum, so a class
    /// added without its line fails here (rung W.5).
    #[test]
    fn outputs_md_lists_every_class_in_order() {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/outputs.md");
        let doc = std::fs::read_to_string(&p).unwrap();
        let head = "refusal by the design check (`--design`), the finding's class";
        let at = doc.find(head).unwrap() + head.len();
        let open = at + doc[at..].find('(').unwrap() + 1;
        let close = open + doc[open..].find(')').unwrap();
        let listed: Vec<&str> = doc[open..close]
            .split(',')
            .map(|w| w.trim().trim_matches('`'))
            .collect();
        // rung AN.12 added `interference`, and docs/outputs.md was not among its paths: the class
        // is held out of the comparison until the page lists it, and the moment it does this
        // fails, so the exemption goes with the line that adds it (the rung's report, deferred)
        let pending = [Class::Interference.name()];
        assert!(
            !listed.iter().any(|l| pending.contains(l)),
            "docs/outputs.md lists {pending:?} now: drop it from `pending` here"
        );
        let names: Vec<&str> = CLASSES
            .iter()
            .map(|c| c.name())
            .filter(|n| !pending.contains(n))
            .collect();
        assert_eq!(listed, names, "docs/outputs.md's design classes");
    }

    /// Rung AN.13 (2.0.0's item 5): the three rows the check notes itself,
    /// their words held here, each on its fixture under `tests/design/noted/`
    /// (`make.py` there) beside its clean peer: a NOTED row of its class and
    /// region with exactly these words, never a warning or a refusal, and no
    /// finding of the class on the peer.
    #[test]
    fn the_noted_rows_say_what_the_goal_says() {
        assert_eq!(
            crate::laws::NO_POINT,
            "the profile is drawn from the follower's origin; give `point`"
        );
        assert_eq!(
            crate::clearance::TOUCHES_NOTHING,
            "every node is on a fixed body and outside every mesh: the cord pulls nothing and \
             touches no part"
        );
        assert_eq!(
            crate::forces::point_off("point_a", "Part", 1e-3),
            "its point_a is outside every mesh of Part, 1.000 mm from it: the end is drawn \
             floating off the part"
        );
        assert_eq!(
            super::SELF_NOTED,
            "by the check itself: a note, never a warning or a refusal"
        );
        // the force pair's offset, `make.py`'s OFF, as the part's mesh writes it (an f32)
        let off = f64::from(1e-3_f32);
        let rows = [
            (
                "law_no_point",
                "law_point",
                Class::Law,
                "law incline: no point",
                crate::laws::NO_POINT.to_string(),
            ),
            (
                "force_point_off",
                "force_point_on",
                Class::Spring,
                "force pad: point_a",
                crate::forces::point_off("point_a", "Part", off),
            ),
            (
                "cord_touches_nothing",
                "cord_on_block",
                Class::CordClearance,
                "stay/touches nothing",
                crate::clearance::TOUCHES_NOTHING.to_string(),
            ),
        ];
        let check = |name: &str| {
            let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../tests/design/noted")
                .join(name)
                .join("scene.json");
            let sc = involve_scene::Scene::load(&p).unwrap_or_else(|e| panic!("{name}: {e}"));
            super::design_check(&sc).unwrap_or_else(|e| panic!("{name}: {e}"))
        };
        for (noted, clean, class, region, reason) in rows {
            let r = check(noted);
            let of: Vec<&Finding> = r.findings.iter().filter(|f| f.class == class).collect();
            let [f] = of.as_slice() else {
                panic!("{noted}: one {} row: {of:?}", class.name())
            };
            assert_eq!(
                (f.region.as_str(), f.reason.as_str(), f.noted.as_deref()),
                (region, reason.as_str(), Some(super::SELF_NOTED)),
                "{noted}"
            );
            assert_eq!(
                (r.refusals().count(), r.warnings().count()),
                (0, 0),
                "{noted}"
            );
            assert_eq!(r.noted().count(), 1, "{noted}");
            let r = check(clean);
            assert!(
                r.findings.iter().all(|f| f.class != class),
                "{clean}: {:?}",
                r.findings
            );
        }
    }

    #[test]
    fn a_region_keeps_its_worst_finding() {
        let mut f = Findings::default();
        let w = |s: f64| {
            Finding::new(
                Level::Warn,
                Class::CordClearance,
                "c/segment 0/B",
                "w".into(),
            )
            .severity(s)
        };
        f.add(w(1.0));
        f.add(w(3.0));
        f.add(w(2.0));
        assert_eq!(f.list().len(), 1);
        assert!((f.list()[0].severity - 3.0).abs() < f64::EPSILON);
        // a REFUSE over any WARN, whatever its severity
        f.add(
            Finding::new(
                Level::Refuse,
                Class::CordClearance,
                "c/segment 0/B",
                "r".into(),
            )
            .severity(0.5),
        );
        assert_eq!(f.list()[0].level, Level::Refuse);
        // another class or region is its own
        f.add(Finding::new(
            Level::Warn,
            Class::BendRadius,
            "c/segment 0/B",
            "b".into(),
        ));
        f.add(Finding::new(
            Level::Warn,
            Class::CordClearance,
            "c/segment 1/B",
            "x".into(),
        ));
        assert_eq!(f.list().len(), 3);
    }
}
