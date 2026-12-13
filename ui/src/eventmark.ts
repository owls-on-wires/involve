// An event placed in 3-D (rung M.2, 1.2.0; the minimum list's "an
// event's place marked in the 3-D view", walks 3, 5 and 6: the shipped
// faults run's events marked nothing in 3-D).  Pure: main.ts asks what an
// event names, viewer.ts draws the mark while the event is chosen.
//
// What an event names.  events.csv's `where` is `cable/body`, either part
// absent (crates/monitors), and its values may name a place on the cord:
// `segment` (cable_overload, route_through_body), `node` (route_unwrap,
// route_fold), both (route_run_out: the segment and the node it ran out
// at) or `particle` (a particle run's pin_ratio).  The server splits
// `where` by the scene's names into `cable` and `body`; a tendon run's
// cords are not the scene's top-level cables, so its `cable` is null, and
// since rung M.4a the server names its cord in `cord` (`/api/events?
// cords=1`).  Without it (an answer asked without the parameter) the cord
// is found here by the run's own cord names among `where`'s parts, as the
// server finds the body.
//
// Which is marked: the place on the cord when the event names one - the
// segment's drawn span, the node's arc (a wrap, a via's fillet, a drum's
// turns) or its point where nothing is drawn round it (a via's corner, a
// cord drawn through its points), the particle's point - and the body when
// the event names one, unless it is the node's own body (a cord through a
// wall: the span and the wall; a stop the run does not list: its body
// (rung AH.1: one it lists, its dot, below); a wrap come off its
// post: the arc alone, the post being where it is; a segment run out at a
// node, rung S.1: the segment sleeved alone, the node's body being where
// the segment ends).
//
// A segment's index.  The tendon mode numbers a cord's segments by its
// route's nodes: segment j runs from node j to node j + 1 (crates/tendon,
// a span's `j`).  The frames' polyline holds a point for an end, a via and
// a drum's take-off and three for a wrap (its tangent points and its
// marker: PROTOCOL.md), so where the cord is drawn through its points
// segment j is the polyline's segment from node j's last point.  A
// particle cord's segment is its polyline's.
//
// A twisted segment (rung J.7, 1.9.0).  A cord's segment may be twisted
// (`/api/nodes?twists=1`): its line is the helix between its two nodes,
// which the frames' polyline holds point by point (the ladder's stroke: 121
// points for a cord of two `end` nodes), and the viewer draws it as a tube
// (twist.ts).  An event on that segment (its `twist_slack`, the fabric
// bunching; a `cable_overload` on it) names the twisted segment too
// (`twist`), and the mark is the tube's (viewer.ts sleeves its wall) and
// the whole helix's: by the nodes' count the segment is the polyline's
// first chord alone (nodePoints), 1 of the ladder's 120.  The first release
// twists only a cord of two `end` nodes (PROTOCOL.md), so the twisted
// segment is every chord of its cord's polyline.  Since rung K.8 (1.10.0)
// a sleeve is a route of twisted segments over runners: its polyline is
// each segment's helix in turn, every runner a vertex of it, so an event on
// one segment sleeves that segment's chords alone, between its runners'
// vertices (viewer.ts, runner.ts `segmentChords`).
//
// A runner (rung K.8).  An event on a runner (`runner_end`: the runner at
// its track's end, with its `node`) names the runner (`runner`, its index
// in runner.ts `runnersOf`'s list), and its dot is drawn at the runner's
// place at the frame shown, which the solve moves along its guide: the
// polyline holds no point a node for a sleeve, so the node's point there
// (`markedPoint`) would be some other point of the helix.

// A coupling (rung U.7, 1.12.0).  `coupling_band` (a reversal crossing
// the backlash's band) names its coupling in `values.coupling` and its
// driven body in `where`; the mark is the coupling's (`coupling`, its
// index in `/api/nodes?couplings=1`'s list), its dot drawn where its teeth
// mesh at the frame shown (coupling.ts meshPoint), and the body is not
// boxed: the dot says where.

// A pin or a slot (rung W.7, 1.13.0).  `loop_singular` (a closed loop at a
// singular pose) names its loop's pins and slots in `values.pins`, joined
// by `|`, and the first's body_a in `where`; the mark is the first one's
// the run lists (`pin`, its index in pin.ts pinsOf's list: the pins then
// the slots), its dot drawn at its joined point at the frame shown (pin.ts
// pinAt), and the body is not boxed: the dot says where.

import type { NodeInfo, RunEvent } from "./api";
import { singularPin } from "./pin";
import { jointSpringOfEvent } from "./jointspring";
import { contactOfEvent } from "./contact";
import { lawOfEvent } from "./law";
import { forceOfEvent } from "./forcelaw";
import { stopOfEvent } from "./stop";

// The regularized fallback (rung AI.4, 1.24.0's item 2).
// `friction_regularized` (the run's first step solved with every friction
// row regularized, crates/cli's `soft_event`) names the row it softened:
// a contact's in `values.contact`, a law's in `values.law`, a coupling's
// loss in `values.coupling`, each marked as that element's own events are
// (its dot at the contact point, the follower's point, the mesh), the
// body not boxed; a joint's friction names no element, and its body
// (`where`) is boxed, as a joint's events are.

// A force law (rung AD.7, 1.20.0).  `magnet_release` and `bumper_strike`
// (rung AD.5) name the force law in `values.force_law` and its body_a in
// `where`; the mark is the force law's (`force`, its index in forcelaw.ts
// forcesOf's list), its dot drawn at its glyph's own place at the frame
// shown (forcelaw.ts ForceGlyph.dot: a magnet's gap's middle, a bumper's
// pad face), and the body is not boxed: the dot says where.

// A stop (attempt 3 of rung AH.1, 1.23.0).  `joint_past_stop` names its
// stop in `values.stop` (the solver's `A.fa|B.fb`, `/api/nodes?stops=1`'s
// name) and its body_b in `where`; the mark is the stop's (`stop`, its
// index in stop.ts stopsOf's list), its dot drawn at face a's centre placed
// by body_a's pose at the frame shown (stop.ts stopDot), and the body is
// not boxed: the dot says where.  A `stop` the run does not list (its
// stops refused) marks the body, as before 1.23.0.

// A belt (rung AB.7, 1.18.0).  A closed cord's segments are as many as
// its nodes: segment j runs from node j to node j + 1, the last from node
// n - 1 back to node 0 (PROTOCOL.md, "A belt"), so an event on the closing
// segment is marked by its span (`MarkNames.closed`).  Its slip at a
// pulley, `route_slip` (rung AB.4), names the wrap's `node` and its body
// in `where`: marked as `route_unwrap` is, by the node's arc, the body not
// boxed, and (`pulley`) a dot at the wrap's marker point besides, where
// the belt slides over the pulley: the law's, contact's and coupling's
// events each have a dot where they happen, and a slip is at its pulley.

// A law (rung Z.7, 1.16.0).  `law_open`, `law_close` and `law_past` (rung
// Z.5) name the law in `values.law` and its body_b in `where`; the mark is
// the law's (`law`, its index in law.ts lawsOf's list), its dot drawn at
// the follower's point at the frame shown (`point` on body_b placed by its
// pose), and the body is not boxed: the dot says where.

// A contact (rung Y.8, 1.15.0).  `contact_close`, `contact_open` and
// `contact_past` (rung Y.6) name the contact in `values.contact` and its
// body_a in `where`; the mark is the contact's (`contact`, its index in
// contact.ts contactsOf's list), its dot drawn at its contact point at the
// frame shown (tendon.npz's `contact_point`, the run's own, open or
// closed), and the body is not boxed: the dot says where.

// A joint spring (rung X.7, 1.14.0).  `spring_travel` on a joint spring
// (rung X.5: its joint's q past its rest by more than its
// `max_deflection`) names it in `values.spring` and its body in `where`;
// the mark is the joint spring's (`jointSpring`, its index in
// jointspring.ts jointSpringsOf's list), its dot drawn at its coil's centre
// (the joint's axis point placed by the body's pose at the frame shown),
// and the body is not boxed: the dot says where.
import type { Place } from "./rope";

/** What an event names, by index into the run's bodies and cords. */
export interface EventMark {
  /** A body to mark (a box round it), or null. */
  body: number | null;
  /** The cord the event is on, or null. */
  cable: number | null;
  /** The cord's segment (by the route's nodes for a tendon cord, else the
   *  polyline's), or null. */
  segment: number | null;
  /** A node of the cord's route, or null. */
  node: number | null;
  /** A point of the cord's polyline (a particle), or null. */
  point: number | null;
  /** The twisted segment the event is on (its index in `/api/nodes?
   *  twists=1`'s list), where the cord's segment it names is twisted;
   *  absent otherwise (rung J.7). */
  twist?: number;
  /** The runner the event is on (its index in runner.ts `runnersOf`'s
   *  list), where the node it names is a runner; absent otherwise (rung
   *  K.8). */
  runner?: number;
  /** The coupling the event is on (its index in `/api/nodes?couplings=1`'s
   *  list), where the event names one by its `coupling` value; absent
   *  otherwise (rung U.7). */
  coupling?: number;
  /** The pin or slot the event is on (its index in pin.ts pinsOf's list),
   *  where a `loop_singular` names one the run lists; absent otherwise
   *  (rung W.7). */
  pin?: number;
  /** The joint spring the event is on (its index in jointspring.ts
   *  jointSpringsOf's list), where a `spring_travel` names one the run
   *  lists; absent otherwise (rung X.7). */
  jointSpring?: number;
  /** The contact the event is on (its index in contact.ts contactsOf's
   *  list), where a contact's event names one the run lists; absent
   *  otherwise (rung Y.8). */
  contact?: number;
  /** The law the event is on (its index in law.ts lawsOf's list), where a
   *  law's event names one the run lists; absent otherwise (rung Z.7). */
  law?: number;
  /** The force law the event is on (its index in forcelaw.ts forcesOf's
   *  list), where a force law's event names one the run lists; absent
   *  otherwise (rung AD.7). */
  force?: number;
  /** The stop the event is on (its index in stop.ts stopsOf's list), where
   *  a `joint_past_stop` names one the run lists; absent otherwise (rung
   *  AH.1). */
  stop?: number;
  /** A belt's slip at its pulley (rung AB.7: `route_slip` on a wrap): its
   *  dot drawn at the wrap's marker point as well as its arc sleeved;
   *  absent otherwise. */
  pulley?: true;
}

/** The run's names an event is matched against: its bodies' and cords'
 *  names, each cord's first particle in the trajectory (null: none) and
 *  each cord's nodes (null: a particle cord). */
export interface MarkNames {
  bodies: readonly string[];
  cables: readonly string[];
  starts: readonly (number | null)[];
  nodes: readonly (readonly NodeInfo[] | null)[];
  /** The run's twisted segments (rung J.7): each one's cord and segment,
   *  in `/api/nodes?twists=1`'s order; none where the run has none. */
  twists?: readonly { cable_index: number; segment: number }[];
  /** The run's runners (rung K.8): each one's cord and node, in runner.ts
   *  `runnersOf`'s order; none where the run has none. */
  runners?: readonly { cable_index: number; node: number }[];
  /** The run's couplings' names (rung U.7), in `/api/nodes?couplings=1`'s
   *  order; none where the run has none. */
  couplings?: readonly string[];
  /** The run's pins' and slots' names (rung W.7), in pin.ts pinsOf's
   *  order; none where the run has none. */
  pins?: readonly string[];
  /** The run's joint springs' names (rung X.7), in jointSpringsOf's
   *  order; none where the run has none. */
  jointSprings?: readonly string[];
  /** The run's contacts' names (rung Y.8), in contactsOf's order; none
   *  where the run has none. */
  contacts?: readonly string[];
  /** The run's laws' names (rung Z.7), in lawsOf's order; none where the
   *  run has none. */
  laws?: readonly string[];
  /** The run's force laws' names (rung AD.7), in forcesOf's order; none
   *  where the run has none. */
  forces?: readonly string[];
  /** The run's stops' names (rung AH.1), in stopsOf's order; none where the
   *  run has none. */
  stops?: readonly string[];
  /** Each cord's `closed` (rung AB.7, 1.18.0: a belt, the summary's
   *  word): a closed cord has a segment a node, its last, n - 1, running
   *  back to node 0; none where the run has no belt. */
  closed?: readonly boolean[];
}

/** A whole number from an event's value, or null. */
function whole(v: number | string | undefined): number | null {
  const x = typeof v === "number" ? v : typeof v === "string" && /^\s*\d+\s*$/.test(v) ? Number(v) : Number.NaN;
  return Number.isInteger(x) && x >= 0 ? x : null;
}

/** What `e` names in the run, or null when it names nothing the run has. */
export function eventMark(e: RunEvent, names: MarkNames): EventMark | null {
  const parts = e.where.split("/").filter((p) => p !== "");
  const find = (list: readonly string[], named: string | null): number => {
    if (named !== null) {
      const i = list.indexOf(named);
      if (i >= 0) return i;
    }
    for (const p of parts) {
      const i = list.indexOf(p);
      if (i >= 0) return i;
    }
    return -1;
  };
  // a coupling's event (rung U.7): by its `coupling` value alone (a name
  // is unique only within its kind), the dot at its mesh, no box
  const coupled = typeof e.values?.coupling === "string" ? (names.couplings ?? []).indexOf(e.values.coupling) : -1;
  if (coupled >= 0) return { body: null, cable: null, segment: null, node: null, point: null, coupling: coupled };
  // a loop's event (rung W.7): by its `pins` value alone, the dot at the
  // first one the run lists, no box
  const pinned = e.kind === "loop_singular" ? singularPin(e.values?.pins, names.pins ?? []) : -1;
  if (pinned >= 0) return { body: null, cable: null, segment: null, node: null, point: null, pin: pinned };
  // a joint spring's travel (rung X.7): by its `spring` value alone, the
  // dot at its coil, no box
  const jointSpring = e.kind === "spring_travel" ? jointSpringOfEvent(e.values, names.jointSprings ?? []) : -1;
  if (jointSpring >= 0) return { body: null, cable: null, segment: null, node: null, point: null, jointSpring };
  // a contact's event (rung Y.8): by its `contact` value alone, the dot at
  // its point, no box
  // (rung AI.4: and a friction_regularized naming a contact's row, as
  // loop_singular's is marked by its pin)
  const contact = e.kind.startsWith("contact_") || e.kind === "friction_regularized" ? contactOfEvent(e.values, names.contacts ?? []) : -1;
  if (contact >= 0) return { body: null, cable: null, segment: null, node: null, point: null, contact };
  // a law's event (rung Z.7): by its `law` value alone, the dot at the
  // follower's point, no box
  // (rung AI.4: and a friction_regularized naming a law's friction row)
  const law = e.kind.startsWith("law_") || e.kind === "friction_regularized" ? lawOfEvent(e.values, names.laws ?? []) : -1;
  if (law >= 0) return { body: null, cable: null, segment: null, node: null, point: null, law };
  // a force law's event (rung AD.7): by its `force_law` value alone, the
  // dot at its glyph, no box
  const force = forceOfEvent(e.values, names.forces ?? []);
  if (force >= 0) return { body: null, cable: null, segment: null, node: null, point: null, force };
  // a stop's event (rung AH.1): by its `stop` value alone, the dot at its
  // face, no box
  const stop = stopOfEvent(e.kind, e.values, names.stops ?? []);
  if (stop >= 0) return { body: null, cable: null, segment: null, node: null, point: null, stop };
  const ci = find(names.cables, e.cord ?? e.cable);
  const bi = find(names.bodies, e.body);
  const cable = ci >= 0 ? ci : null;
  let segment: number | null = null;
  let node: number | null = null;
  let point: number | null = null;
  if (cable !== null) {
    const nodes = names.nodes[cable] ?? null;
    const seg = whole(e.values.segment);
    const nd = whole(e.values.node);
    const particle = whole(e.values.particle);
    // a closed cord's segments are as many as its nodes (rung AB.7: the
    // last closes the loop), an open cord's one fewer
    const segs = nodes === null ? Infinity : nodes.length - (names.closed?.[cable] === true ? 0 : 1);
    if (seg !== null && seg < segs) segment = seg;
    else if (nd !== null && nodes !== null && nd < nodes.length) node = nd;
    else if (particle !== null && names.starts[cable] !== null && names.starts[cable] !== undefined && particle >= names.starts[cable]!) point = particle - names.starts[cable]!;
  }
  // the body, unless it is the node's own (a wrap on its post: the arc
  // says where); a segment's body is kept, a span may run through the
  // body it ends on past its end's own run (crates/monitors, route.rs)
  let body = bi >= 0 ? bi : null;
  if (body !== null && cable !== null && node !== null && names.nodes[cable]?.[node]?.body_index === body) body = null;
  // a segment run out (route_run_out, rung S.1): its node's own body is
  // where the segment ends, so the segment alone is marked
  const ranAt = whole(e.values.node);
  if (body !== null && cable !== null && segment !== null && ranAt !== null && names.nodes[cable]?.[ranAt]?.body_index === body) body = null;
  if (body === null && cable === null) return null;
  const twist = cable === null || segment === null ? -1 : (names.twists ?? []).findIndex((t) => t.cable_index === cable && t.segment === segment);
  const runner = cable === null || node === null ? -1 : (names.runners ?? []).findIndex((r) => r.cable_index === cable && r.node === node);
  const out: EventMark = { body, cable, segment, node, point };
  if (twist >= 0) out.twist = twist;
  if (runner >= 0) out.runner = runner;
  // a belt's slip at its pulley (rung AB.7): a dot there too
  if (e.kind === "route_slip" && cable !== null && node !== null && names.nodes[cable]?.[node]?.type === "wrap") out.pulley = true;
  return out;
}

/** Each node's first point in the frames' polyline (PROTOCOL.md: a wrap
 *  has three, its tangent points and its marker; every other node one),
 *  and the polyline's point count after the last. */
export function nodePoints(nodes: readonly NodeInfo[]): number[] {
  const out: number[] = [];
  let k = 0;
  for (const n of nodes) {
    out.push(k);
    k += n.type === "wrap" ? 3 : 1;
  }
  out.push(k);
  return out;
}

/** The drawn segments of a cord's rope (rope.ts: each segment's place)
 *  that the mark names: a tendon segment's span, a node's arc; the
 *  polyline's segment where the cord is drawn through its points.  Empty
 *  when the mark names a point, or a node nothing is drawn round. */
export function markedSegments(mark: EventMark, place: readonly number[], places: readonly Place[], nodes: readonly NodeInfo[] | null): number[] {
  const out: number[] = [];
  if (mark.cable === null) return out;
  const straight = places.length > 0 && places.every((p) => p.kind === "points");
  // the polyline's segment the mark names, for a cord drawn through its points
  let polySeg: number | null = null;
  if (mark.segment !== null) {
    polySeg = nodes === null ? mark.segment : (nodePoints(nodes)[mark.segment + 1] ?? 0) - 1;
  }
  for (let s = 0; s < place.length; s++) {
    const p = places[place[s]!];
    if (!p) continue;
    if (straight) {
      // a twisted segment: its helix, every chord of its cord (above)
      if (mark.twist !== undefined && mark.segment !== null) out.push(s);
      else if (polySeg !== null && p.kind === "points" && p.segment === polySeg) out.push(s);
    } else if (mark.segment !== null) {
      if (p.kind === "span" && p.from === mark.segment) out.push(s);
      // a wrap come off is drawn as one straight line over the segments
      // either side of it (rope.ts, rung M.4a): the line holds the segment.
      // On a closed cord the line may run over the closing segment, from a
      // node after the one it reaches (rope.ts keeps the nodes' own
      // indices: from n - 2 to 0 over wrap n - 1, from n - 1 to 1 over
      // wrap 0), and with one node drawn from it round to itself, every
      // segment (rung AB.7, attempt 2: the verifier's defect 2, a last
      // wrap come off whose line marked nothing)
      else if (p.kind === "off" && (p.from < p.to ? mark.segment >= p.from && mark.segment < p.to : mark.segment >= p.from || mark.segment < p.to)) out.push(s);
    } else if (mark.node !== null) {
      if ((p.kind === "wrap" || p.kind === "via" || p.kind === "drum") && p.node === mark.node) out.push(s);
      // and the wrap itself (a route_unwrap's node): the line past it
      else if (p.kind === "off" && p.nodes.includes(mark.node)) out.push(s);
    }
  }
  return out;
}

/** The point of the frames' polyline the mark is drawn at when no segment
 *  is (a particle, or a node with nothing drawn round it: a via's corner,
 *  a cord drawn through its points; a wrap's marker point), or null. */
export function markedPoint(mark: EventMark, nodes: readonly NodeInfo[] | null, count: number): number | null {
  // a runner's dot is at its place, not a point of the polyline (rung K.8)
  if (mark.runner !== undefined) return null;
  let k: number | null = null;
  if (mark.point !== null) k = mark.point;
  else if (mark.node !== null && nodes !== null) {
    const first = nodePoints(nodes)[mark.node];
    if (first !== undefined) k = nodes[mark.node]?.type === "wrap" ? first + 1 : first;
  }
  return k !== null && k >= 0 && k < count ? k : null;
}

/** The mark in words for its title (the event's own line says the rest). */
export function markWords(mark: EventMark, bodies: readonly string[], cables: readonly string[], couplings: readonly string[] = [], pins: readonly string[] = [], jointSprings: readonly string[] = [], contacts: readonly string[] = [], laws: readonly string[] = [], forces: readonly string[] = [], stops: readonly string[] = []): string {
  const c = mark.cable !== null ? cables[mark.cable] ?? "" : "";
  const parts: string[] = [];
  if (mark.twist !== undefined && mark.segment !== null) parts.push(`${c}, twisted segment ${mark.segment}`);
  else if (mark.segment !== null) parts.push(`${c}, segment ${mark.segment}`);
  else if (mark.runner !== undefined && mark.node !== null) parts.push(`${c}, its runner at node ${mark.node}`);
  else if (mark.node !== null) parts.push(`${c}, node ${mark.node}`);
  else if (mark.point !== null) parts.push(`${c}, point ${mark.point}`);
  else if (mark.cable !== null) parts.push(c);
  if (mark.body !== null) parts.push(bodies[mark.body] ?? "");
  if (mark.coupling !== undefined) parts.push(`${couplings[mark.coupling] ?? "a coupling"}, where its teeth mesh`);
  if (mark.pin !== undefined) parts.push(`${pins[mark.pin] ?? "a pin"}, at its joined point`);
  if (mark.jointSpring !== undefined) parts.push(`${jointSprings[mark.jointSpring] ?? "a joint spring"}, at its coil`);
  if (mark.contact !== undefined) parts.push(`${contacts[mark.contact] ?? "a contact"}, at its point`);
  if (mark.law !== undefined) parts.push(`${laws[mark.law] ?? "a law"}, at its follower's point`);
  if (mark.force !== undefined) parts.push(`${forces[mark.force] ?? "a force law"}, at its glyph`);
  if (mark.stop !== undefined) parts.push(`${stops[mark.stop] ?? "a stop"}, at its face`);
  return `marked in the view: ${parts.join("; ")}`;
}

/** The twelve edges of a box (`min`, `max`), two points an edge, 3
 *  numbers a point: the box drawn round a body chosen or an event's body
 *  (viewer.ts), in the body's own frame. */
export function boxEdges(min: readonly [number, number, number], max: readonly [number, number, number]): number[] {
  const c = (k: number): [number, number, number] => [k & 1 ? max[0] : min[0], k & 2 ? max[1] : min[1], k & 4 ? max[2] : min[2]];
  const out: number[] = [];
  // two corners are an edge when they differ in one coordinate
  for (let a = 0; a < 8; a++)
    for (const bit of [1, 2, 4])
      if (!(a & bit)) out.push(...c(a), ...c(a | bit));
  return out;
}
