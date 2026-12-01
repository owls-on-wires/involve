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
// of 1.9.0, `TWIST_FIELDS`) in neither, or a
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
 *  readout.ts); a drive, a stop's force and a spring's force and length
 *  from `/api/turns` (`joints=1`, `springs=1`), the file's own numbers. */
export const PLOTTED = {
  tension: "tension",
  q: "coordinate",
  v: "speed",
  drive: "drive",
  stop_force: "stop",
  spring_force: "spring_force",
  spring_length: "spring_length",
} as const satisfies Record<string, Quantity["kind"]>;

/** An array the plot does not show, and why. */
export const NOT_PLOTTED: Readonly<Record<string, string>> = {
  t: "the time: the plot's horizontal axis and the timeline's, not a quantity over it",
  s: "a via's or a wrap's arc position along its cord: a node's, and the viewer has no node to choose; the cord is drawn through it",
  slide: "how far a cord has slid at a via or a wrap: a node's, and the viewer has no node to choose",
  length: "a cord segment's length: the plot shows one value a cord (its tension, the largest along it), and a segment is not an element the viewer names",
  rest: "a cord segment's rest length: a segment's, as for length",
  theta: "each node's turn: what the cord's wraps are drawn with (/api/turns), a shape, not a reading",
  wound: "the length wound on each drum: what a drum's coils are drawn with (/api/turns), a shape, not a reading",
  stop_gap: "a stop's gap: the bodies' poses show it in the view; the plot shows the stop's force, the reading a stop is judged by",
  friction: "a joint friction row's force: a row (meta.friction's body|parent) is no element the viewer lists or chooses",
  energy: "the run's energy record: the whole mechanism's bookkeeping, read for analysis (docs/outputs.md, Reading the balance), not an element's quantity",
  twist_angle: "a twisted segment's twist angle: not yet plotted; rung J.7 of 1.9.0 makes it a plot quantity and a CSV column, after the viewer draws the twisted tube (J.5, J.6)",
  twist_length: "a twisted segment's helix length: not yet plotted; rung J.7 of 1.9.0 makes it a plot quantity and a CSV column, after the viewer draws the twisted tube (J.5, J.6)",
};
