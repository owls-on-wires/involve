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
use crate::guides::{Guide, Shape};
use crate::json::Json;
use crate::model::{Body, Drive, DriveKind, Kind};
use crate::read::{Obj, color, int, num, nums, table, unlisted};

/// The node types (`tendon.NODE_TYPES`; rung K.2, 1.10.0, adds `runner`).
pub const NODE_TYPES: [&str; 5] = ["end", "via", "wrap", "drum", "runner"];

/// [`NODE_TYPES`] in words, as the format page's node `type` row gives them:
/// each quoted, `, ` between and ` or ` before the last (`"end", "via",
/// "wrap", "drum" or "runner"`).  Built from the list at compile time (rung
/// K.2, attempt 3: the row was a literal that kept four types after the
/// reader took a fifth, the verifier's defect 1), so a type the reader
/// gains reaches the page with it.
pub const NODE_TYPES_IN_WORDS: &str = match core::str::from_utf8(&NODE_TYPES_IN_WORDS_BYTES) {
    Ok(s) => s,
    // unreachable: every byte is copied from a `&str` and the separators
    // are ASCII; an empty row would fail `the_node_type_row_is_node_types`
    Err(_) => "",
};

/// The separator before the `i`th of `n` names in [`NODE_TYPES_IN_WORDS`].
const fn node_type_sep(i: usize, n: usize) -> &'static str {
    if i == 0 {
        ""
    } else if i + 1 == n {
        " or "
    } else {
        ", "
    }
}

/// The length of [`NODE_TYPES_IN_WORDS`]: each name with its two quotes,
/// and its separator.
const NODE_TYPES_IN_WORDS_LEN: usize = {
    let mut len = 0;
    let mut i = 0;
    while i < NODE_TYPES.len() {
        len += node_type_sep(i, NODE_TYPES.len()).len() + NODE_TYPES[i].len() + 2;
        i += 1;
    }
    len
};

/// The bytes of [`NODE_TYPES_IN_WORDS`].
const NODE_TYPES_IN_WORDS_BYTES: [u8; NODE_TYPES_IN_WORDS_LEN] = {
    /// Copies `s` into `out` from `at`, returning the place after it.
    const fn put(out: &mut [u8; NODE_TYPES_IN_WORDS_LEN], at: usize, s: &[u8]) -> usize {
        let mut j = 0;
        while j < s.len() {
            out[at + j] = s[j];
            j += 1;
        }
        at + s.len()
    }
    let mut out = [0u8; NODE_TYPES_IN_WORDS_LEN];
    let mut at = 0;
    let mut i = 0;
    while i < NODE_TYPES.len() {
        at = put(&mut out, at, node_type_sep(i, NODE_TYPES.len()).as_bytes());
        at = put(&mut out, at, b"\"");
        at = put(&mut out, at, NODE_TYPES[i].as_bytes());
        at = put(&mut out, at, b"\"");
        i += 1;
    }
    out
};

/// How a scene says an element is drawn (rung AH.3, 1.23.0, goal-v1.23.0's
/// item 2, the owner's rulings Q2, Q4, Q6 and Q7 of 2026-12-10): the
/// display fields, flat on each element in the file as a spring's sizes
/// and every `color` are (ruling: "flat, not a `display` object"), gathered
/// here under one name so that what reads them is found by it.  Every one
/// is optional and `None` when the scene does not give it: the viewer then
/// draws the kind as its rule sizes it today, so a scene without them looks
/// as it did and is written byte for byte as it was.  **No solver and no
/// output reads one**, as no solver reads a `color` (rung F.3):
/// `crates/scene/tests/looks.rs` fails when a file under `crates/tendon/src`
/// or `crates/output/src` names `looks` or `Looks`.  The design check reads
/// a coupling's teeth and its pitch radii beside a ratio, a pin's and a
/// screw's `diameter` only to WARN where a solver field contradicts them
/// (rung AH.4, `involve_design::displays`); nothing it refuses, and nothing
/// a run computes, follows from one.
///
/// Each element reads only its own fields (the format page's rows); the
/// others stay `None`.  The lengths are held to `DISPLAY_LENGTH`, the
/// counts to `TEETH` and the radii beside a ratio to `PITCH_RADIUS`
/// ([`crate::validate::LIMITS`]); a colour is `#rrggbb`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Looks {
    /// The colour it is drawn in (`#rrggbb`): a coupling's, a `wrap`'s or a
    /// `drum`'s, a force law's, a stop's, a contact's mark.
    pub color: Option<String>,
    /// A width (m): a `wrap` node's sheave, across its cord's plane; a
    /// tendon cord's, so a flat belt reads as one (ruling Q6 (a): every
    /// cord may give it).
    pub width: Option<f64>,
    /// A `drum` node's barrel length along its axis (m).
    pub length: Option<f64>,
    /// A diameter (m): a pin's or a slot's pin, a screw's thread (its
    /// `tendons.joints[]` entry, beside the thread's mean `radius`, ruling
    /// Q7 (a)).  The design check reads a pin's against its joint's `pin`
    /// radius and a screw's against twice its `radius`, to WARN (rung AH.4).
    pub diameter: Option<f64>,
    /// A stop's drawn block's depth behind its face (m).
    pub depth: Option<f64>,
    /// A force law's glyph's size (m): a magnet's faces, a damper's or a
    /// bumper's barrel, across its line.
    pub size: Option<f64>,
    /// A coupling's gears' face width, along their axes (m).
    pub face_width: Option<f64>,
    /// A coupling's `body_a` gear's tooth count (a hinge's side only; a
    /// worm's starts).  The design check reads both counts against the
    /// `ratio` and the pitch radii's module, to WARN (rung AH.4).
    pub teeth_a: Option<i64>,
    /// A coupling's `body_b` gear's tooth count (a hinge's side only).
    pub teeth_b: Option<i64>,
    /// A coupling's `body_a` pitch radius (m) drawn beside a typed `ratio`
    /// (ruling Q2 (a): the ratio rules the solver, these are drawn; given
    /// without a ratio they derive it and are [`CouplingRatio::Radii`]).
    pub pitch_radius_a: Option<f64>,
    /// A coupling's `body_b` pitch radius (m) drawn beside a typed `ratio`.
    pub pitch_radius_b: Option<f64>,
    /// Whether the viewer draws the element's symbol (rung AN.8, 2.0.0's
    /// item 4): `None` where the scene does not say, and the viewer's
    /// default for its kind holds (`docs/viewer.md`, "What the scene
    /// controls": a stop's block, a sheave, a barrel and a coupling's pitch
    /// circles are drawn only on a body with no mesh or shape).  Every
    /// element that draws a symbol reads it; nothing but the viewer does.
    pub draw: Option<bool>,
}

/// The `tendons` section.
#[derive(Clone, Debug, PartialEq)]
pub struct Tendons {
    /// The cords, each a route of nodes: none when the section has no
    /// `cables` or an empty list (rung AN.4, 2.0.0's item 3).
    pub cables: Vec<TendonCable>,
    /// Joint friction, drag, thrust bearings, no-backs and duty caps.
    pub joints: Vec<TendonJoint>,
    /// The linear springs (rung E.2, 1.6.0): none when the section has no
    /// `springs`.  A spring between two points only: one on a joint (rung
    /// X.2) is in [`Tendons::joint_springs`].
    pub springs: Vec<TendonSpring>,
    /// The springs on a joint (rung X.2, 1.14.0: a `tendons.springs[]` entry
    /// naming `joint`), in an array of their own (the owner's ruling 8 (a))
    /// so that every reader of [`Tendons::springs`] still reads springs
    /// between two points only; each knows its place in the scene's list.
    pub joint_springs: Vec<TendonJointSpring>,
    /// The couplings between two joint coordinates (rung U.2, 1.12.0): none
    /// when the section has no `couplings`.
    pub couplings: Vec<TendonCoupling>,
    /// The pins closing a loop of the bodies' tree (rung W.2, 1.13.0): none
    /// when the section has no `pins`.
    pub pins: Vec<TendonPin>,
    /// The slots closing a loop of the bodies' tree (rung W.2, 1.13.0):
    /// none when the section has no `slots`.
    pub slots: Vec<TendonSlot>,
    /// The laws between two joint coordinates (rung Z.2, 1.16.0, the owner's
    /// ruling 6 (a)): none when the section has no `laws`.
    pub laws: Vec<TendonLaw>,
    /// Each law's display fields, index for index with [`Tendons::laws`]:
    /// its `draw` (rung AN.8, [`Looks::draw`]'s rule: whether the viewer
    /// draws its profile and its follower's point) and its follower mark's
    /// `size` (rung AN.10).  Beside the laws rather than in them, so a law
    /// built in code (the step's own tests build one) needs no display
    /// field.
    pub law_looks: Vec<Looks>,
    /// The force laws between two points (rung AD.2, 1.20.0, the owner's
    /// ruling 1 (a): a list of its own, each entry a `kind`): none when the
    /// section has no `forces`.
    pub forces: Vec<TendonForce>,
    /// The step and its tolerances.
    pub settings: TendonSettings,
}

/// The kinds of a force law (rung AD.2, 1.20.0), in the order the format
/// page gives them: a magnet's pull, a damper's resistance, a bumper's push.
pub const FORCE_KINDS: [&str; 3] = ["magnet", "damper", "bumper"];

/// A force law between a point of `body_a` and a point of `body_b`, or of
/// the world when there is no `body_b` (rung AD.2, 1.20.0; goal-v1.20.0's
/// item 2, the owner's rulings 1 (a) to 4 (a) and 7 (a)).  Each acts along
/// the line between its two points, as a spring does, with its own law of
/// that line's length L and its rate: AD.0's derivation, section 3.  The
/// tendon mode refuses a scene with one by name until the step has its law
/// (`involve_tendon`'s model).
#[derive(Clone, Debug, PartialEq)]
pub struct TendonForce {
    /// Its name, unique among the force laws.
    pub name: String,
    /// The body at its first end.
    pub body_a: String,
    /// Its first end, in `body_a`'s frame (m).
    pub point_a: [f64; 3],
    /// The body at its second end; `None`: the world.
    pub body_b: Option<String>,
    /// Its second end, in `body_b`'s frame, or the world's without one (m).
    pub point_b: [f64; 3],
    /// Its law.
    pub law: ForceLaw,
    /// How it is drawn (rung AH.3): its `size` and `color`.
    pub looks: Looks,
}

/// A force law's law, by its `kind` ([`FORCE_KINDS`]).
#[derive(Clone, Debug, PartialEq)]
pub enum ForceLaw {
    /// A magnet's pull, a function of the gap g = L between the two points
    /// (the owner's ruling 4 (a): no axis, no dipole's torque).
    Magnet(MagnetLaw),
    /// A dashpot (the owner's ruling 3 (a): a kind of its own, no stiffness):
    /// `P = c dL/dt`, its coefficient c (N s/m) > 0.
    Damper {
        /// Its coefficient c (N s/m), > 0.
        damping: f64,
    },
    /// A one-sided spring with a damper: while compressed (L < L0) it pushes
    /// with `k (L0 - L) - c dL/dt`, never pulling (the owner's ruling 7 (a):
    /// a push that would turn into a pull is held at 0), and while open it
    /// does nothing.
    Bumper {
        /// Its stiffness k (N/m), > 0.
        stiffness: f64,
        /// Its damper's coefficient c (N s/m), >= 0 (default 0).
        damping: f64,
        /// How its free length is given.
        lay: BumperLay,
    },
}

impl ForceLaw {
    /// Its kind's word, one of [`FORCE_KINDS`].
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            ForceLaw::Magnet(_) => FORCE_KINDS[0],
            ForceLaw::Damper { .. } => FORCE_KINDS[1],
            ForceLaw::Bumper { .. } => FORCE_KINDS[2],
        }
    }
}

/// A magnet's pull against its gap g (the owner's ruling 2 (a): the
/// closed form, or a table whose last force is 0).
#[derive(Clone, Debug, PartialEq)]
pub enum MagnetLaw {
    /// `F(g) = F0 (g0 / (g0 + g))^2`: `F0` (N) the pull with the two points
    /// together (g = 0), `g0` (m) the gap at which it has fallen to a
    /// quarter (AD.0's reading R1); its potential `F0 g0 g / (g0 + g)`.
    Closed {
        /// The pull at no gap, F(0) (N), > 0.
        f0: f64,
        /// The gap scale (m): F(g0) = F0 / 4.
        g0: f64,
    },
    /// Rows (gap, force), read straight between rows and 0 past the last:
    /// the first gap 0, the gaps strictly increasing, the forces never
    /// rising and never negative, the last force 0 (so the pull meets the
    /// zero beyond the table and its potential is smooth to its first
    /// derivative: AD.0's derivation, section 3.1).
    Table(Vec<[f64; 2]>),
}

/// How a bumper's free length L0 is given: its push at the lay, or the
/// length itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BumperLay {
    /// Its push at the lay (N), >= 0 (the default 0: laid just touching):
    /// L0 = L at the lay + preload / k, the spring's `preload` with the
    /// sign of a push (a bumper never pulls, so a negative one is refused).
    Preload(f64),
    /// Its free length L0 (m), > 0.
    RestLength(f64),
}

/// A coupling (rung U.2, 1.12.0): a ratio between two bodies' joint
/// coordinates, as two gears, a rack and its pinion or a worm and its
/// wheel hold them, with a loss and a dead band.  Its law (U.0's
/// derivation, `.external` rung U.0 §0) is `q_b - rho q_a - d_lay = d`, `d`
/// within `[-backlash / 2, backlash / 2]`, held through a multiplier (the
/// force or torque transmitted to b); the efficiency takes `1 - efficiency`
/// of the power crossing it in whichever direction it flows.  The reader
/// keeps the ratio in the form given ([`CouplingRatio`]): a rack's sign and
/// two radii's mesh (external or internal) come from the pose, which the
/// model reads, and the radii's centre distance is the design check's.
#[derive(Clone, Debug, PartialEq)]
pub struct TendonCoupling {
    /// Its name, unique among the couplings.
    pub name: String,
    /// The body whose coordinate drives (`q_a`).
    pub body_a: String,
    /// The body whose coordinate follows (`q_b`), on the same parent as
    /// `body_a`.
    pub body_b: String,
    /// The ratio, given or from the pitch radii.
    pub ratio: CouplingRatio,
    /// The share of the power crossing it that it passes, in (0, 1]
    /// (default 1).
    pub efficiency: f64,
    /// Its dead band, in b's units (rad, or m on a slide), >= 0 (default 0).
    pub backlash: f64,
    /// How it is drawn (rung AH.3): its `face_width`, `teeth_a`, `teeth_b`,
    /// `color`, and the pitch radii given beside a typed ratio; a rack's
    /// line's or a worm's `length` (rung AN.10).
    pub looks: Looks,
    /// What it is drawn as and where along its axes (rung AN.10, 2.0.0's
    /// item 4): its `kind`, `z` and `point`.
    pub place: CouplingPlace,
}

/// What a coupling is drawn as and where (rung AN.10, 2.0.0's item 4: a
/// compound arbor's second gear drawn on its gear, a worm across its wheel,
/// a belt's two spans).  No solver, check or output reads any of it, as no
/// solver reads a [`Looks`]: the ratio rules the step, these the drawing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CouplingPlace {
    /// Its `kind`, `None` where the scene leaves it out: the viewer's rule
    /// then draws a rack where a side is a slide, a gear pair on parallel
    /// axes and pitch circles on crossed ones.
    pub kind: Option<CouplingKind>,
    /// Its gears' plane (m) along its first hinge's axis (`body_a`'s when a
    /// hinge, else `body_b`'s) from that body's origin, if given.
    pub z: Option<f64>,
    /// A point of its gears' plane in `body_a`'s frame (m), if given: each
    /// hinge's centre is drawn at its foot on that hinge's axis.
    pub point: Option<[f64; 3]>,
}

/// A coupling's `kind` (rung AN.10), as it is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CouplingKind {
    /// Two pitch circles touching, on parallel axes.
    Gear,
    /// A pinion's pitch circle and a rack's pitch line (a hinge and a
    /// slide).
    Rack,
    /// A worm (`body_a`) as a cylinder across its wheel's pitch circle, on
    /// crossed axes.
    Worm,
    /// Two pitch cones meeting at their apex, on axes that meet.
    Bevel,
    /// Two pulleys and the belt's two spans between them, on parallel axes.
    Belt,
}

/// [`CouplingKind`]'s words, in the format's order: what `kind` takes.
pub const COUPLING_KINDS: [(&str, CouplingKind); 5] = [
    ("gear", CouplingKind::Gear),
    ("rack", CouplingKind::Rack),
    ("worm", CouplingKind::Worm),
    ("bevel", CouplingKind::Bevel),
    ("belt", CouplingKind::Belt),
];

impl CouplingKind {
    /// Its word in the scene ([`COUPLING_KINDS`]).
    #[must_use]
    pub fn name(self) -> &'static str {
        COUPLING_KINDS
            .iter()
            .find(|(_, k)| *k == self)
            .map_or("gear", |(n, _)| n)
    }
}

/// A law between two joint coordinates (rung Z.2, 1.16.0, goal-v1.16.0's
/// item 2): `s (q_b - f(q_a)) >= 0`, one-sided, `f` the table `profile`
/// read linearly between its rows or as the cubic spline through them, a
/// cam's lift against its angle, a ratchet's pawl against its wheel.  Its
/// multiplier, the stop's, is the normal force on b (Z.0's derivation,
/// `.external` rung Z.0 section 3); a law that opens lets the follower
/// leave its profile.  The reader holds the table's form (two rows or more,
/// `q_a` strictly increasing, a period that is the span and a table that
/// closes under it); the bodies' rule is the coupling's.  The tendon mode
/// refuses a law by name until the step has its rows (rung Z.3).
#[derive(Clone, Debug, PartialEq)]
pub struct TendonLaw {
    /// Its name, unique among the laws.
    pub name: String,
    /// The body whose coordinate the table reads (`q_a`): the cam, the
    /// wheel.
    pub body_a: String,
    /// The body whose coordinate the law bounds (`q_b`): the follower, the
    /// pawl.
    pub body_b: String,
    /// The rows (`q_a`, f), `q_a` strictly increasing, two or more: `q_a`
    /// in a's unit, f in b's (rad on a hinge, m on a slide).
    pub profile: Vec<[f64; 2]>,
    /// `q_b >= f(q_a)` or `q_b <= f(q_a)`.
    pub sense: LawSense,
    /// The period in `q_a` (the table's span, its ends equal), or none: a
    /// ratchet's tooth pitch.
    pub period: Option<f64>,
    /// How the table is read between its rows (linear by default, the
    /// owner's ruling 2 (a)).
    pub interp: LawInterp,
    /// The contact's point on `body_b`, in its frame (the owner's ruling 4
    /// (a)): the knife edge, the roller's centre, the pawl's tip; what
    /// friction, the pressure angle and the drawing read.
    pub point: Option<[f64; 3]>,
    /// Its friction coefficient at `point`, when given (refused without a
    /// `point`); left out, [`crate::Scene::law_mu`] gives the friction
    /// table's.
    pub mu: Option<f64>,
}

impl TendonLaw {
    /// The table's span, its last row's `q_a` less its first's (> 0: the
    /// rows are two or more and strictly increasing).
    #[must_use]
    pub fn span(&self) -> f64 {
        match (self.profile.first(), self.profile.last()) {
            (Some(a), Some(b)) => b[0] - a[0],
            _ => 0.0,
        }
    }
}

/// A law's sense (rung Z.2): which side of its table the follower keeps.
/// A two-sided law (a grooved cam) is two entries, one of each (the owner's
/// ruling 3 (a)), so there is no third.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LawSense {
    /// `">="`: `q_b >= f(q_a)`, s = +1.
    AtLeast,
    /// `"<="`: `q_b <= f(q_a)`, s = -1.
    AtMost,
}

/// The senses as the format writes them, in [`LawSense`]'s order.
pub const LAW_SENSES: [&str; 2] = [">=", "<="];

impl LawSense {
    /// Its sign s in `g = s (q_b - f(q_a))`.
    #[must_use]
    pub fn sign(self) -> f64 {
        match self {
            LawSense::AtLeast => 1.0,
            LawSense::AtMost => -1.0,
        }
    }

    /// As the format writes it.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            LawSense::AtLeast => LAW_SENSES[0],
            LawSense::AtMost => LAW_SENSES[1],
        }
    }
}

/// How a law's table is read between its rows (rung Z.2, the owner's
/// ruling 2 (a)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LawInterp {
    /// Straight between rows (the default): f' is each piece's slope.
    Linear,
    /// The cubic spline through the rows, C^2 (natural without a period,
    /// periodic with one): what a lift-off claim needs (Z.0's section 5).
    Spline,
}

/// The interpolations as the format writes them, in [`LawInterp`]'s order.
pub const LAW_INTERPS: [&str; 2] = ["linear", "spline"];

impl LawInterp {
    /// As the format writes it.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            LawInterp::Linear => LAW_INTERPS[0],
            LawInterp::Spline => LAW_INTERPS[1],
        }
    }
}

/// A pin (rung W.2, 1.13.0, goal-v1.13.0's item 3): a point of `body_a` and
/// a point of `body_b`, each in its own body's frame, made one point in the
/// plane normal to `axis` (declared in `body_a`'s frame, W.0's finding F3),
/// which closes a loop of the bodies' tree as a cut joint does (Featherstone's
/// chapter 8; the cut is the maker's, the pin they declare).  The scene is
/// drawn closed: the two points meet at the scene's pose within
/// [`crate::validate::PIN_GAP`], and the reader never moves a body to close
/// it (the owner's ruling 4 (a) with (i)).  Its law (two rows, the reaction
/// their multipliers) is the tendon mode's; until the step has it,
/// `Model::new` refuses a pin by name.
#[derive(Clone, Debug, PartialEq)]
pub struct TendonPin {
    /// Its name, unique among the pins and the slots.
    pub name: String,
    /// The first body, with a joint coordinate on its chain to the world.
    pub body_a: String,
    /// The pin's point in `body_a`'s frame (m).
    pub point_a: [f64; 3],
    /// The second body, another than `body_a`, with a joint coordinate on
    /// its chain to the world.
    pub body_b: String,
    /// The pin's point in `body_b`'s frame (m).
    pub point_b: [f64; 3],
    /// The pin's axis in `body_a`'s frame, not zero (made unit by its
    /// reader).
    pub axis: [f64; 3],
    /// How it is drawn (rung AH.3): its `diameter`.
    pub looks: Looks,
}

/// A slot (rung W.2, 1.13.0): a point of `body_a` held on a line of
/// `body_b` (through `line_point` along `line_dir`, both in `body_b`'s
/// frame), in the one direction normal to the line and to `axis` (in
/// `body_b`'s frame too, W.0's finding F3): a pin riding in a slot.  Drawn
/// closed as a pin is: the point on the line at the scene's pose within
/// [`crate::validate::PIN_GAP`].
#[derive(Clone, Debug, PartialEq)]
pub struct TendonSlot {
    /// Its name, unique among the pins and the slots.
    pub name: String,
    /// The body whose point rides in the slot.
    pub body_a: String,
    /// That point in `body_a`'s frame (m).
    pub point_a: [f64; 3],
    /// The slotted body, another than `body_a`.
    pub body_b: String,
    /// A point of the slot's line in `body_b`'s frame (m).
    pub line_point: [f64; 3],
    /// The line's direction in `body_b`'s frame, not zero.
    pub line_dir: [f64; 3],
    /// The axis the loop turns about, in `body_b`'s frame, not zero.
    pub axis: [f64; 3],
    /// How it is drawn (rung AH.3): its pin's `diameter`.
    pub looks: Looks,
}

/// How a coupling's ratio is given (rung U.2; the owner's ruling 2 (a) on
/// goal-v1.12.0): a number, or the pitch radii it is derived from, so a
/// rack's metres per radian is a radius the maker drew, not a number typed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CouplingRatio {
    /// `ratio`: `q_b` per `q_a`, signed (an external mesh's reversal is written
    /// as the driven axis's sign makes it), not 0, finite.  Between two
    /// hinges or two slides.
    Given(f64),
    /// `pitch_radius_a` and `pitch_radius_b` (m), each > 0: both on two
    /// hinges (the ratio their quotient, its sign from the axes and the
    /// centre distance), the hinge's alone on a hinge and a slide (a rack:
    /// the radius is the metres of rack a radian, its sign from the pose).
    Radii {
        /// `body_a`'s pitch radius, if it is a hinge given one.
        a: Option<f64>,
        /// `body_b`'s pitch radius, if it is a hinge given one.
        b: Option<f64>,
    },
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
    /// Whether the viewer draws it (rung AN.8, [`Looks::draw`]'s rule): `None`
    /// where the scene does not say.  Read by nothing else.
    pub draw: Option<bool>,
    /// How the viewer draws it, and the sizes only a form reads (rung AN.9,
    /// [`SpringShape`]).  Read by nothing else.
    pub shape: SpringShape,
}

/// The real spring a `springs[]` entry is drawn as (rung AN.9, 2.0.0's item
/// 4: a mousetrap's spiral, a trigger's leaf, a rifle's strut each drawn as
/// itself, not as one coil): its `form` and the sizes only a form reads.
/// No solver, check or output reads any of it; the reader refuses a size on
/// a form that does not draw it, each by name (`spring_shape`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpringShape {
    /// Its `form`, `None` where the scene leaves it out: a helical coil, or
    /// a damper on a joint spring of stiffness 0.
    pub form: Option<SpringForm>,
    /// Its drawn `length` (m), > 0, if given: a helical joint spring's coil
    /// along its axis, a leaf on a joint's blade, a strut's or a damper's
    /// barrel.
    pub length: Option<f64>,
    /// A leaf's `width` (m), > 0, if given.
    pub width: Option<f64>,
    /// A strut's or a damper's `rod` diameter (m), > 0 and under `diameter`,
    /// if given.
    pub rod: Option<f64>,
}

/// A spring's `form` (rung AN.9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpringForm {
    /// A coil: between a point spring's ends, or about a joint's axis.
    Helical,
    /// A flat spiral in the plane normal to a joint's axis (a clock spring):
    /// on a joint spring only.
    Spiral,
    /// A blade: from a joint's point, or between a point spring's ends.
    Leaf,
    /// A barrel and a rod, the coil hidden (a gas strut, or a coil over a
    /// damper drawn as its damper).
    Strut,
}

/// [`SpringForm`]'s words, in the format's order: what `form` takes.
pub const SPRING_FORMS: [(&str, SpringForm); 4] = [
    ("helical", SpringForm::Helical),
    ("spiral", SpringForm::Spiral),
    ("leaf", SpringForm::Leaf),
    ("strut", SpringForm::Strut),
];

impl SpringForm {
    /// Its word in the scene ([`SPRING_FORMS`]).
    #[must_use]
    pub fn name(self) -> &'static str {
        SPRING_FORMS
            .iter()
            .find(|(_, f)| *f == self)
            .map_or("helical", |(n, _)| n)
    }
}

impl Tendons {
    /// The place in the scene's `tendons.springs[]` of the `i`th spring of
    /// [`Tendons::springs`] (rung X.2): its index in the list, the joint
    /// springs' places skipped, so a refusal of a point spring names the
    /// entry the file holds.  `i` itself in a scene without a joint spring.
    #[must_use]
    pub fn spring_index(&self, i: usize) -> usize {
        let mut at = 0;
        let mut seen = 0;
        loop {
            if !self.joint_springs.iter().any(|j| j.index == at) {
                if seen == i {
                    return at;
                }
                seen += 1;
            }
            at += 1;
        }
    }
}

/// A spring on a body's joint (rung X.2, 1.14.0): a torsion spring on a
/// hinge, a living hinge's web, a linear spring on a slide's or a screw's
/// travel.  It acts on the body's own coordinate q (rad on a hinge or a
/// driven hinge, m on a slide or a screw, relative to the body's `parent`
/// when it has one): its moment (N m) or force (N) is `M = k (q - q0) + c
/// dq/dt`, positive wound past its rest toward +q, and the joint feels -M
/// (X.0's derivation, section e; `MuJoCo`'s joint `stiffness`, `springref`
/// and `damping`).  Its energy is `k (q - q0)^2 / 2`.  The tendon mode
/// refuses it by name until the step has its row (rung X.4).
#[derive(Clone, Debug, PartialEq)]
pub struct TendonJointSpring {
    /// Its name, unique among all the springs.
    pub name: String,
    /// Its place in the scene's `tendons.springs[]`.
    pub index: usize,
    /// The body whose joint it is on: one with a joint coordinate.
    pub joint: String,
    /// Its stiffness k (N m/rad on a hinge, N/m on a slide or a screw),
    /// >= 0, and > 0 unless it damps.
    pub stiffness: f64,
    /// Its damper's coefficient c (N m s/rad, or N s/m), >= 0 (default 0).
    pub damping: f64,
    /// How its rest is given.
    pub lay: JointSpringLay,
    /// Its travel's largest deflection from its rest, |q - q0| (rad or m),
    /// above zero, if the scene gives one (the owner's ruling 9 (a): a
    /// joint spring's `min_length` and `max_length` are refused): judged,
    /// not enforced, as a point spring's travel is.
    pub max_deflection: Option<f64>,
    /// Its coil's outer diameter (m), > 0, if given: drawn, not solved.
    pub diameter: Option<f64>,
    /// Its wire's diameter (m), > 0, if given: drawn and judged, not solved.
    pub wire_diameter: Option<f64>,
    /// Its active coils, > 0, if given: drawn, not solved.
    pub turns: Option<f64>,
    /// The colour the viewer draws it in, `#rrggbb`, if given.
    pub color: Option<String>,
    /// Whether the viewer draws it (rung AN.8, [`Looks::draw`]'s rule).
    pub draw: Option<bool>,
    /// How the viewer draws it (rung AN.9, [`SpringShape`]).
    pub shape: SpringShape,
}

/// How a joint spring's rest q0 is given (rung X.2; the owner's ruling 5:
/// both fields, refused together).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum JointSpringLay {
    /// Its moment or force at the lay, q = 0 (N m or N; positive wound past
    /// its rest toward +q, so it pushes toward -q; the default 0: laid at
    /// rest): q0 = -preload / k.
    Preload(f64),
    /// The rest coordinate q0 itself (rad or m).
    Rest(f64),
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
    /// Whether the route is closed (rung AB.2, 1.18.0: a belt): its last
    /// node joins its first, so it has no `end` and every node is an inner
    /// node, its segments one for each node.  Default false.  The tendon
    /// mode refuses a closed cord by name until the closed route is solved
    /// (rung AB.3).
    pub closed: bool,
    /// The colour the viewer can draw it in, `#rrggbb`, if the scene gives
    /// one (rung F.3, 1.7.0); a run's tension stays the viewer's default
    /// colouring.  No solver, check or output reads it.
    pub color: Option<String>,
    /// How it is drawn (rung AH.3): its `width`.
    pub looks: Looks,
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
    /// scene gives one: only on a segment whose two nodes are each an `end`
    /// or a `runner` (rung K.2; with no runner, the first node of a route
    /// of two `end`s, as 1.9.0 had it), refused by name anywhere else.
    pub twist: Option<Twist>,
    /// The runner this node is (rung K.2, 1.10.0), if its `type` is
    /// `runner`; its [`Node::kind`] is then a placeholder (see [`Runner`]),
    /// and [`Node::type_name`] is how to name the node.
    pub runner: Option<Runner>,
    /// Whether a `wrap` is toothed (rung AB.2, 1.18.0, ruling 3 (a)): a
    /// timing belt's pulley, on which the cord does not slip.  Default
    /// false; refused by name on any node but a `wrap`.  The tendon mode
    /// refuses `true` by name until the step holds such a wrap (rung AB.3).
    pub teeth: bool,
    /// How it is drawn (rung AH.3): a `wrap`'s `width` and `color`, a
    /// `drum`'s `length` and `color`; refused by name on any other node.
    pub looks: Looks,
}

impl Node {
    /// The node type as the scene names it: `runner` for a runner, else
    /// its kind's name ([`NodeKind::name`]).
    #[must_use]
    pub fn type_name(&self) -> &'static str {
        if self.runner.is_some() {
            "runner"
        } else {
            self.kind.name()
        }
    }
}

/// A runner (rung K.2, 1.10.0): a cord's inner node that is not fixed to a
/// point of its body but slides along a `cylinder` guide of it, its place
/// along the guide's axis (and its angle about it) the solver's unknowns
/// from rung K.3 on; a material point of the sleeve, the fabric not running
/// through it (K.0's ruling (d)).  It stands between two twisted segments,
/// or between a twisted segment and an `end`; its `point` is where it is
/// laid, projected onto the guide's axis.
///
/// It is a field of [`Node`] and not a [`NodeKind`] variant so that the
/// crates matching `NodeKind` exhaustively (the design check's routes, the
/// viewer's lay) build unchanged until the rungs that teach them the runner;
/// its node's `kind` is `End { normal: None }`, which nothing acts on: the
/// tendon model refuses a runner by name before it reads a kind (rung K.2),
/// and every check of a route here asks [`Node::type_name`].
#[derive(Clone, Debug, PartialEq)]
pub struct Runner {
    /// The guide's name: a `cylinder` guide of the node's body, the one
    /// guide of that body with this name.
    pub guide: String,
    /// The guide's cylinder, read from it (in the body's frame): its axis
    /// (not zero; made unit by what reads it), its point, its radius and
    /// its axial range `z0` to `z1` from the point, the runner's track.
    pub track: Track,
    /// The nodes of other cords the runner's pressure bears on (rung K.2,
    /// the owner's ruling 5 (a)): empty when it gives none.
    pub bears_on: Vec<BearsOn>,
}

/// A runner's track (rung K.2): a `cylinder` guide's numbers, in the
/// guide's body's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Track {
    /// The cylinder's axis (not zero).
    pub axis: [f64; 3],
    /// A point of the axis, where `z` is measured from (m).
    pub point: [f64; 3],
    /// The cylinder's radius (m), > 0.
    pub radius: f64,
    /// The track's start along the axis from `point` (m).
    pub z0: f64,
    /// Its end (m), at or past `z0`.
    pub z1: f64,
}

/// A node of another cord that a twisted segment's or a runner's pressure
/// on its core bears on (rung K.2, the owner's ruling 5 (a), `bears_on:
/// [{cable, node}]`): a `via` or a `wrap` on the same body, whose friction
/// gains the pressure as added normal force from rung K.3 on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BearsOn {
    /// The other cord's name.
    pub cable: String,
    /// The node's index in that cord's route (0 its first).
    pub node: usize,
}

/// A twisted segment's surface and lay (rung J.1, 1.9.0): the segment the
/// node starts runs as a helix of `radius` round `axis` through `point`,
/// twisted `turns` at the scene's pose.  The axis, the point and the radius
/// are a `cylinder` guide's in all but name (`bodies[].guides[]`: the same
/// names, the point's default and the `GUIDE` bound; the radius also > 0),
/// so that a later batch can let a twisted segment name a guide; the
/// segment's arithmetic takes them as the surface, not as constants of the
/// segment.  On a runner (rung K.2) they are its guide's, filled in from it
/// by the reader: a runner's twist does not give them.  The node's own `point` stays where the fibre is tied.  Rung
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
    /// The nodes of other cords the segment's pressure on its core bears
    /// on (rung K.2, the owner's ruling 5 (a)): empty when it gives none.
    pub bears_on: Vec<BearsOn>,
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
    /// A constant Coulomb drag (N on a slide or a screw's travel, N m on a
    /// hinge; default 0).
    pub drag: f64,
    /// A hinge thrust bearing's radius, or a screw's thread's mean radius
    /// (rung X.2: half its pitch diameter, from which its lead angle
    /// `atan(pitch / (2 pi radius))`) (m; default 0).
    pub radius: f64,
    /// A screw's thread's flank angle `alpha_n` in the plane normal to the
    /// thread (rad; rung X.2, the owner's ruling 2 (a)): its friction's
    /// effective coefficient is `mu / cos(alpha_n)`.  `None` (a square
    /// thread, 0) when not given; refused on a body that is not a screw.
    pub flank_angle: Option<f64>,
    /// The no-back law, if any.
    pub noback: Option<NoBack>,
    /// The duty capped by the joint's angle: rows [angle, cap out, cap in].
    pub duty_cap: Option<Vec<[f64; 3]>>,
    /// A hinge's pin radius (m, > 0; rung AA.2, 1.17.0): the radius its
    /// friction acts at against the pin's radial load, `mu pin_radius
    /// |R_perp|` beside the thrust bearing's `mu radius |R . a|`
    /// (AA.0-derive, section 4 C).  `None` when not given.
    pub pin_radius: Option<f64>,
    /// The joint's pin as the design check reads it (rung AA.2, 1.17.0; the
    /// owner's rulings 3 (a) and 4 (a)): its radius, material and the load
    /// it breaks at.  `None` when not given.
    pub pin: Option<JointPin>,
    /// A ball's viscous damping on its turn relative to its parent (N m
    /// s/rad; rung AC.4, 1.19.0, the owner's ruling 1 of 2026-12-07): a
    /// torque `-c w` on its three coordinates, `MuJoCo`'s joint `damping` on a
    /// ball.  `None` when not given; refused on a body that is not a ball
    /// (a hinge's or a slide's damper is a joint spring's,
    /// `tendons.springs[]` with `joint`).
    pub damping: Option<f64>,
    /// How it is drawn (rung AH.3): a screw's thread's `diameter` (ruling
    /// Q7 (a)); refused by name on a body that is not a screw.
    pub looks: Looks,
}

/// A joint's pin (`tendons.joints[].pin`, rung AA.2, 1.17.0): one object
/// `{radius, material, break_load, safety_factor}` (the owner's ruling 4
/// (a)), its overload fields mirroring a cord's (ruling 3 (a)).
#[derive(Clone, Debug, PartialEq)]
pub struct JointPin {
    /// The pin's radius (m, > 0).
    pub radius: f64,
    /// The pin's material, named in the friction table (`None`: not given).
    pub material: Option<String>,
    /// The radial (a hinge's) or normal (a slide's) load it breaks at (N,
    /// > 0), if given.
    pub break_load: Option<f64>,
    /// `break_load / safety_factor` is the pin's limit (default 1, >= 1).
    pub safety_factor: f64,
}

impl TendonJoint {
    /// The radius a hinge's friction acts at against its pin's radial load
    /// (rung AA.2): `pin_radius` when given, else the `pin`'s `radius`
    /// (one pin; the reader refuses the two given unequal).  `None` with
    /// neither.
    #[must_use]
    pub fn friction_pin_radius(&self) -> Option<f64> {
        self.pin_radius.or(self.pin.as_ref().map(|p| p.radius))
    }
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
    /// The rigid verdict (rung AI.3, 1.24.0's item 4; default false): a step
    /// whose rigid solve and rescue fail at the halving's floor stops the run,
    /// as before 1.24.0, and the regularized fallback is not tried; the stop
    /// names the setting and the fallback.  Read as `true` or `false` only.
    pub strict: bool,
}

/// Refuses a field of `o` that the format's table does not list for
/// `section` (`tendons.cables[]` ...), naming it and the section's
/// fields: the table is the one `docs/scene-format.md` is written from,
/// so what is refused is what the page does not list.
fn listed(o: &Obj, section: &str, what: &str) -> Result<(), SceneError> {
    // the table is keyed by version 19's paths (rung AN.7); this reader names the old ones,
    // and the old section's own fields are version 19's element lists by their old names
    if section == "tendons" {
        let names: Vec<&str> = crate::migrate::ELEMENTS
            .iter()
            .map(|(_, old)| *old)
            .chain(["settings"])
            .collect();
        return unlisted(o.kv, &o.path, &names, what);
    }
    let section = crate::migrate::rename_path(section);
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
#[expect(
    clippy::too_many_lines,
    reason = "each refusal with its adjustment (rung AK.9): the rules read in order, one place"
)]
fn node(
    v: &Json,
    path: Path,
    k: usize,
    last: usize,
    bodies: &[Body],
    cable: &str,
    closed: bool,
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
        Some(Json::Str(b)) if bodies.iter().any(|x| x.name == *b) => b.clone(),
        Some(x) => {
            return Err(SceneError::value(
                &o.at("body"),
                x,
                format!("the name of a body of the scene (cable {cable}, node {k})"),
            )
            .adjusted(format!(
                "replace `body` with the name of one of the scene's bodies: {}",
                names_of_bodies(bodies)
            )));
        }
        None => {
            return Err(SceneError::missing(
                &o.at("body"),
                "the name of a body of the scene",
            ));
        }
    };
    closed_node(&o, t, closed)?;
    // a closed route has no ends (rung AB.2): its first and last nodes are inner nodes
    let end = !closed && (k == 0 || k == last);
    if end && !matches!(t, "end" | "drum") {
        return Err(SceneError::new(
            &o.at("type"),
            format!("{t:?} at an end of the route"),
            "'end' or 'drum' at a route's end",
            "make the route's first and last nodes an 'end' or a 'drum', or move this node inside \
             the route",
        ));
    }
    if !end && !matches!(t, "via" | "wrap" | "runner") {
        return Err(SceneError::new(
            &o.at("type"),
            format!("{t:?} inside the route"),
            "'via', 'wrap' or 'runner' inside a route",
            format!(
                "change `type` to 'via', 'wrap' or 'runner', or move this {t} node to an end of the \
                 route"
            ),
        ));
    }
    runner_only(&o, t)?;
    if matches!(t, "wrap" | "drum") && !(positive(&o, "radius")? > 0.0) {
        return Err(SceneError::new(
            &o.at("radius"),
            o.get("radius").map_or("nothing".to_string(), Json::brief),
            format!("a {t}'s radius > 0"),
            format!("give the {t} a `radius` above 0 (m): the radius the cord wraps at"),
        ));
    }
    let point = o.vec3("point")?;
    // n.get("material", b.material): a null would look up the friction table for None, which
    // has no entry, and give mu 0 silently - refused here instead of read as "the body's"
    let material = o.string_strict("material")?;
    let runner = (t == "runner")
        .then(|| runner(&o, &body, bodies))
        .transpose()?;
    let kind = match t {
        "end" => NodeKind::End {
            normal: o.vec3_opt("normal")?,
        },
        // a runner's placeholder kind ([`Runner`]): what reads a kind never sees a runner
        "runner" => NodeKind::End { normal: None },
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
    let twist = node_twist(&o, t, k, last, runner.as_ref().map(|r| r.track))?;
    let teeth = node_teeth(&o, t)?;
    Ok(Node {
        body,
        point,
        material,
        kind,
        twist,
        runner,
        teeth,
        looks: node_looks(&o, t)?,
    })
}

/// A node's display fields and the node types that may give each (rung
/// AH.3, 1.23.0): a `wrap`'s sheave `width`, a `drum`'s barrel `length`,
/// and the `color` of either.
const NODE_LOOKS: [(&str, &[&str]); 4] = [
    ("width", &["wrap"]),
    ("length", &["drum"]),
    ("color", &["wrap", "drum"]),
    // rung AN.8: whether the sheave or the barrel is drawn
    ("draw", &["wrap", "drum"]),
];

/// A node's display fields (rung AH.3, 1.23.0, [`NODE_LOOKS`]), each
/// refused by name on a node of a type `t` that does not draw it (an `end`,
/// a `via` or a `runner` has no sheave or barrel to size or colour).
fn node_looks(o: &Obj, t: &str) -> Result<Looks, SceneError> {
    // "an end node", "a via node" (AH.3's verifier's note 3: the refusal read "a end node")
    let a = if t.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    };
    for (key, types) in NODE_LOOKS {
        if !types.contains(&t)
            && let Some(x) = o.get(key)
        {
            return Err(SceneError::new(
                &o.at(key),
                format!("{}, on {a} {t:?} node", x.brief()),
                format!(
                    "no {key} on {a} {t} node: a {} node's only",
                    types.join(" or a ")
                ),
                format!(
                    "remove `{key}` from this node, or change its `type` to {}",
                    types
                        .iter()
                        .map(|t| format!("'{t}'"))
                        .collect::<Vec<_>>()
                        .join(" or ")
                ),
            ));
        }
    }
    looks_of(o, &["width", "length", "color"])
}

/// The display fields `keys` of the element `o` (rung AH.3, 1.23.0): each
/// absent `None`, null refused as every optional field of the tendons
/// section's is ([`Obj::strict`]), a length a number, a count an integer, a
/// colour one [`crate::is_color`] takes.  Their bounds are the validator's
/// (`DISPLAY_LENGTH`, `TEETH`, `PITCH_RADIUS`).  A key not in `keys` is
/// left `None` (the element does not have it: its section's table refuses
/// it before this is called).
pub(crate) fn looks_of(o: &Obj, keys: &[&str]) -> Result<Looks, SceneError> {
    let has = |k: &str| keys.contains(&k);
    let length = |k: &str| -> Result<Option<f64>, SceneError> {
        if has(k) { o.f64_strict(k) } else { Ok(None) }
    };
    let count = |k: &str| -> Result<Option<i64>, SceneError> {
        if has(k) { o.int_strict(k) } else { Ok(None) }
    };
    Ok(Looks {
        color: if has("color") { color_strict(o)? } else { None },
        width: length("width")?,
        length: length("length")?,
        diameter: length("diameter")?,
        depth: length("depth")?,
        size: length("size")?,
        face_width: length("face_width")?,
        teeth_a: count("teeth_a")?,
        teeth_b: count("teeth_b")?,
        pitch_radius_a: None,
        pitch_radius_b: None,
        // rung AN.8: every element that reads its looks may say whether it is drawn
        draw: o.bool_strict("draw")?,
    })
}

/// A node's `teeth` (rung AB.2, 1.18.0, ruling 3 (a)): a wrap's alone,
/// refused on any other node of type `t` (given there, false or true, it
/// would be read by nothing).
fn node_teeth(o: &Obj, t: &str) -> Result<bool, SceneError> {
    if t != "wrap"
        && let Some(x) = o.get("teeth")
    {
        return Err(SceneError::new(
            &o.at("teeth"),
            format!("{}, on {} {t:?}", x.brief(), article(t)),
            "`teeth` on a 'wrap' only (a toothed pulley the cord does not slip on)",
            "remove `teeth` from this node, or change its `type` to 'wrap'",
        ));
    }
    o.bool_or("teeth", false)
}

/// What a closed cord's node may not be or hold (rung AB.2, 1.18.0; AB.0's
/// derivation, section 5): the route has no ends, so an `end` or a `drum`
/// (an end's node) is refused at its `type`; a `runner`, a `twist` and a
/// node's `bears_on` belong to a twisted sleeve, whose segments run between
/// ends, so each is refused at its field.  Checked before the open route's
/// placement rules, so a closed cord's node is refused in a closed cord's
/// words.  An open cord's node (`closed` false) passes.
fn closed_node(o: &Obj, t: &str, closed: bool) -> Result<(), SceneError> {
    if !closed {
        return Ok(());
    }
    if matches!(t, "end" | "drum" | "runner") {
        let why = if t == "runner" {
            "a runner is a point of a twisted sleeve, whose segments run between ends"
        } else {
            "a closed cord has no ends: its last node joins its first"
        };
        return Err(SceneError::new(
            &o.at("type"),
            format!("{} {t:?} on a closed cord", article(t)),
            format!("'via' or 'wrap' on a closed cord ({why})"),
            "change `type` to 'via' or 'wrap', or open the cord (`closed` false) to give it ends",
        ));
    }
    for key in ["twist", "bears_on"] {
        if let Some(x) = o.get(key) {
            return Err(SceneError::new(
                &o.at(key),
                format!("{}, on a closed cord", x.brief()),
                format!(
                    "no `{key}` on a closed cord (a twist and the pressure it bears are a \
                     twisted sleeve's, whose segments run between ends)"
                ),
                format!(
                    "remove `{key}` from this node, or open the cord (`closed` false) to twist it"
                ),
            ));
        }
    }
    Ok(())
}

/// A runner's two fields (rung K.2), `guide` and a node's `bears_on`, are a
/// runner's only: on a node of another type `t` they would be read by
/// nothing, so they are refused by name rather than kept.
fn runner_only(o: &Obj, t: &str) -> Result<(), SceneError> {
    if t == "runner" {
        return Ok(());
    }
    for (key, what) in [
        (
            "guide",
            "a `guide` on a runner only (the guide it slides along)",
        ),
        (
            "bears_on",
            "a node's `bears_on` on a runner only (a twisted segment gives it in its `twist`)",
        ),
    ] {
        if let Some(x) = o.get(key) {
            return Err(SceneError::new(
                &o.at(key),
                format!("{}, on {t:?}", x.brief()),
                what,
                format!("remove `{key}` from this node, or change its `type` to 'runner'"),
            ));
        }
    }
    Ok(())
}

/// A runner node's own fields (rung K.2): its guide's track, its
/// `bears_on`.
fn runner(o: &Obj, body: &str, bodies: &[Body]) -> Result<Runner, SceneError> {
    let (guide, track) = runner_track(o, body, bodies)?;
    Ok(Runner {
        guide,
        track,
        bears_on: bears_on(o)?,
    })
}

/// The guides of body `b` named `name`.
fn guides_named<'b>(b: &'b Body, name: &str) -> Vec<&'b Guide> {
    b.guides
        .iter()
        .filter(|g| g.name.as_deref() == Some(name))
        .collect()
}

/// A runner's `guide` (rung K.2) and the track read from it, refused by
/// name when the name is missing, when no guide of the runner's body has it
/// (naming the body that has, when another does), when several of its
/// body's guides share it, and when the guide is not a `cylinder` (a `bore`
/// is touched from inside: not a sleeve's core).
fn runner_track(o: &Obj, body: &str, bodies: &[Body]) -> Result<(String, Track), SceneError> {
    let at = o.at("guide");
    let name = match o.get("guide") {
        Some(Json::Str(g)) => g.clone(),
        Some(x) => {
            return Err(SceneError::value(
                &at,
                x,
                format!("the name of a cylinder guide of body {body} (a runner's track)"),
            )
            .adjusted(format!(
                "replace `guide` with the name of one of body {body}'s cylinder guides: {}",
                names_of_guides(bodies, body)
            )));
        }
        None => {
            return Err(SceneError::missing(
                &at,
                format!("the name of a cylinder guide of body {body} (a runner's track)"),
            )
            .adjusted(format!(
                "add the field `guide`: the name of one of body {body}'s cylinder guides: {}",
                names_of_guides(bodies, body)
            )));
        }
    };
    let own: Vec<&Guide> = bodies
        .iter()
        .find(|b| b.name == body)
        .map(|b| guides_named(b, &name))
        .unwrap_or_default();
    let Some(g) = own.first() else {
        let expected = format!(
            "the name of a cylinder guide of the runner's body {body} (a runner slides along its \
             own body's guide; {body}'s guides: {})",
            names_of_guides(bodies, body)
        );
        let adjust = format!(
            "name one of body {body}'s cylinder guides ({}), or add a cylinder guide named \
             {name:?} to body {body}",
            names_of_guides(bodies, body)
        );
        return Err(
            match bodies.iter().find(|b| !guides_named(b, &name).is_empty()) {
                Some(other) => SceneError::new(
                    &at,
                    format!("{name:?}, a guide of body {}, another body", other.name),
                    expected,
                    adjust,
                ),
                None => SceneError::new(
                    &at,
                    format!("{name:?}, which no guide is named"),
                    expected,
                    adjust,
                ),
            },
        );
    };
    if own.len() > 1 {
        return Err(SceneError::new(
            &at,
            format!("{name:?}, the name of {} guides of body {body}", own.len()),
            "the name of one cylinder guide (a runner's track is one cylinder)",
            format!("rename all but one of body {body}'s guides named {name:?}"),
        ));
    }
    match g.shape {
        Shape::Cylinder {
            inside: false,
            axis,
            radius,
            z0,
            z1,
            ..
        } => Ok((
            name,
            Track {
                axis,
                point: g.point,
                radius,
                z0,
                z1,
            },
        )),
        _ => Err(SceneError::new(
            &at,
            format!("{name:?}, {} {} guide", article(g.kind()), g.kind()),
            RUNNER_GUIDE,
            format!(
                "name a cylinder guide of body {body} ({}), or make guide {name:?} a cylinder \
                 touched from outside",
                names_of_guides(bodies, body)
            ),
        )),
    }
}

/// What a runner's guide must be (rung K.2), as a refusal says it: the
/// first release's runner slides along a cylinder; another kind of guide
/// (a cone, a drum's helix, a face) would be a second track, the batch's
/// "Out".
const RUNNER_GUIDE: &str = "a cylinder guide (a runner slides along a cylinder; no other kind of \
                            guide is a runner's track)";

/// The article a refusal puts before a kind's name (`an edge`, `a via`).
fn article(word: &str) -> &'static str {
    if word.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    }
}

/// The names of the scene's bodies, in words, for an adjustment.
fn names_of_bodies(bodies: &[Body]) -> String {
    let names: Vec<&str> = bodies.iter().map(|b| b.name.as_str()).collect();
    offered_bodies(&names)
}

/// The scene's body names `names` offered by an adjustment (`"Top", "Load"`), or, in a scene
/// with none, what to do first (rung AK.10, AK.9's verifier's note 5: "...: none" pointed at
/// nothing to name).
pub(crate) fn offered_bodies(names: &[&str]) -> String {
    if names.is_empty() {
        "the scene has none: add the body to `bodies` first".into()
    } else {
        quoted(names)
    }
}

/// The names `names`, each quoted, in words, for an adjustment.
fn quoted(names: &[&str]) -> String {
    if names.is_empty() {
        "none".into()
    } else {
        names
            .iter()
            .map(|n| format!("{n:?}"))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// The named guides of body `body`, in words, for a refusal.
fn names_of_guides(bodies: &[Body], body: &str) -> String {
    let names: Vec<String> = bodies
        .iter()
        .filter(|b| b.name == body)
        .flat_map(|b| &b.guides)
        .filter_map(|g| g.name.as_ref().map(|n| format!("{n:?} ({})", g.kind())))
        .collect();
    if names.is_empty() {
        "none named".into()
    } else {
        names.join(", ")
    }
}

/// A `bears_on` list (rung K.2, the owner's ruling 5 (a)): `[{cable,
/// node}]`, each item's two fields required, `node` an index from 0; empty
/// when left out, null refused as every optional field of the section's
/// is.  What it names is checked by [`bears_on_resolved`] once every cord
/// is read.
fn bears_on(o: &Obj) -> Result<Vec<BearsOn>, SceneError> {
    if o.strict("bears_on")?.is_none() {
        return Ok(Vec::new());
    }
    let section = format!("{}.bears_on[]", o.path.pattern());
    o.list("bears_on", "nodes of other cords {cable, node}")?
        .into_iter()
        .map(|(p, v)| {
            let x = Obj::of(v, p, "a node of another cord {cable, node}")?;
            listed(&x, &section, "bears_on item")?;
            let cable = x.string("cable")?;
            let node = int(
                x.req("node", "the node's index in the cord's route, from 0")?,
                &x.at("node"),
            )?;
            let node = usize::try_from(node).map_err(|_| {
                SceneError::new(
                    &x.at("node"),
                    node.to_string(),
                    "the node's index in the cord's route, from 0",
                    "set `node` to the index of a node of that cord, counting its first node as 0",
                )
            })?;
            Ok(BearsOn { cable, node })
        })
        .collect()
}

/// A node's `twist` (rung J.1), refused by name unless the node is an
/// `end` or a `runner` (rung K.2) and not the route's last (the segment's
/// other node is checked by `cable`, once every node is read).  On a
/// runner, `track` is its guide's cylinder, the twist's surface.
fn node_twist(
    o: &Obj,
    t: &str,
    k: usize,
    last: usize,
    track: Option<Track>,
) -> Result<Option<Twist>, SceneError> {
    match o.strict("twist")? {
        None => Ok(None),
        Some(v) => {
            if k == last || !matches!(t, "end" | "runner") {
                let place = if k == last {
                    format!("a twist on the route's last node, {t:?}")
                } else {
                    format!("a twist on {t:?}, node {k} of the route")
                };
                let adjust = if k == last {
                    "move the `twist` to the node before, the segment's first".to_string()
                } else {
                    format!(
                        "remove the `twist` from this {t} node, or put it on an 'end' or a \
                         'runner' that starts the twisted segment"
                    )
                };
                return Err(SceneError::new(&o.at("twist"), place, TWIST_PLACE, adjust));
            }
            Ok(Some(twist(v, o.at("twist"), track)?))
        }
    }
}

/// Where a twist may stand (rung J.1, 1.9.0; rung K.2 adds the runner), as
/// a refusal says it: a segment whose two nodes are each an `end` or a
/// `runner` (a twisted segment beside a `via`, a `wrap` or a `drum` is the
/// goal's "Out"); with no runner, that is the first node of a route of two
/// ends, 1.9.0's only place.
const TWIST_PLACE: &str = "a twist on a segment whose two nodes are each an 'end' or a \
                           'runner' (the twisted node and the next: the first node of a route \
                           of two 'end' nodes, or a segment beside a runner)";

/// Where a runner may stand (rung K.2), as a refusal says it.
const RUNNER_PLACE: &str = "a runner between two twisted segments, or between a twisted segment \
                            and an 'end' (a runner is a point of a twisted sleeve)";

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
fn twist(v: &Json, path: Path, track: Option<Track>) -> Result<Twist, SceneError> {
    let o = Obj::of(
        v,
        path,
        "a twist {radius, axis, turns, point, max_stretch, bears_on}",
    )?;
    listed(&o, "tendons.cables[].nodes[].twist", "twist")?;
    // a runner's twist lies on its guide (rung K.2): the cylinder is the guide's, not given again
    if let Some(track) = track {
        for key in ["radius", "axis", "point"] {
            if let Some(x) = o.get(key) {
                return Err(SceneError::new(
                    &o.at(key),
                    format!("{}, on a runner's twist", x.brief()),
                    "a runner's twist without a radius, an axis or a point: it lies on the \
                     runner's guide, whose cylinder they are",
                    format!(
                        "remove `{key}` from the twist; to change the cylinder, change the \
                         runner's guide"
                    ),
                ));
            }
        }
        return Ok(Twist {
            radius: track.radius,
            turns: o.f64_strict("turns")?.unwrap_or(0.0),
            axis: track.axis,
            point: track.point,
            max_stretch: o.f64_strict("max_stretch")?,
            bears_on: bears_on(&o)?,
        });
    }
    let radius = o.f64("radius")?;
    if !(radius > 0.0) {
        return Err(SceneError::new(
            &o.at("radius"),
            radius.to_string(),
            "a twist's radius > 0 (m)",
            "set `radius` above 0 (m): the radius of the core the cords twist round",
        ));
    }
    let axis = o.vec3("axis")?;
    if !(axis.iter().map(|x| x * x).sum::<f64>() > 0.0) {
        return Err(SceneError::new(
            &o.at("axis"),
            format!("{axis:?}, a zero vector"),
            "a direction (not zero)",
            "give `axis` a direction along the twist's core, e.g. [0, 0, 1]",
        ));
    }
    Ok(Twist {
        radius,
        turns: o.f64_strict("turns")?.unwrap_or(0.0),
        axis,
        point: o.vec3_strict("point")?.unwrap_or([0.0; 3]),
        max_stretch: o.f64_strict("max_stretch")?,
        bears_on: bears_on(&o)?,
    })
}

/// The places a route gives its twists and its runners (rungs J.1 and
/// K.2), once every node is read (`node` has checked each node alone: a
/// twist on an `end` or a `runner` that is not the route's last, a runner
/// inside the route): a twisted segment's next node is an `end` or a
/// `runner`, and a runner stands between two twisted segments, or between
/// a twisted segment and an `end`.  Each refused by name at the node.
fn route_places(nodes: &[Node], paths: &[Path]) -> Result<(), SceneError> {
    let kinds = || {
        let kinds: Vec<&str> = nodes.iter().map(Node::type_name).collect();
        format!("a route of {} nodes ({})", nodes.len(), kinds.join(", "))
    };
    for (k, n) in nodes.iter().enumerate() {
        if n.twist.is_some() {
            let next = nodes[k + 1].type_name();
            if !matches!(next, "end" | "runner") {
                return Err(SceneError::new(
                    &paths[k].key("twist"),
                    format!(
                        "a twist on node {k} to node {}, a {next}, of {}",
                        k + 1,
                        kinds()
                    ),
                    TWIST_PLACE,
                    format!(
                        "make node {} an 'end' or a 'runner', or remove the `twist` from node {k}",
                        k + 1
                    ),
                ));
            }
        }
    }
    for (k, n) in nodes.iter().enumerate() {
        if n.runner.is_none() {
            continue;
        }
        // `node` has refused a runner at either end of the route
        let (prev, next) = (&nodes[k - 1], &nodes[k + 1]);
        let (before, after) = (prev.twist.is_some(), n.twist.is_some());
        let side = |twisted: bool, other: &Node| {
            if twisted {
                "a twisted segment".to_string()
            } else {
                format!(
                    "an untwisted segment to its {} neighbour",
                    other.type_name()
                )
            }
        };
        let held = (before || prev.type_name() == "end") && (after || next.type_name() == "end");
        if !(held && (before || after)) {
            return Err(SceneError::new(
                &paths[k].key("type"),
                format!(
                    "a runner between {} and {}, of {}",
                    side(before, prev),
                    side(after, next),
                    kinds()
                ),
                RUNNER_PLACE,
                "give a `twist` to the runner's segments that are not beside an 'end', or change \
                 this node's `type` to 'via'",
            ));
        }
    }
    Ok(())
}

/// Every `bears_on` of every cord (rung K.2, the owner's ruling 5 (a)),
/// once every cord is read: each names another cord of the section and a
/// node of its route by index, a `via` or a `wrap` (a node whose friction
/// the pressure adds to) on the same body as the node it is given on (the
/// twisted segment's first node, or the runner), and each such node once
/// for that node.  Each refused by name at the item's field.
#[expect(
    clippy::too_many_lines,
    reason = "each refusal with its adjustment (rung AK.9): the rules read in order, one place"
)]
fn bears_on_resolved(cables: &[TendonCable], paths: &[Path]) -> Result<(), SceneError> {
    for (c, cp) in cables.iter().zip(paths) {
        for (k, n) in c.nodes.iter().enumerate() {
            let np = cp.key("nodes").item(k, Some(&n.body));
            let lists = [
                (np.key("twist"), n.twist.as_ref().map(|w| &w.bears_on)),
                (np.clone(), n.runner.as_ref().map(|r| &r.bears_on)),
            ];
            for (at, list) in lists {
                let Some(list) = list else { continue };
                for (j, b) in list.iter().enumerate() {
                    let ip = at.key("bears_on").item(j, None);
                    let Some(other) = cables.iter().find(|x| x.name == b.cable) else {
                        let names: Vec<&str> = cables
                            .iter()
                            .filter(|x| x.name != c.name)
                            .map(|x| x.name.as_str())
                            .collect();
                        return Err(SceneError::new(
                            &ip.key("cable"),
                            format!("{:?}, which no cord is named", b.cable),
                            format!(
                                "the name of another cord of the scene ({})",
                                if names.is_empty() {
                                    "it has none".to_string()
                                } else {
                                    names.join(", ")
                                }
                            ),
                            if names.is_empty() {
                                format!("add a cord named {:?} to bear on", b.cable)
                            } else {
                                format!(
                                    "set `cable` to one of {}, or add a cord named {:?}",
                                    names.join(", "),
                                    b.cable
                                )
                            },
                        ));
                    };
                    if other.name == c.name {
                        return Err(SceneError::new(
                            &ip.key("cable"),
                            format!("{:?}, the cord the pressure is on", b.cable),
                            "another cord's node (a cord's pressure bears on what runs inside \
                             it, not on its own route)",
                            format!(
                                "set `cable` to the cord that runs inside {:?}, or remove this item",
                                c.name
                            ),
                        ));
                    }
                    open_bearing(other, &ip)?;
                    let Some(target) = other.nodes.get(b.node) else {
                        return Err(SceneError::new(
                            &ip.key("node"),
                            format!(
                                "{}, past the {} nodes of cord {}",
                                b.node,
                                other.nodes.len(),
                                other.name
                            ),
                            format!(
                                "a node of cord {}, by its index in the route: 0 to {}",
                                other.name,
                                other.nodes.len() - 1
                            ),
                            format!("set `node` to an index from 0 to {}", other.nodes.len() - 1),
                        ));
                    };
                    if target.body != n.body {
                        return Err(SceneError::new(
                            &ip.key("node"),
                            format!(
                                "node {} of cord {}, on body {}",
                                b.node, other.name, target.body
                            ),
                            format!(
                                "a node on body {}, the body the pressure is on (the node it is \
                                 given on)",
                                n.body
                            ),
                            format!(
                                "set `node` to a via or wrap of cord {} on body {}, or remove this \
                                 item",
                                other.name, n.body
                            ),
                        ));
                    }
                    if !matches!(target.type_name(), "via" | "wrap") {
                        return Err(SceneError::new(
                            &ip.key("node"),
                            format!(
                                "node {} of cord {}, {} {}",
                                b.node,
                                other.name,
                                article(target.type_name()),
                                target.type_name()
                            ),
                            "a via or a wrap (a node whose friction the pressure adds to)",
                            format!(
                                "set `node` to the index of a via or a wrap of cord {}",
                                other.name
                            ),
                        ));
                    }
                    if list[..j].contains(b) {
                        return Err(SceneError::new(
                            &ip,
                            format!("node {} of cord {}, a second time", b.node, other.name),
                            "each node once in a bears_on",
                            "remove this item: the node is already listed",
                        ));
                    }
                }
            }
        }
    }
    Ok(())
}

/// A `bears_on` naming a node of the cord `other`, refused at `ip`'s
/// `cable` when `other` is closed (rung AB.2): a closed cord holds no
/// twisted sleeve's bearing, its nodes' friction being the belt's grip on
/// its pulleys alone.
fn open_bearing(other: &TendonCable, ip: &Path) -> Result<(), SceneError> {
    if other.closed {
        return Err(SceneError::new(
            &ip.key("cable"),
            format!("{:?}, a closed cord", other.name),
            "an open cord's node (no `bears_on` on a closed cord: a belt's grip on its pulleys \
             is its tension's alone)",
            format!(
                "remove this item, or open cord {:?} (`closed` false)",
                other.name
            ),
        ));
    }
    Ok(())
}

#[expect(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "a negated comparison fails NaN too, as the Python rule (not x > y) does"
)]
#[expect(
    clippy::too_many_lines,
    reason = "each refusal with its adjustment (rung AK.9): the rules read in order, one place"
)]
fn cable(v: &Json, path: Path, bodies: &[Body]) -> Result<TendonCable, SceneError> {
    let o = Obj::of(v, path, "a cord {name, EA, diameter, nodes, ...}")?;
    listed(&o, "tendons.cables[]", "cord")?;
    let name = o.string("name")?;
    // a belt (rung AB.2, 1.18.0): read before the route, whose rules it changes
    let closed = o.bool_or("closed", false)?;
    let raw_nodes = o.list("nodes", "nodes")?;
    if closed && raw_nodes.len() < 2 {
        return Err(SceneError::new(
            &o.at("nodes"),
            format!("{} node(s) on a closed cord", raw_nodes.len()),
            "a closed cord's route of at least two nodes (a belt round two pulleys at least)",
            "give `nodes` at least two entries, a 'wrap' for each pulley",
        ));
    }
    if raw_nodes.len() < 2 {
        return Err(SceneError::new(
            &o.at("nodes"),
            format!("{} node(s)", raw_nodes.len()),
            "a route of at least two nodes",
            "give `nodes` at least two entries, an end at each side",
        ));
    }
    let last = raw_nodes.len() - 1;
    let paths: Vec<Path> = raw_nodes.iter().map(|(p, _)| p.clone()).collect();
    let nodes = raw_nodes
        .into_iter()
        .enumerate()
        .map(|(k, (p, n))| node(n, p, k, last, bodies, &name, closed))
        .collect::<Result<Vec<_>, _>>()?;
    route_places(&nodes, &paths)?;
    for key in ["EA", "diameter"] {
        if !(positive(&o, key)? > 0.0) {
            return Err(SceneError::new(
                &o.at(key),
                o.get(key).map_or("nothing".into(), Json::brief),
                format!("{key} > 0"),
                // a number's bound says where it goes, the sign or a x1000 slip named (rung AK.10,
                // AK.9's verifier's note 5: "-5" was told "above 0", which the bound then refused);
                // the bound's two ends, "set `EA` between 1e-3 and 1e9 N" (rung AK.13b)
                if key == "EA" {
                    crate::validate::EA.between(key, o.get(key).and_then(Json::as_f64))
                } else {
                    crate::validate::DIAMETER.between(key, o.get(key).and_then(Json::as_f64))
                },
            ));
        }
    }
    if o.get("slack").is_some_and(Json::truthy) && o.get("pretension").is_some_and(Json::truthy) {
        return Err(SceneError::new(
            &o.at("slack"),
            "both slack and pretension",
            "laid either at a pretension or slack, not both",
            "remove `slack` or `pretension`",
        ));
    }
    // a closed cord's length comes from how it is laid (rung AB.2, ruling 4 (a)): with neither
    // field it would be laid at its route's length by default, which a belt is only when its
    // maker says so, `"slack": 0`; null is neither given (the field's `or 0` reading)
    if closed && o.some("pretension").is_none() && o.some("slack").is_none() {
        return Err(SceneError::new(
            &o.at("closed"),
            "a closed cord with neither pretension nor slack",
            "a closed cord laid at a `pretension` (N) or a `slack` (m): a belt's initial \
             tension or its length; `\"slack\": 0` lays it at its route's length",
            "add a `pretension` (N) or a `slack` (m), e.g. `\"slack\": 0`",
        ));
    }
    // a closed route's segments are one for each node, the last from the last node back to the
    // first (AB.0's derivation, section 5); an open route's one fewer
    let segments = if closed { nodes.len() } else { nodes.len() - 1 };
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
                    format!("give `pretension` {segments} tensions, or one number for all"),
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
        closed,
        color: color_strict(&o)?,
        // rung AH.3 (1.23.0, ruling Q6 (a)): every cord may give its width
        looks: looks_of(&o, &["width"])?,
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
#[expect(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "a negated comparison refuses NaN too"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one field a line, read down in the order the format page states them (rung AH.3's \
              display fields took it past the lint's 100)"
)]
fn joint(v: &Json, path: Path, all: &[Body]) -> Result<TendonJoint, SceneError> {
    let names: Vec<&str> = all.iter().map(|b| b.name.as_str()).collect();
    let bodies = names.as_slice();
    let o = Obj::of(v, path, "a joint {body, parent, mu, ...}")?;
    listed(&o, "tendons.joints[]", "joint entry")?;
    let known = |key: &str, x: Option<&Json>| match x {
        Some(Json::Str(b)) if bodies.contains(&b.as_str()) => Ok(b.clone()),
        Some(x) => Err(
            SceneError::value(&o.at(key), x, "the name of a body of the scene").adjusted(format!(
                "replace `{key}` with the name of one of the scene's bodies: {}",
                offered_bodies(bodies)
            )),
        ),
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
                return Err(SceneError::value(&o.at("duty_cap"), t, what).adjusted(
                    "order `duty_cap`'s rows by increasing angle, each angle once, and raise \
                     any cap below 0 to 0 or more",
                ));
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
            "set `drag` to 0 or more",
        ));
    }
    // a slide reads float(j["mu"]) whenever the key is there, so null is refused
    let mu = o.f64_strict("mu")?;
    let radius = or_zero(&o, "radius")?;
    // a screw's thread (rung X.2, 1.14.0): its flank angle on a screw only, and a mu given with
    // the thread's mean radius, without which its lead angle is not known
    let kind = all.iter().find(|b| b.name == body).map(|b| b.kind);
    let flank_angle = o.f64_strict("flank_angle")?;
    if kind != Some(Kind::Screw) {
        if let Some(a) = flank_angle {
            return Err(SceneError::new(
                &o.at("flank_angle"),
                format!(
                    "{a} on body {body}, a {} body",
                    kind.map_or("?", Kind::name)
                ),
                "no flank_angle: a screw's thread only (the body's `kind` \"screw\")",
                format!("remove `flank_angle`, or make body {body}'s `kind` \"screw\""),
            ));
        }
    } else if let Some(m) = mu
        && !(radius > 0.0)
    {
        return Err(SceneError::new(
            &o.at("radius"),
            match o.get("radius") {
                None => format!("nothing, beside mu {m}"),
                Some(r) => format!("{}, beside mu {m}", r.brief()),
            },
            "the thread's mean radius > 0 (m; half its pitch diameter) beside a screw's mu: its \
             lead angle, atan(pitch / (2 pi radius)), sets the thread's friction",
            "set `radius` to the thread's mean radius (m), above 0, or remove `mu`",
        ));
    }
    let (pin_radius, pin) = joint_pin(&o, &body, kind)?;
    let damping = joint_damping(&o, &body, kind)?;
    let looks = joint_looks(&o, &body, kind)?;
    Ok(TendonJoint {
        body,
        parent,
        friction: o.get("friction").is_none_or(Json::truthy),
        mu,
        drag,
        radius,
        flank_angle,
        noback,
        duty_cap,
        pin_radius,
        pin,
        damping,
        looks,
    })
}

/// A joint's display fields (rung AH.3, 1.23.0, the owner's ruling Q7
/// (a)): a screw's thread's drawn `diameter`, beside its mean `radius`; a
/// screw's alone, refused by name on any other kind (on a hinge or a slide
/// it would size nothing drawn).
fn joint_looks(o: &Obj, body: &str, kind: Option<Kind>) -> Result<Looks, SceneError> {
    // rung AN.8: a joint entry's `draw` switches its screw's thread, so it is a screw's alone too
    for key in ["diameter", "draw"] {
        if kind != Some(Kind::Screw)
            && let Some(x) = o.get(key)
        {
            return Err(SceneError::new(
                &o.at(key),
                format!(
                    "{} on body {body}, a {} body",
                    x.brief(),
                    kind.map_or("?", Kind::name)
                ),
                format!("no {key}: a screw's thread only (the body's `kind` \"screw\")"),
                format!("remove `{key}`, or make body {body}'s `kind` \"screw\""),
            ));
        }
    }
    looks_of(o, &["diameter"])
}

/// A ball's `damping` on its turn (rung AC.4, 1.19.0, the owner's ruling
/// 1 of 2026-12-07): a ball's alone, the one joint whose turn the step
/// damps, refused by name on any other kind (a hinge's or a slide's damper
/// is a joint spring's); its range is rule 3's (`validate.rs`:
/// `JOINT_DAMPING`).
fn joint_damping(o: &Obj, body: &str, kind: Option<Kind>) -> Result<Option<f64>, SceneError> {
    let damping = o.f64_strict("damping")?;
    if let Some(c) = damping
        && kind != Some(Kind::Ball)
    {
        return Err(SceneError::new(
            &o.at("damping"),
            format!(
                "{c} on body {body}, a {} body",
                kind.map_or("?", Kind::name)
            ),
            "no damping: a ball's turn only (the body's `kind` \"ball\"); a hinge's or a \
             slide's damper is a joint spring's (`springs[]` with `joint`)",
            format!(
                "remove `damping`, and damp body {body}'s joint with a spring in \
                 `springs[]` that names it in `joint`"
            ),
        ));
    }
    Ok(damping)
}

/// A joint's `pin_radius` and `pin` (rung AA.2, 1.17.0), each refused by
/// name: a radius at or below 0, a `break_load` at or below 0, a
/// `safety_factor` below 1, an unlisted field of the pin, a pin on a body
/// with no joint (`fixed` or `free`) or on a screw (the design check reads
/// a hinge's radial or a slide's normal reaction), a `pin_radius` on a body
/// that is not a hinge, a ball, a cylindrical or a universal (rung AC.6),
/// and the two radii given unequal (one pin).  The
/// sizes are rule 3's (`validate.rs`: `RADIUS`, `BREAK_LOAD`, `SAFETY_FACTOR`).
#[expect(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "a negated comparison refuses NaN too"
)]
fn joint_pin(
    o: &Obj,
    body: &str,
    kind: Option<Kind>,
) -> Result<(Option<f64>, Option<JointPin>), SceneError> {
    let kind_name = kind.map_or("?", Kind::name);
    let positive_radius = |p: &Path, r: f64, what: &str| {
        if r > 0.0 {
            Ok(())
        } else {
            Err(SceneError::new(
                p,
                r.to_string(),
                what,
                format!("set `{}` above 0 (m)", p.name()),
            ))
        }
    };
    let pin_radius = o.f64_strict("pin_radius")?;
    if let Some(r) = pin_radius {
        // a ball's, a cylindrical's and a universal's too since rung AC.6 (1.19.0's friction
        // on these joints): its ball's or its shaft's radius, its friction's moment arm
        if !matches!(
            kind,
            Some(Kind::Hinge | Kind::Driven | Kind::Ball | Kind::Cylindrical | Kind::Universal)
        ) {
            return Err(SceneError::new(
                &o.at("pin_radius"),
                format!("{r} on body {body}, a {kind_name} body"),
                "no pin_radius: a hinge's (the body's `kind` \"hinge\" or \"driven\"), or a \
                 ball's, a cylindrical's or a universal's, the radius its friction acts at \
                 against the pin's radial load",
                format!(
                    "remove `pin_radius`, or make body {body}'s `kind` one of \"hinge\", \
                     \"driven\", \"ball\", \"cylindrical\", \"universal\""
                ),
            ));
        }
        positive_radius(&o.at("pin_radius"), r, "a pin radius > 0 (m)")?;
    }
    let Some(v) = o.strict("pin")? else {
        return Ok((pin_radius, None));
    };
    let po = Obj::of(
        v,
        o.at("pin"),
        "a pin {radius, material, break_load, safety_factor}",
    )?;
    listed(&po, "tendons.joints[].pin", "pin")?;
    if !matches!(kind, Some(Kind::Hinge | Kind::Driven | Kind::Slide)) {
        return Err(SceneError::new(
            &o.at("pin"),
            format!("a pin on body {body}, a {kind_name} body"),
            "no pin: a pin is a hinge's or a slide's joint (the body's `kind` \"hinge\", \
             \"driven\" or \"slide\"); a fixed or free body has no joint, and a screw's \
             reaction is neither a hinge's radial load nor a slide's normal one",
            format!(
                "remove `pin`, or make body {body}'s `kind` \"hinge\", \"driven\" or \"slide\""
            ),
        ));
    }
    let radius = po.f64("radius")?;
    positive_radius(&po.at("radius"), radius, "a pin radius > 0 (m)")?;
    let break_load = po.f64_strict("break_load")?;
    if let Some(b) = break_load
        && !(b > 0.0)
    {
        return Err(SceneError::new(
            &po.at("break_load"),
            b.to_string(),
            "a breaking load > 0 (N): zero would judge every load an overload",
            "set `break_load` above 0 (N), or remove it to judge no overload",
        ));
    }
    let safety_factor = po.f64_or("safety_factor", 1.0)?;
    if !(safety_factor >= 1.0) {
        return Err(SceneError::new(
            &po.at("safety_factor"),
            safety_factor.to_string(),
            "a safety factor >= 1: the pin's limit is its breaking load over it, and a factor \
             below 1 would set the limit past the load it breaks at",
            "raise `safety_factor` to 1 or more, or remove it (1 when left out)",
        ));
    }
    if let Some(r) = pin_radius
        && r.to_bits() != radius.to_bits()
    {
        return Err(SceneError::new(
            &o.at("pin_radius"),
            format!("{r}, beside the pin's radius {radius}"),
            "the pin's radius once: `pin_radius` equal to `pin.radius`, or one of them left \
             out (a hinge has one pin)",
            format!("set `pin_radius` to {radius}, the pin's radius, or remove it"),
        ));
    }
    Ok((
        pin_radius,
        Some(JointPin {
            radius,
            material: po.string_strict("material")?,
            break_load,
            safety_factor,
        }),
    ))
}

/// A `tendons.springs[]` entry as read: between two points, or on a joint
/// (rung X.2).
enum AnySpring {
    Points(TendonSpring),
    Joint(TendonJointSpring),
}

impl AnySpring {
    fn name(&self) -> &str {
        match self {
            AnySpring::Points(x) => &x.name,
            AnySpring::Joint(x) => &x.name,
        }
    }
}

/// A `tendons.springs[]` entry, the `index`th: on a joint when it names
/// `joint` (rung X.2, [`joint_spring`]), else between two points
/// ([`spring`]).  Null is refused as every optional field of the section's
/// is.
fn any_spring(v: &Json, path: Path, index: usize, all: &[Body]) -> Result<AnySpring, SceneError> {
    let o = Obj::of(
        v,
        path.clone(),
        "a spring {name, body_a, point_a, point_b, stiffness, ...} or {name, joint, stiffness, ...}",
    )?;
    listed(&o, "tendons.springs[]", "spring")?;
    if o.strict("joint")?.is_some() {
        joint_spring(&o, index, all).map(AnySpring::Joint)
    } else {
        // a joint spring's own fields, refused on a spring between two points
        for (key, why) in [
            ("rest", "a spring between two points rests at `rest_length`"),
            (
                "max_deflection",
                "a spring between two points has its travel in `min_length` and `max_length`",
            ),
        ] {
            if let Some(x) = o.get(key) {
                return Err(SceneError::new(
                    &o.at(key),
                    format!("{}, on a spring with no joint", x.brief()),
                    format!("no {key} without `joint`: {why}"),
                    format!("remove `{key}`, or name the joint the spring acts on in `joint`"),
                ));
            }
        }
        let names: Vec<&str> = all.iter().map(|b| b.name.as_str()).collect();
        spring(v, path, &names).map(AnySpring::Points)
    }
}

/// The fields a joint spring does not have (rung X.2), each with why: it
/// acts on its joint's coordinate, not between two points, its rest is
/// `rest` and its travel `max_deflection` (the owner's ruling 9 (a)).
const NOT_ON_A_JOINT: &[(&str, &str)] = &[
    (
        "body_a",
        "it acts on its joint's coordinate, not between two points",
    ),
    (
        "point_a",
        "it acts on its joint's coordinate, not between two points",
    ),
    (
        "body_b",
        "it acts on its joint's coordinate, not between two points",
    ),
    (
        "point_b",
        "it acts on its joint's coordinate, not between two points",
    ),
    ("rest_length", "its rest is `rest`, a coordinate"),
    (
        "min_length",
        "its travel is `max_deflection`, from its rest",
    ),
    (
        "max_length",
        "its travel is `max_deflection`, from its rest",
    ),
];

/// A spring on a joint (rung X.2, 1.14.0): `joint` a body of the scene with
/// one joint coordinate (not `fixed` or `free`), no point field beside it
/// ([`NOT_ON_A_JOINT`]), its stiffness >= 0 and its damping >= 0, not both 0
/// (a spring of neither holds nothing), laid at a `preload` or at a `rest`,
/// not both, and neither on a pure damper (stiffness 0: no rest either
/// could give), its `max_deflection` > 0.  Each refusal names its field.
#[expect(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "a negated comparison fails NaN too"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one refusal a rule, read down in the order the format page states them"
)]
fn joint_spring(o: &Obj, index: usize, all: &[Body]) -> Result<TendonJointSpring, SceneError> {
    let name = o.string("name")?;
    let given = o.req("joint", "the name of a body of the scene")?;
    let joint = match given
        .as_str()
        .and_then(|n| all.iter().find(|b| b.name == n))
    {
        None => {
            return Err(SceneError::value(
                &o.at("joint"),
                given,
                "the name of a body of the scene",
            )
            .adjusted(format!(
                "replace `joint` with the name of one of the scene's bodies with one joint \
                 coordinate: {}",
                one_coordinate(all)
            )));
        }
        Some(b) if !b.kind.has_coordinate() => {
            return Err(SceneError::new(
                &o.at("joint"),
                format!("{:?}, a {} body", b.name, b.kind.name()),
                "the name of a body with one joint coordinate (a hinge, a driven hinge, a slide \
                 or a screw): a joint spring acts on it",
                format!(
                    "name a body with one joint coordinate in `joint`: {}",
                    one_coordinate(all)
                ),
            ));
        }
        Some(b) => b,
    };
    for (key, why) in NOT_ON_A_JOINT {
        if let Some(x) = o.get(key) {
            return Err(SceneError::new(
                &o.at(key),
                format!("{}, beside joint {:?}", x.brief(), joint.name),
                format!("no {key} on a joint spring: {why}"),
                format!(
                    "remove `{key}`, or remove `joint` to make this a spring between two points"
                ),
            ));
        }
    }
    // its units, the joint's: a hinge's moment on an angle, a slide's or a screw's force on a travel
    let turns_by = matches!(joint.kind, Kind::Hinge | Kind::Driven);
    let (k_unit, c_unit) = if turns_by {
        ("N m/rad", "N m s/rad")
    } else {
        ("N/m", "N s/m")
    };
    let stiffness = o.f64("stiffness")?;
    if !(stiffness >= 0.0) {
        return Err(SceneError::new(
            &o.at("stiffness"),
            stiffness.to_string(),
            format!("a stiffness >= 0 ({k_unit})"),
            format!("set `stiffness` to 0 or more ({k_unit})"),
        ));
    }
    let damping = o.f64_or("damping", 0.0)?;
    if !(damping >= 0.0) {
        return Err(SceneError::new(
            &o.at("damping"),
            damping.to_string(),
            format!("a damping coefficient >= 0 ({c_unit})"),
            format!("set `damping` to 0 or more ({c_unit})"),
        ));
    }
    if stiffness == 0.0 && damping == 0.0 {
        return Err(SceneError::new(
            &o.at("stiffness"),
            "0, with no damping",
            format!(
                "a stiffness > 0 ({k_unit}), or a damping > 0 beside a stiffness of 0 (a pure \
                 damper): a joint spring of neither holds nothing"
            ),
            format!("raise `stiffness` above 0 ({k_unit}), or give a `damping` above 0 ({c_unit})"),
        ));
    }
    let preload = o.f64_strict("preload")?;
    let rest = o.f64_strict("rest")?;
    let lay = match (preload, rest) {
        (Some(_), Some(_)) => {
            return Err(SceneError::new(
                &o.at("rest"),
                "both preload and rest",
                "laid either at a preload or at a rest, not both",
                "remove `rest` or `preload`",
            ));
        }
        (Some(_), None) | (None, Some(_)) if stiffness == 0.0 => {
            let key = if preload.is_some() { "preload" } else { "rest" };
            return Err(SceneError::new(
                &o.at(key),
                format!("a {key} on a spring of stiffness 0"),
                "no preload or rest on a pure damper (stiffness 0): it has no rest to give",
                format!("remove `{key}`, or raise `stiffness` above 0 ({k_unit})"),
            ));
        }
        (None, Some(q0)) => JointSpringLay::Rest(q0),
        (p, None) => JointSpringLay::Preload(p.unwrap_or(0.0)),
    };
    let unit = if turns_by { "rad" } else { "m" };
    let max_deflection = above_zero(
        o,
        "max_deflection",
        &format!("a largest deflection from its rest > 0 ({unit})"),
    )?;
    Ok(TendonJointSpring {
        name,
        index,
        joint: joint.name.clone(),
        stiffness,
        damping,
        lay,
        max_deflection,
        diameter: above_zero(o, "diameter", "a coil's outer diameter > 0 (m)")?,
        wire_diameter: above_zero(o, "wire_diameter", "a wire diameter > 0 (m)")?,
        turns: above_zero(
            o,
            "turns",
            "active coils > 0 (a count, which may be a fraction)",
        )?,
        color: color_strict(o)?,
        draw: o.bool_strict("draw")?,
        shape: spring_shape(o, Some(stiffness == 0.0))?,
    })
}

/// A spring's `form` and the sizes only a form reads (rung AN.9): `damper`
/// `None` on a spring between two points, else whether the joint spring is a
/// pure damper (stiffness 0).  Refused by name: a `form` not one of
/// [`SPRING_FORMS`]; a spiral between two points (it winds about a joint's
/// axis); a form other than `strut` on a pure damper (it is drawn as a
/// damper, a barrel and a rod); `length` where nothing it draws reads it
/// (a point spring's helical coil and leaf lie between its ends, a spiral is
/// sized by `diameter`, `wire_diameter` and `turns`); `width` off a leaf;
/// `rod` off a strut or a damper.  The sizes' bounds are the validator's.
fn spring_shape(o: &Obj, damper: Option<bool>) -> Result<SpringShape, SceneError> {
    let words = || {
        let w: Vec<String> = SPRING_FORMS.iter().map(|(n, _)| format!("{n:?}")).collect();
        format!("one of {}", w.join(", "))
    };
    let form = match o.strict("form")? {
        None => None,
        Some(v) => match v
            .as_str()
            .and_then(|n| SPRING_FORMS.iter().find(|(w, _)| *w == n))
        {
            Some((_, f)) => Some(*f),
            None => {
                return Err(
                    SceneError::value(&o.at("form"), v, words()).adjusted(format!(
                        "set `form` to {}, or remove it for a helical coil",
                        words()
                    )),
                );
            }
        },
    };
    let on_joint = damper.is_some();
    let pure_damper = damper == Some(true);
    if form == Some(SpringForm::Spiral) && !on_joint {
        return Err(SceneError::new(
            &o.at("form"),
            "\"spiral\", on a spring between two points",
            "a spiral on a joint spring only: it winds flat about its joint's axis",
            "name the joint in `joint` (a torsion spring), or choose another `form`",
        ));
    }
    if pure_damper && form.is_some_and(|f| f != SpringForm::Strut) {
        let f = form.map_or("helical", SpringForm::name);
        return Err(SceneError::new(
            &o.at("form"),
            format!("{f:?}, on a spring of stiffness 0"),
            "a pure damper (stiffness 0) is drawn as a damper, a barrel and a rod: `strut` or \
             no form",
            "set `form` to \"strut\" or remove it, or raise `stiffness` above 0",
        ));
    }
    // the drawing each form makes, and so the sizes it reads
    let strut = form == Some(SpringForm::Strut) || (pure_damper && form.is_none());
    let leaf = form == Some(SpringForm::Leaf);
    let spiral = form == Some(SpringForm::Spiral);
    let drawn = |key: &str, reads: bool, why: &str| -> Result<(), SceneError> {
        match o.get(key) {
            Some(x) if !reads => Err(SceneError::new(
                &o.at(key),
                format!("{}, on a {} spring", x.brief(), drawn_as(form, pure_damper)),
                format!("no {key} here: {why}"),
                format!("remove `{key}`, or choose the `form` that draws it"),
            )),
            _ => Ok(()),
        }
    };
    drawn(
        "length",
        strut || (on_joint && !spiral),
        if spiral {
            "a spiral is sized by `diameter`, `wire_diameter` and `turns`"
        } else {
            "a spring between two points is drawn between its ends (a strut's barrel takes \
             `length`)"
        },
    )?;
    drawn("width", leaf, "a leaf's blade alone has a width")?;
    drawn("rod", strut, "a strut's or a damper's rod alone")?;
    Ok(SpringShape {
        form,
        length: above_zero(o, "length", "a drawn length > 0 (m)")?,
        width: above_zero(o, "width", "a blade's width > 0 (m)")?,
        rod: above_zero(o, "rod", "a rod's diameter > 0 (m)")?,
    })
}

/// What a spring is drawn as, in a refusal's words.
fn drawn_as(form: Option<SpringForm>, pure_damper: bool) -> &'static str {
    match form {
        None if pure_damper => "damper",
        None => "helical",
        Some(f) => f.name(),
    }
}

/// A spring between two points (rung E.2): its fields' types, its bodies
/// the scene's, its stiffness positive, its damping not negative, its rest
/// length positive, and a preload or a rest length, not both (a joint
/// spring's own fields are refused on it by [`any_spring`]).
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
    let known = |key: &str, x: Option<&Json>| match x {
        Some(Json::Str(b)) if bodies.contains(&b.as_str()) => Ok(b.clone()),
        Some(x) => Err(
            SceneError::value(&o.at(key), x, "the name of a body of the scene").adjusted(format!(
                "replace `{key}` with the name of one of the scene's bodies: {}",
                offered_bodies(bodies)
            )),
        ),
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
            "raise `stiffness` above 0 (N/m)",
        ));
    }
    let damping = o.f64_or("damping", 0.0)?;
    if !(damping >= 0.0) {
        return Err(SceneError::new(
            &o.at("damping"),
            damping.to_string(),
            "a damping coefficient >= 0 (N s/m)",
            "set `damping` to 0 or more (N s/m)",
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
                "remove `rest_length` or `preload`",
            ));
        }
        (_, Some(l)) if !(l > 0.0) => {
            return Err(SceneError::new(
                &o.at("rest_length"),
                l.to_string(),
                "a rest length > 0 (m)",
                "raise `rest_length` above 0 (m)",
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
        draw: o.bool_strict("draw")?,
        shape: spring_shape(&o, None)?,
    })
}

/// What a body's joint coordinate is, for a coupling (rung U.2): an angle
/// (a hinge, or a driven hinge), a length (a slide), or none (a fixed body;
/// a free one has six, not one).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Coordinate {
    /// A hinge's or a driven hinge's angle.
    Angle,
    /// A slide's travel.
    Travel,
}

/// The coordinate of `b`, or the words that refuse it.
fn coordinate(b: &Body) -> Result<Coordinate, &'static str> {
    match b.kind {
        Kind::Hinge | Kind::Driven => Ok(Coordinate::Angle),
        Kind::Slide => Ok(Coordinate::Travel),
        Kind::Fixed => Err("fixed (it has no joint coordinate)"),
        Kind::Free => Err("free (six coordinates, not one)"),
        // rung X.2 (1.14.0): a screw's travel and its turn are one coordinate, and a coupling on
        // one is not in 1.14.0's goal (a nut on a turning screw is a slide coupled to the
        // screw's hinge, 1.12.0's)
        Kind::Screw => Err("a screw (a coupling on a screw's travel and turn is not read)"),
        // rung AC.2 (1.19.0): a joint of more than one coordinate, whose one a coupling or a law
        // would name is not read (1.19.0's goal names a drive's `on` only)
        Kind::Ball => Err("a ball (three coordinates, not one)"),
        Kind::Cylindrical => Err("a cylindrical joint (two coordinates, not one)"),
        Kind::Universal => Err("a universal (two coordinates, not one)"),
    }
}

/// The names of the bodies of `all` with one joint coordinate (a joint
/// spring's), in words, for an adjustment.
fn one_coordinate(all: &[Body]) -> String {
    let names: Vec<&str> = all
        .iter()
        .filter(|b| b.kind.has_coordinate())
        .map(|b| b.name.as_str())
        .collect();
    quoted(&names)
}

/// The names of the bodies of `all` a coupling or a law may name (a hinge,
/// a driven hinge, a slide: [`coordinate`]'s), in words, for an
/// adjustment.
fn coordinated(all: &[Body]) -> String {
    let names: Vec<&str> = all
        .iter()
        .filter(|b| coordinate(b).is_ok())
        .map(|b| b.name.as_str())
        .collect();
    quoted(&names)
}

/// The words every refusal of a coupling's body says it expected.
const COUPLED_BODY: &str =
    "the name of a body with one joint coordinate (a hinge, a driven hinge or a slide)";

/// A coupling (rung U.2, 1.12.0): its fields' types, its bodies two of the
/// scene's with a joint coordinate each, on one parent, not both given by a
/// drive; its ratio's form the pair's (a number or both pitch radii on two
/// hinges, the hinge's radius on a hinge and a slide, a number on two
/// slides); its ratio not 0 and finite, its radii > 0, its efficiency in
/// (0, 1], its backlash >= 0.  The cycle a set of couplings may close is
/// [`couplings_acyclic`]'s.  Each range is written as a negated test, so
/// NaN fails it too.
#[expect(
    clippy::too_many_lines,
    reason = "one refusal a rule, read down in the order the format page states them"
)]
#[expect(
    clippy::many_single_char_names,
    reason = "a and b are the coupling's two bodies, as its fields body_a and body_b name them"
)]
fn coupling(
    v: &Json,
    path: Path,
    all: &[Body],
    drives: &[Drive],
) -> Result<TendonCoupling, SceneError> {
    let o = Obj::of(
        v,
        path,
        "a coupling {name, body_a, body_b, ratio or pitch radii, ...}",
    )?;
    listed(&o, "tendons.couplings[]", "coupling")?;
    let name = o.string("name")?;
    let body = |key: &str| -> Result<(&Body, Coordinate), SceneError> {
        let b = match o.get(key) {
            Some(Json::Str(n)) => all.iter().find(|b| &b.name == n),
            None => return Err(SceneError::missing(&o.at(key), COUPLED_BODY)),
            Some(_) => None,
        };
        let Some(b) = b else {
            return Err(SceneError::value(
                &o.at(key),
                o.get(key).unwrap_or(&Json::Null),
                COUPLED_BODY,
            )
            .adjusted(format!(
                "replace `{key}` with the name of a hinge, a driven hinge or a slide: {}",
                coordinated(all)
            )));
        };
        let c = coordinate(b).map_err(|why| {
            SceneError::new(
                &o.at(key),
                format!("{:?}, {why}", b.name),
                COUPLED_BODY,
                format!(
                    "name a hinge, a driven hinge or a slide in `{key}`: {}",
                    coordinated(all)
                ),
            )
        })?;
        Ok((b, c))
    };
    let (a, ca) = body("body_a")?;
    let (b, cb) = body("body_b")?;
    if a.name == b.name {
        return Err(SceneError::new(
            &o.at("body_b"),
            format!("{:?}, body_a's too", b.name),
            "a body other than body_a (a coupling is between two bodies' coordinates)",
            format!("name in `body_b` a body other than {:?}", a.name),
        ));
    }
    if a.parent != b.parent {
        let on = |x: &Body| {
            x.parent
                .as_deref()
                .map_or("the world".to_string(), |p| format!("body {p}"))
        };
        return Err(SceneError::new(
            &o.at("body_b"),
            format!(
                "{:?}, whose joint is on {}, where body_a {}'s is on {}",
                b.name,
                on(b),
                a.name,
                on(a)
            ),
            "a body whose joint is on body_a's parent (both on the world, or both on one body): \
             a coupling across a moving carrier, a planetary train's, is not one ratio between \
             two coordinates (Willis's row has three), and the solver has none",
            format!(
                "name in `body_b` a body whose `parent` is {}, or move {:?} onto that parent",
                a.parent
                    .as_deref()
                    .map_or("the world".to_string(), |p| format!("{p:?}")),
                b.name
            ),
        ));
    }
    // both coordinates given (rung U.0 §11 item 9): the row would have no free coordinate to
    // hold, its multiplier undetermined, and a table that breaks the ratio could not be held
    let given = |x: &Body| {
        drives
            .iter()
            .any(|d| d.body == x.name && matches!(d.kind, DriveKind::Angle | DriveKind::Velocity))
    };
    if given(a) && given(b) {
        return Err(SceneError::new(
            &o.at("body_b"),
            format!(
                "{:?}, whose coordinate a drive gives, as it gives body_a {}'s",
                b.name, a.name
            ),
            "at most one of the two coordinates given by a drive (an angle table or a \
             velocity): with both given the coupling holds nothing",
            format!(
                "remove the angle or velocity drive on {:?} or on {:?}, or remove this coupling",
                a.name, b.name
            ),
        ));
    }
    let ratio_given = o.f64_strict("ratio")?;
    let radius = |key: &str| -> Result<Option<f64>, SceneError> {
        match o.f64_strict(key)? {
            Some(r) if !(r > 0.0 && r.is_finite()) => Err(SceneError::new(
                &o.at(key),
                r.to_string(),
                "a pitch radius > 0 (m), finite",
                format!("set `{key}` to a radius above 0 (m)"),
            )),
            r => Ok(r),
        }
    };
    let (ra, rb) = (radius("pitch_radius_a")?, radius("pitch_radius_b")?);
    let pair = match (ca, cb) {
        (Coordinate::Angle, Coordinate::Angle) => "two hinges",
        (Coordinate::Travel, Coordinate::Travel) => "two slides",
        _ => "a hinge and a slide",
    };
    let ratio = match (ca, cb, ratio_given) {
        // a hinge and a slide, a rack: the hinge's radius gives the ratio, never a number
        (Coordinate::Angle, Coordinate::Travel, _) | (Coordinate::Travel, Coordinate::Angle, _)
            if ratio_given.is_some() =>
        {
            return Err(SceneError::new(
                &o.at("ratio"),
                format!("{} on a hinge and a slide", ratio_given.unwrap_or(0.0)),
                "no ratio on a hinge and a slide (a rack): the hinge's pitch radius \
                 (pitch_radius_a or pitch_radius_b) gives it, metres of rack a radian",
                "remove `ratio`, and give the hinge's pitch radius in `pitch_radius_a` or \
                 `pitch_radius_b`, the one of its side",
            ));
        }
        (Coordinate::Angle, Coordinate::Travel, None)
        | (Coordinate::Travel, Coordinate::Angle, None) => {
            let (hinge, slide) = if ca == Coordinate::Angle {
                (("pitch_radius_a", ra), ("pitch_radius_b", rb))
            } else {
                (("pitch_radius_b", rb), ("pitch_radius_a", ra))
            };
            if slide.1.is_some() {
                return Err(SceneError::new(
                    &o.at(slide.0),
                    format!("a pitch radius on the slide of {pair}"),
                    "a pitch radius on the hinge only (a rack has a pitch line, not a circle)",
                    format!("remove `{}`; give the hinge's in `{}`", slide.0, hinge.0),
                ));
            }
            if hinge.1.is_none() {
                return Err(SceneError::missing(
                    &o.at(hinge.0),
                    "the hinge's pitch radius (m), which gives a rack's ratio",
                ));
            }
            CouplingRatio::Radii { a: ra, b: rb }
        }
        // a ratio on two hinges or two slides (a rack's was refused above); beside it, since
        // rung AH.3 (1.23.0, ruling Q2 (a)), a hinge's pitch radii may stand, drawn and never
        // read by the solver (the ratio rules it; the design check WARNs when they disagree);
        // on two slides a pitch radius is still refused, a slide having no pitch circle
        (_, _, Some(r)) => {
            if ca == Coordinate::Travel && (ra.is_some() || rb.is_some()) {
                let key = if ra.is_some() {
                    "pitch_radius_a"
                } else {
                    "pitch_radius_b"
                };
                return Err(SceneError::new(
                    &o.at(key),
                    format!("a pitch radius on {pair}"),
                    "a pitch radius on a hinge only: two slides are coupled by a ratio",
                    format!("remove `{key}`"),
                ));
            }
            if !(r != 0.0 && r.is_finite()) {
                return Err(SceneError::new(
                    &o.at("ratio"),
                    r.to_string(),
                    "a ratio other than 0 and finite (q_b per q_a)",
                    "set `ratio` to a finite number other than 0: body_b's travel for one of \
                     body_a's",
                ));
            }
            CouplingRatio::Given(r)
        }
        (Coordinate::Angle, Coordinate::Angle, None) => match (ra, rb) {
            (Some(_), Some(_)) => CouplingRatio::Radii { a: ra, b: rb },
            (None, None) => {
                return Err(SceneError::missing(
                    &o.at("ratio"),
                    "a ratio (q_b per q_a), or both pitch radii, on two hinges",
                )
                .adjusted(
                    "add a `ratio` (q_b per q_a), or both `pitch_radius_a` and `pitch_radius_b`",
                ));
            }
            (Some(_), None) => {
                return Err(SceneError::missing(
                    &o.at("pitch_radius_b"),
                    "both pitch radii on two hinges (the ratio is their quotient)",
                )
                .adjusted("add `pitch_radius_b`, body_b's pitch radius (m), or give a `ratio`"));
            }
            (None, Some(_)) => {
                return Err(SceneError::missing(
                    &o.at("pitch_radius_a"),
                    "both pitch radii on two hinges (the ratio is their quotient)",
                )
                .adjusted("add `pitch_radius_a`, body_a's pitch radius (m), or give a `ratio`"));
            }
        },
        (Coordinate::Travel, Coordinate::Travel, None) => {
            if ra.is_some() || rb.is_some() {
                let key = if ra.is_some() {
                    "pitch_radius_a"
                } else {
                    "pitch_radius_b"
                };
                return Err(SceneError::new(
                    &o.at(key),
                    format!("a pitch radius on {pair}"),
                    "a pitch radius on a hinge only: two slides are coupled by a ratio",
                    format!("remove `{key}`, and give a `ratio` (q_b per q_a)"),
                ));
            }
            return Err(SceneError::missing(
                &o.at("ratio"),
                "a ratio (q_b per q_a) on two slides",
            ));
        }
    };
    let efficiency = o.f64_or("efficiency", 1.0)?;
    if !(efficiency > 0.0 && efficiency <= 1.0) {
        return Err(SceneError::new(
            &o.at("efficiency"),
            efficiency.to_string(),
            "an efficiency in (0, 1]: over 0, at most 1",
            "set `efficiency` above 0 and at most 1, or remove it (1 when left out)",
        ));
    }
    let backlash = o.f64_or("backlash", 0.0)?;
    if !(backlash >= 0.0 && backlash.is_finite()) {
        return Err(SceneError::new(
            &o.at("backlash"),
            backlash.to_string(),
            "a backlash >= 0, finite (in body_b's units: rad on a hinge, m on a slide)",
            "set `backlash` to 0 or more, or remove it (0 when left out)",
        ));
    }
    // its display fields (rung AH.3, 1.23.0): the teeth on a hinge's side only, a slide's rack
    // being drawn from its pinion's pitch
    for (key, c, body) in [("teeth_a", ca, a), ("teeth_b", cb, b)] {
        if c == Coordinate::Travel
            && let Some(x) = o.get(key)
        {
            return Err(SceneError::new(
                &o.at(key),
                format!("{}, on the slide {}", x.brief(), body.name),
                "teeth on a hinge's side only (a rack is drawn from its pinion's pitch)",
                format!("remove `{key}`: the rack is drawn from its pinion's teeth"),
            ));
        }
    }
    let place = coupling_place(&o, (ca, cb), pair)?;
    let mut looks = looks_of(&o, &["face_width", "teeth_a", "teeth_b", "color", "length"])?;
    if matches!(ratio, CouplingRatio::Given(_)) {
        looks.pitch_radius_a = ra;
        looks.pitch_radius_b = rb;
    }
    Ok(TendonCoupling {
        name,
        body_a: a.name.clone(),
        body_b: b.name.clone(),
        ratio,
        efficiency,
        backlash,
        looks,
        place,
    })
}

/// A coupling's drawing fields (rung AN.10, 2.0.0's item 4): its `kind`,
/// `z`, `point` and `length`, each refused by name where nothing drawn reads
/// it: a kind not one of [`COUPLING_KINDS`]; `rack` where neither side is a
/// slide, another kind where one is, any kind on two slides (drawn as two
/// lines, nothing to choose); `z` and `point` both, or either on two slides
/// (no hinge to place a plane along); `length` off a rack (a hinge and a
/// slide) or a worm.  `pair` names the two joints in the refusals.  The
/// sizes' bounds are the validator's.
fn coupling_place(
    o: &Obj,
    (ca, cb): (Coordinate, Coordinate),
    pair: &str,
) -> Result<CouplingPlace, SceneError> {
    let words = || {
        let w: Vec<String> = COUPLING_KINDS
            .iter()
            .map(|(n, _)| format!("{n:?}"))
            .collect();
        format!("one of {}", w.join(", "))
    };
    let kind = match o.strict("kind")? {
        None => None,
        Some(v) => match v
            .as_str()
            .and_then(|n| COUPLING_KINDS.iter().find(|(w, _)| *w == n))
        {
            Some((_, k)) => Some(*k),
            None => {
                return Err(
                    SceneError::value(&o.at("kind"), v, words()).adjusted(format!(
                        "set `kind` to {}, or remove it for the viewer's rule",
                        words()
                    )),
                );
            }
        },
    };
    let slides = usize::from(ca == Coordinate::Travel) + usize::from(cb == Coordinate::Travel);
    if let Some(k) = kind {
        let refuse = |expected: &str, adjust: &str| {
            Err(SceneError::new(
                &o.at("kind"),
                format!("{:?}, on {pair}", k.name()),
                expected.to_string(),
                adjust.to_string(),
            ))
        };
        match (slides, k) {
            (2, _) => {
                return refuse(
                    "no kind on two slides (a coupling of two slides is drawn as their two \
                     lines)",
                    "remove `kind`",
                );
            }
            (1, k) if k != CouplingKind::Rack => {
                return refuse(
                    "\"rack\" on a hinge and a slide (a rack and its pinion)",
                    "set `kind` to \"rack\", or remove it (a hinge and a slide is drawn as one)",
                );
            }
            (0, CouplingKind::Rack) => {
                return refuse(
                    "a rack on a hinge and a slide: two hinges are a gear, a worm, a bevel or \
                     a belt",
                    "set `kind` to \"gear\", \"worm\", \"bevel\" or \"belt\", or remove it",
                );
            }
            _ => {}
        }
    }
    let z = o.f64_strict("z")?;
    let point = match o.strict("point")? {
        None => None,
        Some(_) => Some(o.vec3("point")?),
    };
    if z.is_some() && point.is_some() {
        return Err(SceneError::new(
            &o.at("point"),
            "a point beside `z`",
            "the gears' plane by `z` or by `point`, not both",
            "remove `point` or `z`",
        ));
    }
    if slides == 2
        && let Some(key) = [("z", z.is_some()), ("point", point.is_some())]
            .into_iter()
            .find_map(|(k, given)| given.then_some(k))
    {
        return Err(SceneError::new(
            &o.at(key),
            format!("`{key}`, on two slides"),
            "a gears' plane on a coupling with a hinge (two slides have no axis to place it \
             along)",
            format!("remove `{key}`"),
        ));
    }
    let drawn_long = slides == 1 || kind == Some(CouplingKind::Worm);
    if !drawn_long && let Some(x) = o.get("length") {
        return Err(SceneError::new(
            &o.at("length"),
            format!("{}, on {pair}", x.brief()),
            "a length on a rack (its line) or a worm (its cylinder) only",
            "remove `length`, or set `kind` to \"worm\" on a worm and its wheel",
        ));
    }
    Ok(CouplingPlace { kind, z, point })
}

/// Refuses the first coupling that closes a cycle of couplings (rung U.2):
/// over the bodies as a graph, each coupling an edge, a coupling whose two
/// bodies other couplings already join (a second coupling on one pair
/// included) would hold the same coordinates twice, and its ratio could
/// break the others'.  Named at that coupling's `body_b`, with the
/// couplings that already join them.
fn couplings_acyclic(couplings: &[TendonCoupling], at: &Path) -> Result<(), SceneError> {
    // the couplings so far, as an undirected graph: the path between two bodies is found by a
    // walk (a scene has a handful; no index needed)
    for (i, c) in couplings.iter().enumerate() {
        let before = &couplings[..i];
        // breadth first from body_a over the couplings before this one, each body's way in
        let mut came: Vec<(&str, Option<usize>)> = vec![(c.body_a.as_str(), None)];
        let mut k = 0;
        while k < came.len() {
            let here = came[k].0;
            for (j, x) in before.iter().enumerate() {
                let next = if x.body_a == here {
                    x.body_b.as_str()
                } else if x.body_b == here {
                    x.body_a.as_str()
                } else {
                    continue;
                };
                if !came.iter().any(|(b, _)| *b == next) {
                    came.push((next, Some(j)));
                }
            }
            k += 1;
        }
        if came.iter().any(|(b, _)| *b == c.body_b) {
            // the couplings on the way back from body_b to body_a
            let mut names = Vec::new();
            let mut here = c.body_b.as_str();
            while let Some((_, Some(j))) = came.iter().find(|(b, _)| *b == here) {
                let x = &before[*j];
                names.push(format!("{:?}", x.name));
                here = if x.body_a == here {
                    x.body_b.as_str()
                } else {
                    x.body_a.as_str()
                };
            }
            names.reverse();
            return Err(SceneError::new(
                &at.item(i, Some(&c.name)).key("body_b"),
                format!(
                    "{:?}, joined to body_a {} already by {}",
                    c.body_b,
                    c.body_a,
                    names.join(", ")
                ),
                "a coupling that closes no cycle of couplings (two bodies are joined by one \
                 chain of couplings at most: a cycle holds a coordinate twice)",
                format!(
                    "remove this coupling, or one of {}, which join {:?} and {:?} already",
                    names.join(", "),
                    c.body_a,
                    c.body_b
                ),
            ));
        }
    }
    Ok(())
}

/// The words every refusal of a loop's body (a pin's or a slot's) says it
/// expected.
const LOOP_BODY: &str = "the name of a body of the scene";

/// A loop's two bodies (rung W.2, 1.13.0): each a body of the scene, and
/// not one body (a pin between a body and itself holds nothing).  Whether
/// each has a joint coordinate on its chain to the world is the validator's
/// (it walks the parents, which its structure rule has held to end).
fn loop_bodies(o: &Obj, bodies: &[&str]) -> Result<(String, String), SceneError> {
    let known = |key: &str| match o.get(key) {
        Some(Json::Str(b)) if bodies.contains(&b.as_str()) => Ok(b.clone()),
        Some(x) => Err(
            SceneError::value(&o.at(key), x, LOOP_BODY).adjusted(format!(
                "replace `{key}` with the name of one of the scene's bodies: {}",
                offered_bodies(bodies)
            )),
        ),
        None => Err(SceneError::missing(&o.at(key), LOOP_BODY)),
    };
    let a = known("body_a")?;
    let b = known("body_b")?;
    if a == b {
        return Err(SceneError::new(
            &o.at("body_b"),
            format!("{b:?}, body_a's too"),
            "a body other than body_a (a pin or a slot joins two bodies: on one body it \
             holds nothing)",
            format!("name in `body_b` a body other than {a:?}"),
        ));
    }
    Ok((a, b))
}

/// A loop's direction (a pin's `axis`, a slot's `line_dir` and `axis`;
/// rung W.2): three numbers, not all zero (a zero vector has no direction
/// to make unit).  Its length's bounds are the validator's (`DIRECTION`).
fn loop_direction(o: &Obj, key: &str, what: &str) -> Result<[f64; 3], SceneError> {
    let v = o.vec3(key)?;
    if v.iter().all(|x| *x == 0.0) {
        return Err(SceneError::new(
            &o.at(key),
            format!("{v:?}, the zero vector"),
            format!("{what}, not zero (it is made unit)"),
            format!("give `{key}` a direction, at least one of its three numbers not 0"),
        ));
    }
    Ok(v)
}

/// A pin (rung W.2, 1.13.0): its fields' types, its bodies two of the
/// scene's, its axis not zero.
fn pin(v: &Json, path: Path, bodies: &[&str]) -> Result<TendonPin, SceneError> {
    let o = Obj::of(
        v,
        path,
        "a pin {name, body_a, point_a, body_b, point_b, axis}",
    )?;
    listed(&o, "tendons.pins[]", "pin")?;
    let name = o.string("name")?;
    let (body_a, body_b) = loop_bodies(&o, bodies)?;
    Ok(TendonPin {
        name,
        body_a,
        point_a: o.vec3("point_a")?,
        body_b,
        point_b: o.vec3("point_b")?,
        axis: loop_direction(&o, "axis", "the pin's axis in body_a's frame")?,
        looks: looks_of(&o, &["diameter"])?,
    })
}

/// A slot (rung W.2, 1.13.0): its fields' types, its bodies two of the
/// scene's, its line's direction and its axis not zero.
fn slot(v: &Json, path: Path, bodies: &[&str]) -> Result<TendonSlot, SceneError> {
    let o = Obj::of(
        v,
        path,
        "a slot {name, body_a, point_a, body_b, line_point, line_dir, axis}",
    )?;
    listed(&o, "tendons.slots[]", "slot")?;
    let name = o.string("name")?;
    let (body_a, body_b) = loop_bodies(&o, bodies)?;
    Ok(TendonSlot {
        name,
        body_a,
        point_a: o.vec3("point_a")?,
        body_b,
        line_point: o.vec3("line_point")?,
        line_dir: loop_direction(
            &o,
            "line_dir",
            "the slot's line direction in body_b's frame",
        )?,
        axis: loop_direction(&o, "axis", "the slot's axis in body_b's frame")?,
        // rung AN.10: its drawn line's `length`
        looks: looks_of(&o, &["diameter", "length"])?,
    })
}

/// The pins and the slots (rung W.2, 1.13.0): each read, its name one of its
/// own among both lists (a later rung's outputs and events name a loop by it
/// in one list), its bodies two; what needs the whole scene (each body's
/// chain, the points meeting at the pose, the count) is the validator's.
fn loops(o: &Obj, bodies: &[&str]) -> Result<(Vec<TendonPin>, Vec<TendonSlot>), SceneError> {
    let pins: Vec<TendonPin> = o
        .list("pins", "pins")?
        .into_iter()
        .map(|(p, x)| pin(x, p, bodies))
        .collect::<Result<_, _>>()?;
    let slots: Vec<TendonSlot> = o
        .list("slots", "slots")?
        .into_iter()
        .map(|(p, x)| slot(x, p, bodies))
        .collect::<Result<_, _>>()?;
    let each = pins
        .iter()
        .map(|x| ("pins", x.name.as_str()))
        .chain(slots.iter().map(|x| ("slots", x.name.as_str())));
    let mut seen: Vec<(&str, &str)> = Vec::new();
    for (list, name) in each {
        if let Some((first, _)) = seen.iter().find(|(_, n)| *n == name) {
            let i = seen.iter().filter(|(l, _)| *l == list).count();
            return Err(SceneError::new(
                &o.at(list).item(i, Some(name)).key("name"),
                format!("{name:?}, a second time (the first among the {first})"),
                "a name unique among the pins and the slots",
                format!("rename this one: one of the {first} already has the name {name:?}"),
            ));
        }
        seen.push((list, name));
    }
    Ok((pins, slots))
}

/// The words every refusal of a law's body says it expected (rung Z.2): the
/// coupling's, a law being a relation between two coordinates as a
/// coupling is.
const LAW_BODY: &str = COUPLED_BODY;

/// A law (rung Z.2, 1.16.0): its fields' types; its bodies two of the
/// scene's, each with one joint coordinate (the coupling's rule), not one
/// body and not both given by a drive; its `profile` two rows or more of two
/// numbers, `q_a` strictly increasing; its `sense` and `interp` words of
/// their two; a `period` the table's span, under which the table closes; a
/// `mu` only beside a `point`.  The numbers' bounds are the validator's
/// (rule 3: `LAW_ROWS`, `ANGLE` or `LENGTH` by the joint, `MU`).
#[expect(
    clippy::too_many_lines,
    reason = "one refusal a rule, read down in the order the format page states them"
)]
#[expect(
    clippy::many_single_char_names,
    reason = "a and b are the law's two bodies, as its fields body_a and body_b name them; q and \
              f a row's two columns, as the format writes them"
)]
#[expect(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "a negated comparison fails NaN too (the finite rule names it later, but the reader \
              refuses no less)"
)]
fn law(
    v: &Json,
    path: Path,
    all: &[Body],
    drives: &[Drive],
) -> Result<(TendonLaw, Looks), SceneError> {
    let o = Obj::of(
        v,
        path,
        "a law {name, body_a, body_b, profile, sense, period, interp, point, mu}",
    )?;
    listed(&o, "tendons.laws[]", "law")?;
    let name = o.string("name")?;
    let body = |key: &str| -> Result<&Body, SceneError> {
        let b = match o.get(key) {
            Some(Json::Str(n)) => all.iter().find(|b| &b.name == n),
            None => return Err(SceneError::missing(&o.at(key), LAW_BODY)),
            Some(_) => None,
        };
        let Some(b) = b else {
            return Err(
                SceneError::value(&o.at(key), o.get(key).unwrap_or(&Json::Null), LAW_BODY)
                    .adjusted(format!(
                        "replace `{key}` with the name of a hinge, a driven hinge or a slide: {}",
                        coordinated(all)
                    )),
            );
        };
        coordinate(b).map_err(|why| {
            SceneError::new(
                &o.at(key),
                format!("{:?}, {why}", b.name),
                LAW_BODY,
                format!(
                    "name a hinge, a driven hinge or a slide in `{key}`: {}",
                    coordinated(all)
                ),
            )
        })?;
        Ok(b)
    };
    let a = body("body_a")?;
    let b = body("body_b")?;
    if a.name == b.name {
        return Err(SceneError::new(
            &o.at("body_b"),
            format!("{:?}, body_a's too", b.name),
            "a body other than body_a (a law is between two bodies' coordinates)",
            format!("name in `body_b` a body other than {:?}", a.name),
        ));
    }
    // both coordinates given: the row would have no free coordinate to hold, as a coupling's
    // (rung U.0 section 11 item 9), and a table the drives break could not be held
    let given = |x: &Body| {
        drives
            .iter()
            .any(|d| d.body == x.name && matches!(d.kind, DriveKind::Angle | DriveKind::Velocity))
    };
    if given(a) && given(b) {
        return Err(SceneError::new(
            &o.at("body_b"),
            format!(
                "{:?}, whose coordinate a drive gives, as it gives body_a {}'s",
                b.name, a.name
            ),
            "at most one of the two coordinates given by a drive (an angle table or a \
             velocity): with both given the law holds nothing",
            format!(
                "remove the angle or velocity drive on {:?} or on {:?}, or remove this law",
                a.name, b.name
            ),
        ));
    }
    let rows = match o.get("profile") {
        None => {
            return Err(SceneError::missing(
                &o.at("profile"),
                "the law's table, rows [q_a, f], two or more",
            ));
        }
        Some(Json::Array(rows)) => rows,
        Some(x) => {
            return Err(SceneError::value(
                &o.at("profile"),
                x,
                "a list of rows [q_a, f], two or more",
            ));
        }
    };
    let mut profile: Vec<[f64; 2]> = Vec::with_capacity(rows.len());
    for (i, r) in rows.iter().enumerate() {
        let p = o.at("profile").item(i, None);
        let x = nums(r, &p, Some(2), "a row [q_a, f]: two numbers")?;
        let (q, f) = (x[0], x[1]);
        if let Some(prev) = profile.last()
            && !(q > prev[0])
        {
            return Err(SceneError::new(
                &p.item(0, None),
                format!("q_a {q} after the row before's {}", prev[0]),
                "q_a strictly increasing down the table (a q_a twice is a drop the law cannot \
                 hold: write a face as rows of finite slope)",
                format!(
                    "raise this row's q_a above {}, or order the rows by increasing q_a",
                    prev[0]
                ),
            ));
        }
        profile.push([q, f]);
    }
    if profile.len() < 2 {
        return Err(SceneError::new(
            &o.at("profile"),
            format!("{} row(s)", profile.len()),
            "a table of two rows or more (a span to read between)",
            "give `profile` at least two rows [q_a, f]",
        ));
    }
    let sense = match o.get("sense") {
        Some(Json::Str(w)) if w == LAW_SENSES[0] => LawSense::AtLeast,
        Some(Json::Str(w)) if w == LAW_SENSES[1] => LawSense::AtMost,
        None => {
            return Err(SceneError::missing(
                &o.at("sense"),
                format!(
                    "the law's sense, {:?} or {:?} (a two-sided law is two entries)",
                    LAW_SENSES[0], LAW_SENSES[1]
                ),
            ));
        }
        Some(x) => {
            return Err(SceneError::value(
                &o.at("sense"),
                x,
                format!(
                    "the law's sense, {:?} or {:?} (a two-sided law is two entries)",
                    LAW_SENSES[0], LAW_SENSES[1]
                ),
            ));
        }
    };
    let interp = match o.strict("interp")? {
        None => LawInterp::Linear,
        Some(Json::Str(w)) if w == LAW_INTERPS[0] => LawInterp::Linear,
        Some(Json::Str(w)) if w == LAW_INTERPS[1] => LawInterp::Spline,
        Some(x) => {
            return Err(SceneError::value(
                &o.at("interp"),
                x,
                format!(
                    "how the table is read between rows, {:?} or {:?}",
                    LAW_INTERPS[0], LAW_INTERPS[1]
                ),
            ));
        }
    };
    let period = o.f64_strict("period")?;
    let (first, last) = (profile[0], profile[profile.len() - 1]);
    if let Some(p) = period {
        // the span to the rounding of its one subtraction, at most EPSILON times the larger end
        // (the result is under twice it, and rounds by half an ulp of itself): a period written
        // as the span is read whatever the table's first q_a, and one further off is refused
        let span = last[0] - first[0];
        let ulp = f64::EPSILON * first[0].abs().max(last[0].abs());
        if !((p - span).abs() <= ulp) {
            return Err(SceneError::new(
                &o.at("period"),
                format!(
                    "{p}, where the table's span is {span} ({} to {})",
                    first[0], last[0]
                ),
                "a period that is the table's span, its last row's q_a less its first's (a \
                 periodic table is one period)",
                format!(
                    "set `period` to {span}, the table's span, or make the table one period long"
                ),
            ));
        }
        if !((last[1] - first[1]).abs() <= 0.0) {
            let n = profile.len() - 1;
            return Err(SceneError::new(
                &o.at("profile").item(n, None).item(1, None),
                format!(
                    "f {} at the last row, where the first's is {}",
                    last[1], first[1]
                ),
                "a periodic table that closes, its last row's f its first's (a jump at the \
                 wrap is a drop the law cannot hold: write a face as rows of finite slope)",
                format!("set the last row's f to {}, the first row's", first[1]),
            ));
        }
    }
    let point = match o.strict("point")? {
        None => None,
        Some(_) => Some(o.vec3("point")?),
    };
    let mu = o.f64_strict("mu")?;
    if mu.is_some() && point.is_none() {
        return Err(SceneError::new(
            &o.at("mu"),
            format!("{} without a point", mu.unwrap_or(0.0)),
            "a mu beside a point on body_b (friction acts where the two touch, at the point)",
            "add a `point` on body_b where the two touch, or remove `mu`",
        ));
    }
    let law = TendonLaw {
        name,
        body_a: a.name.clone(),
        body_b: b.name.clone(),
        profile,
        sense,
        period,
        interp,
        point,
        mu,
    };
    // rung AN.8: its `draw`, and rung AN.10 its mark's `size`, kept beside the law
    // (Tendons::law_looks)
    Ok((law, looks_of(&o, &["size"])?))
}

/// The laws (rung Z.2, 1.16.0): each read, its name one of its own (a later
/// rung's outputs and events name a law by it).
type Laws = (Vec<TendonLaw>, Vec<Looks>);

fn laws(o: &Obj, all: &[Body], drives: &[Drive]) -> Result<Laws, SceneError> {
    let (laws, draws): Laws = o
        .list("laws", "laws")?
        .into_iter()
        .map(|(p, x)| law(x, p, all, drives))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .unzip();
    for (i, x) in laws.iter().enumerate() {
        if laws[..i].iter().any(|y| y.name == x.name) {
            return Err(SceneError::new(
                &o.at("laws").item(i, Some(&x.name)).key("name"),
                format!("{:?}, a second time", x.name),
                "a name unique among the laws",
                format!("rename this law: another already has the name {:?}", x.name),
            ));
        }
    }
    Ok((laws, draws))
}

/// Each kind's own fields (rung AD.2, 1.20.0), in [`FORCE_KINDS`]' order:
/// a field of one kind given on another is refused by name, as a joint
/// spring refuses a point spring's ([`NOT_ON_A_JOINT`]).  `damping` is the
/// damper's and the bumper's both.
const FORCE_FIELDS: [(&str, &[&str]); 3] = [
    ("magnet", &["F0", "g0", "table"]),
    ("damper", &["damping"]),
    (
        "bumper",
        &["stiffness", "damping", "rest_length", "preload"],
    ),
];

/// A `tendons.forces[]` entry (rung AD.2, 1.20.0): `name`, `kind` (one of
/// [`FORCE_KINDS`]), the two points (`body_a`, `point_a`, `body_b` or the
/// world, `point_b`, as a spring's) and its kind's fields, each refused by
/// name: a field the section does not have, an unknown kind, a field of
/// another kind ([`FORCE_FIELDS`]); a magnet given by both `F0` and `table`
/// or by neither, `g0` missing beside `F0` or given beside `table`, `F0` or
/// `g0` not above 0, a table row that is not two numbers; a damper without
/// `damping` or with one not above 0; a bumper's `stiffness` not above 0,
/// its `damping` below 0, both `preload` and `rest_length`, a `rest_length`
/// not above 0 or a `preload` below 0 (a push: the bumper never pulls, the
/// owner's ruling 7 (a)).  The table's bounds and its order (the first gap
/// 0, the gaps increasing, the forces never rising, the last 0) are the
/// validator's, after the bounds (`validate`, rule 3 then its own rule):
/// AD.2's notes, decision rule 2.
#[expect(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "a negated comparison fails NaN too"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one refusal a rule, read down in the order the format page states them"
)]
fn force(v: &Json, path: Path, bodies: &[&str]) -> Result<TendonForce, SceneError> {
    let o = Obj::of(
        v,
        path,
        "a force law {name, kind, body_a, point_a, body_b, point_b, ...}",
    )?;
    listed(&o, "tendons.forces[]", "force law")?;
    let name = o.string("name")?;
    let kinds = || {
        format!(
            "a force law's kind, {:?}, {:?} or {:?}",
            FORCE_KINDS[0], FORCE_KINDS[1], FORCE_KINDS[2]
        )
    };
    let kind = match o.get("kind") {
        None => return Err(SceneError::missing(&o.at("kind"), kinds())),
        Some(Json::Str(k)) if FORCE_KINDS.contains(&k.as_str()) => k.as_str(),
        Some(x) => return Err(SceneError::value(&o.at("kind"), x, kinds())),
    };
    // a field of another kind (the pass line's "a field of another kind")
    let own = FORCE_FIELDS
        .iter()
        .find(|(k, _)| *k == kind)
        .map_or(&[][..], |(_, f)| *f);
    for (_, fields) in FORCE_FIELDS {
        for key in fields.iter().filter(|k| !own.contains(k)) {
            if let Some(x) = o.get(key) {
                // every kind whose field it is (`damping` is the damper's and the bumper's)
                let whose: Vec<String> = FORCE_FIELDS
                    .iter()
                    .filter(|(_, f)| f.contains(key))
                    .map(|(k, _)| format!("a {k}'s"))
                    .collect();
                return Err(SceneError::new(
                    &o.at(key),
                    format!("{}, on a {kind}", x.brief()),
                    format!(
                        "no {key} on a {kind}: it is {} field (a {kind}'s are {})",
                        whose.join(" and "),
                        own.join(", ")
                    ),
                    format!("remove `{key}`: a {kind}'s fields are {}", own.join(", ")),
                ));
            }
        }
    }
    let known = |key: &str, x: Option<&Json>| match x {
        Some(Json::Str(b)) if bodies.contains(&b.as_str()) => Ok(b.clone()),
        Some(x) => Err(
            SceneError::value(&o.at(key), x, "the name of a body of the scene").adjusted(format!(
                "replace `{key}` with the name of one of the scene's bodies: {}",
                offered_bodies(bodies)
            )),
        ),
        None => Err(SceneError::missing(
            &o.at(key),
            "the name of a body of the scene",
        )),
    };
    let body_a = known("body_a", o.get("body_a"))?;
    let body_b = match o.get("body_b") {
        None | Some(Json::Null) => None,
        x => Some(known("body_b", x)?),
    };
    let point_a = o.vec3("point_a")?;
    let point_b = o.vec3("point_b")?;
    let law = match kind {
        "magnet" => {
            let f0 = o.f64_strict("F0")?;
            let table = o.strict("table")?;
            match (f0, table) {
                (Some(_), Some(_)) => {
                    return Err(SceneError::new(
                        &o.at("table"),
                        "both F0 and table",
                        "a magnet given either by F0 and g0 or by a table, not both",
                        "remove `table`, or remove `F0` and `g0`",
                    ));
                }
                (None, None) => {
                    return Err(SceneError::missing(
                        &o.at("F0"),
                        "a magnet's pull: F0 and g0 (F0 (g0 / (g0 + g))^2), or a table of \
                         [gap, force] rows",
                    )
                    .adjusted("add `F0` (N) and `g0` (m), or a `table` of [gap, force] rows"));
                }
                (Some(f0), None) => {
                    if !(f0 > 0.0) {
                        return Err(SceneError::new(
                            &o.at("F0"),
                            f0.to_string(),
                            "a magnet's pull at no gap > 0 (N)",
                            "raise `F0` above 0 (N)",
                        ));
                    }
                    let Some(g0) = o.f64_strict("g0")? else {
                        return Err(SceneError::missing(
                            &o.at("g0"),
                            "the gap at which the pull falls to a quarter of F0, > 0 (m)",
                        ));
                    };
                    if !(g0 > 0.0) {
                        return Err(SceneError::new(
                            &o.at("g0"),
                            g0.to_string(),
                            "a gap scale > 0 (m)",
                            "raise `g0` above 0 (m)",
                        ));
                    }
                    ForceLaw::Magnet(MagnetLaw::Closed { f0, g0 })
                }
                (None, Some(t)) => {
                    if let Some(x) = o.get("g0") {
                        return Err(SceneError::new(
                            &o.at("g0"),
                            format!("{}, beside a table", x.brief()),
                            "no g0 beside a table: g0 is the closed form's, with F0",
                            "remove `g0`, or replace `table` with `F0`",
                        ));
                    }
                    let Json::Array(rows) = t else {
                        return Err(SceneError::value(
                            &o.at("table"),
                            t,
                            "a list of rows [gap, force]",
                        ));
                    };
                    let mut out = Vec::with_capacity(rows.len());
                    for (i, r) in rows.iter().enumerate() {
                        let x = nums(
                            r,
                            &o.at("table").item(i, None),
                            Some(2),
                            "a row [gap, force]: two numbers",
                        )?;
                        out.push([x[0], x[1]]);
                    }
                    ForceLaw::Magnet(MagnetLaw::Table(out))
                }
            }
        }
        "damper" => {
            let Some(damping) = o.f64_strict("damping")? else {
                return Err(SceneError::missing(
                    &o.at("damping"),
                    "a damper's coefficient > 0 (N s/m)",
                ));
            };
            if !(damping > 0.0) {
                return Err(SceneError::new(
                    &o.at("damping"),
                    damping.to_string(),
                    "a damping coefficient > 0 (N s/m): a damper of none resists nothing",
                    "raise `damping` above 0 (N s/m)",
                ));
            }
            ForceLaw::Damper { damping }
        }
        _ => {
            let Some(stiffness) = o.f64_strict("stiffness")? else {
                return Err(SceneError::missing(
                    &o.at("stiffness"),
                    "a bumper's stiffness > 0 (N/m)",
                ));
            };
            if !(stiffness > 0.0) {
                return Err(SceneError::new(
                    &o.at("stiffness"),
                    stiffness.to_string(),
                    "a stiffness > 0 (N/m)",
                    "raise `stiffness` above 0 (N/m)",
                ));
            }
            let damping = o.f64_strict("damping")?.unwrap_or(0.0);
            if !(damping >= 0.0) {
                return Err(SceneError::new(
                    &o.at("damping"),
                    damping.to_string(),
                    "a damping coefficient >= 0 (N s/m)",
                    "set `damping` to 0 or more (N s/m), or remove it (0 when left out)",
                ));
            }
            let lay = match (o.f64_strict("preload")?, o.f64_strict("rest_length")?) {
                (Some(_), Some(_)) => {
                    return Err(SceneError::new(
                        &o.at("rest_length"),
                        "both preload and rest_length",
                        "laid either at a preload or at a rest length, not both",
                        "remove `rest_length` or `preload`",
                    ));
                }
                (_, Some(l)) if !(l > 0.0) => {
                    return Err(SceneError::new(
                        &o.at("rest_length"),
                        l.to_string(),
                        "a rest length > 0 (m)",
                        "raise `rest_length` above 0 (m)",
                    ));
                }
                (_, Some(l)) => BumperLay::RestLength(l),
                (Some(p), None) if !(p >= 0.0) => {
                    return Err(SceneError::new(
                        &o.at("preload"),
                        p.to_string(),
                        "a bumper's push at the lay >= 0 (N): a bumper never pulls",
                        "set `preload` to 0 or more (N), or lay the bumper by its `rest_length`",
                    ));
                }
                (p, None) => BumperLay::Preload(p.unwrap_or(0.0)),
            };
            ForceLaw::Bumper {
                stiffness,
                damping,
                lay,
            }
        }
    };
    // rung AN.10: a damper's barrel `length`, a damper's alone (a magnet's faces sit at its
    // two points and a bumper's pad at its free length: nothing else of theirs is a length)
    if kind != FORCE_KINDS[1]
        && let Some(x) = o.get("length")
    {
        return Err(SceneError::new(
            &o.at("length"),
            format!("{}, on a {kind}", x.brief()),
            format!(
                "no length on a {kind}: a damper's barrel's alone (a magnet's faces are drawn at \
                 its two points, a bumper's pad at its free length)"
            ),
            "remove `length`, or set `kind` to \"damper\"",
        ));
    }
    Ok(TendonForce {
        name,
        body_a,
        point_a,
        body_b,
        point_b,
        law,
        looks: looks_of(&o, &["size", "length", "color"])?,
    })
}

/// The force laws (rung AD.2, 1.20.0): each read ([`force`]) and its name
/// one of its own.
fn forces(o: &Obj, bodies: &[&str]) -> Result<Vec<TendonForce>, SceneError> {
    let out: Vec<TendonForce> = o
        .list("forces", "force laws")?
        .into_iter()
        .map(|(p, x)| force(x, p, bodies))
        .collect::<Result<_, _>>()?;
    for (i, x) in out.iter().enumerate() {
        if out[..i].iter().any(|y| y.name == x.name) {
            return Err(SceneError::new(
                &o.at("forces").item(i, Some(&x.name)).key("name"),
                format!("{:?}, a second time", x.name),
                "a name unique among the force laws",
                format!(
                    "rename this force law: another already has the name {:?}",
                    x.name
                ),
            ));
        }
    }
    Ok(out)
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
        Some(x) if !(x > 0.0) => Err(SceneError::new(
            &o.at(key),
            x.to_string(),
            what,
            format!("set `{key}` above 0, or remove it"),
        )),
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
#[expect(
    clippy::too_many_lines,
    reason = "the section's lists read in the order the format page states them (rung AD.2's \
              force laws took it one line past the lint's 100)"
)]
pub fn parse_tendons(
    v: &Json,
    path: &Path,
    all: &[Body],
    drives: &[Drive],
) -> Result<Tendons, SceneError> {
    let names: Vec<&str> = all.iter().map(|b| b.name.as_str()).collect();
    let bodies = names.as_slice();
    let o = Obj::of(
        v,
        path.clone(),
        "the tendons section {cables, joints, springs, couplings, pins, slots, laws, forces, settings}",
    )?;
    listed(&o, "tendons", "tendons section")?;
    // rung AN.4 (2.0.0's item 3): `cables` may be empty or absent (until then "a tendons section
    // with at least one cable", which made a mechanism with no cord carry a slack stay between two
    // fixed bodies); a scene with nothing but bodies is refused by the scene's reader, which sees
    // the drives and the scenario's elements too (`Scene::from_doc`'s `cordless`)
    let listed_cables = o.list("cables", "cords")?;
    let paths: Vec<Path> = listed_cables.iter().map(|(p, _)| p.clone()).collect();
    let cables: Vec<TendonCable> = listed_cables
        .into_iter()
        .map(|(p, c)| cable(c, p, all))
        .collect::<Result<_, _>>()?;
    bears_on_resolved(&cables, &paths)?;
    let joints = o
        .list("joints", "joints")?
        .into_iter()
        .map(|(p, j)| joint(j, p, all))
        .collect::<Result<_, _>>()?;
    let any: Vec<AnySpring> = o
        .list("springs", "springs")?
        .into_iter()
        .enumerate()
        .map(|(i, (p, sp))| any_spring(sp, p, i, all))
        .collect::<Result<_, _>>()?;
    // a spring's name is how a run's outputs and events will name it (rung E.3): one each, a
    // joint spring's among them (rung X.2)
    for (i, sp) in any.iter().enumerate() {
        if any[..i].iter().any(|x| x.name() == sp.name()) {
            return Err(SceneError::new(
                &o.at("springs").item(i, Some(sp.name())).key("name"),
                format!("{:?}, a second time", sp.name()),
                "a name unique among the springs",
                format!(
                    "rename this spring: another already has the name {:?}",
                    sp.name()
                ),
            ));
        }
    }
    let (mut springs, mut joint_springs) = (Vec::new(), Vec::new());
    for sp in any {
        match sp {
            AnySpring::Points(x) => springs.push(x),
            AnySpring::Joint(x) => joint_springs.push(x),
        }
    }
    // the couplings (rung U.2, 1.12.0): each read, its name one of its own, and no cycle
    let couplings: Vec<TendonCoupling> = o
        .list("couplings", "couplings")?
        .into_iter()
        .map(|(p, c)| coupling(c, p, all, drives))
        .collect::<Result<_, _>>()?;
    for (i, c) in couplings.iter().enumerate() {
        if couplings[..i].iter().any(|x| x.name == c.name) {
            return Err(SceneError::new(
                &o.at("couplings").item(i, Some(&c.name)).key("name"),
                format!("{:?}, a second time", c.name),
                "a name unique among the couplings",
                format!(
                    "rename this coupling: another already has the name {:?}",
                    c.name
                ),
            ));
        }
    }
    couplings_acyclic(&couplings, &o.at("couplings"))?;
    let (pins, slots) = loops(&o, bodies)?;
    let settings = match o.get("settings") {
        None => TendonSettings {
            step: None,
            newton_tol: None,
            newton_max: None,
            route_check: true,
            route_interval: 0.0,
            strict: false,
        },
        Some(s) => {
            let s = Obj::of(
                s,
                o.at("settings"),
                "the solver settings {step, newton_tol, ...}",
            )?;
            listed(&s, "tendons.settings", "solver settings")?;
            TendonSettings {
                // float(st.get("step", STEP)) ...: absent the named default, null refused
                step: s.f64_strict("step")?,
                newton_tol: s.f64_strict("newton_tol")?,
                newton_max: s.int_strict("newton_max")?,
                route_check: s.get("route_check").is_none_or(Json::truthy),
                route_interval: s.f64_or("route_interval", 0.0)?,
                // rung AI.3: true or false, null and anything else refused by name
                strict: s.bool_or("strict", false)?,
            }
        }
    };
    // the laws (rung Z.2, 1.16.0), read after the settings
    let (laws, law_looks) = laws(&o, all, drives)?;
    Ok(Tendons {
        cables,
        joints,
        springs,
        joint_springs,
        couplings,
        pins,
        slots,
        laws,
        law_looks,
        forces: forces(&o, bodies)?,
        settings,
    })
}
