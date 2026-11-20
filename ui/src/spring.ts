// The scene's linear springs as the viewer draws them (rung E.3, 1.6.0).
//
// What.  A spring (`tendons.springs`, `/api/nodes?springs=1`) joins a point
// of one body to a point of another body or of the world; its force along
// the line between them is k (L - L0) + c dL/dt.  It is drawn as a coil
// between its two ends, re-laid at every frame: each end placed by its
// body's pose as a node is (PROTOCOL.md, "Placing a mesh": a body-frame
// point p is at X + R(Q) (p - com)), a world end fixed.
//
// Why a coil.  A straight line between the ends would read as a cord, and
// the viewer draws cords (rope.ts) in the tension ramp's colours; a spring
// is not a cord (it pushes as well as pulls) and must not be taken for one.
// The prior art is Project Chrono's ChVisualShapeSpring (a helix of a fixed
// radius and number of turns, laid again as the ends move) and MSC Adams'
// spring graphic (a coil diameter and a number of coils, its pitch the
// length now).
//
// Rung F.7 (1.7.0, issue 0002).  1.6.0 drew every coil at 8 % of its length
// at the lay with 8 turns, and joined it to each end by a straight lead, so
// a 3 mm spring and a 30 mm one looked alike, the size depended on where
// the scene happened to lay the spring, and the leads read as a hinge at
// each body (on radiant-strike-mk2, a 13.6 mm coil around a 10.6 mm helix,
// stretched to a 111 mm pitch).  Now:
// - the coil is drawn with the scene's sizes when it gives them (`diameter`,
//   `wire_diameter`, `turns`, `/api/nodes?springs=1&looks=1`): its outer
//   surface at diameter / 2, its pitch the length now over the turns;
// - without them, at the viewer's size (`coilSize`): a diameter of
//   DEFAULT_COIL_SCENE_FRACTION of the scene's size, the same for every
//   spring of a scene and whatever its length at the lay, a wire of the
//   diameter over DEFAULT_SPRING_INDEX, COIL_TURNS turns; the tooltip says
//   which sizes are the scene's and which the viewer's (`springTip`);
// - the end turns close onto the attachment points: the radius tapers to
//   the axis over END_TAPER_TURNS of a turn at each end, as an extension
//   spring's hook brings the wire to the centre line (Shigley, ch. 10), so
//   there is no straight leg and the load is seen to act along the axis.
//
// Everything here is plain numbers (no three.js), so it is unit tested
// (spring.test.ts); viewer.ts draws the coils (the wire's tube at its true
// diameter, the hairline where it is under a couple of pixels, camera.ts)
// and picks them, main.ts writes the tooltip from `springTip`.

import type { SpringInfo, SpringLooks } from "./api";
import type { BodyPose } from "./rope";

export type V3 = [number, number, number];

/** Without the scene's `diameter`, the coil's outer diameter as a fraction
 *  of the scene's size (the model's largest extent, viewer.ts `size`): the
 *  same for every spring of the scene, whatever its length at the lay (the
 *  1.6.0 rule took 8 % of that length, issue 0002).  On radiant-strike-mk2
 *  (1.3 m) this is 13 mm, beside its springs' real 10.6 mm. */
export const DEFAULT_COIL_SCENE_FRACTION = 0.01;
/** Without the scene's `wire_diameter`, the coil's diameter over this: the
 *  spring index D / d, 8 the middle of the 4 to 12 Shigley recommends. */
export const DEFAULT_SPRING_INDEX = 8;
/** Without the scene's `turns`, this many (Chrono's shape takes a fixed
 *  count too: the pitch is what stretches). */
export const COIL_TURNS = 8;
/** Points a turn: enough that a turn reads round at any zoom the view
 *  allows (rope.ts lays a wrap at 12 a turn at its coarsest). */
export const POINTS_PER_TURN = 24;
/** The turn's share over which the coil's radius closes to the axis at
 *  each end (an extension spring's hook): the wire meets its attachment
 *  point on the axis, with no straight leg. */
export const END_TAPER_TURNS = 0.5;

/** Where a coil size came from: the scene's file, or the viewer's rule. */
export type SizeFrom = "scene" | "viewer";

/** A coil as drawn (m): its outer diameter, its wire's diameter, its
 *  turns, and where each came from. */
export interface CoilSize {
  diameter: number;
  wire: number;
  turns: number;
  from: { diameter: SizeFrom; wire: SizeFrom; turns: SizeFrom };
}

/** The coil a spring is drawn as: each of the scene's sizes where it gives
 *  it (`looks`, api.ts springLooks: null where not), the viewer's rule for
 *  the others.  `sceneSize` (m) is the model's largest extent.  A wire
 *  given without a diameter sets the diameter by the index, so the two
 *  stay in proportion; a diameter given without a wire, the same. */
export function coilSize(looks: Pick<SpringLooks, "diameter" | "wire_diameter" | "turns"> | null, sceneSize: number): CoilSize {
  const D0 = looks?.diameter ?? null;
  const d0 = looks?.wire_diameter ?? null;
  const n0 = looks?.turns ?? null;
  const fallback = DEFAULT_COIL_SCENE_FRACTION * (sceneSize > 0 && isFinite(sceneSize) ? sceneSize : 1);
  const diameter = D0 ?? (d0 !== null ? DEFAULT_SPRING_INDEX * d0 : fallback);
  const wire = d0 ?? diameter / DEFAULT_SPRING_INDEX;
  const turns = n0 ?? COIL_TURNS;
  return { diameter, wire, turns, from: { diameter: D0 !== null ? "scene" : "viewer", wire: d0 !== null ? "scene" : "viewer", turns: n0 !== null ? "scene" : "viewer" } };
}

/** The radius of the wire's centre line about the axis (m): the outer
 *  diameter less the wire, halved, so the coil's outside is the scene's
 *  diameter / 2 (none for a wire as thick as the coil). */
export function helixRadius(size: Pick<CoilSize, "diameter" | "wire">): number {
  return Math.max(size.diameter - size.wire, 0) / 2;
}

/** The coil's radius at a fraction `s` (0..1) of its length, as a share of
 *  its full radius: 0 at each attachment point, rising as a quarter sine
 *  over `taper` (a fraction of the length: END_TAPER_TURNS of a turn) so
 *  the wire leaves the axis at an angle and meets the coil tangent to it. */
export function taperAt(s: number, taper: number): number {
  const e = Math.min(s, 1 - s);
  if (!(taper > 0)) return e > 0 ? 1 : 0;
  return Math.sin((Math.PI / 2) * Math.min(1, Math.max(0, e) / taper));
}

const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const mul = (a: V3, s: number): V3 => [a[0] * s, a[1] * s, a[2] * s];
const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const len = (a: V3): number => Math.sqrt(dot(a, a));

/** q (x y z w) applied to v. */
function rotate(q: [number, number, number, number], v: V3): V3 {
  const [x, y, z, w] = q;
  // v + 2 w (u x v) + 2 u x (u x v), u the vector part
  const cx = y * v[2] - z * v[1];
  const cy = z * v[0] - x * v[2];
  const cz = x * v[1] - y * v[0];
  return [
    v[0] + 2 * (w * cx + (y * cz - z * cy)),
    v[1] + 2 * (w * cy + (z * cx - x * cz)),
    v[2] + 2 * (w * cz + (x * cy - y * cx)),
  ];
}

/** A spring's end in the world: a point of a body at its pose (X + R(Q)
 *  (p - com)), or a world point as written (no pose: the world). */
export function endAt(p: V3, pose: BodyPose | null): V3 {
  return pose ? add(pose.X, rotate(pose.Q, sub(p, pose.com))) : [p[0], p[1], p[2]];
}

/** A spring's two ends in the world at a frame, its bodies' poses given
 *  by `pose` (a body index; null where there is none); null when a body
 *  the spring names has no pose (it is not drawn). */
export function springEnds(s: SpringInfo, pose: (i: number) => BodyPose | null): [V3, V3] | null {
  const pa = s.body_a_index === null ? null : pose(s.body_a_index);
  if (!pa) return null;
  let pb: BodyPose | null = null;
  if (s.body_b_index !== null) {
    pb = pose(s.body_b_index);
    if (!pb) return null;
  }
  return [endAt(s.point_a, pa), endAt(s.point_b, pb)];
}

/** Any unit vector square to a unit vector t (the same choice as
 *  glyphs.ts's `perp`, so a vertical spring's coil starts on +x). */
function perp(t: V3): V3 {
  const o: V3 = Math.abs(t[0]) < 0.9 ? [1, 0, 0] : [0, 1, 0];
  const v = sub(o, mul(t, dot(o, t)));
  const n = len(v);
  return n > 0 ? mul(v, 1 / n) : [0, 0, 1];
}

/** The coil's centre line between `a` and `b` (world, m), 3 numbers a
 *  point: `turns` turns about the line between them at `radius` (the
 *  helix's, `helixRadius`), the pitch the length now over the turns, the
 *  radius closing to the axis over END_TAPER_TURNS of a turn at each end
 *  (`taperAt`), so the first point is `a`, the last `b`, and no straight
 *  leg joins them to the coil.  Ends at one point give the two points
 *  alone (nothing to coil along). */
export function coil(a: V3, b: V3, radius: number, turns = COIL_TURNS): Float32Array {
  const d = sub(b, a);
  const L = len(d);
  if (!(L > 0) || !isFinite(L)) return Float32Array.from([...a, ...b]);
  const u = mul(d, 1 / L);
  const e1 = perp(u);
  const e2 = cross(u, e1);
  const nTurns = turns > 0 && isFinite(turns) ? turns : COIL_TURNS;
  const n = Math.max(2, Math.ceil(nTurns * POINTS_PER_TURN));
  const taper = Math.min(END_TAPER_TURNS / nTurns, 0.5);
  const out = new Float32Array(3 * (n + 1));
  for (let k = 0; k <= n; k++) {
    const s = k / n;
    const th = 2 * Math.PI * nTurns * s;
    const r = radius * taperAt(s, taper);
    const p = add(add(a, mul(u, s * L)), add(mul(e1, r * Math.cos(th)), mul(e2, r * Math.sin(th))));
    out[3 * k] = p[0];
    out[3 * k + 1] = p[1];
    out[3 * k + 2] = p[2];
  }
  // the ends exactly the attachment points (the sine's zero is exact; the
  // sum above is a rounding off)
  out.set(a, 0);
  out.set(b, 3 * n);
  return out;
}

/** The pointer's place against a spring on the screen: the nearest point
 *  of the segment A-B (client pixels) to P, as its fraction `t` along it
 *  and its distance `d` (px). */
export function nearestOnSegment(A: [number, number], B: [number, number], P: [number, number]): { t: number; d: number } {
  const dx = B[0] - A[0];
  const dy = B[1] - A[1];
  const L = dx * dx + dy * dy;
  const t = L > 0 ? Math.min(1, Math.max(0, ((P[0] - A[0]) * dx + (P[1] - A[1]) * dy) / L)) : 0;
  const qx = A[0] + t * dx - P[0];
  const qy = A[1] + t * dy - P[1];
  return { t, d: Math.sqrt(qx * qx + qy * qy) };
}

/** What the tooltip says of a spring `length` long now (m): its name, its
 *  stiffness and length, and its elastic force k (L - L0) where its rest
 *  length is known (positive stretched; the damper's share needs the
 *  speed, which a frame alone does not give), and its travel exceeded.
 *  With the coil as drawn (`size`, rung F.7): its sizes and whether they
 *  are the scene's or the viewer's, and the wire drawn `factor` times its
 *  diameter (the width control) when that is not 1. */
export function springTip(s: SpringInfo, length: number, fmtLength: (m: number) => string, fmtForce: (n: number) => string, size: CoilSize | null = null, factor = 1): { name: string; lines: string[] } {
  const lines = [`spring, k ${formatStiffness(s.stiffness)}, length ${fmtLength(length)}`];
  if (s.rest_length !== null && isFinite(s.rest_length)) {
    const p = s.stiffness * (length - s.rest_length);
    const how = p > 0 ? "stretched" : p < 0 ? "compressed" : "at rest";
    lines.push(`k (L - L0): ${fmtForce(p)}, ${how} (rest length ${fmtLength(s.rest_length)})`);
  }
  if (s.min_length !== null && length < s.min_length) lines.push(`shorter than its travel's ${fmtLength(s.min_length)}`);
  if (s.max_length !== null && length > s.max_length) lines.push(`longer than its travel's ${fmtLength(s.max_length)}`);
  if (size) lines.push(...coilLines(size, fmtLength, factor));
  return { name: s.name, lines };
}

/** The coil's sizes as the tooltip names them, and where they came from:
 *  "the scene's sizes" when all three are the file's, "the viewer's size
 *  (the scene gives none)" when none is, and each named when mixed. */
export function coilLines(size: CoilSize, fmtLength: (m: number) => string, factor = 1): string[] {
  const turns = Number(size.turns.toPrecision(3));
  const out = [`drawn ${fmtLength(size.diameter)} across, wire ${fmtLength(size.wire)}, ${turns} ${turns === 1 ? "turn" : "turns"}`];
  const f = size.from;
  const all = (w: SizeFrom): boolean => f.diameter === w && f.wire === w && f.turns === w;
  if (all("scene")) out.push("the scene's sizes");
  else if (all("viewer")) out.push("the viewer's size: the scene gives none");
  else {
    const named = (w: SizeFrom): string =>
      (["diameter", "wire", "turns"] as const)
        .filter((k) => f[k] === w)
        .join(", ");
    out.push(`the scene's ${named("scene")}; the viewer's ${named("viewer")}`);
  }
  if (factor !== 1) out.push(`wire drawn ${formatFactor(factor)}× its diameter`);
  return out;
}

/** The width control's factor as words show it: 1.5, 2, 8. */
export function formatFactor(f: number): string {
  return String(Number(f.toPrecision(3)));
}

/** A stiffness in N/m, or kN/m and MN/m when large, to 3 significant
 *  figures. */
export function formatStiffness(k: number): string {
  const a = Math.abs(k);
  const [v, unit] = a >= 1e6 ? [k / 1e6, "MN/m"] : a >= 1e3 ? [k / 1e3, "kN/m"] : [k, "N/m"];
  return `${Number(v.toPrecision(3))} ${unit}`;
}
