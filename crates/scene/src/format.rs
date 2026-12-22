//! The scene format's reference (rung V.9): every field a scene file may
//! hold, its type, whether it is required or what it defaults to, the
//! bound Involve's input rules hold it to, and what it means - and
//! [`reference()`], which writes `docs/scene-format.md` from them.
//!
//! The table is keyed by the paths of the format's version 19 (rung AN.7):
//! the element lists at the top level (`cords[]`, `joints[]`, ...), the
//! step's settings in `solver`, no particle solver's field.  The reader of
//! version 19 reads through the reader of versions 1 to 18
//! (`migrate::read_current`), which looks its fields up in this table by
//! their old paths renamed (`migrate::rename_path`).
//!
//! The defaults of the dataclass sections (`bodies[]`, `drives[]`,
//! `scenario`) are not restated here: they are read from the reader's own
//! tables (`normalize`'s `BODY`, `DRIVE`, `SCENARIO`), the ones a scene is
//! filled from.  The bounds are [`crate::validate`]'s
//! [`Limit`]s, named by their [`LIMITS`] names, with their words and
//! reasons.  The structure rules are [`crate::validate::RULES`].
//!
//! Nothing here can go stale silently.  The tests below hold the table to
//! the code: every field the reader looks up while reading
//! `tests/fixtures/format/every_field.json` (moved into version 19's layout)
//! and every scene committed in the repository, renamed as version 19 names
//! it and the particle solver's dropped, is in the table, and every field of the table is looked up;
//! each section's fields are the reader's table's; each bound the table
//! names is the one the validator refuses an out-of-range value with, and
//! a numeric field the table gives no bound has none; a required field
//! left out is refused by name, an optional one is not.  And
//! `docs/scene-format.md` is compared with [`reference()`]'s output by a test
//! (`crates/involve/tests/docs.rs`), so the committed file is the one the
//! code writes: `INVOLVE_WRITE_DOCS=1` rewrites it
//! (`tools/gen_format_docs.sh`).

use std::fmt::Write;

use crate::json::{DumpOptions, dumps};
use crate::legacy::normalize;
use crate::validate::{LIMITS, Limit, RULES};

/// Whether a field must be given, and what it is when it is not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    /// A scene without it is refused, naming it.
    Required,
    /// Left out, it is this (in words or JSON).
    Default(&'static str),
    /// A field of a dataclass section: required or defaulted as the
    /// reader's table (`normalize`) says, which [`reference()`] reads.
    Table,
    /// Required in the case named, else absent (null).
    When(&'static str),
    /// Required on the node type named and refused on every other (rung
    /// K.2: a runner's `guide`): written "none; required on a runner", the
    /// field being absent from every node but that type's.  A body's
    /// `shape` sides take it too (rung AH.8, its attempt 1's verifier's note
    /// 5): a box's `size` is refused on a cylinder even as null, so its row
    /// says "required on a box", not "else null".
    OnKind(&'static str),
}

/// One field of the scene format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Field {
    /// Where it is: object keys joined by `.`, an array's items by `[]`
    /// (`cords[].nodes[].radius`), as an error's path names it
    /// with the indices taken out.
    pub path: &'static str,
    /// Its JSON type, in words (`number (m)`, `[x, y, z] (m)`, `string`).
    pub ty: &'static str,
    /// Required, or its default.
    pub need: Need,
    /// The bounds the input rules hold it to: names in [`LIMITS`] (a table
    /// whose columns have different bounds names each).
    pub limits: &'static [&'static str],
    /// What it is and what reads it.
    pub doc: &'static str,
}

const fn f(
    path: &'static str,
    ty: &'static str,
    need: Need,
    limits: &'static [&'static str],
    doc: &'static str,
) -> Field {
    Field {
        path,
        ty,
        need,
        limits,
        doc,
    }
}

use Need::{Default as D, Required as R, Table as T, When as W};

/// The sections of a scene, in the reference's order: (the path of the
/// object or of an array's items, the heading, what it is).
pub const SECTIONS: &[(&str, &str, &str)] = &[
    (
        "",
        "The document",
        "A scene is one JSON object.  Units are SI throughout - metres, kilograms, seconds, \
         newtons, radians - and every number must be finite.  Frames: the world frame is the \
         scene's; every body has a pose in it (`position`, `quaternion`), and a body's mesh, \
         `com`, `inertia`, guides and every cord node's point and axis are in that body's own \
         frame.  A joint's `axis` (a universal's `axis_a` and `axis_b`), a ball's or a \
         universal's `point`, `gravity` and a load's force are in the world.  A field the format \
         does not have is refused where the reader closes the object (the top level among them, \
         naming the field meant where one is within two edits or its words in another order: \
         `desgin_check` is refused with \"rename `desgin_check` to `design_check`\"), and kept \
         (unread) elsewhere.",
    ),
    (
        "bodies[]",
        "bodies[]: the parts",
        "Each rigid part: its joint (`kind`), its pose, its mass and its mesh.  A `fixed` body \
         never moves; `slide` translates along `axis`; `hinge` turns about `axis` through its \
         `position`; `driven` is a hinge whose angle a drive prescribes; `screw` (rung X.2, \
         1.14.0) travels along `axis` and turns about it through its `position` as it travels, a \
         turn a `pitch`, its coordinate the travel (m) and its `hand` the turn's sign; `free` has \
         six degrees of freedom, on the world (no `parent`; rung AC.2, 1.19.0).  The solver runs \
         it since rung X.3, its thread's friction its `joints[]` entry (`model.md`, \"Friction at \
         a joint\").  Rung AC.2 (1.19.0) reads the joints of more than one coordinate: `ball` \
         turns every way about its `point` (three coordinates, its turn's rotation vector), \
         `cylindrical` turns about its `axis` through its `position` and slides along it (two, \
         `turn` and `travel`), `universal` turns about `axis_a` and about `axis_b`, across it and \
         carried by the first turn, through its `point` (two, `a` and `b`); each of them, and a \
         free body, gives its `mass` and `inertia`.  The solver runs them since 1.19.0 \
         (`model.md`, \"Bodies and their joints\").",
    ),
    (
        "bodies[].shape",
        "bodies[].shape: the solid drawn without a mesh",
        "How the viewer draws a body that has no mesh (rung AH.8, 1.23.0): a `box` with its three \
         sides, or a `cylinder` with its radius and its length along its axis (the shape's own \
         z), in the body's frame, centred on the body's origin or placed by its `offset`.  Sizes \
         are full lengths, as URDF's and SDF's are (not half sizes).  A `sphere` is a later \
         addition.  No solver or output reads it: the body's mass and inertia stay the numbers \
         the scene gives, never derived from it, and the design check only compares them (a WARN \
         where a given inertia's diagonal is more than `SHAPE_INERTIA_FACTOR` times off the \
         solid's of that mass, `model.md`, \"The design check\").  Refused by name: an unknown \
         `type`, a missing side, a field of the other type, a field the shape does not have, null \
         inside it.",
    ),
    (
        "bodies[].shape.offset",
        "bodies[].shape.offset: where the shape sits",
        "The shape's pose in the body's frame (rung AH.8): its origin and its orientation, as \
         a body's own pose is written in the world.  Left out, the shape's frame is the \
         body's.  It lists only these two fields.",
    ),
    (
        "bodies[].guides[]",
        "bodies[].guides[]: analytic contact patches",
        "The surfaces a cord or a stop meets, described exactly (a cylinder, a bore, a rounded \
         edge, a drum's helical groove, a hole, a flat face, a hole's rim) in the body's frame. \
         The start checks hold each guide to its body's mesh (it must lie on it: the scene's \
         `mesh_deflection` is the floor of the tolerance), stops name face guides, and the \
         design check measures bends against them.  Angles about a guide's `axis` are measured \
         from `ref` (its part across the axis) toward `axis x ref`; without `ref`, from world x \
         made perpendicular to the axis (world y for an axis within {REF_FALLBACK_DEG} deg of x).  \
         Which fields \
         a guide has depends on its `kind`; every number of a guide is bounded by GUIDE.",
    ),
    (
        "bodies[].guides[].surface",
        "bodies[].guides[].surface: what a rim's hole exits through",
        "A `plane` (`point`, `normal`) or a `cylinder` (a tube's wall: `point` on its axis, \
         `axis`, `radius`, wider than the hole).",
    ),
    (
        "drives[]",
        "drives[]: what moves the joints",
        "A drive acts on one body's joint: `angle` prescribes its coordinate from a table, \
         `velocity` at a constant rate, `motor` is a DC motor (a torque-speed line, a duty \
         table) whose speed the mechanism decides.",
    ),
    (
        "drives[].current",
        "drives[].current: a motor's current line",
        "The current from the motor's own torque (none while a `noback` holds the joint), for \
         trajectory.npz's `motor_current` and the `motor_current` monitor.",
    ),
    (
        "cords[]",
        "cords[]: the cords",
        "One cord: its stiffness, its size, its friction material, how it is laid, and its route \
         of nodes from first to last.  A `closed` cord (rung AB.2, 1.18.0) is a belt: its last \
         node joins its first, so it has no ends and every node is a `via` or a `wrap`, its \
         segments one for each node, the last from the last node back to the first.  It is laid \
         at a `pretension` or a `slack` over the closed route, one of the two given (`\"slack\": \
         0` lays it at its route's length), and is refused by name with an `end` or a `drum`, \
         with fewer than two nodes, with a `twist`, a `runner` or a `bears_on`, or named by \
         another cord's `bears_on`.  A wrap's `teeth` makes it a timing belt's pulley.  The \
         solver steps both (rung AB.4): a toothed wrap's node holds, the others slip at the \
         capstan bound as a via's.",
    ),
    (
        "cords[].nodes[]",
        "cords[].nodes[]: a cord's route",
        "An `end` (a knot or ball fixed to its body) or a `drum` at each end of the route; `via` \
         (a hole or fairlead the cord slides through, with friction), `wrap` (round a cylinder or \
         a rounded edge, with capstan friction) and `runner` between.  Every point and axis is in \
         the node's body's frame.  A drum pays the cord out along a pitched winding: `radius` x \
         angle, advancing `pitch` a turn.  A `runner` (rung K.2, 1.10.0) is a point of a twisted \
         sleeve that slides along a `cylinder` guide of its body, with friction against it: its \
         `guide` names the guide, its `point` is where it is laid, projected onto the guide's \
         axis.  It stands between two twisted segments, or between a twisted segment and an \
         `end`, and is refused by name anywhere else, as is a guide that is missing, not a \
         `cylinder` or on another body.  The solver runs it (`model.md`, \"Runners\").",
    ),
    (
        "cords[].nodes[].bears_on[]",
        "cords[].nodes[].bears_on[]: what a runner's pressure bears on",
        "A runner's pressure on its core bears on these nodes of other cords (rung K.2, 1.10.0): \
         each a `via` or a `wrap` on the runner's body, named by its cord and its index in that \
         cord's route, whose friction gains the pressure as added normal force.  A cord that is \
         missing, a node past its route, the runner's own cord, a node on another body, a node \
         that is not a `via` or a `wrap` and a node named twice are each refused by name.  The \
         solver runs it (`model.md`, \"Runners\").",
    ),
    (
        "cords[].nodes[].twist",
        "cords[].nodes[].twist: a twisted segment",
        "The segment from this node to the next runs as a helix on a cylinder, twisted by the \
         turns laid and by the relative rotation of the two nodes' bodies about its axis: a \
         fabric sleeve twisted round what it covers, or a twisted string pair (rung J.1, 1.9.0).  \
         The cylinder's `axis`, `point` and `radius` have the meaning, the names and the bounds a \
         `cylinder` guide gives them (`bodies[].guides[]`), in the node's body's frame; the \
         node's own `point` stays where the fibre is tied.  A twist stands on a segment whose two \
         nodes are each an `end` or a `runner`: with no runner, the first node of a route of two \
         `end` nodes.  It is refused by name anywhere else (a `via`, a `wrap`, a `drum`, the \
         route's last node, a segment to one of those).  On a `runner` (rung K.2) the cylinder is \
         the runner's guide's: its `radius`, `axis` and `point` are not given, and are refused by \
         name if they are.  The solver runs it since rung J.3.",
    ),
    (
        "cords[].nodes[].twist.bears_on[]",
        "cords[].nodes[].twist.bears_on[]: what a sleeve's pressure bears on",
        "A twisted segment's pressure on its core bears on these nodes of other cords (rung K.2, \
         1.10.0): each a `via` or a `wrap` on the body of the node that starts the segment, named \
         by its cord and its index in that cord's route, whose friction gains the pressure as \
         added normal force (the blade strings' vias inside a sleeve).  Its refusals are a \
         runner's `bears_on[]`'s.  The solver runs it (`model.md`, \"Runners\").",
    ),
    (
        "joints[]",
        "joints[]: joint friction and limits",
        "One entry for each body whose joint has friction, drag, a thrust bearing, a no-back or a \
         duty cap.  On a screw (rung X.2, 1.14.0) it is the thread's: its `mu` with the thread's \
         mean `radius` (refused without it) and an optional `flank_angle`, the effective \
         coefficient `mu / cos(flank_angle)`, and its `drag` in N along the travel.  A hinge's \
         entry may give its `pin_radius` (rung AA.2, 1.17.0), the radius its friction acts at \
         against the pin's radial load, and a hinge's or a slide's its `pin` (below), what the \
         design check holds the joint's load to.  The solver reads a `mu` beside a pin radius \
         against the joint's reaction (`model.md`, \"Friction at a joint\").  A ball's entry \
         gives its `damping` (rung AC.4, 1.19.0): its turn's viscous damping against its parent.  \
         Since rung AC.6 the joints of more than one coordinate have friction, a row on each \
         coordinate, its normal force the joint's reaction: a ball's `mu` with its `pin_radius` \
         and a `drag`; a cylindrical's `mu` (its travel's row, a slide's) with a `pin_radius` or \
         a `radius` for its turn's (a hinge's); a universal's `mu` with a `pin_radius` or a \
         `radius`, and a `drag`, on each axis.  The solver refuses by name a ball's `radius`, a \
         cylindrical's `drag`, a `mu` without the radius it acts at, and any friction on a free \
         body.",
    ),
    (
        "joints[].pin",
        "joints[].pin: the joint's pin",
        "The pin a hinge turns on or a slide rides on (rung AA.2, 1.17.0): its radius, its \
         material and the load it breaks at, as a cord's (`break_load` over `safety_factor` \
         is its limit).  A hinge's friction radius is its `radius` when the entry gives no \
         `pin_radius` (one pin: the two given unequal are refused).  Refused by name on a \
         body with no joint (`fixed` or `free`) and on a `screw`, and with a radius or a \
         `break_load` at or below 0 or a `safety_factor` below 1.",
    ),
    (
        "springs[]",
        "springs[]: linear springs",
        "A spring with a damper between a point of one body and a point of another, or of the \
         world (rung E.2, 1.6.0).  Its force along the line between them is k (L - L0) + c dL/dt, \
         positive stretched: it pulls when stretched and pushes when compressed.  Its travel, \
         `min_length` to `max_length`, is judged, not enforced: the design check refuses a spring \
         beyond it at rest or along the stroke, and a run's `spring_travel` event says when it \
         leaves it.  Its sizes, `diameter`, `wire_diameter` and `turns` (rung F.3, 1.7.0), are \
         optional and read by no solver and no output: the stiffness stays `stiffness`, and the \
         design check judges them.  They describe a helical coil, the only spring the viewer \
         draws: a joint spring that is a flat spiral, a reed or a damper of stiffness 0 has no \
         coil to give and is drawn as a coil all the same, at the sizes given or the viewer's \
         (rung AM.15, GitHub #44).  A spring that names a `joint` (rung X.2, 1.14.0) is a joint \
         spring: no points, it acts on that body's own coordinate q (rad on a hinge, m on a slide \
         or a screw), its moment or force k (q - q0) + c dq/dt, positive wound past its rest q0 \
         toward +q (a torsion spring on a lid, a living hinge's web); it is laid at a `preload` \
         (q0 = -preload / k) or at a `rest` (q0), not both, and its travel is `max_deflection`.  \
         The solver runs it since rung X.4 (`model.md`, \"Springs\").",
    ),
    (
        "couplings[]",
        "couplings[]: gears, racks and worms",
        "A ratio between two bodies' joint coordinates, as two gears, a rack and its pinion, a \
         worm and its wheel or a gear train's mesh holds it, with a loss and a dead band (rung \
         U.2, 1.12.0): `body_b`'s coordinate follows `body_a`'s at the ratio, within the \
         `backlash` either way of where they are laid.  No teeth are modelled: the teeth decide \
         the ratio, the efficiency and the backlash, and the scene says them.  The ratio is given \
         as a number (`ratio`, q_b per q_a) on two hinges or two slides, or derived from the \
         pitch radii: both on two hinges, the hinge's alone on a hinge and a slide (a rack, its \
         metres a radian; a `ratio` there is refused).  The two bodies each have one joint \
         coordinate (a `hinge`, a `driven` hinge or a `slide`), their joints on one parent (a \
         planetary train's moving carrier is refused), not both given by a drive; couplings close \
         no cycle over the bodies.  The solver runs it (rungs U.3 and U.4): the ratio and the \
         band as a row of the step with its multiplier, the torque or force on `body_b`, and an \
         `efficiency` under 1 as a friction bounded by (1 / efficiency - 1) times the torque the \
         mesh passes, on `body_a`'s coordinate, or on `body_b`'s (the bound scaled by 1 / \
         |ratio|) where `body_a` is given by a drive, so a mesh under one half cannot be driven \
         back (a worm's self-locking); its loss is booked in the energy record's `slide`.  A pose \
         the pitch radii do not fit is refused by name.",
    ),
    (
        "pins[]",
        "pins[]: pins that close a loop",
        "A pin joining a point of one body to a point of another (rung W.2, 1.13.0): a linkage's \
         joint where its bodies' tree closes into a loop (a four-bar's coupler on its rocker, a \
         crank-slider's rod on its slider).  Each body keeps its own joint on its own chain; the \
         pin makes `body_a`'s `point_a` and `body_b`'s `point_b`, each in its own body's frame, \
         one point in the plane normal to `axis` (given in `body_a`'s frame), about which the two \
         turn freely.  Which joint of the loop is the pin is the maker's choice.  Each body has a \
         joint coordinate on its chain to the world (a `hinge`, a `driven` hinge or a `slide`, \
         itself or a parent), the two are not one body, the axis is not zero, and the scene is \
         drawn closed: the two points meet at the scene's pose within PIN_GAP, the distance named \
         when they do not (the reader never moves a body to close a pin).  Pins and slots \
         together are at most PINS a scene, and their names are unique among both.  The solver \
         closes the loop by the pin's force (rung W.3): its two rows enter the step, their \
         multipliers the pin's reaction (`model.md`, \"Closed loops\").",
    ),
    (
        "slots[]",
        "slots[]: slots that close a loop",
        "A point of one body riding on a line of another (rung W.2, 1.13.0): a pin in a slot, a \
         slotted lever.  `body_a`'s `point_a` (in its frame) stays on the line through \
         `line_point` along `line_dir` (both in `body_b`'s frame), in the one direction normal to \
         the line and to `axis` (in `body_b`'s frame too).  Its bodies, its directions, its name \
         and the count are held as a pin's are, and the point lies on the line at the scene's \
         pose within PIN_GAP.  The solver closes the loop by the slot's force (rung W.3): its one \
         row enters the step, its multiplier the slot's reaction (`model.md`, \"Closed loops\").",
    ),
    (
        "laws[]",
        "laws[]: laws between two joints",
        "A one-sided law between two bodies' joint coordinates, given as a table (rung Z.2, \
         1.16.0): `body_b`'s coordinate stays on one side of `f(q_a)`, `f` read from `profile`, \
         rows of (q_a, f) with `q_a` strictly increasing: a cam's lift against its angle, a \
         ratchet's pawl against its wheel, a detent's notch.  The follower may leave its profile \
         (the law opens) and land on it again; the force that holds it there is never negative.  \
         `sense` says which side: `\">=\"` (q_b >= f(q_a), a follower pressed onto its cam) or \
         `\"<=\"`; a two-sided law (a grooved cam) is two entries, one of each.  Between rows the \
         table is read straight (`interp` `\"linear\"`, the default) or as the cubic spline \
         through the rows (`\"spline\"`, smooth to its second derivative, what a lift-off claim \
         reads).  A `period` makes the table repeat in `q_a` (a ratchet's tooth pitch): it is the \
         table's span, its last row's `q_a` less its first's, and the table closes, its last \
         row's `f` its first's; a tooth's face is written as rows of finite slope, not as a drop. \
         Each body has one joint coordinate (a `hinge`, a `driven` hinge or a `slide`), the two \
         are not one body and not both given by a drive.  `point`, on `body_b` in its frame, is \
         where the two touch (a knife edge, a roller's centre, a pawl's tip), and friction acts \
         there: a `mu` is refused without one.  The solver runs it (`model.md`, \"Laws between \
         joints\").",
    ),
    (
        "forces[]",
        "forces[]: magnets, dampers and bumpers",
        "A force between a point of one body and a point of another, or of the world, given by a \
         law of their distance L and its rate (rung AD.2, 1.20.0), along the line between them as \
         a spring's is; `kind` says which.  A `magnet` pulls with `F0 (g0 / (g0 + g))^2`, the gap \
         g the distance between its two points (no axis, no dipole's torque): `F0` is its pull \
         with the points together and `g0` the gap at which the pull has fallen to a quarter, so \
         its holding force at a seat is the law at the seat's gap; or by a `table` of [gap, \
         force] rows read straight between rows, its first gap 0, its gaps increasing, its forces \
         never rising and never negative and its last force 0 (the pull meets the zero beyond the \
         table), not both.  A `damper` resists at `damping` times dL/dt, no stiffness.  A \
         `bumper` pushes only while compressed, shorter than its free length L0, with `stiffness` \
         (L0 - L) - `damping` dL/dt, and never pulls (a push the damping would turn into a pull \
         is held at 0); it is laid at a `rest_length` L0 or at a `preload`, its push at the lay \
         (L0 = L + preload / k), not both.  A field of another kind is refused by name.  The \
         solver runs each (`model.md`, \"Force laws\").",
    ),
    (
        "loads[]",
        "loads[]: external forces",
        "A force on a body, from a table of times.",
    ),
    (
        "stops[]",
        "stops[]: faces that meet",
        "Two face guides (on two bodies) that stop a joint when they meet.",
    ),
    (
        "contacts[]",
        "contacts[]: patches that touch",
        "Two guides on two bodies that touch (rung Y.2, 1.15.0): a latch's hook on its catch, a \
         detent's nose on its notch, a pin in its slot.  The contact is one-sided, a normal force \
         that pushes and never pulls and is zero while the gap is open, with Coulomb friction in \
         the plane where they touch; it takes no energy back.  The two guides' kinds make one of \
         four pairs: a point on a face (`guide_a` a `face`, its `point`), a cylinder on a face, a \
         cylinder in a bore (a full turn, parallel to the cylinder, the clearance their radii's \
         difference), an edge on a face (a torus, or a straight fillet).  The solver runs it \
         (`model.md`, \"Contacts\").",
    ),
    (
        "scenario",
        "scenario: the run's world",
        "How long the run is, how often it records a frame, and gravity (decision 12 of 2.0.0: \
         the loads, the stops and the contacts, which this section held through version 18, \
         stand at the top level beside the other elements).",
    ),
    (
        "solver",
        "solver: the step",
        "The implicit step (backward Euler, a semi-smooth Newton) and the route checks.  Left \
         out, each is the solver's own default.",
    ),
    (
        "acknowledged[]",
        "acknowledged[]: design findings accepted",
        "Each entry turns the design check's findings it matches into notes that never refuse \
         (`involve check`; README, \"The design check\").",
    ),
];

/// Every field, section by section in [`SECTIONS`]' order.
pub const FIELDS: &[Field] = &[
    // the document
    f(
        "involve_scene",
        "integer",
        R,
        &[],
        "The format's version, {FORMAT_VERSION}: the format 2.0 (Involve 2.0.0 and later).  The \
         input commands (`involve run`, `check`, `pack`) refuse every earlier version, 1 to \
         {LAST_OLD_VERSION}, by name, with the one remedy: `involve migrate`, which rewrites a scene of any \
         earlier version as this one and says what it dropped and moved (`migrating.md`).  The \
         writer (`Scene::to_json`) writes {FORMAT_VERSION} whatever the scene holds.",
    ),
    f(
        "friction",
        "[[material, material, mu], ...]",
        D("[]"),
        &["MU"],
        "The friction table: the coefficient between two materials (either order).  A cord's \
         `material` against a node's (or its body's) gives a via's or a wrap's friction; a \
         joint's body against its parent's gives a slide's.  A pair not listed has none.",
    ),
    f(
        "bodies",
        "list of objects",
        R,
        &[],
        "The parts (below): at least one.",
    ),
    f(
        "drives",
        "list of objects",
        D("[]"),
        &[],
        "The drives (below).",
    ),
    // the elements' lists (rung AN.7: through version 18 the `tendons` section's)
    f(
        "cords",
        "list of objects",
        D("[]"),
        &[],
        "The cords (below), none or more (rung AN.4, 2.0.0): a scene with none has a drive or another \
         element, and its outputs' cord tables are empty.",
    ),
    f(
        "joints",
        "list of objects",
        D("[]"),
        &[],
        "Joint friction and limits (below).",
    ),
    f(
        "springs",
        "list of objects",
        D("[]"),
        &[],
        "Linear springs (below; rung E.2, 1.6.0).",
    ),
    f(
        "couplings",
        "list of objects",
        D("[]"),
        &[],
        "Couplings between two joint coordinates (below; rung U.2, 1.12.0).",
    ),
    f(
        "pins",
        "list of objects",
        D("[]"),
        &["PINS"],
        "Pins that close a loop (below; rung W.2, 1.13.0).",
    ),
    f(
        "slots",
        "list of objects",
        D("[]"),
        &["PINS"],
        "Slots that close a loop (below; rung W.2, 1.13.0).",
    ),
    f(
        "laws",
        "list of objects",
        D("[]"),
        &[],
        "Laws between two joint coordinates: cams, ratchets, detents (below; rung Z.2, \
         1.16.0).",
    ),
    f(
        "forces",
        "list of objects",
        D("[]"),
        &[],
        "Force laws between two points: magnets, dampers, bumpers (below; rung AD.2, \
         1.20.0).",
    ),
    f(
        "loads",
        "list of objects",
        D("[]"),
        &[],
        "External loads (below).",
    ),
    f(
        "stops",
        "list of objects",
        D("[]"),
        &[],
        "Joint stops (below).",
    ),
    // rung Y.2 (1.15.0): written only when given (WRITTEN_WHEN_SET)
    f(
        "contacts",
        "list of objects",
        D("[]"),
        &[],
        "Contacts between patches (below).  Written only when given.",
    ),
    f(
        "scenario",
        "object",
        D("every field its default"),
        &[],
        "The scenario (below).",
    ),
    f(
        "solver",
        "object",
        D("every field its default"),
        &[],
        "The step (below).",
    ),
    f(
        "mesh_deflection",
        "number (m) or null",
        W("when a body has guides"),
        &["DEFLECTION"],
        "The chordal deflection the meshes were made at (> 0): the start checks floor each \
         guide's tolerance at it.",
    ),
    f(
        "min_wall",
        "number (m) or null",
        D("null"),
        &["MIN_WALL"],
        "The thinnest wall the parts' process makes (a design value; kept).",
    ),
    f(
        "design_check",
        "boolean",
        D("false"),
        &[],
        "true enforces the design check on `involve run`: a REFUSE finding stops the run before \
         it starts (as `--design` does).",
    ),
    f(
        "acknowledged",
        "list of objects",
        D("[]"),
        &[],
        "Design findings accepted (below).",
    ),
    // bodies[]
    f(
        "bodies[].name",
        "string",
        T,
        &[],
        "Its name, unique among the bodies: nodes, joints, drives, loads and stops name it.",
    ),
    f(
        "bodies[].kind",
        // every name in `model::KINDS`, in its order: held to it by
        // `the_kind_row_lists_every_kind` (AC.2 attempt 3, the verifier's defect 2)
        "\"fixed\", \"free\", \"slide\", \"hinge\", \"driven\", \"screw\", \"ball\", \
         \"cylindrical\" or \"universal\"",
        T,
        &[],
        "Its joint (the section's text).",
    ),
    f(
        "bodies[].mesh",
        "string or null",
        T,
        &[],
        "Its STL file, relative to the scene file, in the body's frame (m).  The start checks, \
         the route monitors and the viewer read it; a body without one is not drawn and no cord \
         is checked against it.",
    ),
    f(
        "bodies[].material",
        "string",
        T,
        &[],
        "Its material, for the friction table.",
    ),
    f(
        "bodies[].position",
        "[x, y, z] (m)",
        T,
        &["LENGTH"],
        "Its frame's origin in the world.",
    ),
    f(
        "bodies[].quaternion",
        "[x, y, z, w]",
        T,
        &["QUATERNION"],
        "Its frame's orientation in the world (normalised when read).",
    ),
    f(
        "bodies[].mass",
        "number (kg) or null",
        T,
        &["MASS"],
        "Its mass.  A moving body needs one: no mass is taken from its mesh (a fixed body on the \
         world needs none).",
    ),
    f(
        "bodies[].com",
        "[x, y, z] (m) or null",
        T,
        &["LENGTH"],
        "Its centre of mass in its own frame.  Left out, the body's origin.",
    ),
    f(
        "bodies[].inertia",
        "3x3 (or 9 numbers) (kg m^2) or null",
        T,
        &["INERTIA", "INERTIA_OFF"],
        "Its inertia about the centre of mass, in its own frame.  Left out, zero, so a body \
         turning on a hinge or a driven axis has only its mass off the axis to move, and one left \
         with none (its com on the axis) that no angle table holds is refused by `involve check` \
         and `involve run` alike.",
    ),
    f(
        "bodies[].axis",
        "[x, y, z] or null",
        T,
        &["DIRECTION"],
        "A slide's direction, a hinge's (or driven body's) axis, a screw's or a cylindrical \
         joint's, world frame (at the scene's pose: with a `parent` it moves with the parent).  \
         Required for those kinds; refused on a `ball` and a `universal`.",
    ),
    // a screw's thread (rung X.2, 1.14.0): written only when given (WRITTEN_WHEN_SET), required
    // on a screw and refused on any other kind; the pitch's form is the reader's, its size
    // SCREW_PITCH
    f(
        "bodies[].pitch",
        "number (m) or null",
        T,
        &["SCREW_PITCH"],
        "A screw's pitch: its travel a turn, > 0 (a lead screw's lead; a multi-start thread's \
         lead, not its thread spacing).  Its turn is 2 pi q / `pitch` for a travel q.  Required \
         on a screw, refused on any other kind.  Written only when given.",
    ),
    f(
        "bodies[].hand",
        "\"right\", \"left\" or null",
        T,
        &[],
        "A screw's hand: a `right`-hand screw turning positively about its `axis` (the right \
         hand's rule) advances along +`axis`, a `left`-hand one along -`axis`.  Required on a \
         screw, refused on any other kind.  Written only when given.",
    ),
    // a joint of more than one coordinate's fields (rung AC.2, 1.19.0): written only when given
    // (WRITTEN_WHEN_SET), required on their kinds and refused on any other; their sizes LENGTH
    // and DIRECTION, the two axes across each other within AXES_PARALLEL's bound (a rule)
    f(
        "bodies[].point",
        "[x, y, z] (m) or null",
        T,
        &["LENGTH"],
        "A `ball`'s or a `universal`'s point, world frame at the scene's pose (as a hinge's \
         pivot, its `position`, is: with a `parent` it moves with the parent): the centre it \
         turns about.  Required on those kinds, refused on any other.  Written only when given.",
    ),
    f(
        "bodies[].axis_a",
        "[x, y, z] or null",
        T,
        &["DIRECTION"],
        "A `universal`'s first axis, world frame at the scene's pose (with a `parent` it moves \
         with the parent): its coordinate `a` is the turn about it.  Required on a universal, \
         refused on any other kind.  Written only when given.",
    ),
    f(
        "bodies[].axis_b",
        "[x, y, z] or null",
        T,
        &["DIRECTION", "AXES_PARALLEL"],
        "A `universal`'s second axis, world frame at the scene's pose, across `axis_a` (the \
         cosine of the angle between the two within AXES_PARALLEL's bound) and carried by the \
         turn about it: its coordinate `b` is the turn about it.  Required on a universal, \
         refused on any other kind.  Written only when given.",
    ),
    f(
        "bodies[].parent",
        "string",
        T,
        &["CHAIN"],
        "The body its joint is on (a serial joint): an elbow's parent is the upper arm.  Left \
         out, the world, as in every scene before it.  The body's `position`, `quaternion` and \
         `axis` are given at the scene's pose like any other's and move with its parent's; its \
         coordinate (a slide's travel, a hinge's angle, a drive's table) is relative to the \
         parent, and the trajectory's poses are in the world.  A fixed body with a parent is \
         carried by it.  Another body of the scene, not itself, its chain of parents ending at \
         the world.  Written only when given.",
    ),
    f(
        "bodies[].guides",
        "list of objects",
        T,
        &[],
        "Its guides (below).",
    ),
    f(
        "bodies[].color",
        "string \"#rrggbb\" or null",
        T,
        &[],
        "Its colour: a `#` and six hexadecimal digits (rung F.3, 1.7.0).  No solver, check or \
         output reads it.  The viewer draws the body in it as given (rung F.9), and in its kind's \
         colour when it is left out.  Written only when given.",
    ),
    f(
        "bodies[].shape",
        "object or null",
        T,
        &[],
        "The solid the viewer draws the body as where it has no mesh: a box or a cylinder (below; \
         rung AH.8, 1.23.0).  No solver or output reads it; the design check reads it only to \
         warn where the body's given inertia is far from the solid's.  Null is not given, as a \
         `color`'s is.  Written only when given.",
    ),
    f(
        "bodies[].shape.type",
        "\"box\" or \"cylinder\"",
        R,
        &[],
        "The solid: a `box` (its `size`) or a `cylinder` (its `radius` and `length`).  Any \
         other type is refused by name; a `sphere` is a later addition.",
    ),
    f(
        "bodies[].shape.size",
        "[x, y, z] (m)",
        Need::OnKind("box"),
        &["DISPLAY_LENGTH"],
        "A box's three sides along the shape's x, y and z, full lengths, centred on its \
         origin.  Required on a box (three numbers), refused on a cylinder.",
    ),
    f(
        "bodies[].shape.radius",
        "number (m)",
        Need::OnKind("cylinder"),
        &["DISPLAY_LENGTH"],
        "A cylinder's radius.  Required on a cylinder, refused on a box.",
    ),
    f(
        "bodies[].shape.length",
        "number (m)",
        Need::OnKind("cylinder"),
        &["DISPLAY_LENGTH"],
        "A cylinder's length along its axis, the shape's z, centred on its origin.  Required \
         on a cylinder, refused on a box.",
    ),
    f(
        "bodies[].shape.offset",
        "object",
        D("null (the body's frame)"),
        &[],
        "Where the shape sits in the body's frame (below).",
    ),
    f(
        "bodies[].shape.offset.position",
        "[x, y, z] (m)",
        D("[0, 0, 0]"),
        &["LENGTH"],
        "The shape's origin in the body's frame.",
    ),
    f(
        "bodies[].shape.offset.quaternion",
        "[x, y, z, w]",
        D("[0, 0, 0, 1]"),
        &["QUATERNION"],
        "The shape's orientation in the body's frame, x y z w (normalised where used, its \
         length held as a body's quaternion's is).",
    ),
    // bodies[].guides[]
    f(
        "bodies[].guides[].kind",
        "\"cylinder\", \"bore\", \"edge\", \"helix\", \"aperture\", \"face\" or \"rim\"",
        R,
        &[],
        "What patch it is: `cylinder` (met from outside) and `bore` (from inside): `axis`, \
         `radius`, `z0`-`z1` along the axis, `a0`-`a1` about it.  `edge`: a rounded edge, the \
         tube of `radius_minor` round a circle of `radius_major` about `axis` (a torus; \
         `a0`-`a1` about the axis, `b0`-`b1` round the tube from the outward radial toward \
         +axis), or with `radius_major` 0 a straight fillet along `axis` (`z0`-`z1`, `b0`-`b1` \
         about the line); `radius_minor` 0 is the sharp edge itself.  `helix`: a drum's groove \
         (`axis`, `radius` of the cutter's centre line, `groove_radius`, `z0`-`z1`, `pitch`, \
         `hand`, `phase`, `extent`, and optionally the land: `crest`, `crest_z0`, `crest_z1`). \
         `aperture`: a plane with a round hole (`normal`, `radius`, `radius_out`).  `face`: a \
         flat face, an annulus (`normal`, `radius_in`, `radius_out`, `a0`-`a1`) or, with `u`, \
         a rectangle (`normal`, `u`, `u0`-`u1`, `v0`-`v1`).  `rim`: a round hole's sharp exit \
         (`axis`, `radius`, `a0`-`a1`, `surface`).",
    ),
    f(
        "bodies[].guides[].name",
        "string or null",
        D("null"),
        &[],
        "Its name: several patches of one surface share it, and a stop names its faces by it.",
    ),
    f(
        "bodies[].guides[].point",
        "[x, y, z] (m)",
        D("[0, 0, 0]"),
        &["GUIDE"],
        "Its centre or origin, in the body's frame.",
    ),
    f(
        "bodies[].guides[].axis",
        "[x, y, z]",
        R,
        &["GUIDE"],
        "cylinder, bore, edge, helix, rim: the axis (not zero; made unit).",
    ),
    f(
        "bodies[].guides[].ref",
        "[x, y, z] or null",
        D("from world x"),
        &["GUIDE"],
        "Where angles about the axis (or a face's normal) are measured from.",
    ),
    f(
        "bodies[].guides[].radius",
        "number (m)",
        R,
        &["GUIDE"],
        "cylinder, bore, rim: the radius; helix: the cutter's centre line's radius; aperture: \
         the hole's.",
    ),
    f(
        "bodies[].guides[].z0",
        "number (m)",
        R,
        &["GUIDE"],
        "cylinder, bore, helix, a straight edge: where the patch starts along the axis from \
         `point`.",
    ),
    f(
        "bodies[].guides[].z1",
        "number (m)",
        R,
        &["GUIDE"],
        "... and where it ends.",
    ),
    f(
        "bodies[].guides[].a0",
        "number (rad)",
        D("0"),
        &["GUIDE"],
        "cylinder, bore, edge (a torus), face (an annulus), rim: where the range about the axis \
         starts.",
    ),
    f(
        "bodies[].guides[].a1",
        "number (rad)",
        D("2 pi"),
        &["GUIDE"],
        "... and where it ends (a range of a turn or more is the whole turn).",
    ),
    f(
        "bodies[].guides[].b0",
        "number (rad)",
        D("0"),
        &["GUIDE"],
        "edge: where the range round the tube starts.",
    ),
    f(
        "bodies[].guides[].b1",
        "number (rad)",
        D("2 pi"),
        &["GUIDE"],
        "edge: ... and where it ends.",
    ),
    f(
        "bodies[].guides[].radius_major",
        "number (m)",
        R,
        &["GUIDE"],
        "edge: the rim circle's radius (0: a straight edge).",
    ),
    f(
        "bodies[].guides[].radius_minor",
        "number (m)",
        R,
        &["GUIDE"],
        "edge: the rounding's radius (0: the sharp edge).",
    ),
    f(
        "bodies[].guides[].groove_radius",
        "number (m)",
        R,
        &["GUIDE"],
        "helix: the groove tube's radius, between 0 and `radius`.",
    ),
    f(
        "bodies[].guides[].pitch",
        "number (m)",
        R,
        &["GUIDE"],
        "helix: the axial advance a turn, > 0.",
    ),
    f(
        "bodies[].guides[].hand",
        "number",
        D("1"),
        &["GUIDE"],
        "helix: its sign is the helix's hand (0 counts as +1).",
    ),
    f(
        "bodies[].guides[].phase",
        "number (rad)",
        D("0"),
        &["GUIDE"],
        "helix: the centre line's angle at `z0`.",
    ),
    f(
        "bodies[].guides[].extent",
        "number (rad)",
        R,
        &["GUIDE"],
        "helix: the groove's angular extent below the crest, in (0, pi].",
    ),
    f(
        "bodies[].guides[].crest",
        "number (m) or null",
        D("no land"),
        &["GUIDE"],
        "helix: the land's radius between the grooves.",
    ),
    f(
        "bodies[].guides[].crest_z0",
        "number (m)",
        D("z0 - pitch / 2"),
        &["GUIDE"],
        "helix: where the land starts.",
    ),
    f(
        "bodies[].guides[].crest_z1",
        "number (m)",
        D("z1 + pitch / 2"),
        &["GUIDE"],
        "helix: where the land ends.",
    ),
    f(
        "bodies[].guides[].normal",
        "[x, y, z]",
        R,
        &["GUIDE"],
        "aperture, face: the plane's outward normal.",
    ),
    f(
        "bodies[].guides[].radius_in",
        "number (m)",
        D("0"),
        &["GUIDE"],
        "face (an annulus): the inner radius.",
    ),
    f(
        "bodies[].guides[].radius_out",
        "number (m) or null",
        D("unbounded"),
        &["GUIDE"],
        "face (an annulus), aperture: the outer radius (null or 0: unbounded).",
    ),
    f(
        "bodies[].guides[].u",
        "[x, y, z]",
        D("an annulus"),
        &["GUIDE"],
        "face: given, the face is a rectangle with this first direction (its part in the \
         plane); the second is `normal x u`.",
    ),
    f(
        "bodies[].guides[].u0",
        "number (m)",
        R,
        &["GUIDE"],
        "face (a rectangle): from, along u.",
    ),
    f(
        "bodies[].guides[].u1",
        "number (m)",
        R,
        &["GUIDE"],
        "face (a rectangle): to, along u.",
    ),
    f(
        "bodies[].guides[].v0",
        "number (m)",
        R,
        &["GUIDE"],
        "face (a rectangle): from, along v.",
    ),
    f(
        "bodies[].guides[].v1",
        "number (m)",
        R,
        &["GUIDE"],
        "face (a rectangle): to, along v.",
    ),
    f(
        "bodies[].guides[].surface",
        "object",
        R,
        &[],
        "rim: the surface the hole exits through (below).",
    ),
    // bodies[].guides[].surface
    f(
        "bodies[].guides[].surface.type",
        "\"plane\" or \"cylinder\"",
        R,
        &[],
        "Which surface.",
    ),
    f(
        "bodies[].guides[].surface.point",
        "[x, y, z] (m)",
        R,
        &["GUIDE"],
        "A point of the plane, or of the cylinder's axis.",
    ),
    f(
        "bodies[].guides[].surface.normal",
        "[x, y, z]",
        R,
        &["GUIDE"],
        "plane: its normal (not along the hole).",
    ),
    f(
        "bodies[].guides[].surface.axis",
        "[x, y, z]",
        R,
        &["GUIDE"],
        "cylinder: its axis.",
    ),
    f(
        "bodies[].guides[].surface.radius",
        "number (m)",
        R,
        &["GUIDE"],
        "cylinder: its radius, larger than the hole's.",
    ),
    // drives[]
    f(
        "drives[].body",
        "string",
        T,
        &[],
        "The body whose joint it drives.",
    ),
    f(
        "drives[].type",
        "\"angle\", \"velocity\" or \"motor\"",
        T,
        &[],
        "What kind of drive (the section's text).",
    ),
    // rung AC.2 (1.19.0): written only when given (WRITTEN_WHEN_SET)
    f(
        "drives[].on",
        "\"turn\", \"travel\", \"a\", \"b\" or null",
        T,
        &[],
        "The coordinate it drives on a body of two: `turn` or `travel` on a `cylindrical` joint \
         (an `angle` table's q in rad on the turn, m on the travel), `a` or `b` on a `universal` \
         (its turn about `axis_a` or `axis_b`, rad).  Required there, refused on any other kind \
         (a one-coordinate joint's drive drives its one); no drive is on a `ball` or a `free` \
         body, whose turn is a rotation vector, not an angle.  Written only when given.",
    ),
    f(
        "drives[].angle",
        "[[t, q], ...] or null",
        T,
        &["TABLE_TIME", "DRIVE_VALUE"],
        "angle: the joint coordinate q (rad, or m on a slide) at time t (s), linear between \
         rows.",
    ),
    f(
        "drives[].velocity",
        "number or null",
        T,
        &["DRIVE_VALUE"],
        "velocity: the rate (rad/s, or m/s on a slide).",
    ),
    f(
        "drives[].stall_torque",
        "number (N m) or null",
        T,
        &["TORQUE"],
        "motor: the torque at standstill and full duty.",
    ),
    f(
        "drives[].noload_speed",
        "number (rad/s) or null",
        T,
        &["SPEED"],
        "motor: the speed with no load at full duty.",
    ),
    f(
        "drives[].duty",
        "[[t, duty], ...] or null",
        T,
        &["TABLE_TIME", "DUTY"],
        "motor: the duty (-1 to 1) at time t (s), linear between rows; the sign is the way it \
         turns.",
    ),
    f(
        "drives[].torque_limit",
        "number (N m) or null",
        T,
        &["TORQUE"],
        "motor: |torque| at most this (a current limit).",
    ),
    f(
        "drives[].current",
        "object or null",
        T,
        &[],
        "motor: its current line (below).",
    ),
    f(
        "drives[].stall_window",
        "number (s) or null",
        T,
        &["TIME"],
        "motor: `motor_stall` reports a stall that lasts this long.",
    ),
    f(
        "drives[].stall_fraction",
        "number",
        T,
        &["FRACTION"],
        "motor: stalled is slower than this share of the no-load speed times |duty|.",
    ),
    // drives[].current
    f(
        "drives[].current.i0",
        "number (A)",
        R,
        &["CURRENT"],
        "The no-load current.",
    ),
    f(
        "drives[].current.i_stall",
        "number (A)",
        R,
        &["CURRENT"],
        "The stall current.",
    ),
    f(
        "drives[].current.limit",
        "number (A) or null",
        D("null"),
        &["CURRENT"],
        "The current `motor_current` judges against.",
    ),
    // cords[]
    f(
        "cords[].name",
        "string",
        R,
        &[],
        "Its name, unique among the cords: events and the viewer name it.",
    ),
    f(
        "cords[].EA",
        "number (N)",
        R,
        &["EA"],
        "Its axial stiffness: tension = EA x strain.",
    ),
    f(
        "cords[].diameter",
        "number (m)",
        R,
        &["DIAMETER"],
        "Its diameter: its radius is a wrap's and a span's clearance.",
    ),
    f(
        "cords[].material",
        "string",
        D("\"default\""),
        &[],
        "Its material, for the friction table.",
    ),
    f(
        "cords[].damping",
        "number (s)",
        D("0"),
        &["DAMPING"],
        "Material damping: tension = EA (strain + damping x strain rate).",
    ),
    f(
        "cords[].pretension",
        "number (N) or [T, ...]",
        D("0 (laid at rest)"),
        &["TENSION"],
        "The tension it is laid at: one for every segment, or one for each segment (nodes - \
         1; on a `closed` cord, one for each node).  Not with `slack`.",
    ),
    f(
        "cords[].slack",
        "number (m)",
        D("0"),
        &["SLACK"],
        "Laid this much longer than its route.  Not with `pretension`.",
    ),
    f(
        "cords[].break_load",
        "number (N) or null",
        D("null (not judged)"),
        &["BREAK_LOAD"],
        "The breaking load `cable_overload` judges against.",
    ),
    f(
        "cords[].safety_factor",
        "number",
        D("1"),
        &["SAFETY_FACTOR"],
        "`break_load` / `safety_factor` is the overload limit.",
    ),
    f(
        "cords[].min_bend_radius",
        "number (m) or null",
        D("null"),
        &["RADIUS"],
        "The least bend radius of the cord's centre line the design check holds each guide \
         to (REFUSE below it); left out, the check warns under twice the diameter.  The solver \
         does not read it.",
    ),
    f(
        "cords[].color",
        "string \"#rrggbb\"",
        D("null (none given)"),
        &[],
        "Its colour: a `#` and six hexadecimal digits (rung F.3, 1.7.0).  No solver, check or \
         output reads it.  The viewer colours a run's cables by their tension unless its View \
         says \"colour cables by: scene\", and a scene alone by this (rung F.9); left out, the \
         route's grey.",
    ),
    // rung AH.3 (1.23.0, ruling Q6 (a)): every cord's drawn width
    f(
        "cords[].width",
        "number (m)",
        D("none (the viewer's rule sizes it)"),
        &["DISPLAY_LENGTH"],
        "Its drawn width across its spans, so a flat belt reads as one (the owner's ruling Q6 \
         (a): every cord may give it); left out, it is drawn round at its `diameter`.  No solver, \
         check or output reads it (rung AH.3, 1.23.0).",
    ),
    // rung AN.8 (2.0.0's item 4): whether the viewer draws it
    f(
        "cords[].draw",
        "boolean",
        D("none (the viewer's default for its kind: docs/viewer.md, What the scene controls)"),
        &[],
        "Whether the viewer draws the cord: `false` hides its spans, `true` draws them; left \
         out, the viewer's default for a cord, drawn.  The View's symbols switch for the kind \
         overrides it for a session.  No solver, check or output reads it (rung AN.8, 2.0.0's \
         item 4).",
    ),
    // a belt (rung AB.2, 1.18.0): the route closed on itself
    f(
        "cords[].closed",
        "boolean",
        D("false"),
        &[],
        "Whether the route is closed (a belt): its last node joins its first.  It then has \
         no `end` or `drum`, at least two nodes, and a `pretension` or a `slack` given.",
    ),
    f(
        "cords[].nodes",
        "list of objects",
        R,
        &[],
        "Its route, first node to last (below): at least two.",
    ),
    // cords[].nodes[]
    f(
        "cords[].nodes[].type",
        // rung K.2, attempt 3: from the reader's list, not a literal (the
        // row kept four types after the reader took `runner`)
        crate::tendons::NODE_TYPES_IN_WORDS,
        R,
        &[],
        "The node's kind: `end` or `drum` first and last; `via`, `wrap` or `runner` between \
         (a `runner` between two twisted segments, or a twisted segment and an `end`).",
    ),
    f(
        "cords[].nodes[].body",
        "string",
        R,
        &[],
        "The body it is fixed to; a `runner`'s, the body whose guide it slides along.",
    ),
    f(
        "cords[].nodes[].point",
        "[x, y, z] (m)",
        R,
        &["LENGTH"],
        "An end's or via's point; a wrap's or drum's centre on its axis; a runner's place as \
         laid, projected onto its guide's axis (body frame).",
    ),
    f(
        "cords[].nodes[].material",
        "string",
        D("its body's"),
        &[],
        "Its material, for the friction table.",
    ),
    f(
        "cords[].nodes[].normal",
        "[x, y, z] or null",
        D("null"),
        &["DIRECTION"],
        "end, via: the hole's axis, if it sits in one (a via's fold is judged against it).",
    ),
    f(
        "cords[].nodes[].turns",
        "integer",
        D("0"),
        &["TURNS"],
        "via, wrap: whole turns besides the bend (a capstan anchor).",
    ),
    f(
        "cords[].nodes[].axis",
        "[x, y, z]",
        R,
        &["DIRECTION"],
        "wrap, drum: the cylinder's axis; a wrap turns the cord positively about it from the \
         route's first node toward its last.",
    ),
    f(
        "cords[].nodes[].ref",
        "[x, y, z] or null",
        D("from the body's x"),
        &["DIRECTION"],
        "wrap, drum: where angles (a drum's `anchor`) are measured from, its part across the \
         axis.  Left out, the x of the node's body frame made perpendicular to the axis (the \
         frame's y for an axis within {REF_FALLBACK_DEG} deg of x); a `ref` along the axis is \
         refused.",
    ),
    f(
        "cords[].nodes[].radius",
        "number (m)",
        R,
        &["RADIUS"],
        "wrap, drum: the cord's centre radius, > 0.",
    ),
    // a toothed pulley (rung AB.2, 1.18.0, ruling 3 (a))
    f(
        "cords[].nodes[].teeth",
        "boolean",
        D("false"),
        &[],
        "wrap: a toothed pulley (a timing belt's), on which the cord does not slip; refused \
         on any other node.",
    ),
    // rung AH.3 (1.23.0): how a sheave or a barrel is drawn
    f(
        "cords[].nodes[].width",
        "number (m)",
        D("none (the viewer's rule sizes it)"),
        &["DISPLAY_LENGTH"],
        "wrap: its sheave's width along its axis; refused on any other node.  The viewer draws \
         the sheave this wide where it draws it (`draw`; rung AN.11).  No solver, check or \
         output reads it (rung AH.3, 1.23.0).",
    ),
    f(
        "cords[].nodes[].length",
        "number (m)",
        D("none (the viewer's rule sizes it)"),
        &["DISPLAY_LENGTH"],
        "drum: its barrel's length along its axis; refused on any other node.  The viewer draws \
         the barrel this long where it draws it (`draw`; rung AN.11).  No solver, check or \
         output reads it (rung AH.3, 1.23.0).",
    ),
    f(
        "cords[].nodes[].color",
        "string \"#rrggbb\"",
        D("none (the viewer's rule colours it)"),
        &[],
        "wrap, drum: the colour its sheave or barrel is drawn in, a `#` and six hexadecimal \
         digits; refused on any other node (rung AH.3, 1.23.0).  No solver, check or output reads \
         it.",
    ),
    // rung AN.8 (2.0.0's item 4): whether the viewer draws it
    f(
        "cords[].nodes[].draw",
        "boolean",
        D("none (the viewer's default for its kind: docs/viewer.md, What the scene controls)"),
        &[],
        "wrap, drum: whether the viewer draws its sheave or barrel; refused on any other node.  \
         Left out, the viewer's default: drawn on a body with no mesh or shape, not drawn on \
         one with either (the part shows the sheave or the drum).  The View's symbols switch for \
         the kind overrides it for a session.  No solver, check or output reads it (rung AN.8, \
         2.0.0's item 4).",
    ),
    f(
        "cords[].nodes[].pitch",
        "number (m)",
        D("0"),
        &["LENGTH"],
        "drum: the winding's axial advance a turn.",
    ),
    f(
        "cords[].nodes[].anchor",
        "number (rad)",
        D("0"),
        &["ANGLE"],
        "drum: the anchor's angle.",
    ),
    f(
        "cords[].nodes[].z",
        "number (m)",
        D("0"),
        &["LENGTH"],
        "drum: the anchor's place along the axis.",
    ),
    f(
        "cords[].nodes[].wound",
        "number (rad)",
        R,
        &["WOUND"],
        "drum: the angle wound on at t = 0, from the anchor to the take-off (the length on \
         the drum is this times the winding's helix radius, `hypot(radius, pitch / 2 pi)`; \
         `tendon.npz`'s `wound` is that length, in m).  It picks the turn, not the angle: the \
         take-off sits at the tangent point toward the neighbour, on the turn nearest \
         `anchor` + `wound`, so the angle wound at the start can differ from `wound` by up to \
         half a turn (rung AM.15, GitHub #44; `model.md`, \"drum\").",
    ),
    f(
        "cords[].nodes[].twist",
        "object",
        D("null (not twisted)"),
        &[],
        "end, runner: the segment to the next node, an end or a runner, is twisted (below).",
    ),
    f(
        "cords[].nodes[].guide",
        "string",
        Need::OnKind("runner"),
        &[],
        "runner: the name of the `cylinder` guide of the node's body it slides along, its \
         track (one guide of that body has the name); refused on any other node.",
    ),
    f(
        "cords[].nodes[].bears_on",
        "[{cable, node}, ...]",
        D("[] (bears on nothing)"),
        &[],
        "runner: the nodes of other cords its pressure on the core bears on (below); refused \
         on any other node (a twisted segment gives it in its `twist`).",
    ),
    // cords[].nodes[].bears_on[]
    f(
        "cords[].nodes[].bears_on[].cable",
        "string",
        R,
        &[],
        "The other cord's name.",
    ),
    f(
        "cords[].nodes[].bears_on[].node",
        "integer",
        R,
        &[],
        "The node's index in that cord's route, from 0: a `via` or a `wrap` on the runner's \
         body.",
    ),
    // cords[].nodes[].twist
    f(
        "cords[].nodes[].twist.radius",
        "number (m)",
        R,
        &["GUIDE"],
        "The twist radius: the cylinder the fibre lies on, > 0 (a cylinder guide's `radius`).",
    ),
    f(
        "cords[].nodes[].twist.turns",
        "number",
        D("0"),
        &["TWIST_TURNS"],
        "The turns laid at the scene's pose, signed, and possibly a fraction (10.8): the \
         segment's twist angle is 2 pi times it, plus the first node's body's rotation about \
         the axis since the lay, less the second's.",
    ),
    f(
        "cords[].nodes[].twist.axis",
        "[x, y, z]",
        R,
        &["GUIDE"],
        "The cylinder's axis (not zero; made unit), in the node's body's frame (a cylinder \
         guide's `axis`).",
    ),
    f(
        "cords[].nodes[].twist.point",
        "[x, y, z] (m)",
        D("[0, 0, 0]"),
        &["GUIDE"],
        "A point of the axis, in the node's body's frame (a cylinder guide's `point`).",
    ),
    f(
        "cords[].nodes[].twist.max_stretch",
        "number",
        D("null (not judged)"),
        &["STRETCH"],
        "The largest stretch (length over rest length) the design check allows the segment at \
         rest and along the stroke, if given.",
    ),
    f(
        "cords[].nodes[].twist.bears_on",
        "[{cable, node}, ...]",
        D("[] (bears on nothing)"),
        &[],
        "The nodes of other cords the segment's pressure on its core bears on (below).",
    ),
    // cords[].nodes[].twist.bears_on[]
    f(
        "cords[].nodes[].twist.bears_on[].cable",
        "string",
        R,
        &[],
        "The other cord's name.",
    ),
    f(
        "cords[].nodes[].twist.bears_on[].node",
        "integer",
        R,
        &[],
        "The node's index in that cord's route, from 0: a `via` or a `wrap` on the body of the \
         node that starts the segment.",
    ),
    // joints[]
    f(
        "joints[].body",
        "string",
        R,
        &[],
        "The body on the joint (one entry each).",
    ),
    f(
        "joints[].parent",
        "string or null",
        D("null"),
        &[],
        "The body it slides on: the friction table's other material, and where the reaction \
         goes.  With none, the world is both: a slide's `mu` (its own, given here) acts \
         against the world and the reaction goes to it.  A fixed body, a slide on the world, \
         or the body's own `bodies[].parent`; a hinge on the world that does not carry the \
         body is refused (65).  The chain of parents must end.",
    ),
    f(
        "joints[].friction",
        "boolean",
        D("true"),
        &[],
        "false switches the joint's friction off.",
    ),
    f(
        "joints[].mu",
        "number or null",
        D("the friction table's"),
        &["MU"],
        "A slide's coefficient against its `parent`, or against the world with none; a \
         hinge's thrust bearing's (with `radius`, no parent needed) and its pin's (with a pin \
         radius, rung AA.2), a hinge's refused with neither; a screw's thread's (with its \
         `radius`, refused without it; rung X.2).",
    ),
    f(
        "joints[].drag",
        "number",
        D("0"),
        &["DRAG"],
        "A constant Coulomb drag (N on a slide or along a screw's travel, N m on a hinge).",
    ),
    f(
        "joints[].radius",
        "number (m)",
        D("0 (no bearing)"),
        &["BEARING"],
        "A hinge's thrust bearing radius; a screw's thread's mean radius (half its pitch \
         diameter), from which its lead angle atan(pitch / (2 pi radius)) (rung X.2).",
    ),
    f(
        "joints[].flank_angle",
        "number (rad)",
        D("0 (a square thread)"),
        &["FLANK_ANGLE"],
        "A screw's thread's flank angle in the plane normal to the thread (rung X.2, 1.14.0): \
         the thread's friction is `mu / cos(flank_angle)` (a metric thread's is about 0.52, \
         an Acme thread's 0.25).  Refused on a joint that is not a screw's.",
    ),
    f(
        "joints[].noback",
        "true, 1, -1 or null",
        D("null"),
        &[],
        "A no-back on a motor-driven hinge: true holds it both ways while the duty is 0; +1 or \
         -1 holds it except turning that way.",
    ),
    f(
        "joints[].duty_cap",
        "[[angle, cap out, cap in], ...] or null",
        D("null"),
        &["DRIVE_VALUE", "DUTY_CAP"],
        "The motor's duty capped by the joint's angle, linear between rows (angles increasing, \
         caps >= 0): the duty's size is at most the cap at the joint's angle, min(|duty|, cap) \
         with the duty's sign, not the duty times the cap (rung AM.15, GitHub #44).",
    ),
    // a joint's pin (rung AA.2, 1.17.0): the reader checks the form (a radius > 0, a hinge's
    // `pin_radius`, a hinge's or a slide's `pin`, the two radii one); the sizes are rule 3's
    f(
        "joints[].pin_radius",
        "number (m)",
        D("null (the `pin`'s `radius`, else none)"),
        &["RADIUS"],
        "A hinge's pin radius, > 0: its friction torque against the pin's radial load is `mu` \
         times it times that load, beside the thrust bearing's (`radius`).  Since rung AC.6 \
         (1.19.0) also a ball's (its ball's radius: each of its three rows `mu` times it times \
         its whole reaction force), a cylindrical joint's (its shaft's, on its turn's row) and \
         a universal's (on each axis's row).  Refused on any other body.",
    ),
    f(
        "joints[].pin",
        "object",
        D("null (no pin)"),
        &[],
        "The joint's pin (below).",
    ),
    // a ball's damping on its turn (rung AC.4, 1.19.0, the owner's ruling 1 of 2026-12-07)
    f(
        "joints[].damping",
        "number (N m s/rad)",
        D("null (none)"),
        &["JOINT_DAMPING"],
        "A ball's viscous damping on its turn relative to its parent: a torque `-c w` against \
         its relative angular velocity w (MuJoCo's joint `damping` on a ball).  Refused on a \
         body that is not a ball (a hinge's or a slide's damper is a joint spring's).",
    ),
    // rung AH.3 (1.23.0, ruling Q7 (a)): a screw's thread's drawn diameter
    f(
        "joints[].diameter",
        "number (m)",
        D("none (the viewer's rule sizes it)"),
        &["DISPLAY_LENGTH"],
        "A screw's thread's drawn outer diameter, beside its mean `radius`; refused on a joint \
         whose body is not a screw.  No solver or output reads it (rung AH.3, 1.23.0); the design \
         check reads it only to warn at or under 2 x `radius` (`screw N: diameter`, rung AH.4).",
    ),
    // rung AN.8 (2.0.0's item 4): whether the viewer draws it
    f(
        "joints[].draw",
        "boolean",
        D("none (the viewer's default for its kind: docs/viewer.md, What the scene controls)"),
        &[],
        "screw: whether the viewer draws the thread's pitch line; refused on any other kind.  \
         Left out, the viewer's default, drawn.  The View's symbols switch for the kind \
         overrides it for a session.  No solver, check or output reads it (rung AN.8, 2.0.0's \
         item 4).",
    ),
    // joints[].pin
    f(
        "joints[].pin.radius",
        "number (m)",
        R,
        &["RADIUS"],
        "The pin's radius, > 0.",
    ),
    f(
        "joints[].pin.material",
        "string",
        D("null (not given)"),
        &[],
        "The pin's material, as the friction table names it.",
    ),
    f(
        "joints[].pin.break_load",
        "number (N)",
        D("null (not judged)"),
        &["BREAK_LOAD"],
        "The load across the pin it breaks at (a hinge's radial load, a slide's normal one), \
         > 0.",
    ),
    f(
        "joints[].pin.safety_factor",
        "number",
        D("1"),
        &["SAFETY_FACTOR"],
        "`break_load` / `safety_factor` is the pin's limit; >= 1.",
    ),
    // springs[] (rung E.2, 1.6.0; its bounds and travel rung E.3's).  The points and
    // lengths take LENGTH and the preload FORCE; the stiffness STIFFNESS and the damping
    // SPRING_DAMPING (rung E.5, closing E.3's limit that they had no bound of their own)
    f(
        "springs[].name",
        "string",
        R,
        &[],
        "Its name, unique among the springs (tendon.npz's `meta.springs`, its events and the \
         viewer name it).",
    ),
    // a joint spring (rung X.2, 1.14.0) gives `joint` in place of the points
    f(
        "springs[].joint",
        "string",
        D("null (a spring between two points)"),
        &[],
        "The body whose joint it acts on (a joint spring, rung X.2, 1.14.0): one with a joint \
         coordinate, a `hinge`, a `driven` hinge, a `slide` or a `screw` (not `fixed`).  Refused \
         beside `body_a`, `point_a`, `body_b`, `point_b`, `rest_length`, `min_length` and \
         `max_length`.",
    ),
    f(
        "springs[].body_a",
        "string",
        W("without `joint`"),
        &[],
        "The body at its first end.",
    ),
    f(
        "springs[].point_a",
        "[x, y, z] (m)",
        W("without `joint`"),
        &["LENGTH"],
        "Its first end (`body_a`'s frame).",
    ),
    f(
        "springs[].body_b",
        "string or null",
        D("null (the world)"),
        &[],
        "The body at its second end; left out, the spring is on the world.",
    ),
    f(
        "springs[].point_b",
        "[x, y, z] (m)",
        W("without `joint`"),
        &["LENGTH"],
        "Its second end (`body_b`'s frame, or the world's without `body_b`).",
    ),
    f(
        "springs[].stiffness",
        "number (N/m; a joint spring's N m/rad on a hinge)",
        R,
        &["STIFFNESS", "JOINT_STIFFNESS"],
        "Its stiffness k, > 0; a joint spring's >= 0, 0 only beside a damping > 0 (a pure \
         damper).",
    ),
    f(
        "springs[].damping",
        "number (N s/m; a joint spring's N m s/rad on a hinge)",
        D("0"),
        &["SPRING_DAMPING", "JOINT_DAMPING"],
        "Its damper's coefficient c, >= 0.",
    ),
    f(
        "springs[].preload",
        "number (N; a joint spring's N m on a hinge)",
        D("0 (laid at rest)"),
        &["FORCE", "JOINT_PRELOAD"],
        "Its force at the lay, positive stretched: the rest length is the lay's length less \
         preload / k, and must be > 0, so a preload is < k times the length at the lay (rung \
         AJ.4, GitHub #24: one at or past it, or two ends laid at one point, is refused (65) \
         naming the spring (and, for the preload, both lengths), by `involve check` as by \
         `involve run`).  Not with \
         `rest_length`.  A joint spring's is its moment or force at the \
         lay, positive wound past its rest toward +q, so its rest is q0 = -preload / k (a lid \
         held up at +q is laid at a negative preload); not with `rest`, nor on a stiffness of \
         0.",
    ),
    f(
        "springs[].rest",
        "number (rad on a hinge, m on a slide or a screw)",
        D("from `preload`"),
        &["ANGLE", "LENGTH"],
        "A joint spring's rest coordinate q0, where its elastic moment or force is zero (rung \
         X.2).  Not with `preload`, nor on a stiffness of 0; refused without `joint`.",
    ),
    f(
        "springs[].rest_length",
        "number (m)",
        D("from the lay and `preload`"),
        &["LENGTH"],
        "Its rest length L0, > 0.  Not with `preload`.",
    ),
    f(
        "springs[].min_length",
        "number (m)",
        D("null (no shortest)"),
        &["LENGTH"],
        "Its travel's shortest length, > 0 (a compression spring's solid length): judged, not \
         enforced (rung E.3).",
    ),
    f(
        "springs[].max_length",
        "number (m)",
        D("null (no longest)"),
        &["LENGTH"],
        "Its travel's longest length, > 0 and over `min_length` (an extension spring's \
         longest before it yields): judged, not enforced.",
    ),
    f(
        "springs[].max_deflection",
        "number (rad on a hinge, m on a slide or a screw)",
        D("null (no largest)"),
        &["ANGLE", "LENGTH"],
        "A joint spring's travel: its largest deflection from its rest, |q - q0|, > 0 (rung \
         X.2; the owner's ruling 9 (a): `min_length` and `max_length` are refused on a joint \
         spring).  Judged, not enforced; refused without `joint`.",
    ),
    // a spring's sizes and colour (rung F.3, 1.7.0): two of them judged by the design check,
    // read by no solver (the stiffness stays `stiffness`) and no output.  Rung F.7 draws the
    // sizes and says so here; no sentence yet says the viewer draws the colour: F.9 adds it
    // when it does (the owner's ruling on F.3's attempt 3, defect 1)
    f(
        "springs[].diameter",
        "number (m)",
        D("null (none given)"),
        &["DIAMETER"],
        "Its coil's outer diameter, > 0.  The solver does not read it (nor `wire_diameter` or \
         `turns`): the stiffness is `stiffness`.  The viewer draws the coil at it, with \
         `wire_diameter` and `turns`, and its own size for any of the three left out (it says \
         which).",
    ),
    f(
        "springs[].wire_diameter",
        "number (m)",
        D("null"),
        &["DIAMETER"],
        "Its wire's diameter, > 0.  The solver does not read it.  The viewer draws the coil's \
         wire this thick (a leaf's blade this thick), and its own size when it is left out (it \
         says which).  The design check warns when it is not under half of `diameter` (no bore \
         left), and with `turns` judges `min_length` against the solid height.",
    ),
    f(
        "springs[].turns",
        "number",
        D("null (none given)"),
        &["TURNS"],
        "Its active coils, > 0 (a fraction is allowed: 7.5).  The solver does not read it.  The \
         viewer draws the coil (or a spiral) with this many turns, and its own count when it is \
         left out (it says which).  The design check warns when `min_length` is under the solid \
         height, (`turns` + the end coils) x `wire_diameter`.",
    ),
    f(
        "springs[].color",
        "string \"#rrggbb\"",
        D("null (none given)"),
        &[],
        "Its colour: a `#` and six hexadecimal digits.  No solver, check or output reads it.  The \
         viewer draws the coil in it as given (rung F.9), and in its own magenta when it is left \
         out.",
    ),
    // rung AN.8 (2.0.0's item 4): whether the viewer draws it
    f(
        "springs[].draw",
        "boolean",
        D("none (the viewer's default for its kind: docs/viewer.md, What the scene controls)"),
        &[],
        "Whether the viewer draws the spring (its coil, or a joint spring's coil along its \
         pivot); left out, the viewer's default, drawn (the scene has no mesh for a spring).  \
         The View's symbols switch for the kind overrides it for a session.  No solver, check or \
         output reads it (rung AN.8, 2.0.0's item 4).",
    ),
    // rung AN.9 (2.0.0's item 4): the real spring, its form and the sizes only a form reads;
    // the reader refuses each size on a form that does not draw it, the validator bounds it
    f(
        "springs[].form",
        // its four choices, so the schema writes them as an `enum` (AN.9's verifier's note 2):
        // `tendons::SPRING_FORMS`' words, held to it by `the_form_row_lists_every_form`
        "\"helical\", \"spiral\", \"leaf\" or \"strut\"",
        D("null (a helical coil; a damper on a joint spring of stiffness 0)"),
        &[],
        "What the viewer draws the spring as: `\"helical\"` (a coil: between the ends, or \
         about a joint's axis at `diameter`, `wire_diameter` and `turns`, a joint spring's \
         along its axis for `length`), `\"spiral\"` (a joint spring's flat spiral in the \
         plane normal to its axis, a clock spring, at `diameter`, `wire_diameter` and `turns`; \
         refused between two points), `\"leaf\"` (a blade `width` wide and `wire_diameter` \
         thick: from a joint's point for `length`, or between the ends) or `\"strut\"` (a \
         barrel of `diameter` and `length` and a `rod`, the coil hidden).  A joint spring of stiffness \
         0 is drawn as a damper, a barrel and a rod, and takes `\"strut\"` or no form.  No \
         solver, check or output reads it (rung AN.9, 2.0.0's item 4).",
    ),
    f(
        "springs[].length",
        "number (m)",
        D("null (the viewer's rule)"),
        &["DISPLAY_LENGTH"],
        "The drawn length, > 0: a helical joint spring's coil along its axis (independent of \
         `turns`; left out, two wires a turn), a leaf on a joint's blade (left out, five coil \
         diameters), a strut's or a damper's barrel (left out, three diameters on a joint, half \
         the rest length between two points).  Refused where nothing drawn reads it: a \
         helical coil or a leaf between two points (drawn between the ends) and a spiral.  No \
         solver reads it.",
    ),
    f(
        "springs[].width",
        "number (m)",
        D("null (half the coil's diameter)"),
        &["DISPLAY_LENGTH"],
        "A leaf's width, > 0 (along a joint's axis, or across the line between the ends): the \
         viewer draws the blade this wide, its thickness `wire_diameter`.  Refused on any other \
         form.  No solver reads it.",
    ),
    f(
        "springs[].rod",
        "number (m)",
        D("null (0.4 of `diameter`)"),
        &["DIAMETER"],
        "A strut's or a damper's rod diameter, > 0 and under `diameter` when both are given: the \
         viewer draws the rod this thick out of its barrel.  Refused on any other form.  No \
         solver reads it.",
    ),
    // couplings[] (rung U.2, 1.12.0): the reader checks the form (a ratio not 0, a
    // radius > 0, an efficiency in (0, 1]); the sizes are rule 3's, RATIO on the ratio's size
    // (its sign is the mesh's), PITCH_RADIUS and BACKLASH (attempt 2, the verifier's finding)
    f(
        "couplings[].name",
        "string",
        R,
        &[],
        "Its name, unique among the couplings.",
    ),
    f(
        "couplings[].body_a",
        "string",
        R,
        &[],
        "The body whose coordinate drives (q_a): a `hinge`, a `driven` hinge or a `slide`.",
    ),
    f(
        "couplings[].body_b",
        "string",
        R,
        &[],
        "The body whose coordinate follows (q_b): a `hinge`, a `driven` hinge or a `slide`, \
         another than `body_a`, its joint on `body_a`'s parent.",
    ),
    f(
        "couplings[].ratio",
        "number",
        W("on two slides, and on two hinges without both pitch radii"),
        &["RATIO"],
        "q_b per q_a, signed (an external mesh's reversal is written by the driven axis's \
         sign), not 0.  Refused on a hinge and a slide.  Beside it on two hinges either pitch \
         radius or both may stand (rung AH.3, 1.23.0, ruling Q2 (a)): the ratio rules the \
         solver, the radii are drawn.",
    ),
    f(
        "couplings[].pitch_radius_a",
        "number (m)",
        W("on a hinge and a slide whose hinge is `body_a`, and on two hinges without a `ratio`"),
        &["PITCH_RADIUS"],
        "`body_a`'s pitch radius, > 0: the ratio is derived from it (two hinges: the radii's \
         quotient, its sign from the axes and the mesh; a rack: the metres of rack a radian, its \
         sign from the pose).  Refused on a slide.  Beside a `ratio` on two hinges (rung AH.3, \
         1.23.0, ruling Q2 (a)) it is drawn and not read by the solver (the design check reads it \
         only to warn where the two radii contradict the ratio or the teeth, on parallel axes \
         alone: crossed axes, a worm or a bevel, are judged on their teeth against the ratio, a \
         worm's pitch radius not being its starts' module, rung AH.4), the other side's drawn \
         from the ratio when it is left out.",
    ),
    f(
        "couplings[].pitch_radius_b",
        "number (m)",
        W("on a hinge and a slide whose hinge is `body_b`, and on two hinges without a `ratio`"),
        &["PITCH_RADIUS"],
        "`body_b`'s pitch radius, > 0, as `pitch_radius_a` is `body_a`'s.",
    ),
    f(
        "couplings[].efficiency",
        "number",
        D("1"),
        &[],
        "The share of the power it passes when `body_a` drives, in (0, 1]; driven back from \
         `body_b` it passes 2 - 1 / efficiency, so the order of the two bodies matters for a \
         lossy mesh (a worm is `body_a`), and under one half it cannot be driven back (a \
         worm's self-locking).",
    ),
    f(
        "couplings[].backlash",
        "number (rad or m)",
        D("0"),
        &["BACKLASH"],
        "Its dead band, >= 0, in `body_b`'s units (rad on a hinge, m on a slide), centred \
         where the coupling is laid: within it the coupling holds nothing.",
    ),
    // rung AH.3 (1.23.0): how its gears are drawn
    f(
        "couplings[].face_width",
        "number (m)",
        D("none (the viewer's rule sizes it)"),
        &["DISPLAY_LENGTH"],
        "Its gears' face width along their axes: the viewer draws each gear's two faces this far \
         apart, joined by lines along its axis.  No solver, check or output reads it (rung AH.3, \
         1.23.0).",
    ),
    f(
        "couplings[].teeth_a",
        "integer",
        D("none (the viewer's rule sizes it)"),
        &["TEETH"],
        "`body_a`'s gear's tooth count (a worm's starts), drawn at it; refused on a slide's side \
         (a rack is drawn from its pinion's pitch).  No solver or output reads it (rung AH.3, \
         1.23.0); the design check reads it only to warn where the teeth contradict the `ratio` \
         (`teeth_a / teeth_b` against its size) or the pitch radii's module (`coupling N: teeth`, \
         `coupling N: module`, rung AH.4), the module on parallel axes alone (a worm's crossed \
         axes are judged on the teeth against the ratio, rung AM.15).",
    ),
    f(
        "couplings[].teeth_b",
        "integer",
        D("none (the viewer's rule sizes it)"),
        &["TEETH"],
        "`body_b`'s gear's tooth count, drawn at it, as `teeth_a` is `body_a`'s.  No solver or \
         output reads it (rung AH.3, 1.23.0); the design check reads it only to warn, as \
         `teeth_a`'s row says.",
    ),
    f(
        "couplings[].color",
        "string \"#rrggbb\"",
        D("none (the viewer's rule colours it)"),
        &[],
        "The colour its gears are drawn in: a `#` and six hexadecimal digits (rung AH.3, \
         1.23.0).  No solver, check or output reads it.",
    ),
    // rung AN.8 (2.0.0's item 4): whether the viewer draws it
    f(
        "couplings[].draw",
        "boolean",
        D("none (the viewer's default for its kind: docs/viewer.md, What the scene controls)"),
        &[],
        "Whether the viewer draws its pitch circles (or a rack's line); left out, the viewer's \
         default: each side drawn on a body with no mesh or shape, not drawn on one with either \
         (the part shows the gear).  The View's symbols switch for the kind overrides it for a \
         session.  No solver, check or output reads it (rung AN.8, 2.0.0's item 4).",
    ),
    // rung AN.10 (2.0.0's item 4): what it is drawn as, where, and a rack's or a worm's length
    f(
        "couplings[].kind",
        "\"gear\", \"rack\", \"worm\", \"bevel\" or \"belt\"",
        D("none (the viewer's rule: a rack on a hinge and a slide, a gear pair on parallel axes)"),
        &[],
        "What the viewer draws it as: `\"gear\"` (two pitch circles touching, their teeth and \
         faces where given), `\"rack\"` (a pinion's pitch circle and the rack's pitch line, on a \
         hinge and a slide and only there), `\"worm\"` (`body_a` a cylinder of its pitch radius \
         along its axis, `length` long, across the wheel's pitch circle), `\"bevel\"` (two pitch \
         cones meeting at the apex where the axes meet) or `\"belt\"` (two pulleys at their \
         pitch radii and the belt's two spans tangent to both, crossed where the ratio reverses \
         the turn).  Refused on two slides.  No solver, check or output reads it (rung AN.10, \
         2.0.0's item 4): the ratio rules the step.",
    ),
    f(
        "couplings[].z",
        "number (m)",
        D("none (the plane through `body_b`'s origin; a worm's where its axes pass closest)"),
        &["LENGTH"],
        "Where its gears are drawn along its first hinge's axis (`body_a`'s when a hinge, else \
         `body_b`'s), from that body's origin; the other hinge's gear in the same plane (a \
         compound arbor's second gear on its gear).  Not with `point`; refused on two slides.  \
         No solver, check or output reads it (rung AN.10, 2.0.0's item 4).",
    ),
    f(
        "couplings[].point",
        "[x, y, z] (m)",
        D("none (the plane through `body_b`'s origin; a worm's where its axes pass closest)"),
        &["LENGTH"],
        "A point of its gears' plane in `body_a`'s frame: each hinge's gear is drawn about its \
         foot on that hinge's axis.  Not with `z`; refused on two slides.  No solver, check or \
         output reads it (rung AN.10, 2.0.0's item 4).",
    ),
    f(
        "couplings[].length",
        "number (m)",
        D("none (the viewer's rule: a rack one turn of its pinion, a worm 1.5 wheel radii)"),
        &["DISPLAY_LENGTH"],
        "A rack's drawn pitch line, centred on its pinion, or a worm's drawn cylinder; refused \
         on any other kind.  No solver, check or output reads it (rung AN.10, 2.0.0's item 4).",
    ),
    // pins[] and slots[] (rung W.2, 1.13.0): the reader checks the form (the
    // bodies of the scene and two, a direction not zero, a name once); the validator each body's
    // chain, the points meeting at the pose (PIN_GAP) and the count (PINS), after the ranges
    f(
        "pins[].name",
        "string",
        R,
        &[],
        "Its name, unique among the pins and the slots.",
    ),
    f(
        "pins[].body_a",
        "string",
        R,
        &[],
        "The first body: a body with a joint coordinate on its chain to the world.",
    ),
    f(
        "pins[].point_a",
        "[x, y, z] (m)",
        R,
        &["LENGTH", "PIN_GAP"],
        "The pin's point in `body_a`'s frame.",
    ),
    f(
        "pins[].body_b",
        "string",
        R,
        &[],
        "The second body, another than `body_a`, with a joint coordinate on its chain to the \
         world.",
    ),
    f(
        "pins[].point_b",
        "[x, y, z] (m)",
        R,
        &["LENGTH", "PIN_GAP"],
        "The pin's point in `body_b`'s frame: at the scene's pose, where `point_a` is.",
    ),
    f(
        "pins[].axis",
        "[x, y, z]",
        R,
        &["DIRECTION"],
        "The axis the two bodies turn about at the pin, in `body_a`'s frame, not zero: the \
         points are one in the plane normal to it.",
    ),
    // rung AH.3 (1.23.0)
    f(
        "pins[].diameter",
        "number (m)",
        D("none (the viewer's rule sizes it)"),
        &["DISPLAY_LENGTH"],
        "The pin's drawn diameter.  No solver or output reads it (rung AH.3, 1.23.0); the design \
         check reads it only to warn where it is not twice the `pin`'s `radius` of the joint the \
         pin is the pin of (`pin N: diameter`, rung AH.4).",
    ),
    // rung AN.8 (2.0.0's item 4): whether the viewer draws it
    f(
        "pins[].draw",
        "boolean",
        D("none (the viewer's default for its kind: docs/viewer.md, What the scene controls)"),
        &[],
        "Whether the viewer draws the pin; left out, the viewer's default, drawn.  The View's \
         symbols switch for the kind overrides it for a session.  No solver, check or output \
         reads it (rung AN.8, 2.0.0's item 4).",
    ),
    f(
        "slots[].name",
        "string",
        R,
        &[],
        "Its name, unique among the pins and the slots.",
    ),
    f(
        "slots[].body_a",
        "string",
        R,
        &[],
        "The body whose point rides in the slot: a body with a joint coordinate on its chain \
         to the world.",
    ),
    f(
        "slots[].point_a",
        "[x, y, z] (m)",
        R,
        &["LENGTH", "PIN_GAP"],
        "That point in `body_a`'s frame: at the scene's pose, on the line.",
    ),
    f(
        "slots[].body_b",
        "string",
        R,
        &[],
        "The slotted body, another than `body_a`, with a joint coordinate on its chain to the \
         world.",
    ),
    f(
        "slots[].line_point",
        "[x, y, z] (m)",
        R,
        &["LENGTH"],
        "A point of the slot's line in `body_b`'s frame.",
    ),
    f(
        "slots[].line_dir",
        "[x, y, z]",
        R,
        &["DIRECTION"],
        "The slot's line's direction in `body_b`'s frame, not zero.",
    ),
    f(
        "slots[].axis",
        "[x, y, z]",
        R,
        &["DIRECTION"],
        "The axis the loop turns about, in `body_b`'s frame, not zero: the point is held to \
         the line in the direction normal to both.",
    ),
    // rung AH.3 (1.23.0)
    f(
        "slots[].diameter",
        "number (m)",
        D("none (the viewer's rule sizes it)"),
        &["DISPLAY_LENGTH"],
        "The riding pin's drawn diameter.  No solver, check or output reads it (rung AH.3, \
         1.23.0).",
    ),
    // rung AN.10 (2.0.0's item 4)
    f(
        "slots[].length",
        "number (m)",
        D("none (the viewer's rule: half the scene's size)"),
        &["DISPLAY_LENGTH"],
        "The slot's drawn line, centred on the riding point's place at the lay.  No solver, \
         check or output reads it (rung AN.10, 2.0.0's item 4).",
    ),
    // rung AN.8 (2.0.0's item 4): whether the viewer draws it
    f(
        "slots[].draw",
        "boolean",
        D("none (the viewer's default for its kind: docs/viewer.md, What the scene controls)"),
        &[],
        "Whether the viewer draws the slot's line and its pin; left out, the viewer's default, \
         drawn.  The View's symbols switch for the kind overrides it for a session.  No solver, \
         check or output reads it (rung AN.8, 2.0.0's item 4).",
    ),
    // laws[] (rung Z.2, 1.16.0): the reader checks the form (the bodies' coordinates,
    // the table's rows increasing, a period the span and closing, the words, a mu beside a
    // point); the sizes are rule 3's (LAW_ROWS, each row's numbers by its joint's unit, MU)
    f(
        "laws[].name",
        "string",
        R,
        &[],
        "Its name, unique among the laws.",
    ),
    f(
        "laws[].body_a",
        "string",
        R,
        &[],
        "The body whose coordinate the table reads (q_a: the cam, the wheel): a `hinge`, a \
         `driven` hinge or a `slide`.",
    ),
    f(
        "laws[].body_b",
        "string",
        R,
        &[],
        "The body whose coordinate the law bounds (q_b: the follower, the pawl): a `hinge`, \
         a `driven` hinge or a `slide`, another than `body_a`, the two not both given by a \
         drive.",
    ),
    f(
        "laws[].profile",
        "[[q_a, f], ...] (rad or m)",
        R,
        &["LAW_ROWS", "ANGLE", "LENGTH"],
        "The table: two rows or more, `q_a` strictly increasing, each `q_a` in `body_a`'s \
         unit and each `f` in `body_b`'s (rad on a hinge, held to ANGLE; m on a slide, held \
         to LENGTH).",
    ),
    f(
        "laws[].sense",
        "string",
        R,
        &[],
        "`\">=\"` (q_b >= f(q_a)) or `\"<=\"` (q_b <= f(q_a)).",
    ),
    f(
        "laws[].period",
        "number (rad or m)",
        D("null (the table does not repeat)"),
        &[],
        "The period in q_a: the table's span (its last row's `q_a` less its first's, to the \
         rounding of that subtraction), the table closing under it (its last row's `f` its \
         first's).",
    ),
    f(
        "laws[].interp",
        "string",
        D("\"linear\""),
        &[],
        "How the table is read between rows: `\"linear\"` or `\"spline\"` (the cubic \
         spline through the rows, natural without a period and periodic with one).",
    ),
    f(
        "laws[].point",
        "[x, y, z] (m)",
        D("null (none)"),
        &["LENGTH"],
        "Where the two touch, a point of `body_b` in its frame: what friction, the pressure \
         angle and the drawing read.",
    ),
    f(
        "laws[].mu",
        "number",
        D("the friction table's for the two bodies' materials (0 without a `point`)"),
        &["MU"],
        "The friction coefficient at `point`; refused without a `point`.",
    ),
    // rung AN.8 (2.0.0's item 4): whether the viewer draws it
    f(
        "laws[].draw",
        "boolean",
        D("none (the viewer's default for its kind: docs/viewer.md, What the scene controls)"),
        &[],
        "Whether the viewer draws the law: `false` hides its profile and its follower's point.  \
         Left out, the viewer's default: the follower's point drawn, the profile drawn on a \
         `body_a` with no mesh or shape and not on one with either (the cam's part shows it).  \
         The View's symbols switch for the kind overrides it for a session.  No solver, check or \
         output reads it (rung AN.8, 2.0.0's item 4).",
    ),
    // rung AN.10 (2.0.0's item 4)
    f(
        "laws[].size",
        "number (m)",
        D("none (the viewer's rule: 2 % of the scene's size)"),
        &["DISPLAY_LENGTH"],
        "The diameter of its follower's point's drawn mark.  No solver, check or output reads \
         it (rung AN.10, 2.0.0's item 4).",
    ),
    // forces[] (rung AD.2, 1.20.0): the reader checks the form (the kind, a field of
    // another kind, a magnet's F0 or table, F0 and g0 > 0, a damper's damping > 0, a bumper's
    // stiffness > 0, damping >= 0, preload >= 0, rest_length > 0, not both); the sizes are rule
    // 3's (MAGNET_FORCE, MAGNET_GAP, FORCE_TABLE_ROWS, LENGTH, STIFFNESS, SPRING_DAMPING, FORCE),
    // and the table's order is the validator's after its bounds (AD.2's decision rule 2)
    f(
        "forces[].name",
        "string",
        R,
        &[],
        "Its name, unique among the force laws.",
    ),
    f(
        "forces[].kind",
        "string",
        R,
        &[],
        "`\"magnet\"`, `\"damper\"` or `\"bumper\"`.",
    ),
    f(
        "forces[].body_a",
        "string",
        R,
        &[],
        "The body at its first end.",
    ),
    f(
        "forces[].point_a",
        "[x, y, z] (m)",
        R,
        &["LENGTH"],
        "Its first end (`body_a`'s frame).",
    ),
    f(
        "forces[].body_b",
        "string or null",
        D("null (the world)"),
        &[],
        "The body at its second end; left out, the law is on the world.",
    ),
    f(
        "forces[].point_b",
        "[x, y, z] (m)",
        R,
        &["LENGTH"],
        "Its second end (`body_b`'s frame, or the world's without `body_b`).",
    ),
    f(
        "forces[].F0",
        "number (N)",
        W("on a magnet without `table`"),
        &["MAGNET_FORCE"],
        "A magnet's pull with its two points together, > 0: its law is F0 (g0 / (g0 + \
         g))^2.  Not with `table`.",
    ),
    f(
        "forces[].g0",
        "number (m)",
        W("beside `F0`"),
        &["MAGNET_GAP"],
        "A magnet's gap scale, > 0: the gap at which its pull is F0 / 4.  Refused beside \
         `table`.",
    ),
    f(
        "forces[].table",
        "[[gap, force], ...] (m, N)",
        W("on a magnet without `F0`"),
        &["FORCE_TABLE_ROWS", "LENGTH", "MAGNET_FORCE"],
        "A magnet's pull against its gap, read straight between rows and 0 past the last: \
         the first gap 0, the gaps strictly increasing, the forces never rising and never \
         negative, the last force 0.  Not with `F0`.",
    ),
    f(
        "forces[].damping",
        "number (N s/m)",
        D("0 on a bumper; required on a damper"),
        &["SPRING_DAMPING"],
        "A damper's coefficient, > 0; a bumper's, >= 0.",
    ),
    f(
        "forces[].stiffness",
        "number (N/m)",
        W("on a bumper"),
        &["STIFFNESS"],
        "A bumper's stiffness k, > 0.",
    ),
    f(
        "forces[].rest_length",
        "number (m)",
        D("from the lay and `preload`"),
        &["LENGTH"],
        "A bumper's free length L0, > 0: it pushes while shorter.  Not with `preload`.",
    ),
    f(
        "forces[].preload",
        "number (N)",
        D("0 (laid just touching)"),
        &["FORCE"],
        "A bumper's push at the lay, >= 0: its free length is the lay's length plus preload \
         / k.  Not with `rest_length`.",
    ),
    // rung AH.3 (1.23.0): how its glyph is drawn
    f(
        "forces[].size",
        "number (m)",
        D("none (the viewer's rule sizes it)"),
        &["DISPLAY_LENGTH"],
        "The size across its line of the glyph the viewer draws: a magnet's faces, a damper's or \
         a bumper's barrel.  No solver, check or output reads it (rung AH.3, 1.23.0).",
    ),
    // rung AN.10 (2.0.0's item 4)
    f(
        "forces[].length",
        "number (m)",
        D("none (the viewer's rule: half the length at the lay)"),
        &["DISPLAY_LENGTH"],
        "A damper's drawn barrel along its line, from `point_a`; refused on a magnet or a \
         bumper.  No solver, check or output reads it (rung AN.10, 2.0.0's item 4).",
    ),
    f(
        "forces[].color",
        "string \"#rrggbb\"",
        D("none (the viewer's rule colours it)"),
        &[],
        "The colour its glyph is drawn in: a `#` and six hexadecimal digits (rung AH.3, 1.23.0).  \
         No solver, check or output reads it.",
    ),
    // rung AN.8 (2.0.0's item 4): whether the viewer draws it
    f(
        "forces[].draw",
        "boolean",
        D("none (the viewer's default for its kind: docs/viewer.md, What the scene controls)"),
        &[],
        "Whether the viewer draws the force law's glyph and its line; left out, the viewer's \
         default, drawn (the scene has no mesh for a magnet's field or a damper).  The View's \
         symbols switch for the kind overrides it for a session.  No solver, check or output \
         reads it (rung AN.8, 2.0.0's item 4).",
    ),
    // loads[]
    f("loads[].body", "string", R, &[], "The body loaded."),
    f(
        "loads[].point",
        "[x, y, z] (m)",
        D("the body's centre of mass"),
        &["LENGTH"],
        "Where, in the body's frame.",
    ),
    f(
        "loads[].force",
        "[[t, fx, fy, fz], ...]",
        R,
        &["TABLE_TIME", "FORCE"],
        "The force (N, world frame) at time t (s), linear between rows.",
    ),
    // rung AN.11 (2.0.0's item 4): how a load is drawn
    f(
        "loads[].color",
        "string \"#rrggbb\"",
        D("none (the loads' colour, the corner's gravity arrow's)"),
        &[],
        "The colour its arrow is drawn in: a `#` and six hexadecimal digits.  No solver, check \
         or output reads it (rung AN.11, 2.0.0's item 4).",
    ),
    f(
        "loads[].draw",
        "boolean",
        D("none (the viewer's default for its kind: docs/viewer.md, What the scene controls)"),
        &[],
        "Whether the viewer draws the load's arrow: at its point, along the force, its head on \
         the point and its length the force's share of the run's largest load (every load's \
         every row).  Left out, the viewer's default, drawn.  The View's symbols switch for \
         the kind overrides it for a session, and the load's row in the Loads section hides \
         it.  No solver, check or output reads it (rung AN.11, 2.0.0's item 4).",
    ),
    // stops[]
    f("stops[].body_a", "string", R, &[], "One body."),
    f(
        "stops[].face_a",
        "string",
        R,
        &[],
        "The name of a `face` guide on `body_a`.",
    ),
    f("stops[].body_b", "string", R, &[], "The other body."),
    f(
        "stops[].face_b",
        "string",
        R,
        &[],
        "The name of a `face` guide on `body_b`: the joint stops where the two faces meet.",
    ),
    // contacts[] (rung Y.2, 1.15.0)
    // rung AH.3 (1.23.0): how a stop is drawn
    f(
        "stops[].depth",
        "number (m)",
        D("none (the viewer's rule sizes it)"),
        &["DISPLAY_LENGTH"],
        "The depth of the block drawn behind face a, along its normal.  No solver, check or \
         output reads it (rung AH.3, 1.23.0).",
    ),
    f(
        "stops[].color",
        "string \"#rrggbb\"",
        D("none (the viewer's rule colours it)"),
        &[],
        "The colour its block is drawn in: a `#` and six hexadecimal digits (rung AH.3, 1.23.0).  \
         No solver, check or output reads it.",
    ),
    // rung AN.8 (2.0.0's item 4): whether the viewer draws it
    f(
        "stops[].draw",
        "boolean",
        D("none (the viewer's default for its kind: docs/viewer.md, What the scene controls)"),
        &[],
        "Whether the viewer draws the stop's blocks: `true` draws a block behind each face, \
         `false` none.  Left out, the viewer's default: a face's block drawn on a body with no \
         mesh or shape, not on one with either (the part shows the lug and the pad; the stop \
         still reports its force and is listed).  The View's symbols switch for the kind \
         overrides it for a session.  No solver, check or output reads it (rung AN.8, 2.0.0's \
         item 4).",
    ),
    f(
        "contacts[].name",
        "string",
        R,
        &[],
        "Its name, unique among the contacts (outputs and events name it).",
    ),
    f(
        "contacts[].body_a",
        "string",
        R,
        &[],
        "The body of the convex side.",
    ),
    f(
        "contacts[].guide_a",
        "string",
        R,
        &[],
        "The name of one guide on `body_a`: a `face` (its `point` is what touches), a \
         `cylinder` or an `edge`.  A face printed by `involve guides` is a rectangle from its \
         corner (`u0` and `v0` 0), so its `point` is a corner: as `guide_a`, move its `point` \
         to where the part touches (rung AM.15, GitHub #44).",
    ),
    f(
        "contacts[].body_b",
        "string",
        R,
        &[],
        "The body of the surface it meets, not `body_a`.",
    ),
    f(
        "contacts[].guide_b",
        "string",
        R,
        &["AXES_PARALLEL", "CLEARANCE"],
        "The name of one guide on `body_b`: a `face`, or a `bore` for a `cylinder`; the two \
         make one of the four pairs (the section's text).",
    ),
    f(
        "contacts[].mu",
        "number",
        D("the friction table's for the two bodies' materials, else 0"),
        &["MU"],
        "The friction coefficient between the two patches.",
    ),
    // rung AH.3 (1.23.0): how its mark is drawn (its size stays its force's)
    f(
        "contacts[].color",
        "string \"#rrggbb\"",
        D("none (the viewer's rule colours it)"),
        &[],
        "The colour its mark is drawn in: a `#` and six hexadecimal digits (rung AH.3, 1.23.0).  \
         No solver, check or output reads it.",
    ),
    // rung AN.10 (2.0.0's item 4)
    f(
        "contacts[].size",
        "number (m)",
        D("none (the viewer's rule: 2 % of the scene's size)"),
        &["DISPLAY_LENGTH"],
        "The diameter of its drawn mark at its largest force (its area in proportion to the \
         force).  No solver, check or output reads it (rung AN.10, 2.0.0's item 4).",
    ),
    // rung AN.8 (2.0.0's item 4): whether the viewer draws it
    f(
        "contacts[].draw",
        "boolean",
        D("none (the viewer's default for its kind: docs/viewer.md, What the scene controls)"),
        &[],
        "Whether the viewer draws the contact's mark; left out, the viewer's default, drawn (it \
         carries the run's force).  The View's symbols switch for the kind overrides it for a \
         session.  No solver, check or output reads it (rung AN.8, 2.0.0's item 4).",
    ),
    // scenario
    f(
        "scenario.gravity",
        "[x, y, z] (m/s^2)",
        T,
        &["GRAVITY"],
        "Gravity, world frame, pointing where things fall.",
    ),
    f(
        "scenario.duration",
        "number (s)",
        T,
        &["DURATION"],
        "How long a run is (`involve run --duration` replaces it).",
    ),
    f(
        "scenario.output_rate",
        "number (1/s)",
        T,
        &["OUTPUT_RATE"],
        "Frames a second: duration x output_rate + 1 frames are written (at most \
         `--max-frames`).",
    ),
    f(
        "scenario.expect",
        "list",
        T,
        &[],
        "The strokes its monitors judge; kept as read (no check reads it since 2.0.0's one \
         solver).",
    ),
    f(
        "scenario.taut",
        "list",
        T,
        &[],
        "The runs that should carry tension; kept as read (no check reads it since 2.0.0's one \
         solver).",
    ),
    // solver
    f(
        "solver.step",
        "number (s)",
        D("1e-4"),
        &["STEP"],
        "The step.",
    ),
    f(
        "solver.newton_tol",
        "number (N or N m)",
        D("1e-8"),
        &["NEWTON_TOL"],
        "The Newton residual a step is accepted at, each row in its own unit: the run's force \
         resolution, to which an open contact's force is zero and a law's gap is held.  Raised only \
         for a run that stops on a row at float64's floor, or on a row whose residual is \
         \"its whole load: an active-set cycle\", which a larger tolerance or a smaller step may \
         settle (rung AM.5, GitHub #40); a stop on a row \"not at float64's floor\" otherwise \
         is not the tolerance's (`model.md`, \"The step\", choosing `newton_tol`).",
    ),
    f(
        "solver.newton_max",
        "integer",
        D("30"),
        &["ITERATIONS"],
        "Newton iterations before the step is halved.",
    ),
    f(
        "solver.route_check",
        "boolean",
        D("true"),
        &[],
        "Check each span against the meshes (`route_through_body`).",
    ),
    f(
        "solver.route_interval",
        "number (s)",
        D("0 (every frame)"),
        &["TIME"],
        "Check the spans at most this often.",
    ),
    // rung AI.3 (1.24.0, item 4): the rigid verdict
    f(
        "solver.strict",
        "boolean",
        D("false"),
        &["STRICT"],
        "The rigid verdict (rung AI.3, 1.24.0): where a step's rigid solve and its rescue do not \
         converge at the halving's floor, the run stops (\"the step does not converge\"), the \
         message naming `strict` and the regularized fallback it did not try.  Off, that step is \
         solved again with every friction row regularized and counted (`model.md`, \"The step\"). \
         `true` or `false` only.",
    ),
    // acknowledged[]
    f(
        "acknowledged[].region",
        "string",
        R,
        &[],
        "A shell pattern on a finding's `class:region` (`cord_clearance:S_*/segment 0/Drum`).",
    ),
    f(
        "acknowledged[].reason",
        "string or null",
        D("null"),
        &[],
        "Why it is accepted, shown beside the finding.",
    ),
];

/// The section a field is in: its path up to the last `.`.
#[must_use]
pub fn section_of(path: &str) -> &str {
    path.rfind('.').map_or("", |i| &path[..i])
}

/// The field's name: its path after the last `.`.
#[must_use]
pub fn name_of(path: &str) -> &str {
    path.rfind('.').map_or(path, |i| &path[i + 1..])
}

/// The display fields (rung AN.14, 2.0.0's item 6): the fields the viewer
/// draws from and no solver reads, each a path of [`FIELDS`].  The page's
/// section "What the viewer draws" lists them with the sentences of their
/// own words that say what is drawn ([`drawn`]), so what a field draws is
/// written once, in its [`Field::doc`] (the schema's `description` starts
/// with the same words).  A test holds the list: every path a field, each
/// field's words saying what is drawn, and every field whose words say no
/// solver reads it here or in [`NOT_DRAWN`].
pub const DISPLAY: &[&str] = &[
    "bodies[].color",
    "bodies[].shape",
    "cords[].color",
    "cords[].width",
    "cords[].draw",
    "cords[].nodes[].width",
    "cords[].nodes[].length",
    "cords[].nodes[].color",
    "cords[].nodes[].draw",
    "joints[].diameter",
    "joints[].draw",
    "springs[].diameter",
    "springs[].wire_diameter",
    "springs[].turns",
    "springs[].color",
    "springs[].draw",
    "springs[].form",
    "springs[].length",
    "springs[].width",
    "springs[].rod",
    "couplings[].face_width",
    "couplings[].teeth_a",
    "couplings[].teeth_b",
    "couplings[].color",
    "couplings[].draw",
    "couplings[].kind",
    "couplings[].z",
    "couplings[].point",
    "couplings[].length",
    "pins[].diameter",
    "pins[].draw",
    "slots[].diameter",
    "slots[].length",
    "slots[].draw",
    "laws[].draw",
    "laws[].size",
    "forces[].size",
    "forces[].length",
    "forces[].color",
    "forces[].draw",
    "loads[].color",
    "loads[].draw",
    "stops[].depth",
    "stops[].color",
    "stops[].draw",
    "contacts[].color",
    "contacts[].size",
    "contacts[].draw",
];

/// The fields whose words say no solver reads them that are not display
/// fields (rung AN.14), each with why: what reads them is the design check.
pub const NOT_DRAWN: &[(&str, &str)] = &[(
    "cords[].min_bend_radius",
    "the design check's bound on a guide's bend, not drawn",
)];

/// The sentences of `field`'s words that say what the viewer draws from it
/// (rung AN.14): each sentence (the words end one with a full stop and two
/// spaces) that names the viewer or a drawing, in order.  Empty for a field
/// whose words say neither.
#[must_use]
pub fn drawn(field: &Field) -> Vec<&'static str> {
    field
        .doc
        .split(".  ")
        .map(str::trim)
        .filter(|s| {
            let l = s.to_ascii_lowercase();
            l.contains("viewer") || l.contains("draw")
        })
        .collect()
}

/// The reader's table for a dataclass section, if `section` is one.
pub(crate) fn table_of(section: &str) -> Option<&'static [normalize::Field]> {
    match section {
        "bodies[]" => Some(normalize::BODY),
        "drives[]" => Some(normalize::DRIVE),
        "scenario" => Some(normalize::SCENARIO),
        _ => None,
    }
}

/// What the reference says of a field's need: "required", or its
/// default (a dataclass field's from the reader's table, as JSON).
#[must_use]
pub fn need_text(field: &Field) -> String {
    match field.need {
        Need::Required => "required".into(),
        Need::Default(d) => d.into(),
        Need::When(w) => format!("required {w}; else null"),
        Need::OnKind(k) => format!("none; required on a {k}"),
        Need::Table => {
            let section = section_of(field.path);
            let name = name_of(field.path);
            match table_of(section).and_then(|t| t.iter().find(|(n, _)| *n == name)) {
                Some(_) if normalize::WRITTEN_WHEN_SET.contains(&name) => {
                    "absent (and not written)".into()
                }
                Some((_, None)) => "required".into(),
                Some((_, Some(d))) => dumps(&d(), &DumpOptions::compact()),
                None => "?".into(),
            }
        }
    }
}

/// Whether a field of the format or a rule between fields names the limit
/// `name` (rung AN.7: [`LIMITS`] also holds the particle solver's, which the
/// reader of versions 1 to 18 still holds an old scene to and `involve
/// limits` keeps printing, a key once printed never dropped; this page and
/// the schema name only version 19's).
#[must_use]
pub fn named(name: &str) -> bool {
    FIELDS.iter().any(|f| f.limits.contains(&name))
        || crate::schema::RELATIONAL.iter().any(|(_, l, _)| *l == name)
}

/// The limit named `name` in [`LIMITS`].
#[must_use]
pub fn limit(name: &str) -> Option<&'static Limit> {
    LIMITS.iter().find(|(n, _)| *n == name).map(|(_, l)| l)
}

/// A Markdown table cell: `|` escaped, one line.
fn cell(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
}

/// The token a text of [`SECTIONS`] or [`FIELDS`] writes where it states the
/// angle from x within which an axis takes y as its default `ref`: the rule
/// is a share of the axis (`involve_geom::consts::REF_FALLBACK_X`, 0.9), a
/// crate this one does not depend on, so [`reference()`] is given the angle
/// it makes (`ref_fallback_deg()`, `acos(0.9)` in degrees) and prints it to
/// one decimal in its place (rung P.3, 1.3.1's item 7: these texts
/// said 26, the model page 25.8).
pub const REF_FALLBACK_DEG: &str = "{REF_FALLBACK_DEG}";

/// The placeholder a row writes for the format's version (rung AN.7):
/// [`reference()`] and the schema put [`crate::FORMAT_VERSION`] in its place,
/// so the rows never state the number themselves.
pub const FORMAT_VERSION: &str = "{FORMAT_VERSION}";

/// The placeholder a row writes for the last earlier version, the last
/// the input commands refuse naming `involve migrate` (rung AN.7), put in its
/// place as [`FORMAT_VERSION`] is.
pub const LAST_OLD_VERSION: &str = "{LAST_OLD_VERSION}";

/// `text` with [`REF_FALLBACK_DEG`] (to one decimal), [`FORMAT_VERSION`] and
/// [`LAST_OLD_VERSION`] put in: the page's and the schema's one substitution.
#[must_use]
pub fn filled(text: &str, ref_fallback_deg: f64) -> String {
    text.replace(REF_FALLBACK_DEG, &format!("{ref_fallback_deg:.1}"))
        .replace(FORMAT_VERSION, &crate::FORMAT_VERSION.to_string())
        .replace(LAST_OLD_VERSION, &(crate::FORMAT_VERSION - 1).to_string())
}

/// `docs/scene-format.md`: the format's reference, written from
/// [`SECTIONS`], [`FIELDS`], the reader's tables, [`LIMITS`] and
/// [`RULES`], with `ref_fallback_deg` (degrees) printed to one decimal for
/// each [`REF_FALLBACK_DEG`].
#[must_use]
#[allow(
    clippy::too_many_lines,
    reason = "one page written top to bottom: split, its parts would only be called once each, in order"
)]
pub fn reference(ref_fallback_deg: f64) -> String {
    let mut o = String::new();
    let _ = writeln!(o, "# The scene format\n");
    let _ = writeln!(
        o,
        "<!-- Generated by `tools/gen_format_docs.sh` from the scene crate's own tables \
         (crates/scene/src/format.rs, the reader's defaults, validate.rs's limits and rules). \
         Do not edit: a test compares this file with what the code writes. -->\n"
    );
    let _ = writeln!(
        o,
        "A scene is a JSON file (`scene.json`) with the meshes it names beside it, or the same \
         packed into one `.iscene` (`involve pack`; docs/outputs.md describes the container).  \
         This page lists every field, section by section: its type, whether it is required \
         or what it is when left out, the bounds Involve holds it to, and what it is.  It is \
         the format 2.0, whose `involve_scene` is {}: one solver and no modes, \
         every element a list of its own at the top level (`cords`, `joints`, `springs`, \
         `couplings`, `pins`, `slots`, `laws`, `forces`, `loads`, `stops`, `contacts`), the \
         run's world in `scenario` and the step's settings in `solver`.  The input commands \
         refuse a scene of an earlier version (1 to {}) by name; `involve migrate` rewrites it \
         as this one and says what it dropped and moved (`migrating.md` lists every name that \
         changed).\n",
        crate::FORMAT_VERSION,
        crate::FORMAT_VERSION - 1,
    );
    // the example refusal, made as the reader makes it (rung AK.9: its
    // adjustment is the bound's own, so the page cannot drift from it)
    let mass = crate::error::Path::root()
        .key("bodies")
        .item(1, Some("B"))
        .key("mass");
    let refusal =
        crate::SceneError::limit(&mass, -1.0, "-1.0", &crate::validate::MASS).in_file("s.json");
    let _ = writeln!(
        o,
        "A scene that breaks a rule is refused when it is read, by every command (exit 65), \
         with the file, the field's path, what was expected, what was found and what to \
         change (`; adjust: ...`):\n\n```\ninvolve check: {refusal}\n```\n"
    );
    let _ = writeln!(o, "## Contents\n");
    for (path, title, _) in SECTIONS {
        let anchor: String = title
            .chars()
            .filter_map(|c| {
                if c.is_ascii_alphanumeric() {
                    Some(c.to_ascii_lowercase())
                } else if c == ' ' || c == '-' {
                    Some('-')
                } else {
                    None
                }
            })
            .collect();
        let _ = writeln!(
            o,
            "- [{}](#{anchor})",
            if path.is_empty() { title } else { path }
        );
    }
    let _ = writeln!(
        o,
        "- [What the viewer draws](#what-the-viewer-draws)\n- [Bounds](#bounds)\n- \
         [Rules](#rules)\n- [Meshes](#meshes)\n"
    );
    for (path, title, intro) in SECTIONS {
        let _ = writeln!(o, "## {title}\n\n{intro}\n");
        let _ = writeln!(o, "| Field | Type | Left out | Bounds | What it is |");
        let _ = writeln!(o, "|---|---|---|---|---|");
        for fld in FIELDS.iter().filter(|x| section_of(x.path) == *path) {
            let bounds: Vec<String> = fld
                .limits
                .iter()
                .map(|n| match limit(n) {
                    Some(l) => format!("{n}: {}", l.expected()),
                    None => (*n).to_string(),
                })
                .collect();
            let _ = writeln!(
                o,
                "| `{}` | {} | {} | {} | {} |",
                name_of(fld.path),
                cell(fld.ty),
                cell(&need_text(fld)),
                cell(&bounds.join("; ")),
                cell(fld.doc)
            );
        }
        let _ = writeln!(o);
    }
    // rung AN.14 (2.0.0's item 6): the display fields gathered, each with the sentences of its
    // own row that say what is drawn, so the fact stays in the row's words (DISPLAY, drawn)
    let _ = writeln!(
        o,
        "## What the viewer draws\n\nThe display fields: what the viewer draws from each, in \
         the words of its row above (the same words open its `description` in \
         `scene.schema.json`).  No solver reads any of them, and a run is the same with them \
         left out.  Where a size is left out the viewer's rule sizes the symbol, and its \
         pointer's read-out says \"the rule's\"; `viewer.md`, \"What the scene controls\", \
         gives each kind's default and the View's symbols switch that overrides `draw` for a \
         session.\n"
    );
    let _ = writeln!(o, "| Field | What the viewer draws from it |");
    let _ = writeln!(o, "|---|---|");
    for path in DISPLAY {
        let Some(fld) = FIELDS.iter().find(|f| f.path == *path) else {
            continue;
        };
        let said: Vec<String> = drawn(fld)
            .iter()
            .map(|t| {
                if t.ends_with('.') {
                    (*t).to_string()
                } else {
                    format!("{t}.")
                }
            })
            .collect();
        let _ = writeln!(o, "| `{path}` | {} |", cell(&said.join("  ")));
    }
    let _ = writeln!(o);
    let _ = writeln!(
        o,
        "## Bounds\n\nEach bound is a plausibility limit, not a property of the solver: wide \
         enough for anything a maker builds, narrow enough that a number outside it is a slip \
         (a unit, a sign, a missing decimal point) and that the arithmetic stays far from \
         overflow.  A bound on a vector is on each component (a length) or on its norm (a \
         direction, which is made unit).\n"
    );
    let _ = writeln!(o, "| Name | Bounds | Why |");
    let _ = writeln!(o, "|---|---|---|");
    for (n, l) in LIMITS.iter().filter(|(n, _)| named(n)) {
        let _ = writeln!(o, "| {n} | {} | {} |", cell(&l.expected()), cell(l.reason));
    }
    let _ = writeln!(
        o,
        "\n## Rules\n\nBesides each field's type and bounds, a scene is refused unless:\n"
    );
    for r in RULES {
        let _ = writeln!(o, "- {r}");
    }
    let _ = writeln!(
        o,
        "\n## Meshes\n\nA body's `mesh` is an STL file (binary or ASCII), relative to the \
         scene file, in the body's frame and in metres.  It must hold at least one facet, at \
         most {} facets, and every coordinate finite and within {} m of its origin.  Its \
         vertices are merged as the reference engine merged them (to {} decimal digits).",
        crate::stl::MAX_FACES,
        crate::stl::MAX_COORDINATE,
        crate::stl::MERGE_DIGITS
    );
    filled(&o, ref_fallback_deg)
}

/// The edits at most between an unknown top-level key and a field of the
/// document for [`near_misses`] to name it: a letter added, dropped,
/// changed, or two side by side swapped is one.
pub const NEAR_EDITS: usize = 2;

/// The edits from `a` to `b` (letters added, dropped, changed, and two
/// neighbours swapped: the optimal string alignment distance).
fn edits(from: &str, to: &str) -> usize {
    let from: Vec<char> = from.chars().collect();
    let to: Vec<char> = to.chars().collect();
    // the table's rows are `from`'s prefixes, its columns `to`'s
    let width = to.len() + 1;
    let mut table = vec![0usize; (from.len() + 1) * width];
    for row in 0..=from.len() {
        table[row * width] = row;
    }
    for (col, cell) in table.iter_mut().enumerate().take(width) {
        *cell = col;
    }
    for row in 1..=from.len() {
        for col in 1..=to.len() {
            let changed = usize::from(from[row - 1] != to[col - 1]);
            let mut best = (table[(row - 1) * width + col] + 1)
                .min(table[row * width + col - 1] + 1)
                .min(table[(row - 1) * width + col - 1] + changed);
            if row > 1 && col > 1 && from[row - 1] == to[col - 2] && from[row - 2] == to[col - 1] {
                best = best.min(table[(row - 2) * width + col - 2] + 1);
            }
            table[row * width + col] = best;
        }
    }
    table[from.len() * width + to.len()]
}

/// Whether `key` is `field`'s words in another order, written with any of
/// `_`, `-`, a space or a change of case between them (`check_design`,
/// `Check-Design` for `design_check`): two words swapped are many edits
/// apart, and the stranger's walk 3 (rung M.6, finding 8) wrote one.
fn same_words(key: &str, field: &str) -> bool {
    let words = |s: &str| {
        let mut w: Vec<String> = s
            .split(|c: char| !c.is_alphanumeric())
            .filter(|p| !p.is_empty())
            .map(str::to_lowercase)
            .collect();
        w.sort();
        w
    };
    let f = words(field);
    f.len() > 1 && words(key) == f
}

/// The name of `names` that `key` is a near miss of: within
/// [`NEAR_EDITS`] edits (and closer than half its length), else its words
/// in another order; the closest, the first of equals.  What
/// [`near_misses`] names a top-level key's field by, and what the
/// adjustment of a field the format does not have offers (rung AK.9).
pub(crate) fn nearest<'n>(key: &str, names: &[&'n str]) -> Option<&'n str> {
    names
        .iter()
        .map(|n| (edits(key, n), *n))
        .filter(|(e, n)| *e <= NEAR_EDITS && 2 * *e < n.chars().count())
        .min_by_key(|(e, _)| *e)
        .map(|(_, n)| n)
        .or_else(|| names.iter().copied().find(|n| same_words(key, n)))
}

/// The top-level keys of a scene's text that the format does not have and
/// that are within [`NEAR_EDITS`] of a field the document has (and closer
/// than half its length), or are its words in another order (`check_design`;
/// M.6, walk 3), each with that field: `("desgin_check", "design_check")`.  Such a key is kept and not read (the document's
/// rule), so a misspelled `design_check` is no check at all; `involve
/// check` and `involve run` print a note for each and change nothing
/// (M.6, the stranger's walk 2).  Empty for text that is not a JSON object.
#[must_use]
pub fn near_misses(text: &str) -> Vec<(String, &'static str)> {
    let Ok(crate::json::Json::Object(kv)) = crate::json::loads(text) else {
        return Vec::new();
    };
    // a scene of version 19 (rung AN.6) is held to its own top level
    let doc = crate::json::Json::Object(kv.clone());
    let known: Vec<&'static str> = if crate::migrate::is_current(&doc) {
        crate::migrate::TOP.to_vec()
    } else {
        FIELDS
            .iter()
            .map(|f| f.path)
            .filter(|p| !p.contains('.') && !p.contains('['))
            .collect()
    };
    let mut out = Vec::new();
    for (k, _) in &kv {
        if known.contains(&k.as_str()) {
            continue;
        }
        if let Some(n) = nearest(k, &known) {
            out.push((k.clone(), n));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::{Path as FsPath, PathBuf};

    use super::*;
    use crate::Scene;
    use crate::error::pattern_of;
    use crate::json::{Json, loads};

    /// The repository's root (two folders above this crate).
    fn repo() -> PathBuf {
        FsPath::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// Rung AN.14 (2.0.0's item 6): [`DISPLAY`] is the format's display
    /// fields.  Each path is a field, named once; each one's words say what
    /// the viewer draws ([`drawn`] finds a sentence); and every field whose
    /// words say no solver reads it is a display field or is in
    /// [`NOT_DRAWN`], so a new field that only draws cannot be left off the
    /// page's "What the viewer draws", nor one listed whose words stop saying
    /// what is drawn.
    #[test]
    fn the_display_fields_each_say_what_is_drawn() {
        let mut seen = BTreeSet::new();
        for path in DISPLAY {
            assert!(seen.insert(*path), "{path} is in DISPLAY twice");
            let fld = FIELDS
                .iter()
                .find(|f| f.path == *path)
                .unwrap_or_else(|| panic!("DISPLAY's {path} is no field of FIELDS"));
            assert!(
                !drawn(fld).is_empty(),
                "{path}'s words do not say what the viewer draws from it: {:?}",
                fld.doc
            );
            assert!(
                !NOT_DRAWN.iter().any(|(p, _)| p == path),
                "{path} is in DISPLAY and NOT_DRAWN"
            );
        }
        for (path, why) in NOT_DRAWN {
            assert!(
                FIELDS.iter().any(|f| f.path == *path),
                "NOT_DRAWN's {path} is no field"
            );
            assert!(!why.is_empty(), "{path}: its reason");
        }
        for fld in FIELDS {
            let l = fld.doc.to_ascii_lowercase();
            if l.contains("no solver") || l.contains("solver does not read") {
                assert!(
                    DISPLAY.contains(&fld.path) || NOT_DRAWN.iter().any(|(p, _)| *p == fld.path),
                    "{}'s words say no solver reads it: put it in DISPLAY (if the viewer draws \
                     from it) or NOT_DRAWN (with what reads it)",
                    fld.path
                );
            }
        }
        // the page gathers each, in DISPLAY's order, with its own sentences
        let page = reference(0.0);
        let at = page
            .find("\n## What the viewer draws\n")
            .expect("the page's section");
        let end = page[at..]
            .find("\n## Bounds")
            .map_or(page.len(), |e| at + e);
        let sec = &page[at..end];
        let mut last = 0;
        for path in DISPLAY {
            let row = format!("| `{path}` | ");
            let here = sec
                .find(&row)
                .unwrap_or_else(|| panic!("the section has no row for {path}"));
            assert!(here > last, "{path}'s row is out of DISPLAY's order");
            last = here;
        }
        assert_eq!(
            sec.lines().filter(|l| l.starts_with("| `")).count(),
            DISPLAY.len(),
            "a row a display field"
        );
    }

    /// The scene holding every field of the format, from the repository's
    /// root (rung AN.1 moved its folder under `tests/fixtures/`).
    const EVERY_FIELD: &str = "tests/fixtures/format/every_field.json";

    /// The spring's part of the fixture (rung E.2, 1.6.0; its travel rung
    /// E.3's): two springs that between them hold every spring field (a
    /// preload and a rest length are not given together), on the fixture's
    /// bodies.  It is spliced into the fixture's `tendons` here: the
    /// fixture's file is under `tests/`, outside rung E.3's paths, so moving
    /// it there is left to a rung that may change that file (the assertion
    /// below says when it has).
    const SPRINGS: &str = r##"[
        {"name": "return", "body_a": "Slider", "point_a": [0, 0, 0.01], "body_b": "Frame",
         "point_b": [0, 0, 0.05], "stiffness": 200, "damping": 0.5, "preload": 1.5,
         "min_length": 0.01, "max_length": 0.08, "diameter": 0.006, "wire_diameter": 0.0008,
         "turns": 7.5, "color": "#c0ffee", "draw": true, "form": "strut", "length": 0.02,
         "rod": 0.002},
        {"name": "latch", "body_a": "Arm", "point_a": [0.02, 0, 0], "point_b": [0.03, 0.01, 0],
         "stiffness": 50, "rest_length": 0.004}
    ]"##;

    /// The colours of rung F.3 (1.7.0), spliced into the fixture's first body
    /// and first tendon cable as [`SPRINGS`] is (its file is outside rung
    /// F.3's paths too).
    const BODY_COLOR: &str = "\"#3366CC\"";
    /// A body's `shape` of rung AH.8 (1.23.0), spliced onto the fixture's
    /// first body as [`BODY_COLOR`] is, every field of a box and its offset
    /// given (a cylinder's are on [`COUPLED_BODIES`]' pinion).
    const BODY_SHAPE: &str = r#"{"type": "box", "size": [0.04, 0.02, 0.01],
        "offset": {"position": [0.0, 0.0, 0.005], "quaternion": [0.0, 0.0, 0.0, 1.0]}}"#;

    /// The twisted segment of rung J.1 (1.9.0), spliced into the fixture's
    /// `cords` as [`SPRINGS`] is (its file is outside rung J.1's
    /// paths too): a sleeve from the hinged arm to the slider, its twist
    /// giving every field.
    const TWISTED: &str = r#"{"name": "sleeve", "EA": 500, "diameter": 0.0004, "nodes": [
        {"type": "end", "body": "Arm", "point": [0.0137, 0, 0],
         "twist": {"radius": 0.0137, "turns": 10.8, "axis": [1, 0, 0], "point": [0, 0, 0],
                   "max_stretch": 1.3}},
        {"type": "end", "body": "Slider", "point": [0.0137, 0, 0.168]}]}"#;
    const CABLE_COLOR: &str = "\"#ff8800\"";

    /// The belt of rung AB.2 (1.18.0), spliced into the fixture's
    /// `cords` after [`SHEATH`] (its file is outside rung AB.2's
    /// paths too): a closed cord round a toothed wrap on the frame and a
    /// plain one on the hinge `Arm`, laid at its route's length (`"slack":
    /// 0`, the explicit zero a closed cord needs).
    const BELT: &str = r#"{"name": "belt", "closed": true, "EA": 2000, "diameter": 0.001,
        "slack": 0, "nodes": [
        {"type": "wrap", "body": "Frame", "point": [0.2, 0, 0], "axis": [0, 1, 0],
         "radius": 0.01, "teeth": true},
        {"type": "wrap", "body": "Arm", "point": [0, 0, 0], "axis": [0, 1, 0], "radius": 0.02}]}"#;

    /// The runner of rung K.2 (1.10.0), spliced into the fixture's
    /// `cords` as [`TWISTED`] is (its file is outside rung K.2's
    /// paths too): a sleeve on the frame's cylinder guide `post`, twisted
    /// from an end over a runner to an end, its first twist bearing on the
    /// rope's via and its runner on the rope's wrap, every runner field
    /// given.
    const SHEATH: &str = r#"{"name": "sheath", "EA": 500, "diameter": 0.0004, "nodes": [
        {"type": "end", "body": "Frame", "point": [0.01, 0, -0.01],
         "twist": {"radius": 0.01, "axis": [0, 0, 1], "turns": 1,
                   "bears_on": [{"cable": "rope", "node": 1}]}},
        {"type": "runner", "body": "Frame", "guide": "post", "point": [0.01, 0, 0],
         "twist": {"turns": 1}, "bears_on": [{"cable": "rope", "node": 2}]},
        {"type": "end", "body": "Frame", "point": [0.01, 0, 0.01]}]}"#;

    /// The couplings of rung U.2 (1.12.0), spliced into the fixture's
    /// `tendons` as [`SPRINGS`] is (its file is outside rung U.2's paths
    /// too), with the two hinges they need beside the fixture's arm and
    /// slider ([`COUPLED_BODIES`]): a rack from the arm to the slider by the
    /// arm's pitch radius, a mesh between the two hinges by both radii, and
    /// a ratio from the arm to the pinion with every optional field given.
    const COUPLINGS: &str = r##"[
        {"name": "rack", "body_a": "Arm", "body_b": "Slider", "pitch_radius_a": 0.01,
         "kind": "rack", "length": 0.08, "z": 0.002},
        {"name": "mesh", "body_a": "Pinion", "body_b": "Wheel", "pitch_radius_a": 0.006,
         "pitch_radius_b": 0.018, "face_width": 0.004, "teeth_a": 12, "teeth_b": 36,
         "color": "#aa5500", "draw": false, "kind": "gear"},
        {"name": "drive", "body_a": "Arm", "body_b": "Pinion", "ratio": -2, "efficiency": 0.9,
         "backlash": 0.001, "pitch_radius_a": 0.012, "pitch_radius_b": 0.024, "kind": "worm",
         "length": 0.03, "point": [0.0, 0.001, 0.0]}
    ]"##;
    /// The two hinges [`COUPLINGS`] meshes, on the world as the arm is.
    const COUPLED_BODIES: &str = r#"[
        {"name": "Pinion", "kind": "hinge", "position": [0.2, 0.0, 0.0], "axis": [0.0, 1.0, 0.0],
         "mass": 0.01, "shape": {"type": "cylinder", "radius": 0.01, "length": 0.005}},
        {"name": "Wheel", "kind": "hinge", "position": [0.2, 0.0, 0.024],
         "axis": [0.0, 1.0, 0.0], "mass": 0.03}
    ]"#;

    /// The pin and the slot of rung W.2 (1.13.0), spliced into the fixture's
    /// `tendons` as [`COUPLINGS`] is (its file is outside rung W.2's paths
    /// too): the arm pinned to the wheel where their points meet at the pose
    /// (the world's [0.15, 0, 0.012]), and the slider's origin on the
    /// arm's line through the world's origin along z, every field given.
    const PINS: &str = r#"[
        {"name": "knuckle", "body_a": "Arm", "point_a": [0.05, 0.0, 0.012], "body_b": "Wheel",
         "point_b": [-0.05, 0.0, -0.012], "axis": [0.0, 1.0, 0.0], "diameter": 0.004,
         "draw": true}
    ]"#;
    const SLOTS: &str = r#"[
        {"name": "slot", "body_a": "Slider", "point_a": [0.0, 0.0, 0.0], "body_b": "Arm",
         "line_point": [-0.1, 0.0, 0.0], "line_dir": [0.0, 0.0, 1.0], "axis": [0.0, 1.0, 0.0],
         "diameter": 0.003, "draw": false, "length": 0.05}
    ]"#;

    /// The screw and the joint springs of rung X.2 (1.14.0), spliced into
    /// the fixture as [`PINS`] is (its file is outside rung X.2's paths
    /// too): a screw on the world beside the fixture's bodies with its
    /// thread's entry in `joints` (every thread field given), a
    /// torsion spring on the arm laid at a `rest` with its travel, and a
    /// damper on the screw's travel laid at a preload.
    const SCREW_BODY: &str = r#"{"name": "Lead", "kind": "screw", "position": [0.3, 0.0, 0.0],
        "axis": [0.0, 0.0, 1.0], "pitch": 0.002, "hand": "left", "mass": 0.05,
        "inertia": [[1e-6, 0, 0], [0, 1e-6, 0], [0, 0, 2e-7]]}"#;
    const SCREW_JOINT: &str = r#"{"body": "Lead", "mu": 0.2, "radius": 0.004,
        "flank_angle": 0.25, "drag": 0.01, "diameter": 0.01, "draw": true}"#;
    const JOINT_SPRINGS: &str = r##"[
        {"name": "lid", "joint": "Arm", "stiffness": 0.2, "damping": 0.02, "rest": 1.2,
         "max_deflection": 1.5, "diameter": 0.01, "wire_diameter": 0.001, "turns": 4,
         "color": "#336699", "draw": false, "form": "leaf", "length": 0.03, "width": 0.004},
        {"name": "nut", "joint": "Lead", "stiffness": 50, "preload": 0.5}
    ]"##;

    /// The contact of rung Y.2 (1.15.0), spliced into the fixture's
    /// scenario as [`PINS`] is into its tendons (its file is outside rung
    /// Y.2's paths too): the slider's stop face's point on the frame's
    /// plate, a point on a face, every contact field given.
    const CONTACTS: &str = r##"[
        {"name": "touch", "body_a": "Slider", "guide_a": "stop_face", "body_b": "Frame",
         "guide_b": "plate", "mu": 0.2, "color": "#00aa00", "draw": true, "size": 0.004}
    ]"##;

    /// A joint's pin (rung AA.2, 1.17.0), spliced into the fixture's
    /// `joints` as [`LAWS`] is (its file is outside rung AA.2's
    /// paths): the hinge `Arm`'s entry gains a `pin` with its four fields,
    /// and the driven `Spool` an entry of its own with a `pin_radius`.  The
    /// two are on two joints, so a probe of one radius's bound is not met
    /// first by the rule that the two radii of one joint agree.
    const PIN: &str = r#"{"radius": 0.003, "material": "steel", "break_load": 500.0,
        "safety_factor": 2.0}"#;
    /// [`PIN`]'s companion: a driven hinge's entry with a `pin_radius`.
    const PIN_RADIUS_JOINT: &str = r#"{"body": "Spool", "pin_radius": 0.002}"#;

    /// [`PIN`] put on the fixture's `Arm` joint and [`PIN_RADIUS_JOINT`]
    /// added to its joints (rung AA.2), `text` the fixture's file.
    fn put_pins(joints: &mut Vec<Json>, text: &str) {
        assert!(
            !text.contains("\"pin_radius\"") && !text.contains("\"break_load\": 500"),
            "the fixture holds a joint's pin: PIN and PIN_RADIUS_JOINT have moved into it, \
             remove them here"
        );
        let Some(Json::Object(arm)) = joints
            .iter_mut()
            .find(|x| matches!(x.get("body"), Some(Json::Str(b)) if b == "Arm"))
        else {
            panic!("tests/fixtures/format/every_field.json: the hinge Arm's joint")
        };
        arm.push(("pin".into(), loads(PIN).unwrap()));
        joints.push(loads(PIN_RADIUS_JOINT).unwrap());
    }

    /// The laws of rung Z.2 (1.16.0), spliced into the fixture's `tendons`
    /// as [`PINS`] is (its file is outside rung Z.2's paths too): a cam on
    /// the pinion lifting the slider, read as a spline, its point and mu
    /// given, and a ratchet's tooth from the pinion to the wheel, periodic,
    /// read straight.  The first has no `period`, so a probe of its table's
    /// last number reaches the bound and not the period's closing rule.
    const LAWS: &str = r#"[
        {"name": "lift", "body_a": "Pinion", "body_b": "Slider", "sense": ">=",
         "profile": [[0.0, 0.0], [0.5, 0.004], [1.0, 0.01]], "interp": "spline",
         "point": [0.0, 0.0, 0.01], "mu": 0.1, "draw": false, "size": 0.003},
        {"name": "click", "body_a": "Pinion", "body_b": "Wheel", "sense": "<=",
         "profile": [[0.0, 0.0], [0.5, 0.2], [0.52, 0.0]], "period": 0.52}
    ]"#;

    /// The joints of more than one coordinate of rung AC.2 (1.19.0), put
    /// last among the fixture's bodies as [`SCREW_BODY`] is (its file is
    /// outside rung AC.2's paths too): a universal (its `point`, `axis_a`
    /// and `axis_b`), a ball (its `point`), a cylindrical joint (its
    /// `axis`) and the tendon mode's free body, each with its mass and
    /// inertia; and [`JOINT_DRIVES`] after the fixture's drives.
    const JOINT_BODIES: &str = r#"[
        {"name": "Cross", "kind": "universal", "position": [0.5, 0.0, 0.0],
         "point": [0.0, 0.0, 0.01], "axis_a": [0.0, 0.0, 1.0], "axis_b": [1.0, 0.0, 0.0],
         "mass": 0.02, "inertia": [[1e-6, 0, 0], [0, 1e-6, 0], [0, 0, 1e-6]]},
        {"name": "Socket", "kind": "ball", "position": [0.6, 0.0, 0.0], "point": [0.0, 0.0, 0.0],
         "mass": 0.02, "com": [0.0, 0.0, -0.02],
         "inertia": [[1e-6, 0, 0], [0, 1e-6, 0], [0, 0, 1e-6]]},
        {"name": "Shaft", "kind": "cylindrical", "position": [0.7, 0.0, 0.0],
         "axis": [0.0, 1.0, 0.0], "mass": 0.02,
         "inertia": [[1e-6, 0, 0], [0, 1e-6, 0], [0, 0, 1e-6]]},
        {"name": "Loose", "kind": "free", "position": [0.8, 0.0, 0.0], "mass": 0.02,
         "inertia": [[1e-6, 0, 0], [0, 1e-6, 0], [0, 0, 1e-6]]}
    ]"#;
    /// [`JOINT_BODIES`]' drives: each of the universal's two coordinates
    /// and the cylindrical joint's travel, by `on`.
    const JOINT_DRIVES: &str = r#"[
        {"body": "Cross", "type": "angle", "on": "a", "angle": [[0.0, 0.0], [1.0, 0.5]]},
        {"body": "Cross", "type": "angle", "on": "b", "angle": [[0.0, 0.0], [1.0, -0.5]]},
        {"body": "Shaft", "type": "velocity", "on": "travel", "velocity": 0.01}
    ]"#;

    /// [`JOINT_BODIES`]' ball's `joints[]` entry (rung AC.4, the
    /// owner's ruling 1 of 2026-12-07): its damping on its turn, the one
    /// field of a joint's entry a ball reads.
    const BALL_JOINT: &str = r#"{"body": "Socket", "damping": 0.01}"#;

    /// [`JOINT_BODIES`] put last among the fixture's bodies and
    /// [`JOINT_DRIVES`] after its drives (rung AC.2), and [`BALL_JOINT`]
    /// last among its tendon joints (rung AC.4), `top` the fixture's
    /// document and `text` its file.
    fn put_joints(top: &mut [(String, Json)], text: &str) {
        assert!(
            !text.contains("\"universal\"") && !text.contains("\"on\""),
            "the fixture holds a joint of more than one coordinate: JOINT_BODIES and \
             JOINT_DRIVES have moved into it, remove them here"
        );
        for (key, more) in [("bodies", JOINT_BODIES), ("drives", JOINT_DRIVES)] {
            let Some((_, Json::Array(list))) = top.iter_mut().find(|(k, _)| k == key) else {
                panic!("tests/fixtures/format/every_field.json: a {key} list")
            };
            let Json::Array(more) = loads(more).unwrap() else {
                panic!("a list of {key}")
            };
            list.extend(more);
        }
        let Some((_, Json::Object(t))) = top.iter_mut().find(|(k, _)| k == "tendons") else {
            panic!("tests/fixtures/format/every_field.json: a tendons section")
        };
        let Some((_, Json::Array(joints))) = t.iter_mut().find(|(k, _)| k == "joints") else {
            panic!("tests/fixtures/format/every_field.json: a tendons.joints list")
        };
        joints.push(loads(BALL_JOINT).unwrap());
    }

    /// [`BELT`] put last among the fixture's cords (rung AB.2), `text` the
    /// fixture's file.
    fn put_belt(cables: &mut Vec<Json>, text: &str) {
        assert!(
            !text.contains("\"closed\"") && !text.contains("\"teeth\""),
            "the fixture holds a belt: BELT has moved into it, remove it here"
        );
        cables.push(loads(BELT).unwrap());
    }

    /// The force laws of rung AD.2 (1.20.0), spliced into the fixture's
    /// `tendons` as [`LAWS`] is (its file is outside the rung's paths): a
    /// magnet by its closed form and one by a table, a damper, a bumper at a
    /// rest length (to the world) and one at a preload, so every field is
    /// in one.  The bumper at a rest length comes before the damper, so the
    /// first entry giving `damping` is one where it may be left out; the
    /// table's last row's last number is its force, which a probe takes
    /// past `MAGNET_FORCE` before the order rule that it is 0 (the order is
    /// the validator's, after the bounds).
    const FORCES: &str = r##"[
        {"name": "catch", "kind": "magnet", "body_a": "Pinion", "point_a": [0, 0, 0],
         "body_b": "Slider", "point_b": [0.001, 0, 0], "F0": 12.5, "g0": 0.004,
         "size": 0.01, "color": "#cc3333", "draw": true},
        {"name": "latch", "kind": "magnet", "body_a": "Pinion", "point_a": [0, 0, 0],
         "body_b": "Slider", "point_b": [0, 0.001, 0],
         "table": [[0, 8], [0.001, 4], [0.003, 1], [0.006, 0]]},
        {"name": "pad", "kind": "bumper", "body_a": "Slider", "point_a": [0, 0, 0],
         "point_b": [0, 0, -0.011], "stiffness": 1000, "damping": 20, "rest_length": 0.01},
        {"name": "air", "kind": "damper", "body_a": "Slider", "point_a": [0, 0, 0],
         "body_b": "Pinion", "point_b": [0, 0, 1], "damping": 0.5, "length": 0.4},
        {"name": "stop", "kind": "bumper", "body_a": "Slider", "point_a": [0, 0, 0],
         "point_b": [0, 0, 0.02], "stiffness": 500, "preload": 0.5}
    ]"##;

    /// The display fields of rung AH.3 (1.23.0) the splices above do not
    /// carry, put on the fixture's own elements (its file is outside the
    /// rung's paths too): a cord's `width` on its first cord, a `wrap`'s
    /// `width` and `color` and a `drum`'s `length` and `color` on the
    /// rope's, and a stop's `depth` and `color` on its stop.
    const LOOKS: [(&str, &str, &str); 13] = [
        ("cable", "width", "0.003"),
        // rung AN.8 (2.0.0's item 4): each kind's `draw`, both values among them
        ("cable", "draw", "true"),
        ("wrap", "draw", "false"),
        ("drum", "draw", "true"),
        ("stop", "draw", "true"),
        ("wrap", "width", "0.006"),
        ("wrap", "color", "\"#778899\""),
        ("drum", "length", "0.03"),
        ("drum", "color", "\"#445566\""),
        ("stop", "depth", "0.002"),
        ("stop", "color", "\"#ff0000\""),
        // rung AN.11 (2.0.0's item 4): a load's `draw` and `color`
        ("load", "draw", "true"),
        ("load", "color", "\"#aa6600\""),
    ];

    /// [`LOOKS`] put on the fixture's first cord, its first `wrap` and
    /// `drum` nodes and its first stop (rung AH.3) and load (rung AN.11), `top` the fixture's
    /// document and `text` its file.
    fn put_looks(top: &mut [(String, Json)], text: &str) {
        fn on(x: &mut Json, key: &str, value: &str) {
            let Json::Object(kv) = x else {
                panic!("an object")
            };
            kv.push((key.into(), loads(value).unwrap()));
        }
        fn list<'a>(top: &'a mut [(String, Json)], path: &[&str]) -> &'a mut Vec<Json> {
            let mut v = top
                .iter_mut()
                .find(|(k, _)| k == path[0])
                .map(|(_, v)| v)
                .unwrap();
            for k in &path[1..] {
                let Json::Object(kv) = v else {
                    panic!("an object at {k}")
                };
                v = kv.iter_mut().find(|(x, _)| x == k).map(|(_, v)| v).unwrap();
            }
            let Json::Array(a) = v else {
                panic!("a list at {path:?}")
            };
            a
        }
        for (_, key, _) in LOOKS {
            assert!(
                !text.contains(&format!("\"{key}\"")) || key == "color",
                "the fixture holds {key}: LOOKS has moved into it, remove it here"
            );
        }
        for (what, key, value) in LOOKS {
            match what {
                "stop" => on(&mut list(top, &["scenario", "stops"])[0], key, value),
                "load" => on(&mut list(top, &["scenario", "loads"])[0], key, value),
                "cable" => on(&mut list(top, &["tendons", "cables"])[0], key, value),
                node => {
                    let cables = list(top, &["tendons", "cables"]);
                    let n = cables
                        .iter_mut()
                        .filter_map(|c| match c {
                            Json::Object(kv) => kv.iter_mut().find(|(k, _)| k == "nodes"),
                            _ => None,
                        })
                        .filter_map(|(_, ns)| match ns {
                            Json::Array(a) => Some(a),
                            _ => None,
                        })
                        .flatten()
                        .find(|n| matches!(n.get("type"), Some(Json::Str(t)) if t == node))
                        .unwrap_or_else(|| panic!("the fixture's first {node} node"));
                    on(n, key, value);
                }
            }
        }
    }

    /// The fixture that holds every field at least once
    /// (`tests/fixtures/format/every_field.json`, with [`SPRINGS`] in its `tendons`,
    /// rung F.3's colours on its first body and first tendon cable, and
    /// rung J.1's [`TWISTED`] cable and rung K.2's [`SHEATH`] last among its
    /// cables, and rung U.2's [`COUPLINGS`] with their [`COUPLED_BODIES`],
    /// and rung W.2's [`PINS`] and [`SLOTS`], and rung X.2's [`SCREW_BODY`]
    /// with its [`SCREW_JOINT`] and the [`JOINT_SPRINGS`] after the
    /// springs, and rung Z.2's [`LAWS`], and rung AB.2's [`BELT`] last among its
    /// cables, and rung AC.2's [`JOINT_BODIES`] last among its bodies with
    /// their [`JOINT_DRIVES`]).
    #[expect(
        clippy::too_many_lines,
        reason = "one splice a rung, each beside the assertion that its file does not hold it yet (rung AC.2's the hundred-and-first line)"
    )]
    fn every_display_field() -> Json {
        let p = repo().join(EVERY_FIELD);
        let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        let mut doc = loads(&text).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        let Json::Object(top) = &mut doc else {
            panic!("{}: an object", p.display())
        };
        let Some((_, Json::Object(t))) = top.iter_mut().find(|(k, _)| k == "tendons") else {
            panic!("{}: a tendons section", p.display())
        };
        assert!(
            !t.iter().any(|(k, _)| k == "springs"),
            "the fixture holds springs: SPRINGS has moved into it, remove it here"
        );
        let Json::Array(mut springs) = loads(SPRINGS).unwrap() else {
            panic!("a list of springs")
        };
        let Json::Array(joint_springs) = loads(JOINT_SPRINGS).unwrap() else {
            panic!("a list of springs")
        };
        springs.extend(joint_springs);
        t.push(("springs".into(), Json::Array(springs)));
        let Some((_, Json::Array(joints))) = t.iter_mut().find(|(k, _)| k == "joints") else {
            panic!("{}: a tendons.joints list", p.display())
        };
        assert!(
            !text.contains("\"screw\""),
            "the fixture holds a screw: SCREW_BODY and SCREW_JOINT have moved into it, remove \
             them here"
        );
        joints.push(loads(SCREW_JOINT).unwrap());
        put_pins(joints, &text);
        assert!(
            !t.iter().any(|(k, _)| k == "couplings"),
            "the fixture holds couplings: COUPLINGS has moved into it, remove it here"
        );
        t.push(("couplings".into(), loads(COUPLINGS).unwrap()));
        assert!(
            !t.iter().any(|(k, _)| k == "pins" || k == "slots"),
            "the fixture holds pins or slots: PINS and SLOTS have moved into it, remove them here"
        );
        t.push(("pins".into(), loads(PINS).unwrap()));
        t.push(("slots".into(), loads(SLOTS).unwrap()));
        assert!(
            !t.iter().any(|(k, _)| k == "laws"),
            "the fixture holds laws: LAWS has moved into it, remove it here"
        );
        t.push(("laws".into(), loads(LAWS).unwrap()));
        assert!(
            !t.iter().any(|(k, _)| k == "forces"),
            "the fixture holds force laws: FORCES has moved into it, remove it here"
        );
        t.push(("forces".into(), loads(FORCES).unwrap()));
        let first = |v: &mut Json| -> Vec<(String, Json)> {
            let Json::Array(a) = v else { panic!("a list") };
            let Json::Object(kv) = &a[0] else {
                panic!("an object")
            };
            kv.clone()
        };
        let put = |v: &mut Json, key: &str, text: &str| {
            let mut kv = first(v);
            assert!(
                !kv.iter().any(|(k, _)| k == key),
                "the fixture holds {key}: remove it here"
            );
            kv.push((key.into(), loads(text).unwrap()));
            let Json::Array(a) = v else { panic!("a list") };
            a[0] = Json::Object(kv);
        };
        let cables = &mut t.iter_mut().find(|(k, _)| k == "cables").unwrap().1;
        put(cables, "color", CABLE_COLOR);
        let Json::Array(list) = cables else {
            panic!("a list of cables")
        };
        assert!(
            !text.contains("\"twist\""),
            "the fixture holds a twist: TWISTED has moved into it, remove it here"
        );
        list.push(loads(TWISTED).unwrap());
        assert!(
            !text.contains("\"runner\""),
            "the fixture holds a runner: SHEATH has moved into it, remove it here"
        );
        list.push(loads(SHEATH).unwrap());
        put_belt(list, &text);
        let bodies = &mut top.iter_mut().find(|(k, _)| k == "bodies").unwrap().1;
        put(bodies, "color", BODY_COLOR);
        // rung AH.8 (1.23.0): a box with its offset on the first body, a cylinder on
        // COUPLED_BODIES' pinion
        put(bodies, "shape", BODY_SHAPE);
        let Json::Array(list) = bodies else {
            panic!("a list of bodies")
        };
        let Json::Array(more) = loads(COUPLED_BODIES).unwrap() else {
            panic!("a list of bodies")
        };
        list.extend(more);
        list.push(loads(SCREW_BODY).unwrap());
        put_joints(top, &text);
        put_looks(top, &text);
        let Some((_, Json::Object(scenario))) = top.iter_mut().find(|(k, _)| k == "scenario")
        else {
            panic!("{}: a scenario", p.display())
        };
        assert!(
            !scenario.iter().any(|(k, _)| k == "contacts"),
            "the fixture holds contacts: CONTACTS has moved into it, remove it here"
        );
        scenario.push(("contacts".into(), loads(CONTACTS).unwrap()));
        doc
    }

    /// `doc`, a document of versions 1 to 18, in version 19's layout (rung
    /// AN.7: the table is keyed by version 19's paths): the old `tendons`
    /// section's lists at the top level (`cables` as `cords`), its
    /// `settings` as `solver`, the scenario's `loads`, `stops` and
    /// `contacts` at the top level, and what version 19 does not have (the
    /// particle solver's `cables`, `solver` and body fields) dropped.  A
    /// move of the layout only, every field the document gives kept, where
    /// `involve migrate` would also drop a stay (the fixture's sheath is
    /// one, its every node on the frame) and its run's defaults.
    fn to_current(doc: &Json) -> Json {
        let Json::Object(top) = doc else {
            panic!("a scene: an object")
        };
        let get = |k: &str| top.iter().find(|(x, _)| x == k).map(|(_, v)| v.clone());
        let tendons = get("tendons");
        let in_tendons = |k: &str| tendons.as_ref().and_then(|t| t.get(k)).cloned();
        let scenario = get("scenario");
        let mut out: Vec<(String, Json)> = Vec::new();
        for k in crate::migrate::TOP {
            let v = match k {
                "involve_scene" => Some(Json::Int(crate::migrate::FORMAT_VERSION)),
                "solver" => in_tendons("settings"),
                "scenario" => scenario.as_ref().map(|sc| {
                    let Json::Object(kv) = sc else {
                        panic!("a scenario: an object")
                    };
                    Json::Object(
                        kv.iter()
                            .filter(|(x, _)| !crate::migrate::RISEN.contains(&x.as_str()))
                            .cloned()
                            .collect(),
                    )
                }),
                k if crate::migrate::RISEN.contains(&k) => {
                    scenario.as_ref().and_then(|sc| sc.get(k)).cloned()
                }
                k => match crate::migrate::ELEMENTS.iter().find(|(new, _)| *new == k) {
                    Some((_, old)) => in_tendons(old),
                    None => get(k),
                },
            };
            let v = match (k, v) {
                ("bodies", Some(Json::Array(bodies))) => Some(Json::Array(
                    bodies
                        .into_iter()
                        .map(|b| match b {
                            Json::Object(kv) => Json::Object(
                                kv.into_iter()
                                    .filter(|(x, _)| {
                                        !crate::migrate::PARTICLE_BODY_FIELDS.contains(&x.as_str())
                                    })
                                    .collect(),
                            ),
                            b => b,
                        })
                        .collect(),
                )),
                (_, v) => v,
            };
            if let Some(v) = v {
                out.push((k.to_string(), v));
            }
        }
        Json::Object(out)
    }

    /// The fields the reader looked up (`crate::read::record`), which are
    /// the paths of the old layout the version-19 reader reads through
    /// (`migrate::read_current`), as version 19 names them: the particle
    /// solver's (`cables`, the old `solver`'s, a body's particle fields, the
    /// `tendons` section itself) dropped, every other renamed as a refusal's
    /// path is (`migrate::rename_path`).
    fn current(read: BTreeSet<String>) -> BTreeSet<String> {
        read.into_iter()
            .filter(|f| {
                !(f == "cables"
                    || f.starts_with("cables[]")
                    || f == "solver"
                    || f.starts_with("solver.")
                    || f == "tendons"
                    || f.strip_prefix("bodies[].").is_some_and(|k| {
                        crate::migrate::PARTICLE_BODY_FIELDS.contains(&name_of(k))
                            && !k.contains('.')
                    }))
            })
            .map(|f| crate::migrate::rename_path(&f))
            .collect()
    }

    /// [`every_display_field`] with the solver's `strict` (rung AI.3,
    /// 1.24.0) at its default, in version 19's layout ([`to_current`]): every
    /// field of the table.  Apart, so the fuzz root's display scene
    /// (`the_fuzz_roots_display_scene_is_every_field`), written from the
    /// display fields alone, stays at the display version.
    fn every_field() -> Json {
        to_current(&every_old_field())
    }

    /// [`every_field`] in the old layout (versions 1 to 18).
    fn every_old_field() -> Json {
        let mut doc = every_display_field();
        let settings = path_mut(&mut doc, &["tendons", "settings"]);
        let Json::Object(settings) = settings else {
            panic!("tests/fixtures/format/every_field.json: tendons.settings, an object")
        };
        assert!(
            !settings.iter().any(|(k, _)| k == "strict"),
            "the fixture holds strict: remove it here"
        );
        settings.push(("strict".into(), Json::Bool(false)));
        doc
    }

    /// The object at `keys` in `doc`, each an object's key.
    fn path_mut<'a>(doc: &'a mut Json, keys: &[&str]) -> &'a mut Json {
        keys.iter().fold(doc, |v, k| {
            let Json::Object(kv) = v else {
                panic!("{k}: under an object")
            };
            kv.iter_mut()
                .find(|(x, _)| x == k)
                .map_or_else(|| panic!("{k}: given"), |(_, y)| y)
        })
    }

    /// The page shows the spring (rung E.3, which ended rung E.2's
    /// `NOT_ON_THE_PAGE_YET`): its section, each of its fields (eleven, and
    /// rung F.3's four: three sizes and a colour), and the versions a scene
    /// with one, and one with a size or a colour, are written as.
    #[test]
    fn the_page_shows_the_spring() {
        let page = reference(25.8);
        let fields: Vec<&str> = FIELDS
            .iter()
            .map(|x| x.path)
            .filter(|p| p.starts_with("springs[]."))
            .collect();
        // rung X.2 (1.14.0): the joint spring's three, `joint`, `rest` and `max_deflection`
        // rung AN.8 (2.0.0's item 4): its `draw`; rung AN.9 its `form`, `length`, `width`, `rod`
        assert_eq!(fields.len(), 11 + 4 + 3 + 1 + 4, "{fields:?}");
        let at = page
            .find("## springs[]: linear springs")
            .expect("the springs' section");
        let section = &page[at..at + page[at..].find("\n## solver").unwrap()];
        for p in &fields {
            let row = format!("| `{}` |", name_of(p));
            assert!(section.contains(&row), "{p} is not in the section");
        }
        // rung F.3: each colour's row, in its section
        for p in ["bodies[].color", "cords[].color"] {
            assert!(FIELDS.iter().any(|x| x.path == p), "{p}");
        }
    }

    /// The page shows the twist (rung J.1, 1.9.0): its section after the
    /// nodes', each of its five fields in it (and rung K.2's `bears_on`), the
    /// node's row, the version a scene with one is written as, and the rule
    /// that places it.
    #[test]
    fn the_page_shows_the_twist() {
        let page = reference(25.8);
        let fields: Vec<&str> = FIELDS
            .iter()
            .map(|x| x.path)
            .filter(|p| section_of(p) == "cords[].nodes[].twist")
            .collect();
        assert_eq!(
            fields.iter().map(|p| name_of(p)).collect::<Vec<_>>(),
            [
                "radius",
                "turns",
                "axis",
                "point",
                "max_stretch",
                "bears_on"
            ]
        );
        let at = page
            .find("## cords[].nodes[].twist: a twisted segment")
            .expect("the twist's section");
        let section = &page[at..at + page[at..].find("\n## joints").unwrap()];
        for p in &fields {
            let row = format!("| `{}` |", name_of(p));
            assert!(section.contains(&row), "{p} is not in the section");
        }
        // the cylinder's three are bounded as a guide's numbers are
        for k in ["radius", "axis", "point"] {
            let x = FIELDS
                .iter()
                .find(|x| x.path == format!("cords[].nodes[].twist.{k}"))
                .unwrap();
            assert_eq!(x.limits, ["GUIDE"], "{k}");
            let guide = FIELDS
                .iter()
                .find(|x| x.path == format!("bodies[].guides[].{k}"))
                .unwrap();
            assert_eq!(x.ty, guide.ty, "{k}: the cylinder guide's type");
        }
        assert!(page.contains(
            "a node's `twist` stands on a segment whose two nodes are each an `end` or a `runner`"
        ));
    }

    /// The page shows the runner and the `bears_on` (rung K.2, 1.10.0): the
    /// node's two rows (`guide` required on a runner, `bears_on` an empty
    /// list when left out), the twist's `bears_on` row, the two item
    /// sections with their `cable` and `node`, the version a scene with one
    /// is written as (first in the writer's sentence, and in each section's
    /// words, from [`crate::RUNNER_SCENE_VERSION`]), and the rules that place
    /// a runner and name what a `bears_on` bears on.
    /// The node `type` row is the reader's [`crate::tendons::NODE_TYPES`]
    /// (rung K.2, attempt 3, the verifier's defect 1: the row was a literal
    /// that still read four types after the reader took `runner`): its type
    /// cell is the list quoted and joined, built here at run time to hold the
    /// compile-time constant, every type named in its words, and the page's
    /// row is that cell; the `body` and `point` rows say what they are on a
    /// runner.
    #[test]
    fn the_node_type_row_is_node_types() {
        use crate::tendons::{NODE_TYPES, NODE_TYPES_IN_WORDS};
        let quoted: Vec<String> = NODE_TYPES.iter().map(|t| format!("\"{t}\"")).collect();
        let (last, rest) = quoted.split_last().unwrap();
        let words = format!("{} or {last}", rest.join(", "));
        assert_eq!(NODE_TYPES_IN_WORDS, words);
        let row = |p: &str| FIELDS.iter().find(|x| x.path == p).unwrap();
        let ty = row("cords[].nodes[].type");
        assert_eq!(ty.ty, words);
        for t in NODE_TYPES {
            assert!(
                ty.doc.contains(&format!("`{t}`")),
                "{t} is not in the row's words"
            );
        }
        for p in ["body", "point"] {
            let x = row(&format!("cords[].nodes[].{p}"));
            assert!(
                x.doc.contains("runner"),
                "the {p} row says nothing of a runner"
            );
        }
        let page = reference(25.8);
        assert!(
            page.contains(&format!("| `type` | {words} | required |")),
            "the page's node type row is not NODE_TYPES"
        );
    }

    #[test]
    fn the_page_shows_the_runner() {
        let page = reference(25.8);
        let row = |p: &str| {
            let x = FIELDS
                .iter()
                .find(|x| x.path == p)
                .unwrap_or_else(|| panic!("{p}"));
            (need_text(x), x.ty)
        };
        assert_eq!(
            row("cords[].nodes[].guide"),
            ("none; required on a runner".to_string(), "string")
        );
        for p in ["cords[].nodes[].bears_on", "cords[].nodes[].twist.bears_on"] {
            assert_eq!(row(p).0, "[] (bears on nothing)", "{p}");
        }
        for (section, next) in [
            (
                "## cords[].nodes[].bears_on[]: what a runner's pressure bears on",
                "\n## cords[].nodes[].twist:",
            ),
            (
                "## cords[].nodes[].twist.bears_on[]: what a sleeve's pressure bears on",
                "\n## joints",
            ),
        ] {
            let at = page.find(section).expect(section);
            let text = &page[at..at + page[at..].find(next).expect(next)];
            for k in ["cable", "node"] {
                assert!(text.contains(&format!("| `{k}` | ")), "{section}: {k}");
            }
        }
        assert!(
            page.contains("## cords[].nodes[]: a cord's route"),
            "the nodes' section"
        );
        for rule in [
            "a `runner` stands between two twisted segments, or between a twisted segment and an \
             `end`",
            "a `bears_on` (a runner's, or a twist's) names",
        ] {
            assert!(page.contains(rule), "{rule}");
        }
    }

    /// The page shows the coupling (rung U.2, 1.12.0): its section after the
    /// springs', each of its eight fields in it, the version a scene with
    /// one is written as (first in the writer's sentence, and in the
    /// section's words, from [`crate::COUPLING_SCENE_VERSION`]), and the
    /// rule that states its refusals.
    #[test]
    fn the_page_shows_the_coupling() {
        let page = reference(25.8);
        let fields: Vec<&str> = FIELDS
            .iter()
            .map(|x| x.path)
            .filter(|p| section_of(p) == "couplings[]")
            .map(name_of)
            .collect();
        assert_eq!(
            fields,
            [
                "name",
                "body_a",
                "body_b",
                "ratio",
                "pitch_radius_a",
                "pitch_radius_b",
                "efficiency",
                "backlash",
                "face_width",
                "teeth_a",
                "teeth_b",
                "color",
                "draw",
                "kind",
                "z",
                "point",
                "length"
            ]
        );
        let at = page
            .find("## couplings[]: gears, racks and worms")
            .expect("the couplings' section");
        let section = &page[at..at + page[at..].find("\n## solver").unwrap()];
        for k in &fields {
            assert!(section.contains(&format!("| `{k}` |")), "{k}");
        }
        assert!(page.contains("a coupling's `body_a` and `body_b` are two bodies of the scene"));
        assert!(page.contains("| `couplings` | list of objects | [] |"));
    }

    /// The page shows the pin and the slot (rung W.2, 1.13.0): their
    /// sections and fields in the reader's order, the lists in `tendons`
    /// bounded by PINS, the version a scene with one is written as (first in
    /// the writer's sentence, and in each section's words, from
    /// [`crate::LOOP_SCENE_VERSION`]), and the rule that states their
    /// refusals.
    #[test]
    fn the_page_shows_the_pin_and_the_slot() {
        let page = reference(25.8);
        for (section, title, want) in [
            (
                "pins[]",
                "## pins[]: pins that close a loop",
                &[
                    "name", "body_a", "point_a", "body_b", "point_b", "axis", "diameter", "draw",
                ][..],
            ),
            (
                "slots[]",
                "## slots[]: slots that close a loop",
                &[
                    "name",
                    "body_a",
                    "point_a",
                    "body_b",
                    "line_point",
                    "line_dir",
                    "axis",
                    "diameter",
                    "length",
                    "draw",
                ][..],
            ),
        ] {
            let fields: Vec<&str> = FIELDS
                .iter()
                .map(|x| x.path)
                .filter(|p| section_of(p) == section)
                .map(name_of)
                .collect();
            assert_eq!(fields, want, "{section}");
            let at = page.find(title).expect(title);
            let end = page[at + 1..]
                .find("\n## ")
                .map_or(page.len(), |e| at + 1 + e);
            let text = &page[at..end];
            for k in &fields {
                assert!(text.contains(&format!("| `{k}` |")), "{section}: {k}");
            }
        }
        assert!(page.contains("a pin's or a slot's `body_a` and `body_b` are two bodies"));
        let pins = limit("PINS").unwrap().expected();
        assert!(page.contains(&format!("| `pins` | list of objects | [] | PINS: {pins} |")));
        assert!(page.contains(&format!(
            "| `slots` | list of objects | [] | PINS: {pins} |"
        )));
    }

    /// The page shows the screw and the joint spring (rung X.2, 1.14.0): the
    /// screw's `pitch` and `hand` among the bodies' fields after `axis`, its
    /// thread's `flank_angle` among the joints', the joint spring's
    /// `joint`, `rest` and `max_deflection` among the springs', the version
    /// a scene with one is written as (first in the writer's sentence, and
    /// in each section's words, from [`crate::SCREW_SCENE_VERSION`]), and the
    /// rules that state their refusals.
    #[test]
    fn the_page_shows_the_screw_and_the_joint_spring() {
        let page = reference(25.8);
        let names = |section: &str| -> Vec<&str> {
            FIELDS
                .iter()
                .map(|x| x.path)
                .filter(|p| section_of(p) == section)
                .map(name_of)
                .collect()
        };
        let bodies = names("bodies[]");
        let axis = bodies.iter().position(|k| *k == "axis").unwrap();
        assert_eq!(&bodies[axis..axis + 3], ["axis", "pitch", "hand"]);
        assert!(names("joints[]").contains(&"flank_angle"));
        for k in ["joint", "rest", "max_deflection"] {
            assert!(names("springs[]").contains(&k), "{k}");
        }
        for (title, k) in [
            ("## bodies[]: the parts", "pitch"),
            ("## joints[]: joint friction and limits", "flank_angle"),
            ("## springs[]: linear springs", "joint"),
        ] {
            let at = page.find(title).expect(title);
            let end = page[at + 1..]
                .find("\n## ")
                .map_or(page.len(), |e| at + 1 + e);
            let text = &page[at..end];
            assert!(text.contains(&format!("| `{k}` |")), "{title}: {k}");
        }
        assert!(page.contains("a `screw` body has a `pitch` > 0 and a `hand`"));
        assert!(page.contains("a spring that names a `joint` (a joint spring)"));
    }

    /// The page shows the contact (rung Y.2, 1.15.0): its section after the
    /// stops', each of its six fields in it, the scenario's `contacts` row,
    /// the version a scene with one is written as (in the section's words,
    /// the field's and the page's first sentence) and the rule that names
    /// the four pairs and the two bounds.
    #[test]
    fn the_page_shows_the_contact() {
        let page = reference(25.8);
        let fields: Vec<&str> = FIELDS
            .iter()
            .map(|x| x.path)
            .filter(|p| section_of(p) == "contacts[]")
            .map(name_of)
            .collect();
        assert_eq!(
            fields,
            [
                "name", "body_a", "guide_a", "body_b", "guide_b", "mu", "color", "size", "draw"
            ]
        );
        let at = page
            .find("## contacts[]: patches that touch")
            .expect("the contacts' section");
        assert!(
            page[..at].contains("## stops[]: faces that meet"),
            "after the stops"
        );
        let end = page[at + 1..]
            .find("\n## ")
            .map_or(page.len(), |e| at + 1 + e);
        for k in &fields {
            assert!(page[at..end].contains(&format!("| `{k}` |")), "{k}");
        }
        let (_, _, words) = SECTIONS
            .iter()
            .find(|(p, _, _)| *p == "contacts[]")
            .unwrap();
        for (_, _, pair) in crate::CONTACT_PAIRS {
            assert!(words.contains(pair.words()), "{}", pair.words());
        }
        let rule = crate::validate::RULES
            .iter()
            .find(|r| r.starts_with("a contact's `name`"))
            .unwrap();
        for (_, _, pair) in crate::CONTACT_PAIRS {
            assert!(rule.contains(pair.words()), "{}", pair.words());
        }
        assert!(rule.contains("AXES_PARALLEL") && rule.contains("CLEARANCE"));
        assert!(page.contains("a contact's `name` is unique among the contacts"));
    }

    /// The page shows the law (rung Z.2, 1.16.0): its section after the
    /// slots', each of its nine fields in it, the tendons section's `laws`
    /// row, the version a scene with one is written as (in the section's
    /// words and the page's first sentence) and the rule that names its
    /// bounds.
    #[test]
    fn the_page_shows_the_law() {
        let page = reference(25.8);
        let fields: Vec<&str> = FIELDS
            .iter()
            .map(|x| x.path)
            .filter(|p| section_of(p) == "laws[]")
            .map(name_of)
            .collect();
        assert_eq!(
            fields,
            [
                "name", "body_a", "body_b", "profile", "sense", "period", "interp", "point", "mu",
                "draw", "size"
            ]
        );
        let at = page
            .find("## laws[]: laws between two joints")
            .expect("the laws' section");
        assert!(
            page[..at].contains("## slots[]: slots that close a loop"),
            "after the slots"
        );
        let end = page[at + 1..]
            .find("\n## ")
            .map_or(page.len(), |e| at + 1 + e);
        for k in &fields {
            assert!(page[at..end].contains(&format!("| `{k}` |")), "{k}");
        }
        assert!(page.contains("| `laws` | list of objects | [] |"));
        let (_, _, words) = SECTIONS.iter().find(|(p, _, _)| *p == "laws[]").unwrap();
        for w in crate::tendons::LAW_SENSES
            .iter()
            .chain(crate::tendons::LAW_INTERPS.iter())
        {
            assert!(words.contains(&format!("`\"{w}\"`")), "{w}: {words}");
        }
        let rule = crate::validate::RULES
            .iter()
            .find(|r| r.starts_with("a law's `body_a`"))
            .unwrap();
        for bound in ["LAW_ROWS", "ANGLE", "LENGTH", "MU"] {
            assert!(rule.contains(bound), "{bound}");
        }
    }

    /// The page shows a joint's pin (rung AA.2, 1.17.0): the joints' rows
    /// `pin_radius` and `pin`, the pin's section after the joints' with its
    /// four fields, the version a scene with one is written as (in the
    /// sections' words and the page's first sentence) and the rule that
    /// names its bounds.
    #[test]
    fn the_page_shows_the_joints_pin() {
        let page = reference(25.8);
        let fields: Vec<&str> = FIELDS
            .iter()
            .map(|x| x.path)
            .filter(|p| section_of(p) == "joints[].pin")
            .map(name_of)
            .collect();
        assert_eq!(
            fields,
            ["radius", "material", "break_load", "safety_factor"]
        );
        let joints = page
            .find("## joints[]: joint friction and limits")
            .expect("the joints' section");
        let at = page
            .find("## joints[].pin: the joint's pin")
            .expect("the pin's section");
        assert!(joints < at, "after the joints'");
        let end = page[at + 1..]
            .find("\n## ")
            .map_or(page.len(), |e| at + 1 + e);
        for k in &fields {
            assert!(page[at..end].contains(&format!("| `{k}` |")), "{k}");
        }
        assert!(page[joints..at].contains("| `pin_radius` |"));
        assert!(page[joints..at].contains("| `pin` | object |"));
        let rule = crate::validate::RULES
            .iter()
            .find(|r| r.starts_with("a joint's `pin_radius`"))
            .unwrap();
        for bound in ["RADIUS", "BREAK_LOAD", "SAFETY_FACTOR"] {
            assert!(rule.contains(bound), "{bound}");
        }
    }

    /// The page shows a belt (rung AB.2, 1.18.0): the cords' row `closed`,
    /// the nodes' row `teeth`, the version a scene with either is written
    /// as (in the cords' section's words and the page's first sentence),
    /// and the rule that names a closed cord's refusals.
    #[test]
    fn the_page_shows_the_belt() {
        let page = reference(25.8);
        let section = |title: &str| {
            let at = page.find(title).unwrap_or_else(|| panic!("{title}"));
            let end = page[at + 1..]
                .find("\n## ")
                .map_or(page.len(), |e| at + 1 + e);
            &page[at..end]
        };
        let cords = section("## cords[]: the cords");
        assert!(cords.contains("| `closed` | boolean | false |"), "{cords}");
        let nodes = section("## cords[].nodes[]: a cord's route");
        assert!(nodes.contains("| `teeth` | boolean | false |"), "{nodes}");
        let (_, _, words) = SECTIONS.iter().find(|(p, _, _)| *p == "cords[]").unwrap();
        assert!(words.contains("`\"slack\": 0`"), "{words}");
        let rule = crate::validate::RULES
            .iter()
            .find(|r| r.starts_with("a `closed` cord"))
            .unwrap();
        for word in [
            "`end`",
            "`drum`",
            "`runner`",
            "`twist`",
            "`bears_on`",
            "`teeth`",
        ] {
            assert!(rule.contains(word), "{word}: {rule}");
        }
    }

    /// `bodies[].kind`'s Type column names every kind the reader takes,
    /// `crate::model::KINDS` in its order, quoted, joined by ", " and a
    /// last " or " (AC.2 attempt 3, the verifier's defect 2: the row
    /// listed six of the nine; a kind added to the reader and not to the
    /// row fails here).
    #[test]
    fn the_kind_row_lists_every_kind() {
        let quoted: Vec<String> = crate::model::KINDS
            .iter()
            .map(|k| format!("{k:?}"))
            .collect();
        let (last, head) = quoted.split_last().expect("the kinds");
        let want = format!("{} or {last}", head.join(", "));
        let row = FIELDS
            .iter()
            .find(|x| x.path == "bodies[].kind")
            .map(|x| x.ty);
        assert_eq!(row, Some(want.as_str()));
    }

    /// `springs[].form`'s type is the four words of
    /// [`crate::tendons::SPRING_FORMS`], in their order, so the schema's
    /// `enum` is the reader's (AN.9's verifier's note 2); and
    /// `couplings[].kind`'s the five of [`crate::tendons::COUPLING_KINDS`].
    #[test]
    fn the_form_row_lists_every_form() {
        fn words(names: &[&str]) -> String {
            let quoted: Vec<String> = names.iter().map(|n| format!("{n:?}")).collect();
            let (last, rest) = quoted.split_last().unwrap();
            format!("{} or {last}", rest.join(", "))
        }
        for (path, names) in [
            (
                "springs[].form",
                crate::tendons::SPRING_FORMS
                    .iter()
                    .map(|(n, _)| *n)
                    .collect::<Vec<_>>(),
            ),
            (
                "couplings[].kind",
                crate::tendons::COUPLING_KINDS
                    .iter()
                    .map(|(n, _)| *n)
                    .collect::<Vec<_>>(),
            ),
        ] {
            let row = FIELDS.iter().find(|x| x.path == path).map(|x| x.ty);
            assert_eq!(row, Some(words(&names).as_str()), "{path}");
        }
    }

    /// The page shows the joints of more than one coordinate (rung AC.2,
    /// 1.19.0): the kinds in the bodies' section with their coordinates,
    /// the body's `point`, `axis_a` and `axis_b` and the drive's `on` in
    /// their tables with their bounds, the version a scene with one is
    /// written as (at the head of the writer's sentence and in the version
    /// field's), and the rules that hold them.
    #[test]
    fn the_page_shows_the_joints_of_more_than_one_coordinate() {
        let page = reference(25.8);
        let section = |title: &str| {
            let at = page.find(title).unwrap_or_else(|| panic!("{title}"));
            let end = page[at + 1..]
                .find("\n## ")
                .map_or(page.len(), |e| at + 1 + e);
            &page[at..end]
        };
        let bodies = section("## bodies[]: the parts");
        for row in [
            "| `point` | [x, y, z] (m) or null | absent (and not written) | LENGTH:",
            "| `axis_a` | [x, y, z] or null | absent (and not written) | DIRECTION:",
            "| `axis_b` | [x, y, z] or null | absent (and not written) | DIRECTION:",
        ] {
            assert!(bodies.contains(row), "{row}: {bodies}");
        }
        let drives = section("## drives[]: what moves the joints");
        assert!(
            drives.contains("| `on` | \"turn\", \"travel\", \"a\", \"b\" or null | absent (and not written) |  |"),
            "{drives}"
        );
        let (_, _, words) = SECTIONS.iter().find(|(p, _, _)| *p == "bodies[]").unwrap();
        for kind in [
            crate::Kind::Ball,
            crate::Kind::Cylindrical,
            crate::Kind::Universal,
        ] {
            assert!(words.contains(&format!("`{}`", kind.name())), "{words}");
            let coords: Vec<String> = kind
                .coordinates()
                .iter()
                .map(|c| format!("`{c}`"))
                .collect();
            // the ball's coordinates are a rotation vector, named in words on the page
            if kind != crate::Kind::Ball {
                assert!(words.contains(&coords.join(" and ")), "{kind:?}: {words}");
            }
        }
        let rule = crate::validate::RULES
            .iter()
            .find(|r| r.starts_with("a `ball` body has a `point`"))
            .unwrap();
        for word in [
            "`axis_a`",
            "`axis_b`",
            "AXES_PARALLEL",
            "`parent`",
            "`mass`",
            "`inertia`",
        ] {
            assert!(rule.contains(word), "{word}: {rule}");
        }
        let rule = crate::validate::RULES
            .iter()
            .find(|r| r.starts_with("a drive on a `cylindrical` body"))
            .unwrap();
        for c in ["turn", "travel", "a", "b"] {
            assert!(rule.contains(&format!("{c:?}")), "{c}: {rule}");
        }
    }

    /// The page shows the force laws (rung AD.2, 1.20.0): their section
    /// after the laws', each of its thirteen fields in it with its bounds,
    /// the tendons section's `forces` row, each kind's word, the version a
    /// scene with one is written as (in the section's words, at the head of
    /// the writer's sentence and in the version field's) and the rule that
    /// names its bounds.
    #[test]
    fn the_page_shows_the_force_laws() {
        let page = reference(25.8);
        let fields: Vec<&str> = FIELDS
            .iter()
            .map(|x| x.path)
            .filter(|p| section_of(p) == "forces[]")
            .map(name_of)
            .collect();
        assert_eq!(
            fields,
            [
                "name",
                "kind",
                "body_a",
                "point_a",
                "body_b",
                "point_b",
                "F0",
                "g0",
                "table",
                "damping",
                "stiffness",
                "rest_length",
                "preload",
                "size",
                "length",
                "color",
                "draw"
            ]
        );
        let at = page
            .find("## forces[]: magnets, dampers and bumpers")
            .expect("the force laws' section");
        assert!(
            page[..at].contains("## laws[]: laws between two joints"),
            "after the laws"
        );
        let end = page[at + 1..]
            .find("\n## ")
            .map_or(page.len(), |e| at + 1 + e);
        for k in &fields {
            assert!(page[at..end].contains(&format!("| `{k}` |")), "{k}");
        }
        assert!(page[at..end].contains(
            "| `table` | [[gap, force], ...] (m, N) | required on a magnet without `F0`; else \
             null | FORCE_TABLE_ROWS:"
        ));
        assert!(page.contains("| `forces` | list of objects | [] |"));
        let (_, _, words) = SECTIONS.iter().find(|(p, _, _)| *p == "forces[]").unwrap();
        let kind = FIELDS.iter().find(|x| x.path == "forces[].kind").unwrap();
        for w in crate::tendons::FORCE_KINDS {
            assert!(words.contains(&format!("`{w}`")), "{w}: {words}");
            assert!(
                kind.doc.contains(&format!("`\"{w}\"`")),
                "{w}: {}",
                kind.doc
            );
        }
        let rule = crate::validate::RULES
            .iter()
            .find(|r| r.starts_with("a force law's `kind`"))
            .unwrap();
        for bound in [
            "MAGNET_FORCE",
            "MAGNET_GAP",
            "FORCE_TABLE_ROWS",
            "STIFFNESS",
            "SPRING_DAMPING",
        ] {
            assert!(rule.contains(bound), "{bound}: {rule}");
        }
    }

    /// The `api` fuzz target's display-bearing scene (rung AH.8, AH.4's
    /// verifier's note 3: the shared root held no scene that gives a display
    /// field, so `display=1` was fuzzed only on its null branches):
    /// `fuzz/scenes/every_display/scene.json` is this table's every-field
    /// scene with its splices, as Involve writes it, which gives every
    /// display field the format has ([`crate::DISPLAY_FIELDS`],
    /// [`crate::DISPLAY_NODE_FIELDS`], [`crate::DISPLAY_BODY_FIELDS`] and a
    /// coupling's pitch radii beside its ratio), each at least once.
    /// `involve_fuzz::app_root` copies it into the shared root.  On a
    /// difference the bytes it should hold are written to the temporary
    /// directory and the failure names the copy that puts them in place (no
    /// environment variable: one read from `src/` is a variable of the
    /// binary's, `docs/cli.md`'s table).
    #[test]
    fn the_fuzz_roots_display_scene_is_every_field() {
        let doc = every_display_field();
        // the fuzz root is the scene as Involve writes it, version 19 (rung AN.6:
        // `Scene::to_json`, which keeps every element, where `involve migrate` would drop the
        // sheath's stay and the display fields it carries); each display field is looked for in
        // it, its list named as version 19 names it (rung AN.7)
        let sc = read_any(&doc).unwrap();
        let current = sc.to_json();
        let gives = |list: &str, key: &str| {
            let w = loads(&current).unwrap();
            let list = crate::migrate::rename_path(list);
            let items = list
                .split('.')
                .try_fold(&w, |v, k| v.get(k))
                .cloned()
                .unwrap_or(Json::Null);
            matches!(&items, Json::Array(a) if a.iter().any(|x| {
                x.get(key).is_some_and(|v| !matches!(v, Json::Null))
                    || matches!(x.get("nodes"), Some(Json::Array(n)) if n.iter().any(|y| {
                        y.get(key).is_some_and(|v| !matches!(v, Json::Null))
                    }))
            }))
        };
        for (list, keys) in crate::DISPLAY_FIELDS {
            for k in *keys {
                assert!(gives(list, k), "{list}[].{k}: not given");
            }
        }
        for k in crate::DISPLAY_NODE_FIELDS {
            assert!(gives("cords", k), "a node's {k}: not given");
        }
        for k in crate::DISPLAY_BODY_FIELDS {
            assert!(gives("bodies", k), "a body's {k}: not given");
        }
        assert!(gives("couplings", "pitch_radius_a"));
        let p = repo().join("fuzz/scenes/every_display/scene.json");
        if std::fs::read_to_string(&p).unwrap_or_default() != current {
            let want = std::env::temp_dir().join("every_display.json");
            std::fs::write(&want, &current).unwrap();
            panic!(
                "{}: not this table's every-field scene as Involve writes it; its bytes are in \
                 {} (cp it there)",
                p.display(),
                want.display()
            );
        }
    }

    /// The version in words (rung AN.7; through 1.27.0 rung E.3's list of
    /// the versions read): the rule's line and the version field's text say
    /// [`crate::FORMAT_VERSION`] and the last earlier version, refused by
    /// name, so a version that moves fails here until the words follow it.
    #[test]
    fn the_versions_in_words_are_the_readers() {
        let v = crate::FORMAT_VERSION;
        assert_eq!(
            crate::READ_VERSIONS.last().copied(),
            Some(v - 1),
            "the last earlier version"
        );
        let rule = crate::validate::RULES[0];
        assert!(
            rule.contains(&format!(
                "`involve_scene` is {v} (a scene of versions 1 to {}",
                v - 1
            )),
            "{rule}"
        );
        let f = FIELDS.iter().find(|x| x.path == "involve_scene").unwrap();
        assert!(f.doc.contains(FORMAT_VERSION), "{}", f.doc);
        assert!(f.doc.contains(LAST_OLD_VERSION), "{}", f.doc);
        assert!(
            filled(f.doc, 25.8).contains(&format!("version, {v}:")),
            "{}",
            f.doc
        );
    }

    /// Every scene committed in the repository: the smoke subset, the
    /// design fixtures, the examples (unpacked here from the folders
    /// they were packed from: the smoke subset) and the fixture above.
    fn committed_scenes() -> Vec<PathBuf> {
        let mut out = vec![repo().join(EVERY_FIELD)];
        // the ladder cases (rung E.2): the spring's scenes are committed scenes too
        let mut stack = vec![
            repo().join("tests/golden"),
            repo().join("tests/design"),
            repo().join("tests/cases"),
        ];
        while let Some(d) = stack.pop() {
            let Ok(rd) = std::fs::read_dir(&d) else {
                continue;
            };
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "json")
                    && std::fs::read_to_string(&p).is_ok_and(|t| t.contains("\"involve_scene\""))
                {
                    out.push(p);
                }
            }
        }
        out.sort();
        out
    }

    /// `doc` read as an input command reads it (rung AN.7: an earlier
    /// version refused by name, `Scene::parse_input`'s gate, which the schema
    /// holds to its one version) and held to the input rules.
    fn read(doc: &Json) -> Result<Scene, crate::SceneError> {
        crate::migrate::refuse_earlier(doc, "s.json")?;
        read_any(doc)
    }

    /// `doc` read whatever its version (the old reader's for 1 to 18) and
    /// held to the input rules.
    fn read_any(doc: &Json) -> Result<Scene, crate::SceneError> {
        let s = Scene::from_json(doc, None)?;
        s.validate()?;
        Ok(s)
    }

    /// Every field the reader looks up is in the table, and every field
    /// of the table is looked up, reading the fixture (which also reads
    /// cleanly).
    #[test]
    fn the_table_is_what_the_reader_reads() {
        let table: BTreeSet<&str> = FIELDS.iter().map(|x| x.path).collect();
        assert_eq!(table.len(), FIELDS.len(), "a field listed twice");
        let mut seen = BTreeSet::new();
        // the fixture with what is spliced into it (the springs, rung F.3's colours)
        let (r, read_fixture) = crate::read::record(|| read(&every_field()));
        r.unwrap_or_else(|e| panic!("every_field() with its splices: {e}"));
        seen.extend(current(read_fixture));
        for p in committed_scenes() {
            let text = std::fs::read_to_string(&p).unwrap();
            let Ok(doc) = loads(&text) else { continue };
            let (r, read) = crate::read::record(|| read_any(&doc));
            let read = current(read);
            if p.ends_with("every_field.json") {
                r.unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            }
            for f in &read {
                assert!(
                    table.contains(f.as_str()),
                    "{}: the reader reads {f}, which the format's table (crates/scene/src/format.rs) does not list",
                    p.display()
                );
            }
            seen.extend(read);
        }
        for f in &table {
            // the top-level lists and sections the dataclass reader fills
            // are read whole (normalize), not looked up by key
            assert!(
                seen.contains(*f) || section_of(f).is_empty(),
                "{f} is in the table but the reader never looked it up (tests/fixtures/format/every_field.json must hold it)"
            );
        }
    }

    /// Each dataclass section's fields are the reader's table's, in its
    /// order; every section has a heading and every field a section.
    #[test]
    fn the_sections_are_the_readers_tables() {
        for section in ["bodies[]", "drives[]", "scenario"] {
            // version 19's: the reader's table less the particle solver's fields and the lists
            // that stand at the top level (rung AN.7)
            let want: Vec<&str> = table_of(section)
                .unwrap()
                .iter()
                .map(|(n, _)| *n)
                .filter(|n| {
                    !(section == "bodies[]" && crate::migrate::PARTICLE_BODY_FIELDS.contains(n)
                        || section == "scenario" && crate::migrate::RISEN.contains(n))
                })
                .collect();
            let have: Vec<&str> = FIELDS
                .iter()
                .filter(|x| section_of(x.path) == section)
                .map(|x| name_of(x.path))
                .collect();
            assert_eq!(have, want, "{section}");
            for x in FIELDS.iter().filter(|x| section_of(x.path) == section) {
                assert_eq!(x.need, Need::Table, "{}", x.path);
            }
        }
        for x in FIELDS {
            assert!(
                SECTIONS.iter().any(|(p, _, _)| *p == section_of(x.path)),
                "{}: no section",
                x.path
            );
            if x.need == Need::Table {
                assert!(table_of(section_of(x.path)).is_some(), "{}", x.path);
            }
            for n in x.limits {
                assert!(limit(n).is_some(), "{}: no limit {n}", x.path);
            }
        }
    }

    /// The first object at `section` (a pattern) in `doc` that has `key`.
    fn find_mut<'a>(doc: &'a mut Json, section: &str, key: &str) -> Option<&'a mut Json> {
        fn walk<'a>(v: &'a mut Json, parts: &[&str], key: &str) -> Option<&'a mut Json> {
            match parts.split_first() {
                None => match v {
                    Json::Object(kv) if kv.iter().any(|(k, _)| k == key) => Some(v),
                    _ => None,
                },
                Some((first, rest)) => {
                    let (name, items) = match first.strip_suffix("[]") {
                        Some(n) => (n, true),
                        None => (*first, false),
                    };
                    let Json::Object(kv) = v else { return None };
                    let child = kv.iter_mut().find(|(k, _)| k == name).map(|(_, c)| c)?;
                    if items {
                        let Json::Array(a) = child else { return None };
                        a.iter_mut().find_map(|x| walk(x, rest, key))
                    } else {
                        walk(child, rest, key)
                    }
                }
            }
        }
        let parts: Vec<&str> = if section.is_empty() {
            Vec::new()
        } else {
            section.split('.').collect()
        };
        walk(doc, &parts, key)
    }

    /// `v` with every number in it replaced by `x` (integers by `i`).
    fn every_number(v: &Json, x: f64, i: i64) -> Json {
        match v {
            Json::Array(a) => Json::Array(a.iter().map(|y| every_number(y, x, i)).collect()),
            Json::Object(kv) => Json::Object(
                kv.iter()
                    .map(|(k, y)| (k.clone(), every_number(y, x, i)))
                    .collect(),
            ),
            Json::Int(_) => Json::Int(i),
            Json::Float(_) | Json::Null => Json::Float(x),
            other => other.clone(),
        }
    }

    /// `v` with its last number replaced by `x` (an integer by `i`).
    fn last_number(json: &Json, value: f64, int: i64) -> Json {
        match json {
            Json::Array(items) if !items.is_empty() => {
                let mut items = items.clone();
                let last = items.len() - 1;
                items[last] = last_number(&items[last], value, int);
                Json::Array(items)
            }
            other => every_number(other, value, int),
        }
    }

    /// Each bound the table names is the one the input rules refuse an
    /// out-of-range value of that field with; a numeric field the table
    /// gives no bound is refused by no bound (a guide's numbers excepted:
    /// GUIDE bounds them all, after the guide's own rules, and the table
    /// names it on each since rung AK.13b, so a probe its own rule refuses
    /// first is taken as that rule's).
    #[test]
    fn each_bound_is_the_validators() {
        let base = every_field();
        read(&base).unwrap();
        for fld in FIELDS {
            let (section, key) = (section_of(fld.path), name_of(fld.path));
            let orig = find_slot(&mut base.clone(), section, key).clone();
            let numeric = match &orig {
                Json::Int(_) | Json::Float(_) | Json::Null => true,
                Json::Array(a) => !a
                    .iter()
                    .any(|x| matches!(x, Json::Str(_) | Json::Object(_))),
                _ => false,
            };
            if !numeric {
                continue;
            }
            // (the probe found a refusal at this field, by which bound)
            let mut matched: Option<Option<&str>> = None;
            // every number of the value out of range, then only its last
            // (a table's rows have their own rules, such as increasing
            // times, that every number at once would break first)
            let probes = [(1e30, 1_000_000_000_000i64), (-1e30, -1_000_000_000_000)]
                .into_iter()
                .flat_map(|(x, i)| [every_number(&orig, x, i), last_number(&orig, x, i)])
                .chain(other_forms());
            for probe in probes {
                let mut doc = base.clone();
                *find_slot(&mut doc, section, key) = probe;
                let Err(e) = read(&doc) else { continue };
                if !pattern_of(&e.field).starts_with(fld.path) {
                    continue;
                }
                let named = LIMITS
                    .iter()
                    .find(|(_, l)| e.expected == l.expected())
                    .map(|(n, _)| *n);
                matched = Some(named);
                if named.is_some() {
                    break;
                }
            }
            let in_guide = section.starts_with("bodies[].guides[]");
            match (matched.flatten(), fld.limits.is_empty()) {
                (Some(n), false) => assert!(
                    fld.limits.contains(&n),
                    "{}: the validator refuses it by {n}, the table says {:?}",
                    fld.path,
                    fld.limits
                ),
                (Some(n), true) => assert!(
                    in_guide && n == "GUIDE",
                    "{}: the validator bounds it by {n}, the table names no bound",
                    fld.path
                ),
                // a guide's own rule (a groove's radius under its
                // helix's, a range in order) refuses the probe at the
                // field before GUIDE is reached (rung AK.13b: GUIDE named
                // on every number of a guide, as the reader holds it)
                (None, false) if in_guide && fld.limits == ["GUIDE"] && matched.is_some() => {}
                (None, false) => panic!(
                    "{}: the table names {:?}, but no out-of-range value is refused by it",
                    fld.path, fld.limits
                ),
                (None, true) => {}
            }
        }
    }

    /// The slot of `key` in the first object at `section` that has it.
    fn find_slot<'a>(doc: &'a mut Json, section: &str, key: &str) -> &'a mut Json {
        let Some(Json::Object(kv)) = find_mut(doc, section, key) else {
            panic!("{section}.{key}: not in tests/fixtures/format/every_field.json")
        };
        kv.iter_mut()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
            .unwrap()
    }

    /// A required field left out is refused naming it; a defaulted one
    /// left out is not refused at its path.
    #[test]
    fn required_fields_are_refused_when_left_out() {
        let base = every_field();
        for fld in FIELDS.iter().filter(|x| x.need != Need::Table) {
            let (section, key) = (section_of(fld.path), name_of(fld.path));
            let mut doc = base.clone();
            let Some(Json::Object(kv)) = find_mut(&mut doc, section, key) else {
                panic!(
                    "{}: not in tests/fixtures/format/every_field.json",
                    fld.path
                )
            };
            kv.retain(|(k, _)| k != key);
            let r = read(&doc);
            let at_field = r
                .as_ref()
                .err()
                .is_some_and(|e| pattern_of(&e.field) == fld.path);
            match fld.need {
                // required in a case: the fixture may or may not be it
                Need::When(_) | Need::OnKind(_) => {}
                // a top-level list left out is refused by what names it
                Need::Required if section.is_empty() => assert!(
                    r.is_err(),
                    "{}: required, but a scene without it reads",
                    fld.path
                ),
                Need::Required => assert!(
                    at_field,
                    "{}: required, but a scene without it gives {:?}",
                    fld.path,
                    r.err()
                ),
                _ => assert!(
                    !at_field,
                    "{}: has a default, but a scene without it is refused: {:?}",
                    fld.path,
                    r.err()
                ),
            }
        }
        // and a dataclass field's need is the table's, by construction
        for fld in FIELDS.iter().filter(|x| x.need == Need::Table) {
            assert_ne!(need_text(fld), "?", "{}", fld.path);
        }
    }

    #[test]
    fn a_near_miss_at_the_top_is_named_with_its_field() {
        let text = r#"{"involve_scene": 3, "desgin_check": true, "acknowleged": [],
            "mesh_deflecton": 1e-5, "design_check": false, "notes": "mine", "x": 1,
            "tendon": null, "_comment": "kept", "check_design": true, "Deflection-Mesh": 1,
            "joints_tendons": []}"#;
        assert_eq!(
            near_misses(text),
            vec![
                ("desgin_check".to_string(), "design_check"),
                ("acknowleged".to_string(), "acknowledged"),
                ("mesh_deflecton".to_string(), "mesh_deflection"),
                ("check_design".to_string(), "design_check"),
                ("Deflection-Mesh".to_string(), "mesh_deflection"),
            ]
        );
        // a field of one word, or words that are not the field's, are not
        assert!(same_words("check_design", "design_check"));
        assert!(!same_words("design", "design"));
        assert!(!same_words("check_design_x", "design_check"));
        assert_eq!(edits("desgin_check", "design_check"), 1);
        assert_eq!(edits("abc", ""), 3);
        assert!(near_misses("[1, 2]").is_empty());
        assert!(near_misses("not json").is_empty());
        // every committed scene: no near miss (a note would be printed for it)
        for p in committed_scenes() {
            let t = std::fs::read_to_string(&p).unwrap();
            assert!(
                near_misses(&t).is_empty(),
                "{}: {:?}",
                p.display(),
                near_misses(&t)
            );
        }
    }

    // ---- rung AK.8: the JSON Schema against the reader (crate::schema) ----

    /// Which objects [`find_where`] takes: an object's fields.
    type Pick<'p> = &'p dyn Fn(&[(String, Json)]) -> bool;

    /// The first object at `section` (a pattern) in `doc` that `pick` takes.
    fn find_where<'a>(doc: &'a mut Json, section: &str, pick: Pick) -> Option<&'a mut Json> {
        fn walk<'a>(v: &'a mut Json, parts: &[&str], pick: Pick) -> Option<&'a mut Json> {
            match parts.split_first() {
                None => match v {
                    Json::Object(kv) if pick(kv) => Some(v),
                    _ => None,
                },
                Some((first, rest)) => {
                    let (name, items) = match first.strip_suffix("[]") {
                        Some(n) => (n, true),
                        None => (*first, false),
                    };
                    let Json::Object(kv) = v else { return None };
                    let child = kv.iter_mut().find(|(k, _)| k == name).map(|(_, c)| c)?;
                    if items {
                        let Json::Array(a) = child else { return None };
                        a.iter_mut().find_map(|x| walk(x, rest, pick))
                    } else {
                        walk(child, rest, pick)
                    }
                }
            }
        }
        let parts: Vec<&str> = if section.is_empty() {
            Vec::new()
        } else {
            section.split('.').collect()
        };
        walk(doc, &parts, pick)
    }

    /// The schema's verdict and the reader's on `doc`: (schema refuses,
    /// reader refuses, the reader's refusal).
    fn verdicts(schema: &Json, doc: &Json) -> (bool, bool, String) {
        let s = crate::schema::validate(schema, doc).is_err();
        match read(doc) {
            Ok(_) => (s, false, String::new()),
            Err(e) => (s, true, e.to_string()),
        }
    }

    /// The value past `l` on the side where it bounds the schema's range
    /// `r` (its top, else its bottom), whole for an integer field; `None`
    /// where `l` is inside another limit of the same number on both sides.
    #[allow(
        clippy::float_cmp,
        reason = "the range's ends are the limits' own constants, copied"
    )]
    fn past(l: &Limit, norm: bool, r: crate::schema::Range, int: bool) -> Option<Json> {
        let (lo, open_lo, hi) = if norm {
            (-l.hi, false, l.hi)
        } else {
            (l.lo, l.open_lo, l.hi)
        };
        let x = if hi == r.hi {
            if int { hi + 1.0 } else { hi * 2.0 + 1.0 }
        } else if lo == r.lo && open_lo == r.open_lo {
            if open_lo { lo } else { lo - lo.abs().max(1.0) }
        } else {
            return None;
        };
        #[expect(
            clippy::cast_possible_truncation,
            reason = "an integer field's bound, at most 1e9, plus one"
        )]
        Some(if int {
            Json::Int(x as i64)
        } else {
            Json::Float(x)
        })
    }

    /// `orig` (a field's value in the every-field scene) with `x` where
    /// `route` puts a limit's number: the number itself, a vector's first
    /// component, a list's first item, a table's last row's column (its last
    /// number for the field's own limits), an inertia's first diagonal or
    /// product.  `None` where the value has no such place (a table field
    /// given as a plain number).
    fn place(orig: &Json, route: &crate::schema::Route, x: &Json, n: usize) -> Option<Json> {
        use crate::schema::Route;
        let mut v = orig.clone();
        match (route, &mut v) {
            (Route::Own, Json::Int(_) | Json::Float(_) | Json::Null) => return Some(x.clone()),
            (Route::Own, Json::Array(items)) => match items.last_mut() {
                Some(Json::Array(row)) => *row.last_mut()? = x.clone(),
                Some(_) => items[0] = x.clone(),
                None => return None,
            },
            (Route::Column(i), Json::Array(items)) => {
                let Some(Json::Array(row)) = items.last_mut() else {
                    return None;
                };
                *row.get_mut(*i)? = x.clone();
            }
            (Route::Diagonal | Route::Products, Json::Array(items)) => {
                let off = usize::from(*route == Route::Products);
                match items.first_mut() {
                    Some(Json::Array(row)) => *row.get_mut(off)? = x.clone(),
                    Some(_) => *items.get_mut(off)? = x.clone(),
                    None => return None,
                }
            }
            (Route::Count, Json::Array(items)) => {
                let last = items.last()?.clone();
                items.resize(n, last);
            }
            (Route::Switch, _) => return Some(Json::Int(2)),
            _ => return None,
        }
        Some(v)
    }

    /// Each limit's out-of-range value is refused by both the schema and
    /// the reader (the pass line of rung AK.8): every (field, limit) the
    /// schema holds is probed just past the limit where it bounds the
    /// field's range, at the place its route says, in the every-field scene;
    /// every limit of `LIMITS` the schema holds is probed at least once, and
    /// the relational ones (`schema::RELATIONAL`) are the reader's alone.
    #[test]
    fn each_limit_out_of_range_is_refused_by_the_schema_and_the_reader() {
        use crate::schema::{self, NORMS, Route};
        let sch = schema::schema().unwrap();
        let base = every_field();
        assert_eq!(schema::validate(&sch, &base), Ok(()));
        let mut held: BTreeSet<&str> = BTreeSet::new();
        let (mut probes, mut by_words, mut inside) = (0, 0, Vec::new());
        for fld in FIELDS {
            let (section, key) = (section_of(fld.path), name_of(fld.path));
            let orig = find_slot(&mut base.clone(), section, key).clone();
            let routes = schema::routes(fld).unwrap();
            let int = fld.ty.starts_with("integer");
            for (name, route) in &routes {
                if *route == Route::Relational {
                    continue;
                }
                let l = limit(name).unwrap();
                let together: Vec<&str> = routes
                    .iter()
                    .filter(|(_, r)| r == route)
                    .map(|(n, _)| *n)
                    .collect();
                let (x, n) = match route {
                    Route::Count => {
                        let r = schema::range_named(&together).unwrap();
                        #[expect(
                            clippy::cast_possible_truncation,
                            clippy::cast_sign_loss,
                            reason = "a count's bound, at most 1024, plus one"
                        )]
                        let n = r.hi as usize + 1;
                        (Json::Null, n)
                    }
                    Route::Switch => (Json::Int(2), 0),
                    _ => {
                        let r = schema::range_named(&together).unwrap();
                        let Some(x) = past(l, NORMS.contains(name), r, int) else {
                            inside.push(format!("{} {name}", fld.path));
                            continue;
                        };
                        (x, 0)
                    }
                };
                let Some(probe) = place(&orig, route, &x, n) else {
                    inside.push(format!(
                        "{} {name} (no place in {})",
                        fld.path,
                        orig.brief()
                    ));
                    continue;
                };
                let mut doc = base.clone();
                *find_slot(&mut doc, section, key) = probe.clone();
                let (by_schema, by_reader, why) = verdicts(&sch, &doc);
                assert!(
                    by_schema && by_reader,
                    "{} {name} ({route:?}) at {}: the schema refuses it {by_schema}, the reader \
                     {by_reader} ({why})",
                    fld.path,
                    probe.brief()
                );
                probes += 1;
                if why.contains(&l.expected()) {
                    by_words += 1;
                }
                held.insert(name);
            }
        }
        for (n, _) in LIMITS.iter().filter(|(n, _)| named(n)) {
            let relational = schema::RELATIONAL.iter().any(|(_, l, _)| l == n);
            assert!(
                held.contains(n) || relational,
                "{n}: no probe of it refused by both"
            );
        }
        println!(
            "{probes} probes, each refused by both ({by_words} by the reader in the limit's own \
             words), {} limits held of {}; not probed (inside another limit of the same number, \
             or no place): {inside:?}",
            held.len(),
            LIMITS.len()
        );
    }

    /// The forms a field is set to beside its numbers in
    /// `the_schema_refuses_no_value_the_reader_takes` (attempt 2 of rung
    /// AK.8, after its verifier found the reader taking null, `0` and `1`
    /// where attempt 1's schema refused them): null, each boolean, small
    /// numbers, the empty string and another, an empty list, a vector, a
    /// one-item list and an empty object.
    fn other_forms() -> Vec<Json> {
        let mut forms = vec![
            Json::Null,
            Json::Bool(true),
            Json::Bool(false),
            Json::Int(0),
            Json::Int(1),
            Json::Int(-1),
            Json::Int(2),
            Json::Float(0.5),
            Json::Float(0.0),
            Json::Str(String::new()),
            Json::Str("x".into()),
            Json::Array(Vec::new()),
            Json::Object(Vec::new()),
        ];
        forms.push(Json::Array(vec![Json::Float(0.5); 3]));
        forms.push(Json::Array(vec![Json::Float(0.5)]));
        forms
    }

    /// The probes of `each_bound_is_the_validators` (every number of a
    /// field, or its last, at +-1e30 and 0) and [`other_forms`]: whatever
    /// the schema refuses the reader refuses - the schema is never stricter
    /// than the reader.
    #[test]
    fn the_schema_refuses_no_value_the_reader_takes() {
        let sch = crate::schema::schema().unwrap();
        let base = every_field();
        let (mut refused, mut stricter) = (0, Vec::new());
        for fld in FIELDS {
            let (section, key) = (section_of(fld.path), name_of(fld.path));
            let orig = find_slot(&mut base.clone(), section, key).clone();
            let probes = [
                (1e30, 1_000_000_000_000i64),
                (-1e30, -1_000_000_000_000),
                (0.0, 0),
            ]
            .into_iter()
            .flat_map(|(x, i)| [every_number(&orig, x, i), last_number(&orig, x, i)])
            .chain(other_forms());
            for probe in probes {
                let mut doc = base.clone();
                *find_slot(&mut doc, section, key) = probe.clone();
                let (by_schema, by_reader, _) = verdicts(&sch, &doc);
                if by_schema && !by_reader {
                    stricter.push(format!(
                        "{} = {}: {:?}",
                        fld.path,
                        probe.brief(),
                        crate::schema::validate(&sch, &doc)
                    ));
                }
                refused += usize::from(by_schema);
            }
        }
        assert!(
            stricter.is_empty(),
            "the schema refuses what the reader takes:\n{}",
            stricter.join("\n")
        );
        println!("{refused} probes the schema refused, each the reader too");
    }

    /// Each required field's removal is refused by both the schema and the
    /// reader (the pass line of rung AK.8): a field required everywhere from
    /// the first object that has it; one a discriminator's value requires
    /// (`schema::KINDED`) from the first object of that value, each value
    /// found in the every-field scene; one another field needs
    /// (`schema::DEPENDENT`) from the first object that gives that field.
    /// Every field a kind requires (`Need::OnKind`) is listed under it.
    #[test]
    fn each_required_field_removed_is_refused_by_the_schema_and_the_reader() {
        use crate::schema::{self, DEPENDENT, KINDED};
        let sch = schema::schema().unwrap();
        let base = every_field();
        let kinded = |path: &str| {
            let (section, key) = (section_of(path), name_of(path));
            KINDED.iter().any(|(p, _, kinds)| {
                kinds.iter().any(|(_, fs)| {
                    fs.iter().any(|f| {
                        // `twist.radius` under `cords[].nodes[]`
                        let full = format!("{p}.{f}");
                        full == path || (*p == section && *f == key)
                    })
                })
            }) || DEPENDENT
                .iter()
                .any(|(p, _, needs)| *p == section && needs.contains(&key))
        };
        let mut removals = Vec::new();
        for fld in FIELDS {
            if let Need::OnKind(_) = fld.need {
                assert!(
                    kinded(fld.path),
                    "{}: required on a kind KINDED does not list",
                    fld.path
                );
            }
            let req = match fld.need {
                Need::Required => true,
                Need::Table => need_text(fld) == "required",
                _ => false,
            };
            if !req || kinded(fld.path) {
                continue;
            }
            let (section, key) = (section_of(fld.path), name_of(fld.path));
            let mut doc = base.clone();
            let Some(Json::Object(kv)) = find_mut(&mut doc, section, key) else {
                panic!("{}: not in the every-field scene", fld.path)
            };
            kv.retain(|(k, _)| k != key);
            removals.push((fld.path.to_string(), doc));
        }
        for (section, disc, kinds) in KINDED {
            for (kind, fields) in *kinds {
                for f in *fields {
                    let mut doc = base.clone();
                    let Some(Json::Object(kv)) = find_where(&mut doc, section, &|kv| {
                        kv.iter()
                            .any(|(k, v)| k == disc && v.as_str() == Some(kind))
                            && f.split_once('.')
                                .is_none_or(|(o, _)| kv.iter().any(|(k, _)| k == o))
                    }) else {
                        panic!("{section}: no {disc} {kind:?} in the every-field scene (for {f})")
                    };
                    match f.split_once('.') {
                        None => kv.retain(|(k, _)| k != f),
                        Some((o, n)) => {
                            if let Some((_, Json::Object(inner))) =
                                kv.iter_mut().find(|(k, _)| k == o)
                            {
                                inner.retain(|(k, _)| k != n);
                            }
                        }
                    }
                    removals.push((format!("{section}.{f} on {disc} {kind}"), doc));
                }
            }
        }
        for (section, given, needs) in DEPENDENT {
            for n in *needs {
                let mut doc = base.clone();
                let Some(Json::Object(kv)) =
                    find_where(&mut doc, section, &|kv| kv.iter().any(|(k, _)| k == given))
                else {
                    panic!("{section}: none gives {given}")
                };
                kv.retain(|(k, _)| k != n);
                removals.push((format!("{section}.{n} beside {given}"), doc));
            }
        }
        for (what, doc) in &removals {
            let (by_schema, by_reader, why) = verdicts(&sch, doc);
            assert!(
                by_schema && by_reader,
                "{what} removed: the schema refuses it {by_schema}, the reader {by_reader} ({why}); \
                 the schema: {:?}",
                crate::schema::validate(&sch, doc)
            );
        }
        println!("{} removals, each refused by both", removals.len());
    }

    /// The tables of the forms the schema takes beyond a field's type
    /// (attempt 2 of rung AK.8) are the reader's: each `TRUTH_READ` switch
    /// takes every probe form of `other_forms`, and each boolean field not
    /// listed refuses a string; each `LEFT_OUT_AS` value is taken at its
    /// field, in the every-field scene or, where that scene's other fields
    /// need it given (a stop naming a guide), in a docs example.  (Rung
    /// AN.7: the version has no alias; `true`, which versions 1 to 18 read
    /// as 1, is refused as an earlier version is.)
    #[test]
    fn the_schemas_extra_forms_are_the_readers() {
        use crate::schema::{LEFT_OUT_AS, TRUTH_READ};
        let base = every_field();
        let examples: Vec<Json> = {
            let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/examples");
            let mut names: Vec<_> = std::fs::read_dir(&dir)
                .unwrap()
                .flatten()
                .map(|e| e.path().join("scene.json"))
                .filter(|p| p.is_file())
                .collect();
            names.sort();
            names
                .iter()
                .map(|p| loads(&std::fs::read_to_string(p).unwrap()).unwrap())
                .collect()
        };
        assert!(!examples.is_empty(), "no docs example");
        // taken at the field's first place in some context
        let taken = |path: &str, v: &Json| {
            let (section, key) = (section_of(path), name_of(path));
            std::iter::once(&base).chain(&examples).any(|d| {
                let mut doc = d.clone();
                let Some(slot) = find_mut(&mut doc, section, key) else {
                    return false;
                };
                slot.set(key, v.clone());
                read(&doc).is_ok()
            })
        };
        for path in TRUTH_READ {
            let fld = FIELDS.iter().find(|f| f.path == *path).unwrap();
            assert_eq!(fld.ty, "boolean", "{path}: a switch");
            for v in other_forms() {
                assert!(taken(path, &v), "{path} = {}: refused", v.brief());
            }
        }
        for fld in FIELDS.iter().filter(|f| f.ty == "boolean") {
            if !TRUTH_READ.contains(&fld.path) {
                assert!(
                    !taken(fld.path, &Json::Str("x".into())),
                    "{}: read by its truth, and TRUTH_READ does not list it",
                    fld.path
                );
            }
        }
        let mut n = 0;
        for (path, values) in LEFT_OUT_AS {
            assert!(
                FIELDS.iter().any(|f| f.path == *path),
                "{path}: no such field"
            );
            for t in *values {
                let v = loads(t).unwrap();
                assert!(taken(path, &v), "{path} = {t}: refused");
                n += 1;
            }
        }
        assert!(
            !taken("involve_scene", &Json::Bool(true)),
            "version true: taken"
        );
        println!(
            "{} switches read by their truth, {n} values read as left out on {} fields, each \
             the reader's",
            TRUTH_READ.len(),
            LEFT_OUT_AS.len()
        );
    }

    /// A field the reader keeps as read (`schema::kept_as_read`) takes a
    /// value of any type, so its schema asserts none.
    #[test]
    fn a_field_kept_as_read_takes_any_value() {
        let base = every_field();
        let mut n = 0;
        for fld in FIELDS.iter().filter(|f| crate::schema::kept_as_read(f)) {
            let (section, key) = (section_of(fld.path), name_of(fld.path));
            for v in [
                Json::Str("anything".into()),
                Json::Int(5),
                Json::Object(vec![("a".into(), Json::Null)]),
            ] {
                let mut doc = base.clone();
                *find_slot(&mut doc, section, key) = v.clone();
                read(&doc).unwrap_or_else(|e| panic!("{} = {}: {e}", fld.path, v.brief()));
            }
            n += 1;
        }
        assert!(n > 0, "no field is kept as read");
    }

    /// The objects the schema closes (`additionalProperties: false`,
    /// `schema::CLOSED`) are those whose unknown field the reader refuses:
    /// an unknown field added to the first object of each section of the
    /// every-field scene is refused by both or by neither.
    #[test]
    fn the_closed_objects_are_the_readers() {
        let sch = crate::schema::schema().unwrap();
        let base = every_field();
        let mut wrong = Vec::new();
        for (section, _, _) in SECTIONS {
            let mut doc = base.clone();
            let Some(Json::Object(kv)) = find_where(&mut doc, section, &|_| true) else {
                panic!("{section}: no object in the every-field scene")
            };
            kv.push(("zz_not_a_field".into(), Json::Int(1)));
            let (by_schema, by_reader, why) = verdicts(&sch, &doc);
            let closed = crate::schema::CLOSED.contains(section);
            if by_reader != closed || by_schema != closed {
                wrong.push(format!(
                    "{section:?}: CLOSED says {closed}, the reader refuses an unknown field \
                     {by_reader} ({why}), the schema {by_schema}"
                ));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    // ---- rung AK.9: every refusal names its field and an adjustment ----

    /// A refusal as the pass line of rung AK.9 holds it: a field path, an
    /// adjustment, and the message the `path: expected X; found Y` prefix
    /// with `; adjust: ...` appended (the owner's Q8).  `Err` says what is
    /// wrong with it.
    fn adjusted(e: &crate::SceneError) -> Result<(), String> {
        let prefix = format!("{}: expected {}; found {}", e.field, e.expected, e.found);
        if e.field.is_empty() {
            return Err(format!("no field path: {e}"));
        }
        if e.adjust.trim().is_empty() {
            return Err(format!("no adjustment: {e}"));
        }
        if e.to_string() != format!("{prefix}; adjust: {}", e.adjust) {
            return Err(format!("not the prefix and its adjustment: {e}"));
        }
        Ok(())
    }

    /// Rung AK.9's pass line: each limit, type and missing-field refusal
    /// the every-field scene's mutations reach (a field's numbers at
    /// +-1e30, every number or the last, as `each_bound_is_the_validators`
    /// probes them; [`other_forms`] in its place; the field left out; an
    /// unknown field in each section) names its field's path and carries
    /// an adjustment.  A refusal by a bound carries the bound's own
    /// ([`Limit::adjustment`] of the value found, or of its size for a
    /// signed ratio), and a field left out the words that name it.
    #[test]
    fn every_refusal_names_its_field_and_an_adjustment() {
        let base = every_field();
        let mut wrong = Vec::new();
        let (mut limits, mut rules, mut types, mut missing, mut unknown) = (0, 0, 0, 0, 0);
        for fld in FIELDS {
            let (section, key) = (section_of(fld.path), name_of(fld.path));
            let orig = find_slot(&mut base.clone(), section, key).clone();
            // the bounds: every number of the value, or its last, past both ends
            let bounds = [(1e30, 1_000_000_000_000i64), (-1e30, -1_000_000_000_000)]
                .into_iter()
                .flat_map(|(x, i)| [every_number(&orig, x, i), last_number(&orig, x, i)]);
            for (probe, is_bound) in bounds
                .map(|p| (p, true))
                .chain(other_forms().into_iter().map(|p| (p, false)))
            {
                let mut doc = base.clone();
                *find_slot(&mut doc, section, key) = probe.clone();
                let Err(e) = read(&doc) else { continue };
                if let Err(w) = adjusted(&e) {
                    wrong.push(format!("{} = {}: {w}", fld.path, probe.brief()));
                    continue;
                }
                let bound = LIMITS.iter().find(|(_, l)| e.expected == l.expected());
                match (bound, e.found.parse::<f64>()) {
                    (Some((name, l)), Ok(x)) => {
                        limits += 1;
                        let own = l.adjustment(x);
                        let size = l.adjustment(x.abs());
                        if e.adjust != own && !e.adjust.starts_with(&size) {
                            wrong.push(format!(
                                "{} = {}: refused by {name}, adjusted {:?}, not {own:?}",
                                fld.path,
                                probe.brief(),
                                e.adjust
                            ));
                        }
                    }
                    _ if is_bound => rules += 1,
                    _ => types += 1,
                }
            }
            // the field left out
            let mut doc = base.clone();
            if let Some(Json::Object(kv)) = find_mut(&mut doc, section, key) {
                kv.retain(|(k, _)| k != key);
                if let Err(e) = read(&doc) {
                    missing += 1;
                    if let Err(w) = adjusted(&e) {
                        wrong.push(format!("{} left out: {w}", fld.path));
                    } else if e.found.starts_with("nothing") && !e.adjust.contains('`') {
                        wrong.push(format!(
                            "{} left out: the adjustment names no field: {e}",
                            fld.path
                        ));
                    }
                }
            }
        }
        // a field the format does not have, in each section
        for (section, _, _) in SECTIONS {
            let mut doc = base.clone();
            let Some(Json::Object(kv)) = find_where(&mut doc, section, &|_| true) else {
                continue;
            };
            kv.push(("zz_not_a_field".into(), Json::Int(1)));
            if let Err(e) = read(&doc) {
                unknown += 1;
                if let Err(w) = adjusted(&e) {
                    wrong.push(format!("{section}.zz_not_a_field: {w}"));
                }
            }
        }
        println!(
            "{limits} refusals by a bound, {rules} of a bound's probe by another rule, {types} by \
             a type or form, {missing} of a field left out, {unknown} of an unknown field: each \
             names its field and an adjustment"
        );
        assert!(
            limits > 0 && types > 0 && missing > 0 && unknown > 0,
            "the probes reach too little"
        );
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
