// A chosen body's state at the frame shown (rung N.6, the audit's F-1):
// its joint's coordinate and speed, its drive's force or torque and the
// force at each of its stops.  Pure: main.ts asks it for the words and
// the numbers, and draws them in the info panel.
//
// Why these and where they come from.  "How far has it moved, how fast,
// and what holds it" is the first question a mechanism's claim asks (a
// stage risen so far, an angle at a cord's peak, a stop holding at rest),
// and before this nothing on screen answered it (the audit's REPORT.md,
// F-1).
//
// - The coordinate and the speed come from the frames the app already
//   has, for any run (the ruling, 1.1.0's N.5 record): a hinge's (or a
//   driven body's) angle is the frame's `angle`, the joint's own; a
//   slide's travel is its centre of mass along its axis from where the
//   run starts.  The summary's `com` is worked out from frame 0 (X0 =
//   position + R(q0) com, PROTOCOL.md), so (X - position - R(q0) com) .
//   axis is X - X0 along the axis: frame 0 need not be loaded to say it.
//   The speed is the difference of the neighbouring frames' coordinates
//   over their times (central where both are loaded, one-sided at an end
//   or beside a gap): what the frames hold, not the solver's own rate
//   (tendon.npz `v`), which the read-out does not ask for; the two agree
//   to the frames' spacing (the e2e suite prints by how much).
// - The forces come from the run's `tendon.npz` (`/api/turns?joints=1`):
//   each moving body's `drive` (a prescribed joint's force or torque, a
//   motor's own torque where its joint runs free) and each stop's
//   `stop_force`.  A run with no such file (a particle run) has them in
//   no file the viewer reads, and the read-out says so rather than
//   showing a zero.
//
// Units on screen: mm and mm/s for a slide, degrees and deg/s for a
// hinge, N for a slide's drive and every stop, N m for a hinge's drive -
// as the settings' standard units; a length unit or a force unit chosen
// in the settings is used instead (units.ts, rung N.7).

import { formatStiffness } from "./spring";
import { formatNewtons } from "./tension";
import { fmtForce, fmtLength, fmtNumber as fmtDigits, fmtTorque, quiet, toLengthUnit, units } from "./units";

export type V3 = [number, number, number];
export type Q4 = [number, number, number, number];

/** What the read-out needs of a body (the summary's fields). */
export interface JointBody {
  name: string;
  kind: string;
  axis: V3 | null;
  position: V3;
  quaternion: Q4;
  com: V3 | null;
  /** The body its joint is on (rung M.4b, serial joints; the summary's
   *  `parent` through `/api/run?chain=1`), null or absent for the world. */
  parent?: string | null;
}

/** A body moves on a joint the read-out can measure (rung X.7, 1.14.0: a
 *  screw too, its coordinate its travel). */
export function hasJoint(kind: string): boolean {
  return kind === "slide" || kind === "hinge" || kind === "driven" || kind === "screw";
}

/** A slide measures in metres, a hinge in radians; a screw (rung X.7) is a
 *  linear joint with a turn: its coordinate is its travel along its axis in
 *  metres (tendon.npz's `q`), its drive a force on that travel
 *  (docs/outputs.md, `drive`), and its turn beside it (screw.ts). */
export function isLinear(kind: string): boolean {
  return kind === "slide" || kind === "screw";
}

function rotate(q: Q4, v: V3): V3 {
  const [x, y, z, w] = q;
  const cx = y * v[2] - z * v[1];
  const cy = z * v[0] - x * v[2];
  const cz = x * v[1] - y * v[0];
  return [
    v[0] + 2 * (w * cx + (y * cz - z * cy)),
    v[1] + 2 * (w * cy + (z * cx - x * cz)),
    v[2] + 2 * (w * cz + (x * cy - y * cx)),
  ];
}

/** The joint's coordinate at a frame (SI: m along a slide's axis from
 *  where the run starts, rad for a hinge's angle), from the frame's
 *  centre of mass `X` and `angle`; null for a body with no joint (or a
 *  slide with no axis). */
export function coordinate(b: JointBody, X: V3, angle: number): number | null {
  if (b.kind === "hinge" || b.kind === "driven") return Number.isFinite(angle) ? angle : null;
  // a screw's travel is a slide's (rung X.7): its turn about its axis
  // leaves X - X0's component along the axis as it was (the frame's
  // `angle` is its turn, not its coordinate)
  if (!isLinear(b.kind) || !b.axis) return null;
  const n = Math.hypot(b.axis[0], b.axis[1], b.axis[2]);
  if (!(n > 0)) return null;
  const c = rotate(b.quaternion, b.com ?? [0, 0, 0]);
  const d: V3 = [X[0] - b.position[0] - c[0], X[1] - b.position[1] - c[1], X[2] - b.position[2] - c[2]];
  return (d[0] * b.axis[0] + d[1] * b.axis[1] + d[2] * b.axis[2]) / n;
}

/** One frame's poses as the frames carry them (decode.ts): each body's
 *  centre of mass `X` (nb x 3) and rotation `Q` (nb x 4, x y z w), in the
 *  world, and its joint's own `angle`. */
export interface Poses {
  X: ArrayLike<number>;
  Q?: ArrayLike<number>;
  angle: ArrayLike<number>;
}

function mulQ(a: Q4, b: Q4): Q4 {
  const [ax, ay, az, aw] = a;
  const [bx, by, bz, bw] = b;
  return [
    aw * bx + ax * bw + ay * bz - az * by,
    aw * by - ax * bz + ay * bw + az * bx,
    aw * bz + ax * by - ay * bx + az * bw,
    aw * bw - ax * bx - ay * by - az * bz,
  ];
}

function conjQ(q: Q4): Q4 {
  return [-q[0], -q[1], -q[2], q[3]];
}

/** The index of body `i`'s parent among `bodies`, or -1 (on the world, or
 *  a name the list does not have). */
export function parentIndex(bodies: readonly JointBody[], i: number): number {
  const p = bodies[i]?.parent;
  return p ? bodies.findIndex((b) => b.name === p) : -1;
}

/** Body `i`'s joint coordinate at a frame (SI), for any body of a run
 *  (rung M.4b).  A body on the world is `coordinate`'s.  A chained body's
 *  is its own, relative to its parent: a hinge's the frame's `angle` (the
 *  joint's own already); a slide's the travel along its axis in its
 *  parent's frame from the scene pose, which is tendon.npz's `q` - the
 *  frames are world poses, so the parent's motion since the scene pose
 *  is taken off first: its rotation r = Q_p q_p^-1 and its frame's origin
 *  O_p = X_p - R(Q_p) com_p, and the child's centre of mass is brought
 *  back to the scene pose as position_p + r^-1 (X - O_p), whose offset
 *  from the scene's centre of mass (position + R(q) com) along the axis
 *  is the travel.  Measuring along the world axis from X, as a body on
 *  the world is measured, would count the parent's motion as the
 *  slide's. */
export function bodyCoordinate(bodies: readonly JointBody[], i: number, f: Poses): number | null {
  const b = bodies[i];
  if (!b) return null;
  const X: V3 = [f.X[3 * i] as number, f.X[3 * i + 1] as number, f.X[3 * i + 2] as number];
  const k = parentIndex(bodies, i);
  if (k < 0 || !isLinear(b.kind)) return coordinate(b, X, f.angle[i] as number);
  if (!b.axis || !f.Q) return null;
  const n = Math.hypot(b.axis[0], b.axis[1], b.axis[2]);
  if (!(n > 0)) return null;
  const p = bodies[k]!;
  const Qp: Q4 = [f.Q[4 * k] as number, f.Q[4 * k + 1] as number, f.Q[4 * k + 2] as number, f.Q[4 * k + 3] as number];
  const Xp: V3 = [f.X[3 * k] as number, f.X[3 * k + 1] as number, f.X[3 * k + 2] as number];
  const cp = rotate(Qp, p.com ?? [0, 0, 0]);
  const back = conjQ(mulQ(Qp, conjQ(p.quaternion)));
  const r = rotate(back, [X[0] - Xp[0] + cp[0], X[1] - Xp[1] + cp[1], X[2] - Xp[2] + cp[2]]);
  const c = rotate(b.quaternion, b.com ?? [0, 0, 0]);
  const d: V3 = [
    p.position[0] + r[0] - b.position[0] - c[0],
    p.position[1] + r[1] - b.position[1] - c[1],
    p.position[2] + r[2] - b.position[2] - c[2],
  ];
  return (d[0] * b.axis[0] + d[1] * b.axis[1] + d[2] * b.axis[2]) / n;
}

/** The largest magnitude body `i`'s coordinate is worked from at a frame
 *  (rateFloor's `mag`): a hinge's angle; a slide's centre of mass
 *  component, and a chained slide's parent's too (its travel is the
 *  difference of the two). */
export function coordinateMagnitude(bodies: readonly JointBody[], i: number, f: Poses): number {
  const b = bodies[i];
  if (!b || !isLinear(b.kind)) return Math.abs(f.angle[i] as number);
  const m = (j: number): number => Math.max(Math.abs(f.X[3 * j] as number), Math.abs(f.X[3 * j + 1] as number), Math.abs(f.X[3 * j + 2] as number));
  const k = parentIndex(bodies, i);
  return k < 0 ? m(i) : Math.max(m(i), m(k));
}

/** The words for a body's kind in a list or a title: "hinge", or "hinge
 *  on Upper" for a chained body (rung M.4b: the read-out names the
 *  parent). */
export function kindWords(b: { kind: string; parent?: string | null }): string {
  return b.parent ? `${b.kind} on ${b.parent}` : b.kind;
}

/** The rate of a coordinate at frame `i` of `n`, by the difference of its
 *  neighbours: central where both are loaded, one-sided where one is,
 *  null where neither is (or the times do not advance).  `at(k)` is the
 *  coordinate at frame k or null if that frame is not loaded; `time(k)`
 *  its time. */
export function rate(i: number, n: number, at: (k: number) => number | null, time: (k: number) => number): number | null {
  const here = at(i);
  const prev = i > 0 ? at(i - 1) : null;
  const next = i < n - 1 ? at(i + 1) : null;
  const d = (a: number, b: number, ka: number, kb: number): number | null => {
    const dt = time(kb) - time(ka);
    return dt > 0 ? (b - a) / dt : null;
  };
  if (prev !== null && next !== null) return d(prev, next, i - 1, i + 1);
  if (here === null) return null;
  if (next !== null) return d(here, next, i, i + 1);
  if (prev !== null) return d(prev, here, i - 1, i);
  return null;
}

/** A joint's speed at frame `i` of `n` (rung M.6): `rate`'s difference of
 *  the frames, but at the run's first and last frames, where only one
 *  neighbour exists and the one-sided difference lags half a frame (the
 *  stranger's walk 1: the counterweight's car, released from rest, read
 *  -5.3018 mm/s at frame 0), the solver's own rate when the run's
 *  tendon.npz gave it (`solver(k)`: tendon.npz `v`, SI, or null).  Inside
 *  the run the central difference stands: it is the frames' own, and
 *  agrees with the solver's to the frames' precision (features.spec F-1). */
export function speedAt(
  i: number,
  n: number,
  at: (k: number) => number | null,
  time: (k: number) => number,
  solver: (k: number) => number | null,
): number | null {
  if (i === 0 || i === n - 1) {
    const v = solver(i);
    if (v !== null && Number.isFinite(v)) return v;
  }
  return rate(i, n, at, time);
}

/** The solver's rate of the joint of body `name` at a frame, from its
 *  joints (`FrameJoints.rate`), or null. */
export function solverRate(name: string, meta: JointsMeta | null, fj: FrameJoints | undefined): number | null {
  if (!meta || !fj?.rate) return null;
  const k = meta.dofs.findIndex((d) => d.body === name);
  const v = k < 0 ? undefined : fj.rate[k];
  return typeof v === "number" && Number.isFinite(v) ? v : null;
}

/** The spacing of float32 numbers at magnitude `m` (one unit in the last
 *  place): the frames' positions and angles come as float32 (decode.ts),
 *  so a coordinate read from one is known to about this much. */
export function f32Ulp(m: number): number {
  const a = Math.abs(m);
  if (!Number.isFinite(a)) return NaN;
  if (a < 2 ** -126) return 2 ** -149; // subnormal: the smallest step
  return 2 ** (Math.floor(Math.log2(a)) - 23);
}

/** The least rate `rate` can tell from rest at frame `i` (SI; the closing
 *  walk-through, round 5: the winch's carriage at rest read "speed:
 *  -0.0014901 mm/s").  A coordinate is worked out from a frame's float32
 *  centre of mass (or angle), each component rounded to half a unit in
 *  its last place; the difference of two frames is then uncertain by up
 *  to one unit of the larger magnitude in each component, along the axis
 *  by `axisSum` of them (the sum of the axis' components over its length,
 *  1 to the square root of 3), and the rate by that over the frames'
 *  time apart.  The carriage at 0.48 m from the origin steps by 2.98e-8 m;
 *  over its neighbours' 0.02 s that is 1.49e-6 m/s, the very number it
 *  read: a rate at or under this is the files' rounding, not a motion.
 *  `mag(k)` is frame k's largest magnitude (a slide's centre of mass
 *  component, a hinge's angle) or null if not loaded; the neighbours are
 *  rate's own. */
export function rateFloor(i: number, n: number, mag: (k: number) => number | null, time: (k: number) => number, axisSum = 1): number {
  const pick = (a: number, b: number): number => {
    const ma = mag(a);
    const mb = mag(b);
    const dt = time(b) - time(a);
    if (ma === null || mb === null || !(dt > 0)) return 0;
    return (f32Ulp(Math.max(ma, mb)) * axisSum) / dt;
  };
  const prev = i > 0 && mag(i - 1) !== null;
  const next = i < n - 1 && mag(i + 1) !== null;
  if (prev && next) return pick(i - 1, i + 1);
  if (mag(i) === null) return 0;
  if (next) return pick(i, i + 1);
  if (prev) return pick(i - 1, i);
  return 0;
}

/** A slide's axis' components summed over its length (rateFloor's
 *  `axisSum`): 1 along a world axis, up to the square root of 3. */
export function axisSum(b: JointBody): number {
  if (!isLinear(b.kind) || !b.axis) return 1;
  const n = Math.hypot(b.axis[0], b.axis[1], b.axis[2]);
  return n > 0 ? (Math.abs(b.axis[0]) + Math.abs(b.axis[1]) + Math.abs(b.axis[2])) / n : 1;
}

// ---- the joints' forces (/api/turns?joints=1) ---------------------------------

/** The run's joints as tendon.npz names them: each moving body (`driven`:
 *  the scene drives it) and each stop with its two bodies. */
export interface JointsMeta {
  /** `coord` (rung AC.9): the column's coordinate on a run with a body of
   *  more than one (`/api/turns?joints=1`'s `coord`, rung AC.8), each such
   *  body named once a column; absent on every other run. */
  dofs: { body: string; driven: boolean; coord?: string }[];
  stops: { name: string; body_a: string; body_b: string }[];
}

/** One frame's forces: a drive a moving body (`meta.dofs`' order), a
 *  force a stop; NaN where the file had a value JSON cannot carry. */
export interface FrameJoints {
  drive: number[];
  force: number[];
  /** Each moving body's rate (SI: m/s, rad/s; `&rates=1`, rung M.6), when
   *  the server sent it. */
  rate?: number[];
}

/** The `joints` of an `/api/turns?joints=1` answer: the meta, and each
 *  of its `count` frames' forces.  null if the answer has none (an older
 *  server) or is not of that shape. */
export function parseJoints(j: unknown): { meta: JointsMeta; frames: FrameJoints[] } | null {
  const o = j as { count?: unknown; joints?: { dofs?: unknown; stops?: unknown } };
  const jo = o?.joints;
  if (!jo || !Array.isArray(jo.dofs) || !Array.isArray(jo.stops) || typeof o.count !== "number") return null;
  const count = o.count;
  const str = (v: unknown): string => (typeof v === "string" ? v : "");
  const num = (v: unknown): number => (typeof v === "number" ? v : NaN);
  const dofs = jo.dofs as { body?: unknown; coord?: unknown; driven?: unknown; drive?: unknown; rate?: unknown }[];
  const stops = jo.stops as { name?: unknown; body_a?: unknown; body_b?: unknown; force?: unknown }[];
  const meta: JointsMeta = {
    dofs: dofs.map((d) => (typeof d.coord === "string" ? { body: str(d.body), driven: d.driven === true, coord: d.coord } : { body: str(d.body), driven: d.driven === true })),
    stops: stops.map((s) => ({ name: str(s.name), body_a: str(s.body_a), body_b: str(s.body_b) })),
  };
  const col = (v: unknown, f: number): number => (Array.isArray(v) ? num(v[f]) : NaN);
  const frames: FrameJoints[] = [];
  for (let f = 0; f < count; f++) {
    const fj: FrameJoints = { drive: dofs.map((d) => col(d.drive, f)), force: stops.map((s) => col(s.force, f)) };
    if (dofs.length > 0 && dofs.every((d) => Array.isArray(d.rate))) fj.rate = dofs.map((d) => col(d.rate, f));
    frames.push(fj);
  }
  return { meta, frames };
}

/** A body's forces at a frame: its drive (null when it has no joint in
 *  the file) and whether the scene drives it, and every stop it is one
 *  of the two bodies of. */
export function bodyForces(
  name: string,
  meta: JointsMeta,
  fj: FrameJoints | undefined,
): { drive: number | null; driven: boolean; stops: { name: string; force: number }[] } {
  const k = meta.dofs.findIndex((d) => d.body === name);
  const stops: { name: string; force: number }[] = [];
  meta.stops.forEach((s, i) => {
    if (s.body_a === name || s.body_b === name) stops.push({ name: s.name, force: fj ? (fj.force[i] ?? NaN) : NaN });
  });
  return { drive: k < 0 ? null : fj ? (fj.drive[k] ?? NaN) : NaN, driven: k >= 0 && meta.dofs[k]!.driven, stops };
}

// ---- the words -----------------------------------------------------------------

/** A coordinate in the units shown: the length unit for a slide (mm by
 *  default), degrees for a hinge. */
export function shownCoordinate(kind: string, v: number): number {
  return isLinear(kind) ? toLengthUnit(v) : (v * 180) / Math.PI;
}

/** The unit a body's coordinate is shown in. */
export function coordinateUnit(kind: string): string {
  return isLinear(kind) ? units().length : "deg";
}

/** About five significant figures, at least one decimal (a joint creeping
 *  by hundredths of a mm still reads; a stage at 1300 mm reads to 0.1);
 *  a slide's with the settings' length digits (units.ts). */
export function fmtNumber(v: number, kind = ""): string {
  return fmtDigits(v, isLinear(kind) ? units().lengthDigits : 0);
}

/** A drive's force (a slide's, N) or torque (a hinge's, N m). */
export function fmtDrive(kind: string, v: number): string {
  if (!Number.isFinite(v)) return "-";
  return isLinear(kind) ? fmtForce(v) : fmtTorque(v);
}

/** What the read-out shows, line by line, and its numbers (for the
 *  tests and the plot: in the units shown). */
export interface Readout {
  title: string;
  lines: string[];
  coordinate: number | null;
  speed: number | null;
  drive: number | null;
  /** Whether its drive line reads a drive: false for "drive: none
   *  (nothing drives it)", whose pinned comparison is left out (M.6, walk
   *  2's finding 7: "drive: 0 N now, 0 N pinned" under "drive: none"). */
  driven: boolean;
  stops: { name: string; force: number }[];
  /** The contacts on the body with their normal forces (rung Y.8, 1.15.0:
   *  ruling 2 (a), a contact read and compared as a stop is; contact.ts
   *  bodyContacts), none where the run has none or a scene alone. */
  contacts: { name: string; force: number }[];
  /** The laws on the body with their forces (rung Z.7, 1.16.0: the
   *  contact's peer, a law `q_b >= f(q_a)` a stop on body_b's coordinate
   *  that body_a's turn moves; law.ts bodyLaws), none where the run has
   *  none or a scene alone. */
  laws?: BodyLaw[];
}

/** A law on a body as its read-out lists it (law.ts bodyLaws): its name,
 *  its force at the frame (law_force, on body_b's coordinate: N on a
 *  slide, N m on a hinge; NaN not read), `slideB` whether body_b is a
 *  slide (the force's unit), and `on` body_b's name where the body read
 *  is body_a (the force is the one on b's coordinate, said so), else
 *  null. */
export interface BodyLaw {
  name: string;
  force: number;
  slideB: boolean;
  on: string | null;
}

/** A law's force in a body's read-out: in body_b's unit (fmtDrive: a
 *  slide's N, a hinge's N m), "on B" after it on body_a's. */
export function lawForceWords(l: Pick<BodyLaw, "slideB" | "on">, v: number): string {
  const w = Number.isFinite(v) ? fmtDrive(l.slideB ? "slide" : "hinge", v) : "-";
  return l.on === null ? w : `${w} on ${l.on}`;
}

/** Why a run's drive and stop forces are not shown (the read-out's line
 *  when `bodyForces` gave none): a scene alone has no run; a run drawn
 *  through its points (no cords' turns asked: a particle run) has them in
 *  no file the viewer reads (its trajectory.npz holds `motor_torque`, but
 *  the viewer reads that file's points, not its torques: the verifier of
 *  N.6 part 2 found the old words, "in none of this run's files", untrue);
 *  a turns or joints request the server refused or that failed says so,
 *  with its message; else they are still coming. */
export function forcesWhy(o: { scene: boolean; tendon: boolean; turnsError: string | null; jointsError: string | null }): string {
  if (o.scene) return "a scene alone has no run";
  if (!o.tendon) return "in no file the viewer reads (a particle run)";
  if (o.turnsError) return `not read (${o.turnsError})`;
  if (o.jointsError) return `not read (${o.jointsError})`;
  return "not loaded yet";
}

/** The sizes the read-out's numbers have in the run (plot.ts,
 *  `quantityScale`), each in the unit it is shown in: a value under a
 *  millionth of its size is the solver's residue and its words read 0
 *  (units.ts, `quiet`; the closing walk-through, item 1).  Left out:
 *  shown as it is.  Only the words: the numbers the read-out returns stay
 *  the files' own, which the e2e suite holds them to number for number. */
export interface ReadoutScales {
  coordinate?: number;
  speed?: number;
  /** The least speed the frames can tell from rest (SI, `rateFloor`): a
   *  speed at or under it reads 0. */
  speedFloor?: number;
  drive?: number;
  force?: number;
}

/** The read-out of body `b` at a frame: `coord` its coordinate (SI) or
 *  null, `speed` its rate (SI) or null, `forces` from the run's joints or
 *  null for a run whose files hold none (`why` says which); `scales` the
 *  sizes that tell residue from a value. */
export function readout(
  b: JointBody,
  coord: number | null,
  speed: number | null,
  forces: ReturnType<typeof bodyForces> | null,
  why: string,
  scene = false,
  scales: ReadoutScales = {},
  contacts: readonly { name: string; force: number }[] = [],
  laws: readonly BodyLaw[] = [],
): Readout {
  const lines: string[] = [];
  const lin = isLinear(b.kind);
  const unit = coordinateUnit(b.kind);
  const q = (v: number, scale: number | undefined): number => (scale === undefined ? v : quiet(v, scale));
  const c = coord === null ? null : shownCoordinate(b.kind, coord);
  const s = speed === null ? null : shownCoordinate(b.kind, speed);
  const still = speed !== null && scales.speedFloor !== undefined && Math.abs(speed) <= scales.speedFloor;
  const title = `${b.name} (${kindWords(b)})`;
  if (!hasJoint(b.kind)) lines.push(`${b.kind}: no joint to measure`);
  else if (scene) {
    // a scene alone has no frames: nothing has moved and nothing is
    // loading (N.6's second pass: "travel from frame 0: -" and "speed: -
    // (no neighbouring frame loaded)" read as if something were coming)
    lines.push(`${lin ? "travel" : "angle"}, speed and forces: none in a scene alone (open its run to see them)`);
    return { title, lines, coordinate: null, speed: null, drive: null, driven: false, stops: [], contacts: [], laws: [] };
  } else {
    // a chained body's coordinate is its own on its parent (rung M.4b): a slide's from the scene
    // pose, as tendon.npz's `q` (bodyCoordinate), a hinge's the joint's angle
    const label = b.parent ? `${lin ? "travel" : "angle"} on ${b.parent}` : lin ? "travel from frame 0" : "angle";
    lines.push(`${label}: ${c === null ? "-" : `${fmtNumber(q(c, scales.coordinate), b.kind)} ${unit}`}`);
    lines.push(`speed: ${s === null ? "- (no neighbouring frame loaded)" : `${fmtNumber(still ? 0 : q(s, scales.speed), b.kind)} ${unit}/s`}`);
  }
  let drive: number | null = null;
  let driven = false;
  const stops = forces?.stops ?? [];
  if (forces === null) {
    if (hasJoint(b.kind)) lines.push(`drive and stop forces: ${why}`);
  } else {
    if (forces.drive !== null) {
      drive = forces.drive;
      const shown = q(drive, scales.drive);
      driven = forces.driven || shown !== 0;
      lines.push(driven ? `drive: ${fmtDrive(b.kind, shown)}` : "drive: none (nothing drives it)");
    }
    for (const st of stops) lines.push(`stop ${st.name}: ${formatNewtons(q(st.force, scales.force))}`);
  }
  // rung Y.8: each contact on the body, its normal force read as a stop's
  // (a frame not loaded: "-")
  const own = scene ? [] : [...contacts];
  for (const ct of own) lines.push(`contact ${ct.name}: ${Number.isFinite(ct.force) ? formatNewtons(q(ct.force, scales.force)) : "-"}`);
  // rung Z.7: each law on the body after its contacts, its force read as
  // a stop's (the contact's peer), in body_b's unit
  const ownLaws = scene ? [] : [...laws];
  for (const l of ownLaws) lines.push(`law ${l.name}: ${lawForceWords(l, q(l.force, scales.force))}`);
  return { title, lines, coordinate: c, speed: s, drive, driven, stops, contacts: own, laws: ownLaws };
}

// ---- a cord's and a spring's read-out (rung F.8, 1.7.0) ------------------------
//
// A cable or a spring selected (selection.ts) is read out on the same card
// as a body, at the frame shown: what a maker reads it for.  A cord: its
// tension (the most along it, the number its row's peak, the plot and the
// overload event take) and its length (the laid rope's chords and what the
// line does not draw, rope.ts: a fillet's corner, a wrap come off; the part
// wound on drums named), with its overload limit where it has one.  A
// spring: its force (tendon.npz's `spring_force`, `/api/turns?springs=1`;
// where the run's series is not read, its elastic part k (L - L0) from the
// length drawn, said so), its length and its stiffness.  A scene alone has
// no run, so no tension and no run's force: a cord's card says it has no
// tension, and a spring's gives k (L - L0) at the lay where the scene gives
// a rest length (the elastic force the lay implies, said so) and no force
// where it gives none; both give the length as laid (rung F.8, attempt 3:
// the sentence said a spring's force was never given in a scene alone).

// ---- sizes from the scene (rung AN.10, 2.0.0's item 4) ----------------------------------
//
// Each symbol the viewer draws has sizes: a slot's line, a contact's and a
// law's mark, a damper's barrel, a rack's line, a coupling's kind and its
// gears' plane.  The scene may give each one (`docs/viewer.md`, "What the
// scene controls"); where it leaves one out, the viewer's rule sizes it, as
// it did before the scene could say.  The pointer's read-out (the tooltip,
// and the card when the element is chosen) names every size it was drawn
// at and whose it is, so a maker reading a drawing knows which numbers are
// theirs and which are the viewer's invention.

/** Whose a drawn size is: the scene's (it gives the field) or the rule's
 *  (the viewer's, the scene leaving it out). */
export type SizeFrom = "scene" | "rule";

/** One size a symbol is drawn at: what it is ("line", "mark"), its value in
 *  words (the settings' units, already formatted), and whose. */
export interface DrawnSize {
  what: string;
  value: string;
  from: SizeFrom;
}

/** Whose, in words: "the scene's" or "the rule's". */
export function fromWords(from: SizeFrom): string {
  return from === "scene" ? "the scene's" : "the rule's";
}

/** A symbol's sizes in one read-out line: "drawn at: line 80.0 mm, the
 *  scene's; pin 6.00 mm across, the rule's"; null for none. */
export function sizeWords(sizes: readonly DrawnSize[]): string | null {
  if (!sizes.length) return null;
  return `drawn at: ${sizes.map((s) => `${s.what} ${s.value}, ${fromWords(s.from)}`).join("; ")}`;
}

/** A size given by the scene where it is a positive finite number, else
 *  the rule's `rule`, and whose. */
export function sizeOr(given: number | null | undefined, rule: number): { value: number; from: SizeFrom } {
  return given !== null && given !== undefined && Number.isFinite(given) && given > 0 ? { value: given, from: "scene" } : { value: rule, from: "rule" };
}

/** One value of an element's read-out: its name, its value (SI: N or m;
 *  null not known) and its words in the settings' units. */
export interface ElementValue {
  label: string;
  value: number | null;
  fmt: (v: number) => string;
}

/** A cable's or a spring's read-out: its title, its lines, and its values
 *  (the pinned frame's comparison takes them, compare.ts). */
export interface ElementReadout {
  title: string;
  lines: string[];
  values: ElementValue[];
}

/** A cord's read-out at a frame: `tension` the most along it (N; null not
 *  loaded), `slack` whether the tension scale reads that as slack, `length`
 *  the laid rope's (m) and its part wound on drums, `limit` its overload
 *  limit (N; null none), `scene` a scene alone (no tension). */
export function cableReadout(o: {
  name: string;
  scene: boolean;
  tension: number | null;
  slack: boolean;
  length: { total: number; stored: number } | null;
  limit: number | null;
  /** Its twisted segments at the frame (rung J.7, 1.9.0: a twisted
   *  segment is read out with its cord, which carries it): each one's
   *  twist (rad) and helix length (m) from the run's series, null where
   *  not read, and its rest length at the lay. */
  twists?: readonly { segment: number; angle: number | null; length: number | null; rest: number | null }[];
  /** Its runners at the frame (rung K.8, 1.10.0: a runner is read out
   *  with its cord, which carries it): each one's node, place along its
   *  guide (m), normal force and friction (N) from the run's series, null
   *  where not read. */
  runners?: readonly { node: number; z: number | null; normal: number | null; friction: number | null }[];
}): ElementReadout {
  const lines: string[] = [];
  const values: ElementValue[] = [];
  if (o.scene) lines.push("tension: none in a scene alone (open its run to see it)");
  else {
    const T = o.tension;
    lines.push(`tension, the most along it: ${T === null || !Number.isFinite(T) ? "- (not loaded yet)" : o.slack ? `slack (${formatNewtons(T)})` : formatNewtons(T)}`);
    values.push({ label: "tension", value: T, fmt: formatNewtons });
    if (o.limit !== null && Number.isFinite(o.limit) && o.limit > 0) {
      lines.push(`overload limit: ${formatNewtons(o.limit)}${T !== null && Number.isFinite(T) ? `, ${Math.round((100 * T) / o.limit)} % of it now` : ""}`);
    }
  }
  const L = o.length;
  if (L && Number.isFinite(L.total)) {
    lines.push(`length${o.scene ? " as laid" : ""}: ${fmtLength(L.total)}${L.stored > 0 ? `, ${fmtLength(L.stored)} of it wound on drums` : ""}`);
  } else lines.push("length: -");
  values.push({ label: "length", value: L && Number.isFinite(L.total) ? L.total : null, fmt: (v) => fmtLength(v) });
  for (const t of o.twists ?? []) {
    const ok = (v: number | null): v is number => v !== null && Number.isFinite(v);
    const turns = ok(t.angle) ? t.angle / (2 * Math.PI) : null;
    const state = ok(t.length) && ok(t.rest) ? (t.length < t.rest ? `, slack by ${fmtLength(t.rest - t.length)}` : `, stretch ${Number((t.length / t.rest).toPrecision(4))}`) : "";
    lines.push(`twisted segment ${t.segment}: ${turns !== null ? `${Number(turns.toPrecision(3))} ${Math.abs(turns) === 1 ? "turn" : "turns"}` : "-"}, length ${ok(t.length) ? fmtLength(t.length) : "-"}${state}`);
    values.push({ label: `twist ${t.segment}`, value: turns, fmt: (v) => `${Number(v.toPrecision(3))} turns` });
    values.push({ label: `twisted length ${t.segment}`, value: ok(t.length) ? t.length : null, fmt: (v) => fmtLength(v) });
  }
  for (const r of o.runners ?? []) {
    const ok = (v: number | null): v is number => v !== null && Number.isFinite(v);
    lines.push(`runner ${r.node}: z ${ok(r.z) ? fmtLength(r.z) : "-"}, normal force ${ok(r.normal) ? formatNewtons(r.normal) : "-"}, friction ${ok(r.friction) ? formatNewtons(r.friction) : "-"}`);
    values.push({ label: `runner ${r.node} place`, value: ok(r.z) ? r.z : null, fmt: (v) => fmtLength(v) });
    values.push({ label: `runner ${r.node} normal force`, value: ok(r.normal) ? r.normal : null, fmt: formatNewtons });
    values.push({ label: `runner ${r.node} friction`, value: ok(r.friction) ? r.friction : null, fmt: formatNewtons });
  }
  return { title: `${o.name} (cable)`, lines, values };
}

/** A spring's read-out at a frame: `force` the run's (N, positive
 *  stretched; null where the run's series is not read), `length` (m; the
 *  series' or the drawn ends'), its stiffness and rest length; `scene` a
 *  scene alone. */
export function springReadout(o: { name: string; scene: boolean; stiffness: number; rest_length: number | null; force: number | null; length: number | null }): ElementReadout {
  const lines: string[] = [];
  const values: ElementValue[] = [];
  const L = o.length !== null && Number.isFinite(o.length) ? o.length : null;
  const L0 = o.rest_length !== null && Number.isFinite(o.rest_length) ? o.rest_length : null;
  const how = (f: number): string => (f > 0 ? "stretched" : f < 0 ? "compressed" : "at rest");
  if (o.force !== null && Number.isFinite(o.force)) {
    lines.push(`force: ${formatNewtons(o.force)}, ${how(o.force)}`);
    values.push({ label: "force", value: o.force, fmt: formatNewtons });
  } else if (L !== null && L0 !== null) {
    // the elastic part alone: a frame gives no speed for the damper's
    const f = o.stiffness * (L - L0);
    lines.push(`force: k (L - L0) ${formatNewtons(f)}, ${how(f)}${o.scene ? " at the lay" : " (the run's force not read)"}`);
    values.push({ label: "force", value: f, fmt: formatNewtons });
  } else {
    lines.push(`force: ${o.scene ? "none in a scene alone (open its run to see it)" : "- (not loaded yet)"}`);
    values.push({ label: "force", value: null, fmt: formatNewtons });
  }
  lines.push(`length${o.scene ? " as laid" : ""}: ${L === null ? "-" : fmtLength(L)}`);
  values.push({ label: "length", value: L, fmt: (v) => fmtLength(v) });
  lines.push(`k: ${formatStiffness(o.stiffness)}${L0 !== null ? `, rest length ${fmtLength(L0)}` : ""}`);
  return { title: `${o.name} (spring)`, lines, values };
}
