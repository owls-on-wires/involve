//! The scene format's reference (rung V.9): every field a scene file may
//! hold, its type, whether it is required or what it defaults to, the
//! bound Involve's input rules hold it to, and what it means - and
//! [`reference()`], which writes `docs/scene-format.md` from them.
//!
//! The defaults of the dataclass sections (`bodies[]`, `cables[]`,
//! `drives[]`, `scenario`, `solver`) are not restated here: they are read
//! from the reader's own tables (`normalize`'s `BODY`, `CABLE`, ...), the
//! ones a scene is filled from.  The bounds are [`crate::validate`]'s
//! [`Limit`]s, named by their [`LIMITS`] names, with their words and
//! reasons.  The structure rules are [`crate::validate::RULES`].
//!
//! Nothing here can go stale silently.  The tests below hold the table to
//! the code: every field the reader looks up while reading
//! `tests/fixtures/format/every_field.json` and every scene committed in the
//! repository is in the table, and every field of the table is looked up;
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
    /// (`tendons.cables[].nodes[].radius`), as an error's path names it
    /// with the indices taken out.
    pub path: &'static str,
    /// Its JSON type, in words (`number (m)`, `[x, y, z] (m)`, `string`).
    pub ty: &'static str,
    /// Required, or its default.
    pub need: Need,
    /// The bounds the input rules hold it to: names in [`LIMITS`] (a table
    /// whose columns have different bounds names each).
    pub limits: &'static [&'static str],
    /// What it is and what reads it.  "(particle solver)" marks a field
    /// v1's tendon mode reads but does not use (the particle solver is
    /// not in v1); it is checked and kept, so a scene that has it loads.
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
         `com`, `inertia`, guides and every tendon node's point and axis are in that body's own \
         frame.  A joint's `axis` (a universal's `axis_a` and `axis_b`), a ball's or a \
         universal's `point`, `gravity` and a load's force are in the world.  A field the \
         format does not have is refused in the dataclass sections and in `tendons`, and kept \
         (unread) elsewhere; `involve check` and `involve run` print a note for a top-level \
         one within two edits of a field the document has (`desgin_check`: did you mean \
         `design_check`?) or of its words in another order (`check_design`), and run the \
         scene as written.",
    ),
    (
        "acknowledged[]",
        "acknowledged[]: design findings accepted",
        "Each entry turns the design check's findings it matches into notes that never refuse \
         (`involve check`; README, \"The design check\").",
    ),
    (
        "bodies[]",
        "bodies[]: the parts",
        "Each rigid part: its joint (`kind`), its pose, its mass and its mesh.  A `fixed` body \
         never moves; `slide` translates along `axis`; `hinge` turns about `axis` through its \
         `position`; `driven` is a hinge whose angle a drive prescribes; `screw` (rung X.2, \
         1.14.0) travels along `axis` and turns about it through its `position` as it \
         travels, a turn a `pitch`, its coordinate the travel (m) and its `hand` the turn's \
         sign; `free` (six degrees of freedom) is the particle solver's, and the tendon \
         mode's on the world (no `parent`) since rung AC.2 (1.19.0).  A scene with a screw is \
         written as version 10.  The tendon mode runs it since rung X.3, its thread's friction \
         its `tendons.joints[]` entry (`model.md`, \"Friction at a joint\").  Rung AC.2 (1.19.0) \
         reads the joints of more than one coordinate, the tendon mode's only: `ball` turns \
         every way about its `point` (three coordinates, its turn's rotation vector), \
         `cylindrical` turns about its `axis` through its `position` and slides along it (two, \
         `turn` and `travel`), `universal` turns about `axis_a` and about `axis_b`, across it \
         and carried by the first turn, through its `point` (two, `a` and `b`); each of them, \
         and a free body in the tendon mode, gives its `mass` and `inertia`.  A scene with one \
         is written as version 15, and the tendon mode runs it since 1.19.0 (`model.md`, \
         \"Bodies and their joints\"; the close, rung AC.11, reworded this sentence, which until \
         then said the step refused it).",
    ),
    (
        "bodies[].shape",
        "bodies[].shape: the solid drawn without a mesh",
        "How the viewer draws a body that has no mesh (rung AH.8, 1.23.0): a `box` with its \
         three sides, or a `cylinder` with its radius and its length along its axis (the \
         shape's own z), in the body's frame, centred on the body's origin or placed by its \
         `offset`.  Sizes are full lengths, as URDF's and SDF's are (not half sizes).  A \
         `sphere` is a later addition.  No solver or output reads it: the body's mass and \
         inertia stay the numbers the scene gives, never derived from it, and the design check \
         only compares them (a WARN where a given inertia's diagonal is more than \
         `SHAPE_INERTIA_FACTOR` times off the solid's of that mass, `model.md`, \"The design \
         check\").  Refused by name: an unknown `type`, a missing side, a field of the other \
         type, a field the shape does not have, null inside it.  A scene with one is written \
         as version {DISPLAY_SCENE_VERSION}.",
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
        "cables[]",
        "cables[]: the particle solver's cables",
        "Cords as chains of particles, for the particle solver, which is not in v1: the tendon \
         mode does not run them (its cords are `tendons.cables[]`).  They are read and checked \
         so that a scene that has them loads.",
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
        "scenario",
        "scenario: what happens",
        "How long the run is, how often it records a frame, gravity, loads, the stops and \
         the contacts.",
    ),
    (
        "scenario.loads[]",
        "scenario.loads[]: external forces",
        "A force on a body, from a table of times.",
    ),
    (
        "scenario.stops[]",
        "scenario.stops[]: faces that meet",
        "Two face guides (on two bodies) that stop a joint when they meet.",
    ),
    (
        "scenario.contacts[]",
        "scenario.contacts[]: patches that touch",
        "Two guides on two bodies that touch (rung Y.2, 1.15.0): a latch's hook on its \
         catch, a detent's nose on its notch, a pin in its slot.  The contact is one-sided, a \
         normal force that pushes and never pulls and is zero while the gap is open, with \
         Coulomb friction in the plane where they touch; it takes no energy back.  The two \
         guides' kinds make one of four pairs: a point on a face (`guide_a` a `face`, its \
         `point`), a cylinder on a face, a cylinder in a bore (a full turn, parallel to the \
         cylinder, the clearance their radii's difference), an edge on a face (a torus, or a \
         straight fillet).  A scene with one is written as version 11.  The tendon mode \
         refuses a contact by name until the step has its rows.",
    ),
    (
        "solver",
        "solver: the solver's settings",
        "`mode` chooses the solver: `tendon` is v1's (and the one a scene with a `tendons` \
         section must say); the other fields are the particle solver's, read and kept.",
    ),
    (
        "tendons",
        "tendons: the tendon mode's cords, joints and step",
        "The section v1 runs (scene version 3).  Each cord is a route of nodes fixed to bodies; \
         nothing in a route says how far anything moves.",
    ),
    (
        "tendons.cables[]",
        "tendons.cables[]: the cords",
        "One cord: its stiffness, its size, its friction material, how it is laid, and its \
         route of nodes from first to last.  A `closed` cord (rung AB.2, 1.18.0) is a belt: \
         its last node joins its first, so it has no ends and every node is a `via` or a \
         `wrap`, its segments one for each node, the last from the last node back to the \
         first.  It is laid at a `pretension` or a `slack` over the closed route, one of the \
         two given (`\"slack\": 0` lays it at its route's length), and is refused by name \
         with an `end` or a `drum`, with fewer than two nodes, with a `twist`, a `runner` or \
         a `bears_on`, or named by another cord's `bears_on`.  A wrap's `teeth` makes it a \
         timing belt's pulley.  A scene with either field is written as version 14.  The \
         tendon mode steps both (rung AB.4): a toothed wrap's node holds, the others slip \
         at the capstan bound as a via's.",
    ),
    (
        "tendons.cables[].nodes[]",
        "tendons.cables[].nodes[]: a cord's route",
        "An `end` (a knot or ball fixed to its body) or a `drum` at each end of the route; \
         `via` (a hole or fairlead the cord slides through, with friction), `wrap` (round a \
         cylinder or a rounded edge, with capstan friction) and `runner` between.  Every point \
         and axis is in the node's body's frame.  A drum pays the cord out along a pitched \
         winding: `radius` x angle, advancing `pitch` a turn.  A `runner` (rung K.2, 1.10.0) \
         is a point of a twisted sleeve that slides along a `cylinder` guide of its body, with \
         friction against it: its `guide` names the guide, its `point` is where it is laid, \
         projected onto the guide's axis.  It stands between two twisted segments, or between \
         a twisted segment and an `end`, and is refused by name anywhere else, as is a guide \
         that is missing, not a `cylinder` or on another body.  A scene with one is written as \
         version 7.  The tendon mode refuses a runner until its law is in the solver (rung \
         K.3).",
    ),
    (
        "tendons.cables[].nodes[].bears_on[]",
        "tendons.cables[].nodes[].bears_on[]: what a runner's pressure bears on",
        "A runner's pressure on its core bears on these nodes of other cords (rung K.2, \
         1.10.0): each a `via` or a `wrap` on the runner's body, named by its cord and its \
         index in that cord's route, whose friction gains the pressure as added normal force.  \
         A cord that is missing, a node past its route, the runner's own cord, a node on \
         another body, a node that is not a `via` or a `wrap` and a node named twice are each \
         refused by name.  A scene with one is written as version 7; the tendon mode refuses \
         it until its law is in the solver (rung K.3).",
    ),
    (
        "tendons.cables[].nodes[].twist",
        "tendons.cables[].nodes[].twist: a twisted segment",
        "The segment from this node to the next runs as a helix on a cylinder, twisted by the \
         turns laid and by the relative rotation of the two nodes' bodies about its axis: a \
         fabric sleeve twisted round what it covers, or a twisted string pair (rung J.1, \
         1.9.0).  The cylinder's `axis`, `point` and `radius` have the meaning, the names and \
         the bounds a `cylinder` guide gives them (`bodies[].guides[]`), in the node's body's \
         frame; the node's own `point` stays where the fibre is tied.  A twist stands on a \
         segment whose two nodes are each an `end` or a `runner`: with no runner, the first \
         node of a route of two `end` nodes.  It is refused by name anywhere else (a `via`, a \
         `wrap`, a `drum`, the route's last node, a segment to one of those).  On a `runner` \
         (rung K.2) the cylinder is the runner's guide's: its `radius`, `axis` and `point` \
         are not given, and are refused by name if they are.  A scene with one is written as \
         version 6 (7 with a runner or a `bears_on`).  The tendon mode runs it since rung J.3.",
    ),
    (
        "tendons.cables[].nodes[].twist.bears_on[]",
        "tendons.cables[].nodes[].twist.bears_on[]: what a sleeve's pressure bears on",
        "A twisted segment's pressure on its core bears on these nodes of other cords (rung \
         K.2, 1.10.0): each a `via` or a `wrap` on the body of the node that starts the \
         segment, named by its cord and its index in that cord's route, whose friction gains \
         the pressure as added normal force (the blade strings' vias inside a sleeve).  Its \
         refusals are a runner's `bears_on[]`'s.  A scene with one is written as version 7; the \
         tendon mode refuses it until its law is in the solver (rung K.3).",
    ),
    (
        "tendons.joints[]",
        "tendons.joints[]: joint friction and limits",
        "One entry for each body whose joint has friction, drag, a thrust bearing, a no-back \
         or a duty cap.  On a screw (rung X.2, 1.14.0) it is the thread's: its `mu` with the \
         thread's mean `radius` (refused without it) and an optional `flank_angle`, the \
         effective coefficient `mu / cos(flank_angle)`, and its `drag` in N along the travel.  \
         A hinge's entry may give its `pin_radius` (rung AA.2, 1.17.0), the radius its \
         friction acts at against the pin's radial load, and a hinge's or a slide's its `pin` \
         (below), what the design check holds the joint's load to.  A scene with either is \
         written as version 13.  The tendon mode refuses a `mu` beside a pin radius by name \
         (a joint in a chain, or a hinge on the world) until the step reads the joint's \
         reaction.  A ball's entry gives its `damping` (rung AC.4, 1.19.0): its turn's \
         viscous damping against its parent.  Since rung AC.6 the joints of more than one \
         coordinate have friction, a row on each coordinate, its normal force the joint's \
         reaction: a ball's `mu` with its `pin_radius` and a `drag`; a cylindrical's `mu` (its \
         travel's row, a slide's) with a `pin_radius` or a `radius` for its turn's (a \
         hinge's); a universal's `mu` with a `pin_radius` or a `radius`, and a `drag`, on each \
         axis.  The tendon mode refuses by name a ball's `radius`, a cylindrical's `drag`, a \
         `mu` without the radius it acts at, and any friction on a free body.",
    ),
    (
        "tendons.joints[].pin",
        "tendons.joints[].pin: the joint's pin",
        "The pin a hinge turns on or a slide rides on (rung AA.2, 1.17.0): its radius, its \
         material and the load it breaks at, as a cord's (`break_load` over `safety_factor` \
         is its limit).  A hinge's friction radius is its `radius` when the entry gives no \
         `pin_radius` (one pin: the two given unequal are refused).  Refused by name on a \
         body with no joint (`fixed` or `free`) and on a `screw`, and with a radius or a \
         `break_load` at or below 0 or a `safety_factor` below 1.",
    ),
    (
        "tendons.springs[]",
        "tendons.springs[]: linear springs",
        "A spring with a damper between a point of one body and a point of another, or of the \
         world (rung E.2, 1.6.0).  Its force along the line between them is k (L - L0) + c \
         dL/dt, positive stretched: it pulls when stretched and pushes when compressed.  A \
         scene with a spring is written as version 4 (rung E.3).  Its travel, `min_length` to \
         `max_length`, is judged, not enforced: the design check refuses a spring beyond it at \
         rest or along the stroke, and a run's `spring_travel` event says when it leaves it.  \
         Its sizes, `diameter`, `wire_diameter` and `turns` (rung F.3, 1.7.0), are optional \
         and read by no solver and no output: the stiffness stays `stiffness`, and the design \
         check judges them.  They describe a helical coil, the only spring the viewer draws: \
         a joint spring that is a flat spiral, a reed or a damper of stiffness 0 has no coil \
         to give and is drawn as a coil all the same, at the sizes given or the viewer's \
         (rung AM.15, GitHub #44).  A spring that names a `joint` (rung X.2, 1.14.0) is a joint \
         spring: no points, it acts on that body's own coordinate q (rad on a hinge, m on a \
         slide or a screw), its moment or force k (q - q0) + c dq/dt, positive wound past its \
         rest q0 toward +q (a torsion spring on a lid, a living hinge's web); it is laid at a \
         `preload` (q0 = -preload / k) or at a `rest` (q0), not both, and its travel is \
         `max_deflection`.  A scene with one is written as version 10.  The tendon mode \
         runs it since rung X.4 (`model.md`, \"Springs\").",
    ),
    (
        "tendons.couplings[]",
        "tendons.couplings[]: gears, racks and worms",
        "A ratio between two bodies' joint coordinates, as two gears, a rack and its pinion, a \
         worm and its wheel or a gear train's mesh holds it, with a loss and a dead band (rung \
         U.2, 1.12.0): `body_b`'s coordinate follows `body_a`'s at the ratio, within the \
         `backlash` either way of where they are laid.  No teeth are modelled: the teeth \
         decide the ratio, the efficiency and the backlash, and the scene says them.  The \
         ratio is given as a number (`ratio`, q_b per q_a) on two hinges or two slides, or \
         derived from the pitch radii: both on two hinges, the hinge's alone on a hinge and a \
         slide (a rack, its metres a radian; a `ratio` there is refused).  The two bodies \
         each have one joint coordinate (a `hinge`, a `driven` hinge or a `slide`), their \
         joints on one parent (a planetary train's moving carrier is refused), not both given \
         by a drive; couplings close no cycle over the bodies.  A scene with one is written as \
         version 8.  The tendon mode runs it (rungs U.3 and U.4): the ratio and the band as a \
         row of the step with its multiplier, the torque or force on `body_b`, and an \
         `efficiency` under 1 as a friction bounded by (1 / efficiency - 1) times the torque \
         the mesh passes, on `body_a`'s coordinate, or on `body_b`'s (the bound scaled by 1 / \
         |ratio|) where `body_a` is given by a drive, so a mesh under one half cannot be \
         driven back (a worm's self-locking); its loss is booked in the energy record's \
         `slide`.  A pose the pitch radii do not fit is refused by name.",
    ),
    (
        "tendons.pins[]",
        "tendons.pins[]: pins that close a loop",
        "A pin joining a point of one body to a point of another (rung W.2, 1.13.0): a \
         linkage's joint where its bodies' tree closes into a loop (a four-bar's coupler on its \
         rocker, a crank-slider's rod on its slider).  Each body keeps its own joint on its own \
         chain; the pin makes `body_a`'s `point_a` and `body_b`'s `point_b`, each in its own \
         body's frame, one point in the plane normal to `axis` (given in `body_a`'s frame), \
         about which the two turn freely.  Which joint of the loop is the pin is the maker's \
         choice.  Each body has a joint coordinate on its chain to the world (a `hinge`, a \
         `driven` hinge or a `slide`, itself or a parent), the two are not one body, the axis \
         is not zero, and the scene is drawn closed: the two points meet at the scene's pose \
         within PIN_GAP, the distance named when they do not (the reader never moves a body to \
         close a pin).  Pins and slots together are at most PINS a scene, and their names are \
         unique among both.  A scene with one is written as version 9.  The tendon mode closes \
         the loop by the pin's force (rung W.3): its two rows enter the step, their \
         multipliers the pin's reaction (`model.md`, \"Closed loops\").",
    ),
    (
        "tendons.slots[]",
        "tendons.slots[]: slots that close a loop",
        "A point of one body riding on a line of another (rung W.2, 1.13.0): a pin in a slot, a \
         slotted lever.  `body_a`'s `point_a` (in its frame) stays on the line through \
         `line_point` along `line_dir` (both in `body_b`'s frame), in the one direction normal \
         to the line and to `axis` (in `body_b`'s frame too).  Its bodies, its directions, its \
         name and the count are held as a pin's are, and the point lies on the line at the \
         scene's pose within PIN_GAP.  A scene with one is written as version 9.  The tendon \
         mode closes the loop by the slot's force (rung W.3): its one row enters the step, its \
         multiplier the slot's reaction (`model.md`, \"Closed loops\").",
    ),
    (
        "tendons.laws[]",
        "tendons.laws[]: laws between two joints",
        "A one-sided law between two bodies' joint coordinates, given as a table (rung Z.2, \
         1.16.0): `body_b`'s coordinate stays on one side of `f(q_a)`, `f` read from \
         `profile`, rows of (q_a, f) with `q_a` strictly increasing: a cam's lift against its \
         angle, a ratchet's pawl against its wheel, a detent's notch.  The follower may leave \
         its profile (the law opens) and land on it again; the force that holds it there is \
         never negative.  `sense` says which side: `\">=\"` (q_b >= f(q_a), a follower \
         pressed onto its cam) or `\"<=\"`; a two-sided law (a grooved cam) is two entries, \
         one of each.  Between rows the table is read straight (`interp` `\"linear\"`, the \
         default) or as the cubic spline through the rows (`\"spline\"`, smooth to its \
         second derivative, what a lift-off claim reads).  A `period` makes the table repeat \
         in `q_a` (a ratchet's tooth pitch): it is the table's span, its last row's `q_a` \
         less its first's, and the table closes, its last row's `f` its first's; a tooth's \
         face is written as rows of finite slope, not as a drop.  Each body has one joint \
         coordinate (a `hinge`, a `driven` hinge or a `slide`), the two are not one body and \
         not both given by a drive.  `point`, on `body_b` in its frame, is where the two \
         touch (a knife edge, a roller's centre, a pawl's tip), and friction acts there: a \
         `mu` is refused without one.  A scene with one is written as version 12.  The \
         tendon mode refuses a law by name until the step has its rows (rung Z.3).",
    ),
    (
        "tendons.forces[]",
        "tendons.forces[]: magnets, dampers and bumpers",
        "A force between a point of one body and a point of another, or of the world, given \
         by a law of their distance L and its rate (rung AD.2, 1.20.0), along the line \
         between them as a spring's is; `kind` says which.  A `magnet` pulls with `F0 (g0 / \
         (g0 + g))^2`, the gap g the distance between its two points (no axis, no dipole's \
         torque): `F0` is its pull with the points together and `g0` the gap at which the \
         pull has fallen to a quarter, so its holding force at a seat is the law at the \
         seat's gap; or by a `table` of [gap, force] rows read straight between rows, its \
         first gap 0, its gaps increasing, its forces never rising and never negative and \
         its last force 0 (the pull meets the zero beyond the table), not both.  A `damper` \
         resists at `damping` times dL/dt, no stiffness.  A `bumper` pushes only while \
         compressed, shorter than its free length L0, with `stiffness` (L0 - L) - `damping` \
         dL/dt, and never pulls (a push the damping would turn into a pull is held at 0); \
         it is laid at a `rest_length` L0 or at a `preload`, its push at the lay (L0 = L + \
         preload / k), not both.  A field of another kind is refused by name.  A scene with \
         one is written as version 16.  The tendon mode runs each (`model.md`, \
         \"Force laws\").",
    ),
    (
        "tendons.settings",
        "tendons.settings: the step",
        "The implicit step (backward Euler, a semi-smooth Newton) and the route checks.  Left \
         out, each is the tendon mode's own default.",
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
        "The format's version: 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17 or 18 (the scene crate's writer, \
         `Scene::to_json`, writes a scene with `tendons` as 3, one with a spring as 4, one \
         that gives a spring's size or a `color` as 5, one with a node's `twist` as 6, one \
         with a `runner` or a `bears_on` as 7, one with a coupling as 8, one with a pin or a \
         slot as 9, one with a screw or a joint spring as 10, one with a contact as 11, one \
         with a law as 12, one with a joint's `pin` or `pin_radius` as 13, one with a \
         cord's `closed` or a wrap's `teeth` as 14, one with a `ball`, `cylindrical` or \
         `universal` body, a body's `point`, `axis_a` or `axis_b`, a drive's `on` or a `free` \
         body beside `tendons` as 15, one with a force law (`tendons.forces`) as 16, one \
         that gives a display field (how a part is drawn: a coupling's `face_width`, a \
         stop's `depth` ...) as 17, one that gives the tendon settings' `strict` as 18; \
         `involve pack` and `involve run` keep the version the file states).  Every version reads the same way; later versions only \
         added optional fields.",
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
        "cables",
        "list of objects",
        D("[]"),
        &[],
        "The particle solver's cables (below).",
    ),
    f(
        "drives",
        "list of objects",
        D("[]"),
        &[],
        "The drives (below).",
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
        "The solver settings (below).",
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
    f(
        "tendons",
        "object or null",
        W("when solver.mode is \"tendon\""),
        &[],
        "The tendon mode's section (below).  v1 runs only the tendon mode: `involve run` \
         refuses a scene without it (the particle solver's scenes are read, not run).",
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
        "Its mass.  A moving body needs one: left out, the particle solver took `density` \
         times the mesh's volume, which the tendon mode does not (`involve check` and `involve \
         run` refuse a moving body, or a fixed one a parent carries, with a `density` and a mesh \
         and no mass, 65; a fixed body on the world needs none).",
    ),
    f(
        "bodies[].com",
        "[x, y, z] (m) or null",
        T,
        &["LENGTH"],
        "Its centre of mass in its own frame.  Left out, the mesh's (or its origin) in the \
         particle mode; the tendon mode (`involve run`) takes its origin.",
    ),
    f(
        "bodies[].inertia",
        "3x3 (or 9 numbers) (kg m^2) or null",
        T,
        &["INERTIA", "INERTIA_OFF"],
        "Its inertia about the centre of mass, in its own frame.  Left out, from the mesh and \
         the mass in the particle mode; the tendon mode (`involve run`) takes zero, so a body \
         turning on a hinge or a driven axis has only its mass off the axis to move, and one \
         left with none (its com on the axis) that no angle table holds is refused by \
         `involve check` and `involve run` alike.",
    ),
    f(
        "bodies[].density",
        "number (kg/m^3) or null",
        T,
        &["DENSITY"],
        "(particle solver) Its density, for the mass when `mass` is not given; the tendon \
         mode refuses it in place of a mass a body needs, and reads none beside one or on a \
         fixed body on the world.",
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
         on a screw, refused on any other kind.  Written only when given; a scene with one is \
         written as version 10.",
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
         turns about.  Required on those kinds, refused on any other.  Written \
         only when given; a scene with one is written as version 15.",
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
        "bodies[].samples",
        "number (m) or null",
        T,
        &["SPACING"],
        "(particle solver) The spacing of its surface samples.",
    ),
    f(
        "bodies[].grooves",
        "list",
        T,
        &[],
        "(particle solver) The `cable_off_groove` monitor's grooves; kept as read.",
    ),
    f(
        "bodies[].sample_subset",
        "any",
        T,
        &[],
        "(particle solver) Kept as read.",
    ),
    f(
        "bodies[].sample_margin",
        "number (m) or null",
        T,
        &["SMALL_LENGTH"],
        "(particle solver) The samples' margin.",
    ),
    f(
        "bodies[].play",
        "number (m)",
        T,
        &["SMALL_LENGTH"],
        "(particle solver) A slide's lateral play.",
    ),
    f(
        "bodies[].joint_point",
        "[x, y, z] (m) or null",
        T,
        &["LENGTH"],
        "(particle solver) A slide's joint line point, world frame.",
    ),
    f(
        "bodies[].tilt",
        "any",
        T,
        &[],
        "(particle solver) The `body_tilt` monitor's limit; kept as read.",
    ),
    f(
        "bodies[].wrap",
        "boolean",
        T,
        &[],
        "(particle solver) Its wrap features.",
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
         output reads it.  The viewer draws the body in it as given (rung F.9), and in its \
         kind's colour when it is left out.  Written only when given; a scene with one is \
         written as version 5.",
    ),
    f(
        "bodies[].shape",
        "object or null",
        T,
        &[],
        "The solid the viewer draws the body as where it has no mesh: a box or a cylinder \
         (below; rung AH.8, 1.23.0).  No solver or output reads it; the design check reads it \
         only to warn where the body's given inertia is far from the solid's.  Null is not given, as \
         a `color`'s is.  Written only when given; a scene with one is written as version \
         {DISPLAY_SCENE_VERSION}.",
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
    // cables[]
    f(
        "cables[].name",
        "string",
        T,
        &[],
        "Its name, unique among these cables.",
    ),
    f(
        "cables[].points",
        "[[x, y, z], ...] (m)",
        T,
        &["LENGTH"],
        "Its route as laid, world frame: at least two points.",
    ),
    f(
        "cables[].diameter",
        "number (m)",
        T,
        &["DIAMETER"],
        "Its diameter.",
    ),
    f(
        "cables[].EA",
        "number (N)",
        T,
        &["EA"],
        "Its axial stiffness.",
    ),
    f(
        "cables[].density",
        "number (kg/m^3)",
        T,
        &["CORD_DENSITY"],
        "Its density.",
    ),
    f("cables[].material", "string", T, &[], "Its material."),
    f(
        "cables[].features",
        "list",
        T,
        &[],
        "Fixed points, pins, knots, masses, cuts; kept as read.",
    ),
    f(
        "cables[].pretension",
        "number (N) or [[s, T], ...]",
        T,
        &["TENSION", "LENGTH"],
        "The tension it is laid at: one, or from arc position s on, T.",
    ),
    f(
        "cables[].break_load",
        "number (N) or null",
        T,
        &["BREAK_LOAD"],
        "Its breaking load.",
    ),
    f(
        "cables[].safety_factor",
        "number",
        T,
        &["SAFETY_FACTOR"],
        "The overload's safety factor.",
    ),
    f(
        "cables[].slack",
        "number (m)",
        T,
        &["SMALL_LENGTH"],
        "Laid slack by this much.",
    ),
    f(
        "cables[].particles",
        "boolean",
        T,
        &[],
        "The points are the particles.",
    ),
    f(
        "cables[].drawn",
        "any",
        T,
        &[],
        "The route as drawn; kept as read.",
    ),
    f(
        "cables[].running_tension",
        "number (N) or null",
        T,
        &["TENSION"],
        "The design's running tension.",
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
        "The coordinate it drives on a body of two: `turn` or `travel` on a `cylindrical` \
         joint (an `angle` table's q in rad on the turn, m on the travel), `a` or `b` on a \
         `universal` (its turn about `axis_a` or `axis_b`, rad).  Required there, refused on \
         any other kind (a one-coordinate joint's drive drives its one); no drive is on a \
         `ball` or a `free` body, whose turn is a rotation vector, not an angle.  Written only \
         when given; a scene with one is written as version 15.",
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
        "scenario.loads",
        "list of objects",
        T,
        &[],
        "External loads (below).",
    ),
    f(
        "scenario.expect",
        "list",
        T,
        &[],
        "(particle solver) The strokes its monitors judge; kept as read.",
    ),
    f(
        "scenario.taut",
        "list",
        T,
        &[],
        "(particle solver) The runs that should carry tension; kept as read.",
    ),
    f(
        "scenario.stops",
        "list of objects",
        T,
        &[],
        "Joint stops (below).",
    ),
    // rung Y.2 (1.15.0): written only when given (WRITTEN_WHEN_SET)
    f(
        "scenario.contacts",
        "list of objects",
        T,
        &[],
        "Contacts between patches (below).  Written only when given; a scene with one (an \
         empty list included) is written as version 11.",
    ),
    // scenario.loads[]
    f(
        "scenario.loads[].body",
        "string",
        R,
        &[],
        "The body loaded.",
    ),
    f(
        "scenario.loads[].point",
        "[x, y, z] (m)",
        D("the body's centre of mass"),
        &["LENGTH"],
        "Where, in the body's frame.",
    ),
    f(
        "scenario.loads[].force",
        "[[t, fx, fy, fz], ...]",
        R,
        &["TABLE_TIME", "FORCE"],
        "The force (N, world frame) at time t (s), linear between rows.",
    ),
    // scenario.stops[]
    f("scenario.stops[].body_a", "string", R, &[], "One body."),
    f(
        "scenario.stops[].face_a",
        "string",
        R,
        &[],
        "The name of a `face` guide on `body_a`.",
    ),
    f(
        "scenario.stops[].body_b",
        "string",
        R,
        &[],
        "The other body.",
    ),
    f(
        "scenario.stops[].face_b",
        "string",
        R,
        &[],
        "The name of a `face` guide on `body_b`: the joint stops where the two faces meet.",
    ),
    // scenario.contacts[] (rung Y.2, 1.15.0)
    // rung AH.3 (1.23.0): how a stop is drawn
    f(
        "scenario.stops[].depth",
        "number (m)",
        D("none (the viewer's rule sizes it)"),
        &["DISPLAY_LENGTH"],
        "The depth of the block drawn behind face a, along its normal.  No solver, check or output reads it (rung AH.3, 1.23.0).  A scene with one is written as version {DISPLAY_SCENE_VERSION}.",
    ),
    f(
        "scenario.stops[].color",
        "string \"#rrggbb\"",
        D("none (the viewer's rule colours it)"),
        &[],
        "The colour its block is drawn in: a `#` and six hexadecimal digits (rung AH.3, 1.23.0).  No solver, check or output reads it.  A scene with one is written as version {DISPLAY_SCENE_VERSION}.",
    ),
    f(
        "scenario.contacts[].name",
        "string",
        R,
        &[],
        "Its name, unique among the contacts (outputs and events name it).",
    ),
    f(
        "scenario.contacts[].body_a",
        "string",
        R,
        &[],
        "The body of the convex side.",
    ),
    f(
        "scenario.contacts[].guide_a",
        "string",
        R,
        &[],
        "The name of one guide on `body_a`: a `face` (its `point` is what touches), a \
         `cylinder` or an `edge`.  A face printed by `involve guides` is a rectangle from its \
         corner (`u0` and `v0` 0), so its `point` is a corner: as `guide_a`, move its `point` \
         to where the part touches (rung AM.15, GitHub #44).",
    ),
    f(
        "scenario.contacts[].body_b",
        "string",
        R,
        &[],
        "The body of the surface it meets, not `body_a`.",
    ),
    f(
        "scenario.contacts[].guide_b",
        "string",
        R,
        &["AXES_PARALLEL", "CLEARANCE"],
        "The name of one guide on `body_b`: a `face`, or a `bore` for a `cylinder`; the two \
         make one of the four pairs (the section's text).",
    ),
    f(
        "scenario.contacts[].mu",
        "number",
        D("the friction table's for the two bodies' materials, else 0"),
        &["MU"],
        "The friction coefficient between the two patches.",
    ),
    // rung AH.3 (1.23.0): how its mark is drawn (its size stays its force's)
    f(
        "scenario.contacts[].color",
        "string \"#rrggbb\"",
        D("none (the viewer's rule colours it)"),
        &[],
        "The colour its mark is drawn in: a `#` and six hexadecimal digits (rung AH.3, 1.23.0).  No solver, check or output reads it.  A scene with one is written as version {DISPLAY_SCENE_VERSION}.",
    ),
    // solver
    f(
        "solver.spacing",
        "number (m)",
        T,
        &["SPACING"],
        "(particle solver)",
    ),
    f(
        "solver.substep",
        "number (s)",
        T,
        &["STEP"],
        "(particle solver)",
    ),
    f(
        "solver.iterations",
        "integer",
        T,
        &["ITERATIONS"],
        "(particle solver)",
    ),
    f(
        "solver.contact_margin",
        "number (m)",
        T,
        &["SMALL_LENGTH"],
        "(particle solver)",
    ),
    f(
        "solver.penetration_target",
        "number (m)",
        T,
        &["SMALL_LENGTH"],
        "(particle solver)",
    ),
    f(
        "solver.slack_tension",
        "number (N)",
        T,
        &["TENSION"],
        "(particle solver)",
    ),
    f(
        "solver.damping",
        "number (1/s)",
        T,
        &["DAMPING_RATE"],
        "(particle solver)",
    ),
    f(
        "solver.damping_until",
        "number (s) or null",
        T,
        &["TIME"],
        "(particle solver)",
    ),
    f("solver.theta", "number", T, &[], "(particle solver)"),
    f("solver.beta_damping", "number", T, &[], "(particle solver)"),
    f(
        "solver.release_margin",
        "number (m)",
        T,
        &["SMALL_LENGTH"],
        "(particle solver)",
    ),
    f(
        "solver.friction_iterations",
        "integer",
        T,
        &["COUNT"],
        "(particle solver)",
    ),
    f("solver.lay_forces", "boolean", T, &[], "(particle solver)"),
    f("solver.crease", "boolean", T, &[], "(particle solver)"),
    f("solver.wrap", "boolean", T, &[], "(particle solver)"),
    f(
        "solver.lay_settle",
        "integer",
        T,
        &["COUNT"],
        "(particle solver)",
    ),
    f(
        "solver.adaptive",
        "object or null",
        T,
        &[],
        "(particle solver) Kept as read.",
    ),
    f(
        "solver.mode",
        "\"tendon\", \"dynamic\" or \"quasistatic\"",
        T,
        &[],
        "The solver: `tendon` is the one v1 runs, and a scene with a `tendons` section must say \
         it.",
    ),
    f(
        "solver.step",
        "number (s) or null",
        T,
        &["STEP"],
        "(particle solver)",
    ),
    f(
        "solver.newton_tol",
        "number or null",
        T,
        &["NEWTON_TOL"],
        "(particle solver)",
    ),
    f(
        "solver.newton_max",
        "integer or null",
        T,
        &["ITERATIONS"],
        "(particle solver)",
    ),
    // tendons
    f(
        "tendons.cables",
        "list of objects",
        D("[]"),
        &[],
        "The cords (below), none or more (rung AN.4, 2.0.0): a scene with none has a drive or another \
         element, and its outputs' cord tables are empty.",
    ),
    f(
        "tendons.joints",
        "list of objects",
        D("[]"),
        &[],
        "Joint friction and limits (below).",
    ),
    f(
        "tendons.springs",
        "list of objects",
        D("[]"),
        &[],
        "Linear springs (below; rung E.2, 1.6.0).",
    ),
    f(
        "tendons.couplings",
        "list of objects",
        D("[]"),
        &[],
        "Couplings between two joint coordinates (below; rung U.2, 1.12.0).",
    ),
    f(
        "tendons.pins",
        "list of objects",
        D("[]"),
        &["PINS"],
        "Pins that close a loop (below; rung W.2, 1.13.0).",
    ),
    f(
        "tendons.slots",
        "list of objects",
        D("[]"),
        &["PINS"],
        "Slots that close a loop (below; rung W.2, 1.13.0).",
    ),
    f(
        "tendons.laws",
        "list of objects",
        D("[]"),
        &[],
        "Laws between two joint coordinates: cams, ratchets, detents (below; rung Z.2, \
         1.16.0).",
    ),
    f(
        "tendons.forces",
        "list of objects",
        D("[]"),
        &[],
        "Force laws between two points: magnets, dampers, bumpers (below; rung AD.2, \
         1.20.0).",
    ),
    f(
        "tendons.settings",
        "object",
        D("every field its default"),
        &[],
        "The step (below).",
    ),
    // tendons.cables[]
    f(
        "tendons.cables[].name",
        "string",
        R,
        &[],
        "Its name, unique among the cords: events and the viewer name it.",
    ),
    f(
        "tendons.cables[].EA",
        "number (N)",
        R,
        &["EA"],
        "Its axial stiffness: tension = EA x strain.",
    ),
    f(
        "tendons.cables[].diameter",
        "number (m)",
        R,
        &["DIAMETER"],
        "Its diameter: its radius is a wrap's and a span's clearance.",
    ),
    f(
        "tendons.cables[].material",
        "string",
        D("\"default\""),
        &[],
        "Its material, for the friction table.",
    ),
    f(
        "tendons.cables[].damping",
        "number (s)",
        D("0"),
        &["DAMPING"],
        "Material damping: tension = EA (strain + damping x strain rate).",
    ),
    f(
        "tendons.cables[].pretension",
        "number (N) or [T, ...]",
        D("0 (laid at rest)"),
        &["TENSION"],
        "The tension it is laid at: one for every segment, or one for each segment (nodes - \
         1; on a `closed` cord, one for each node).  Not with `slack`.",
    ),
    f(
        "tendons.cables[].slack",
        "number (m)",
        D("0"),
        &["SLACK"],
        "Laid this much longer than its route.  Not with `pretension`.",
    ),
    f(
        "tendons.cables[].break_load",
        "number (N) or null",
        D("null (not judged)"),
        &["BREAK_LOAD"],
        "The breaking load `cable_overload` judges against.",
    ),
    f(
        "tendons.cables[].safety_factor",
        "number",
        D("1"),
        &["SAFETY_FACTOR"],
        "`break_load` / `safety_factor` is the overload limit.",
    ),
    f(
        "tendons.cables[].min_bend_radius",
        "number (m) or null",
        D("null"),
        &["RADIUS"],
        "The least bend radius of the cord's centre line the design check holds each guide \
         to (REFUSE below it); left out, the check warns under twice the diameter.  The solver \
         does not read it.",
    ),
    f(
        "tendons.cables[].color",
        "string \"#rrggbb\"",
        D("null (none given)"),
        &[],
        "Its colour: a `#` and six hexadecimal digits (rung F.3, 1.7.0).  No solver, check or \
         output reads it.  The viewer colours a run's cables by their tension unless its View \
         says \"colour cables by: scene\", and a scene alone by this (rung F.9); left out, \
         the route's grey.  A scene with one is written as version 5.",
    ),
    // rung AH.3 (1.23.0, ruling Q6 (a)): every cord's drawn width
    f(
        "tendons.cables[].width",
        "number (m)",
        D("none (the viewer's rule sizes it)"),
        &["DISPLAY_LENGTH"],
        "Its drawn width across its spans, so a flat belt reads as one (the owner's ruling Q6 (a): every cord may give it); left out, it is drawn round at its `diameter`.  No solver, check or output reads it (rung AH.3, 1.23.0).  A scene with one is written as version {DISPLAY_SCENE_VERSION}.",
    ),
    // a belt (rung AB.2, 1.18.0): the route closed on itself
    f(
        "tendons.cables[].closed",
        "boolean",
        D("false"),
        &[],
        "Whether the route is closed (a belt): its last node joins its first.  It then has \
         no `end` or `drum`, at least two nodes, and a `pretension` or a `slack` given.",
    ),
    f(
        "tendons.cables[].nodes",
        "list of objects",
        R,
        &[],
        "Its route, first node to last (below): at least two.",
    ),
    // tendons.cables[].nodes[]
    f(
        "tendons.cables[].nodes[].type",
        // rung K.2, attempt 3: from the reader's list, not a literal (the
        // row kept four types after the reader took `runner`)
        crate::tendons::NODE_TYPES_IN_WORDS,
        R,
        &[],
        "The node's kind: `end` or `drum` first and last; `via`, `wrap` or `runner` between \
         (a `runner` between two twisted segments, or a twisted segment and an `end`).",
    ),
    f(
        "tendons.cables[].nodes[].body",
        "string",
        R,
        &[],
        "The body it is fixed to; a `runner`'s, the body whose guide it slides along.",
    ),
    f(
        "tendons.cables[].nodes[].point",
        "[x, y, z] (m)",
        R,
        &["LENGTH"],
        "An end's or via's point; a wrap's or drum's centre on its axis; a runner's place as \
         laid, projected onto its guide's axis (body frame).",
    ),
    f(
        "tendons.cables[].nodes[].material",
        "string",
        D("its body's"),
        &[],
        "Its material, for the friction table.",
    ),
    f(
        "tendons.cables[].nodes[].normal",
        "[x, y, z] or null",
        D("null"),
        &["DIRECTION"],
        "end, via: the hole's axis, if it sits in one (a via's fold is judged against it).",
    ),
    f(
        "tendons.cables[].nodes[].turns",
        "integer",
        D("0"),
        &["TURNS"],
        "via, wrap: whole turns besides the bend (a capstan anchor).",
    ),
    f(
        "tendons.cables[].nodes[].axis",
        "[x, y, z]",
        R,
        &["DIRECTION"],
        "wrap, drum: the cylinder's axis; a wrap turns the cord positively about it from the \
         route's first node toward its last.",
    ),
    f(
        "tendons.cables[].nodes[].ref",
        "[x, y, z] or null",
        D("from the body's x"),
        &["DIRECTION"],
        "wrap, drum: where angles (a drum's `anchor`) are measured from, its part across the \
         axis.  Left out, the x of the node's body frame made perpendicular to the axis (the \
         frame's y for an axis within {REF_FALLBACK_DEG} deg of x); a `ref` along the axis is \
         refused.",
    ),
    f(
        "tendons.cables[].nodes[].radius",
        "number (m)",
        R,
        &["RADIUS"],
        "wrap, drum: the cord's centre radius, > 0.",
    ),
    // a toothed pulley (rung AB.2, 1.18.0, ruling 3 (a))
    f(
        "tendons.cables[].nodes[].teeth",
        "boolean",
        D("false"),
        &[],
        "wrap: a toothed pulley (a timing belt's), on which the cord does not slip; refused \
         on any other node.",
    ),
    // rung AH.3 (1.23.0): how a sheave or a barrel is drawn
    f(
        "tendons.cables[].nodes[].width",
        "number (m)",
        D("none (the viewer's rule sizes it)"),
        &["DISPLAY_LENGTH"],
        "wrap: its sheave's width along its axis; refused on any other node.  No solver, check or output reads it (rung AH.3, 1.23.0).  A scene with one is written as version {DISPLAY_SCENE_VERSION}.",
    ),
    f(
        "tendons.cables[].nodes[].length",
        "number (m)",
        D("none (the viewer's rule sizes it)"),
        &["DISPLAY_LENGTH"],
        "drum: its barrel's length along its axis; refused on any other node.  No solver, check or output reads it (rung AH.3, 1.23.0).  A scene with one is written as version {DISPLAY_SCENE_VERSION}.",
    ),
    f(
        "tendons.cables[].nodes[].color",
        "string \"#rrggbb\"",
        D("none (the viewer's rule colours it)"),
        &[],
        "wrap, drum: the colour its sheave or barrel is drawn in, a `#` and six hexadecimal digits; refused on any other node (rung AH.3, 1.23.0).  No solver, check or output reads it.  A scene with one is written as version {DISPLAY_SCENE_VERSION}.",
    ),
    f(
        "tendons.cables[].nodes[].pitch",
        "number (m)",
        D("0"),
        &["LENGTH"],
        "drum: the winding's axial advance a turn.",
    ),
    f(
        "tendons.cables[].nodes[].anchor",
        "number (rad)",
        D("0"),
        &["ANGLE"],
        "drum: the anchor's angle.",
    ),
    f(
        "tendons.cables[].nodes[].z",
        "number (m)",
        D("0"),
        &["LENGTH"],
        "drum: the anchor's place along the axis.",
    ),
    f(
        "tendons.cables[].nodes[].wound",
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
        "tendons.cables[].nodes[].twist",
        "object",
        D("null (not twisted)"),
        &[],
        "end, runner: the segment to the next node, an end or a runner, is twisted (below).",
    ),
    f(
        "tendons.cables[].nodes[].guide",
        "string",
        Need::OnKind("runner"),
        &[],
        "runner: the name of the `cylinder` guide of the node's body it slides along, its \
         track (one guide of that body has the name); refused on any other node.",
    ),
    f(
        "tendons.cables[].nodes[].bears_on",
        "[{cable, node}, ...]",
        D("[] (bears on nothing)"),
        &[],
        "runner: the nodes of other cords its pressure on the core bears on (below); refused \
         on any other node (a twisted segment gives it in its `twist`).",
    ),
    // tendons.cables[].nodes[].bears_on[]
    f(
        "tendons.cables[].nodes[].bears_on[].cable",
        "string",
        R,
        &[],
        "The other cord's name.",
    ),
    f(
        "tendons.cables[].nodes[].bears_on[].node",
        "integer",
        R,
        &[],
        "The node's index in that cord's route, from 0: a `via` or a `wrap` on the runner's \
         body.",
    ),
    // tendons.cables[].nodes[].twist
    f(
        "tendons.cables[].nodes[].twist.radius",
        "number (m)",
        R,
        &["GUIDE"],
        "The twist radius: the cylinder the fibre lies on, > 0 (a cylinder guide's `radius`).",
    ),
    f(
        "tendons.cables[].nodes[].twist.turns",
        "number",
        D("0"),
        &["TWIST_TURNS"],
        "The turns laid at the scene's pose, signed, and possibly a fraction (10.8): the \
         segment's twist angle is 2 pi times it, plus the first node's body's rotation about \
         the axis since the lay, less the second's.",
    ),
    f(
        "tendons.cables[].nodes[].twist.axis",
        "[x, y, z]",
        R,
        &["GUIDE"],
        "The cylinder's axis (not zero; made unit), in the node's body's frame (a cylinder \
         guide's `axis`).",
    ),
    f(
        "tendons.cables[].nodes[].twist.point",
        "[x, y, z] (m)",
        D("[0, 0, 0]"),
        &["GUIDE"],
        "A point of the axis, in the node's body's frame (a cylinder guide's `point`).",
    ),
    f(
        "tendons.cables[].nodes[].twist.max_stretch",
        "number",
        D("null (not judged)"),
        &["STRETCH"],
        "The largest stretch (length over rest length) the design check allows the segment at \
         rest and along the stroke, if given.",
    ),
    f(
        "tendons.cables[].nodes[].twist.bears_on",
        "[{cable, node}, ...]",
        D("[] (bears on nothing)"),
        &[],
        "The nodes of other cords the segment's pressure on its core bears on (below).",
    ),
    // tendons.cables[].nodes[].twist.bears_on[]
    f(
        "tendons.cables[].nodes[].twist.bears_on[].cable",
        "string",
        R,
        &[],
        "The other cord's name.",
    ),
    f(
        "tendons.cables[].nodes[].twist.bears_on[].node",
        "integer",
        R,
        &[],
        "The node's index in that cord's route, from 0: a `via` or a `wrap` on the body of the \
         node that starts the segment.",
    ),
    // tendons.joints[]
    f(
        "tendons.joints[].body",
        "string",
        R,
        &[],
        "The body on the joint (one entry each).",
    ),
    f(
        "tendons.joints[].parent",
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
        "tendons.joints[].friction",
        "boolean",
        D("true"),
        &[],
        "false switches the joint's friction off.",
    ),
    f(
        "tendons.joints[].mu",
        "number or null",
        D("the friction table's"),
        &["MU"],
        "A slide's coefficient against its `parent`, or against the world with none; a \
         hinge's thrust bearing's (with `radius`, no parent needed) and its pin's (with a pin \
         radius, rung AA.2), a hinge's refused with neither; a screw's thread's (with its \
         `radius`, refused without it; rung X.2).",
    ),
    f(
        "tendons.joints[].drag",
        "number",
        D("0"),
        &["DRAG"],
        "A constant Coulomb drag (N on a slide or along a screw's travel, N m on a hinge).",
    ),
    f(
        "tendons.joints[].radius",
        "number (m)",
        D("0 (no bearing)"),
        &["BEARING"],
        "A hinge's thrust bearing radius; a screw's thread's mean radius (half its pitch \
         diameter), from which its lead angle atan(pitch / (2 pi radius)) (rung X.2).",
    ),
    f(
        "tendons.joints[].flank_angle",
        "number (rad)",
        D("0 (a square thread)"),
        &["FLANK_ANGLE"],
        "A screw's thread's flank angle in the plane normal to the thread (rung X.2, 1.14.0): \
         the thread's friction is `mu / cos(flank_angle)` (a metric thread's is about 0.52, \
         an Acme thread's 0.25).  Refused on a joint that is not a screw's.",
    ),
    f(
        "tendons.joints[].noback",
        "true, 1, -1 or null",
        D("null"),
        &[],
        "A no-back on a motor-driven hinge: true holds it both ways while the duty is 0; +1 or \
         -1 holds it except turning that way.",
    ),
    f(
        "tendons.joints[].duty_cap",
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
        "tendons.joints[].pin_radius",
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
        "tendons.joints[].pin",
        "object",
        D("null (no pin)"),
        &[],
        "The joint's pin (below).",
    ),
    // a ball's damping on its turn (rung AC.4, 1.19.0, the owner's ruling 1 of 2026-12-07)
    f(
        "tendons.joints[].damping",
        "number (N m s/rad)",
        D("null (none)"),
        &["JOINT_DAMPING"],
        "A ball's viscous damping on its turn relative to its parent: a torque `-c w` against \
         its relative angular velocity w (MuJoCo's joint `damping` on a ball).  Refused on a \
         body that is not a ball (a hinge's or a slide's damper is a joint spring's).",
    ),
    // rung AH.3 (1.23.0, ruling Q7 (a)): a screw's thread's drawn diameter
    f(
        "tendons.joints[].diameter",
        "number (m)",
        D("none (the viewer's rule sizes it)"),
        &["DISPLAY_LENGTH"],
        "A screw's thread's drawn outer diameter, beside its mean `radius`; refused on a joint whose body is not a screw.  No solver or output reads it (rung AH.3, 1.23.0); the design check reads it only to warn at or under 2 x `radius` (`screw N: diameter`, rung AH.4).  A scene with one is written as version {DISPLAY_SCENE_VERSION}.",
    ),
    // tendons.joints[].pin
    f(
        "tendons.joints[].pin.radius",
        "number (m)",
        R,
        &["RADIUS"],
        "The pin's radius, > 0.",
    ),
    f(
        "tendons.joints[].pin.material",
        "string",
        D("null (not given)"),
        &[],
        "The pin's material, as the friction table names it.",
    ),
    f(
        "tendons.joints[].pin.break_load",
        "number (N)",
        D("null (not judged)"),
        &["BREAK_LOAD"],
        "The load across the pin it breaks at (a hinge's radial load, a slide's normal one), \
         > 0.",
    ),
    f(
        "tendons.joints[].pin.safety_factor",
        "number",
        D("1"),
        &["SAFETY_FACTOR"],
        "`break_load` / `safety_factor` is the pin's limit; >= 1.",
    ),
    // tendons.springs[] (rung E.2, 1.6.0; its bounds and travel rung E.3's).  The points and
    // lengths take LENGTH and the preload FORCE; the stiffness STIFFNESS and the damping
    // SPRING_DAMPING (rung E.5, closing E.3's limit that they had no bound of their own)
    f(
        "tendons.springs[].name",
        "string",
        R,
        &[],
        "Its name, unique among the springs (tendon.npz's `meta.springs`, its events and the \
         viewer name it).",
    ),
    // a joint spring (rung X.2, 1.14.0) gives `joint` in place of the points
    f(
        "tendons.springs[].joint",
        "string",
        D("null (a spring between two points)"),
        &[],
        "The body whose joint it acts on (a joint spring, rung X.2, 1.14.0): one with a joint \
         coordinate, a `hinge`, a `driven` hinge, a `slide` or a `screw` (not `fixed`).  \
         Refused beside `body_a`, `point_a`, `body_b`, `point_b`, `rest_length`, `min_length` \
         and `max_length`.  A scene with one is written as version 10.",
    ),
    f(
        "tendons.springs[].body_a",
        "string",
        W("without `joint`"),
        &[],
        "The body at its first end.",
    ),
    f(
        "tendons.springs[].point_a",
        "[x, y, z] (m)",
        W("without `joint`"),
        &["LENGTH"],
        "Its first end (`body_a`'s frame).",
    ),
    f(
        "tendons.springs[].body_b",
        "string or null",
        D("null (the world)"),
        &[],
        "The body at its second end; left out, the spring is on the world.",
    ),
    f(
        "tendons.springs[].point_b",
        "[x, y, z] (m)",
        W("without `joint`"),
        &["LENGTH"],
        "Its second end (`body_b`'s frame, or the world's without `body_b`).",
    ),
    f(
        "tendons.springs[].stiffness",
        "number (N/m; a joint spring's N m/rad on a hinge)",
        R,
        &["STIFFNESS", "JOINT_STIFFNESS"],
        "Its stiffness k, > 0; a joint spring's >= 0, 0 only beside a damping > 0 (a pure \
         damper).",
    ),
    f(
        "tendons.springs[].damping",
        "number (N s/m; a joint spring's N m s/rad on a hinge)",
        D("0"),
        &["SPRING_DAMPING", "JOINT_DAMPING"],
        "Its damper's coefficient c, >= 0.",
    ),
    f(
        "tendons.springs[].preload",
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
        "tendons.springs[].rest",
        "number (rad on a hinge, m on a slide or a screw)",
        D("from `preload`"),
        &["ANGLE", "LENGTH"],
        "A joint spring's rest coordinate q0, where its elastic moment or force is zero (rung \
         X.2).  Not with `preload`, nor on a stiffness of 0; refused without `joint`.",
    ),
    f(
        "tendons.springs[].rest_length",
        "number (m)",
        D("from the lay and `preload`"),
        &["LENGTH"],
        "Its rest length L0, > 0.  Not with `preload`.",
    ),
    f(
        "tendons.springs[].min_length",
        "number (m)",
        D("null (no shortest)"),
        &["LENGTH"],
        "Its travel's shortest length, > 0 (a compression spring's solid length): judged, not \
         enforced (rung E.3).",
    ),
    f(
        "tendons.springs[].max_length",
        "number (m)",
        D("null (no longest)"),
        &["LENGTH"],
        "Its travel's longest length, > 0 and over `min_length` (an extension spring's \
         longest before it yields): judged, not enforced.",
    ),
    f(
        "tendons.springs[].max_deflection",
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
        "tendons.springs[].diameter",
        "number (m)",
        D("null (none given)"),
        &["DIAMETER"],
        "Its coil's outer diameter, > 0.  The solver does not read it (nor `wire_diameter` or \
         `turns`): the stiffness is `stiffness`.  The viewer draws the coil at it, with \
         `wire_diameter` and `turns`, and its own size for any of the three left out (it \
         says which).  A scene that gives a spring's size is written as version 5.",
    ),
    f(
        "tendons.springs[].wire_diameter",
        "number (m)",
        D("null"),
        &["DIAMETER"],
        "Its wire's diameter, > 0.  The design check warns when it is not under half of \
         `diameter` (no bore left), and with `turns` judges `min_length` against the solid \
         height.",
    ),
    f(
        "tendons.springs[].turns",
        "number",
        D("null (none given)"),
        &["TURNS"],
        "Its active coils, > 0 (a fraction is allowed: 7.5).  The design check warns when \
         `min_length` is under the solid height, (`turns` + the end coils) x `wire_diameter`.",
    ),
    f(
        "tendons.springs[].color",
        "string \"#rrggbb\"",
        D("null (none given)"),
        &[],
        "Its colour: a `#` and six hexadecimal digits.  No solver, check or output reads it.  \
         The viewer draws the coil in it as given (rung F.9), and in its own magenta when it \
         is left out.  A scene with one is written as version 5.",
    ),
    // tendons.couplings[] (rung U.2, 1.12.0): the reader checks the form (a ratio not 0, a
    // radius > 0, an efficiency in (0, 1]); the sizes are rule 3's, RATIO on the ratio's size
    // (its sign is the mesh's), PITCH_RADIUS and BACKLASH (attempt 2, the verifier's finding)
    f(
        "tendons.couplings[].name",
        "string",
        R,
        &[],
        "Its name, unique among the couplings.",
    ),
    f(
        "tendons.couplings[].body_a",
        "string",
        R,
        &[],
        "The body whose coordinate drives (q_a): a `hinge`, a `driven` hinge or a `slide`.",
    ),
    f(
        "tendons.couplings[].body_b",
        "string",
        R,
        &[],
        "The body whose coordinate follows (q_b): a `hinge`, a `driven` hinge or a `slide`, \
         another than `body_a`, its joint on `body_a`'s parent.",
    ),
    f(
        "tendons.couplings[].ratio",
        "number",
        W("on two slides, and on two hinges without both pitch radii"),
        &["RATIO"],
        "q_b per q_a, signed (an external mesh's reversal is written by the driven axis's \
         sign), not 0.  Refused on a hinge and a slide.  Beside it on two hinges either pitch \
         radius or both may stand (rung AH.3, 1.23.0, ruling Q2 (a)): the ratio rules the \
         solver, the radii are drawn.",
    ),
    f(
        "tendons.couplings[].pitch_radius_a",
        "number (m)",
        W("on a hinge and a slide whose hinge is `body_a`, and on two hinges without a `ratio`"),
        &["PITCH_RADIUS"],
        "`body_a`'s pitch radius, > 0: the ratio is derived from it (two hinges: the radii's \
         quotient, its sign from the axes and the mesh; a rack: the metres of rack a radian, \
         its sign from the pose).  Refused on a slide.  Beside a `ratio` on two hinges (rung \
         AH.3, 1.23.0, ruling Q2 (a)) it is drawn and not read by the solver (the design check \
         reads it only to warn where the two radii contradict the ratio or the teeth, on \
         parallel axes alone: crossed axes, a worm or a bevel, are judged on their teeth \
         against the ratio, a worm's pitch radius not being its starts' module, rung AH.4), \
         the other side's drawn from the ratio when it is left out; a scene with one there is written as version \
         {DISPLAY_SCENE_VERSION}.",
    ),
    f(
        "tendons.couplings[].pitch_radius_b",
        "number (m)",
        W("on a hinge and a slide whose hinge is `body_b`, and on two hinges without a `ratio`"),
        &["PITCH_RADIUS"],
        "`body_b`'s pitch radius, > 0, as `pitch_radius_a` is `body_a`'s.",
    ),
    f(
        "tendons.couplings[].efficiency",
        "number",
        D("1"),
        &[],
        "The share of the power it passes when `body_a` drives, in (0, 1]; driven back from \
         `body_b` it passes 2 - 1 / efficiency, so the order of the two bodies matters for a \
         lossy mesh (a worm is `body_a`), and under one half it cannot be driven back (a \
         worm's self-locking).",
    ),
    f(
        "tendons.couplings[].backlash",
        "number (rad or m)",
        D("0"),
        &["BACKLASH"],
        "Its dead band, >= 0, in `body_b`'s units (rad on a hinge, m on a slide), centred \
         where the coupling is laid: within it the coupling holds nothing.",
    ),
    // rung AH.3 (1.23.0): how its gears are drawn
    f(
        "tendons.couplings[].face_width",
        "number (m)",
        D("none (the viewer's rule sizes it)"),
        &["DISPLAY_LENGTH"],
        "Its gears' face width along their axes.  No solver, check or output reads it (rung AH.3, 1.23.0).  A scene with one is written as version {DISPLAY_SCENE_VERSION}.",
    ),
    f(
        "tendons.couplings[].teeth_a",
        "integer",
        D("none (the viewer's rule sizes it)"),
        &["TEETH"],
        "`body_a`'s gear's tooth count (a worm's starts), drawn at it; refused on a slide's side (a rack is drawn from its pinion's pitch).  No solver or output reads it (rung AH.3, 1.23.0); the design check reads it only to warn where the teeth contradict the `ratio` (`teeth_a / teeth_b` against its size) or the pitch radii's module (`coupling N: teeth`, `coupling N: module`, rung AH.4), the module on parallel axes alone (a worm's crossed axes are judged on the teeth against the ratio, rung AM.15).  A scene with one is written as version {DISPLAY_SCENE_VERSION}.",
    ),
    f(
        "tendons.couplings[].teeth_b",
        "integer",
        D("none (the viewer's rule sizes it)"),
        &["TEETH"],
        "`body_b`'s gear's tooth count, as `teeth_a` is `body_a`'s.  No solver or output reads it (rung AH.3, 1.23.0); the design check reads it only to warn, as `teeth_a`'s row says.  A scene with one is written as version {DISPLAY_SCENE_VERSION}.",
    ),
    f(
        "tendons.couplings[].color",
        "string \"#rrggbb\"",
        D("none (the viewer's rule colours it)"),
        &[],
        "The colour its gears are drawn in: a `#` and six hexadecimal digits (rung AH.3, 1.23.0).  No solver, check or output reads it.  A scene with one is written as version {DISPLAY_SCENE_VERSION}.",
    ),
    // tendons.pins[] and tendons.slots[] (rung W.2, 1.13.0): the reader checks the form (the
    // bodies of the scene and two, a direction not zero, a name once); the validator each body's
    // chain, the points meeting at the pose (PIN_GAP) and the count (PINS), after the ranges
    f(
        "tendons.pins[].name",
        "string",
        R,
        &[],
        "Its name, unique among the pins and the slots.",
    ),
    f(
        "tendons.pins[].body_a",
        "string",
        R,
        &[],
        "The first body: a body with a joint coordinate on its chain to the world.",
    ),
    f(
        "tendons.pins[].point_a",
        "[x, y, z] (m)",
        R,
        &["LENGTH", "PIN_GAP"],
        "The pin's point in `body_a`'s frame.",
    ),
    f(
        "tendons.pins[].body_b",
        "string",
        R,
        &[],
        "The second body, another than `body_a`, with a joint coordinate on its chain to the \
         world.",
    ),
    f(
        "tendons.pins[].point_b",
        "[x, y, z] (m)",
        R,
        &["LENGTH", "PIN_GAP"],
        "The pin's point in `body_b`'s frame: at the scene's pose, where `point_a` is.",
    ),
    f(
        "tendons.pins[].axis",
        "[x, y, z]",
        R,
        &["DIRECTION"],
        "The axis the two bodies turn about at the pin, in `body_a`'s frame, not zero: the \
         points are one in the plane normal to it.",
    ),
    // rung AH.3 (1.23.0)
    f(
        "tendons.pins[].diameter",
        "number (m)",
        D("none (the viewer's rule sizes it)"),
        &["DISPLAY_LENGTH"],
        "The pin's drawn diameter.  No solver or output reads it (rung AH.3, 1.23.0); the design check reads it only to warn where it is not twice the `pin`'s `radius` of the joint the pin is the pin of (`pin N: diameter`, rung AH.4).  A scene with one is written as version {DISPLAY_SCENE_VERSION}.",
    ),
    f(
        "tendons.slots[].name",
        "string",
        R,
        &[],
        "Its name, unique among the pins and the slots.",
    ),
    f(
        "tendons.slots[].body_a",
        "string",
        R,
        &[],
        "The body whose point rides in the slot: a body with a joint coordinate on its chain \
         to the world.",
    ),
    f(
        "tendons.slots[].point_a",
        "[x, y, z] (m)",
        R,
        &["LENGTH", "PIN_GAP"],
        "That point in `body_a`'s frame: at the scene's pose, on the line.",
    ),
    f(
        "tendons.slots[].body_b",
        "string",
        R,
        &[],
        "The slotted body, another than `body_a`, with a joint coordinate on its chain to the \
         world.",
    ),
    f(
        "tendons.slots[].line_point",
        "[x, y, z] (m)",
        R,
        &["LENGTH"],
        "A point of the slot's line in `body_b`'s frame.",
    ),
    f(
        "tendons.slots[].line_dir",
        "[x, y, z]",
        R,
        &["DIRECTION"],
        "The slot's line's direction in `body_b`'s frame, not zero.",
    ),
    f(
        "tendons.slots[].axis",
        "[x, y, z]",
        R,
        &["DIRECTION"],
        "The axis the loop turns about, in `body_b`'s frame, not zero: the point is held to \
         the line in the direction normal to both.",
    ),
    // rung AH.3 (1.23.0)
    f(
        "tendons.slots[].diameter",
        "number (m)",
        D("none (the viewer's rule sizes it)"),
        &["DISPLAY_LENGTH"],
        "The riding pin's drawn diameter.  No solver, check or output reads it (rung AH.3, 1.23.0).  A scene with one is written as version {DISPLAY_SCENE_VERSION}.",
    ),
    // tendons.laws[] (rung Z.2, 1.16.0): the reader checks the form (the bodies' coordinates,
    // the table's rows increasing, a period the span and closing, the words, a mu beside a
    // point); the sizes are rule 3's (LAW_ROWS, each row's numbers by its joint's unit, MU)
    f(
        "tendons.laws[].name",
        "string",
        R,
        &[],
        "Its name, unique among the laws.",
    ),
    f(
        "tendons.laws[].body_a",
        "string",
        R,
        &[],
        "The body whose coordinate the table reads (q_a: the cam, the wheel): a `hinge`, a \
         `driven` hinge or a `slide`.",
    ),
    f(
        "tendons.laws[].body_b",
        "string",
        R,
        &[],
        "The body whose coordinate the law bounds (q_b: the follower, the pawl): a `hinge`, \
         a `driven` hinge or a `slide`, another than `body_a`, the two not both given by a \
         drive.",
    ),
    f(
        "tendons.laws[].profile",
        "[[q_a, f], ...] (rad or m)",
        R,
        &["LAW_ROWS", "ANGLE", "LENGTH"],
        "The table: two rows or more, `q_a` strictly increasing, each `q_a` in `body_a`'s \
         unit and each `f` in `body_b`'s (rad on a hinge, held to ANGLE; m on a slide, held \
         to LENGTH).",
    ),
    f(
        "tendons.laws[].sense",
        "string",
        R,
        &[],
        "`\">=\"` (q_b >= f(q_a)) or `\"<=\"` (q_b <= f(q_a)).",
    ),
    f(
        "tendons.laws[].period",
        "number (rad or m)",
        D("null (the table does not repeat)"),
        &[],
        "The period in q_a: the table's span (its last row's `q_a` less its first's, to the \
         rounding of that subtraction), the table closing under it (its last row's `f` its \
         first's).",
    ),
    f(
        "tendons.laws[].interp",
        "string",
        D("\"linear\""),
        &[],
        "How the table is read between rows: `\"linear\"` or `\"spline\"` (the cubic \
         spline through the rows, natural without a period and periodic with one).",
    ),
    f(
        "tendons.laws[].point",
        "[x, y, z] (m)",
        D("null (none)"),
        &["LENGTH"],
        "Where the two touch, a point of `body_b` in its frame: what friction, the pressure \
         angle and the drawing read.",
    ),
    f(
        "tendons.laws[].mu",
        "number",
        D("the friction table's for the two bodies' materials (0 without a `point`)"),
        &["MU"],
        "The friction coefficient at `point`; refused without a `point`.",
    ),
    // tendons.forces[] (rung AD.2, 1.20.0): the reader checks the form (the kind, a field of
    // another kind, a magnet's F0 or table, F0 and g0 > 0, a damper's damping > 0, a bumper's
    // stiffness > 0, damping >= 0, preload >= 0, rest_length > 0, not both); the sizes are rule
    // 3's (MAGNET_FORCE, MAGNET_GAP, FORCE_TABLE_ROWS, LENGTH, STIFFNESS, SPRING_DAMPING, FORCE),
    // and the table's order is the validator's after its bounds (AD.2's decision rule 2)
    f(
        "tendons.forces[].name",
        "string",
        R,
        &[],
        "Its name, unique among the force laws.",
    ),
    f(
        "tendons.forces[].kind",
        "string",
        R,
        &[],
        "`\"magnet\"`, `\"damper\"` or `\"bumper\"`.",
    ),
    f(
        "tendons.forces[].body_a",
        "string",
        R,
        &[],
        "The body at its first end.",
    ),
    f(
        "tendons.forces[].point_a",
        "[x, y, z] (m)",
        R,
        &["LENGTH"],
        "Its first end (`body_a`'s frame).",
    ),
    f(
        "tendons.forces[].body_b",
        "string or null",
        D("null (the world)"),
        &[],
        "The body at its second end; left out, the law is on the world.",
    ),
    f(
        "tendons.forces[].point_b",
        "[x, y, z] (m)",
        R,
        &["LENGTH"],
        "Its second end (`body_b`'s frame, or the world's without `body_b`).",
    ),
    f(
        "tendons.forces[].F0",
        "number (N)",
        W("on a magnet without `table`"),
        &["MAGNET_FORCE"],
        "A magnet's pull with its two points together, > 0: its law is F0 (g0 / (g0 + \
         g))^2.  Not with `table`.",
    ),
    f(
        "tendons.forces[].g0",
        "number (m)",
        W("beside `F0`"),
        &["MAGNET_GAP"],
        "A magnet's gap scale, > 0: the gap at which its pull is F0 / 4.  Refused beside \
         `table`.",
    ),
    f(
        "tendons.forces[].table",
        "[[gap, force], ...] (m, N)",
        W("on a magnet without `F0`"),
        &["FORCE_TABLE_ROWS", "LENGTH", "MAGNET_FORCE"],
        "A magnet's pull against its gap, read straight between rows and 0 past the last: \
         the first gap 0, the gaps strictly increasing, the forces never rising and never \
         negative, the last force 0.  Not with `F0`.",
    ),
    f(
        "tendons.forces[].damping",
        "number (N s/m)",
        D("0 on a bumper; required on a damper"),
        &["SPRING_DAMPING"],
        "A damper's coefficient, > 0; a bumper's, >= 0.",
    ),
    f(
        "tendons.forces[].stiffness",
        "number (N/m)",
        W("on a bumper"),
        &["STIFFNESS"],
        "A bumper's stiffness k, > 0.",
    ),
    f(
        "tendons.forces[].rest_length",
        "number (m)",
        D("from the lay and `preload`"),
        &["LENGTH"],
        "A bumper's free length L0, > 0: it pushes while shorter.  Not with `preload`.",
    ),
    f(
        "tendons.forces[].preload",
        "number (N)",
        D("0 (laid just touching)"),
        &["FORCE"],
        "A bumper's push at the lay, >= 0: its free length is the lay's length plus preload \
         / k.  Not with `rest_length`.",
    ),
    // rung AH.3 (1.23.0): how its glyph is drawn
    f(
        "tendons.forces[].size",
        "number (m)",
        D("none (the viewer's rule sizes it)"),
        &["DISPLAY_LENGTH"],
        "Its glyph's size across its line: a magnet's faces, a damper's or a bumper's barrel.  No solver, check or output reads it (rung AH.3, 1.23.0).  A scene with one is written as version {DISPLAY_SCENE_VERSION}.",
    ),
    f(
        "tendons.forces[].color",
        "string \"#rrggbb\"",
        D("none (the viewer's rule colours it)"),
        &[],
        "The colour its glyph is drawn in: a `#` and six hexadecimal digits (rung AH.3, 1.23.0).  No solver, check or output reads it.  A scene with one is written as version {DISPLAY_SCENE_VERSION}.",
    ),
    // tendons.settings
    f(
        "tendons.settings.step",
        "number (s)",
        D("1e-4"),
        &["STEP"],
        "The step.",
    ),
    f(
        "tendons.settings.newton_tol",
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
        "tendons.settings.newton_max",
        "integer",
        D("30"),
        &["ITERATIONS"],
        "Newton iterations before the step is halved.",
    ),
    f(
        "tendons.settings.route_check",
        "boolean",
        D("true"),
        &[],
        "Check each span against the meshes (`route_through_body`).",
    ),
    f(
        "tendons.settings.route_interval",
        "number (s)",
        D("0 (every frame)"),
        &["TIME"],
        "Check the spans at most this often.",
    ),
    // rung AI.3 (1.24.0, item 4): the rigid verdict
    f(
        "tendons.settings.strict",
        "boolean",
        D("false"),
        &["STRICT"],
        "The rigid verdict (rung AI.3, 1.24.0): where a step's rigid solve and its rescue do \
         not converge at the halving's floor, the run stops (\"the step does not converge\"), \
         the message naming `strict` and the regularized fallback it did not try.  Off, that \
         step is solved again with every friction row regularized and counted (`model.md`, \
         \"The step\").  `true` or `false` only.  A scene that gives it is written as version \
         {STRICT_SCENE_VERSION}.",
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

/// The reader's table for a dataclass section, if `section` is one.
pub(crate) fn table_of(section: &str) -> Option<&'static [normalize::Field]> {
    match section {
        "bodies[]" => Some(normalize::BODY),
        "cables[]" => Some(normalize::CABLE),
        "drives[]" => Some(normalize::DRIVE),
        "scenario" => Some(normalize::SCENARIO),
        "solver" => Some(normalize::SOLVER),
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

/// The placeholder a display field's row writes for the version a scene
/// that gives one is written as (rung AH.3): [`reference()`] puts
/// [`crate::DISPLAY_SCENE_VERSION`] in its place, so the rows never state
/// the number themselves.
pub const DISPLAY_VERSION: &str = "{DISPLAY_SCENE_VERSION}";

/// The placeholder the `strict` setting's row writes for the version a scene
/// that gives it is written as (rung AI.3): [`reference()`] puts
/// [`crate::STRICT_SCENE_VERSION`] in its place, as [`DISPLAY_VERSION`].
pub const STRICT_VERSION: &str = "{STRICT_SCENE_VERSION}";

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
         or what it is when left out, the bounds Involve holds it to, and what it is.  The \
         reader takes versions {} of the format, and the scene crate's writer \
         (`Scene::to_json`) writes version {} (a scene that gives the tendon settings' \
         `strict`), {} (a scene that gives a display field: how a part \
         is drawn, read by no solver; a body's `shape` among them), {} (a scene with a force law), {} (a scene with a \
         joint of more than one \
         coordinate: a `ball`, a `cylindrical` joint, a `universal` or the tendon mode's `free` \
         body), {} (a scene with a cord's `closed` or a wrap's `teeth`), {} (a scene with a joint's `pin` or `pin_radius`), {} (a scene with a law), {} (a scene with a contact), {} (a scene with a \
         screw or a joint spring), {} (a scene with a pin or a slot), {} (a scene with a coupling), {} (a scene with a \
         runner or a `bears_on`), {} (a scene with a twisted segment), {} (a scene that gives a spring's size or a colour), {} \
         (a scene with a spring), {} (a scene with `tendons`) or {}; `involve pack` and \
         `involve run` keep the version the file states.\n",
        crate::READ_VERSIONS
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", "),
        crate::STRICT_SCENE_VERSION,
        crate::DISPLAY_SCENE_VERSION,
        crate::FORCE_SCENE_VERSION,
        crate::BALL_SCENE_VERSION,
        crate::BELT_SCENE_VERSION,
        crate::PIN_SCENE_VERSION,
        crate::LAW_SCENE_VERSION,
        crate::CONTACT_SCENE_VERSION,
        crate::SCREW_SCENE_VERSION,
        crate::LOOP_SCENE_VERSION,
        crate::COUPLING_SCENE_VERSION,
        crate::RUNNER_SCENE_VERSION,
        crate::TWIST_SCENE_VERSION,
        crate::APPEARANCE_SCENE_VERSION,
        crate::SPRING_SCENE_VERSION,
        crate::TENDON_SCENE_VERSION,
        crate::SCENE_VERSION,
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
        "- [Bounds](#bounds)\n- [Rules](#rules)\n- [Meshes](#meshes)\n"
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
    for (n, l) in LIMITS {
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
    o.replace(REF_FALLBACK_DEG, &format!("{ref_fallback_deg:.1}"))
        .replace(DISPLAY_VERSION, &crate::DISPLAY_SCENE_VERSION.to_string())
        .replace(STRICT_VERSION, &crate::STRICT_SCENE_VERSION.to_string())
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
         "turns": 7.5, "color": "#c0ffee"},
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
    /// `tendons.cables` as [`SPRINGS`] is (its file is outside rung J.1's
    /// paths too): a sleeve from the hinged arm to the slider, its twist
    /// giving every field.
    const TWISTED: &str = r#"{"name": "sleeve", "EA": 500, "diameter": 0.0004, "nodes": [
        {"type": "end", "body": "Arm", "point": [0.0137, 0, 0],
         "twist": {"radius": 0.0137, "turns": 10.8, "axis": [1, 0, 0], "point": [0, 0, 0],
                   "max_stretch": 1.3}},
        {"type": "end", "body": "Slider", "point": [0.0137, 0, 0.168]}]}"#;
    const CABLE_COLOR: &str = "\"#ff8800\"";

    /// The belt of rung AB.2 (1.18.0), spliced into the fixture's
    /// `tendons.cables` after [`SHEATH`] (its file is outside rung AB.2's
    /// paths too): a closed cord round a toothed wrap on the frame and a
    /// plain one on the hinge `Arm`, laid at its route's length (`"slack":
    /// 0`, the explicit zero a closed cord needs).
    const BELT: &str = r#"{"name": "belt", "closed": true, "EA": 2000, "diameter": 0.001,
        "slack": 0, "nodes": [
        {"type": "wrap", "body": "Frame", "point": [0.2, 0, 0], "axis": [0, 1, 0],
         "radius": 0.01, "teeth": true},
        {"type": "wrap", "body": "Arm", "point": [0, 0, 0], "axis": [0, 1, 0], "radius": 0.02}]}"#;

    /// The runner of rung K.2 (1.10.0), spliced into the fixture's
    /// `tendons.cables` as [`TWISTED`] is (its file is outside rung K.2's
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
        {"name": "rack", "body_a": "Arm", "body_b": "Slider", "pitch_radius_a": 0.01},
        {"name": "mesh", "body_a": "Pinion", "body_b": "Wheel", "pitch_radius_a": 0.006,
         "pitch_radius_b": 0.018, "face_width": 0.004, "teeth_a": 12, "teeth_b": 36,
         "color": "#aa5500"},
        {"name": "drive", "body_a": "Arm", "body_b": "Pinion", "ratio": -2, "efficiency": 0.9,
         "backlash": 0.001, "pitch_radius_a": 0.012, "pitch_radius_b": 0.024}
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
         "point_b": [-0.05, 0.0, -0.012], "axis": [0.0, 1.0, 0.0], "diameter": 0.004}
    ]"#;
    const SLOTS: &str = r#"[
        {"name": "slot", "body_a": "Slider", "point_a": [0.0, 0.0, 0.0], "body_b": "Arm",
         "line_point": [-0.1, 0.0, 0.0], "line_dir": [0.0, 0.0, 1.0], "axis": [0.0, 1.0, 0.0],
         "diameter": 0.003}
    ]"#;

    /// The screw and the joint springs of rung X.2 (1.14.0), spliced into
    /// the fixture as [`PINS`] is (its file is outside rung X.2's paths
    /// too): a screw on the world beside the fixture's bodies with its
    /// thread's entry in `tendons.joints` (every thread field given), a
    /// torsion spring on the arm laid at a `rest` with its travel, and a
    /// damper on the screw's travel laid at a preload.
    const SCREW_BODY: &str = r#"{"name": "Lead", "kind": "screw", "position": [0.3, 0.0, 0.0],
        "axis": [0.0, 0.0, 1.0], "pitch": 0.002, "hand": "left", "mass": 0.05,
        "inertia": [[1e-6, 0, 0], [0, 1e-6, 0], [0, 0, 2e-7]]}"#;
    const SCREW_JOINT: &str = r#"{"body": "Lead", "mu": 0.2, "radius": 0.004,
        "flank_angle": 0.25, "drag": 0.01, "diameter": 0.01}"#;
    const JOINT_SPRINGS: &str = r##"[
        {"name": "lid", "joint": "Arm", "stiffness": 0.2, "damping": 0.02, "rest": 1.2,
         "max_deflection": 1.5, "diameter": 0.01, "wire_diameter": 0.001, "turns": 4,
         "color": "#336699"},
        {"name": "nut", "joint": "Lead", "stiffness": 50, "preload": 0.5}
    ]"##;

    /// The contact of rung Y.2 (1.15.0), spliced into the fixture's
    /// scenario as [`PINS`] is into its tendons (its file is outside rung
    /// Y.2's paths too): the slider's stop face's point on the frame's
    /// plate, a point on a face, every contact field given.
    const CONTACTS: &str = r##"[
        {"name": "touch", "body_a": "Slider", "guide_a": "stop_face", "body_b": "Frame",
         "guide_b": "plate", "mu": 0.2, "color": "#00aa00"}
    ]"##;

    /// A joint's pin (rung AA.2, 1.17.0), spliced into the fixture's
    /// `tendons.joints` as [`LAWS`] is (its file is outside rung AA.2's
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
         "point": [0.0, 0.0, 0.01], "mu": 0.1},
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

    /// [`JOINT_BODIES`]' ball's `tendons.joints[]` entry (rung AC.4, the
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
         "size": 0.01, "color": "#cc3333"},
        {"name": "latch", "kind": "magnet", "body_a": "Pinion", "point_a": [0, 0, 0],
         "body_b": "Slider", "point_b": [0, 0.001, 0],
         "table": [[0, 8], [0.001, 4], [0.003, 1], [0.006, 0]]},
        {"name": "pad", "kind": "bumper", "body_a": "Slider", "point_a": [0, 0, 0],
         "point_b": [0, 0, -0.011], "stiffness": 1000, "damping": 20, "rest_length": 0.01},
        {"name": "air", "kind": "damper", "body_a": "Slider", "point_a": [0, 0, 0],
         "body_b": "Pinion", "point_b": [0, 0, 1], "damping": 0.5},
        {"name": "stop", "kind": "bumper", "body_a": "Slider", "point_a": [0, 0, 0],
         "point_b": [0, 0, 0.02], "stiffness": 500, "preload": 0.5}
    ]"##;

    /// The display fields of rung AH.3 (1.23.0) the splices above do not
    /// carry, put on the fixture's own elements (its file is outside the
    /// rung's paths too): a cord's `width` on its first cord, a `wrap`'s
    /// `width` and `color` and a `drum`'s `length` and `color` on the
    /// rope's, and a stop's `depth` and `color` on its stop.
    const LOOKS: [(&str, &str, &str); 7] = [
        ("cable", "width", "0.003"),
        ("wrap", "width", "0.006"),
        ("wrap", "color", "\"#778899\""),
        ("drum", "length", "0.03"),
        ("drum", "color", "\"#445566\""),
        ("stop", "depth", "0.002"),
        ("stop", "color", "\"#ff0000\""),
    ];

    /// [`LOOKS`] put on the fixture's first cord, its first `wrap` and
    /// `drum` nodes and its first stop (rung AH.3), `top` the fixture's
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

    /// [`every_display_field`] with the tendon settings' `strict` (rung AI.3,
    /// 1.24.0) at its default: every field of the table.  Apart, so the fuzz
    /// root's display scene (`the_fuzz_roots_display_scene_is_every_field`),
    /// written from the display fields alone, stays at the display version.
    fn every_field() -> Json {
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
    fn the_page_shows_the_spring_and_its_version() {
        let page = reference(25.8);
        let fields: Vec<&str> = FIELDS
            .iter()
            .map(|x| x.path)
            .filter(|p| p.starts_with("tendons.springs[]."))
            .collect();
        // rung X.2 (1.14.0): the joint spring's three, `joint`, `rest` and `max_deflection`
        assert_eq!(fields.len(), 11 + 4 + 3, "{fields:?}");
        let at = page
            .find("## tendons.springs[]: linear springs")
            .expect("the springs' section");
        let section = &page[at..at + page[at..].find("\n## tendons.settings").unwrap()];
        for p in &fields {
            let row = format!("| `{}` |", name_of(p));
            assert!(section.contains(&row), "{p} is not in the section");
        }
        // (rung J.1 put the twist's version first in the sentence)
        assert!(page.contains(&format!(
            "{} (a scene that gives a spring's size or a colour), {} (a scene with a spring)",
            crate::APPEARANCE_SCENE_VERSION,
            crate::SPRING_SCENE_VERSION
        )));
        // rung F.3: each colour's row, in its section
        for p in ["bodies[].color", "tendons.cables[].color"] {
            assert!(FIELDS.iter().any(|x| x.path == p), "{p}");
        }
    }

    /// The page shows the twist (rung J.1, 1.9.0): its section after the
    /// nodes', each of its five fields in it (and rung K.2's `bears_on`), the
    /// node's row, the version a scene with one is written as, and the rule
    /// that places it.
    #[test]
    fn the_page_shows_the_twist_and_its_version() {
        let page = reference(25.8);
        let fields: Vec<&str> = FIELDS
            .iter()
            .map(|x| x.path)
            .filter(|p| section_of(p) == "tendons.cables[].nodes[].twist")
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
            .find("## tendons.cables[].nodes[].twist: a twisted segment")
            .expect("the twist's section");
        let section = &page[at..at + page[at..].find("\n## tendons.joints").unwrap()];
        for p in &fields {
            let row = format!("| `{}` |", name_of(p));
            assert!(section.contains(&row), "{p} is not in the section");
        }
        // the cylinder's three are bounded as a guide's numbers are
        for k in ["radius", "axis", "point"] {
            let x = FIELDS
                .iter()
                .find(|x| x.path == format!("tendons.cables[].nodes[].twist.{k}"))
                .unwrap();
            assert_eq!(x.limits, ["GUIDE"], "{k}");
            let guide = FIELDS
                .iter()
                .find(|x| x.path == format!("bodies[].guides[].{k}"))
                .unwrap();
            assert_eq!(x.ty, guide.ty, "{k}: the cylinder guide's type");
        }
        // (rung K.2 put the runner's version first in the sentence)
        assert!(page.contains(&format!(
            "{} (a scene with a twisted segment), {} (a scene that gives a spring's size or a \
             colour)",
            crate::TWIST_SCENE_VERSION,
            crate::APPEARANCE_SCENE_VERSION
        )));
        assert!(page.contains(&format!(
            "is written as version {} ({} with a runner or a `bears_on`).",
            crate::TWIST_SCENE_VERSION,
            crate::RUNNER_SCENE_VERSION
        )));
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
        let ty = row("tendons.cables[].nodes[].type");
        assert_eq!(ty.ty, words);
        for t in NODE_TYPES {
            assert!(
                ty.doc.contains(&format!("`{t}`")),
                "{t} is not in the row's words"
            );
        }
        for p in ["body", "point"] {
            let x = row(&format!("tendons.cables[].nodes[].{p}"));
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
    fn the_page_shows_the_runner_and_its_version() {
        let page = reference(25.8);
        let row = |p: &str| {
            let x = FIELDS
                .iter()
                .find(|x| x.path == p)
                .unwrap_or_else(|| panic!("{p}"));
            (need_text(x), x.ty)
        };
        assert_eq!(
            row("tendons.cables[].nodes[].guide"),
            ("none; required on a runner".to_string(), "string")
        );
        for p in [
            "tendons.cables[].nodes[].bears_on",
            "tendons.cables[].nodes[].twist.bears_on",
        ] {
            assert_eq!(row(p).0, "[] (bears on nothing)", "{p}");
        }
        let version = crate::RUNNER_SCENE_VERSION;
        for (section, next) in [
            (
                "## tendons.cables[].nodes[].bears_on[]: what a runner's pressure bears on",
                "\n## tendons.cables[].nodes[].twist:",
            ),
            (
                "## tendons.cables[].nodes[].twist.bears_on[]: what a sleeve's pressure bears on",
                "\n## tendons.joints",
            ),
        ] {
            let at = page.find(section).expect(section);
            let text = &page[at..at + page[at..].find(next).expect(next)];
            for k in ["cable", "node"] {
                assert!(text.contains(&format!("| `{k}` | ")), "{section}: {k}");
            }
            assert!(
                text.contains(&format!("written as version {version};")),
                "{section}"
            );
        }
        let nodes = page
            .find("## tendons.cables[].nodes[]: a cord's route")
            .expect("the nodes' section");
        let nodes = &page[nodes..];
        assert!(nodes.contains(&format!(
            "A scene with one is written as version {version}."
        )));
        // (rung U.2 put the coupling's version first in the sentence)
        assert!(page.contains(&format!(
            "{version} (a scene with a runner or a `bears_on`), {} (a scene with a twisted \
             segment)",
            crate::TWIST_SCENE_VERSION
        )));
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
    fn the_page_shows_the_coupling_and_its_version() {
        let page = reference(25.8);
        let fields: Vec<&str> = FIELDS
            .iter()
            .map(|x| x.path)
            .filter(|p| section_of(p) == "tendons.couplings[]")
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
                "color"
            ]
        );
        let at = page
            .find("## tendons.couplings[]: gears, racks and worms")
            .expect("the couplings' section");
        let section = &page[at..at + page[at..].find("\n## tendons.settings").unwrap()];
        for k in &fields {
            assert!(section.contains(&format!("| `{k}` |")), "{k}");
        }
        let version = crate::COUPLING_SCENE_VERSION;
        assert!(
            section.contains(&format!(
                "A scene with one is written as version {version}."
            )),
            "{section}"
        );
        assert!(page.contains(&format!(
            "{version} (a scene with a coupling), {} (a scene with a runner or a `bears_on`)",
            crate::RUNNER_SCENE_VERSION
        )));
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
    fn the_page_shows_the_pin_and_the_slot_and_their_version() {
        let page = reference(25.8);
        let version = crate::LOOP_SCENE_VERSION;
        for (section, title, want) in [
            (
                "tendons.pins[]",
                "## tendons.pins[]: pins that close a loop",
                &[
                    "name", "body_a", "point_a", "body_b", "point_b", "axis", "diameter",
                ][..],
            ),
            (
                "tendons.slots[]",
                "## tendons.slots[]: slots that close a loop",
                &[
                    "name",
                    "body_a",
                    "point_a",
                    "body_b",
                    "line_point",
                    "line_dir",
                    "axis",
                    "diameter",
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
            assert!(
                text.contains(&format!(
                    "A scene with one is written as version {version}."
                )),
                "{text}"
            );
        }
        assert!(page.contains(&format!(
            "{version} (a scene with a pin or a slot), {} (a scene with a coupling)",
            crate::COUPLING_SCENE_VERSION
        )));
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
    fn the_page_shows_the_screw_and_the_joint_spring_and_their_version() {
        let page = reference(25.8);
        let version = crate::SCREW_SCENE_VERSION;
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
        assert!(names("tendons.joints[]").contains(&"flank_angle"));
        for k in ["joint", "rest", "max_deflection"] {
            assert!(names("tendons.springs[]").contains(&k), "{k}");
        }
        for (title, k) in [
            ("## bodies[]: the parts", "pitch"),
            (
                "## tendons.joints[]: joint friction and limits",
                "flank_angle",
            ),
            ("## tendons.springs[]: linear springs", "joint"),
        ] {
            let at = page.find(title).expect(title);
            let end = page[at + 1..]
                .find("\n## ")
                .map_or(page.len(), |e| at + 1 + e);
            let text = &page[at..end];
            assert!(text.contains(&format!("| `{k}` |")), "{title}: {k}");
        }
        for section in ["bodies[]", "tendons.springs[]"] {
            let (_, _, words) = SECTIONS.iter().find(|(p, _, _)| *p == section).unwrap();
            assert!(
                words.contains(&format!(
                    "A scene with one is written as version {version}."
                )) || words.contains(&format!(
                    "A scene with a screw is written as version {version}."
                )),
                "{section}: {words}"
            );
        }
        for k in ["pitch", "joint"] {
            let f = FIELDS
                .iter()
                .find(|x| name_of(x.path) == k && x.doc.contains("version"))
                .unwrap();
            assert!(f.doc.contains(&format!("version {version}")), "{}", f.doc);
        }
        assert!(page.contains(&format!(
            "{version} (a scene with a screw or a joint spring), {} (a scene with \
             a pin or a slot)",
            crate::LOOP_SCENE_VERSION
        )));
        assert!(page.contains("a `screw` body has a `pitch` > 0 and a `hand`"));
        assert!(page.contains("a spring that names a `joint` (a joint spring)"));
    }

    /// The page shows the contact (rung Y.2, 1.15.0): its section after the
    /// stops', each of its six fields in it, the scenario's `contacts` row,
    /// the version a scene with one is written as (in the section's words,
    /// the field's and the page's first sentence) and the rule that names
    /// the four pairs and the two bounds.
    #[test]
    fn the_page_shows_the_contact_and_its_version() {
        let page = reference(25.8);
        let version = crate::CONTACT_SCENE_VERSION;
        let fields: Vec<&str> = FIELDS
            .iter()
            .map(|x| x.path)
            .filter(|p| section_of(p) == "scenario.contacts[]")
            .map(name_of)
            .collect();
        assert_eq!(
            fields,
            [
                "name", "body_a", "guide_a", "body_b", "guide_b", "mu", "color"
            ]
        );
        let at = page
            .find("## scenario.contacts[]: patches that touch")
            .expect("the contacts' section");
        assert!(
            page[..at].contains("## scenario.stops[]: faces that meet"),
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
            .find(|(p, _, _)| *p == "scenario.contacts[]")
            .unwrap();
        assert!(
            words.contains(&format!(
                "A scene with one is written as version {version}."
            )),
            "{words}"
        );
        for (_, _, pair) in crate::CONTACT_PAIRS {
            assert!(words.contains(pair.words()), "{}", pair.words());
        }
        let f = FIELDS
            .iter()
            .find(|x| x.path == "scenario.contacts")
            .unwrap();
        assert!(f.doc.contains(&format!("version {version}")), "{}", f.doc);
        // rung Z.2: the law's version comes first since, the contact's after it
        assert!(page.contains(&format!(
            "{version} (a scene with a contact), {} (a scene with a screw or a joint spring)",
            crate::SCREW_SCENE_VERSION
        )));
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
    fn the_page_shows_the_law_and_its_version() {
        let page = reference(25.8);
        let version = crate::LAW_SCENE_VERSION;
        let fields: Vec<&str> = FIELDS
            .iter()
            .map(|x| x.path)
            .filter(|p| section_of(p) == "tendons.laws[]")
            .map(name_of)
            .collect();
        assert_eq!(
            fields,
            [
                "name", "body_a", "body_b", "profile", "sense", "period", "interp", "point", "mu"
            ]
        );
        let at = page
            .find("## tendons.laws[]: laws between two joints")
            .expect("the laws' section");
        assert!(
            page[..at].contains("## tendons.slots[]: slots that close a loop"),
            "after the slots"
        );
        let end = page[at + 1..]
            .find("\n## ")
            .map_or(page.len(), |e| at + 1 + e);
        for k in &fields {
            assert!(page[at..end].contains(&format!("| `{k}` |")), "{k}");
        }
        assert!(page.contains("| `laws` | list of objects | [] |"));
        let (_, _, words) = SECTIONS
            .iter()
            .find(|(p, _, _)| *p == "tendons.laws[]")
            .unwrap();
        assert!(
            words.contains(&format!(
                "A scene with one is written as version {version}."
            )),
            "{words}"
        );
        for w in crate::tendons::LAW_SENSES
            .iter()
            .chain(crate::tendons::LAW_INTERPS.iter())
        {
            assert!(words.contains(&format!("`\"{w}\"`")), "{w}: {words}");
        }
        // rung AA.2: the pin's version comes first since, the law's after it
        assert!(page.contains(&format!(
            "{version} (a scene with a law), {} (a scene with a contact)",
            crate::CONTACT_SCENE_VERSION
        )));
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
    fn the_page_shows_the_joints_pin_and_its_version() {
        let page = reference(25.8);
        let version = crate::PIN_SCENE_VERSION;
        let fields: Vec<&str> = FIELDS
            .iter()
            .map(|x| x.path)
            .filter(|p| section_of(p) == "tendons.joints[].pin")
            .map(name_of)
            .collect();
        assert_eq!(
            fields,
            ["radius", "material", "break_load", "safety_factor"]
        );
        let joints = page
            .find("## tendons.joints[]: joint friction and limits")
            .expect("the joints' section");
        let at = page
            .find("## tendons.joints[].pin: the joint's pin")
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
        let (_, _, words) = SECTIONS
            .iter()
            .find(|(p, _, _)| *p == "tendons.joints[]")
            .unwrap();
        assert!(
            words.contains(&format!(
                "A scene with either is written as version {version}."
            )),
            "{words}"
        );
        // rung AB.2: the belt's version comes first since, the pin's after it
        assert!(page.contains(&format!(
            "{version} (a scene with a joint's `pin` or `pin_radius`), {} (a scene with a law)",
            crate::LAW_SCENE_VERSION
        )));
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
    fn the_page_shows_the_belt_and_its_version() {
        let page = reference(25.8);
        let version = crate::BELT_SCENE_VERSION;
        let section = |title: &str| {
            let at = page.find(title).unwrap_or_else(|| panic!("{title}"));
            let end = page[at + 1..]
                .find("\n## ")
                .map_or(page.len(), |e| at + 1 + e);
            &page[at..end]
        };
        let cords = section("## tendons.cables[]: the cords");
        assert!(cords.contains("| `closed` | boolean | false |"), "{cords}");
        let nodes = section("## tendons.cables[].nodes[]: a cord's route");
        assert!(nodes.contains("| `teeth` | boolean | false |"), "{nodes}");
        let (_, _, words) = SECTIONS
            .iter()
            .find(|(p, _, _)| *p == "tendons.cables[]")
            .unwrap();
        assert!(
            words.contains(&format!(
                "A scene with either field is written as version {version}."
            )),
            "{words}"
        );
        assert!(words.contains("`\"slack\": 0`"), "{words}");
        assert!(page.contains(&format!(
            "{version} (a scene with a cord's `closed` or a wrap's `teeth`), {} (a scene with a \
             joint's `pin` or `pin_radius`)",
            crate::PIN_SCENE_VERSION
        )));
        let f = FIELDS.iter().find(|x| x.path == "involve_scene").unwrap();
        // (rung AC.2 put the joint of more than one coordinate's version after it)
        assert!(
            f.doc.contains(&format!(
                "one with a cord's `closed` or a wrap's `teeth` as {version},"
            )),
            "{}",
            f.doc
        );
        let rule = crate::validate::RULES
            .iter()
            .find(|r| r.starts_with("a `closed` tendon cable"))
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

    /// The page shows the joints of more than one coordinate (rung AC.2,
    /// 1.19.0): the kinds in the bodies' section with their coordinates,
    /// the body's `point`, `axis_a` and `axis_b` and the drive's `on` in
    /// their tables with their bounds, the version a scene with one is
    /// written as (at the head of the writer's sentence and in the version
    /// field's), and the rules that hold them.
    #[test]
    fn the_page_shows_the_joints_of_more_than_one_coordinate_and_their_version() {
        let page = reference(25.8);
        let version = crate::BALL_SCENE_VERSION;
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
        assert!(
            words.contains(&format!("A scene with one is written as version {version}")),
            "{words}"
        );
        // rung AD.2: the force law's version comes first since, the joint's after it
        assert!(page.contains(&format!(
            "{version} (a scene with a joint of more than one coordinate"
        )));
        let f = FIELDS.iter().find(|x| x.path == "involve_scene").unwrap();
        assert!(
            f.doc.contains(&format!(
                "a drive's `on` or a `free` body beside `tendons` as {version},"
            )),
            "{}",
            f.doc
        );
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
    fn the_page_shows_the_force_laws_and_their_version() {
        let page = reference(25.8);
        let version = crate::FORCE_SCENE_VERSION;
        let fields: Vec<&str> = FIELDS
            .iter()
            .map(|x| x.path)
            .filter(|p| section_of(p) == "tendons.forces[]")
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
                "color"
            ]
        );
        let at = page
            .find("## tendons.forces[]: magnets, dampers and bumpers")
            .expect("the force laws' section");
        assert!(
            page[..at].contains("## tendons.laws[]: laws between two joints"),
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
        let (_, _, words) = SECTIONS
            .iter()
            .find(|(p, _, _)| *p == "tendons.forces[]")
            .unwrap();
        assert!(
            words.contains(&format!(
                "A scene with one is written as version {version}."
            )),
            "{words}"
        );
        let kind = FIELDS
            .iter()
            .find(|x| x.path == "tendons.forces[].kind")
            .unwrap();
        for w in crate::tendons::FORCE_KINDS {
            assert!(words.contains(&format!("`{w}`")), "{w}: {words}");
            assert!(
                kind.doc.contains(&format!("`\"{w}\"`")),
                "{w}: {}",
                kind.doc
            );
        }
        assert!(page.contains(&format!(
            "{version} (a scene with a force law), {} (a scene with a joint",
            crate::BALL_SCENE_VERSION
        )));
        let f = FIELDS.iter().find(|x| x.path == "involve_scene").unwrap();
        assert!(
            f.doc
                .contains(&format!("a force law (`tendons.forces`) as {version},")),
            "{}",
            f.doc
        );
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
        // each display field is looked for in the old writer's text (rung AN.5), the layout this
        // table names its lists in until AN.7 regenerates it; the fuzz root is the same scene as
        // Involve writes it, version 19 (rung AN.6: `Scene::to_json`, which keeps every element,
        // where `involve migrate` would drop the sheath's stay and the display fields it carries)
        let sc = read(&doc).unwrap();
        let written = crate::legacy::written(&sc).unwrap();
        let current = sc.to_json();
        let gives = |list: &str, key: &str| {
            let w = loads(&written).unwrap();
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
            assert!(gives("tendons.cables", k), "a node's {k}: not given");
        }
        for k in crate::DISPLAY_BODY_FIELDS {
            assert!(gives("bodies", k), "a body's {k}: not given");
        }
        assert!(gives("tendons.couplings", "pitch_radius_a"));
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

    /// The versions in words (rung E.3): the rule's line and the version
    /// field's text say what [`crate::READ_VERSIONS`] holds, so a version
    /// added to the list fails here until the words follow it.
    #[test]
    fn the_versions_in_words_are_the_readers() {
        let words = crate::read_versions_words();
        let all: Vec<String> = crate::READ_VERSIONS
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(
            words,
            format!(
                "{} or {}",
                all[..all.len() - 1].join(", "),
                crate::STRICT_SCENE_VERSION
            )
        );
        assert!(
            crate::validate::RULES[0].contains(&words),
            "{}",
            crate::validate::RULES[0]
        );
        let f = FIELDS.iter().find(|x| x.path == "involve_scene").unwrap();
        assert!(f.doc.contains(&format!("{words} (")), "{}", f.doc);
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

    fn read(doc: &Json) -> Result<Scene, crate::SceneError> {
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
        seen.extend(read_fixture);
        for p in committed_scenes() {
            let text = std::fs::read_to_string(&p).unwrap();
            let Ok(doc) = loads(&text) else { continue };
            let (r, read) = crate::read::record(|| read(&doc));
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
        for section in ["bodies[]", "cables[]", "drives[]", "scenario", "solver"] {
            let want: Vec<&str> = table_of(section).unwrap().iter().map(|(n, _)| *n).collect();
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
                ("tendon".to_string(), "tendons"),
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
        for (n, _) in LIMITS {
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
                        // `twist.radius` under `tendons.cables[].nodes[]`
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
    /// need it given (a stop naming a guide), in a docs example; and each
    /// `VERSION_ALIASES` value is taken as the version.
    #[test]
    fn the_schemas_extra_forms_are_the_readers() {
        use crate::schema::{LEFT_OUT_AS, TRUTH_READ, VERSION_ALIASES};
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
        for t in VERSION_ALIASES {
            assert!(
                taken("involve_scene", &loads(t).unwrap()),
                "version {t}: refused"
            );
        }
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
