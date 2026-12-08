// The joints of more than one coordinate as the viewer draws, names and
// reads them (rung AC.9, 1.19.0: item 5's app half; the peer is the
// hinge's, CONTRIBUTING's peer table).
//
// What.  A tendon body whose joint has more than one coordinate carries its
// joint in the run's summary (`/api/run`'s `joint`, rung AC.8: its kind, its
// coordinates' names, and the scene's point and axes, in the world at the
// scene's pose, moving with the body's `parent`), and its coordinates over
// the run come from `/api/turns?coords=1` (each body's `q` and `v`, an
// n-vector a frame, tendon.npz's own columns named by `meta.coords`).  Each
// is drawn at its joint as screen-space lines, the screw's way (rung X.7):
//
// - a `ball` as its socket: three great circles about its `point`, the
//   parent's part, with a spoke from the point towards the body's centre of
//   mass, the body's, which is seen to turn;
// - a `universal` as its cross: an arm along `axis_a` through its `point`,
//   the parent's, and an arm along `axis_b`, the body's (carried by both
//   turns);
// - a `cylindrical` joint as the slide's and the hinge's marks on its
//   axis: a rail along `axis` through the body's `position`, the parent's,
//   and a ring about the axis with a spoke, the body's, which travels along
//   the rail and turns about it;
// - a `free` body as itself: no mark (MuJoCo's visualiser draws none for a
//   free joint either; the body is its own mark).
//
// Why two halves (notes: Adams draws a joint's icon in the two parts' frames
// it joins; Featherstone's motion subspace is what the child may do on its
// parent).  The half a joint's coordinates move is the body's; the half
// that holds still against them is its parent's (the world's for a body on
// the world).  So the mark shows the coordinates: a spoke turning in a
// socket, an arm turning against the other, a ring travelling a rail.
//
// Placing.  A point of the scene's world at its pose, w, is put into a
// body's frame once, R(q0)^-1 (w - position) (the summary's position and
// quaternion), and laid each frame by that body's pose, X + R(Q) (p - com)
// (PROTOCOL.md, "Placing a mesh"; spring.ts endAt); the world's points stay
// where the scene put them.
//
// Size.  A joint has no length of its own in the scene, so the mark's
// radius is JOINT_MARK_SCENE_FRACTION of the scene's size, never scaled
// with the body (the screw's rule).
//
// Carried by its body (components.ts jointRowWords): the mark is its body's
// joint, so its body's row shows and hides it and a click on it chooses the
// body; the body's hover and read-out list each coordinate, its rate and
// its drive (coordLines), and the plot and the export each coordinate and
// its rate (plot.ts's `coord` and `coord_rate`).
//
// Everything here is plain numbers (no three.js), so it is unit tested
// (coords.test.ts); viewer.ts draws the lines and picks them, main.ts wires
// the words.

import { endAt, type V3 } from "./spring";
import type { BodyPose } from "./rope";
import { perpOf } from "./screw";
import { coordinateUnit, fmtDrive, fmtNumber, shownCoordinate, type FrameJoints, type JointsMeta, type Q4 } from "./readout";

/** The kinds of joint of more than one coordinate (`/api/run`'s `joint.kind`). */
export const JOINT_KINDS = ["ball", "cylindrical", "universal", "free"] as const;
export type MultiJointKind = (typeof JOINT_KINDS)[number];

/** A body's joint of more than one coordinate as the summary gives it (rung
 *  AC.8): its kind, its coordinates' names in q's order, and the scene's
 *  point and axes (the world at the scene's pose; null where its kind has
 *  none). */
export interface JointInfo {
  kind: MultiJointKind;
  coords: string[];
  point: V3 | null;
  axis: V3 | null;
  axis_a: V3 | null;
  axis_b: V3 | null;
}

const v3 = (v: unknown): V3 | null => (Array.isArray(v) && v.length === 3 && v.every((x) => typeof x === "number" && Number.isFinite(x)) ? [v[0], v[1], v[2]] : null);

/** A summary body's `joint` as the app reads it, or null: none (a body of
 *  one coordinate), or not of its shape (a kind it does not know, names
 *  not strings, a field its kind needs missing: dropped, never drawn
 *  half). */
export function jointOf(b: { joint?: unknown } | null | undefined): JointInfo | null {
  const j = b?.joint as Record<string, unknown> | null | undefined;
  if (!j || typeof j !== "object") return null;
  const kind = j.kind;
  if (typeof kind !== "string" || !(JOINT_KINDS as readonly string[]).includes(kind)) return null;
  if (!Array.isArray(j.coords) || j.coords.length < 2 || !j.coords.every((c) => typeof c === "string")) return null;
  const info: JointInfo = { kind: kind as MultiJointKind, coords: j.coords as string[], point: v3(j.point), axis: v3(j.axis), axis_a: v3(j.axis_a), axis_b: v3(j.axis_b) };
  const need: Record<MultiJointKind, (keyof JointInfo)[]> = { ball: ["point"], cylindrical: ["axis"], universal: ["point", "axis_a", "axis_b"], free: [] };
  return need[info.kind].every((k) => info[k] !== null) ? info : null;
}

/** A coordinate that is a length: a cylindrical's `travel`, a free body's
 *  `x`, `y` and `z` (its centre of mass's travel, m); every other is a turn
 *  (rad).  The read-out's kind for it (readout.ts: "slide" or "hinge"). */
export function coordKind(name: string): "slide" | "hinge" {
  return name === "travel" || name === "x" || name === "y" || name === "z" ? "slide" : "hinge";
}

// ---- the shape ---------------------------------------------------------------------

/** The mark's radius over the scene's size (the model's largest extent,
 *  viewer.ts `size`): chosen larger than a body marker's, so the socket is
 *  seen round a marker drawn at the same point. (The ratio to viewer.ts's
 *  private marker fraction is not quoted here: a quoted ratio would go
 *  stale unseen; AC.9's verifier's minor note 2, rung AC.11.) */
export const JOINT_MARK_SCENE_FRACTION = 0.03;
/** The points a circle of the mark is drawn with. */
export const JOINT_RING_POINTS = 48;
/** The rail's half-length over the mark's radius: a cylindrical's slide is
 *  drawn longer than its ring is wide, so it reads as the line it travels. */
export const RAIL_RADII = 2.5;

/** The mark's radius (m) for a scene of `sceneSize` (m). */
export function jointMarkRadius(sceneSize: number): number {
  return JOINT_MARK_SCENE_FRACTION * (sceneSize > 0 && Number.isFinite(sceneSize) ? sceneSize : 1);
}

/** What a body's frame needs of the summary: its scene pose and its centre
 *  of mass in its frame. */
export interface FrameBody {
  position: V3;
  quaternion: Q4;
  com: V3 | null;
}

const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const mul = (a: V3, s: number): V3 => [a[0] * s, a[1] * s, a[2] * s];
const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a: V3): V3 | null => {
  const l = Math.sqrt(dot(a, a));
  return l > 0 && Number.isFinite(l) ? mul(a, 1 / l) : null;
};

/** v turned by the unit quaternion q (x y z w). */
export function rotate(q: Q4, v: V3): V3 {
  const [x, y, z, w] = q;
  const t: V3 = [2 * (y * v[2] - z * v[1]), 2 * (z * v[0] - x * v[2]), 2 * (x * v[1] - y * v[0])];
  return [v[0] + w * t[0] + (y * t[2] - z * t[1]), v[1] + w * t[1] + (z * t[0] - x * t[2]), v[2] + w * t[2] + (x * t[1] - y * t[0])];
}

const conj = (q: Q4): Q4 => [-q[0], -q[1], -q[2], q[3]];

/** A point of the world at the scene's pose in a body's frame: R(q0)^-1
 *  (w - position); the world's own (unchanged) for no body. */
export function intoFrame(w: V3, b: FrameBody | null): V3 {
  return b ? rotate(conj(b.quaternion), sub(w, b.position)) : [w[0], w[1], w[2]];
}

/** A direction of the world at the scene's pose in a body's frame. */
export function dirIntoFrame(d: V3, b: FrameBody | null): V3 {
  return b ? rotate(conj(b.quaternion), d) : [d[0], d[1], d[2]];
}

/** A circle of `radius` about the unit `axis` through `centre`, as
 *  JOINT_RING_POINTS chords, starting at `centre + radius * from` (`from`
 *  a unit vector square to the axis). */
function circle(centre: V3, axis: V3, from: V3, radius: number): [V3, V3][] {
  const e2 = cross(axis, from);
  const at = (k: number): V3 => {
    const th = (2 * Math.PI * k) / JOINT_RING_POINTS;
    return add(centre, add(mul(from, radius * Math.cos(th)), mul(e2, radius * Math.sin(th))));
  };
  const out: [V3, V3][] = [];
  for (let k = 0; k < JOINT_RING_POINTS; k++) out.push([at(k), at(k + 1)]);
  return out;
}

/** A joint's mark: its segments in the scene's world at its pose, each
 *  half by the body it rides: `parent`'s (laid by the parent's pose, the
 *  world's for a body on the world) and `own`'s (laid by the body's).  A
 *  free body's has none. */
export interface JointMark {
  parent: [V3, V3][];
  own: [V3, V3][];
}

/** The mark of body `b`'s joint at the scene's pose (the world, m), of
 *  radius `r` (jointMarkRadius): what the module's header draws for each
 *  kind. */
export function jointMark(b: FrameBody, j: JointInfo, r: number): JointMark {
  const q0 = b.quaternion;
  switch (j.kind) {
    case "ball": {
      const p = j.point!;
      // the socket: three great circles, about the world's axes at the pose
      const parent = [...circle(p, [1, 0, 0], [0, 1, 0], r), ...circle(p, [0, 1, 0], [0, 0, 1], r), ...circle(p, [0, 0, 1], [1, 0, 0], r)];
      // the spoke: towards the centre of mass (the bob's hang), else the
      // body's own x where the centre of mass is at the point
      const com = add(b.position, rotate(q0, b.com ?? [0, 0, 0]));
      const d = unit(sub(com, p)) ?? rotate(q0, [1, 0, 0]);
      return { parent, own: [[p, add(p, mul(d, r * 1.6))]] };
    }
    case "universal": {
      const p = j.point!;
      const a = unit(j.axis_a!) ?? [0, 0, 1];
      const bb = unit(j.axis_b!) ?? [1, 0, 0];
      return { parent: [[add(p, mul(a, -r)), add(p, mul(a, r))]], own: [[add(p, mul(bb, -r)), add(p, mul(bb, r))]] };
    }
    case "cylindrical": {
      const p = b.position;
      const u = unit(j.axis!) ?? [0, 0, 1];
      const e1 = perpOf(u);
      const rail: [V3, V3] = [add(p, mul(u, -RAIL_RADII * r)), add(p, mul(u, RAIL_RADII * r))];
      return { parent: [rail], own: [...circle(p, u, e1, r), [p, add(p, mul(e1, r))]] };
    }
    case "free":
      return { parent: [], own: [] };
  }
}

/** The mark in its two bodies' frames (laid each frame by `layMark`). */
export interface MarkInFrames {
  parent: [V3, V3][];
  own: [V3, V3][];
}

/** The mark's segments put into their bodies' frames once: the parent's
 *  half into the parent's (null: the world, unchanged), its own into the
 *  body's. */
export function markInFrames(m: JointMark, b: FrameBody, parent: FrameBody | null): MarkInFrames {
  return {
    parent: m.parent.map(([s, e]) => [intoFrame(s, parent), intoFrame(e, parent)]),
    own: m.own.map(([s, e]) => [intoFrame(s, b), intoFrame(e, b)]),
  };
}

/** The mark laid at a frame: each half by its body's pose (spring.ts
 *  BodyPose; null for the parent: the world).  `ownPose` null: not drawn
 *  (its body hidden), null returned. */
export function layMark(m: MarkInFrames, parentPose: BodyPose | null, ownPose: BodyPose | null): [V3, V3][] | null {
  if (!ownPose) return null;
  return [...m.parent.map(([s, e]) => [endAt(s, parentPose), endAt(e, parentPose)] as [V3, V3]), ...m.own.map(([s, e]) => [endAt(s, ownPose), endAt(e, ownPose)] as [V3, V3])];
}

// ---- the series ---------------------------------------------------------------------

/** A body of the run's `coords` series: its name, kind and its columns'
 *  `body:coordinate` names (tendon.npz meta.coords). */
export interface CoordsBody {
  body: string;
  kind: string;
  names: string[];
}

/** One frame's coordinates, an entry a body of the series: its q and v,
 *  an n-vector each (NaN where the server sent null). */
export interface FrameCoords {
  q: number[][];
  v: number[][];
}

/** `/api/turns?coords=1`'s `coords` (rung AC.8) a frame at a time, or
 *  null where the answer has no such list.  A run with no such body
 *  answers `[]`: no bodies, `count` empty frames. */
export function decodeCoords(j: unknown): { bodies: CoordsBody[]; frames: FrameCoords[] } | null {
  const o = j as { count?: unknown; coords?: unknown } | null;
  if (!o || !Array.isArray(o.coords) || typeof o.count !== "number") return null;
  const list = o.coords as ({ body?: unknown; kind?: unknown; names?: unknown; q?: unknown; v?: unknown } | null)[];
  const str = (v: unknown): string => (typeof v === "string" ? v : "");
  const bodies = list.map((c) => ({ body: str(c?.body), kind: str(c?.kind), names: Array.isArray(c?.names) ? c.names.map(str) : [] }));
  const row = (v: unknown, f: number, n: number): number[] => {
    const r = Array.isArray(v) ? (v[f] as unknown) : undefined;
    return Array.from({ length: n }, (_, k) => (Array.isArray(r) && typeof r[k] === "number" ? (r[k] as number) : NaN));
  };
  const frames: FrameCoords[] = [];
  for (let f = 0; f < o.count; f++) frames.push({ q: list.map((c, k) => row(c?.q, f, bodies[k]!.names.length)), v: list.map((c, k) => row(c?.v, f, bodies[k]!.names.length)) });
  return { bodies, frames };
}

/** A coordinate's name without its body: "Platform:a" is "a". */
export function coordName(name: string): string {
  return name.slice(name.lastIndexOf(":") + 1);
}

/** One coordinate of a body at a frame: its name, its q and its rate v
 *  (SI; null not read), its drive (N m on a turn, N on a travel; null not
 *  read) and whether a drive names it. */
export interface CoordReading {
  name: string;
  q: number | null;
  v: number | null;
  drive: number | null;
  driven: boolean;
}

/** Body `body`'s coordinates at a frame: q and v from the coords series
 *  (`bodies` its bodies, `f` the frame's), the drive from the joints'
 *  columns naming the body with each coordinate (`/api/turns?joints=1`'s
 *  `coord`, rung AC.8).  Its coordinates' names are the joint's (`joint`),
 *  so a run not yet read still lists them. */
export function coordReadings(
  body: string,
  joint: JointInfo,
  bodies: readonly CoordsBody[] | null,
  f: FrameCoords | null | undefined,
  meta: JointsMeta | null,
  fj: FrameJoints | null | undefined,
): CoordReading[] {
  const k = bodies ? bodies.findIndex((c) => c.body === body) : -1;
  const ok = (v: number | undefined): number | null => (typeof v === "number" && Number.isFinite(v) ? v : null);
  return joint.coords.map((name, c) => {
    const d = meta ? meta.dofs.findIndex((x) => x.body === body && x.coord === name) : -1;
    return {
      name,
      q: k >= 0 ? ok(f?.q[k]?.[c]) : null,
      v: k >= 0 ? ok(f?.v[k]?.[c]) : null,
      drive: d >= 0 ? ok(fj?.drive[d]) : null,
      driven: d >= 0 && meta!.dofs[d]!.driven,
    };
  });
}

// ---- the words ------------------------------------------------------------------------

/** A direction in words, to 3 decimals: "(0 0 1)" (screw.ts' form). */
function dirWords(v: readonly number[]): string {
  return `(${v.map((x) => String(Number(x.toFixed(3)) + 0)).join(" ")})`;
}

/** What the joint is, in words: "universal joint: a about (0 0 1), b about
 *  (1 0 0), through (0 0 0)". */
export function jointWords(j: JointInfo): string {
  switch (j.kind) {
    case "ball":
      return `ball joint: turns every way about ${dirWords(j.point!)} (rx ry rz, its turn's rotation vector)`;
    case "universal":
      return `universal joint: a about ${dirWords(j.axis_a!)}, b about ${dirWords(j.axis_b!)}, through ${dirWords(j.point!)}`;
    case "cylindrical":
      return `cylindrical joint: turns about and travels along ${dirWords(j.axis!)}`;
    case "free":
      return "free body: x y z its centre of mass's travel, rx ry rz its turn";
  }
}

/** How the mark is drawn, in words (its body's row's title adds it). */
export function markWords(j: JointInfo): string {
  switch (j.kind) {
    case "ball":
      return "drawn as its socket at the point, shown and hidden with the body";
    case "universal":
      return "drawn as its cross at the point, shown and hidden with the body";
    case "cylindrical":
      return "drawn as the slide's rail and the hinge's ring on its axis, shown and hidden with the body";
    case "free":
      return "drawn as the body alone, no joint mark";
  }
}

/** One coordinate's line in the hover and the read-out: "a: 57.3 deg,
 *  rate 28.6 deg/s, drive 0.00172 N m", in the settings' units (a turn in
 *  degrees, a travel in the length unit); "-" where a value is not read;
 *  "no drive" where none names it. */
export function coordLine(r: CoordReading): string {
  const kind = coordKind(r.name);
  const u = coordinateUnit(kind);
  const val = r.q === null ? "-" : `${fmtNumber(shownCoordinate(kind, r.q), kind)} ${u}`;
  const rate = r.v === null ? "-" : `${fmtNumber(shownCoordinate(kind, r.v), kind)} ${u}/s`;
  const drive = r.driven ? `drive ${r.drive === null ? "-" : fmtDrive(kind, r.drive)}` : "no drive";
  return `${r.name}: ${val}, rate ${rate}, ${drive}`;
}

/** The body's coordinates in words, a line each (coordLine), after what
 *  the joint is; a scene alone has no run, said so once. */
export function coordLines(j: JointInfo, readings: readonly CoordReading[], scene: boolean): string[] {
  if (scene) return [jointWords(j), `${j.coords.join(", ")}: none in a scene alone (open its run to see them)`];
  return [jointWords(j), ...readings.map(coordLine)];
}

/** The plotted quantities' label for a coordinate and for its rate: "a,
 *  deg" and "a rate, deg/s". */
export function coordLabel(name: string, rate: boolean): string {
  const u = coordinateUnit(coordKind(name));
  return rate ? `${name} rate, ${u}/s` : `${name}, ${u}`;
}

/** A body's read-out with its coordinates (rung AC.9: the hinge's peer, a
 *  joint of several read out a line a coordinate): readout.ts's for the
 *  body (its stops, contacts and laws; its one drive left out, `bodyForces`
 *  reading only a body's first column) with its "no joint to measure" line
 *  put back by the joint's words and a line a coordinate (coordLines). */
export function withCoordLines<R extends { lines: string[] }>(r: R, j: JointInfo, readings: readonly CoordReading[], scene: boolean): R {
  return { ...r, lines: [...coordLines(j, readings, scene), ...r.lines.filter((l) => !l.endsWith(": no joint to measure"))] };
}
