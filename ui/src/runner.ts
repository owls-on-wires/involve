// A sleeve's runners as the viewer draws them (rung K.8, 1.10.0; the
// runner is goal-v1.10.0's item 1, its protocol rung K.7's).
//
// What.  A runner (`/api/nodes`: `type: "runner"`, PROTOCOL.md "A
// runner") is a cord's inner node that is a material point of a sleeve:
// it slides along a `cylinder` guide of its body with Coulomb friction,
// its place `z` along the guide's axis one of the solver's unknowns
// (`/api/turns?runners=1`, a value a frame, with its normal force on the
// core and the friction along the axis).  A cord with a runner is a
// sleeve, a route of twisted segments over its runners (twist.ts), so the
// viewer draws it from the solve:
//
// - **each runner at its place**: its laid point moved along the guide's
//   unit axis by its frame's z less its laid z, in its body's frame, then
//   posed as the body is; a scene alone, where the scene laid it;
// - **its angle chained** from the segment before it.  The run does not
//   write a runner's turn psi, and the drawing does not need it: the
//   solver turns node j + 1 against node j by the segment's twist,
//   `phi_j = 2 pi n_j + turn_j - turn_{j+1}` (crates/tendon/src/runner.rs,
//   its module doc), a node's angle its laid angle plus its turn, so the
//   helix's angular offset between its two tie points, wrapped, is the one
//   laid, at every frame.  A runner's drawn angle is therefore its
//   segment's first tie point's plus `-theta + off_lay` (twist.ts
//   `SleeveFrame.turn` with the lay's offset), the first end's from its
//   body's pose.  The e2e spec (sleeve.spec.ts) holds that to the file:
//   every drawn runner is a vertex of the run's own polyline, which the
//   solver writes through its runners (runner.rs `SleeveEval::apply`);
// - **the tube's sections at the runners**: each segment's tube from one
//   node's place to the next's (twist.ts `sleeveAt` with these places),
//   its fibres at its own twist and its slack as folds over its own span
//   (twist.ts `foldPlan`), so the bunch is drawn where the runners put it;
// - **a collar at each runner**: a band round the tube a little wider
//   than it, the section the fabric is held at, in the fibres' colour,
//   pointed at for its place, normal force and friction (`runnerTip`).
//
// A runner is carried by its cord, as a twisted segment is (rung J.7): its
// cord's row shows and hides it, a click on it chooses the cord, and its
// place, normal force and friction are quantities of the plot and columns
// of the CSV export (plot.ts `runner_z`, `runner_friction`,
// `runner_normal`, the owner's ruling (a) on K.8's question 4).
//
// Everything here is plain numbers (no three.js), so it is unit tested
// (runner.test.ts); viewer.ts draws it and picks the collars, main.ts
// writes the tooltip.

import type { CableNodes, GuideInfo, NodeInfo } from "./api";
import type { BodyPose } from "./rope";
import { endAt } from "./spring";
import { sleeveAt, type SleeveFrame, type TwistInfo, type V3 } from "./twist";

/** A runner as the viewer names it: its cord, its node on the route, its
 *  body (the guide's) and its guide, the name tendon.npz's `meta.runners`
 *  gives it (`cable:k:body:guide`, rung K.6), its laid point (the body's
 *  frame) and laid z. */
export interface RunnerInfo {
  name: string;
  cable: string;
  cable_index: number;
  node: number;
  body: string;
  body_index: number | null;
  point: V3;
  guide: GuideInfo;
  /** Its laid place along the guide's axis (m): the server's, or the
   *  laid point projected on the axis where the server gave none. */
  z: number;
}

/** The name tendon.npz's `meta.runners` gives a runner (rung K.6, the
 *  owner's ruling of 2026-12-01): its cord, its node, its body, its guide. */
export function runnerName(cable: string, node: number, body: string, guide: string): string {
  return `${cable}:${node}:${body}:${guide}`;
}

const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const mul = (a: V3, s: number): V3 => [a[0] * s, a[1] * s, a[2] * s];
const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const len = (a: V3): number => Math.sqrt(dot(a, a));
const TAU = 2 * Math.PI;

/** A guide's axis made unit (the server sends it unit; a scene's own may
 *  not be), or null for none. */
function unitAxis(g: GuideInfo): V3 | null {
  const n = len(g.axis);
  return n > 0 && isFinite(n) ? mul(g.axis, 1 / n) : null;
}

/** The laid point projected on the guide's axis (m from its point). */
function laidZ(n: Pick<NodeInfo, "point">, g: GuideInfo): number | null {
  const u = unitAxis(g);
  return u ? dot(sub(n.point, g.point), u) : null;
}

/** The scene's runners, cord by cord and each in route order (the order
 *  of tendon.npz's `meta.runners` and of `/api/turns?runners=1`). */
export function runnersOf(cables: readonly Pick<CableNodes, "name" | "nodes">[]): RunnerInfo[] {
  const out: RunnerInfo[] = [];
  cables.forEach((c, ci) => {
    c.nodes.forEach((n, k) => {
      if (n.type !== "runner" || !n.guide) return;
      const z = typeof n.z === "number" && isFinite(n.z) ? n.z : laidZ(n, n.guide);
      if (z === null) return;
      out.push({ name: runnerName(c.name, k, n.body, n.guide.name), cable: c.name, cable_index: ci, node: k, body: n.body, body_index: n.body_index, point: n.point, guide: n.guide, z });
    });
  });
  return out;
}

/** Each runner's index in the run's series (the store's `runnerNames`,
 *  `meta.runners`), matched by name; -1 where the series does not name it. */
export function seriesIndex(runners: readonly Pick<RunnerInfo, "name">[], names: readonly string[] | null): number[] {
  return runners.map((r) => (names ? names.indexOf(r.name) : -1));
}

/** A runner's point in its body's frame at a place `z` along its guide
 *  (null: where the scene laid it): its laid point moved along the unit
 *  axis by z less its laid z, so its distance from the axis is the one
 *  laid. */
export function runnerPoint(n: Pick<NodeInfo, "point" | "guide" | "z">, z: number | null): V3 {
  const g = n.guide;
  if (!g || z === null || !isFinite(z)) return n.point;
  const u = unitAxis(g);
  const z0 = typeof n.z === "number" && isFinite(n.z) ? n.z : laidZ(n, g);
  if (!u || z0 === null) return n.point;
  return add(n.point, mul(u, z - z0));
}

/** A sleeve's segment at a frame as `sleeveFrames` takes it: its twist
 *  (`/api/nodes?twists=1`'s entry) and, for a run's frame, its twist angle
 *  and helix length from the series (null: a scene alone, the lay). */
export interface SegmentAt {
  twist: TwistInfo;
  angle: number | null;
  length: number | null;
}

/** A cord's twisted segments laid at a frame (module header): each one's
 *  tube between its two nodes' places (null where it cannot be laid: a
 *  body without a pose, a runner without its place in the frame), and
 *  each runner's world place, by its node's index.  `segments` are the
 *  cord's, in route order; `nodes` its route (`/api/nodes`); `pose` the
 *  bodies' poses at the frame and `layPose` at the scene's pose (the lay,
 *  whose tie points' angular offsets the frame keeps); `runnerZ` a runner
 *  node's place along its guide at the frame (null: a scene alone, where
 *  the scene laid it; NaN: not known, and its segments not laid). */
export function sleeveFrames(
  segments: readonly SegmentAt[],
  nodes: readonly NodeInfo[],
  pose: (i: number) => BodyPose | null,
  layPose: (i: number) => BodyPose | null,
  runnerZ: (node: number) => number | null,
): { frames: (SleeveFrame | null)[]; places: Map<number, V3> } {
  const places = new Map<number, V3>();
  const frames: (SleeveFrame | null)[] = [];
  // a runner's place along its guide, posed (its angle the laid one, set
  // right below by the chain)
  const posedRunner = (k: number): V3 | null => {
    const n = nodes[k];
    if (!n || n.type !== "runner") return null;
    const z = runnerZ(k);
    if (z !== null && !isFinite(z)) return null;
    const ps = n.body_index === null ? null : pose(n.body_index);
    if (n.body_index !== null && !ps) return null;
    return endAt(runnerPoint(n, z), ps);
  };
  // the tie point the segment before handed on (a runner's chained place)
  let carried: V3 | null = null;
  let broken = false;
  for (const s of segments) {
    const t = s.twist;
    const a = nodes[t.segment];
    const b = nodes[t.segment + 1];
    if (!a || !b || broken) {
      frames.push(null);
      continue;
    }
    if (a.type === "runner" && !carried) {
      // the chain broke before it (a frame without this runner's place)
      frames.push(null);
      broken = true;
      continue;
    }
    const tieA = a.type === "runner" ? carried! : undefined;
    if (b.type !== "runner") {
      frames.push(sleeveAt(t, nodes, pose, s.angle, s.length, tieA ? { a: tieA } : {}));
      carried = null;
      continue;
    }
    const along = posedRunner(t.segment + 1);
    if (!along) {
      frames.push(null);
      broken = true;
      continue;
    }
    // the frame with the runner at its place and its laid angle, which
    // gives the axis, the basis and its place along it ...
    const f0 = sleeveAt(t, nodes, pose, s.angle, s.length, { ...(tieA ? { a: tieA } : {}), b: along });
    // ... and the lay's offset between the tie points, which the solver's
    // twist keeps (module header)
    const lay = sleeveAt(t, nodes, layPose, null, null);
    if (!f0 || !lay) {
      frames.push(null);
      broken = true;
      continue;
    }
    const off = lay.turn + lay.theta;
    const turn = -f0.theta + off;
    const radial = sub(sub(along, f0.centre), mul(f0.u, f0.zb));
    const r = len(radial);
    const placed: V3 = add(add(f0.centre, mul(f0.u, f0.zb)), add(mul(f0.e1, r * Math.cos(turn)), mul(f0.e2, r * Math.sin(turn))));
    places.set(t.segment + 1, placed);
    frames.push(sleeveAt(t, nodes, pose, s.angle, s.length, { ...(tieA ? { a: tieA } : {}), b: placed }));
    carried = placed;
  }
  return { frames, places };
}

/** The vertex of a cord's drawn polyline (3 numbers a point) nearest
 *  each place, and its distance (m): a sleeve's runners are vertices of
 *  the run's own polyline (runner.rs `SleeveEval::apply`), so these split
 *  it into its segments' helices (an event on one sleeves that one alone,
 *  viewer.ts) and the e2e spec reads the distance as the drawing's error. */
export function nearestVertices(points: ArrayLike<number>, places: readonly V3[]): { index: number; distance: number }[] {
  const n = Math.floor(points.length / 3);
  return places.map((p) => {
    let best = -1;
    let d2 = Infinity;
    for (let i = 0; i < n; i++) {
      const dx = points[3 * i]! - p[0];
      const dy = points[3 * i + 1]! - p[1];
      const dz = points[3 * i + 2]! - p[2];
      const e = dx * dx + dy * dy + dz * dz;
      if (e < d2) {
        d2 = e;
        best = i;
      }
    }
    return { index: best, distance: Math.sqrt(d2) };
  });
}

/** The polyline's chords of a sleeve's segment `segment` (from vertex
 *  `from` to vertex `to`, chord i from vertex i to i + 1): the chords
 *  between the vertices of its two runners (`splits`, the runners' vertex
 *  in route order, `nearestVertices`), the cord's first vertex before the
 *  first runner and its last after the last. */
export function segmentChords(segment: number, splits: readonly number[], vertices: number): [number, number] {
  const from = segment === 0 ? 0 : (splits[segment - 1] ?? 0);
  const to = segment < splits.length ? splits[segment]! : vertices - 1;
  return [Math.max(0, from), Math.max(0, Math.min(to, vertices - 1))];
}

// ---- the collar ---------------------------------------------------------------

/** A collar's radius in the tube's radii: just off the wall, so it reads
 *  as a band round the sleeve, not a part of it. */
export const COLLAR_RADII = 1.18;
/** A collar's width along the axis in the tube's radii. */
export const COLLAR_WIDTH_RADII = 0.45;
/** A collar's vertices round a ring (twist.ts SLEEVE_RADIAL's roundness). */
export const COLLAR_RADIAL = 24;

/** A collar's mesh (positions and normals, 3 a vertex; triangles): a band
 *  of radius `radius` round the unit axis `u` through `centre`, `width`
 *  long, centred at `centre`, closed by two flat rims down to `inner` (the
 *  tube's wall), so it is solid from any side.  `e1`, `e2` the basis
 *  round the axis. */
export function collarMesh(centre: V3, u: V3, e1: V3, e2: V3, radius: number, inner: number, width: number): { position: Float32Array; normal: Float32Array; index: Uint32Array } {
  const R = COLLAR_RADIAL;
  // four rings: inner and outer at each face; the band's two (outer, its
  // radial normals) and each rim's two (inner and outer, the axis's)
  const pos: number[] = [];
  const nor: number[] = [];
  const idx: number[] = [];
  const ring = (z: number, r: number, n: (dir: V3) => V3): number => {
    const start = pos.length / 3;
    for (let j = 0; j < R; j++) {
      const phi = (TAU * j) / R;
      const dir = add(mul(e1, Math.cos(phi)), mul(e2, Math.sin(phi)));
      pos.push(...add(add(centre, mul(u, z)), mul(dir, r)));
      nor.push(...n(dir));
    }
    return start;
  };
  const quads = (a: number, b: number): void => {
    for (let j = 0; j < R; j++) {
      const j1 = (j + 1) % R;
      idx.push(a + j, b + j, a + j1, a + j1, b + j, b + j1);
    }
  };
  const h = width / 2;
  // the band
  quads(
    ring(-h, radius, (d) => d),
    ring(h, radius, (d) => d),
  );
  // the rims
  const back = mul(u, -1);
  quads(
    ring(-h, inner, () => back),
    ring(-h, radius, () => back),
  );
  quads(
    ring(h, inner, () => u),
    ring(h, radius, () => u),
  );
  return { position: new Float32Array(pos), normal: new Float32Array(nor), index: new Uint32Array(idx) };
}

// ---- the words -----------------------------------------------------------------

/** A runner's readings at a frame: its place along its guide (m), its
 *  normal force on the core and the friction along the axis (N), each
 *  NaN where the run gave none. */
export interface RunnerReading {
  z: number;
  normal: number;
  friction: number;
}

/** A runner's reading at frame `f` of the run's series (the store's
 *  `runnerNames` order, `index` its place there), or null where the frame
 *  has none. */
export function readingAt(f: { runners?: { z: ArrayLike<number>; normal: ArrayLike<number>; friction: ArrayLike<number> } } | undefined, index: number): RunnerReading | null {
  const r = f?.runners;
  if (!r || index < 0 || index >= r.z.length) return null;
  return { z: r.z[index]!, normal: r.normal[index]!, friction: r.friction[index]! };
}

/** What the tooltip says of a runner (the pass line's "named with their
 *  place, normal and friction"): its cord's name, then its node, body and
 *  guide with the guide's radius and track, its place along the axis
 *  (and how far it has moved from where it was laid), its normal force on
 *  the core, and the friction along the axis with its share of the normal
 *  force (the friction coefficient used where it slides).  A scene alone
 *  (`at` null) says where it is laid. */
export function runnerTip(r: RunnerInfo, at: RunnerReading | null, fmtLength: (m: number) => string, fmtForce: (n: number) => string): { name: string; lines: string[] } {
  const g = r.guide;
  const lines = [`runner, node ${r.node}, on ${r.body}'s guide ${g.name} (radius ${fmtLength(g.radius)}, track ${fmtLength(g.z0)} to ${fmtLength(g.z1)})`];
  if (!at) {
    lines.push(`laid at z ${fmtLength(r.z)} along the guide`);
    return { name: r.cable, lines };
  }
  const moved = at.z - r.z;
  lines.push(isFinite(at.z) ? `place z ${fmtLength(at.z)} along the guide, ${moved >= 0 ? "+" : "-"}${fmtLength(Math.abs(moved))} from its lay${atEnd(at.z, g)}` : "place: not in this frame");
  lines.push(isFinite(at.normal) ? `normal force ${fmtForce(at.normal)} on the core` : "normal force: not in this frame");
  if (isFinite(at.friction)) {
    const share = isFinite(at.normal) && at.normal > 0 ? `, ${Number((Math.abs(at.friction) / at.normal).toPrecision(3))} of the normal force` : "";
    lines.push(`friction ${fmtForce(at.friction)} along the axis${share}`);
  } else lines.push("friction: not in this frame");
  return { name: r.cable, lines };
}

/** A place within this of a track's end (m) is said to be at it: the
 *  solver stops a runner at the end to the double (rung K.3's
 *  a_runner_stops_at_its_tracks_end_and_the_end_carries_the_rest); a
 *  nanometre is far below any length the tooltip prints. */
export const AT_END = 1e-9;

function atEnd(z: number, g: Pick<GuideInfo, "z0" | "z1">): string {
  if (Math.abs(z - g.z0) <= AT_END) return ", at its track's end z0";
  if (Math.abs(z - g.z1) <= AT_END) return ", at its track's end z1";
  return "";
}
