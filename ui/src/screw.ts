// The scene's screws as the viewer draws and names them (rung X.7, 1.14.0:
// item 6's app half; the peer is the slide's drawing, CONTRIBUTING's peer
// table).
//
// What.  A screw (a body of `kind: "screw"`, `/api/nodes?screws=1`, rung
// X.6) travels q along its `axis` and turns about it by 2 pi q / `pitch`
// (negative for a left `hand`).  It is drawn as its thread's pitch line: a
// helix of `pitch` a turn about `axis` through `point`, at the thread's
// `radius`, in the body's own frame, so placing it by the body's pose each
// frame (PROTOCOL.md, "Placing a mesh": a body-frame point p is at X + R(Q)
// (p - com)) turns it and carries it with the body.  A spoke from the axis
// to the helix at `point` says the turn: the helix of a nut running along a
// fixed thread maps onto its own line as the body turns and travels (the
// thread is where it was), so it is the spoke that is seen to turn.
//
// Why a helix (notes: Adams draws a screw joint as a helix icon at its
// marker; Chrono's spring shape is a helix of a fixed pitch).  A screw is a
// joint, not a part: the scene gives its pitch and its thread's radius, not
// a length, so the helix is the viewer's length (SCREW_LENGTH_SCENE_FRACTION
// of the scene, between SCREW_MIN_TURNS and SCREW_MAX_TURNS turns) at the
// screw's own pitch, never scaled.
//
// The thread's diameter (rung AH.5, 1.23.0: item 3 of goal-v1.23.0, the
// turning parts).  The scene may give the thread's outer diameter (its
// `tendons.joints[]` entry's `diameter`, a display field, the owner's
// ruling Q7 (a)).  Where it does the helix is drawn at its crest, at half
// that diameter, as a drawing of a thread shows its major diameter (ISO
// 6410), and the spoke reaches it; where not, at the mean `radius` as
// before, or the viewer's (screwRadius).  The pitch and the length are the
// rule's either way.
//
// Carried by its body (components.ts `CARRIED`): the screw is its body's
// joint, so its body's row shows and hides it, a click on it chooses the
// body, and the body's read-out (readout.ts) gives its travel as a slide's
// with the screw's turn and friction torque beside it (`/api/turns?
// screws=1`: tendon.npz's `screw_turn` and `screw_torque`).
//
// Everything here is plain numbers (no three.js), so it is unit tested
// (screw.test.ts); viewer.ts draws the helix (a screen-space line, the
// couplings' material) and picks it, main.ts writes the tooltip and the
// row's words from the words here.

import { decodeDisplay, type DiameterDisplay } from "./api";
import { DEFAULT_COIL_SCENE_FRACTION, POINTS_PER_TURN, type V3 } from "./spring";

/** A screw's hand: right turns positive about its axis as it travels +q. */
export type Hand = "right" | "left";

/** One screw as `/api/nodes?screws=1` gives it (rung X.6): its body by name
 *  and index, its axis (unit) and a point of it in the body's frame, its
 *  pitch (m a turn), its hand, and its thread's mean radius (m; null where
 *  no `tendons.joints[]` entry gives one). */
export interface ScrewInfo {
  name: string;
  index: number;
  axis: V3;
  point: V3;
  pitch: number;
  hand: Hand;
  radius: number | null;
  /** The thread's outer diameter as the scene gives it (rung AH.5:
   *  `/api/nodes?screws=1&display=1`, api.ts decodeDisplay); absent or null
   *  where it gives none: drawn at `radius`. */
  display?: DiameterDisplay;
}

const v3 = (v: unknown): V3 | null => (Array.isArray(v) && v.length === 3 && v.every((x) => typeof x === "number" && Number.isFinite(x)) ? [v[0], v[1], v[2]] : null);

/** The answer's `screws` as the app reads them: each entry kept only where
 *  its name, index, vectors, pitch and hand are of their kinds (a
 *  malformed entry is dropped, never drawn half). */
export function screwsOf(j: unknown): ScrewInfo[] {
  const list = (j as { screws?: unknown } | null)?.screws;
  if (!Array.isArray(list)) return [];
  const out: ScrewInfo[] = [];
  for (const x of list) {
    const e = x as Record<string, unknown> | null;
    if (!e || typeof e.name !== "string" || typeof e.index !== "number" || !Number.isInteger(e.index) || e.index < 0) continue;
    const axis = v3(e.axis);
    const point = v3(e.point);
    if (!axis || !point || typeof e.pitch !== "number" || !(e.pitch > 0) || !Number.isFinite(e.pitch)) continue;
    if (e.hand !== "right" && e.hand !== "left") continue;
    const radius = typeof e.radius === "number" && e.radius > 0 && Number.isFinite(e.radius) ? e.radius : null;
    out.push({ name: e.name, index: e.index, axis, point, pitch: e.pitch, hand: e.hand, radius, display: decodeDisplay("screw", e) });
  }
  return out;
}

// ---- the shape ---------------------------------------------------------------------

/** The helix's length as drawn, a fraction of the scene's size (the model's
 *  largest extent, viewer.ts `size`): a screw is a joint and the scene
 *  gives it no length. */
export const SCREW_LENGTH_SCENE_FRACTION = 0.1;
/** The fewest turns the helix is drawn with, so a coarse pitch in a small
 *  scene still reads as a thread. */
export const SCREW_MIN_TURNS = 4;
/** The most turns the helix is drawn with (POINTS_PER_TURN points each), so
 *  a fine pitch in a large scene is a bounded line: the length is cut, the
 *  pitch never changed. */
export const SCREW_MAX_TURNS = 100;

const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const mul = (a: V3, s: number): V3 => [a[0] * s, a[1] * s, a[2] * s];
const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a: V3): V3 | null => {
  const l = Math.sqrt(dot(a, a));
  return l > 0 && Number.isFinite(l) ? mul(a, 1 / l) : null;
};

/** Any unit vector square to a unit vector t (spring.ts' choice, so a
 *  vertical screw's spoke starts on +x). */
export function perpOf(t: V3): V3 {
  const o: V3 = Math.abs(t[0]) < 0.9 ? [1, 0, 0] : [0, 1, 0];
  return unit(sub(o, mul(t, dot(o, t)))) ?? [0, 0, 1];
}

/** The helix's radius (m): half the thread's outer diameter where the
 *  scene gives one (rung AH.5, "diameter"); else the thread's mean radius;
 *  else half the point spring's default coil diameter (spring.ts
 *  DEFAULT_COIL_SCENE_FRACTION of the scene), so a screw with no thread
 *  radius reads beside a coil. */
export function screwRadius(s: Pick<ScrewInfo, "radius" | "display">, sceneSize: number): { radius: number; from: "diameter" | "scene" | "viewer" } {
  const d = s.display?.diameter ?? null;
  if (d !== null && d > 0) return { radius: d / 2, from: "diameter" };
  if (s.radius !== null) return { radius: s.radius, from: "scene" };
  return { radius: (DEFAULT_COIL_SCENE_FRACTION * (sceneSize > 0 && Number.isFinite(sceneSize) ? sceneSize : 1)) / 2, from: "viewer" };
}

/** The helix's turns as drawn for a scene of `sceneSize` (m): its length
 *  SCREW_LENGTH_SCENE_FRACTION of the scene over the pitch, held between
 *  SCREW_MIN_TURNS and SCREW_MAX_TURNS. */
export function screwTurns(pitch: number, sceneSize: number): number {
  const s = sceneSize > 0 && Number.isFinite(sceneSize) ? sceneSize : 1;
  const n = (SCREW_LENGTH_SCENE_FRACTION * s) / pitch;
  return Math.min(SCREW_MAX_TURNS, Math.max(SCREW_MIN_TURNS, Number.isFinite(n) ? n : SCREW_MIN_TURNS));
}

/** The sign of the turn a travel makes: +1 for a right hand, -1 a left. */
export function handSign(hand: Hand): number {
  return hand === "left" ? -1 : 1;
}

/** The helix in the body's frame (3 numbers a point): `turns` turns of
 *  `pitch` about the unit axis through `point`, centred on it, at
 *  `radius`; a point at height z along the axis is at angle 2 pi z / pitch
 *  (its negative for a left hand) from the spoke's direction (`perpOf`), so
 *  the line is the thread's.  POINTS_PER_TURN points a turn. */
export function screwHelix(s: Pick<ScrewInfo, "axis" | "point" | "pitch" | "hand">, radius: number, turns: number): Float32Array {
  const u = unit(s.axis) ?? [0, 0, 1];
  const e1 = perpOf(u);
  const e2 = cross(u, e1);
  const n = Math.max(2, Math.ceil(turns * POINTS_PER_TURN));
  const length = turns * s.pitch;
  const sign = handSign(s.hand);
  const out = new Float32Array(3 * (n + 1));
  for (let k = 0; k <= n; k++) {
    const z = -length / 2 + (k / n) * length;
    const th = (sign * 2 * Math.PI * z) / s.pitch;
    const p = add(add(s.point, mul(u, z)), add(mul(e1, radius * Math.cos(th)), mul(e2, radius * Math.sin(th))));
    out[3 * k] = p[0];
    out[3 * k + 1] = p[1];
    out[3 * k + 2] = p[2];
  }
  return out;
}

/** The spoke in the body's frame: from the axis's `point` to the helix at
 *  it (its point at height 0), the line that is seen to turn. */
export function screwSpoke(s: Pick<ScrewInfo, "axis" | "point">, radius: number): [V3, V3] {
  const u = unit(s.axis) ?? [0, 0, 1];
  return [[s.point[0], s.point[1], s.point[2]], add(s.point, mul(perpOf(u), radius))];
}

/** The angle (rad) about the unit world axis `a` from `from` to `to`, both
 *  square to it (the spoke's world direction at two frames): what the
 *  e2e suite compares with the series' turn. */
export function angleAbout(a: V3, from: V3, to: V3): number {
  return Math.atan2(dot(cross(from, to), a), dot(from, to));
}

// ---- the series ---------------------------------------------------------------------

/** One frame's screws, an entry each in the answer's order (meta.screws,
 *  the scene's body order): the turn (rad) and the friction torque (N m),
 *  NaN where the server sent null. */
export interface FrameScrews {
  turn: number[];
  torque: number[];
}

/** One frame's joint springs, an entry each in meta.joint_springs' order:
 *  the moment (N m, or N on a slide or screw) and the joint's coordinate
 *  (rad or m), NaN where the server sent null. */
export interface FrameJointSprings {
  moment: number[];
  q: number[];
}

/** `/api/turns?screws=1&joint_springs=1`'s two lists (rung X.6), a frame
 *  at a time as the couplings' are: each null where the answer does not
 *  have it (a run with none of the kind); a value that is not a number, or
 *  a column shorter than the answer's `count`, is NaN. */
export function decodeScrewParts(j: unknown): {
  screws: { names: string[]; frames: FrameScrews[] } | null;
  jointSprings: { names: string[]; frames: FrameJointSprings[] } | null;
} | null {
  const o = j as { count?: unknown; screws?: unknown; joint_springs?: unknown } | null;
  if (!o || typeof o.count !== "number") return null;
  const num = (v: unknown): number => (typeof v === "number" ? v : NaN);
  const col = (v: unknown, f: number): number => (Array.isArray(v) ? num(v[f]) : NaN);
  const nameOf = (s: { name?: unknown } | null | undefined): string => (typeof s?.name === "string" ? s.name : "");
  let screws: { names: string[]; frames: FrameScrews[] } | null = null;
  if (Array.isArray(o.screws)) {
    const list = o.screws as ({ name?: unknown; turn?: unknown; torque?: unknown } | null)[];
    const frames: FrameScrews[] = [];
    for (let f = 0; f < o.count; f++) frames.push({ turn: list.map((s) => col(s?.turn, f)), torque: list.map((s) => col(s?.torque, f)) });
    screws = { names: list.map(nameOf), frames };
  }
  let jointSprings: { names: string[]; frames: FrameJointSprings[] } | null = null;
  if (Array.isArray(o.joint_springs)) {
    const list = o.joint_springs as ({ name?: unknown; moment?: unknown; q?: unknown } | null)[];
    const frames: FrameJointSprings[] = [];
    for (let f = 0; f < o.count; f++) frames.push({ moment: list.map((s) => col(s?.moment, f)), q: list.map((s) => col(s?.q, f)) });
    jointSprings = { names: list.map(nameOf), frames };
  }
  return { screws, jointSprings };
}

// ---- the words ------------------------------------------------------------------------

/** A direction in words, to 3 decimals, apart by spaces: "(0 0 1)" (pin.ts
 *  dirWords' form). */
function dirWords(v: readonly number[]): string {
  return `(${v.map((x) => String(Number(x.toFixed(3)) + 0)).join(" ")})`;
}

/** A turn in words: "3.96 rad (227 deg, 0.63 turns)". */
export function turnWords(rad: number): string {
  const deg = Number(((rad * 180) / Math.PI).toPrecision(3));
  const turns = Number((rad / (2 * Math.PI)).toPrecision(3));
  return `${Number(rad.toPrecision(3))} rad (${deg} deg, ${turns} ${Math.abs(turns) === 1 ? "turn" : "turns"})`;
}

/** What it is, in words: "screw, pitch 2 mm a turn, right hand". */
export function screwKindWords(s: Pick<ScrewInfo, "pitch" | "hand">, fmtLength: (m: number) => string): string {
  return `screw, pitch ${fmtLength(s.pitch)} a turn, ${s.hand} hand`;
}

/** The thread's diameter in words where the scene gives it (rung AH.5):
 *  "thread diameter 10 mm, the scene's (drawn at it)"; null where not, so
 *  a screw without it reads as it did. */
export function threadWords(s: Pick<ScrewInfo, "display">, fmtLength: (m: number) => string): string | null {
  const d = s.display?.diameter ?? null;
  return d === null ? null : `thread diameter ${fmtLength(d)}, the scene's (drawn at it)`;
}

/** The tooltip of a screw's pitch line under the pointer: what it is, its
 *  axis and thread; at the frame shown its turn and friction torque (the
 *  run's series); without them (a scene alone, or not loaded), what it
 *  does. */
export function screwTip(s: ScrewInfo, turn: number | null, torque: number | null, fmt: { length: (m: number) => string; torque: (n: number) => string }): { name: string; lines: string[] } {
  const lines = [`${screwKindWords(s, fmt.length)}, along ${dirWords(s.axis)} in ${s.name}'s frame`];
  const thread = threadWords(s, fmt.length);
  if (thread) lines.push(thread);
  const known = (v: number | null): v is number => v !== null && Number.isFinite(v);
  if (known(turn) || known(torque)) {
    lines.push(`turn ${known(turn) ? turnWords(turn) : "-"}`);
    lines.push(`friction torque ${known(torque) ? fmt.torque(torque) : "-"}`);
  } else lines.push(`turns ${s.hand === "right" ? "+" : "-"}1 turn about its axis for each ${fmt.length(s.pitch)} it travels`);
  return { name: s.name, lines };
}

/** What a screw body's row adds to its title: its pitch, hand, thread
 *  radius and how it is drawn. */
export function screwWords(s: ScrewInfo, fmtLength: (m: number) => string): string {
  const thread = threadWords(s, fmtLength);
  return `${screwKindWords(s, fmtLength)} along ${dirWords(s.axis)}, thread radius ${s.radius === null ? `not given${thread ? "" : " (drawn at the viewer's)"}` : fmtLength(s.radius)}${thread ? `, ${thread}` : ""}; drawn as its ${thread ? "thread" : "pitch line"}, shown and hidden with the body`;
}

/** The screw's lines on its body's read-out (rung X.7: a screw is read out
 *  as a slide, its travel, with its turn and friction torque beside): each
 *  value null where not read (a scene alone, a frame not loaded). */
export function screwReadoutLines(s: ScrewInfo, o: { scene: boolean; turn: number | null; torque: number | null }, fmt: { length: (m: number) => string; torque: (n: number) => string }): string[] {
  const none = o.scene ? "none in a scene alone (open its run to see it)" : "- (not loaded yet)";
  const known = (v: number | null): v is number => v !== null && Number.isFinite(v);
  const thread = threadWords(s, fmt.length);
  return [`turn: ${known(o.turn) ? turnWords(o.turn) : none}`, `friction torque: ${known(o.torque) ? fmt.torque(o.torque) : none}`, screwKindWords(s, fmt.length), ...(thread ? [thread] : [])];
}
