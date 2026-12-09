// The ruler (rung M.2, 1.2.0; the minimum list's "a ruler: measure a
// distance or an angle in the picture").  Pure: main.ts feeds it the
// pointer's candidates and clicks, viewer.ts draws the points and lines,
// the View's Measure section and a label in the 3-D view read it out.
//
// What it does.  A distance between two picked points, or the angle at the
// second of three.  A point is snapped: to a body's frame (its origin, the
// pose the scene and the trajectory give, so the distance between two
// bodies' frames is the scene's own to the float) or a point of a cord
// (the frames' polyline: its ends, tangent points and vias, the solver's
// own points) when one is drawn within SNAP_PX of the pointer, the nearest
// winning; else to the surface of the body under the pointer, where the
// ray meets it; else nothing is picked.  A point on a body (its frame or
// its surface) is kept in the body's own frame and moves with it from
// frame to frame, so a reading follows the mechanism as it plays; a cord's
// point stays where it was picked (a cord has no frame of its own).
//
// The reading is in the settings' length unit (units.ts) and degrees; the
// difference along each world axis is in the title.

export type V3 = [number, number, number];

/** The ruler's mode: off, a distance (two points) or an angle (three, at
 *  the second). */
export type RulerMode = "off" | "distance" | "angle";

/** A point snapped to (main.ts makes them from viewer.ts's candidates). */
export interface Snap {
  kind: "frame" | "cord" | "surface";
  /** World metres, at the frame it was picked. */
  world: V3;
  /** The body it is on (a frame, a surface), or null (a cord). */
  body: number | null;
  /** In words: "the frame of M1", "a point of rope", "the surface of Post". */
  label: string;
}

/** A candidate to snap to and where it is drawn (client pixels). */
export interface Candidate extends Snap {
  x: number;
  y: number;
}

/** A cord's points the ruler offers to snap to (rung AE.5, goal-v1.18.0's
 *  AB.7 note 4): its polyline's points (x, y, z in a row, as a frame and a
 *  route give them), each once.  A closed cord's polyline holds its first
 *  point again at its end (PROTOCOL.md, "A belt"; rope.ts layRope), which
 *  offered point 0 twice, the second named as the last point; so a closed
 *  cord's last point is not offered.  An open cord's are all offered. */
export function cordSnapPoints(points: ArrayLike<number>, closed: boolean): V3[] {
  const out: V3[] = [];
  for (let k = 0; k + 2 < points.length; k += 3) out.push([points[k]!, points[k + 1]!, points[k + 2]!]);
  if (closed && out.length > 1) out.pop();
  return out;
}

/** A point is snapped to a frame or a cord's point drawn within this many
 *  pixels of the pointer. */
export const SNAP_PX = 10;

export interface Ruler {
  mode: RulerMode;
  points: Snap[];
}

export const RULER_OFF: Ruler = { mode: "off", points: [] };

/** How many points the mode measures between. */
export function needed(mode: RulerMode): number {
  return mode === "distance" ? 2 : mode === "angle" ? 3 : 0;
}

/** The mode set (its points cleared); the same mode again turns it off. */
export function setMode(r: Ruler, mode: RulerMode): Ruler {
  return { mode: r.mode === mode ? "off" : mode, points: [] };
}

/** A point picked: added, or, after a complete measure, the start of the
 *  next one. */
export function addPoint(r: Ruler, p: Snap): Ruler {
  if (r.mode === "off") return r;
  const n = needed(r.mode);
  return { mode: r.mode, points: r.points.length >= n ? [p] : [...r.points, p] };
}

/** Whether the measure has all its points. */
export function complete(r: Ruler): boolean {
  return r.mode !== "off" && r.points.length === needed(r.mode);
}

/** The point the pointer would pick: the nearest frame or cord point drawn
 *  within `px` pixels of (x, y), a frame before a cord's point at the same
 *  distance; else the body's surface under the pointer; else null. */
export function snap(x: number, y: number, candidates: readonly Candidate[], surface: Snap | null, px = SNAP_PX): Snap | null {
  let best: Candidate | null = null;
  let bd = px * px;
  for (const c of candidates) {
    if (!Number.isFinite(c.x) || !Number.isFinite(c.y)) continue;
    const d = (c.x - x) ** 2 + (c.y - y) ** 2;
    if (d < bd || (d === bd && best !== null && best.kind !== "frame" && c.kind === "frame")) {
      best = c;
      bd = d;
    }
  }
  if (best) return { kind: best.kind, world: best.world, body: best.body, label: best.label };
  return surface;
}

const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const len = (a: V3): number => Math.hypot(a[0], a[1], a[2]);

/** The distance between two points (metres) and its parts along X, Y, Z. */
export function distance(a: V3, b: V3): { length: number; delta: V3 } {
  const d = sub(b, a);
  return { length: len(d), delta: d };
}

/** The angle at `b` between the lines to `a` and `c` (degrees, 0 to 180);
 *  NaN when either line has no length. */
export function angle(a: V3, b: V3, c: V3): number {
  const u = sub(a, b);
  const v = sub(c, b);
  const lu = len(u);
  const lv = len(v);
  if (!(lu > 0) || !(lv > 0)) return Number.NaN;
  // atan2 of the cross and the dot: exact near 0 and 180 deg, where acos
  // of a rounded cosine is not
  const cr: V3 = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
  return (Math.atan2(len(cr), dot(u, v)) * 180) / Math.PI;
}

/** The measure of points at their places now (world metres): a distance
 *  (m) or an angle (deg), or null until it has its points. */
export function measure(mode: RulerMode, at: readonly V3[]): { kind: "distance"; value: number; delta: V3 } | { kind: "angle"; value: number } | null {
  if (mode === "distance" && at.length === 2) {
    const d = distance(at[0]!, at[1]!);
    return { kind: "distance", value: d.length, delta: d.delta };
  }
  if (mode === "angle" && at.length === 3) {
    const a = angle(at[0]!, at[1]!, at[2]!);
    return Number.isFinite(a) ? { kind: "angle", value: a } : null;
  }
  return null;
}

/** What the Measure section and the label say: the reading, or what to
 *  do next.  `length` and `deg` format a length (with its unit) and an
 *  angle (units.ts). */
export function rulerText(r: Ruler, at: readonly V3[], length: (m: number) => string, deg: (d: number) => string): { reading: string; title: string; prompt: string } {
  // put away: no words (the buttons' titles say what each does; a line
  // here took the View's height from its events list)
  if (r.mode === "off") return { reading: "", title: "", prompt: "" };
  const n = needed(r.mode);
  const m = measure(r.mode, at);
  if (m && r.points.length === n) {
    if (m.kind === "distance") {
      const [dx, dy, dz] = m.delta;
      return {
        reading: `distance ${length(m.value)}`,
        title: `${r.points[0]!.label} to ${r.points[1]!.label}: ${length(m.value)} (along X ${length(dx)}, Y ${length(dy)}, Z ${length(dz)})`,
        prompt: "Click again to measure anew.",
      };
    }
    return {
      reading: `angle ${deg(m.value)} deg`,
      title: `at ${r.points[1]!.label}, between ${r.points[0]!.label} and ${r.points[2]!.label}: ${deg(m.value)} deg`,
      prompt: "Click again to measure anew.",
    };
  }
  // an angle whose corner lies on one of its ends (three clicks on one
  // frame): no angle to read, and said so (M.2's verifier: the prompt
  // indexed past its list and asked for "a point" again)
  if (r.mode === "angle" && r.points.length === n) {
    return {
      reading: "angle undefined",
      title: `at ${r.points[1]!.label}: a line with no length (the corner is on an end), so no angle`,
      prompt: "The angle is undefined: its corner is on one of its ends. Click again to measure anew.",
    };
  }
  const k = r.points.length;
  const which = r.mode === "angle" ? ["the first line's end", "the angle's corner", "the second line's end"][k] : ["the first point", "the second point"][k];
  return { reading: "", title: "", prompt: `Click ${which ?? "a point"} in the view (it snaps to a body's frame or a cable's point within ${SNAP_PX} px, else to a body's surface).` };
}
