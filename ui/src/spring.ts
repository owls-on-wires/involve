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
// The prior art is Project Chrono's ChVisualShapeSpring: a helix of a fixed
// radius and number of turns between the two ends, laid again as they
// move, so its pitch opens as it stretches and closes as it is compressed.
// Here the helix's radius is a fraction of the spring's length at the lay
// (COIL_FRACTION), fixed for the run, so a spring reads as a spring at
// every scale of scene and stays the same thickness as it moves; a short
// straight lead joins the coil to each end, so the coil is seen to be
// fixed at the points the scene names.
//
// Everything here is plain numbers (no three.js), so it is unit tested
// (spring.test.ts); viewer.ts draws the coils and picks them, main.ts
// writes the tooltip from `springTip`.

import type { SpringInfo } from "./api";
import type { BodyPose } from "./rope";

export type V3 = [number, number, number];

/** The coil's radius as a fraction of the spring's length at the lay: a
 *  coil that reads as one beside its length (Chrono's default shape is
 *  about as slender), and never as wide as the bodies it joins. */
export const COIL_FRACTION = 0.08;
/** Whole turns of the coil between its leads (Chrono's shape takes a
 *  fixed count too: the pitch is what stretches). */
export const COIL_TURNS = 8;
/** Points a turn: enough that a turn reads round at any zoom the view
 *  allows (rope.ts lays a wrap at 12 a turn at its coarsest). */
export const POINTS_PER_TURN = 24;
/** Each lead's share of the spring's length, at each end. */
export const LEAD_FRACTION = 0.08;
/** The wire's radius as a fraction of the coil's. */
export const WIRE_FRACTION = 0.1;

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

/** The coil's radius for a spring `lay` long at the lay (m); `fallback`
 *  (m, the scene's size less a lot) for one laid with its ends together. */
export function coilRadius(lay: number, fallback: number): number {
  return lay > 0 && isFinite(lay) ? COIL_FRACTION * lay : fallback;
}

/** Any unit vector square to a unit vector t (the same choice as
 *  glyphs.ts's `perp`, so a vertical spring's coil starts on +x). */
function perp(t: V3): V3 {
  const o: V3 = Math.abs(t[0]) < 0.9 ? [1, 0, 0] : [0, 1, 0];
  const v = sub(o, mul(t, dot(o, t)));
  const n = len(v);
  return n > 0 ? mul(v, 1 / n) : [0, 0, 1];
}

/** The coil's centre line between `a` and `b` (world, m): a lead from `a`
 *  along the line, COIL_TURNS turns of a helix of `radius` about it, a lead
 *  to `b`; 3 numbers a point.  Ends at one point give the two points
 *  alone (nothing to coil along). */
export function coil(a: V3, b: V3, radius: number): Float32Array {
  const d = sub(b, a);
  const L = len(d);
  if (!(L > 0) || !isFinite(L)) return Float32Array.from([...a, ...b]);
  const u = mul(d, 1 / L);
  const e1 = perp(u);
  const e2 = cross(u, e1);
  const n = COIL_TURNS * POINTS_PER_TURN;
  const out = new Float32Array(3 * (n + 3));
  const put = (k: number, p: V3): void => {
    out[3 * k] = p[0];
    out[3 * k + 1] = p[1];
    out[3 * k + 2] = p[2];
  };
  put(0, a);
  const lead = LEAD_FRACTION * L;
  for (let k = 0; k <= n; k++) {
    const s = k / n;
    const th = 2 * Math.PI * COIL_TURNS * s;
    const along = lead + s * (L - 2 * lead);
    put(k + 1, add(add(a, mul(u, along)), add(mul(e1, radius * Math.cos(th)), mul(e2, radius * Math.sin(th)))));
  }
  put(n + 2, b);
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
 *  speed, which a frame alone does not give), and its travel exceeded. */
export function springTip(s: SpringInfo, length: number, fmtLength: (m: number) => string, fmtForce: (n: number) => string): { name: string; lines: string[] } {
  const lines = [`spring, k ${formatStiffness(s.stiffness)}, length ${fmtLength(length)}`];
  if (s.rest_length !== null && isFinite(s.rest_length)) {
    const p = s.stiffness * (length - s.rest_length);
    const how = p > 0 ? "stretched" : p < 0 ? "compressed" : "at rest";
    lines.push(`k (L - L0): ${fmtForce(p)}, ${how} (rest length ${fmtLength(s.rest_length)})`);
  }
  if (s.min_length !== null && length < s.min_length) lines.push(`shorter than its travel's ${fmtLength(s.min_length)}`);
  if (s.max_length !== null && length > s.max_length) lines.push(`longer than its travel's ${fmtLength(s.max_length)}`);
  return { name: s.name, lines };
}

/** A stiffness in N/m, or kN/m and MN/m when large, to 3 significant
 *  figures. */
export function formatStiffness(k: number): string {
  const a = Math.abs(k);
  const [v, unit] = a >= 1e6 ? [k / 1e6, "MN/m"] : a >= 1e3 ? [k / 1e3, "kN/m"] : [k, "N/m"];
  return `${Number(v.toPrecision(3))} ${unit}`;
}
