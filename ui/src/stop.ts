// The scene's stops as the viewer draws and names them (rung AH.1,
// 1.23.0: goal-v1.23.0's item 1, the stop drawn at last; its peer the
// contact, whose surfaces it takes: the listing, the hover, the selection
// and the read-out).
//
// What.  A stop (`scenario.stops[]`, `/api/nodes?stops=1`, rung AH.1) is
// two face guides on two bodies that may meet: its force (`stop_force`,
// `/api/turns?joints=1`'s `joints.stops`, matched by name) holds them
// apart and never pulls.  Until 1.23.0 nothing drew it: `CONTRIBUTING.md`'s
// peer table called that a finding for a later batch, and a stop on two
// bodies without meshes (most of the ladder's) was an unseen wall.
//
// The block.  Each face is drawn as a block behind it, in its body's own
// frame and placed by its body's pose each frame, so a stop that closes
// shows its two blocks meeting at their faces:
//
// - its front is the face at the face's extent: a rectangle's `u0 .. u1`
//   by `v0 .. v1` along `u` and `normal x u`; an annulus's `radius_in ..
//   radius_out` over its span from `ref`, at `radius_out` where the scene
//   gives one and at `STOP_UNBOUNDED_SCENE_FRACTION` of the scene's size
//   (or `STOP_UNBOUNDED_HOLE_RADII` times its inner radius, if larger)
//   where it leaves the face unbounded (the server's `HUGE`, 1e30), as
//   MuJoCo draws an infinite plane at a size taken from the model's extent;
// - its back is its front moved `depth` along `-normal` (behind the face,
//   inside its body: the face's outward normal points at the other face),
//   `depth` being `STOP_DEPTH_SHARE` of the face's least span (a
//   rectangle's shorter side, an annulus's ring width), floored for a face
//   of no span; goal-v1.23.0's item 2 adds the scene's `depth`;
// - drawn as its edges: the front's and the back's outlines, joined at
//   the rectangle's four corners, at a sector's ends, or at
//   `STOP_SIDE_LINES` places round a whole turn.
//
// Its colour is its force's in a run, on the cords' ramp at its share of
// the largest this stop carries over the frames loaded (the law's rule,
// `stopColourAt`), and the viewer's grey in a scene alone (no force to
// show).
//
// The scene's display fields (rung AH.6, 1.23.0: goal-v1.23.0's item 3;
// the scene's `depth` and `color` since AH.3, `/api/nodes?stops=1&display=1`
// since AH.4): face a's block at the scene's `depth` (the scene format's
// words: "the depth of the block drawn behind face a"; face b's keeps the
// rule's), and both blocks in the scene's `color`, in place of the ramp
// (theme.ts stopColour), its force still named under the pointer and on
// the card.  Without them each is drawn by the rule above, point for
// point (stop.test.ts).
//
// Plain numbers (no three.js): stop.test.ts.

import { decodeDisplay, type StopDisplay } from "./api";
import { guideOf, type ContactGuide, type ContactFmt } from "./contact";
import type { ElementReadout, ElementValue } from "./readout";
import type { BodyPose } from "./rope";
import { endAt, type V3 } from "./spring";

/** One stop as `/api/nodes?stops=1` gives it (rung AH.1): its name as the
 *  run names it (`A.fa|B.fb`), its bodies by name and index and both faces
 *  in their bodies' frames (null: not a face guide the app can read). */
export interface StopInfo {
  name: string;
  body_a: string;
  body_a_index: number | null;
  face_a: ContactGuide | null;
  body_b: string;
  body_b_index: number | null;
  face_b: ContactGuide | null;
  /** Its display fields as the scene gives them (rung AH.6:
   *  `/api/nodes?stops=1&display=1`, api.ts decodeDisplay): face a's
   *  block's `depth` and the blocks' `color`; absent or null where it
   *  gives none (the rule's). */
  display?: StopDisplay;
}

const index = (v: unknown): number | null => (typeof v === "number" && Number.isInteger(v) && v >= 0 ? v : null);

/** The answer's `stops` as the app reads them: each entry kept where its
 *  name and bodies' names are strings (a malformed entry is dropped, never
 *  drawn half); a face not of its kind is null (not drawn). */
export function stopsOf(j: unknown): StopInfo[] {
  const list = (j as { stops?: unknown } | null)?.stops;
  if (!Array.isArray(list)) return [];
  const out: StopInfo[] = [];
  for (const x of list) {
    const e = x as Record<string, unknown> | null;
    if (!e || typeof e.name !== "string" || typeof e.body_a !== "string" || typeof e.body_b !== "string") continue;
    const face = (g: unknown): ContactGuide | null => {
      const f = guideOf(g);
      return f && f.kind === "face" && (f.shape === "rectangle" || f.shape === "annulus") ? f : null;
    };
    out.push({
      name: e.name,
      body_a: e.body_a,
      body_a_index: index(e.body_a_index),
      face_a: face(e.face_a),
      body_b: e.body_b,
      body_b_index: index(e.body_b_index),
      face_b: face(e.face_b),
      display: decodeDisplay("stop", e),
    });
  }
  return out;
}

// ---- the block ------------------------------------------------------------------------

/** An unbounded annulus's drawn outer radius, a share of the scene's size
 *  (viewer.ts `size`, the bodies' and cords' extent): 2 %, twice the
 *  contact's mark (contact.ts CONTACT_MARK_SCENE_FRACTION, 1 %), so a
 *  stop's face reads as a part beside it, and a fifth of a cord's reach
 *  the contact's outline draws (viewer.ts CONTACT_REACH_SCENE_FRACTION). */
export const STOP_UNBOUNDED_SCENE_FRACTION = 0.02;
/** An unbounded annulus with a hole is drawn out to at least this many
 *  times its inner radius (rung AH.1's rule, named at AH.6 with the guide's
 *  sentence it makes: AH.2's verifier's note 2), so a hole wider than the
 *  scene's share still sits inside a ring that reads as a face. */
export const STOP_UNBOUNDED_HOLE_RADII = 2;
/** A block's depth behind its face, a share of the face's least span (a
 *  rectangle's shorter side, an annulus's ring width): a quarter, so the
 *  ladder's 20 mm square faces are 5 mm blocks, plates rather than cubes
 *  (a stop's faces are its parts' surfaces, the block only says which
 *  side is solid). */
export const STOP_DEPTH_SHARE = 0.25;
/** The places round a whole turn an annulus's front and back are joined
 *  (a quarter turn apart, so the block reads as a solid from any side). */
export const STOP_SIDE_LINES = 4;
/** The points an annulus's arcs take a whole turn. */
export const STOP_ARC_POINTS = 48;
/** A radius or extent this far or more is unbounded: the server's `HUGE`
 *  is 1e30 (PROTOCOL.md, "The stops"), contact.ts's rule. */
export const STOP_UNBOUNDED = 1e29;

const TAU = 2 * Math.PI;
const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const mul = (a: V3, s: number): V3 => [a[0] * s, a[1] * s, a[2] * s];
const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a: V3): V3 | null => {
  const l = Math.hypot(a[0], a[1], a[2]);
  return l > 0 && Number.isFinite(l) ? mul(a, 1 / l) : null;
};
const finite = (v: number | undefined): v is number => typeof v === "number" && Number.isFinite(v);

/** A face's extent as drawn, in its body's frame: a rectangle's corners'
 *  coordinates along `u` and `v` (= normal x u), or an annulus's radii and
 *  span about `point` from `e1` toward `e2` (= normal x e1), `bounded`
 *  false where the scene left its outer radius unbounded (then drawn at
 *  the scene's share). */
export type FaceExtent =
  | { shape: "rectangle"; point: V3; normal: V3; u: V3; v: V3; u0: number; u1: number; v0: number; v1: number }
  | { shape: "annulus"; point: V3; normal: V3; e1: V3; e2: V3; rIn: number; rOut: number; a0: number; a1: number; bounded: boolean };

/** A face's extent (`FaceExtent`), or null where its directions or spans
 *  are missing (a face the server would not answer so; not drawn).
 *  `sceneSize` sizes an unbounded annulus (`STOP_UNBOUNDED_SCENE_FRACTION`
 *  of it). */
export function faceExtent(g: ContactGuide, sceneSize: number): FaceExtent | null {
  const n = g.normal && unit(g.normal);
  if (!n) return null;
  if (g.shape === "rectangle") {
    const u0 = unit(g.u ?? [0, 0, 0]);
    if (!u0 || !finite(g.u0) || !finite(g.u1) || !finite(g.v0) || !finite(g.v1)) return null;
    // the server answers u already off the normal; taken off again so a
    // hand-made answer still draws a flat face
    const u = unit(add(u0, mul(n, -dot(u0, n))));
    if (!u) return null;
    return { shape: "rectangle", point: g.point, normal: n, u, v: cross(n, u), u0: Math.min(g.u0, g.u1), u1: Math.max(g.u0, g.u1), v0: Math.min(g.v0, g.v1), v1: Math.max(g.v0, g.v1) };
  }
  if (g.shape === "annulus") {
    const r = g.ref ?? (Math.abs(n[0]) < 0.9 ? [1, 0, 0] : [0, 1, 0]);
    const e1 = unit(add(r, mul(n, -dot(r, n))));
    if (!e1) return null;
    const rIn = finite(g.radius_in) && g.radius_in > 0 ? g.radius_in : 0;
    const bounded = finite(g.radius_out) && g.radius_out > 0 && g.radius_out < STOP_UNBOUNDED;
    const rOut = bounded ? g.radius_out! : Math.max(STOP_UNBOUNDED_SCENE_FRACTION * sceneSize, rIn * STOP_UNBOUNDED_HOLE_RADII);
    const a0 = finite(g.a0) ? g.a0 : 0;
    const a1 = finite(g.a1) ? g.a1 : a0 + TAU;
    return { shape: "annulus", point: g.point, normal: n, e1, e2: cross(n, e1), rIn: Math.min(rIn, rOut), rOut, a0, a1: a0 + Math.min(Math.max(a1 - a0, 0), TAU), bounded };
  }
  return null;
}

/** The face's least span (m): a rectangle's shorter side, an annulus's
 *  ring width; what its block's depth is a share of. */
export function leastSpan(e: FaceExtent): number {
  return e.shape === "rectangle" ? Math.min(e.u1 - e.u0, e.v1 - e.v0) : e.rOut - e.rIn;
}

/** A block's depth behind its face (m): `STOP_DEPTH_SHARE` of the face's
 *  least span, or, for a face of no span (a line), of the unbounded
 *  annulus's drawn radius, so it is still seen. */
export function blockDepth(e: FaceExtent, sceneSize: number): number {
  const s = leastSpan(e);
  return STOP_DEPTH_SHARE * (s > 0 ? s : STOP_UNBOUNDED_SCENE_FRACTION * sceneSize);
}

/** A face's block in its body's frame: `front` the face's outline (closed),
 *  `back` the same moved `depth` along -normal, `holeFront` and `holeBack`
 *  an annulus's inner circle where it has a hole over a whole turn, the
 *  `joins` from front to back, and `centre` the face's middle (the
 *  pointer's anchor). */
export interface StopBlock {
  front: V3[];
  back: V3[];
  holeFront: V3[] | null;
  holeBack: V3[] | null;
  joins: [V3, V3][];
  centre: V3;
  normal: V3;
  depth: number;
  extent: FaceExtent;
}

/** The points of an arc of radius `r` about the face's point from `a0` to
 *  `a1` (rad), `STOP_ARC_POINTS` a whole turn. */
function arc(e: Extract<FaceExtent, { shape: "annulus" }>, r: number, a0: number, a1: number): V3[] {
  const n = Math.max(2, Math.ceil(((a1 - a0) / TAU) * STOP_ARC_POINTS));
  const out: V3[] = [];
  for (let j = 0; j <= n; j++) {
    const a = a0 + ((a1 - a0) * j) / n;
    out.push(add(e.point, add(mul(e.e1, r * Math.cos(a)), mul(e.e2, r * Math.sin(a)))));
  }
  return out;
}

/** A face's block (`StopBlock`) in its body's frame, or null where the face
 *  cannot be drawn (`faceExtent`).  `depth` the block's depth (m; default
 *  `blockDepth`). */
export function stopBlock(g: ContactGuide, sceneSize: number, depth?: number): StopBlock | null {
  const e = faceExtent(g, sceneSize);
  if (!e) return null;
  const d = depth !== undefined && depth > 0 && Number.isFinite(depth) ? depth : blockDepth(e, sceneSize);
  const behind = mul(e.normal, -d);
  const back = (p: V3): V3 => add(p, behind);
  if (e.shape === "rectangle") {
    const at = (x: number, y: number): V3 => add(e.point, add(mul(e.u, x), mul(e.v, y)));
    const front = [at(e.u0, e.v0), at(e.u1, e.v0), at(e.u1, e.v1), at(e.u0, e.v1), at(e.u0, e.v0)];
    const joins = front.slice(0, 4).map((p): [V3, V3] => [p, back(p)]);
    return { front, back: front.map(back), holeFront: null, holeBack: null, joins, centre: at((e.u0 + e.u1) / 2, (e.v0 + e.v1) / 2), normal: e.normal, depth: d, extent: e };
  }
  const whole = e.a1 - e.a0 >= TAU - 1e-12;
  const outer = arc(e, e.rOut, e.a0, e.a1);
  let front: V3[];
  let holeFront: V3[] | null = null;
  const joins: [V3, V3][] = [];
  if (whole) {
    front = outer;
    if (e.rIn > 0) holeFront = arc(e, e.rIn, e.a0, e.a1);
    for (let j = 0; j < STOP_SIDE_LINES; j++) {
      const a = e.a0 + (TAU * j) / STOP_SIDE_LINES;
      const p = add(e.point, add(mul(e.e1, e.rOut * Math.cos(a)), mul(e.e2, e.rOut * Math.sin(a))));
      joins.push([p, back(p)]);
    }
  } else {
    // a sector: the outer arc, then back along the inner (or through the
    // centre), closed; joined at its corners
    const inner = e.rIn > 0 ? arc(e, e.rIn, e.a0, e.a1).reverse() : [e.point];
    front = [...outer, ...inner, outer[0]!];
    const corners = [outer[0]!, outer[outer.length - 1]!, inner[0]!, inner[inner.length - 1]!];
    for (const p of e.rIn > 0 ? corners : corners.slice(0, 3)) joins.push([p, back(p)]);
  }
  const mid = (e.a0 + e.a1) / 2;
  const rMid = (e.rIn + e.rOut) / 2;
  const centre = whole ? e.point : add(e.point, add(mul(e.e1, rMid * Math.cos(mid)), mul(e.e2, rMid * Math.sin(mid))));
  return { front, back: front.map(back), holeFront, holeBack: holeFront ? holeFront.map(back) : null, joins, centre, normal: e.normal, depth: d, extent: e };
}

/** A block's edges as polylines (each drawn joined): the front's and the
 *  back's outlines, a hole's two circles, and each join. */
export function blockLines(b: StopBlock): V3[][] {
  const out: V3[][] = [b.front, b.back];
  if (b.holeFront && b.holeBack) out.push(b.holeFront, b.holeBack);
  for (const [p, q] of b.joins) out.push([p, q]);
  return out;
}

/** Polylines placed by a body's pose (spring.ts endAt: a body-frame point
 *  p at X + R(Q) (p - com)); unmoved where there is no pose (the world). */
export function placeLines(lines: readonly V3[][], pose: BodyPose | null): V3[][] {
  return lines.map((l) => l.map((p) => endAt(p, pose)));
}

/** A stop as drawn at a frame: each face's block's edges in the world
 *  (null where its face or its body's pose is missing) and its centre. */
export interface StopDrawn {
  a: { lines: V3[][]; centre: V3 } | null;
  b: { lines: V3[][]; centre: V3 } | null;
}

/** Face a's block's depth as the scene gives it (m, rung AH.6), or
 *  undefined where it gives none (the rule's, `blockDepth`). */
export function sceneDepth(s: Pick<StopInfo, "display">): number | undefined {
  const d = s.display?.depth;
  return typeof d === "number" && d > 0 && Number.isFinite(d) ? d : undefined;
}

/** A stop's two blocks at a frame, its bodies' poses given by `pose` (a
 *  body index; null where it has none: that face is not drawn); face a's
 *  at the scene's `depth` where it gives one (rung AH.6). */
export function stopDrawn(s: StopInfo, sceneSize: number, pose: (i: number) => BodyPose | null): StopDrawn {
  const side = (g: ContactGuide | null, i: number | null, depth: number | undefined): StopDrawn["a"] => {
    if (!g || i === null) return null;
    const p = pose(i);
    if (!p) return null;
    const b = stopBlock(g, sceneSize, depth);
    return b ? { lines: placeLines(blockLines(b), p), centre: endAt(b.centre, p) } : null;
  };
  return { a: side(s.face_a, s.body_a_index, sceneDepth(s)), b: side(s.face_b, s.body_b_index, undefined) };
}

// ---- the colour ------------------------------------------------------------------------

/** A stop's colour's share of the ramp at a frame: its force (N, never
 *  negative: the stop only pushes) over the largest it carries over the
 *  frames loaded, in [0, 1]; null where there is no force to show (a scene
 *  alone, a run whose joints were not read, a frame not loaded), when it
 *  is drawn in the viewer's grey. */
export function stopShare(force: number | null | undefined, peak: number | null | undefined): number | null {
  if (typeof force !== "number" || !Number.isFinite(force)) return null;
  const f = Math.abs(force);
  const p = typeof peak === "number" && Number.isFinite(peak) ? Math.abs(peak) : 0;
  return p > 0 ? Math.min(f / p, 1) : 0;
}

/** Each stop's largest |force| over the frames given (the store's joints
 *  frames: `force` in `meta.stops`' order), `n` stops. */
export function stopPeaks(n: number, frames: Iterable<{ force: readonly number[] } | undefined>): number[] {
  const out = new Array<number>(n).fill(0);
  for (const f of frames) {
    if (!f) continue;
    for (let k = 0; k < n; k++) {
      const v = Math.abs(f.force[k] ?? NaN);
      if (Number.isFinite(v) && v > out[k]!) out[k] = v;
    }
  }
  return out;
}

// ---- the words -------------------------------------------------------------------------

/** A face in words: "Cabinet's end (a 20 x 20 mm face)" or "Floor's top
 *  (an unbounded face)". */
export function faceWords(body: string, g: ContactGuide | null, fmt: (m: number) => string): string {
  if (!g) return `${body} (its face not read)`;
  const e = faceExtent(g, 0);
  if (!e) return `${body}'s ${g.name}`;
  if (e.shape === "rectangle") return `${body}'s ${g.name} (a ${fmt(e.u1 - e.u0)} by ${fmt(e.v1 - e.v0)} face)`;
  if (!e.bounded) return `${body}'s ${g.name} (an unbounded face)`;
  return `${body}'s ${g.name} (a face ${fmt(e.rOut)} in radius${e.rIn > 0 ? `, ${fmt(e.rIn)} hole` : ""})`;
}

/** The pair in words: "Cabinet's end (...) against Drawer's front (...)". */
export function stopPairWords(s: StopInfo, fmt: (m: number) => string): string {
  return `${faceWords(s.body_a, s.face_a, fmt)} against ${faceWords(s.body_b, s.face_b, fmt)}`;
}

/** What the tooltip and the read-out say a stop's state is at a frame:
 *  "closed" pushing, "open" without force, "-" where not known. */
export function stopStateWords(force: number | null): string {
  return force === null || !Number.isFinite(force) ? "-" : Math.abs(force) > 0 ? "closed" : "open";
}

/** The display fields the scene gives a stop, in words (rung AH.6): "face
 *  a's block 8.00 mm deep, the scene's"; null where it gives no `depth`
 *  (its `color` is said by the colour's own line, theme.ts colourWords,
 *  as the coupling's: AH.5). */
export function stopDisplayWords(s: Pick<StopInfo, "display">, fmt: (m: number) => string): string | null {
  const d = sceneDepth(s);
  return d === undefined ? null : `face a's block ${fmt(d)} deep, the scene's`;
}

/** The tooltip of a stop under the pointer: its bodies and faces; at the
 *  frame shown, its state and `stop_force` (the joints series); in a scene
 *  alone, what it holds; the depth the scene gives (rung AH.6). */
export function stopTip(s: StopInfo, force: number | null, fmt: ContactFmt): { name: string; lines: string[] } {
  const lines = [stopPairWords(s, fmt.length)];
  const shown = stopDisplayWords(s, fmt.length);
  if (shown) lines.push(shown);
  if (force !== null && Number.isFinite(force)) lines.push(`${stopStateWords(force)}: stop_force ${fmt.force(force)}`);
  else lines.push("a force that only pushes, holding the two faces apart");
  return { name: s.name, lines };
}

/** A stop's row in Stops: its bodies beside its name, its pair and how it
 *  is drawn in its title. */
export function stopWords(s: StopInfo, fmt: (m: number) => string): { detail: string; title: string } {
  const shown = stopDisplayWords(s, fmt);
  return {
    detail: `${s.body_a} | ${s.body_b}`,
    title: `${s.name}: ${stopPairWords(s, fmt)}; drawn as a block behind each face${shown ? ` (${shown})` : ""}`,
  };
}

/** A stop's read-out at a frame (the contact's peer): its force, null where
 *  not read; its value the pinned frame's comparison takes. */
export function stopReadout(s: StopInfo, o: { scene: boolean; force: number | null }, fmt: ContactFmt): ElementReadout {
  const none = o.scene ? "none in a scene alone (open its run to see it)" : "- (not loaded yet)";
  const f = o.force !== null && Number.isFinite(o.force) ? o.force : null;
  const lines = [`stop_force: ${f === null ? none : `${fmt.force(f)}, ${stopStateWords(f)}`}`, stopPairWords(s, fmt.length)];
  // rung AH.6: the depth the scene gives, nothing new without it
  const shown = stopDisplayWords(s, fmt.length);
  if (shown) lines.push(shown);
  const values: ElementValue[] = [{ label: "stop_force", value: f, fmt: fmt.force }];
  return { title: `${s.name} (stop)`, lines, values };
}

// ---- its event (attempt 3 of rung AH.1) ------------------------------------------------

/** The stop an event names by its `stop` value (`joint_past_stop`,
 *  crates/monitors route.rs: the solver's `A.fa|B.fb`, the name
 *  `/api/nodes?stops=1` answers), as an index into `names`, or -1 (another
 *  kind's event, or a stop the run does not list: the event then marks its
 *  body, as before 1.23.0).  By that value alone, as the contact's
 *  (contact.ts contactOfEvent): a name is unique only within its kind. */
export function stopOfEvent(kind: string, values: Record<string, unknown> | undefined, names: readonly string[]): number {
  const s = values?.stop;
  return kind === "joint_past_stop" && typeof s === "string" ? names.indexOf(s) : -1;
}

/** Where a stop's event is dotted at a frame: face a's centre (the face on
 *  body_a, the name's first half) placed by its body's pose, face b's where
 *  body_a has none; null where neither is placed.  Its body's pose whether
 *  the stop is drawn or hidden (the law's rule: a hidden row's event still
 *  says where). */
export function stopDot(s: StopInfo, sceneSize: number, pose: (i: number) => BodyPose | null): V3 | null {
  const d = stopDrawn(s, sceneSize, pose);
  return d.a?.centre ?? d.b?.centre ?? null;
}
