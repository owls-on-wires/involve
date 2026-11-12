// The camera's ease to a view (rung N.7, "motion, where it helps"), pure;
// viewer.ts steps it each drawn frame.  A view chosen (Reset view, a
// standard view) is reached in EASE_MS rather than jumped to, so the eye
// keeps its place in the model; with motion reduced it is reached at once.
//
// What never eases: the simulation.  A frame is shown as computed; only
// the camera moves between two of its own poses.  And nothing waits for
// the ease: the view's target pose is decided at once (the tests and any
// later action read it), a drag or a key takes the camera from wherever
// the ease has got to, and a second view chosen mid-way starts from there.
//
// The path: the target point moves in a straight line, the camera's
// direction from it turns on the great circle between the two directions
// and its distance changes geometrically (a zoom of 4x looks even, not
// fast then slow) - the camera swings round the model rather than cutting
// through it.

export type V3 = [number, number, number];

/** How long a view takes to reach (ms): long enough to follow, short
 *  enough never to be waited for. */
export const EASE_MS = 320;

/** Ease-out cubic: quick to leave, gentle to arrive (a view is landed on). */
export function easeOut(t: number): number {
  const u = Math.min(Math.max(t, 0), 1);
  return 1 - (1 - u) ** 3;
}

export interface Pose {
  position: V3;
  target: V3;
}

const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const len = (a: V3): number => Math.hypot(a[0], a[1], a[2]);

/** The pose a fraction `s` (0..1, already eased) of the way from `a` to
 *  `b`: exactly `a` at 0 and exactly `b` at 1. */
export function between(a: Pose, b: Pose, s: number): Pose {
  if (s <= 0) return { position: [...a.position], target: [...a.target] };
  if (s >= 1) return { position: [...b.position], target: [...b.target] };
  const target: V3 = [0, 1, 2].map((k) => a.target[k]! + (b.target[k]! - a.target[k]!) * s) as V3;
  const da = sub(a.position, a.target);
  const db = sub(b.position, b.target);
  const ra = len(da);
  const rb = len(db);
  const r = ra > 0 && rb > 0 ? ra * (rb / ra) ** s : ra + (rb - ra) * s;
  const ua: V3 = ra > 0 ? [da[0] / ra, da[1] / ra, da[2] / ra] : [0, 0, 1];
  const ub: V3 = rb > 0 ? [db[0] / rb, db[1] / rb, db[2] / rb] : ua;
  const dot = Math.min(1, Math.max(-1, ua[0] * ub[0] + ua[1] * ub[1] + ua[2] * ub[2]));
  const om = Math.acos(dot);
  let u: V3;
  if (om < 1e-6) {
    u = ua;
  } else if (Math.PI - om < 1e-3) {
    // opposite directions: no one great circle; turn through any
    // direction square to both (the one nearest the screen's up, +y)
    const k: V3 = Math.abs(ua[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0];
    const d = k[0] * ua[0] + k[1] * ua[1] + k[2] * ua[2];
    const p: V3 = [k[0] - d * ua[0], k[1] - d * ua[1], k[2] - d * ua[2]];
    const pl = len(p);
    const ang = om * s;
    u = [0, 1, 2].map((i) => ua[i]! * Math.cos(ang) + (p[i]! / pl) * Math.sin(ang)) as V3;
  } else {
    const sa = Math.sin((1 - s) * om) / Math.sin(om);
    const sb = Math.sin(s * om) / Math.sin(om);
    u = [0, 1, 2].map((i) => ua[i]! * sa + ub[i]! * sb) as V3;
  }
  return { position: [target[0] + u[0] * r, target[1] + u[1] * r, target[2] + u[2] * r], target };
}

/** An ease under way: from where the camera was to the view chosen. */
export interface Ease {
  from: Pose;
  to: Pose;
  start: number;
  ms: number;
}

/** The pose at time `now` and whether the ease is over. */
export function poseAt(e: Ease, now: number): { pose: Pose; done: boolean } {
  const t = e.ms > 0 ? (now - e.start) / e.ms : 1;
  return t >= 1 ? { pose: between(e.from, e.to, 1), done: true } : { pose: between(e.from, e.to, easeOut(t)), done: false };
}
