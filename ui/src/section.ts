// The section plane (rung N.1): which plane cuts the bodies, worked out
// from what the user chose - a reference axis, a mode, a turn, an offset,
// which half is kept, and whether the plane is carried by its body.
//
// Why.  The viewer's first section cut was made for one mechanism: one
// axis, taken from the first sliding body, through the middle of the
// model's box, with sliders ranged for something long and round.  On any
// other mechanism it cut where nobody chose.  Here the reference is
// picked: a world axis, any body that has an axis (a slide's direction, a
// hinge's or a driven body's axis), or the view direction as it was when
// chosen.  The plane either contains that axis (turned about it, moved
// across it) or is normal to it (moved along it).
//
// Where the plane goes.  For a body reference, through that body's own
// axis line: a hinge turns about its axis through its `position`, and a
// slide's line is taken through its `position` too (docs/scene-format.md:
// a body's axis is a world direction at the scene's pose, and a hinge's
// line passes through its position).  For a world or view reference,
// through the centre of what is visible: the box round the visible bodies
// over the run's stroke.  The offset moves it along its normal from there,
// in metres.
//
// The turn's zero.  For a body reference, the plane at turn 0 contains the
// axis and the body's own frame x (normal = axis x body-x), so a part
// drawn square in its frame is cut square to a face at 0 and 90 degrees.
// For a world or view reference, world x crossed with the axis (world y
// when the axis is within about 26 degrees of x), as the first cut did.
//
// Carried or fixed.  A body reference's plane is placed by the body's pose
// at the scene's start (fixed in the world), or by its pose at the frame
// shown (carried: it follows the body, so a plane through a hinged arm
// stays on the arm through the run).  The axis and the line's point are
// put into the body's frame once, from its scene pose, and back into the
// world by whichever pose is used.
//
// The range.  The "move" slider spans the visible bodies' extent along the
// plane's normal, measured from the plane at offset 0, over the stroke
// (the frames the home view's framing samples), less a small inset at each
// end so that the slider's whole travel cuts something.  A carried plane's
// extent is measured in its own place at each frame.
//
// The default.  When every sliding body of a scene shares one axis (one
// direction, and each one's position on the first one's line), the
// reference is that axis, through the first slide, containing it: a
// telescoping mechanism opens cut lengthwise down its middle, as the
// first cut did.  Otherwise the reference is the world axis most nearly
// up (against gravity), and the hint says why.
//
// Plain numbers only (no three.js), so it is unit tested (section.test.ts);
// viewer.ts applies the plane, main.ts wires the controls.

import { STANDARD_UNITS, fmtLength, fmtLengthNumber, type Units } from "./units";
export type V3 = [number, number, number];
export type Q4 = [number, number, number, number]; // x y z w

export type SectionMode = "off" | "contains" | "normal";

/** What a body offers the section tool: its scene fields. */
export interface SectionBody {
  name: string;
  kind: string;
  /** World direction at the scene's pose (null: a fixed or free body). */
  axis: V3 | null;
  /** The body frame's origin at the scene's pose (world, m). */
  position: V3;
  quaternion: Q4;
  /** A point of its axis line at the scene's pose (world, m) where it is
   *  not `position` (rung AC.9: a universal's `axis_a` runs through its
   *  `point`); absent or null: `position`. */
  point?: V3 | null;
}

/** A body of the run's summary as the section tool takes it (rung AC.9,
 *  1.19.0: the hinge's peer surfaces): a cylindrical joint's `axis` (the
 *  body's own, through its position) and a universal's `axis_a` through
 *  its `point` (the summary's `joint`, rung AC.8); a ball and a free body
 *  have no axis. */
export function sectionBodyOf(b: { name: string; kind: string; axis: V3 | null; position: V3; quaternion: Q4; joint?: unknown }): SectionBody {
  const j = b.joint as { axis_a?: unknown; point?: unknown } | null | undefined;
  const v = (x: unknown): V3 | null => (Array.isArray(x) && x.length === 3 && x.every((c) => typeof c === "number" && Number.isFinite(c)) ? [x[0], x[1], x[2]] : null);
  if (b.kind === "universal" && j) return { name: b.name, kind: b.kind, axis: v(j.axis_a), position: b.position, quaternion: b.quaternion, point: v(j.point) };
  return { name: b.name, kind: b.kind, axis: b.axis, position: b.position, quaternion: b.quaternion };
}

export type Reference =
  | { kind: "world"; axis: 0 | 1 | 2 }
  | { kind: "body"; body: number }
  | { kind: "view"; direction: V3 };

export interface SectionSettings {
  mode: SectionMode;
  reference: Reference;
  /** About the axis, degrees (contains only). */
  turnDeg: number;
  /** Along the plane's normal from where offset 0 puts it, metres. */
  offset: number;
  /** Keep the other half. */
  flip: boolean;
  /** A body reference's plane follows the body's pose each frame. */
  carried: boolean;
  /** The cords are cut too (by default only the bodies are). */
  cutCords: boolean;
}

/** A body frame's place in the world: its origin and orientation. */
export interface Pose {
  origin: V3;
  q: Q4;
}

/** A plane: `normal` (unit) and a point on it.  The half kept is the one
 *  with normal . (x - point) <= 0. */
export interface Plane {
  normal: V3;
  point: V3;
}

/** One sample of the stroke: every body's pose at one frame. */
export type PoseSet = Pose[];

/** The share of the extent left off each end of the "move" range, so the
 *  slider's ends still cut something rather than touch the last point. */
export const RANGE_INSET = 0.02;
/** Slides closer than this (radians between directions; metres off the
 *  first one's line, plus the same fraction of its distance from the
 *  origin) share one axis. */
export const SHARED_AXIS_TOL = 1e-6;
/** Below this length a cross product is taken as parallel. */
const PARALLEL = 1e-6;
const WORLD_NAMES = ["X", "Y", "Z"] as const;

// ---- vectors and quaternions ------------------------------------------------

export const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
export const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
export const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
export const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
export const scale = (a: V3, s: number): V3 => [a[0] * s, a[1] * s, a[2] * s];
export const norm = (a: V3): number => Math.hypot(a[0], a[1], a[2]);

export function unit(a: V3): V3 | null {
  const n = norm(a);
  return n > 0 && Number.isFinite(n) ? scale(a, 1 / n) : null;
}

/** v turned by the unit quaternion q (x y z w). */
export function rotate(q: Q4, v: V3): V3 {
  const [x, y, z, w] = q;
  // t = 2 q.xyz x v; v' = v + w t + q.xyz x t
  const t: V3 = [2 * (y * v[2] - z * v[1]), 2 * (z * v[0] - x * v[2]), 2 * (x * v[1] - y * v[0])];
  return [v[0] + w * t[0] + (y * t[2] - z * t[1]), v[1] + w * t[1] + (z * t[0] - x * t[2]), v[2] + w * t[2] + (x * t[1] - y * t[0])];
}

/** v turned back by q (by its conjugate). */
export function unrotate(q: Q4, v: V3): V3 {
  return rotate([-q[0], -q[1], -q[2], q[3]], v);
}

/** q made unit (a scene's quaternion need not be exactly). */
function unitQ(q: Q4): Q4 {
  const n = Math.hypot(q[0], q[1], q[2], q[3]);
  return n > 0 ? [q[0] / n, q[1] / n, q[2] / n, q[3] / n] : [0, 0, 0, 1];
}

/** v turned by `angle` (rad) about the unit axis a, right-handed (Rodrigues). */
export function turnAbout(v: V3, a: V3, angle: number): V3 {
  const c = Math.cos(angle);
  const s = Math.sin(angle);
  return add(add(scale(v, c), scale(cross(a, v), s)), scale(a, dot(a, v) * (1 - c)));
}

// ---- references ---------------------------------------------------------------

/** A body the tool can take its axis from: one with a joint axis (rung
 *  X.7, 1.14.0: a screw's too, the axis it travels along and turns
 *  about; rung AC.9, 1.19.0: a cylindrical joint's, and a universal's
 *  `axis_a`, sectionBodyOf). */
export function hasAxis(b: SectionBody): boolean {
  return (b.kind === "slide" || b.kind === "hinge" || b.kind === "driven" || b.kind === "screw" || b.kind === "cylindrical" || b.kind === "universal") && b.axis !== null && unit(b.axis) !== null;
}

/** A body that travels along its axis: a slide, and a screw (rung X.7: a
 *  linear joint with a turn), whose shared axis is the default
 *  reference's. */
export function travelsAlong(b: SectionBody): boolean {
  return b.kind === "slide" || b.kind === "screw";
}

/** A reference as a string (a select's value; the tests' handle). */
export function refKey(r: Reference): string {
  return r.kind === "world" ? `world:${r.axis}` : r.kind === "body" ? `body:${r.body}` : "view";
}

export interface RefOption {
  key: string;
  label: string;
  /** null for the view, whose direction is taken when it is chosen. */
  reference: Reference | null;
}

/** What the reference menu offers: the three world axes, every body with
 *  an axis (its kind beside its name), and the view direction. */
export function referenceOptions(bodies: SectionBody[]): RefOption[] {
  const out: RefOption[] = [0, 1, 2].map((k) => ({
    key: `world:${k}`,
    label: `world ${WORLD_NAMES[k]}`,
    reference: { kind: "world", axis: k as 0 | 1 | 2 },
  }));
  bodies.forEach((b, i) => {
    if (hasAxis(b)) out.push({ key: `body:${i}`, label: `${b.name} (${b.kind})`, reference: { kind: "body", body: i } });
  });
  out.push({ key: "view", label: "the view direction (taken when chosen)", reference: null });
  return out;
}

/** The world axis most nearly along `up` (gravity's up; z when none). */
export function upAxis(up: V3): 0 | 1 | 2 {
  const a = up.map(Math.abs);
  return (a[0]! > a[1]! && a[0]! > a[2]! ? 0 : a[1]! > a[2]! ? 1 : 2) as 0 | 1 | 2;
}

/** The default reference and why (the file header): the slides' shared
 *  axis, or the world axis most nearly up. */
export function defaultReference(bodies: SectionBody[], up: V3): { reference: Reference; reason: string } {
  const slides = bodies.map((b, i) => ({ b, i })).filter(({ b }) => travelsAlong(b) && hasAxis(b));
  const world = (why: string): { reference: Reference; reason: string } => {
    const k = upAxis(up);
    return { reference: { kind: "world", axis: k }, reason: `world ${WORLD_NAMES[k]} (up), as ${why}` };
  };
  if (!slides.length) return world("the scene has no sliding body");
  const first = slides[0]!;
  const a = unit(first.b.axis!)!;
  let oneLine = true;
  for (const { b } of slides.slice(1)) {
    const c = unit(b.axis!)!;
    if (norm(cross(a, c)) > SHARED_AXIS_TOL) return world("its slides do not share one axis");
    const off = sub(b.position, first.b.position);
    const across = norm(sub(off, scale(a, dot(off, a))));
    if (across > SHARED_AXIS_TOL * (1 + norm(first.b.position))) oneLine = false;
  }
  const n = slides.length;
  if (!oneLine) {
    // parallel, side by side (rung M.3; walk 6: the mast's stages slide
    // in parallel and the note said they "do not share one axis"): the
    // direction they share, as the world axis it lies along when it lies
    // along one (the plane through the visible bodies' centre, cutting
    // every stage lengthwise), else the first slide's own axis
    const k = [0, 1, 2].find((i) => Math.abs(Math.abs(a[i]!) - 1) <= SHARED_AXIS_TOL) as 0 | 1 | 2 | undefined;
    const side = `side by side, not on one line`;
    if (k !== undefined) {
      const isUp = k === upAxis(up);
      return { reference: { kind: "world", axis: k }, reason: `world ${WORLD_NAMES[k]}${isUp ? " (up)" : ""}, the direction ${n === 2 ? "both" : `all ${n}`} sliding bodies share (${side})` };
    }
    return { reference: { kind: "body", body: first.i }, reason: `${first.b.name}'s axis, parallel to ${n === 2 ? "both" : `all ${n}`} sliding bodies' (${side})` };
  }
  return {
    reference: { kind: "body", body: first.i },
    reason:
      n > 2
        ? `${first.b.name}'s axis, shared by all ${n} sliding bodies`
        : n === 2
          ? `${first.b.name}'s axis, shared by both sliding bodies`
          : `${first.b.name}'s axis, the one sliding body's`,
  };
}

/** The settings a run opens with: off, its default reference, no turn,
 *  no offset, the usual half kept, fixed, cords uncut. */
export function defaultSettings(bodies: SectionBody[], up: V3): SectionSettings {
  return { mode: "off", reference: defaultReference(bodies, up).reference, turnDeg: 0, offset: 0, flip: false, carried: false, cutCords: false };
}

/** Whether a reference can be carried (a body's). */
export function canCarry(r: Reference): boolean {
  return r.kind === "body";
}

// ---- the plane ---------------------------------------------------------------

/** The axis line of the reference at a pose set: a unit direction, a point
 *  on it, and the direction the turn's zero is taken from. */
export interface AxisLine {
  axis: V3;
  point: V3;
  zero: V3;
}

/** The reference's axis line: a body's through its position (in its own
 *  frame, from its scene pose, then into the world by `pose` when carried
 *  or by its scene pose when fixed); a world or view axis through
 *  `centre`.  null when the reference is not usable (a body with no axis,
 *  a zero view direction). */
export function axisLine(s: SectionSettings, bodies: SectionBody[], poses: PoseSet, centre: V3): AxisLine | null {
  const r = s.reference;
  if (r.kind === "body") {
    const b = bodies[r.body];
    if (!b || !hasAxis(b)) return null;
    const q0 = unitQ(b.quaternion);
    const local = unrotate(q0, unit(b.axis!)!); // the axis in the body's frame
    const pose = s.carried && poses[r.body] ? poses[r.body]! : { origin: b.position, q: q0 };
    const q = unitQ(pose.q);
    const axis = unit(rotate(q, local))!;
    // the turn's zero: the body's own x, or its y when x is along the axis
    let zero = rotate(q, [1, 0, 0]);
    if (norm(cross(axis, zero)) < PARALLEL) zero = rotate(q, [0, 1, 0]);
    // rung AC.9: a line through a point of its own (a universal's), put
    // in the body's frame and laid by the same pose
    const off = b.point ? unrotate(q0, sub(b.point, b.position)) : null;
    return { axis, point: off ? add(pose.origin, rotate(q, off)) : pose.origin, zero };
  }
  const axis = r.kind === "world" ? (r.axis === 0 ? [1, 0, 0] : r.axis === 1 ? [0, 1, 0] : [0, 0, 1]) as V3 : unit(r.direction);
  if (!axis) return null;
  const zero: V3 = Math.abs(axis[0]) < 0.9 ? [1, 0, 0] : [0, 1, 0];
  return { axis, point: centre, zero };
}

/** The plane at offset 0, before any flip: containing the axis line
 *  (normal = axis x zero, turned about the axis), or normal to it. */
export function basePlane(s: SectionSettings, bodies: SectionBody[], poses: PoseSet, centre: V3): Plane | null {
  const line = axisLine(s, bodies, poses, centre);
  if (!line) return null;
  if (s.mode === "normal") return { normal: line.axis, point: line.point };
  const n0 = unit(cross(line.axis, line.zero))!;
  const normal = unit(turnAbout(n0, line.axis, (s.turnDeg * Math.PI) / 180))!;
  return { normal, point: line.point };
}

/** The plane as cut: moved `offset` along its normal, the normal reversed
 *  when flipped (the kept half is always normal . (x - point) <= 0). */
export function sectionPlane(s: SectionSettings, bodies: SectionBody[], poses: PoseSet, centre: V3): Plane | null {
  const p = basePlane(s, bodies, poses, centre);
  if (!p) return null;
  const point = add(p.point, scale(p.normal, s.offset));
  return { normal: s.flip ? scale(p.normal, -1) : p.normal, point };
}

/** A plane's constant c for normal . x + c = 0 (three.js's form). */
export function planeConstant(p: Plane): number {
  return -dot(p.normal, p.point);
}

// ---- what is visible, and the range ------------------------------------------

/** The points that stand for each body's extent, in its own frame (flat
 *  x y z), with the visible flags: what `visibleBox` and `sectionRange`
 *  measure. */
export interface Extent {
  points: (ArrayLike<number> | null)[];
  visible: boolean[];
}

/** The box round the visible bodies' points over the samples, or null
 *  when nothing visible has a point. */
export function visibleBox(samples: PoseSet[], ext: Extent): { min: V3; max: V3 } | null {
  const min: V3 = [Infinity, Infinity, Infinity];
  const max: V3 = [-Infinity, -Infinity, -Infinity];
  for (const poses of samples)
    ext.points.forEach((pts, i) => {
      const pose = poses[i];
      if (!pts || !pose || ext.visible[i] === false) return;
      const q = unitQ(pose.q);
      for (let k = 0; k + 2 < pts.length; k += 3) {
        const w = add(pose.origin, rotate(q, [pts[k]!, pts[k + 1]!, pts[k + 2]!]));
        for (let j = 0; j < 3; j++) {
          if (w[j]! < min[j]!) min[j] = w[j]!;
          if (w[j]! > max[j]!) max[j] = w[j]!;
        }
      }
    });
  return min[0] <= max[0] ? { min, max } : null;
}

/** The centre of that box (the point a world or view reference's plane
 *  goes through), or null. */
export function visibleCentre(samples: PoseSet[], ext: Extent): V3 | null {
  const b = visibleBox(samples, ext);
  return b ? scale(add(b.min, b.max), 0.5) : null;
}

/** The "move" range (metres along the plane's normal from offset 0): the
 *  visible bodies' extent along it over the samples, each measured from
 *  the plane in its place at that sample (a carried plane moves), less
 *  RANGE_INSET of it at each end.  null when nothing visible has a point.
 *  The flip does not change it: the offset is along the unflipped normal. */
export function sectionRange(s: SectionSettings, bodies: SectionBody[], samples: PoseSet[], ext: Extent, centre: V3): [number, number] | null {
  let lo = Infinity;
  let hi = -Infinity;
  for (const poses of samples) {
    const p = basePlane(s, bodies, poses, centre);
    if (!p) return null;
    const c = dot(p.normal, p.point);
    ext.points.forEach((pts, i) => {
      const pose = poses[i];
      if (!pts || !pose || ext.visible[i] === false) return;
      // n . (origin + R x) = n . origin + (R^T n) . x: the normal taken into
      // the body's frame once, not every point into the world
      const q = unitQ(pose.q);
      const nb = unrotate(q, p.normal);
      const base = dot(p.normal, pose.origin) - c;
      for (let k = 0; k + 2 < pts.length; k += 3) {
        const d = base + nb[0] * pts[k]! + nb[1] * pts[k + 1]! + nb[2] * pts[k + 2]!;
        if (d < lo) lo = d;
        if (d > hi) hi = d;
      }
    });
  }
  if (!(lo <= hi)) return null;
  const inset = (hi - lo) * RANGE_INSET;
  return [lo + inset, hi - inset];
}

/** An offset typed into the mm box, bounded (rung N.6a, the audit's B-6:
 *  1e9 mm was taken as typed, "moved +1000000000.0 mm", everything cut
 *  away): to the visible bodies' whole extent along the normal - the
 *  slider's range with its RANGE_INSET given back at each end - so a typed
 *  offset may still reach just past the last point (nothing left on one
 *  side), never past it.  Unbounded when there is no range (nothing
 *  visible: there is nothing to bound it by); NaN is 0. */
export function clampOffset(offset: number, range: [number, number] | null): number {
  if (!Number.isFinite(offset)) return Number.isNaN(offset) ? 0 : offset;
  if (!range) return offset;
  const [lo, hi] = range;
  // the range is the extent less RANGE_INSET of it at each end:
  // extent = span / (1 - 2 RANGE_INSET)
  const back = ((hi - lo) / (1 - 2 * RANGE_INSET)) * RANGE_INSET;
  return Math.min(Math.max(offset, lo - back), hi + back);
}

// ---- words -------------------------------------------------------------------

/** The reference's name in a sentence: "world Z", "Crank's axis", "the
 *  view direction". */
export function referenceName(r: Reference, bodies: SectionBody[]): string {
  if (r.kind === "world") return `world ${WORLD_NAMES[r.axis]}`;
  if (r.kind === "body") return `${bodies[r.body]?.name ?? "?"}'s axis`;
  return "the view direction";
}

/** The plane named by what defines it, for the panel: "containing
 *  Crank's axis, turned 30 deg, moved +4.00 mm, carried by Crank". */
export function describe(s: SectionSettings, bodies: SectionBody[]): string {
  if (s.mode === "off") return "no section";
  const ref = referenceName(s.reference, bodies);
  const parts = [s.mode === "contains" ? `containing ${ref}` : `normal to ${ref}`];
  if (s.mode === "contains" && s.turnDeg !== 0) parts.push(`turned ${fmtNumber(s.turnDeg)} deg`);
  if (s.offset !== 0) parts.push(`moved ${s.offset > 0 ? "+" : ""}${fmtLength(s.offset)}`);
  if (s.flip) parts.push("the other half kept");
  if (s.carried && s.reference.kind === "body") parts.push(`carried by ${bodies[s.reference.body]?.name ?? "?"}`);
  if (s.cutCords) parts.push("cables cut too");
  return parts.join(", ");
}

/** Metres as millimetres with a precision that suits the size (the
 *  standard units; the settings' length unit and digits are units.ts's
 *  fmtLengthNumber, which this equals with the standard choices). */
export function fmtMm(m: number): string {
  return fmtLengthNumber(m, STANDARD_UNITS);
}

function fmtNumber(v: number): string {
  return Number.isInteger(v) ? String(v) : v.toFixed(1);
}

/** The "move" slider's value in words, for its `aria-valuetext` (rung M.6,
 *  the stranger's walk 4, finding 5: the slider said "2e-15").  The slider
 *  moves in steps of its range over OFFSET_STEPS, from the range's low end,
 *  so an offset of 0 is a step's rounding off zero when the range is not
 *  even about it, and the browser spoke that raw value.  Written as the
 *  offset's box writes it, in the settings' length unit, with the unit; a
 *  value that rounds to zero is written without a sign. */
export function offsetValueText(m: number, u: Units): string {
  const n = fmtLengthNumber(m, u);
  return `${/^-0(\.0*)?$/.test(n) ? n.slice(1) : n} ${u.length}`;
}
