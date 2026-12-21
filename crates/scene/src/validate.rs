//! Involve's input rules (rung V.3): what a scene must hold before a
//! program of Involve's acts on it, beyond what the format's reader checks.
//!
//! The reader ([`Scene::parse`], [`Scene::load`]) reads what the Python
//! engine read, value for value, so that the scene oracle and the golden
//! set stay its proof; it takes `NaN`, `Infinity` and `1e999` (Python's
//! `json` reads all three, the last as infinity), a mass of zero, a step of
//! 1e-30 s, an empty body list.  None of those is a mechanism: each one
//! either stops a run at t = 0 with a message about the arithmetic (a NaN
//! mass gave "SVD did not converge") or runs for ever.  [`Scene::validate`]
//! refuses them at load, naming the field, and every entry point of the
//! program calls it after the reader (`involve run`, `check`, `pack`, the
//! viewer, a container's scene: [`Scene::load_valid`]).
//!
//! The rules, in the order they are checked (each refusal is a
//! [`SceneError`]: the field's path, what was found, what is expected):
//!
//! 1. **Every number is finite**, anywhere in the document, the parts kept
//!    as read included: `NaN`, `Infinity`, `-Infinity`, a number past
//!    1.8e308 (`1e999`) and an integer of more digits than a double holds
//!    are refused where they stand.
//! 2. **The structure**: at least one body; body names, cable names (each
//!    list) and tendon joints' bodies unique; every name a drive, a load or a
//!    joint gives is a body of the scene; a tendon joint's `parent` chain
//!    ends (no body is its own parent, directly or round a cycle); a
//!    body's `parent` (rung M.4b, serial joints) is another body of the
//!    scene and its chain ends at the world; a particle cable has at least
//!    two points (one segment).
//! 3. **Ranges**: each physical quantity within its bounds below.  A bound
//!    is a plausibility limit, not a property of the solver: wide enough
//!    for anything a maker builds (the golden set's values are quoted, and
//!    lie well inside), narrow enough that a number outside it is a slip -
//!    a unit (grams written as kilograms is inside; tonnes as grams is
//!    not), a sign, a missing decimal point - and that the solver's
//!    arithmetic stays far from overflow, underflow and runs that do not
//!    end.  [`LIMITS`] is the table, with each bound's reason; the README
//!    and 1.0.0's V.3 record quote it.
//!
//! Frames do not matter here: a bound on a vector is on each component (a
//! length) or on its norm (a direction, which the model makes unit).

use std::collections::{HashMap, HashSet};

use crate::error::{Path, SceneError};
use crate::json::Json;
use crate::model::{CablePretension, Kind, Scene};
use crate::read::label;
use crate::tendons::{CouplingRatio, JointSpringLay, NodeKind, SpringLay, TendonPretension};

/// One quantity's bounds: `lo <= x <= hi`, or `lo < x` when `open_lo`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limit {
    /// What it is, as a message says it.
    pub what: &'static str,
    /// The unit, as the format states it.
    pub unit: &'static str,
    /// The least value.
    pub lo: f64,
    /// Whether `lo` itself is refused (`x > lo`).
    pub open_lo: bool,
    /// The largest value.
    pub hi: f64,
    /// Why these bounds.
    pub reason: &'static str,
}

impl Limit {
    /// Whether `x` is inside (NaN never is).
    #[must_use]
    pub fn admits(&self, x: f64) -> bool {
        let above = if self.open_lo {
            x > self.lo
        } else {
            x >= self.lo
        };
        above && x <= self.hi
    }

    /// The bounds in words: `> 0 and <= 10000 kg`.
    #[must_use]
    pub fn expected(&self) -> String {
        let lo = if self.open_lo {
            format!("> {}", show(self.lo))
        } else {
            format!(">= {}", show(self.lo))
        };
        let unit = if self.unit.is_empty() {
            String::new()
        } else {
            format!(" {}", self.unit)
        };
        format!("{} {lo} and <= {}{unit}", self.what, show(self.hi))
    }

    /// What to change `x`, refused by this bound, to (rung AK.9): the
    /// side to move it to, the bound itself where it is admitted, and,
    /// when one of them lands inside, the value with its sign flipped or
    /// scaled by 1000 either way, the slips the bounds are drawn to catch
    /// (a sign, millimetres written as metres, grams as kilograms).
    /// A NaN, never admitted, is told to be a number within the bounds.
    #[must_use]
    pub fn adjustment(&self, x: f64) -> String {
        // a unit's qualifier, `m (each component)`, after the bound's words, not inside them
        // (rung AK.10, AK.9's verifier's note 6: "lower it to 1000 m (each component) or less")
        let (unit, qualifier) = match self.unit.split_once(" (") {
            Some((u, q)) => (format!(" {u}"), format!(" ({q}")),
            None if self.unit.is_empty() => (String::new(), String::new()),
            None => (format!(" {}", self.unit), String::new()),
        };
        let mut out = if x > self.hi {
            format!("lower it to {}{unit} or less{qualifier}", show(self.hi))
        } else if x.is_nan() {
            return format!("write a number within the bounds, {}", self.expected());
        } else if self.open_lo {
            format!("raise it above {}{unit}{qualifier}", show(self.lo))
        } else {
            format!("raise it to {}{unit} or more{qualifier}", show(self.lo))
        };
        out.push_str(&self.slip(x));
        out
    }

    /// " (the value with its sign flipped, 5, is inside)": the first of
    /// the slips [`Limit::adjustment`] names that lands `x` inside, or
    /// nothing.
    fn slip(&self, x: f64) -> String {
        let slips = [
            (-x, "with its sign flipped"),
            (x / 1000.0, "divided by 1000"),
            (x * 1000.0, "multiplied by 1000"),
        ];
        slips
            .iter()
            .find(|(y, _)| y.abs() > 0.0 && self.admits(*y))
            .map_or_else(String::new, |(y, how)| {
                format!(" (the value {how}, {}, is inside)", show(*y))
            })
    }

    /// What to change field `key`'s value `x` to when a rule before this
    /// bound refused it (a cord's `EA` not above 0, rung AK.13b, AK.9's
    /// verifier's note 5): "set `EA` between 1e-3 and 1e9 N", the bound
    /// itself, never "above 0", which the bound would refuse next; a slip
    /// named as [`Limit::adjustment`] names it.
    #[must_use]
    pub fn between(&self, key: &str, x: Option<f64>) -> String {
        let (unit, qualifier) = match self.unit.split_once(" (") {
            Some((u, q)) => (format!(" {u}"), format!(" ({q}")),
            None if self.unit.is_empty() => (String::new(), String::new()),
            None => (format!(" {}", self.unit), String::new()),
        };
        let lo = if self.open_lo { "above " } else { "" };
        format!(
            "set `{key}` between {lo}{} and {}{unit}{qualifier}{}",
            show(self.lo),
            show(self.hi),
            x.map_or_else(String::new, |x| self.slip(x))
        )
    }
}

/// A bound as a person writes it: `1e-6`, `10000`, `0.5`.
fn show(x: f64) -> String {
    if x != 0.0 && (x.abs() >= 1e5 || x.abs() < 1e-2) {
        format!("{x:e}")
    } else {
        format!("{x}")
    }
}

const fn lim(
    what: &'static str,
    unit: &'static str,
    lo: f64,
    open_lo: bool,
    hi: f64,
    reason: &'static str,
) -> Limit {
    Limit {
        what,
        unit,
        lo,
        open_lo,
        hi,
        reason,
    }
}

/// A coordinate or length in a body's frame or the world's (m): 1 km.
pub const LENGTH: Limit = lim(
    "a coordinate",
    "m (each component)",
    -1e3,
    false,
    1e3,
    "a maker's mechanism is under a few metres (the test scenes' largest coordinate is 2 m); \
     1 km keeps every squared distance and every count of samples along a length far from \
     overflow (a position of 1e308 once ran for ever)",
);
/// A body's mass (kg).
pub const MASS: Limit = lim(
    "a mass",
    "kg",
    1e-6,
    false,
    1e4,
    "1 mg to 10 t (the test scenes: 1.7 g to 1.7 kg); zero or negative has no inertia to step, \
     and past these the joint's equations against a cord's stiffness are a units slip that \
     halves the step without end",
);
/// A body's density (kg/m^3).
pub const DENSITY: Limit = lim(
    "a density",
    "kg/m^3",
    1.0,
    false,
    1e5,
    "air is 1.2 and osmium 22,590 (the test scenes: 1000 to 7850); outside, the mass the mesh \
     gives is the slip rule MASS refuses",
);
/// An inertia's diagonal (kg m^2).
pub const INERTIA: Limit = lim(
    "an inertia's diagonal",
    "kg m^2",
    1e-15,
    false,
    1e4,
    "a 1 mg body 30 micrometres across to a 10 t body 2 m across (the test scenes' least is \
     3.4e-8); zero or negative is not a body's",
);
/// An inertia's off-diagonal term (kg m^2).
pub const INERTIA_OFF: Limit = lim(
    "an inertia's product",
    "kg m^2",
    -1e4,
    false,
    1e4,
    "no larger than the largest diagonal INERTIA allows",
);
/// The norm of a direction the model makes unit (an axis, a normal).
pub const DIRECTION: Limit = lim(
    "a direction's length",
    "",
    1e-6,
    false,
    1e6,
    "it is made unit; zero has no direction, and a length past these loses its digits when \
     squared",
);
/// The norm of a body's quaternion (normalised by the model).
pub const QUATERNION: Limit = lim(
    "a quaternion's length",
    "",
    0.5,
    false,
    2.0,
    "it is normalised, so it need not be exactly unit (four rounded digits are not), but zero \
     is no rotation and a length far from 1 is a component dropped or doubled",
);
/// A cord's diameter (m); since rung F.3 (1.7.0) a spring's coil and wire
/// too, whose range is the same: its words were "a cord's diameter" until
/// then, and are "a diameter" so that a spring's refusal does not call its
/// coil a cord.
pub const DIAMETER: Limit = lim(
    "a diameter",
    "m",
    1e-6,
    false,
    0.1,
    "a cord's: a micrometre fibre to a 10 cm rope (the test scenes: 0.36 to 1 mm); a \
     spring's coil or wire: a 0.1 mm hairspring wire to a 10 cm coil, past which a size is a \
     units slip (millimetres written as metres)",
);
/// A cord's axial stiffness EA (N).
pub const EA: Limit = lim(
    "an axial stiffness EA",
    "N",
    1e-3,
    false,
    1e9,
    "a thread of rubber to a 70 mm steel bar (the test scenes: 2000 to 10000 N); zero or \
     negative is a cord that does not pull",
);
/// A cord's material density (kg/m^3).
pub const CORD_DENSITY: Limit = lim(
    "a cord's density",
    "kg/m^3",
    1.0,
    false,
    1e5,
    "as DENSITY (the test scenes: 485 to 970)",
);
/// A cord's material damping (s).
pub const DAMPING: Limit = lim(
    "a cord's damping",
    "s",
    0.0,
    false,
    10.0,
    "a time constant: the test scenes' is 3 to 13 ms; negative damping adds energy",
);
/// A tension (N): pretension, a breaking load, a running tension.
pub const TENSION: Limit = lim(
    "a tension",
    "N",
    0.0,
    false,
    1e7,
    "a cord pulls, never pushes (the test scenes' largest is 222 N); 10 MN is a crane's",
);
/// A breaking load (N), when given.
pub const BREAK_LOAD: Limit = lim(
    "a breaking load",
    "N",
    0.0,
    true,
    1e7,
    "as TENSION, and zero would judge every tension an overload",
);
/// The overload's safety factor.
pub const SAFETY_FACTOR: Limit = lim(
    "a safety factor",
    "",
    0.0,
    true,
    1e3,
    "the limit is the breaking load over it (the test scenes: 1 to 3); zero divides by zero",
);
/// A wrap's, drum's or bearing's radius (m); a cord's `min_bend_radius`
/// (rung V.7).
pub const RADIUS: Limit = lim(
    "a radius",
    "m",
    1e-6,
    false,
    1e3,
    "positive (a radius of zero has no wrap); 1 km as LENGTH (the test scenes: 0.72 to 12.5 mm)",
);
/// Whole turns on a via or wrap; since rung F.3 (1.7.0) a spring's active
/// coils too, which may be a fraction (its words were "whole turns" until
/// then).
pub const TURNS: Limit = lim(
    "turns",
    "",
    0.0,
    false,
    1e4,
    "a count; the test scenes' most is 7, and the capstan's exp(mu theta) overflows near \
     1e4 turns at mu 0.01; a spring's active coils are a few to a few hundred",
);
/// A drum's wound angle at the lay (rad): from the anchor to the take-off,
/// as the solver takes it (`crates/geom/src/route.rs`, `winding`).  It was
/// documented as a length in m until N.6 of the viewer batch (N.0's
/// finding 1); the number and the bound are unchanged, the words are.
pub const WOUND: Limit = lim(
    "a wound angle",
    "rad",
    0.0,
    false,
    1e4,
    "what is on the drum, from its anchor to the take-off (the test scenes' most is 81 rad, \
     12.9 turns; 1e4 rad is 1600 turns, as ANGLE); negative is not wound",
);
/// An angle (rad): a drum's anchor, a guide's span.
pub const ANGLE: Limit = lim(
    "an angle",
    "rad",
    -1e4,
    false,
    1e4,
    "1600 turns either way; past that a double's angle has lost its millimetres at a drum's \
     radius",
);
/// A friction coefficient.
pub const MU: Limit = lim(
    "a friction coefficient",
    "",
    0.0,
    false,
    100.0,
    "negative friction drives; the test scenes' friction table holds 10 as 'does not slip', \
     and 100 is past any exp(mu theta) a wrap can reach",
);
/// A drag (N or N m).
pub const DRAG: Limit = lim(
    "a drag",
    "N or N m",
    0.0,
    false,
    1e6,
    "a Coulomb drag opposes motion (the test scenes: 0.01 to 1)",
);
/// The tendon step, or the particle solver's (s).
pub const STEP: Limit = lim(
    "a step",
    "s",
    1e-7,
    false,
    1.0,
    "the test scenes' are 50 us to 1 ms, and a step is halved where it fails; below 0.1 us a \
     one-second run is ten million steps before any halving (a step of 1e-300 once ran for \
     ever), and over 1 s no motion of a mechanism is resolved",
);
/// A run's duration (s).
pub const DURATION: Limit = lim(
    "a duration",
    "s",
    0.0,
    true,
    3600.0,
    "a stroke is seconds (the test scenes' longest is 16.25 s); an hour at the default 0.1 ms \
     step is 36 million steps, and every frame is kept in memory until the files are written",
);
/// Frames a second.
pub const OUTPUT_RATE: Limit = lim(
    "an output rate",
    "frames/s",
    0.0,
    true,
    1e6,
    "frames a second (the test scenes: 100 to 200,000); zero has no frames",
);
/// A Newton tolerance (N or N m).
pub const NEWTON_TOL: Limit = lim(
    "a Newton tolerance",
    "N or N m",
    0.0,
    true,
    1e3,
    "a residual force (the test scenes: 2.8e-7 to 6.7e-6); zero is never reached",
);
/// Newton iterations, or the particle solver's iteration counts.
pub const ITERATIONS: Limit = lim(
    "an iteration count",
    "",
    1.0,
    false,
    1e6,
    "at least one (the test scenes: 2 to 40)",
);
/// A count that may be zero (friction iterations, settling steps).
pub const COUNT: Limit = lim(
    "a count",
    "",
    0.0,
    false,
    1e9,
    "not negative (the test scenes' most is 400)",
);
/// A time a setting gives (s): a route interval, a stall window, a
/// damping cut-off.
pub const TIME: Limit = lim(
    "a time",
    "s",
    0.0,
    false,
    3600.0,
    "as DURATION; not negative",
);
/// A spacing or sample distance (m).
pub const SPACING: Limit = lim(
    "a spacing",
    "m",
    1e-7,
    false,
    1.0,
    "the test scenes' are 90 um to 61 mm; the cord is resampled at it (the count is bounded \
     at 2^32; this keeps it near what memory holds)",
);
/// A distance the particle solver keeps (m): play, margins, targets.
pub const SMALL_LENGTH: Limit = lim(
    "a distance",
    "m",
    0.0,
    false,
    1.0,
    "not negative; the test scenes' are 1 um to 37 mm",
);
/// The deflection the meshes were made at (m).
pub const DEFLECTION: Limit = lim(
    "a mesh deflection",
    "m",
    1e-9,
    false,
    1e-2,
    "an STL holds float32: at 0.1 m from its origin a coordinate's last digit is 7e-9 m, so \
     a deflection under 1 nm cannot be what the mesh was made at; the guides' samples are \
     spaced by it (the test scenes: 0.5 to 1 um)",
);
/// The least wall the design allows (m).
pub const MIN_WALL: Limit = lim(
    "a wall thickness",
    "m",
    0.0,
    true,
    1.0,
    "positive (the test scenes: 0.5 mm)",
);
/// Gravity, each component (m/s^2).
pub const GRAVITY: Limit = lim(
    "gravity",
    "m/s^2 (each component)",
    -1e3,
    false,
    1e3,
    "100 g either way (the test scenes: 9.81)",
);
/// A force a load applies, each component (N).
pub const FORCE: Limit = lim(
    "a force",
    "N (each component)",
    -1e7,
    false,
    1e7,
    "as TENSION (the test scenes' largest is 30 N)",
);
/// A time in a table (s).
pub const TABLE_TIME: Limit = lim("a table's time", "s", -3600.0, false, 3600.0, "as DURATION");
/// A joint coordinate a drive prescribes (rad or m), or its speed.
pub const DRIVE_VALUE: Limit = lim(
    "a drive's angle, position or speed",
    "rad, m, rad/s or m/s",
    -1e4,
    false,
    1e4,
    "as ANGLE (the test scenes' largest is 72 rad)",
);
/// A motor's duty.
pub const DUTY: Limit = lim(
    "a duty",
    "",
    -1.0,
    false,
    1.0,
    "the share of the supply the motor is given, signed: -1 to 1 by definition",
);
/// A motor's torque (N m).
pub const TORQUE: Limit = lim(
    "a torque",
    "N m",
    0.0,
    true,
    1e6,
    "positive (the test scenes: 0.13 to 0.29 N m)",
);
/// A motor's no-load speed (rad/s).
pub const SPEED: Limit = lim(
    "a no-load speed",
    "rad/s",
    0.0,
    true,
    1e5,
    "positive; 1e5 rad/s is a million rpm (the test scenes: 65 rad/s)",
);
/// A motor's current (A).
pub const CURRENT: Limit = lim("a current", "A", 0.0, false, 1e4, "not negative");
/// A share (0 to 1].
pub const FRACTION: Limit = lim(
    "a fraction",
    "",
    0.0,
    true,
    1.0,
    "a share of the no-load speed (the test scenes: 0.05)",
);
/// A guide's numbers: lengths (m), angles (rad), direction components.
pub const GUIDE: Limit = lim(
    "a guide's number",
    "m, rad or a direction's component",
    -1e3,
    false,
    1e3,
    "as LENGTH; an angle span past 1000 rad is 160 turns, and every guide is sampled along \
     its extent (the test scenes' largest is 8.3 rad)",
);

/// The rules a scene is read under beyond each field's type and bounds,
/// in words: the reader's (`Scene::load`, the format's own checks) and
/// this module's structure rules (rule 2 above).  `docs/scene-format.md`
/// lists them (`crate::format::reference`); each is refused by name, and
/// each refusal has its test (this crate's `tests/`, the V.3 record).
pub const RULES: &[&str] = &[
    // rung AN.7: the one version the input commands read, crate::FORMAT_VERSION and the last
    // earlier one; `format`'s test `the_versions_in_words_are_the_readers` holds this line to them
    "the file is one JSON object whose `involve_scene` is 19 (a scene of versions 1 to 18 is \
     refused by name, `involve migrate` rewriting it);",
    "every number is finite: NaN, Infinity and numbers past 1.8e308 (`1e999`) are refused \
     where they stand, anywhere in the document;",
    "a number field holds a number (not a string or a boolean), an integer field an integer \
     (or a float with no fraction), a vector three numbers, a quaternion four;",
    "the document's top level, `bodies[]`, `drives[]`, `cords[]` and their nodes, `joints[]` \
     and their pins, `springs[]`, `couplings[]`, `pins[]`, `slots[]`, `laws[]`, `forces[]`, \
     `contacts[]`, `scenario` and `solver` hold only the fields this page lists for them \
     (any other is refused, naming the fields they have, or the one meant); elsewhere a \
     field the format does not read is kept as written and not read;",
    "there is at least one body, and the bodies' names are unique, as are the cords', the \
     joint entries' bodies (one entry a body), the springs' names, the \
     couplings' names, the names of the pins and the slots (one list), the laws' names and \
     the force laws' names;",
    "every body a node, a joint (`body` and `parent`), a drive, a load or a stop names is a \
     body of the scene, and a stop's `face_a` and `face_b` are `face` guides of its bodies;",
    "a body's `parent` is another body of the scene, and its chain of parents ends at the \
     world (no body is its own parent, directly or round a cycle) within CHAIN;",
    // rung X.2 (1.14.0): the screw; rung AC.2 (1.19.0): the cylindrical joint, and the free body
    "a `slide`, `hinge`, `driven`, `screw` or `cylindrical` body has an `axis`;",
    // rung AC.2 (1.19.0): the joints of more than one coordinate
    "a `ball` body has a `point`, and a `universal` body a `point`, an `axis_a` and an `axis_b`, \
     the two axes across each other at the scene's pose (the cosine of the angle between them, \
     made unit, within AXES_PARALLEL's bound); no other kind has a `point`, an `axis_a` or an \
     `axis_b`, and neither a ball nor a universal an `axis`; a `ball`, `cylindrical`, \
     `universal` or `free` body gives its `mass` and its `inertia`, and a `free` body has no \
     `parent`;",
    "a drive on a `cylindrical` body names the coordinate it drives, `on` \"turn\" or \
     \"travel\", and one on a `universal` body `on` \"a\" or \"b\"; no drive on any other \
     kind gives `on`, and none is on a `ball` or a `free` body;",
    "a `screw` body has a `pitch` > 0 and a `hand`, \"right\" or \"left\", and no other kind \
     has either; a screw's `joints[]` entry that gives `mu` gives the thread's mean \
     `radius` > 0, and only a screw's gives `flank_angle`; a coupling's body is not a screw;",
    // rung AN.7: the reader takes bodies alone; `run`, `check` and `pack` refuse them
    // (`Scene::runnable`)
    "`cords` may be empty or left out; a scene the input commands (`run`, `check`, `pack`) \
     are given has a cord, a drive or another element (a joint entry, a spring, a coupling, \
     a pin, a slot, a law, a force law, a stop, a contact or a load): bodies alone are \
     refused at `cords`, having nothing to run;",
    "a cord's route has at least two nodes, an `end` or a `drum` at each end and \
     `via`, `wrap` or `runner` nodes between; `EA`, `diameter` and a wrap's or drum's `radius` are \
     > 0; it is laid at a `pretension` or with `slack`, not both, and a pretension given per \
     segment has one tension for each segment;",
    // rung AB.2 (1.18.0): a belt
    "a `closed` cord has at least two nodes, each a `via` or a `wrap` (no `end`, \
     `drum` or `runner`, no `twist` and no `bears_on`, and named by no other cord's \
     `bears_on`), one segment for each node, and gives a `pretension` or a `slack` (`\"slack\": \
     0` for a belt laid at its route's length); a node's `teeth` is given on a `wrap` only;",
    // rung J.1 (1.9.0); the rules are printed by `involve limits`, whose words name no rung
    "a node's `twist` stands on a segment whose two nodes are each an `end` or a `runner` \
     (with no runner, the first node of a route of two `end` nodes; not on a `via`, a `wrap`, \
     a `drum` or the route's last node); its `radius` is > 0 and its `axis` not zero, and its \
     `radius`, `axis` and `point` are held to GUIDE as a cylinder guide's are; on a `runner` \
     they are not given, the runner's guide's cylinder being the twist's;",
    // rung K.2 (1.10.0)
    "a `runner` stands between two twisted segments, or between a twisted segment and an \
     `end`; its `guide` is the one guide of its own body with that name, and a `cylinder`; a \
     `guide` or a node's `bears_on` is given on a runner only;",
    "a `bears_on` (a runner's, or a twist's) names, by `cable` and `node` (its index from 0), \
     a `via` or a `wrap` of another cord on the body of the node it is given on, each \
     such node once;",
    "a spring's `stiffness` is > 0 and its `damping` >= 0; it is laid at a `preload` or at a \
     `rest_length` > 0, not both, its ends apart at the lay and a `preload` < k times its \
     length there (the rest length it leaves > 0, judged at the lay); its travel's `min_length` and `max_length`, each > 0, are \
     given with `min_length` < `max_length` when both are; its `diameter`, `wire_diameter` \
     and `turns`, when given, are > 0; its `body_a` and `body_b` are bodies of the scene;",
    // rung X.2 (1.14.0): the joint spring
    "a spring that names a `joint` (a joint spring) names a body of the scene with one joint \
     coordinate (a `hinge`, a `driven` hinge, a `slide` or a `screw`: not `fixed`), and gives \
     none of `body_a`, `point_a`, `body_b`, `point_b`, `rest_length`, `min_length` and \
     `max_length`; its `stiffness` and `damping` are >= 0, not both 0; it is laid at a \
     `preload` or at a `rest`, not both, and neither on a stiffness of 0; its \
     `max_deflection`, when given, is > 0; `rest` and `max_deflection` are a joint spring's \
     only;",
    // rung AN.9 (2.0.0's item 4): the real spring's drawn form
    "a spring's `form`, when given, is `\"helical\"`, `\"spiral\"`, `\"leaf\"` or \
     `\"strut\"`, a spiral on a joint spring only and a joint spring of stiffness 0 (a \
     damper) `\"strut\"` or none; its `length` is given only where it is drawn (a helical \
     coil or a leaf on a joint, a strut or a damper), its `width` on a leaf only and its \
     `rod` on a strut or a damper only, each > 0 (`length` and `width` held to \
     DISPLAY_LENGTH, `rod` to DIAMETER) and the `rod` under the `diameter` when both are \
     given;",
    // rung AN.10 (2.0.0's item 4): sizes from the scene
    "a coupling's `kind`, when given, is `\"gear\"`, `\"rack\"`, `\"worm\"`, `\"bevel\"` \
     or `\"belt\"`: `\"rack\"` on a hinge and a slide and only there, none on two slides; its \
     gears' plane is given by `z` (held to LENGTH) or by `point` (each component held to \
     LENGTH), not both, and neither on two slides; its `length` is a rack's (a hinge and a \
     slide) or a worm's only; a slot's `length`, a contact's and a law's `size` and a \
     damper's `length` (a force law's of kind `damper` only) are held to DISPLAY_LENGTH;",
    // rung U.2 (1.12.0)
    "a coupling's `body_a` and `body_b` are two bodies of the scene, each a `hinge`, a \
     `driven` hinge or a `slide` (not `fixed`), whose joints are on one parent (both on the \
     world or both on one body: a planetary train's moving carrier is refused), not both \
     given by a drive's angle table or velocity; no set of couplings closes a cycle over the \
     bodies (two couplings on one pair included); its `ratio` is not 0 and finite, given on \
     two hinges or two slides, or derived from `pitch_radius_a` and `pitch_radius_b` (each \
     > 0) on two hinges, or from the hinge's pitch radius alone on a hinge and a slide (a \
     rack, where `ratio` and the slide's radius are refused); its `efficiency` is in (0, 1] \
     and its `backlash` >= 0; beside a `ratio` on two hinges, either pitch radius or both may \
     be given (held to PITCH_RADIUS), drawn and not read by the solver;",
    // rung W.2 (1.13.0)
    "a pin's or a slot's `body_a` and `body_b` are two bodies of the scene, each with a \
     joint coordinate on its chain to the world (a `hinge`, a `driven` hinge or a `slide`, \
     itself or a parent); a pin's `axis` and a slot's `line_dir` and `axis` are not zero; the \
     scene is drawn closed: a pin's two points meet, and a slot's point lies on its line, at \
     the scene's pose within PIN_GAP (the distance named when they do not); a scene has at \
     most PINS pins and slots together;",
    // rung Y.2 (1.15.0)
    "a contact's `name` is unique among the contacts; its `body_a` and `body_b` are two \
     bodies of the scene (not one), and its `guide_a` and `guide_b` each the one guide of \
     its body with that name; `guide_a` is a `face` (its `point`), a `cylinder` or an \
     `edge` and `guide_b` a `face` or a `bore`, and the two make one of the four pairs: a \
     point on a face, a cylinder on a face, a cylinder in a bore, an edge on a face; a bore \
     is a full turn, its axis and its cylinder's parallel at the scene's pose within \
     AXES_PARALLEL, and its radius over the cylinder's by CLEARANCE;",
    // rung Z.2 (1.16.0)
    "a law's `body_a` and `body_b` are two bodies of the scene, each a `hinge`, a `driven` \
     hinge or a `slide` (not `fixed`, `free` or a `screw`), not both given by a drive's angle \
     table or velocity; its `profile` has two rows or more and at most LAW_ROWS, each two \
     numbers [q_a, f], `q_a` strictly increasing, each `q_a` held to ANGLE on a hinge \
     `body_a` and to LENGTH on a slide, each `f` by `body_b`'s joint the same way; its \
     `sense` is \">=\" or \"<=\" and its `interp`, when given, \"linear\" or \"spline\"; its \
     `period`, when given, is the table's span (its last row's `q_a` less its first's, to \
     the rounding of that subtraction) and the table closes under it (its last row's `f` \
     its first's); its `point` is held to LENGTH, and a `mu` (held to MU) is given only \
     beside a `point`;",
    // rung AD.2 (1.20.0)
    "a force law's `kind` is \"magnet\", \"damper\" or \"bumper\", and it gives no field \
     of another kind; its `body_a` and `body_b` (left out, the world) are bodies of the \
     scene and its points are held to LENGTH; a magnet gives either `F0` > 0 with `g0` \
     (held to MAGNET_FORCE and MAGNET_GAP) or a `table`, not both; a table has two rows or \
     more and at most FORCE_TABLE_ROWS, each two numbers [gap, force], each gap held to \
     LENGTH and each force to MAGNET_FORCE (never negative), its first gap 0, its gaps \
     strictly increasing, its forces never rising and its last force 0; a damper's \
     `damping` is given and > 0; a bumper's `stiffness` is > 0 (held to STIFFNESS) and its \
     `damping` >= 0 (both dampings held to SPRING_DAMPING), and it is laid at a `preload` \
     >= 0 (held to FORCE) or at a `rest_length` > 0 (held to LENGTH), not both;",
    "a `color` (a body's, a cord's, a spring's; a coupling's, a `wrap`'s or a \
     `drum`'s, a force law's, a stop's, a contact's) is a string `\"#rrggbb\"`: a `#` and six \
     hexadecimal digits;",
    // rung AH.3 (1.23.0)
    "a display field is read by no solver and no output, and by the design check only to \
     warn where a solver field contradicts it; it is given or left out, never null: each \
     length (a coupling's `face_width`, a `wrap`'s or a cord's `width`, a `drum`'s \
     `length`, a pin's, a slot's or a screw's joint's `diameter`, a stop's `depth`, a force \
     law's `size`) is held to DISPLAY_LENGTH and a coupling's `teeth_a` and `teeth_b`, whole \
     numbers, to TEETH; a node's `width` is a `wrap`'s only, its `length` a `drum`'s only and \
     its `color` either's; a joint's `diameter` is a screw's only; a coupling's teeth are \
     given on a hinge's side only;",
    // rung AH.8 (1.23.0)
    "a body's `shape` (or null, not given) is a `box` with its `size`, three sides, or a \
     `cylinder` with its `radius` and `length`, each held to DISPLAY_LENGTH, and no field of \
     the other type; its `offset`, when given, lists only a `position`, held to LENGTH, and a \
     `quaternion`, whose length QUATERNION holds; nothing in it is null;",
    // rung AA.2 (1.17.0)
    "a joint's `pin_radius` is a hinge's (`hinge` or `driven`), > 0 and held to RADIUS; its \
     `pin` is a hinge's or a slide's (refused on a `fixed`, `free` or `screw` body), lists \
     only `radius`, `material`, `break_load` and `safety_factor`, its `radius` > 0 and held \
     to RADIUS, its `break_load` > 0 and held to BREAK_LOAD, its `safety_factor` >= 1 and \
     held to SAFETY_FACTOR; given both, `pin_radius` is the `pin`'s `radius`;",
    "a joint's `noback` is true, 1 or -1; its `duty_cap` rows have increasing angles and caps \
     >= 0; its `drag` is >= 0; its `parent` chain ends (no body slides on itself, directly or \
     round a cycle);",
    "a scene with guides gives `mesh_deflection` > 0; a guide's `kind` is one of the seven, \
     its axis or normal is not zero, and its own geometry holds (a helix's `groove_radius` \
     between 0 and `radius`, `pitch` > 0, `extent` in (0, pi]; a rim's surface wider than its \
     hole and not along it).",
    // (rung AN.7: "a particle cable's route has at least two points" left with the particle
    // solver's `cables`, which version 19 does not have; the reader of versions 1 to 18 keeps
    // the rule)
];

/// Every bound, for the record and the tests: (the name a message uses,
/// the limit).
pub const LIMITS: &[(&str, Limit)] = &[
    ("LENGTH", LENGTH),
    ("MASS", MASS),
    ("DENSITY", DENSITY),
    ("INERTIA", INERTIA),
    ("INERTIA_OFF", INERTIA_OFF),
    ("DIRECTION", DIRECTION),
    ("QUATERNION", QUATERNION),
    ("DIAMETER", DIAMETER),
    ("EA", EA),
    ("CORD_DENSITY", CORD_DENSITY),
    ("DAMPING", DAMPING),
    ("TENSION", TENSION),
    ("BREAK_LOAD", BREAK_LOAD),
    ("SAFETY_FACTOR", SAFETY_FACTOR),
    ("RADIUS", RADIUS),
    ("TURNS", TURNS),
    ("WOUND", WOUND),
    ("ANGLE", ANGLE),
    ("MU", MU),
    ("DRAG", DRAG),
    ("STEP", STEP),
    ("DURATION", DURATION),
    ("OUTPUT_RATE", OUTPUT_RATE),
    ("NEWTON_TOL", NEWTON_TOL),
    ("ITERATIONS", ITERATIONS),
    ("COUNT", COUNT),
    ("TIME", TIME),
    ("SPACING", SPACING),
    ("SMALL_LENGTH", SMALL_LENGTH),
    ("DEFLECTION", DEFLECTION),
    ("MIN_WALL", MIN_WALL),
    ("GRAVITY", GRAVITY),
    ("FORCE", FORCE),
    ("TABLE_TIME", TABLE_TIME),
    ("DRIVE_VALUE", DRIVE_VALUE),
    ("DUTY", DUTY),
    ("TORQUE", TORQUE),
    ("SPEED", SPEED),
    ("CURRENT", CURRENT),
    ("FRACTION", FRACTION),
    ("GUIDE", GUIDE),
    ("SLACK", SLACK),
    ("BEARING", BEARING),
    ("DUTY_CAP", DUTY_CAP),
    ("DAMPING_RATE", DAMPING_RATE),
    ("CHAIN", CHAIN),
    ("STIFFNESS", STIFFNESS),
    ("SPRING_DAMPING", SPRING_DAMPING),
    ("TWIST_TURNS", TWIST_TURNS),
    ("STRETCH", STRETCH),
    ("PITCH_RADIUS", PITCH_RADIUS),
    ("RATIO", RATIO),
    ("BACKLASH", BACKLASH),
    ("PIN_GAP", PIN_GAP),
    ("PINS", PINS),
    ("SCREW_PITCH", SCREW_PITCH),
    ("FLANK_ANGLE", FLANK_ANGLE),
    ("JOINT_STIFFNESS", JOINT_STIFFNESS),
    ("JOINT_DAMPING", JOINT_DAMPING),
    ("JOINT_PRELOAD", JOINT_PRELOAD),
    ("AXES_PARALLEL", AXES_PARALLEL),
    ("CLEARANCE", CLEARANCE),
    ("LAW_ROWS", LAW_ROWS),
    ("MAGNET_FORCE", MAGNET_FORCE),
    ("MAGNET_GAP", MAGNET_GAP),
    ("FORCE_TABLE_ROWS", FORCE_TABLE_ROWS),
    ("DISPLAY_LENGTH", DISPLAY_LENGTH),
    ("TEETH", TEETH),
    ("STRICT", STRICT),
];

type R = Result<(), SceneError>;

/// `x` within `l`, or the refusal naming `p`.
fn check(p: &Path, x: f64, l: &Limit) -> R {
    if l.admits(x) {
        Ok(())
    } else {
        Err(SceneError::limit(p, x, num_text(x), l))
    }
}

/// A signed value whose size `|x|` is within `l` (a coupling's ratio), the
/// value named as written.
fn check_size(p: &Path, x: f64, l: &Limit) -> R {
    if l.admits(x.abs()) {
        Ok(())
    } else {
        Err(
            SceneError::limit(p, x.abs(), num_text(x), l).adjusted(format!(
                "{}, its size (the sign is kept)",
                l.adjustment(x.abs())
            )),
        )
    }
}

/// An optional value within `l`.
fn check_opt(p: &Path, x: Option<f64>, l: &Limit) -> R {
    x.map_or(Ok(()), |x| check(p, x, l))
}

/// An integer within `l`.
#[expect(
    clippy::cast_precision_loss,
    reason = "a count compared with a bound of at most 1e9: exact in a double"
)]
fn check_int(p: &Path, x: i64, l: &Limit) -> R {
    check(p, x as f64, l)
}

/// Every component of a vector within `l`, each named by its index.
fn check_each(p: &Path, v: &[f64], l: &Limit) -> R {
    for (i, x) in v.iter().enumerate() {
        check(&p.item(i, None), *x, l)?;
    }
    Ok(())
}

/// A universal's `axis_b` across its `axis_a` (rung AC.2, 1.19.0): the
/// cosine of the angle between the two made unit, `|a . b| / (|a| |b|)`,
/// within [`AXES_PARALLEL`]'s bound, the tolerance the reader holds a unit
/// axis to (a contact's pin and bore parallel, the sine there): a gimbal
/// drawn square is square to a few ulps, and an axis written off by a
/// digit is far past it.  Both lengths are held to [`DIRECTION`] first.
fn across(p: &Path, a: [f64; 3], b: [f64; 3]) -> R {
    let cosine = dot(a, b).abs() / (norm(a) * norm(b));
    if cosine <= AXES_PARALLEL.hi {
        Ok(())
    } else {
        Err(SceneError::new(
            p,
            format!(
                "{} at {} to axis_a {} (the cosine of the angle between them)",
                show3(b),
                num_text(cosine),
                show3(a)
            ),
            format!(
                "axis_b across axis_a: the cosine of the angle between the two, made unit, at \
                 most {} (AXES_PARALLEL's bound, the tolerance on a unit axis)",
                num_text(AXES_PARALLEL.hi)
            ),
            format!(
                "turn `axis_b` square to `axis_a` (their dot product 0), e.g. {}",
                show3(sub(b, scale(dot(a, b) / dot(a, a), a)))
            ),
        ))
    }
}

/// A direction: its norm within [`DIRECTION`].
fn check_dir(p: &Path, v: [f64; 3]) -> R {
    let n = v.iter().map(|x| x * x).sum::<f64>().sqrt();
    if DIRECTION.admits(n) {
        Ok(())
    } else {
        Err(SceneError::new(
            p,
            format!("{v:?} (length {})", num_text(n)),
            DIRECTION.expected(),
            if n > 0.0 && n.is_finite() {
                format!(
                    "write a unit vector, {} made unit",
                    show3(scale(1.0 / n, v))
                )
            } else {
                "write a direction of length 1, [0, 0, 1] for +z".to_string()
            },
        ))
    }
}

/// A number as a message shows it: as the scene's JSON writes it
/// (Python's repr: `1e+300`, `NaN`, `Infinity`).
fn num_text(x: f64) -> String {
    crate::json::dumps(&Json::Float(x), &crate::json::DumpOptions::compact())
}

/// A world vector as a message shows it: three numbers as the scene's JSON
/// writes them.
fn show3(v: [f64; 3]) -> String {
    format!(
        "[{}, {}, {}]",
        num_text(v[0]),
        num_text(v[1]),
        num_text(v[2])
    )
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn norm(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}

fn scale(k: f64, a: [f64; 3]) -> [f64; 3] {
    [k * a[0], k * a[1], k * a[2]]
}

/// A body-frame vector `v` turned into the world at the scene's pose: by
/// the body's quaternion (x, y, z, w) made unit, as the model normalises
/// it (`QUATERNION` holds its length in [0.5, 2]); `v + 2 w (u x v) + 2 u x
/// (u x v)`, u the quaternion's vector part.
fn turn(body: &crate::model::Body, v: [f64; 3]) -> [f64; 3] {
    rotate(body.quaternion, v)
}

/// `v` turned by the quaternion `q` (x, y, z, w) made unit.
fn rotate(q: [f64; 4], v: [f64; 3]) -> [f64; 3] {
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    let (axis, w) = ([q[0] / len, q[1] / len, q[2] / len], q[3] / len);
    let cross = |a: [f64; 3], c: [f64; 3]| {
        [
            a[1] * c[2] - a[2] * c[1],
            a[2] * c[0] - a[0] * c[2],
            a[0] * c[1] - a[1] * c[0],
        ]
    };
    let twice = scale(2.0, cross(axis, v));
    let more = cross(axis, twice);
    [
        v[0] + w * twice[0] + more[0],
        v[1] + w * twice[1] + more[1],
        v[2] + w * twice[2] + more[2],
    ]
}

/// A body-frame point `p` in the world at the scene's pose: the body's
/// `position` (a world point, a child's too) and its turn.
fn world(body: &crate::model::Body, p: [f64; 3]) -> [f64; 3] {
    let t = turn(body, p);
    [
        body.position[0] + t[0],
        body.position[1] + t[1],
        body.position[2] + t[2],
    ]
}

/// A world point `w` in `body`'s frame at the scene's pose, the inverse
/// of [`world`]: the point a refusal's adjustment names (rung AK.9, a pin
/// drawn open: where its `point_b` would close it).
fn local(body: &crate::model::Body, w: [f64; 3]) -> [f64; 3] {
    let q = body.quaternion;
    rotate([-q[0], -q[1], -q[2], q[3]], sub(w, body.position))
}

/// A quaternion's adjustment (rung AK.9): the quaternion made unit, which
/// the model would have turned by, or the identity where it has no
/// length to divide by.
fn quat_adjust(q: [f64; 4], len: f64) -> String {
    if len > 0.0 && len.is_finite() {
        format!(
            "write it made unit, [{}, {}, {}, {}] (x, y, z, w)",
            num_text(q[0] / len),
            num_text(q[1] / len),
            num_text(q[2] / len),
            num_text(q[3] / len)
        )
    } else {
        "write a unit quaternion (x, y, z, w), [0, 0, 0, 1] for no turn".to_string()
    }
}

/// Rule 1: every number in `v` finite, the first that is not named.
fn finite(v: &Json, p: &Path) -> R {
    match v {
        Json::Int(_) | Json::Null | Json::Bool(_) | Json::Str(_) => Ok(()),
        Json::Float(x) if x.is_finite() => Ok(()),
        Json::Float(_) | Json::BigInt(_) => {
            if v.as_f64().is_some_and(f64::is_finite) {
                return Ok(());
            }
            Err(SceneError::new(
                p,
                format!("{} (not a finite number)", v.brief()),
                "a finite number (NaN, Infinity and numbers past 1.8e308 such as 1e999 are not \
                 quantities)",
                "write a finite number in its place (a quantity of the scene's units), or remove the \
                 field where it has a default",
            ))
        }
        Json::Array(a) => {
            for (i, x) in a.iter().enumerate() {
                finite(x, &p.item(i, label(x)))?;
            }
            Ok(())
        }
        Json::Object(kv) => {
            for (k, x) in kv {
                finite(x, &p.key(k))?;
            }
            Ok(())
        }
    }
}

/// Every number of a guide (a subtree of the document) within [`GUIDE`].
fn guide_numbers(v: &Json, p: &Path) -> R {
    match v {
        Json::Array(a) => {
            for (i, x) in a.iter().enumerate() {
                guide_numbers(x, &p.item(i, None))?;
            }
            Ok(())
        }
        Json::Object(kv) => {
            for (k, x) in kv {
                guide_numbers(x, &p.key(k))?;
            }
            Ok(())
        }
        _ => match v.as_f64() {
            Some(x) => check(p, x, &GUIDE),
            None => Ok(()),
        },
    }
}

/// The first name that appears twice in `names` (with the second's index).
fn duplicate<'a>(names: impl IntoIterator<Item = &'a str>) -> Option<(usize, &'a str)> {
    let mut seen = HashSet::new();
    names
        .into_iter()
        .enumerate()
        .find(|(_, n)| !seen.insert(*n))
}

/// A body's `parent` (rung M.4b, serial joints) is another body of the
/// scene, and its chain of parents ends at the world: no body is its own
/// parent, directly or round a cycle (rule 2).  The chain's depth is a
/// range ([`CHAIN`], rule 3, [`Scene::ranges`]).
fn body_chains(bp: &Path, bodies: &[crate::model::Body], known: &dyn Fn(Path, &str) -> R) -> R {
    let index: HashMap<&str, usize> = bodies
        .iter()
        .enumerate()
        .map(|(i, b)| (b.name.as_str(), i))
        .collect();
    for (i, b) in bodies.iter().enumerate() {
        let Some(p) = &b.parent else { continue };
        let at = bp.item(i, Some(&b.name)).key("parent");
        known(at.clone(), p)?;
        if *p == b.name {
            return Err(SceneError::new(
                &at,
                format!("{p:?}, the body itself"),
                "the name of another body (a joint is on a body other than its own)",
                "name another body as `parent`, or remove `parent` for a joint on the world",
            ));
        }
    }
    for (i, b) in bodies.iter().enumerate() {
        // follow the chain: it must end within as many links as there are bodies, or it goes
        // round (every name in it is known, from the loop above)
        let mut chain = vec![b.name.as_str()];
        let mut at = i;
        while let Some(p) = bodies[at].parent.as_deref() {
            chain.push(p);
            if p == b.name {
                return Err(SceneError::new(
                    &bp.item(i, Some(&b.name)).key("parent"),
                    format!("the chain {}", chain.join(" -> ")),
                    "a chain of parents that ends at the world (a body cannot be carried by \
                     itself, directly or round a cycle)",
                    "break the cycle: give one body of the chain a `parent` outside it, or none (the \
                     world)",
                ));
            }
            if chain.len() > bodies.len() + 1 {
                break;
            }
            let Some(&n) = index.get(p) else { break };
            at = n;
        }
    }
    Ok(())
}

/// The parents above body `i` (0 for a body on the world), the chain known
/// to end ([`body_chains`]); `None` past `bodies.len()` links, which a
/// chain that ends never reaches.
fn depth(bodies: &[crate::model::Body], i: usize) -> Option<usize> {
    let mut n = 0;
    let mut at = i;
    while let Some(p) = bodies[at].parent.as_deref() {
        n += 1;
        if n > bodies.len() {
            return None;
        }
        at = bodies.iter().position(|b| b.name == p)?;
    }
    Some(n)
}

/// A tendon joint's `parent` chain ends: no body slides on itself,
/// directly or round a cycle (rule 2).
fn joint_chains(jp: &Path, t: &crate::tendons::Tendons) -> R {
    let parent: HashMap<&str, &str> = t
        .joints
        .iter()
        .filter_map(|j| j.parent.as_deref().map(|p| (j.body.as_str(), p)))
        .collect();
    for (i, j) in t.joints.iter().enumerate() {
        // follow the chain: it must end within as many links as there
        // are joints, or it goes round
        let mut at = j.body.as_str();
        let mut chain = vec![at];
        while let Some(&p) = parent.get(at) {
            chain.push(p);
            if p == j.body {
                return Err(SceneError::new(
                    &jp.item(i, Some(&j.body)).key("parent"),
                    format!("the chain {}", chain.join(" -> ")),
                    "a parent chain that ends (a body cannot slide on itself, directly or \
                     round a cycle)",
                    "break the cycle: give one joint of the chain a `parent` outside it, or none (the \
                     world)",
                ));
            }
            if chain.len() > t.joints.len() + 1 {
                break;
            }
            at = p;
        }
    }
    Ok(())
}

impl Scene {
    /// [`Scene::load`] and then [`Scene::validate`]: what every entry
    /// point of the program reads a scene file with (rung V.3).
    ///
    /// # Errors
    ///
    /// What [`Scene::load`] refuses, or what [`Scene::validate`] refuses, the
    /// error naming the file and the field.
    pub fn load_valid(path: impl AsRef<std::path::Path>) -> Result<Scene, SceneError> {
        let path = path.as_ref();
        let s = Scene::load(path)?;
        s.validate()
            .map_err(|e| e.in_file(path.display().to_string()))?;
        Ok(s)
    }

    /// Checks the input rules of the module docs: every number finite,
    /// the structure whole, every quantity within its [`LIMITS`].  A scene
    /// the reader took and this refuses is one the program does not act
    /// on.
    ///
    /// # Errors
    ///
    /// The first rule broken; the error names the field's path (a body by
    /// its name), the value found and the bounds expected.
    pub fn validate(&self) -> Result<(), SceneError> {
        let root = Path::root();
        let rules = || {
            finite(self.doc(), &root)?;
            self.structure(&root)?;
            self.ranges(&root)?;
            self.loops(&root)?;
            self.contacts(&root)
        };
        // rung AN.5: a scene read as version 19 is refused at its own layout's paths
        rules().map_err(|e| crate::migrate::renamed_for(self, e))
    }

    /// The contacts' rules (rung Y.2, 1.15.0), after the ranges (every
    /// guide's numbers and every `mu` in its bound): each contact's bodies
    /// two of the scene's, each guide the one of its body with that name and
    /// of the kind its side needs, the two kinds one of the four pairs
    /// ([`crate::CONTACT_PAIRS`]); a cylinder in a bore a full-turn bore whose
    /// axis is its cylinder's at the scene's pose within [`AXES_PARALLEL`],
    /// and whose radius is over the cylinder's by [`CLEARANCE`].  Each
    /// refused by name at the field: the body's or the guide's.
    fn contacts(&self, root: &Path) -> R {
        let cp = root.key("scenario").key("contacts");
        for (i, c) in self.scenario.contacts.iter().enumerate() {
            let p = cp.item(i, Some(&c.name));
            let mut found = Vec::with_capacity(2);
            for (bk, gk, body, guide, kinds, side) in [
                (
                    "body_a",
                    "guide_a",
                    &c.body_a,
                    &c.guide_a,
                    &["face", "cylinder", "edge"][..],
                    "a `face` (its `point`), a `cylinder` or an `edge`: the convex side of a \
                     contact",
                ),
                (
                    "body_b",
                    "guide_b",
                    &c.body_b,
                    &c.guide_b,
                    &["face", "bore"][..],
                    "a `face` or a `bore`: the surface a contact's `guide_a` meets",
                ),
            ] {
                let Some(b) = self.body(body) else {
                    return Err(SceneError::new(
                        &p.key(bk),
                        format!("{body:?}"),
                        "the name of a body of the scene",
                        format!("name one of the scene's bodies: {}", self.body_names()),
                    ));
                };
                if bk == "body_b" && c.body_a == c.body_b {
                    return Err(SceneError::new(
                        &p.key(bk),
                        format!("{body:?}, body_a too"),
                        "a body other than body_a: a contact's two guides are on two bodies \
                         (two patches of one body never move apart)",
                        "name the other body as `body_b`, the one `guide_b` is on",
                    ));
                }
                let g = Self::contact_guide(&p.key(gk), b, guide, kinds, side)?;
                found.push((b, g));
            }
            let [(body_a, a), (body_b, b)] = found[..] else {
                continue;
            };
            let Some(pair) = crate::ContactPair::of(a.kind(), b.kind()) else {
                let four: Vec<&str> = crate::CONTACT_PAIRS
                    .iter()
                    .map(|(_, _, x)| x.words())
                    .collect();
                return Err(SceneError::new(
                    &p.key("guide_b"),
                    format!(
                        "{} {} in a {}, a pair not in the four",
                        if a.kind() == "edge" { "an" } else { "a" },
                        a.kind(),
                        b.kind()
                    ),
                    format!("one of the four pairs: {}", four.join(", ")),
                    "pick `guide_a` and `guide_b` to make one of the four pairs, the convex side first",
                ));
            };
            if pair == crate::ContactPair::CylinderInBore {
                Self::bore(&p, (body_a, a), (body_b, b))?;
            }
        }
        Ok(())
    }

    /// The scene's body names in order, as an adjustment offers them
    /// (rung AK.9): `Frame, Arm, Weight`.
    fn body_names(&self) -> String {
        let names: Vec<&str> = self.bodies.iter().map(|b| b.name.as_str()).collect();
        names.join(", ")
    }

    /// A contact's guide on `b` named `guide`, at the path `at` (rung Y.2):
    /// the one guide of the body with that name (none, or several patches
    /// sharing it, refused) and one of `kinds`, its side's (else refused
    /// saying `side`).
    fn contact_guide<'s>(
        at: &Path,
        b: &'s crate::model::Body,
        guide: &str,
        kinds: &[&str],
        side: &str,
    ) -> Result<&'s crate::guides::Guide, SceneError> {
        let body = &b.name;
        let named: Vec<&crate::guides::Guide> = b
            .guides
            .iter()
            .filter(|g| g.name.as_deref() == Some(guide))
            .collect();
        let g = match named.as_slice() {
            [g] => *g,
            [] => {
                let all: Vec<String> = b
                    .guides
                    .iter()
                    .filter_map(|g| g.name.as_ref().map(|n| format!("{n} ({})", g.kind())))
                    .collect();
                return Err(SceneError::new(
                    at,
                    format!(
                        "{guide:?} (body {body}'s named guides: {})",
                        if all.is_empty() {
                            "none".into()
                        } else {
                            all.join(", ")
                        }
                    ),
                    format!("the name of a guide on body {body}"),
                    if all.is_empty() {
                        format!("name a guide of body {body} (`guides[].name`), then name it here")
                    } else {
                        format!("name one of body {body}'s guides: {}", all.join(", "))
                    },
                ));
            }
            more => {
                return Err(SceneError::new(
                    at,
                    format!(
                        "{guide:?}, the name of {} guides on body {body}",
                        more.len()
                    ),
                    "the name of one guide of its body: a contact's point is found on one patch",
                    format!(
                        "rename all but one of body {body}'s guides named {guide:?}, or name another"
                    ),
                ));
            }
        };
        if !kinds.contains(&g.kind()) {
            return Err(SceneError::new(
                at,
                format!("{guide:?}, a {} guide", g.kind()),
                side,
                format!(
                    "name a guide of the kind the side takes ({}), or turn the contact round",
                    kinds.join(", ")
                ),
            ));
        }
        Ok(g)
    }

    /// A cylinder in a bore's own rules (rung Y.2): the bore a full turn,
    /// the two axes parallel at the scene's pose within [`AXES_PARALLEL`],
    /// the clearance within [`CLEARANCE`]; each named at `guide_b`.
    fn bore(
        p: &Path,
        (body_a, a): (&crate::model::Body, &crate::guides::Guide),
        (body_b, b): (&crate::model::Body, &crate::guides::Guide),
    ) -> R {
        use crate::guides::Shape;
        let (
            Shape::Cylinder {
                axis: ka,
                radius: r,
                ..
            },
            Shape::Cylinder {
                axis: kb,
                radius: big,
                a: span,
                ..
            },
        ) = (&a.shape, &b.shape)
        else {
            return Ok(());
        };
        let at = p.key("guide_b");
        let turn_of = span.a1 - span.a0;
        if turn_of < crate::guides::TWO_PI {
            return Err(SceneError::new(
                &at,
                format!(
                    "a bore over {} rad (a0 {}, a1 {})",
                    num_text(turn_of),
                    num_text(span.a0),
                    num_text(span.a1)
                ),
                "a full-turn bore (a1 - a0 >= 2 pi): a partial bore's ends are edges inside \
                 it, not one of the four pairs (a slot's round end is a bore of its own, its \
                 flats faces)",
                "set the bore's `a0` and `a1` a full turn apart (0 and 2 pi), or meet its flats as `face`s",
            ));
        }
        let unit = |v: [f64; 3]| scale(1.0 / norm(v), v);
        let (wa, wb) = (unit(turn(body_a, *ka)), unit(turn(body_b, *kb)));
        let cross = [
            wa[1] * wb[2] - wa[2] * wb[1],
            wa[2] * wb[0] - wa[0] * wb[2],
            wa[0] * wb[1] - wa[1] * wb[0],
        ];
        let sine = norm(cross);
        if !AXES_PARALLEL.admits(sine) {
            return Err(SceneError::new(
                &at,
                format!(
                    "a bore along {} and its cylinder along {} in the world at the scene's \
                     pose, the sine between them {}",
                    show3(wb),
                    show3(wa),
                    num_text(sine)
                ),
                AXES_PARALLEL.expected(),
                "turn the bore's and the cylinder's axes parallel at the scene's pose (their bodies' \
                 quaternions and the guides' `axis`)",
            ));
        }
        let clearance = big - r;
        if !CLEARANCE.admits(clearance) {
            return Err(SceneError::new(
                &at,
                format!(
                    "a bore of radius {} m on a cylinder of radius {} m, the clearance {} m",
                    num_text(*big),
                    num_text(*r),
                    num_text(clearance)
                ),
                CLEARANCE.expected(),
                format!(
                    "make the bore's radius larger than the cylinder's by the clearance: {} m \
                     or more over {} m (or the cylinder's smaller)",
                    num_text(CLEARANCE.lo),
                    num_text(*r)
                ),
            ));
        }
        Ok(())
    }

    /// The pins' and the slots' rules that need the whole scene (rung W.2,
    /// 1.13.0), after the structure (every parent chain ends) and the
    /// ranges (every point and direction in its bound): at most [`PINS`]
    /// loops; each body with a joint coordinate on its chain to the world;
    /// the scene drawn closed, a pin's two points one and a slot's point on
    /// its line at the scene's pose within [`PIN_GAP`], the distance named.
    fn loops(&self, root: &Path) -> R {
        let Some(t) = &self.tendons else {
            return Ok(());
        };
        let tp = root.key("tendons");
        // (its path, body_a, body_b): pins first, then slots, the order the count names
        let all: Vec<(Path, &str, &str)> = t
            .pins
            .iter()
            .enumerate()
            .map(|(i, x)| {
                let p = tp.key("pins").item(i, Some(&x.name));
                (p, x.body_a.as_str(), x.body_b.as_str())
            })
            .chain(t.slots.iter().enumerate().map(|(i, x)| {
                let p = tp.key("slots").item(i, Some(&x.name));
                (p, x.body_a.as_str(), x.body_b.as_str())
            }))
            .collect();
        // a count as PINS compares it (exact: a list's length is far under 2^32)
        let count = |n: usize| u32::try_from(n).map_or(f64::INFINITY, f64::from);
        if let Some(past) = (0..all.len()).find(|k| !PINS.admits(count(k + 1))) {
            // named at the first loop past the bound
            return Err(SceneError::new(
                &all[past].0,
                format!(
                    "{} loops ({} pins and {} slots), this the {}th",
                    all.len(),
                    t.pins.len(),
                    t.slots.len(),
                    past + 1
                ),
                PINS.expected(),
                format!(
                    "remove pins or slots until {} loops at most remain",
                    num_text(PINS.hi)
                ),
            ));
        }
        for (p, a, b) in &all {
            for (key, body) in [("body_a", a), ("body_b", b)] {
                if let Some(chain) = self.fixed_chain(body) {
                    return Err(SceneError::new(
                        &p.key(key),
                        format!("{body:?}, with no joint coordinate on its chain {chain}"),
                        "a body with a joint coordinate on its chain to the world (a `hinge`, \
                         a `driven` hinge or a `slide`, itself or a parent): a pin or a slot \
                         on a body that cannot move closes its loop on the world",
                        format!(
                            "name a body that moves (a hinge, a driven hinge or a slide on its chain), \
                     or give {body:?} or a parent such a joint"
                        ),
                    ));
                }
            }
        }
        self.loop_gaps(&tp, t)
    }

    /// The scene drawn closed (rung W.2): each pin's two points one, and
    /// each slot's point on its line, at the scene's pose within
    /// [`PIN_GAP`]; the distance and the world points named when not, at the
    /// pin's `point_b` or the slot's `point_a`.
    fn loop_gaps(&self, tp: &Path, t: &crate::tendons::Tendons) -> R {
        for (i, x) in t.pins.iter().enumerate() {
            let (Some(body_a), Some(body_b)) = (self.body(&x.body_a), self.body(&x.body_b)) else {
                continue;
            };
            let (wa, wb) = (world(body_a, x.point_a), world(body_b, x.point_b));
            let gap = norm(sub(wa, wb));
            if !PIN_GAP.admits(gap) {
                return Err(SceneError::new(
                    &tp.key("pins").item(i, Some(&x.name)).key("point_b"),
                    format!(
                        "open by {} m at the scene's pose: point_a at {} and point_b at {} in \
                         the world (the scene is drawn closed; the reader does not move a body \
                         to close a pin)",
                        num_text(gap),
                        show3(wa),
                        show3(wb)
                    ),
                    PIN_GAP.expected(),
                    format!(
                        "move `point_b` to {} (`point_a`'s place in {}'s frame), or `point_a` onto \
                         it, so the pin closes at the scene's pose",
                        show3(local(body_b, wa)),
                        x.body_b
                    ),
                ));
            }
        }
        for (i, x) in t.slots.iter().enumerate() {
            let (Some(body_a), Some(body_b)) = (self.body(&x.body_a), self.body(&x.body_b)) else {
                continue;
            };
            let point = world(body_a, x.point_a);
            let on_line = world(body_b, x.line_point);
            let dir = turn(body_b, x.line_dir);
            let unit = scale(1.0 / norm(dir), dir);
            let r = sub(point, on_line);
            let gap = norm(sub(r, scale(dot(r, unit), unit)));
            if !PIN_GAP.admits(gap) {
                return Err(SceneError::new(
                    &tp.key("slots").item(i, Some(&x.name)).key("point_a"),
                    format!(
                        "off its line by {} m at the scene's pose: point_a at {} in the world, \
                         the line through {} along {} (the scene is drawn closed; the reader \
                         does not move a body to close a slot)",
                        num_text(gap),
                        show3(point),
                        show3(on_line),
                        show3(unit)
                    ),
                    PIN_GAP.expected(),
                    "move `point_a` onto the slot's line, or the line (its `point_b`, `axis`) through it, \
                         at the scene's pose",
                ));
            }
        }
        Ok(())
    }

    /// The chain from the body named `name` to the world, in words
    /// (`Frame -> the world`), when no body on it has a joint coordinate
    /// (each `fixed`); `None` when one has, or when the name is no body's
    /// (the reader refuses that first).  The structure rule has held every
    /// chain to end; the walk stops past the bodies' count all the same.
    fn fixed_chain(&self, name: &str) -> Option<String> {
        let mut chain = Vec::new();
        let mut at = self.body(name)?;
        loop {
            // a joint coordinate of any count (rung AC.2: a ball's or a universal's too)
            if !at.kind.coordinates().is_empty() {
                return None;
            }
            chain.push(at.name.as_str());
            if chain.len() > self.bodies.len() {
                return None;
            }
            match at.parent.as_deref() {
                Some(p) => at = self.body(p)?,
                None => break,
            }
        }
        chain.push("the world");
        Some(chain.join(" -> "))
    }

    /// Rule 2 (module docs).
    fn structure(&self, root: &Path) -> R {
        if self.bodies.is_empty() {
            return Err(SceneError::new(
                &root.key("bodies"),
                "no bodies",
                "at least one body (a scene with nothing in it has nothing to run)",
                "add a body to `bodies`: one fixed body is the least scene",
            ));
        }
        let bp = root.key("bodies");
        if let Some((i, n)) = duplicate(self.bodies.iter().map(|b| b.name.as_str())) {
            return Err(SceneError::new(
                &bp.item(i, Some(n)).key("name"),
                format!("{n:?}, the name of an earlier body"),
                "a name no other body has (nodes, joints, drives and stops name bodies)",
                format!(
                    "rename this body or the earlier {n:?}, and what names it (nodes, joints, drives, stops)"
                ),
            ));
        }
        let names: HashSet<&str> = self.bodies.iter().map(|b| b.name.as_str()).collect();
        let listing = self.body_names();
        let known = |p: Path, b: &str| -> R {
            if names.contains(b) {
                Ok(())
            } else {
                Err(SceneError::new(
                    &p,
                    format!("{b:?}"),
                    "the name of a body of the scene",
                    format!("name one of the scene's bodies: {listing}"),
                ))
            }
        };
        let cp = root.key("cables");
        if let Some((i, n)) = duplicate(self.cables.iter().map(|c| c.name.as_str())) {
            return Err(SceneError::new(
                &cp.item(i, Some(n)).key("name"),
                format!("{n:?}, the name of an earlier cable"),
                "a name no other cable has",
                format!("rename this cable or the earlier {n:?}"),
            ));
        }
        for (i, c) in self.cables.iter().enumerate() {
            if c.points.len() < 2 {
                return Err(SceneError::new(
                    &cp.item(i, Some(&c.name)).key("points"),
                    format!("{} point(s)", c.points.len()),
                    "a route of at least two points (one segment)",
                    "give `points` at least two points, the cable's two ends",
                ));
            }
        }
        for (i, d) in self.drives.iter().enumerate() {
            known(
                root.key("drives").item(i, Some(&d.body)).key("body"),
                &d.body,
            )?;
        }
        body_chains(&bp, &self.bodies, &known)?;
        for (i, l) in self.scenario.loads.iter().enumerate() {
            known(
                root.key("scenario")
                    .key("loads")
                    .item(i, Some(&l.body))
                    .key("body"),
                &l.body,
            )?;
        }
        let Some(t) = &self.tendons else {
            return Ok(());
        };
        let tp = root.key("tendons");
        if let Some((i, n)) = duplicate(t.cables.iter().map(|c| c.name.as_str())) {
            return Err(SceneError::new(
                &tp.key("cables").item(i, Some(n)).key("name"),
                format!("{n:?}, the name of an earlier cable"),
                "a name no other cord has (events and the viewer name cords)",
                format!(
                    "rename this cable or the earlier {n:?}, and what names it (bears_on, events)"
                ),
            ));
        }
        let jp = tp.key("joints");
        if let Some((i, n)) = duplicate(t.joints.iter().map(|j| j.body.as_str())) {
            return Err(SceneError::new(
                &jp.item(i, Some(n)).key("body"),
                format!("{n:?}, a body an earlier joint already names"),
                "one joint entry for each body",
                format!(
                    "merge the two entries for {n:?} into one joint, or point one at another body"
                ),
            ));
        }
        joint_chains(&jp, t)
    }

    /// Rule 3 (module docs): [`LIMITS`] field by field.
    #[expect(
        clippy::too_many_lines,
        reason = "one check per field of the format, in the format's order: a table, read down"
    )]
    fn ranges(&self, root: &Path) -> R {
        if let Some(Json::Array(bodies)) = self.doc().get("bodies") {
            for (i, b) in bodies.iter().enumerate() {
                let bp = root.key("bodies").item(i, label(b));
                if let Some(Json::Array(gs)) = b.get("guides") {
                    for (k, g) in gs.iter().enumerate() {
                        guide_numbers(g, &bp.key("guides").item(k, label(g)))?;
                    }
                }
            }
        }
        for (i, b) in self.bodies.iter().enumerate() {
            let p = root.key("bodies").item(i, Some(&b.name));
            check_each(&p.key("position"), &b.position, &LENGTH)?;
            let q = b.quaternion;
            let qn = q.iter().map(|x| x * x).sum::<f64>().sqrt();
            if !QUATERNION.admits(qn) {
                return Err(SceneError::new(
                    &p.key("quaternion"),
                    format!("{q:?} (length {})", num_text(qn)),
                    QUATERNION.expected(),
                    quat_adjust(q, qn),
                ));
            }
            check_opt(&p.key("mass"), b.mass, &MASS)?;
            if let Some(c) = b.com {
                check_each(&p.key("com"), &c, &LENGTH)?;
            }
            if let Some(m) = b.inertia {
                let ip = p.key("inertia");
                for (r, row) in m.iter().enumerate() {
                    for (c, x) in row.iter().enumerate() {
                        let l = if r == c { &INERTIA } else { &INERTIA_OFF };
                        check(&ip.item(r, None).item(c, None), *x, l)?;
                    }
                }
            }
            check_opt(&p.key("density"), b.density, &DENSITY)?;
            if let Some(a) = b.axis {
                check_dir(&p.key("axis"), a)?;
            }
            // a joint of more than one coordinate's fields (rung AC.2, 1.19.0; the reader refuses
            // each on another kind, and holds each on its own)
            if let Some(c) = b.point {
                check_each(&p.key("point"), &c, &LENGTH)?;
            }
            for (key, a) in [("axis_a", b.axis_a), ("axis_b", b.axis_b)] {
                if let Some(a) = a {
                    check_dir(&p.key(key), a)?;
                }
            }
            if let (Some(a), Some(c)) = (b.axis_a, b.axis_b) {
                across(&p.key("axis_b"), a, c)?;
            }
            // a screw's pitch (rung X.2, 1.14.0; the reader refuses one not > 0)
            check_opt(&p.key("pitch"), b.pitch, &SCREW_PITCH)?;
            if b.parent.is_some()
                && let Some(d) = depth(&self.bodies, i)
            {
                check_int(
                    &p.key("parent"),
                    i64::try_from(d).unwrap_or(i64::MAX),
                    &CHAIN,
                )?;
            }
            check_opt(&p.key("samples"), b.samples, &SPACING)?;
            check_opt(&p.key("sample_margin"), b.sample_margin, &SMALL_LENGTH)?;
            check(&p.key("play"), b.play, &SMALL_LENGTH)?;
            if let Some(j) = b.joint_point {
                check_each(&p.key("joint_point"), &j, &LENGTH)?;
            }
            if let Some(sh) = &b.shape {
                Self::shape_ranges(&p.key("shape"), sh)?;
            }
        }
        for (i, c) in self.cables.iter().enumerate() {
            let p = root.key("cables").item(i, Some(&c.name));
            for (k, x) in c.points.iter().enumerate() {
                check_each(&p.key("points").item(k, None), x, &LENGTH)?;
            }
            check(&p.key("diameter"), c.diameter, &DIAMETER)?;
            check(&p.key("EA"), c.ea, &EA)?;
            check(&p.key("density"), c.density, &CORD_DENSITY)?;
            match &c.pretension {
                CablePretension::Uniform(t) => check(&p.key("pretension"), *t, &TENSION)?,
                CablePretension::Table(rows) => {
                    for (k, r) in rows.iter().enumerate() {
                        let rp = p.key("pretension").item(k, None);
                        check(&rp.item(0, None), r[0], &LENGTH)?;
                        check(&rp.item(1, None), r[1], &TENSION)?;
                    }
                }
            }
            check_opt(&p.key("break_load"), c.break_load, &BREAK_LOAD)?;
            check(&p.key("safety_factor"), c.safety_factor, &SAFETY_FACTOR)?;
            check(&p.key("slack"), c.slack, &SMALL_LENGTH)?;
            check_opt(&p.key("running_tension"), c.running_tension, &TENSION)?;
        }
        for (i, d) in self.drives.iter().enumerate() {
            let p = root.key("drives").item(i, Some(&d.body));
            for (key, table, value) in [("angle", &d.angle, &DRIVE_VALUE), ("duty", &d.duty, &DUTY)]
            {
                for (k, r) in table.iter().flatten().enumerate() {
                    let rp = p.key(key).item(k, None);
                    check(&rp.item(0, None), r[0], &TABLE_TIME)?;
                    check(&rp.item(1, None), r[1], value)?;
                }
            }
            check_opt(&p.key("velocity"), d.velocity, &DRIVE_VALUE)?;
            check_opt(&p.key("stall_torque"), d.stall_torque, &TORQUE)?;
            check_opt(&p.key("noload_speed"), d.noload_speed, &SPEED)?;
            check_opt(&p.key("torque_limit"), d.torque_limit, &TORQUE)?;
            if let Some(c) = &d.current {
                let cp = p.key("current");
                check(&cp.key("i0"), c.i0, &CURRENT)?;
                check(&cp.key("i_stall"), c.i_stall, &CURRENT)?;
                check_opt(&cp.key("limit"), c.limit, &CURRENT)?;
            }
            check_opt(&p.key("stall_window"), d.stall_window, &TIME)?;
            check(&p.key("stall_fraction"), d.stall_fraction, &FRACTION)?;
        }
        let sp = root.key("scenario");
        let s = &self.scenario;
        check_each(&sp.key("gravity"), &s.gravity, &GRAVITY)?;
        check(&sp.key("duration"), s.duration, &DURATION)?;
        check(&sp.key("output_rate"), s.output_rate, &OUTPUT_RATE)?;
        for (i, l) in s.loads.iter().enumerate() {
            let p = sp.key("loads").item(i, Some(&l.body));
            if let Some(x) = l.point {
                check_each(&p.key("point"), &x, &LENGTH)?;
            }
            for (k, r) in l.force.iter().enumerate() {
                let rp = p.key("force").item(k, None);
                check(&rp.item(0, None), r[0], &TABLE_TIME)?;
                for (c, x) in r.iter().enumerate().skip(1) {
                    check(&rp.item(c, None), *x, &FORCE)?;
                }
            }
        }
        let vp = root.key("solver");
        let v = &self.solver;
        check(&vp.key("spacing"), v.spacing, &SPACING)?;
        check(&vp.key("substep"), v.substep, &STEP)?;
        check_int(&vp.key("iterations"), v.iterations, &ITERATIONS)?;
        check(&vp.key("contact_margin"), v.contact_margin, &SMALL_LENGTH)?;
        check(
            &vp.key("penetration_target"),
            v.penetration_target,
            &SMALL_LENGTH,
        )?;
        check(&vp.key("slack_tension"), v.slack_tension, &TENSION)?;
        check(&vp.key("damping"), v.damping, &DAMPING_RATE)?;
        check_opt(&vp.key("damping_until"), v.damping_until, &TIME)?;
        check(&vp.key("release_margin"), v.release_margin, &SMALL_LENGTH)?;
        check_int(
            &vp.key("friction_iterations"),
            v.friction_iterations,
            &COUNT,
        )?;
        check_int(&vp.key("lay_settle"), v.lay_settle, &COUNT)?;
        check_opt(&vp.key("step"), v.step, &STEP)?;
        check_opt(&vp.key("newton_tol"), v.newton_tol, &NEWTON_TOL)?;
        if let Some(n) = v.newton_max {
            check_int(&vp.key("newton_max"), n, &ITERATIONS)?;
        }
        check_opt(
            &root.key("mesh_deflection"),
            self.mesh_deflection,
            &DEFLECTION,
        )?;
        check_opt(&root.key("min_wall"), self.min_wall, &MIN_WALL)?;
        for (i, f) in self.friction.iter().enumerate() {
            check(&root.key("friction").item(i, None).item(2, None), f.mu, &MU)?;
        }
        // rung Y.2: a contact's own coefficient, when given
        for (i, c) in self.scenario.contacts.iter().enumerate() {
            let p = root.key("scenario").key("contacts").item(i, Some(&c.name));
            check_opt(&p.key("mu"), c.mu, &MU)?;
        }
        if let Some(t) = &self.tendons {
            Self::tendon_ranges(root, t)?;
            self.joint_spring_ranges(&root.key("tendons"), t)?;
            self.law_ranges(&root.key("tendons"), t)?;
            Self::force_ranges(&root.key("tendons"), t)?;
        }
        self.looks_ranges(root)
    }

    /// Rule 3 for a body's `shape` (rung AH.8, 1.23.0, the owner's ruling Q4
    /// (a)): every side, radius and length [`DISPLAY_LENGTH`], as every
    /// display length; its offset's `position` [`LENGTH`] and its
    /// quaternion's length [`QUATERNION`], as the body's own pose is held.
    fn shape_ranges(p: &Path, sh: &crate::model::BodyShape) -> R {
        use crate::model::Solid;
        match sh.solid {
            Solid::Box { size } => check_each(&p.key("size"), &size, &DISPLAY_LENGTH)?,
            Solid::Cylinder { radius, length } => {
                check(&p.key("radius"), radius, &DISPLAY_LENGTH)?;
                check(&p.key("length"), length, &DISPLAY_LENGTH)?;
            }
        }
        let o = p.key("offset");
        check_each(&o.key("position"), &sh.position, &LENGTH)?;
        let q = sh.quaternion;
        let qn = q.iter().map(|x| x * x).sum::<f64>().sqrt();
        if QUATERNION.admits(qn) {
            Ok(())
        } else {
            Err(SceneError::new(
                &o.key("quaternion"),
                format!("{q:?} (length {})", num_text(qn)),
                QUATERNION.expected(),
                quat_adjust(q, qn),
            ))
        }
    }

    /// Rule 3 for the display fields (rung AH.3, 1.23.0, the owner's ruling
    /// Q4 (a)): every length [`DISPLAY_LENGTH`], a coupling's teeth
    /// [`TEETH`] and its pitch radii beside a ratio [`PITCH_RADIUS`] (as the
    /// radii that give a ratio are), each named at its field.
    fn looks_ranges(&self, root: &Path) -> R {
        use crate::tendons::Looks;
        fn one(p: &Path, l: &Looks) -> R {
            for (key, x) in [
                ("width", l.width),
                ("length", l.length),
                ("diameter", l.diameter),
                ("depth", l.depth),
                ("size", l.size),
                ("face_width", l.face_width),
            ] {
                check_opt(&p.key(key), x, &DISPLAY_LENGTH)?;
            }
            for (key, x) in [("teeth_a", l.teeth_a), ("teeth_b", l.teeth_b)] {
                if let Some(n) = x {
                    check_int(&p.key(key), n, &TEETH)?;
                }
            }
            check_opt(&p.key("pitch_radius_a"), l.pitch_radius_a, &PITCH_RADIUS)?;
            check_opt(&p.key("pitch_radius_b"), l.pitch_radius_b, &PITCH_RADIUS)
        }
        let sp = root.key("scenario");
        for (i, x) in self.scenario.stops.iter().enumerate() {
            one(&sp.key("stops").item(i, None), &x.looks)?;
        }
        for (i, x) in self.scenario.contacts.iter().enumerate() {
            one(&sp.key("contacts").item(i, Some(&x.name)), &x.looks)?;
        }
        let Some(t) = &self.tendons else {
            return Ok(());
        };
        let tp = root.key("tendons");
        for (i, c) in t.cables.iter().enumerate() {
            let p = tp.key("cables").item(i, Some(&c.name));
            one(&p, &c.looks)?;
            for (k, n) in c.nodes.iter().enumerate() {
                one(&p.key("nodes").item(k, Some(&n.body)), &n.looks)?;
            }
        }
        for (i, x) in t.joints.iter().enumerate() {
            one(&tp.key("joints").item(i, Some(&x.body)), &x.looks)?;
        }
        for (i, x) in t.couplings.iter().enumerate() {
            one(&tp.key("couplings").item(i, Some(&x.name)), &x.looks)?;
        }
        for (i, x) in t.pins.iter().enumerate() {
            one(&tp.key("pins").item(i, Some(&x.name)), &x.looks)?;
        }
        for (i, x) in t.slots.iter().enumerate() {
            one(&tp.key("slots").item(i, Some(&x.name)), &x.looks)?;
        }
        for (i, x) in t.forces.iter().enumerate() {
            one(&tp.key("forces").item(i, Some(&x.name)), &x.looks)?;
        }
        // rung AN.10: a law's mark's `size` (and AN.8's `draw`, which has no bound)
        for (i, (x, l)) in t.laws.iter().zip(&t.law_looks).enumerate() {
            one(&tp.key("laws").item(i, Some(&x.name)), l)?;
        }
        Ok(())
    }

    /// Rule 3 for the laws (rung Z.2, 1.16.0): the table's rows
    /// [`LAW_ROWS`], each `q_a` in `body_a`'s joint unit and each `f` in
    /// `body_b`'s ([`ANGLE`] on a hinge or a driven hinge, [`LENGTH`] on a
    /// slide), the `period` in `body_a`'s, the `point` [`LENGTH`] and the
    /// `mu` [`MU`].
    fn law_ranges(&self, tp: &Path, t: &crate::tendons::Tendons) -> R {
        let unit = |body: &str| {
            if self
                .body(body)
                .is_some_and(|b| matches!(b.kind, Kind::Hinge | Kind::Driven))
            {
                &ANGLE
            } else {
                &LENGTH
            }
        };
        for (i, x) in t.laws.iter().enumerate() {
            let p = tp.key("laws").item(i, Some(&x.name));
            // a count as LAW_ROWS compares it (exact: a list's length is far under 2^32)
            let rows = u32::try_from(x.profile.len()).map_or(f64::INFINITY, f64::from);
            if !LAW_ROWS.admits(rows) {
                return Err(SceneError::new(
                    &p.key("profile"),
                    format!("{} rows", x.profile.len()),
                    LAW_ROWS.expected(),
                    format!(
                        "thin `profile` to {} rows at most, its turning points kept",
                        num_text(LAW_ROWS.hi)
                    ),
                ));
            }
            let (ua, ub) = (unit(&x.body_a), unit(&x.body_b));
            for (k, r) in x.profile.iter().enumerate() {
                let rp = p.key("profile").item(k, None);
                check(&rp.item(0, None), r[0], ua)?;
                check(&rp.item(1, None), r[1], ub)?;
            }
            check_opt(&p.key("period"), x.period, ua)?;
            if let Some(pt) = x.point {
                check_each(&p.key("point"), &pt, &LENGTH)?;
            }
            check_opt(&p.key("mu"), x.mu, &MU)?;
        }
        Ok(())
    }

    /// Rule 3 for the joint springs (rung X.2, 1.14.0): the stiffness
    /// [`JOINT_STIFFNESS`], the damping [`JOINT_DAMPING`], the preload
    /// [`JOINT_PRELOAD`], and the `rest` and the `max_deflection` in the
    /// joint's own unit, [`ANGLE`] on a hinge or a driven hinge and
    /// [`LENGTH`] on a slide or a screw; the coil's sizes as a point
    /// spring's.
    fn joint_spring_ranges(&self, tp: &Path, t: &crate::tendons::Tendons) -> R {
        for x in &t.joint_springs {
            let p = tp.key("springs").item(x.index, Some(&x.name));
            check(&p.key("stiffness"), x.stiffness, &JOINT_STIFFNESS)?;
            check(&p.key("damping"), x.damping, &JOINT_DAMPING)?;
            let turns = self
                .body(&x.joint)
                .is_some_and(|b| matches!(b.kind, Kind::Hinge | Kind::Driven));
            let coordinate = if turns { &ANGLE } else { &LENGTH };
            match x.lay {
                JointSpringLay::Preload(m) => check(&p.key("preload"), m, &JOINT_PRELOAD)?,
                JointSpringLay::Rest(q0) => check(&p.key("rest"), q0, coordinate)?,
            }
            check_opt(&p.key("max_deflection"), x.max_deflection, coordinate)?;
            check_opt(&p.key("diameter"), x.diameter, &DIAMETER)?;
            check_opt(&p.key("wire_diameter"), x.wire_diameter, &DIAMETER)?;
            check_opt(&p.key("turns"), x.turns, &TURNS)?;
            shape_ranges(&p, &x.shape, x.diameter)?;
        }
        Ok(())
    }

    /// Rule 3 for the springs (rung E.3): the points and lengths LENGTH, the
    /// preload FORCE, the stiffness STIFFNESS and the damping
    /// `SPRING_DAMPING` (rung E.5's), the travel's shortest under its
    /// longest, and (rung F.3) the coil's and the wire's diameters DIAMETER
    /// and the active coils TURNS.
    fn spring_ranges(tp: &Path, t: &crate::tendons::Tendons) -> R {
        for (i, x) in t.springs.iter().enumerate() {
            // its place in the scene's list, the joint springs' skipped (rung X.2)
            let p = tp.key("springs").item(t.spring_index(i), Some(&x.name));
            check(&p.key("stiffness"), x.stiffness, &STIFFNESS)?;
            check(&p.key("damping"), x.damping, &SPRING_DAMPING)?;
            check_each(&p.key("point_a"), &x.point_a, &LENGTH)?;
            check_each(&p.key("point_b"), &x.point_b, &LENGTH)?;
            match x.lay {
                SpringLay::Preload(f) => check(&p.key("preload"), f, &FORCE)?,
                SpringLay::RestLength(l) => check(&p.key("rest_length"), l, &LENGTH)?,
            }
            check_opt(&p.key("min_length"), x.min_length, &LENGTH)?;
            check_opt(&p.key("max_length"), x.max_length, &LENGTH)?;
            // its sizes (rung F.3, 1.7.0): the coil and the wire a cord's range, the coils TURNS
            check_opt(&p.key("diameter"), x.diameter, &DIAMETER)?;
            check_opt(&p.key("wire_diameter"), x.wire_diameter, &DIAMETER)?;
            check_opt(&p.key("turns"), x.turns, &TURNS)?;
            shape_ranges(&p, &x.shape, x.diameter)?;
            if let (Some(lo), Some(hi)) = (x.min_length, x.max_length)
                && lo >= hi
            {
                return Err(SceneError::new(
                    &p.key("max_length"),
                    format!("{hi}, with min_length {lo}"),
                    "a longest length over min_length (the travel is min_length to max_length)",
                    "raise `max_length` above `min_length`, or lower `min_length` below it",
                ));
            }
        }
        Ok(())
    }

    /// Rule 3 for the couplings (rung U.2, 1.12.0, its verifier's finding
    /// that the reader held their numbers to their form only): the pitch
    /// radii [`PITCH_RADIUS`], the ratio's size [`RATIO`] (its sign is the
    /// mesh's, and the reader refuses 0) and the backlash [`BACKLASH`].
    fn coupling_ranges(tp: &Path, t: &crate::tendons::Tendons) -> R {
        for (i, x) in t.couplings.iter().enumerate() {
            let p = tp.key("couplings").item(i, Some(&x.name));
            match x.ratio {
                CouplingRatio::Given(r) => check_size(&p.key("ratio"), r, &RATIO)?,
                CouplingRatio::Radii { a, b } => {
                    check_opt(&p.key("pitch_radius_a"), a, &PITCH_RADIUS)?;
                    check_opt(&p.key("pitch_radius_b"), b, &PITCH_RADIUS)?;
                }
            }
            check(&p.key("backlash"), x.backlash, &BACKLASH)?;
            // rung AN.10: its gears' plane, a place in the scene as a load's point is
            check_opt(&p.key("z"), x.place.z, &LENGTH)?;
            if let Some(c) = x.place.point {
                check_each(&p.key("point"), &c, &LENGTH)?;
            }
        }
        Ok(())
    }

    /// Rule 3 for the force laws (rung AD.2, 1.20.0): the points
    /// [`LENGTH`]; a magnet's `F0` [`MAGNET_FORCE`] and `g0` [`MAGNET_GAP`],
    /// or its table's rows [`FORCE_TABLE_ROWS`], each gap [`LENGTH`] and
    /// each force [`MAGNET_FORCE`] (which refuses a negative one), and then
    /// the table's order, each refused at its row: the first gap 0, the gaps
    /// strictly increasing, the forces never rising, the last force 0.  The
    /// order comes after the bounds so that a number out of bounds is named
    /// by its bound (AD.2's notes, decision rule 2: the format's probe of a
    /// table's last number reaches `MAGNET_FORCE`, not "a last force of 0").
    /// A damper's `damping` and a bumper's are [`SPRING_DAMPING`], a
    /// bumper's `stiffness` [`STIFFNESS`], its `preload` [`FORCE`] and its
    /// `rest_length` [`LENGTH`].
    fn force_ranges(tp: &Path, t: &crate::tendons::Tendons) -> R {
        use crate::tendons::{BumperLay, ForceLaw, MagnetLaw};
        for (i, x) in t.forces.iter().enumerate() {
            let p = tp.key("forces").item(i, Some(&x.name));
            check_each(&p.key("point_a"), &x.point_a, &LENGTH)?;
            check_each(&p.key("point_b"), &x.point_b, &LENGTH)?;
            match &x.law {
                ForceLaw::Magnet(MagnetLaw::Closed { f0, g0 }) => {
                    check(&p.key("F0"), *f0, &MAGNET_FORCE)?;
                    check(&p.key("g0"), *g0, &MAGNET_GAP)?;
                }
                ForceLaw::Magnet(MagnetLaw::Table(rows)) => {
                    let tp = p.key("table");
                    // a count as FORCE_TABLE_ROWS compares it (exact: a list's length is far
                    // under 2^32)
                    let n = u32::try_from(rows.len()).map_or(f64::INFINITY, f64::from);
                    if !FORCE_TABLE_ROWS.admits(n) {
                        return Err(SceneError::new(
                            &tp,
                            format!("{} rows", rows.len()),
                            FORCE_TABLE_ROWS.expected(),
                            format!(
                                "thin the table to {} rows at most, its first and last kept",
                                num_text(FORCE_TABLE_ROWS.hi)
                            ),
                        ));
                    }
                    for (k, r) in rows.iter().enumerate() {
                        check(&tp.item(k, None).item(0, None), r[0], &LENGTH)?;
                        check(&tp.item(k, None).item(1, None), r[1], &MAGNET_FORCE)?;
                    }
                    Self::magnet_table_order(&tp, rows)?;
                }
                ForceLaw::Damper { damping } => {
                    check(&p.key("damping"), *damping, &SPRING_DAMPING)?;
                }
                ForceLaw::Bumper {
                    stiffness,
                    damping,
                    lay,
                } => {
                    check(&p.key("stiffness"), *stiffness, &STIFFNESS)?;
                    check(&p.key("damping"), *damping, &SPRING_DAMPING)?;
                    match lay {
                        BumperLay::Preload(f) => check(&p.key("preload"), *f, &FORCE)?,
                        BumperLay::RestLength(l) => check(&p.key("rest_length"), *l, &LENGTH)?,
                    }
                }
            }
        }
        Ok(())
    }

    /// A magnet's table's order (rung AD.2, 1.20.0; the owner's ruling 2
    /// (a)), its rows already in their bounds: the first gap 0 (the pull at
    /// contact), the gaps strictly increasing (a gap twice is a jump the
    /// potential cannot have), the forces never rising (a magnet's pull
    /// falls with its gap), the last force 0 (so the pull meets the zero
    /// past the table and the potential is smooth to its first derivative:
    /// AD.0's derivation, section 3.1).  Each refused at its row.
    #[expect(
        clippy::neg_cmp_op_on_partial_ord,
        reason = "a negated comparison fails NaN too"
    )]
    fn magnet_table_order(tp: &Path, rows: &[[f64; 2]]) -> R {
        if let Some(first) = rows.first()
            && first[0] != 0.0
        {
            return Err(SceneError::new(
                &tp.item(0, None).item(0, None),
                first[0].to_string(),
                "a first gap of 0 (the table starts at contact)",
                "start the table with a row at gap 0, the force at contact",
            ));
        }
        for (k, w) in rows.windows(2).enumerate() {
            let (a, b) = (w[0], w[1]);
            let at = tp.item(k + 1, None);
            if !(b[0] > a[0]) {
                return Err(SceneError::new(
                    &at.item(0, None),
                    format!("gap {} after the row before's {}", b[0], a[0]),
                    "gaps strictly increasing down the table",
                    "sort the rows by gap, and merge or drop a repeated gap",
                ));
            }
            if b[1] > a[1] {
                return Err(SceneError::new(
                    &at.item(1, None),
                    format!("force {} after the row before's {}", b[1], a[1]),
                    "forces never rising down the table (a magnet's pull falls with its gap)",
                    "lower this row's force to the row before's or less, or reorder the rows by gap",
                ));
            }
        }
        if let Some(last) = rows.last()
            && last[1] != 0.0
        {
            return Err(SceneError::new(
                &tp.item(rows.len() - 1, None).item(1, None),
                last[1].to_string(),
                "a last force of 0 (the pull meets the zero past the table)",
                "end the table with a row of force 0, at the gap past which the magnet no longer pulls",
            ));
        }
        Ok(())
    }

    /// Rule 3 for the pins and the slots (rung W.2, 1.13.0): every point
    /// LENGTH, every direction's length DIRECTION (the reader has refused
    /// a zero one by its own words).
    fn loop_ranges(tp: &Path, t: &crate::tendons::Tendons) -> R {
        for (i, x) in t.pins.iter().enumerate() {
            let p = tp.key("pins").item(i, Some(&x.name));
            check_each(&p.key("point_a"), &x.point_a, &LENGTH)?;
            check_each(&p.key("point_b"), &x.point_b, &LENGTH)?;
            check_dir(&p.key("axis"), x.axis)?;
        }
        for (i, x) in t.slots.iter().enumerate() {
            let p = tp.key("slots").item(i, Some(&x.name));
            check_each(&p.key("point_a"), &x.point_a, &LENGTH)?;
            check_each(&p.key("line_point"), &x.line_point, &LENGTH)?;
            check_dir(&p.key("line_dir"), x.line_dir)?;
            check_dir(&p.key("axis"), x.axis)?;
        }
        Ok(())
    }

    /// Rule 3 for a node's twist (rung J.1, 1.9.0): its cylinder - the
    /// `radius`, each component of `axis` and of `point` - held to
    /// [`GUIDE`] as a cylinder guide's numbers are, its `turns` to
    /// [`TWIST_TURNS`] and its `max_stretch` to [`STRETCH`].
    fn twist_ranges(p: &Path, w: &crate::tendons::Twist) -> R {
        check(&p.key("radius"), w.radius, &GUIDE)?;
        check_each(&p.key("axis"), &w.axis, &GUIDE)?;
        check_each(&p.key("point"), &w.point, &GUIDE)?;
        check(&p.key("turns"), w.turns, &TWIST_TURNS)?;
        check_opt(&p.key("max_stretch"), w.max_stretch, &STRETCH)
    }

    /// Rule 3 for the `tendons` section.
    fn tendon_ranges(root: &Path, t: &crate::tendons::Tendons) -> R {
        let tp = root.key("tendons");
        for (i, c) in t.cables.iter().enumerate() {
            let p = tp.key("cables").item(i, Some(&c.name));
            check(&p.key("EA"), c.ea, &EA)?;
            check(&p.key("diameter"), c.diameter, &DIAMETER)?;
            check(&p.key("damping"), c.damping, &DAMPING)?;
            match &c.pretension {
                TendonPretension::Uniform(x) => check(&p.key("pretension"), *x, &TENSION)?,
                TendonPretension::PerSegment(v) => check_each(&p.key("pretension"), v, &TENSION)?,
            }
            check(&p.key("slack"), c.slack, &SLACK)?;
            check_opt(&p.key("break_load"), c.break_load, &BREAK_LOAD)?;
            check(&p.key("safety_factor"), c.safety_factor, &SAFETY_FACTOR)?;
            check_opt(&p.key("min_bend_radius"), c.min_bend_radius, &RADIUS)?;
            for (k, n) in c.nodes.iter().enumerate() {
                let np = p.key("nodes").item(k, Some(&n.body));
                check_each(&np.key("point"), &n.point, &LENGTH)?;
                if let Some(w) = &n.twist {
                    Self::twist_ranges(&np.key("twist"), w)?;
                }
                match &n.kind {
                    NodeKind::End { normal } => {
                        if let Some(d) = normal {
                            check_dir(&np.key("normal"), *d)?;
                        }
                    }
                    NodeKind::Via { normal, turns } => {
                        if let Some(d) = normal {
                            check_dir(&np.key("normal"), *d)?;
                        }
                        check_int(&np.key("turns"), *turns, &TURNS)?;
                    }
                    NodeKind::Wrap {
                        axis,
                        reference,
                        radius,
                        turns,
                    } => {
                        check_dir(&np.key("axis"), *axis)?;
                        if let Some(d) = reference {
                            check_dir(&np.key("ref"), *d)?;
                        }
                        check(&np.key("radius"), *radius, &RADIUS)?;
                        check_int(&np.key("turns"), *turns, &TURNS)?;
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
                        check_dir(&np.key("axis"), *axis)?;
                        if let Some(d) = reference {
                            check_dir(&np.key("ref"), *d)?;
                        }
                        check(&np.key("radius"), *radius, &RADIUS)?;
                        check(&np.key("pitch"), *pitch, &LENGTH)?;
                        check(&np.key("anchor"), *anchor, &ANGLE)?;
                        check(&np.key("z"), *z, &LENGTH)?;
                        check(&np.key("wound"), *wound, &WOUND)?;
                    }
                }
            }
        }
        for (i, j) in t.joints.iter().enumerate() {
            let p = tp.key("joints").item(i, Some(&j.body));
            check_opt(&p.key("mu"), j.mu, &MU)?;
            check(&p.key("drag"), j.drag, &DRAG)?;
            check(&p.key("radius"), j.radius, &BEARING)?;
            // a screw's thread's flank angle (rung X.2, 1.14.0)
            check_opt(&p.key("flank_angle"), j.flank_angle, &FLANK_ANGLE)?;
            // a joint's pin (rung AA.2, 1.17.0): its radii as a wrap's, its overload fields as a
            // cord's
            check_opt(&p.key("pin_radius"), j.pin_radius, &RADIUS)?;
            // a ball's damping on its turn (rung AC.4): a joint spring's damper's range
            check_opt(&p.key("damping"), j.damping, &JOINT_DAMPING)?;
            if let Some(pin) = &j.pin {
                let pp = p.key("pin");
                check(&pp.key("radius"), pin.radius, &RADIUS)?;
                check_opt(&pp.key("break_load"), pin.break_load, &BREAK_LOAD)?;
                check(&pp.key("safety_factor"), pin.safety_factor, &SAFETY_FACTOR)?;
            }
            for (k, r) in j.duty_cap.iter().flatten().enumerate() {
                let rp = p.key("duty_cap").item(k, None);
                check(&rp.item(0, None), r[0], &DRIVE_VALUE)?;
                check(&rp.item(1, None), r[1], &DUTY_CAP)?;
                check(&rp.item(2, None), r[2], &DUTY_CAP)?;
            }
        }
        Self::spring_ranges(&tp, t)?;
        Self::coupling_ranges(&tp, t)?;
        Self::loop_ranges(&tp, t)?;
        Self::settings_ranges(&tp.key("settings"), &t.settings)
    }

    /// The tendon settings' bounds (`sp` their path), apart from
    /// [`Scene::tendon_ranges`] since rung AI.3 took it past the lint's limit.
    fn settings_ranges(sp: &Path, s: &crate::tendons::TendonSettings) -> R {
        check_opt(&sp.key("step"), s.step, &STEP)?;
        check_opt(&sp.key("newton_tol"), s.newton_tol, &NEWTON_TOL)?;
        if let Some(n) = s.newton_max {
            check_int(&sp.key("newton_max"), n, &ITERATIONS)?;
        }
        check(&sp.key("route_interval"), s.route_interval, &TIME)?;
        // the rigid verdict (rung AI.3): its two values, false 0 and true 1
        check(&sp.key("strict"), f64::from(u8::from(s.strict)), &STRICT)?;
        Ok(())
    }
}

/// Rule 3 for a spring's drawn form (rung AN.9, 2.0.0's item 4): its
/// `length` and `width` [`DISPLAY_LENGTH`], its `rod` [`DIAMETER`] and
/// under the barrel's `diameter` when both are given (a rod as wide as its
/// barrel is no strut), checked after both are in their bounds so a number
/// out of bounds is named by its bound.
fn shape_ranges(p: &Path, x: &crate::tendons::SpringShape, diameter: Option<f64>) -> R {
    check_opt(&p.key("length"), x.length, &DISPLAY_LENGTH)?;
    check_opt(&p.key("width"), x.width, &DISPLAY_LENGTH)?;
    check_opt(&p.key("rod"), x.rod, &DIAMETER)?;
    if let (Some(rod), Some(d)) = (x.rod, diameter)
        && rod >= d
    {
        return Err(SceneError::new(
            &p.key("rod"),
            format!("{rod}, with diameter {d}"),
            "a rod's diameter under the barrel's `diameter`",
            "lower `rod` under `diameter`, or raise `diameter` above it",
        ));
    }
    Ok(())
}

/// The tendon settings' `strict` (rung AI.3, 1.24.0's item 4), its two
/// values as numbers, false 0 and true 1: the reader takes only `true` or
/// `false` (`Obj::bool_or`, which refuses null, a 1 and a string by name),
/// and [`LIMITS`] lists it so `involve limits` and `docs/limits.md` name the
/// field beside the bound every other setting has.
pub const STRICT: Limit = lim(
    "the rigid verdict (false 0, true 1)",
    "",
    0.0,
    false,
    1.0,
    "a switch, `true` or `false` only: on, a step the rigid solve cannot settle stops the run \
     (the regularized fallback not tried); off, the default, the fallback solves it and counts it",
);
/// A tendon cord's laid slack (m): not negative.
pub const SLACK: Limit = lim(
    "a slack",
    "m",
    0.0,
    false,
    1e3,
    "a length of cord laid loose; negative is a pretension, which has its own field",
);
/// A thrust bearing's radius (m), zero when there is none.
pub const BEARING: Limit = lim(
    "a bearing radius",
    "m",
    0.0,
    false,
    1e3,
    "zero (no bearing, the default) or the bearing's radius",
);
/// A duty cap (the largest duty allowed at an angle).
pub const DUTY_CAP: Limit = lim(
    "a duty cap",
    "",
    0.0,
    false,
    1e3,
    "the reader requires >= 0; the test scenes' caps go to 143 (a cap over 1 never binds)",
);
/// A serial joint's chain (rung M.4b): the parents above a body.
pub const CHAIN: Limit = lim(
    "a chain's depth (the parents above a body)",
    "",
    0.0,
    false,
    16.0,
    "a maker's arm or linkage is a few links deep (a robot arm has six joints); every link \
     adds a column to the velocity of each point on the bodies below it and a composition to \
     their poses, and 16 keeps both short; a chain that goes round is refused by its own rule",
);
/// A spring's stiffness k (N/m; rung E.5, 1.6.0, closing rung E.3's
/// limit that it had none).
pub const STIFFNESS: Limit = lim(
    "a spring's stiffness",
    "N/m",
    0.0,
    true,
    1e9,
    "above zero (none is a spring that does not pull) to a 1 m steel bar 35 mm across \
     (E A / L: 2e11 Pa x 1e-3 m^2 / 1 m = 2e8 N/m) five times over, past which a stiffness \
     is a units slip (N/mm read as N/m is a thousand times stiffer) and its step's equations \
     against a cord's lose their digits",
);
/// A spring's damper coefficient c (N s/m; rung E.5, 1.6.0, closing rung
/// E.3's limit that it had none).
pub const SPRING_DAMPING: Limit = lim(
    "a spring's damping",
    "N s/m",
    0.0,
    false,
    1e6,
    "not negative (a damper that gives energy) to a car's shock absorber (about 1e3 to 1e4 \
     N s/m) a hundred times over: a mechanism's damper is far under it",
);
/// The turns a twisted segment is laid at (rung J.1, 1.9.0), signed and
/// possibly a fraction.
pub const TWIST_TURNS: Limit = lim(
    "a twist's turns",
    "",
    -1e4,
    false,
    1e4,
    "either way (the sign is the hand); the sheath that asked for it is laid 10.8 turns and a \
     twisted-string actuator turns its motor tens to hundreds of times; 1e4 is TURNS' top, past \
     which the fibre's 2 pi r n at a 1 mm radius is 63 m, no mechanism's",
);
/// The largest stretch a twisted segment may reach (rung J.1, 1.9.0): its
/// length over its rest length, which the design check judges (rung J.4).
pub const STRETCH: Limit = lim(
    "a stretch (a length over its rest length)",
    "",
    1.0,
    true,
    10.0,
    "a ratio over 1 (at 1 a cord laid at rest is already at it); a stretch fabric breaks at a \
     few times its length (elastane near 6, 500 % elongation), so past 10 is a slip, a \
     percentage written as the ratio (128 for 1.28)",
);
/// A coupling's pitch radius (m; rung U.2, 1.12.0): a gear's, or a rack's
/// pinion's, from which its ratio is derived.
pub const PITCH_RADIUS: Limit = lim(
    "a pitch radius",
    "m",
    1e-4,
    false,
    1.0,
    "0.1 mm, under a watch wheel's, to 1 m, a slewing ring's (the gear cases: 5 to 25 mm); \
     past either a radius is a units slip (millimetres written as metres), and two radii \
     inside it give a quotient inside RATIO",
);
/// A coupling's ratio, `q_b` per `q_a` (rung U.2, 1.12.0): a bound on its
/// size, the sign free, so a ratio derived from two radii within
/// [`PITCH_RADIUS`] is always inside (the same division at the extremes).
pub const RATIO: Limit = lim(
    "a ratio's size (its sign free)",
    "",
    PITCH_RADIUS.lo / PITCH_RADIUS.hi,
    false,
    PITCH_RADIUS.hi / PITCH_RADIUS.lo,
    "the quotient of two PITCH_RADIUS radii at their extremes, either way: a worm's 1:100 \
     and a gear train's stage sit far inside (the gear cases: 0.01 to 2); past it a ratio is a \
     slip, and a ratio near 0 is the 0 the reader refuses (a coupling that holds nothing)",
);
/// A coupling's backlash (rad on a hinge, m on a slide; rung U.2, 1.12.0).
pub const BACKLASH: Limit = lim(
    "a backlash",
    "rad or m",
    0.0,
    false,
    1.0,
    "not negative (a band of no width is none); a printed gear's play is hundredths of a \
     radian (the gear cases' largest is 0.05 rad), so 1 rad (57 degrees) or 1 m of dead band \
     is a slip, degrees written as radians or millimetres as metres",
);
/// How far apart a pin's two points, or a slot's point and its line, may
/// lie at the scene's pose (m; rung W.2, 1.13.0): `eps_p`, the owner's ruling
/// 4 (a) with (i), refused beyond and never closed by the reader.  A scene's
/// coordinates are typed or exported to six significant digits, half a unit
/// of the sixth being 5e-7 of a coordinate under a metre, and each of a
/// pin's two points carries one such rounding: 2 x 5e-7 m (W.0's
/// derivation, section 9).
pub const PIN_GAP: Limit = lim(
    "a pin's or a slot's gap at the scene's pose",
    "m",
    0.0,
    false,
    2.0 * 0.5e-6,
    "a scene is drawn closed: its points are written to about six digits, half a unit of \
     the sixth on each of a pin's two points (2 x 5e-7 m on a mechanism under a metre), the \
     model's own scale for a meaningful penetration; a pin open by more is another mechanism, \
     and Involve does not move a body to close it",
);
/// The loops a scene may close (rung W.2, 1.13.0): its pins and slots
/// together, each one loop.  W.0 timed the step's dense LU at the golden
/// set's largest system (85 unknowns, mk2's cycle) plus four unknowns a
/// loop (a pin's two multipliers and about two coordinates of its bodies):
/// five loops cost 1.87 times the factor at 85 and six 2.07, so the
/// largest count within twice the cost is 5, rounded down to a multiple of
/// four: 4.
pub const PINS: Limit = lim(
    "a scene's loops (its pins and slots together)",
    "",
    0.0,
    false,
    4.0,
    "each loop adds about four unknowns to the step's dense LU, whose cost is cubic: at the \
     test scenes' largest step (85 unknowns) four loops keep the factor under twice its \
     cost (five cost 1.87 times, six 2.07); a four-bar is one loop, a two-stage scissor two",
);
/// The rows a law's table may have (rung Z.2, 1.16.0): two at least (a span
/// to read between; the reader refuses fewer by its own words first), and
/// at most 1024.  A cam is tabulated at a degree or finer (Norton's s v a j
/// tables): one row a degree over a full turn is 361 rows and two a degree
/// 721, inside; three a degree, 1081, is past it.  A spline's moments are
/// solved once, at the model's start (Z.0's derivation, section 5): a dense
/// solve of 1024 rows is 1024^3 / 3 = 3.6e8 multiply-adds, a fraction of a
/// second, once.
pub const LAW_ROWS: Limit = lim(
    "a law's table's rows",
    "",
    2.0,
    false,
    1024.0,
    "a table at a degree a row over a full turn is 361 rows and at half a degree 721; a \
     spline's moments are solved once at the model's start, a dense solve of 1024 rows a \
     fraction of a second",
);
/// A magnet's force (N; rung AD.2, 1.20.0): its `F0` and its table's
/// forces.  Not negative (a magnet pulls: a negative force in a table is
/// refused by this bound), to ten times the largest catalogue pot magnet's
/// holding force (about 1e3 kg, 1e4 N), past which a number is a units
/// slip, not a magnet.
pub const MAGNET_FORCE: Limit = lim(
    "a magnet's force",
    "N",
    0.0,
    false,
    1e5,
    "not negative (a magnet pulls) to ten times the largest catalogue pot magnet's hold, \
     about 1e3 kg or 1e4 N",
);
/// A magnet's gap scale `g0` (m; rung AD.2, 1.20.0): the gap at which its
/// pull has fallen to a quarter.  Its stiffness at no gap is 2 F0 / g0
/// (AD.0's derivation, section 3.1: dF/dg = -2 F / (g0 + g)); at a
/// micrometre, a printed face's roughness, a 12.5 N magnet is 2.5e7 N/m,
/// under STIFFNESS's 1e9, and a fall-off over a metre is not a magnet's.
pub const MAGNET_GAP: Limit = lim(
    "a magnet's gap scale",
    "m",
    1e-6,
    false,
    1.0,
    "a micrometre (a printed face's roughness; the magnet's stiffness at contact, 2 F0 / g0, \
     grows as it shrinks) to a metre (no magnet's pull falls over more)",
);
/// The rows a magnet's table may have (rung AD.2, 1.20.0): two at least (a
/// gap 0 and the last, whose force is 0), at most 1024, as a law's
/// ([`LAW_ROWS`]): a datasheet's pull-against-gap chart read every 0.1 mm
/// over 10 mm is 101 rows.
pub const FORCE_TABLE_ROWS: Limit = lim(
    "a magnet's table's rows",
    "",
    2.0,
    false,
    1024.0,
    "a datasheet's pull against gap read every 0.1 mm over 10 mm is 101 rows; as LAW_ROWS",
);
/// Every display length (m; rung AH.3, 1.23.0, the owner's ruling Q4 (a):
/// one row for all of them, as [`RADIUS`]): a coupling's `face_width`, a
/// `wrap`'s and a tendon cord's `width`, a `drum`'s `length`, a pin's, a
/// slot's and a screw's thread's `diameter`, a stop's `depth`, a force
/// law's `size`; a body `shape`'s sides, radius and length (rung AH.8).
/// Its numbers are [`RADIUS`]'s, so a part drawn is as small
/// or as large as a part the solver reads may be; no bound relative to the
/// scene's extent in this batch (Q4 (a)).
pub const DISPLAY_LENGTH: Limit = lim(
    "a display length",
    RADIUS.unit,
    RADIUS.lo,
    RADIUS.open_lo,
    RADIUS.hi,
    "as RADIUS (the ruling Q4 (a)): positive, a size of zero draws nothing; 1 km as LENGTH. \
     No solver or output reads it; the design check warns where a solver field contradicts it",
);
/// A coupling's gear's tooth count (rung AH.3, 1.23.0, the owner's ruling
/// Q4 (a)): `teeth_a` and `teeth_b`, whole numbers.
pub const TEETH: Limit = lim(
    "a tooth count",
    "",
    1.0,
    false,
    1e4,
    "a worm has one start, the least; a slewing ring's few hundred teeth sit far inside, so \
     past 10000 is a slip (a module or a diameter typed as the count)",
);
/// A screw's pitch, its travel a turn (m; rung X.2, 1.14.0).  Its turn per
/// travel, 2 pi / pitch, enters the screw's generalised mass squared (m + I
/// (2 pi / pitch)^2, X.0's derivation, section d.2): at the least pitch it
/// is 3.9e11 times the inertia about the axis.
pub const SCREW_PITCH: Limit = lim(
    "a screw's pitch",
    "m",
    1e-5,
    false,
    1.0,
    "a watch's M0.3 thread's 0.08 mm and a micrometer's 0.5 mm to a multi-start lead screw's \
     tens of millimetres a turn (the ladder's screws: 2 and 8 mm); under 10 micrometres is a \
     units slip (millimetres read as metres the other way), and its square divides the \
     screw's inertia into its generalised mass, (2 pi / pitch)^2 = 3.9e11 there; past 1 m a \
     turn the screw is a slide",
);
/// A screw's thread's flank angle `alpha_n` (rad; rung X.2, 1.14.0, the
/// owner's ruling 2 (a)): its friction's effective coefficient is `mu /
/// cos(alpha_n)`, 1 / cos(1) = 1.85 times `mu` at the top.
pub const FLANK_ANGLE: Limit = lim(
    "a thread's flank angle",
    "rad",
    0.0,
    false,
    1.0,
    "a square thread's 0, a trapezoidal (Acme) thread's 14.5 degrees and a metric or unified \
     thread's 30 (0.52 rad); at 1 rad (57 degrees) the effective coefficient mu / cos(alpha_n) \
     is 1.85 times mu, a thread no screw is driven through; degrees written as radians (30 \
     for 0.52) are far past it",
);
/// A joint spring's stiffness (N m/rad on a hinge, N/m on a slide or a
/// screw; rung X.2, 1.14.0): zero allowed beside a damper (the reader
/// refuses zero with none), up to a point spring's top.
pub const JOINT_STIFFNESS: Limit = lim(
    "a joint spring's stiffness",
    "N m/rad or N/m",
    0.0,
    false,
    STIFFNESS.hi,
    "zero (a pure damper, beside its damping) to STIFFNESS's top: a living hinge's web is \
     0.08 N m/rad (the ladder's) and a steel torsion bar's tens of thousands; past it a units \
     slip, and its step's equations lose their digits as a stiff point spring's do",
);
/// A joint spring's damper coefficient (N m s/rad, or N s/m; rung X.2):
/// a point spring's range.
pub const JOINT_DAMPING: Limit = lim(
    "a joint spring's damping",
    "N m s/rad or N s/m",
    SPRING_DAMPING.lo,
    false,
    SPRING_DAMPING.hi,
    "as SPRING_DAMPING: not negative (a damper that gives energy), and a mechanism's damper \
     far under its top",
);
/// A joint spring's preload, its moment or force at the lay (N m or N;
/// rung X.2): either sign, the load's range.
pub const JOINT_PRELOAD: Limit = lim(
    "a joint spring's preload",
    "N m or N",
    FORCE.lo,
    false,
    FORCE.hi,
    "either sign (its sign is the side of the lay its rest lies on); FORCE's range: the \
     ladder's lid is laid at -0.24 N m, and 1e7 N m is no maker's mechanism's",
);
/// How far from parallel a contact's pin and its bore may be at the
/// scene's pose (rung Y.2, 1.15.0; Y.0's derivation, section 5.3): the
/// sine of the angle between their world axes, `|k_a x k_b|` of the two
/// made unit.  The pair's gap is the distance between two parallel axes
/// less the clearance; a pin tilted in its bore bears at its end's rim, an
/// edge in a bore, which is not one of the four pairs.  A single-axis joint
/// keeps the two parallel through the run (a hinge's axis along them, or a
/// slide), so the pose is where it is checked.  Rung AC.2 (1.19.0) holds
/// a universal's `axis_b` across its `axis_a` to the same bound, as the
/// cosine of the angle between them: the same tolerance on a unit axis
/// drawn square (the verifier's defect 3 of attempt 2: the row names
/// both uses).
pub const AXES_PARALLEL: Limit = lim(
    "the sine of the angle between a contact's pin and its bore, and the cosine of the angle \
     between a universal's two axes",
    "",
    0.0,
    false,
    1e-12,
    "a pin is drawn in its bore with the same axis, and a universal's two axes square to each \
     other, each of which a body's quaternion turns with a few ulps of roundoff (1e-16 on a unit axis); 1e-12 is 1e4 of those, and an axis written \
     off by a digit is far past it",
);
/// A contact's clearance in its bore, the bore's radius less the pin's (m;
/// rung Y.2, 1.15.0; Y.0's derivation, section 5.3): over the solver's
/// held gap, `involve_geom::consts::GAP_HOLD` (1e-12 m, a test in
/// `crates/involve/tests/limits.rs` holds the two equal: this crate does not
/// depend on the geometry's).  A pin that fills its bore is a hinge.
pub const CLEARANCE: Limit = lim(
    "a pin's clearance in its bore (the bore's radius less the pin's)",
    "m",
    1e-12,
    true,
    GUIDE.hi,
    "over the step's held gap (GAP_HOLD, 1e-12 m): a pin that fills its bore is a hinge,      and one wider than its bore is not in it; a printed pin's is a tenth of a millimetre,      the ladder's half of one",
);
/// The particle solver's velocity damping (1/s).
pub const DAMPING_RATE: Limit = lim(
    "a damping rate",
    "1/s",
    0.0,
    false,
    1e6,
    "not negative (the test scenes: 0 to 1000)",
);
