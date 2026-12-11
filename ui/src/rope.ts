// A cord's drawn centre line as the solver models it (rung N.3): arcs on
// its wraps, the winding on its drums turn by turn, fillets at the vias the
// scene gives a radius, straight spans between.
//
// Why.  A run's trajectory keeps a handful of points a cord: an end's or
// via's point, a wrap's in-tangent point, a marker and its out-tangent
// point, a drum's take-off alone (crates/tendon/src/traj.rs).  Drawn
// through those points, a cord round a pulley is two chords with a corner
// cutting across the pulley, and a drum shows one point travelling round
// it: the cord wound on it is never seen to wind or unwind.  The solver's
// own model is more than those points, and everything it needs is already
// in what the viewer is sent:
//
// - the nodes' geometry, in their bodies' frames (/api/nodes): a wrap's or
//   drum's centre, axis, in-plane basis e1 and the cord's centre radius; a
//   drum's pitch, anchor angle and axial place; a via's bend radius where
//   the scene gives one (an edge or rim guide at it; &bends=1);
// - the bodies' poses at the frame (the frame's X and Q, the summary's com);
// - the trajectory's points, which are the tangent points themselves;
// - the whole turns, which no point can say (an angle on a circle is known
//   only modulo a turn): each wrap's theta and each drum's wound length a
//   frame, from tendon.npz (/api/turns).
//
// The geometry is route.rs's (crates/geom/src/route.rs, module doc), laid
// in the node's body frame and carried into the world by the body's pose:
//
// - a wrap: the cord's centre at `radius` from the axis, turning
//   positively about it from the in-tangent to the out-tangent through dth
//   (the arc's angle in its plane), its axial place linear in the angle (a
//   helix: route.rs's unrolled straight line).  The tangent points' angles
//   give dth modulo a turn; the run's theta (the capstan angle, dth / sf
//   with sf = sqrt(1 + kk^2), kk = dz / (r dth)) picks the turn; a scene
//   alone takes the lay's own choice, the scene's whole `turns` on top of
//   the arc (route.rs, `wrap` at init).
// - a drum: the helix of `radius` and `pitch` from the anchor (angle
//   `anchor` from e1, axial place `z`) positively about the axis to the
//   take-off at angle psi; psi is the take-off point's angle, its turn the
//   one nearest anchor + wound / xs (xs = hypot(r, pitch / 2 pi), the
//   helix's length a radian; tendon.npz's wound is xs (psi - anchor)), or
//   for a scene alone the lay's own psi (/api/nodes).  The winding is laid
//   from the anchor in steps of a whole fraction of a turn, so a material
//   point of it (the anchor, a turn from it) is the same vertex in the
//   drum's frame at every frame: the winding turns with the drum.
// - a via with a bend radius R: the corner replaced by the arc of radius R
//   tangent to both spans (shorter than R tan(bend / 2) along each span:
//   at most half of either, R reduced to fit); a via without one stays a
//   corner, as the model has it.  The solver's via is a point, so its
//   length is the corner's: the fillet is 2 t - R beta shorter (t = R
//   tan(beta / 2), beta the bend), and that is stated, not drawn (rung
//   M.4a: the fillet is what the cord does over a rounded edge, and any
//   arc tangent to both spans is shorter than the corner it cuts).
// - a wrap come off (dth not above zero: the run's route_unwrap) is not
//   drawn: the line runs straight from the node before it to the node
//   after it.  The model's length there carries the wrap's arc as a
//   negative number (route.rs `wrap`: sf r dth, dth < 0), and it is
//   longer than that straight line (the two tangent spans less an arc:
//   on a unit circle with both neighbours 3 from it and 1.1 off the line
//   through its centre, 6.0033 against 6.0), so no straight line between
//   those points has the model's length (M.4a).  From N.3 to M.4a it was
//   drawn as a chord between its tangent points, the line folding back on
//   itself.  The difference is stated (`undrawn`, the hover's words).
// - a straight span stays straight, from a node's out point to the next
//   node's in point.
//
// `undrawn` is what the model has that the line does not: the drawn
// length plus it is the solver's (the e2e suite holds every frame of its
// runs to that within 0.1 %).
//
// Tension (the run's, a segment of the trajectory's polyline a value): a
// span keeps its segment's; across a wrap or a fillet the colour runs from
// the incoming span's tension to the outgoing one's; the cord wound on a
// drum carries none in the model and is drawn as "stored" (the owner's
// default 1, 1.1.0: its own neutral colour, in the legend).
//
// Curves are sampled so the chord's sag stays under `chord` (default a
// fraction of the cord's radius: CHORD_FRACTION), with a cap on the
// points a frame (layRopes widens the tolerance to keep under it).  A cord
// whose points are not the model's (a particle run, a scene sketched
// through its nodes, a node list that does not match) is drawn through its
// points as given: straightRope.
//
// Everything here is plain numbers (no three.js, no DOM): rope.test.ts
// holds it to the geometry, and the e2e suite to the files.

import type { NodeInfo } from "./api";
import { rotate, unrotate, type Quat, type V3 } from "./glyphs";

/** The chord tolerance as a fraction of the cord's radius: the sag of a
 *  drawn chord under a tenth of the cord's radius is invisible beside the
 *  tube itself. */
export const CHORD_FRACTION = 0.1;
/** The length a sampled arc may lose to its chords, as a fraction: a chord
 *  of angle dphi is short of its arc by dphi^2 / 24 of it, so the step is
 *  at most sqrt(24 x LENGTH_ERROR) = 0.069 rad (91 chords a turn).  The
 *  sag criterion alone does not hold it: on the fixture's 6 mm drum under
 *  a 1 mm cord a twentieth of a millimetre of sag is a 0.26 rad step, 0.28
 *  % short, and 1.1.0's N.3 holds the drawn length to the solver's
 *  within 0.1 %. */
export const LENGTH_ERROR = 2e-4;
/** Never fewer than this many chords a whole turn, whatever the point cap
 *  asks (a drum's winding stays a helix, not a polygon). */
export const MIN_PER_TURN = 12;
/** Never more than this many (a cord much thinner than its pulley: points
 *  nobody sees). */
export const MAX_PER_TURN = 720;
/** The points a frame, every cord together, layRopes keeps under. */
export const POINT_CAP = 60000;
/** A drawn point closer than this to the last one is not drawn (m). */
const SAME_POINT = 1e-12;

/** What a drawn segment is. */
export const SEG_SPAN = 0;
export const SEG_WRAP = 1;
export const SEG_STORED = 2;
export const SEG_FILLET = 3;

/** Where on its route a drawn segment is, in the route's own terms. */
export type Place =
  | { kind: "span"; from: number; to: number }
  | { kind: "wrap"; node: number }
  // a fillet: `undrawn` is the model's corner less the arc drawn (m)
  | { kind: "via"; node: number; undrawn?: number }
  // the straight line from node `from` to node `to` past the wraps
  // `nodes`, come off: `undrawn` is the model's length there less the
  // line's (m; the model's negative arcs)
  | { kind: "off"; from: number; to: number; nodes: number[]; undrawn: number }
  | { kind: "drum"; node: number; turn: number; turns: number }
  | { kind: "points"; segment: number };

/** A body's pose at a frame: a body-frame point p is at X + R(Q) (p - com). */
export interface BodyPose {
  X: V3;
  Q: Quat;
  com: V3;
}

/** A run's turns at one frame for one cord: each wrap's theta (rad) and
 *  each drum's wound length (m), by node index (/api/turns). */
export interface CordTurns {
  theta: Map<number, number>;
  wound: Map<number, number>;
}

/** A drum's winding as drawn (for the tests and the tooltip): its node,
 *  body, the drawn vertices from the anchor (`first`, in the rope's
 *  order: the anchor is `first` at a route's first node, the last vertex
 *  at its last), the chords a turn, the wound angle (rad). */
export interface DrawnDrum {
  node: number;
  body: number;
  anchorVertex: number;
  perTurn: number;
  step: number;
  angle: number;
  wound: number;
  turns: number;
}

export interface Rope {
  /** The drawn centre line, world metres, 3 a vertex. */
  points: number[];
  /** A segment's tension at its start and at its end (N; NaN: none). */
  tA: number[];
  tB: number[];
  /** What each segment is (SEG_*). */
  kind: number[];
  /** Each segment's place, an index into `places`. */
  place: number[];
  places: Place[];
  /** Laid from the model (true) or through the points as given (false). */
  exact: boolean;
  drums: DrawnDrum[];
  /** The model's length the line does not draw (m), every place's
   *  `undrawn` summed: the drawn length plus this is the solver's. */
  undrawn: number;
}

export interface LayInput {
  nodes: NodeInfo[];
  diameter: number;
  /** The cord's polyline: a frame's points, or a scene alone's route. */
  points: ArrayLike<number>;
  /** Its segments' tensions (one fewer than its points), or null. */
  tension: ArrayLike<number> | null;
  /** A body's pose at this frame, by its index. */
  pose: (body: number) => BodyPose | null;
  /** The run's turns at this frame, or null for a scene alone (the lay). */
  turns: CordTurns | null;
  /** The chord tolerance (m). */
  chord: number;
  /** The point cap's widening of every step (layRopes; 1: none). */
  coarse?: number;
  /** A closed cord (rung AB.7, 1.18.0; the summary's `closed: true`, a
   *  belt): its last node joins its first, and its polyline holds the
   *  first point again after the nodes' (PROTOCOL.md, "A belt"). */
  closed?: boolean;
}

// ---- small vector helpers ----------------------------------------------------

const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const mul = (a: V3, s: number): V3 => [a[0] * s, a[1] * s, a[2] * s];
const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const norm = (a: V3): number => Math.sqrt(dot(a, a));
const unit = (a: V3): V3 | null => {
  const n = norm(a);
  return n > 0 && isFinite(n) ? mul(a, 1 / n) : null;
};
const TAU = 2 * Math.PI;

/** Python's a % b for b > 0 (the result in [0, b)). */
const pmod = (a: number, b: number): number => ((a % b) + b) % b;

/** The angle step that keeps a chord's sag on a circle of radius r under
 *  tol (2 acos(1 - tol / r)) and its length within LENGTH_ERROR of its
 *  arc's, unless `coarse` > 1 widens it (the point cap: layRopes), held
 *  within MIN_PER_TURN .. MAX_PER_TURN chords a turn. */
export function angleStep(r: number, tol: number, coarse = 1): number {
  const lo = TAU / MAX_PER_TURN;
  const hi = TAU / MIN_PER_TURN;
  if (!(r > 0) || !(tol > 0)) return hi;
  const sag = tol >= 2 * r ? Math.PI : 2 * Math.acos(1 - tol / r);
  const s = Math.min(sag, Math.sqrt(24 * LENGTH_ERROR)) * Math.sqrt(Math.max(coarse, 1));
  return Math.min(hi, Math.max(lo, s));
}

/** The number of points a route's polyline holds for these nodes (an end,
 *  via or drum one, a wrap three: in-tangent, marker, out-tangent). */
export function expectedPoints(nodes: NodeInfo[]): number {
  return nodes.reduce((a, n) => a + (n.type === "wrap" ? 3 : 1), 0);
}

/** A node's name in a tooltip: its type, its index on the route and its body. */
export function nodeName(nodes: NodeInfo[], k: number): string {
  const n = nodes[k];
  return n ? `${n.type} ${k} (${n.body})` : `node ${k}`;
}

/** A place in the route's own words. */
export function describePlace(p: Place, nodes: NodeInfo[]): string {
  switch (p.kind) {
    case "span":
      return `span between ${nodeName(nodes, p.from)} and ${nodeName(nodes, p.to)}`;
    case "wrap":
      return `on wrap ${p.node} (${nodes[p.node]?.body ?? "?"})`;
    case "via":
      return `round via ${p.node} (${nodes[p.node]?.body ?? "?"})`;
    case "off":
      return `off ${p.nodes.length === 1 ? "wrap" : "wraps"} ${p.nodes.map((k) => `${k} (${nodes[k]?.body ?? "?"})`).join(", ")}, straight between ${nodeName(nodes, p.from)} and ${nodeName(nodes, p.to)}`;
    case "drum":
      return `wound on ${nodes[p.node]?.body ?? "?"}, turn ${p.turn} of ${p.turns}`;
    case "points":
      return `segment ${p.segment}`;
  }
}

/** What the model has at a place that the line does not draw, in words,
 *  or null where the line is the model's (`length` writes a length in the
 *  unit shown: units.ts fmtLength).  A fillet cuts the corner the solver
 *  keeps; a wrap come off has a negative arc in the solver's length, and
 *  a straight line is the shortest there is between its two points. */
export function undrawnNote(p: Place, length: (m: number) => string): string | null {
  if (p.kind !== "via" && p.kind !== "off") return null;
  const u = p.undrawn;
  if (u === undefined || !isFinite(u)) return null;
  const more = u >= 0 ? `${length(u)} longer than drawn` : `${length(-u)} shorter than drawn`;
  return p.kind === "via"
    ? `the model's length here is the sharp corner's, ${more}`
    : `the model's length here, a negative arc on the ${p.nodes.length === 1 ? "wrap" : "wraps"}, is ${more}`;
}

/** A cord drawn through its points as given (a particle run, a sketch):
 *  one segment a pair of points, each with its own tension. */
export function straightRope(points: ArrayLike<number>, tension: ArrayLike<number> | null): Rope {
  const m = Math.floor(points.length / 3);
  const r: Rope = { points: Array.from(points).slice(0, 3 * m), tA: [], tB: [], kind: [], place: [], places: [], exact: false, drums: [], undrawn: 0 };
  for (let s = 0; s < m - 1; s++) {
    const t = tension ? (tension[s] ?? NaN) : NaN;
    r.tA.push(t);
    r.tB.push(t);
    r.kind.push(SEG_SPAN);
    r.places.push({ kind: "points", segment: s });
    r.place.push(s);
  }
  return r;
}

/** A body-frame point at a pose, in the world. */
function toWorld(ps: BodyPose, p: V3): V3 {
  return add(ps.X, rotate(ps.Q, sub(p, ps.com)));
}

/** A world point in a body's frame. */
function toBodyFrame(ps: BodyPose, p: V3): V3 {
  return add(unrotate(ps.Q, sub(p, ps.X)), ps.com);
}

/** A curved node's frame in its body: centre, axis, e1, e2, radius. */
interface Circle {
  c: V3;
  a: V3;
  e1: V3;
  e2: V3;
  r: number;
}

function circleOf(n: NodeInfo): Circle | null {
  const a = unit(n.axis ?? [0, 0, 0]);
  const e1 = unit(n.e1 ?? [0, 0, 0]);
  const r = n.radius ?? 0;
  if (!a || !e1 || !(r > 0)) return null;
  return { c: n.point, a, e1, e2: cross(a, e1), r };
}

/** A point on a circle's helix: angle phi from e1, axial place z (body frame). */
function onCircle(ci: Circle, phi: number, z: number): V3 {
  return add(add(ci.c, add(mul(ci.e1, ci.r * Math.cos(phi)), mul(ci.e2, ci.r * Math.sin(phi)))), mul(ci.a, z));
}

/** A body-frame point's angle about a circle's axis and its axial place. */
function angleOf(ci: Circle, p: V3): { phi: number; z: number } {
  const d = sub(p, ci.c);
  return { phi: Math.atan2(dot(d, ci.e2), dot(d, ci.e1)), z: dot(d, ci.a) };
}

/** The capstan angle of a helical arc (route.rs: cap = dth / sf, sf =
 *  sqrt(1 + kk^2), kk = dz / (r dth)). */
function capOf(dth: number, dz: number, r: number): number {
  if (dth === 0) return 0;
  const kk = dz / (r * dth);
  return dth / Math.sqrt(1 + kk * kk);
}

/** A wrap's arc angle dth from its tangent points' angles (body frame): the
 *  turn picked by the run's theta, or for a scene alone the lay's (the
 *  arc's angle modulo a turn plus the scene's whole `turns`). */
export function wrapAngle(phiIn: number, phiOut: number, dz: number, r: number, theta: number | null, turns: number): number {
  const base = pmod(phiOut - phiIn, TAU);
  if (theta === null || !isFinite(theta)) return base + TAU * turns;
  const n0 = Math.round((theta - base) / TAU);
  let best = base + TAU * n0;
  let err = Infinity;
  for (let n = n0 - 1; n <= n0 + 1; n++) {
    const d = base + TAU * n;
    const e = Math.abs(capOf(d, dz, r) - theta);
    if (e < err) {
      err = e;
      best = d;
    }
  }
  return best;
}

/** A drum's wound angle from the anchor (rad): the take-off's angle modulo
 *  a turn, its turn the one nearest `estimate` (rad). */
export function drumAngle(phiTakeoff: number, anchor: number, estimate: number): number {
  const m = phiTakeoff - anchor;
  return m + TAU * Math.round((estimate - m) / TAU);
}

/** The rope as it is built: vertices and segments, a drawn point within
 *  SAME_POINT of the last one dropped (with its segment). */
class Builder {
  r: Rope = { points: [], tA: [], tB: [], kind: [], place: [], places: [], exact: true, drums: [], undrawn: 0 };
  private last: V3 | null = null;
  get vertices(): number {
    return this.r.points.length / 3;
  }
  start(p: V3): void {
    this.r.points.push(p[0], p[1], p[2]);
    this.last = p;
  }
  place(p: Place): number {
    this.r.places.push(p);
    return this.r.places.length - 1;
  }
  to(p: V3, ta: number, tb: number, kind: number, place: number): void {
    if (this.last && norm(sub(p, this.last)) <= SAME_POINT) return;
    this.r.points.push(p[0], p[1], p[2]);
    this.r.tA.push(ta);
    this.r.tB.push(tb);
    this.r.kind.push(kind);
    this.r.place.push(place);
    this.last = p;
  }
}

/** The winding of a drum node, body frame, from its anchor: the vertices
 *  at the anchor, every whole fraction of a turn after it, and the
 *  take-off's own angle last (its point is replaced by the trajectory's). */
/** The whole turns a winding's chords lie in (`phi` its vertices' angles
 *  from the anchor, rising): the turn of the last chord's middle, at
 *  least 1. */
export function turnsDrawn(phi: readonly number[]): number {
  const k = phi.length - 1;
  if (k < 1) return 1;
  return Math.max(1, Math.floor((phi[k - 1]! + phi[k]!) / 2 / TAU) + 1);
}

function winding(n: NodeInfo, ci: Circle, omega: number, tol: number, coarse: number): { pts: V3[]; phi: number[]; perTurn: number; step: number } {
  const anchor = n.anchor ?? 0;
  const z0 = n.z ?? 0;
  const cz = (n.pitch ?? 0) / TAU;
  const perTurn = Math.ceil(TAU / angleStep(ci.r, tol, coarse) - 1e-9);
  const step = TAU / perTurn;
  const pts: V3[] = [];
  const phi: number[] = [];
  let whole = Math.floor(omega / step + 1e-9);
  // a sliver past the last whole step, shorter along the helix than the
  // chord tolerance, is not drawn as a chord of its own: the take-off
  // takes that vertex's place.  Its end is the trajectory's float32 point
  // and its start the helix's, so a chord a few hundred nanometres long
  // points anywhere (the winch fixture at one whole turn drew a 16 deg
  // kink there); merged, the last chord is longer by under the tolerance.
  const xs = Math.hypot(ci.r, cz);
  if (whole >= 1 && (omega - whole * step) * xs < tol) whole -= 1;
  for (let j = 0; j <= whole; j++) {
    const a = j * step;
    pts.push(onCircle(ci, anchor + a, z0 + cz * a));
    phi.push(a);
  }
  if (omega - whole * step > 1e-9) {
    pts.push(onCircle(ci, anchor + omega, z0 + cz * omega));
    phi.push(omega);
  }
  return { pts, phi, perTurn, step };
}

/** A via's corner and what its fillet is laid from: the drawn line in
 *  from X, the via's point v, the line out to `after`; their directions,
 *  the bend beta, the fillet's in-plane normal and its axis.  Null where
 *  no fillet is drawn: a line of no length, or no bend (or a full one). */
type FilletGeo = { X: V3; v: V3; after: V3; uIn: V3; uOut: V3; beta: number; nPerp: V3; axis: V3 };
function filletGeo(X: V3, v: V3, after: V3): FilletGeo | null {
  const uIn = unit(sub(v, X));
  const uOut = unit(sub(after, v));
  if (!uIn || !uOut) return null;
  const beta = Math.acos(Math.max(-1, Math.min(1, dot(uIn, uOut))));
  if (!(beta > 1e-6 && beta < Math.PI - 1e-6)) return null;
  const nPerp = unit(sub(uOut, mul(uIn, dot(uOut, uIn))));
  const axis = unit(cross(uIn, uOut));
  if (!nPerp || !axis) return null;
  return { X, v, after, uIn, uOut, beta, nPerp, axis };
}

/** One cord laid as the model has it (module header), or through its
 *  points as given when they are not the model's. */
export function layRope(inp: LayInput): Rope {
  const { points, tension, pose, turns, chord } = inp;
  const coarse = inp.coarse ?? 1;
  const closed = inp.closed === true;
  const m = Math.floor(points.length / 3);
  // a closed cord's polyline holds the first point again (rung AB.7)
  if (inp.nodes.length < 2 || m !== expectedPoints(inp.nodes) + (closed ? 1 : 0)) return straightRope(points, tension);
  // A closed cord (rung AB.7, 1.18.0) is laid as the open one through its
  // nodes from a start node s round to s again, as node K = n: the
  // closing span (node n - 1 to node 0) is a span like any other, with no
  // end (three.js's LineLoop and Blender's cyclic spline: where a loop
  // starts is a free choice, and it changes nothing drawn).  The lay starts
  // at node s's out point and ends with node s's arc (or its corner), from
  // its in point back to that out point: node s is drawn whole, once, and
  // the first and last points drawn are the same array entry, joined
  // exactly.  Every other node, node 0 included, is an inner node, laid as
  // an open cord's inner node is: a wrap come off passed over, a via's
  // fillet drawn.  So s is the first node that is neither (its drawing
  // needs no neighbour's: `plain`), node 0 where it is (every belt the
  // ladder runs); with none, the first drawn node, a via whose fillet is
  // drawn last (`startFillet`).  Attempt 1 of AB.7 started at node 0
  // whatever it was, and drew a node 0 come off as a chord across its
  // pulley and a node 0 with a bend radius as a corner (its verifier's
  // defect 1).
  //
  // The lay's indices are virtual: node k of the lay is real node
  // `base(k)` = (s + k) mod n, everything the run says (the polyline's
  // points and tensions, turns, places) is read by the real index.
  const n0 = inp.nodes.length;
  const P = (k: number): V3 => [points[3 * k]!, points[3 * k + 1]!, points[3 * k + 2]!];
  const T = (k: number): number => (tension && k < tension.length ? tension[k]! : NaN);
  // each real node's first point in the polyline
  const atReal: number[] = [];
  let i = 0;
  for (const n of inp.nodes) {
    atReal.push(i);
    i += n.type === "wrap" ? 3 : 1;
  }
  const posedReal = (j: number): BodyPose | null => {
    const bi = inp.nodes[j]!.body_index;
    return bi === null || bi === undefined ? null : pose(bi);
  };
  // Each wrap's arc as the run has it: its tangent points' angles and
  // axial places in its body's frame and the arc's angle dth (the run's
  // turn); null where it cannot be laid (no pose, no circle: drawn
  // through its points).  By real node.
  const realLays = inp.nodes.map((n, j) => {
    if (n.type !== "wrap") return null;
    const ps = posedReal(j);
    const ci = circleOf(n);
    if (!ps || !ci) return null;
    const a = angleOf(ci, toBodyFrame(ps, P(atReal[j]!)));
    const o = angleOf(ci, toBodyFrame(ps, P(atReal[j]! + 2)));
    const dz = o.z - a.z;
    const theta = turns ? (turns.theta.get(j) ?? null) : null;
    return { ps, ci, a, dz, dth: wrapAngle(a.phi, o.phi, dz, ci.r, theta, n.turns ?? 0) };
  });
  // A wrap come off (dth not above zero: the run's route_unwrap) is not
  // drawn: the cord runs straight past it (module header).
  const offReal = (j: number): boolean => (realLays[j]?.dth ?? 1) <= 0;
  const inReal = (j: number): number => atReal[j]!;
  const outReal = (j: number): number => atReal[j]! + (inp.nodes[j]!.type === "wrap" ? 2 : 0);
  let s = 0;
  let startFillet: { geo: FilletGeo; t: number; out: V3 } | null = null;
  if (closed) {
    const drawn = inp.nodes.map((_, j) => j).filter((j) => !offReal(j));
    // every wrap come off: no node is drawn round, and the line has no
    // node to run from; drawn through its points (a stated limit)
    if (drawn.length === 0) return straightRope(points, tension);
    /** A via's fillet as the closed route has it, between the drawn
     *  nodes either side of it; null where none is drawn there. */
    const filletAt = (j: number): FilletGeo | null => {
      const n = inp.nodes[j]!;
      if (n.type !== "via" || !((n.bend_radius ?? 0) > 0)) return null;
      const w = drawn.indexOf(j);
      const prev = drawn[(w - 1 + drawn.length) % drawn.length]!;
      const next = drawn[(w + 1) % drawn.length]!;
      if (prev === j) return null;
      return filletGeo(P(outReal(prev)), P(inReal(j)), P(inReal(next)));
    };
    const plain = drawn.find((j) => filletAt(j) === null);
    if (plain !== undefined) s = plain;
    else {
      // every drawn node a filleted via: the lay starts at node s's
      // fillet's out point and draws that fillet last.  Its room is
      // measured from the via before it's corner (no fillet's end is laid
      // before the lay starts); each fillet is at most half of either
      // span, so it and the one before it never overlap.
      s = drawn[0]!;
      const geo = filletAt(s)!;
      const room = 0.5 * Math.min(norm(sub(geo.v, geo.X)), norm(sub(geo.after, geo.v)));
      const t = Math.min(inp.nodes[s]!.bend_radius! * Math.tan(geo.beta / 2), room);
      // a fillet of no size (no room) is a corner: the via is plain
      if (t > 0) startFillet = { geo, t, out: add(geo.v, mul(geo.uOut, t)) };
    }
  }
  const base = (k: number): number => (closed ? (s + k) % n0 : k);
  const nodes = closed ? Array.from({ length: n0 + 1 }, (_, k) => inp.nodes[base(k)]!) : inp.nodes;
  // each lay node's first point in the polyline (the open cord's own)
  const at = nodes.map((_, k) => atReal[base(k)]!);
  const inIdx = (k: number): number => at[k]!;
  const outIdx = (k: number): number => at[k]! + (nodes[k]!.type === "wrap" ? 2 : 0);
  const markIdx = (k: number): number => at[k]! + 1;
  const posed = (k: number): BodyPose | null => posedReal(base(k));
  const lays = nodes.map((_, k) => realLays[base(k)] ?? null);
  const K = nodes.length - 1;
  const b = new Builder();

  /** A drum node's winding in the world, ordered from the anchor, with
   *  its place per chord; null when there is nothing wound (or no frame). */
  const drumOf = (k: number): { pts: V3[]; places: number[]; dd: DrawnDrum } | null => {
    const n = nodes[k]!;
    const ps = posed(k);
    const ci = circleOf(n);
    if (!ps || !ci) return null;
    const take = toBodyFrame(ps, P(at[k]!));
    const { phi } = angleOf(ci, take);
    const anchor = n.anchor ?? 0;
    const cz = (n.pitch ?? 0) / TAU;
    const xs = Math.hypot(ci.r, cz);
    const w = turns?.wound.get(k);
    // the run's wound length, or the lay's angle (a scene alone; a run
    // whose tendon.npz did not list the drum: the angle laid, then the
    // scene's own `wound`, an angle too: 1.1.0's N.0 finding 1)
    const estimate = w !== undefined && isFinite(w) ? w / xs : (n.psi ?? n.wound ?? null);
    if (estimate === null) return null;
    const omega = drumAngle(phi, anchor, estimate);
    // unwound to (or past) its anchor, or wound less than the chord
    // tolerance along the helix (a sliver whose direction is the float32
    // noise in the take-off): nothing drawn on the drum
    if (!(omega * xs > chord)) return null;
    const wd = winding(n, ci, omega, chord, coarse);
    // the turns counted as they are drawn: the turn of the last chord's
    // middle.  Counted from omega (ceil(omega / 2 pi)), a drum wound a
    // whole turn and a hair said "turn 1 of 2" on every chord: winding()
    // merges the hair into the last whole step, so no chord is in turn 2
    // (N.3's open item, closed in N.6).
    const nTurns = turnsDrawn(wd.phi);
    const placeIds: number[] = [];
    const ids = new Map<number, number>();
    for (let j = 1; j < wd.pts.length; j++) {
      const mid = (wd.phi[j - 1]! + wd.phi[j]!) / 2;
      const turn = Math.min(nTurns, Math.floor(mid / TAU) + 1);
      if (!ids.has(turn)) ids.set(turn, b.place({ kind: "drum", node: k, turn, turns: nTurns }));
      placeIds.push(ids.get(turn)!);
    }
    const world = wd.pts.map((p) => toWorld(ps, p));
    // the take-off is the trajectory's own point
    world[world.length - 1] = P(at[k]!);
    return {
      pts: world,
      places: placeIds,
      dd: { node: k, body: n.body_index ?? -1, anchorVertex: -1, perTurn: wd.perTurn, step: wd.step, angle: omega, wound: xs * omega, turns: omega / TAU },
    };
  };

  // the first node: a drum's winding from its anchor to the take-off, or
  // the cord's end; a closed cord's start node's out point (its arc, or
  // its fillet, is laid last)
  let cur: V3 = startFillet ? startFillet.out : P(closed ? outIdx(0) : 0);
  if (!closed && nodes[0]!.type === "drum") {
    const d = drumOf(0);
    if (d) {
      d.dd.anchorVertex = 0;
      b.start(d.pts[0]!);
      for (let j = 1; j < d.pts.length; j++) b.to(d.pts[j]!, NaN, NaN, SEG_STORED, d.places[j - 1]!);
      b.r.drums.push(d.dd);
    } else b.start(cur);
  } else b.start(cur);

  // a wrap come off between the lay's first node and its last is passed
  // over (the lay's own first and last are drawn: plain, or the open
  // cord's ends)
  const off = (k: number): boolean => k > 0 && k < K && offReal(base(k));
  /** The next node after k the line is drawn to (a wrap come off passed). */
  const nextDrawn = (k: number): number => {
    let j = k + 1;
    while (off(j)) j++;
    return j;
  };

  for (let k = 0; k < K; ) {
    const c = nextDrawn(k);
    const next = nodes[c]!;
    // the span's tension where it leaves k and where it reaches c (the
    // same segment's unless a wrap comes off between)
    const tSpan = T(outIdx(k));
    const tInto = T(outIdx(c - 1));
    const X = P(outIdx(k));
    const pin = P(inIdx(c));
    let span: number;
    if (c === k + 1) span = b.place({ kind: "span", from: base(k), to: base(c) });
    else {
      // The model's length from X to pin: the spans to and from each
      // wrap come off, and each one's arc, which is negative (route.rs
      // `wrap`: sf r dth with dth < 0, and sf r |dth| = hypot(r dth, dz)).
      // The line drawn is the straight one from X to pin; what the model
      // has beyond it is stated (`undrawn`), not drawn.
      let model = 0;
      let last = X;
      const nodesOff: number[] = [];
      for (let j = k + 1; j < c; j++) {
        const w = lays[j]!;
        model += norm(sub(P(inIdx(j)), last)) - Math.hypot(w.ci.r * w.dth, w.dz);
        last = P(outIdx(j));
        nodesOff.push(base(j));
      }
      model += norm(sub(pin, last));
      const undrawn = model - norm(sub(pin, X));
      span = b.place({ kind: "off", from: base(k), to: base(c), nodes: nodesOff, undrawn });
      b.r.undrawn += undrawn;
    }
    if (next.type === "wrap") {
      b.to(pin, tSpan, tInto, SEG_SPAN, span);
      const w = lays[c];
      const pout = P(outIdx(c));
      const tOut = T(outIdx(c));
      const wp = b.place({ kind: "wrap", node: base(c) });
      if (!w) {
        b.to(P(markIdx(c)), tInto, tOut, SEG_WRAP, wp);
        b.to(pout, tOut, tOut, SEG_WRAP, wp);
      } else {
        const { ps, ci, a, dz, dth } = w;
        const nSeg = Math.max(1, Math.ceil(dth / angleStep(ci.r, chord, coarse)));
        let prev = tInto;
        for (let j = 1; j <= nSeg; j++) {
          const f = j / nSeg;
          const tt = tInto + (tOut - tInto) * f;
          const p = j === nSeg ? pout : toWorld(ps, onCircle(ci, a.phi + dth * f, a.z + dz * f));
          b.to(p, prev, tt, SEG_WRAP, wp);
          prev = tt;
        }
      }
      cur = pout;
      k = c;
      continue;
    }
    // a via's fillet; at the lay's last node only a closed cord's start
    // via's, laid last (its geometry and size the start's: startFillet)
    const geo = next.type === "via" && (next.bend_radius ?? 0) > 0 && (c < K || startFillet) ? (startFillet && c === K ? startFillet.geo : filletGeo(X, pin, P(inIdx(nextDrawn(c))))) : null;
    if (geo) {
      // the fillet: tangent to the line in and the line out (each from
      // or to the model's point the drawn line runs from or to)
      const { v, uIn, uOut, beta, nPerp, axis } = geo;
      const tOut = T(at[c]!);
      const R0 = next.bend_radius!;
      const room = 0.5 * Math.min(norm(sub(v, cur)), norm(sub(geo.after, v)));
      const t = startFillet && c === K ? startFillet.t : Math.min(R0 * Math.tan(beta / 2), room);
      const R = t / Math.tan(beta / 2);
      if (R > 0) {
        const s = sub(v, mul(uIn, t));
        const centre = add(s, mul(nPerp, R));
        const r0 = sub(s, centre);
        b.to(s, tSpan, tInto, SEG_SPAN, span);
        // The model's length is the corner's (route.rs: a via is a
        // point, its bend radius the design check's and not the
        // solver's): the fillet is 2 t - R beta shorter, stated.
        const undrawn = 2 * t - R * beta;
        b.r.undrawn += undrawn;
        const fp = b.place({ kind: "via", node: base(c), undrawn });
        const nSeg = Math.max(1, Math.ceil(beta / angleStep(R, chord, coarse)));
        let prev = tInto;
        for (let j = 1; j <= nSeg; j++) {
          const f = j / nSeg;
          const ang = beta * f;
          // r0 turned about the axis (Rodrigues; r0 is square to it); a
          // closed cord's last point the lay's first, the same entry
          const p = startFillet && c === K && j === nSeg ? startFillet.out : add(centre, add(mul(r0, Math.cos(ang)), mul(cross(axis, r0), Math.sin(ang))));
          const tt = tInto + (tOut - tInto) * f;
          b.to(p, prev, tt, SEG_FILLET, fp);
          prev = tt;
        }
        cur = add(v, mul(uOut, t));
        k = c;
        continue;
      }
    }
    b.to(pin, tSpan, tInto, SEG_SPAN, span);
    cur = pin;
    k = c;
  }

  // the last node: a drum's winding from the take-off back to its anchor
  if (!closed && nodes[K]!.type === "drum") {
    const d = drumOf(K);
    if (d) {
      const n = d.pts.length;
      for (let j = n - 2; j >= 0; j--) b.to(d.pts[j]!, NaN, NaN, SEG_STORED, d.places[j]!);
      d.dd.anchorVertex = b.vertices - 1;
      b.r.drums.push(d.dd);
    }
  }
  return b.r;
}

/** Every cord of a frame laid (layRope), every step widened together
 *  when the points would pass `cap`: a curve's points go as its step's
 *  inverse, so the widening is the excess squared under the square root
 *  angleStep takes (a little more, for the whole chords), tried a few
 *  times; the per-turn floor then holds whatever is left. */
export function layRopes(inputs: LayInput[], cap = POINT_CAP): Rope[] {
  let ropes = inputs.map(layRope);
  let coarse = 1;
  for (let k = 0; k < 4; k++) {
    const total = ropes.reduce((a, r) => a + r.points.length / 3, 0);
    if (total <= cap) break;
    coarse *= (1.05 * total / cap) ** 2;
    ropes = inputs.map((i) => layRope({ ...i, coarse }));
  }
  return ropes;
}

/** A rope's length (m): its chords summed, and the part of it wound on drums. */
export function ropeLength(r: Rope): { total: number; stored: number } {
  let total = 0;
  let stored = 0;
  for (let s = 0; s < r.kind.length; s++) {
    const a: V3 = [r.points[3 * s]!, r.points[3 * s + 1]!, r.points[3 * s + 2]!];
    const b: V3 = [r.points[3 * s + 3]!, r.points[3 * s + 4]!, r.points[3 * s + 5]!];
    const l = norm(sub(b, a));
    total += l;
    if (r.kind[s] === SEG_STORED) stored += l;
  }
  return { total, stored };
}

/** /api/turns's answer for a chunk: for each frame of it, each of the
 *  summary's cords' turns (matched by name; null for a cord it does not
 *  list). */
export function parseTurns(j: unknown, names: string[]): (CordTurns | null)[][] {
  const o = j as { count?: number; cables?: { name?: string; wraps?: number[]; theta?: (number | null)[][]; drums?: number[]; wound?: (number | null)[][] }[] };
  const count = typeof o.count === "number" ? o.count : 0;
  const byName = new Map((o.cables ?? []).map((c) => [c.name ?? "", c]));
  const out: (CordTurns | null)[][] = [];
  for (let f = 0; f < count; f++) {
    out.push(
      names.map((nm) => {
        const c = byName.get(nm);
        if (!c) return null;
        const theta = new Map<number, number>();
        const wound = new Map<number, number>();
        (c.wraps ?? []).forEach((k, i) => {
          const v = c.theta?.[f]?.[i];
          if (typeof v === "number") theta.set(k, v);
        });
        (c.drums ?? []).forEach((k, i) => {
          const v = c.wound?.[f]?.[i];
          if (typeof v === "number") wound.set(k, v);
        });
        return { theta, wound };
      }),
    );
  }
  return out;
}

// ---- a cord's section: round, or flat at the scene's width (rung AH.6) --------
//
// goal-v1.23.0's item 3, the owner's ruling Q6 (a): every tendon cord may
// give a display `width` (`tendons.cables[].width`, `/api/run?display=1`'s
// cable `width`), so a flat belt reads as one.  Without it a cord is drawn
// round at its `diameter`, as since rung N.3 (no diameter: the hairline
// only, camera.ts cordRadius); with it, as a band `width` wide and its
// `diameter` thick (a flat belt's thickness is its diameter: the solver's
// cord is a line, the diameter its only size across), or
// `BAND_THICKNESS_SHARE` of its width thick where it gives no diameter.  The
// band's width lies along the normal of the plane its path lies in
// (`bandAcross`: Newell's normal of the polyline, the area vector, which for
// a belt round pulleys on parallel axes is their axis), as Simscape's belt
// blocks lay a flat belt's ribbon across its pulleys; a path with no plane
// (a straight cord) keeps the tube's own frame (tube.ts).

/** A band's thickness as a share of its width where the scene gives the cord
 *  a `width` and no `diameter`: a quarter, a timing belt's proportion (a
 *  6 mm GT2 belt is 1.38 mm thick). */
export const BAND_THICKNESS_SHARE = 0.25;

/** A cord's drawn section (m, before the width control): `radius` its half
 *  thickness, and `half` its half width where the scene gives a `width` (a
 *  band), null where it does not (round, at `radius`).  Without a width the
 *  radius is half the diameter (0 for none), N.3's rule unchanged. */
export function cordSection(diameter: number | null | undefined, width: number | null | undefined): { radius: number; half: number | null } {
  const d = typeof diameter === "number" && diameter > 0 && Number.isFinite(diameter) ? diameter : 0;
  const w = typeof width === "number" && width > 0 && Number.isFinite(width) ? width : null;
  if (w === null) return { radius: d / 2, half: null };
  return { radius: (d > 0 ? d : BAND_THICKNESS_SHARE * w) / 2, half: w / 2 };
}

/** The direction a band's width lies along (a unit vector): the normal of
 *  the plane its centre line lies in, Newell's (the sum of p_i x p_i+1 about
 *  the points' mean, closed back to the first), or null where the line
 *  has no plane (its area under `1e-9` of its extent squared: a straight
 *  cord, a point). */
export function bandAcross(points: ArrayLike<number>): V3 | null {
  const n = Math.floor(points.length / 3);
  if (n < 3) return null;
  const c: V3 = [0, 0, 0];
  for (let i = 0; i < n; i++) for (let k = 0; k < 3; k++) c[k] = c[k]! + points[3 * i + k]! / n;
  const a: V3 = [0, 0, 0];
  let ext = 0;
  for (let i = 0; i < n; i++) {
    const j = (i + 1) % n;
    const p: V3 = [points[3 * i]! - c[0], points[3 * i + 1]! - c[1], points[3 * i + 2]! - c[2]];
    const q: V3 = [points[3 * j]! - c[0], points[3 * j + 1]! - c[1], points[3 * j + 2]! - c[2]];
    a[0] += p[1] * q[2] - p[2] * q[1];
    a[1] += p[2] * q[0] - p[0] * q[2];
    a[2] += p[0] * q[1] - p[1] * q[0];
    ext = Math.max(ext, Math.hypot(p[0], p[1], p[2]));
  }
  const l = Math.hypot(a[0], a[1], a[2]);
  if (!(l > 1e-9 * ext * ext) || !Number.isFinite(l)) return null;
  return [a[0] / l, a[1] / l, a[2] / l];
}

/** A cord's band in words (rung AH.6): "drawn as a band 12.00 mm wide, the
 *  scene's", under the pointer, in its row and on its card; null where the
 *  scene gives no `width` (nothing new). */
export function bandWords(width: number | null | undefined, fmt: (m: number) => string): string | null {
  return cordSection(null, width).half === null ? null : `drawn as a band ${fmt(width!)} wide, the scene's`;
}
