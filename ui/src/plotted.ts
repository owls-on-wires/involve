// Every array tendon.npz holds, and what the viewer does with it (rung
// F.6, 1.7.0: the batch's test (b), the peer rule's output half).
//
// Why.  1.6.0 wrote a spring's force and length into tendon.npz and
// nothing under ui/src read them: a spring could not be plotted or
// exported where a cord's tension could, and no test said so.  Each array
// is now in one of two tables: `PLOTTED`, the plot quantity (plot.ts,
// `Quantity`'s kind) that shows it, or `NOT_PLOTTED`, with the reason it
// is not.  `crates/involve/tests/outputs.rs` reads both from this file's
// text and fails on an array of the output crate's own lists
// (`involve_output::tendon::FIELDS`, `SPRING_FIELDS` and, since rung J.4
// of 1.9.0, `TWIST_FIELDS`, plotted since rung J.7) in neither, or a
// name here that is no array; `plotted.test.ts` holds `PLOTTED`'s kinds to
// what `quantityOptions` offers.  So the next kind's arrays (a torsion
// spring's, a damper's) cannot enter tendon.npz unseen.
//
// The form is read by a test that has no TypeScript parser: each table an
// object literal, one `name: value,` a line, closed by `}` at the start
// of a line.  Keep it so.

import type { Quantity } from "./plot";

/** An array the plot shows, and the quantity that shows it.  A cord's
 *  tension is read from the frames (each segment's, the most along the
 *  cord: the same numbers, as float32); a body's coordinate and speed
 *  from its poses, the speed at the run's ends the solver's rate (`v`,
 *  readout.ts); a drive, a stop's force, a spring's force and length and
 *  (rung J.7, 1.9.0) a twisted segment's twist angle and helix length
 *  from `/api/turns` (`joints=1`, `springs=1`, `twists=1`), the file's own
 *  numbers. */
export const PLOTTED = {
  tension: "tension",
  q: "coordinate",
  v: "speed",
  drive: "drive",
  stop_force: "stop",
  spring_force: "spring_force",
  spring_length: "spring_length",
  twist_angle: "twist_angle",
  twist_length: "twist_length",
} as const satisfies Record<string, Quantity["kind"]>;

/** An array the plot does not show, and why. */
export const NOT_PLOTTED: Readonly<Record<string, string>> = {
  t: "the time: the plot's horizontal axis and the timeline's, not a quantity over it",
  s: "a via's or a wrap's arc position along its cord: a node's, and the viewer has no node to choose; the cord is drawn through it",
  slide: "how far a cord has slid at a via or a wrap, a belt's slip over its pulley included (rung AB.7; AB's ruling 8 (a): this column carries it): a node's, and the viewer has no node to choose; a belt's slip is its route_slip event, its dot at the pulley",
  length: "a cord segment's length: the plot shows one value a cord (its tension, the largest along it), and a segment is not an element the viewer names",
  rest: "a cord segment's rest length: a segment's, as for length",
  theta: "each node's turn: what the cord's wraps are drawn with (/api/turns), a shape, not a reading",
  wound: "the length wound on each drum: what a drum's coils are drawn with (/api/turns), a shape, not a reading",
  stop_gap: "a stop's gap: the bodies' poses show it in the view; the plot shows the stop's force, the reading a stop is judged by",
  friction: "a joint friction row's force: a row (meta.friction's body|parent) is no element the viewer lists or chooses",
  energy: "the run's energy record: the whole mechanism's bookkeeping, read for analysis (docs/outputs.md, Reading the balance), not an element's quantity",
};

/** A runner's arrays (rung K.6's `RUNNER_FIELDS`, 1.10.0) and the plot
 *  quantity that shows each (rung K.8; the owner's ruling (a) on K.8's
 *  question 4: plotted per runner and exported), from `/api/turns`
 *  (`runners=1`), the file's own numbers.  A table of their own, not rows
 *  of `PLOTTED`: crates/involve/tests/outputs.rs reads `PLOTTED` against
 *  `FIELDS`, `SPRING_FIELDS` and `TWIST_FIELDS` only (it does not read
 *  `RUNNER_FIELDS` yet, outside rung K.8's paths), so a runner's array in
 *  `PLOTTED` would read there as no array of tendon.npz.  plotted.test.ts
 *  holds this table to `RUNNER_FIELDS`' own text and to what
 *  `quantityOptions` offers. */
export const RUNNER_PLOTTED = {
  runner_z: "runner_z",
  runner_friction: "runner_friction",
  runner_normal: "runner_normal",
} as const satisfies Record<string, Quantity["kind"]>;

/** A coupling's arrays (rung U.5's `COUPLING_FIELDS`, 1.12.0) and the
 *  plot quantity that shows each (rung U.7: plotted per coupling and
 *  exported, the spring's peer surfaces), from `/api/turns`
 *  (`couplings=1`), the file's own numbers.  A table of their own, as
 *  the runners' is and for its reason: crates/involve/tests/outputs.rs
 *  reads `PLOTTED` against `FIELDS`, `SPRING_FIELDS` and `TWIST_FIELDS`
 *  only.  plotted.test.ts holds this table to `COUPLING_FIELDS`' own text
 *  and to what `quantityOptions` offers. */
export const COUPLING_PLOTTED = {
  coupling_force: "coupling_force",
  coupling_d: "coupling_d",
  coupling_loss: "coupling_loss",
} as const satisfies Record<string, Quantity["kind"]>;

/** A pin's and a slot's arrays (rung W.3/W.4's `REACTION_FIELDS`,
 *  1.13.0) and the plot quantity that shows each (rung W.7: plotted per
 *  component and exported, the spring's peer surfaces), from `/api/turns`
 *  (`pins=1`), the file's own numbers.  A table of its own for the
 *  couplings' reason: crates/involve/tests/outputs.rs reads `PLOTTED`
 *  against `FIELDS`, `SPRING_FIELDS` and `TWIST_FIELDS` only.
 *  plotted.test.ts holds this table and `PIN_NOT_PLOTTED` to
 *  `REACTION_FIELDS`' and `PIN_FIELDS`' own text and to what
 *  `quantityOptions` offers. */
export const PIN_PLOTTED = {
  pin_reaction: "pin_reaction",
  slot_reaction: "slot_reaction",
} as const satisfies Record<string, Quantity["kind"]>;

/** A pin's array the plot does not show, and why (rung W.7). */
export const PIN_NOT_PLOTTED: Readonly<Record<string, string>> = {
  pin_force: "each loop's force in the world, the sum of its components along its normals: /api/turns sends the components and the normals (W.6), which the plot shows, not the sum",
};

/** A screw's and a joint spring's arrays (rung X.3's `SCREW_FIELDS` and
 *  `JOINT_SPRING_FIELDS`, 1.14.0) and the plot quantity that shows each
 *  (rung X.7: plotted and exported, the slide's and the spring's peer
 *  surfaces), from `/api/turns` (`screws=1`, `joint_springs=1`), the
 *  file's own numbers.  A table of its own for the couplings' reason;
 *  plotted.test.ts holds it to `SCREW_FIELDS`' and `JOINT_SPRING_FIELDS`'
 *  own text and to what `quantityOptions` offers. */
export const SCREW_PLOTTED = {
  screw_turn: "screw_turn",
  screw_torque: "screw_torque",
  joint_spring_moment: "joint_spring_moment",
  joint_spring_q: "joint_spring_q",
} as const satisfies Record<string, Quantity["kind"]>;

/** A contact's arrays (rung Y.6's `CONTACT_FIELDS`, 1.15.0) and the plot
 *  quantity that shows each (rung Y.8: plotted and exported, the spring's
 *  peer surfaces), from `/api/turns` (`contacts=1`), the file's own
 *  numbers: its normal force and gap as they are, its friction (a world
 *  vector) as the vector's size, the one value a frame a plot strip
 *  holds.  A table of its own for the couplings' reason; plotted.test.ts
 *  holds it and `CONTACT_NOT_PLOTTED` to `CONTACT_FIELDS`' own text and
 *  to what `quantityOptions` offers. */
export const CONTACT_PLOTTED = {
  contact_normal: "contact_normal",
  contact_friction: "contact_friction",
  contact_gap: "contact_gap",
} as const satisfies Record<string, Quantity["kind"]>;

/** A contact's array the plot does not show, and why (rung Y.8). */
export const CONTACT_NOT_PLOTTED: Readonly<Record<string, string>> = {
  contact_point: "each contact's point in the world: a place, not a reading over time; the view draws the contact's mark there each frame it is closed, and its events' dots",
};

/** A law's arrays (rung Z.3's `LAW_FIELDS` and Z.5's
 *  `LAW_FRICTION_FIELDS`, 1.16.0) and the plot quantity that shows each
 *  (rung Z.7: plotted and exported, the contact's peer surfaces), from
 *  `/api/turns` (`laws=1`), the file's own numbers: its force on
 *  `body_b`'s coordinate, its gap and its friction at the point.  A table
 *  of its own for the couplings' reason; plotted.test.ts holds it and
 *  `LAW_NOT_PLOTTED` to the output crate's lists' own text and to what
 *  `quantityOptions` offers. */
export const LAW_PLOTTED = {
  law_force: "law_force",
  law_gap: "law_gap",
  law_friction: "law_friction",
} as const satisfies Record<string, Quantity["kind"]>;

/** A law's arrays the plot does not show, and why (rung Z.7). */
export const LAW_NOT_PLOTTED: Readonly<Record<string, string>> = {
  law_reaction: "the law's force on body_a's coordinate, its force on body_b's through the table's slope: /api/turns?laws=1 answers the force on body_b, the follower's, which the view names and colours by",
  law_opens: "a count of the follower's lift-offs up to each frame, not a reading of the law: each is a law_open event in the events list, its dot at the follower's point",
  law_closes: "a count of the follower's landings (the pawl's clicks) up to each frame: each is a law_close event in the events list, with its tooth",
};

/** The joints' reactions (rung AA.3's `JOINT_REACTION_FIELDS`, 1.17.0)
 *  and the plot quantity that shows each (rung AA.7: plotted per body and
 *  exported, the cord's tension's and the contact's peer surfaces), from
 *  `/api/turns` (`reactions=1`, rung AA.6), the file's own numbers: each
 *  world vector at its size, the one value a frame a strip holds, as a
 *  contact's friction is.  A table of its own for the couplings' reason;
 *  plotted.test.ts holds it to `JOINT_REACTION_FIELDS`' own text and to
 *  what `quantityOptions` offers. */
export const REACTION_PLOTTED = {
  reaction_force: "reaction_force",
  reaction_moment: "reaction_moment",
} as const satisfies Record<string, Quantity["kind"]>;

/** A body of more than one coordinate's columns of `q` and `v` (rung
 *  AC.7's n adjacent columns, named by `meta.coords`, 1.19.0) and the plot
 *  quantity that shows each (rung AC.9: each coordinate and its rate
 *  plotted and exported, the hinge's peer surfaces), from `/api/turns`
 *  (`coords=1`, rung AC.8), the file's own numbers.  `q` and `v` are rows
 *  of `PLOTTED` too, a one-coordinate body's coordinate and speed read
 *  from its poses; a body of several has no one angle or travel the poses
 *  give, so its columns are read from the file, a quantity a coordinate.
 *  A table of its own for the couplings' reason; plotted.test.ts holds it
 *  to `PLOTTED`'s rows and to what `quantityOptions` offers. */
export const COORDS_PLOTTED = {
  q: "coord",
  v: "coord_rate",
} as const satisfies Record<string, Quantity["kind"]>;

/** A force law's arrays (rung AD.4's `FORCE_FIELDS`, 1.20.0) and the plot
 *  quantity that shows each (rung AD.7: plotted and exported, the spring's
 *  peer surfaces), from `/api/turns` (`forces=1`), the file's own numbers:
 *  its force along its line (a pull positive) and its length between its
 *  points.  A table of its own for the couplings' reason; plotted.test.ts
 *  holds it to the output crate's list's own text and to what
 *  `quantityOptions` offers.  Every array of a force law is plotted: none
 *  is left out. */
export const FORCE_PLOTTED = {
  force_law_force: "force_law_force",
  force_law_length: "force_law_length",
} as const satisfies Record<string, Quantity["kind"]>;
