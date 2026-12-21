// The scene's loads drawn (rung AN.11, 2.0.0's item 4): each load an arrow
// at its point, along its force, its length scaled against the run's
// largest load, in the loads' colour.  Pure: main.ts asks the server for the
// loads (`/api/nodes?loads=1`, api.ts getLoads), the viewer places each
// arrow from this module's lines by its body's pose, and the side column's
// Loads section lists them with show and hide, as the stops are (stop.ts).
//
// Why.  A press presses nothing visible: before this rung a load had no
// glyph and no row, so a scene whose motion comes from a load showed its
// parts moving for no reason the picture gave (the rendering feedback of
// 2.0.0, group 2).
//
// The force at a frame is the scene's table read as the solver reads it
// (`crates/tendon/src/interp.rs`, NumPy's `interp`): each component linear
// between rows and held at the table's ends, so the arrow shows the force
// the run applied.  A scene alone (no frames) is drawn at t = 0, where the
// scene is laid.
//
// The scale.  Every arrow of a run is drawn against one length: the largest
// load's arrow is LOAD_ARROW_SHARE of the scene's size (the size every
// other symbol's rule reads, viewer.ts `size`), and every other in
// proportion, |F| / F_max of it, so two loads read against each other at a
// glance (the CAE pre-processors' convention; the record).  F_max is the
// largest |F| any load reaches over the run's span, [t0, t1]: the frames'
// first and last time for a run (which `involve run --duration` may have
// moved off the scene's), [0, scenario.duration] for a scene alone.  The
// table is linear between rows and held at its ends, so between two
// consecutive breakpoints (a row's time, or an end of the span) the force
// is linear in t and its size convex: the largest over the span is at one
// of them.  So F_max is |F| at t0, at t1 and at every row strictly between,
// exactly, not sampled; a row past the run's end is a force the run never
// applies and is not read (attempt 3's verifier: 20-belt's table reaches
// 3.0 N where its 1.2 s run reaches 2.1 N).  A span unknown (a summary with
// no duration; the format requires one) reads every row, and the words say
// "over the table".  A load of no force at a frame draws no arrow there.
//
// The arrow ends at its point, its head there and its tail back along the
// force: a press's arrow comes from outside the part it presses and touches
// its face, where an arrow from the point would lie inside the part, hidden
// by its mesh (the record).  Its head is LOAD_HEAD_LINES lines from the tip
// to a ring LOAD_HEAD_SHARE of the scale back (never more than half the
// arrow), a wire cone the pick reads as it reads a stop's block.

import type { ElementReadout } from "./readout";
import type { BodyPose } from "./rope";
import { endAt, type V3 } from "./spring";

/** One load as `/api/nodes?loads=1` answers it (ui/PROTOCOL.md, "The
 *  loads"), with its display field and its draw where asked. */
export interface LoadInfo {
  /** "load 1", "load 2", ...: by its place (the scene names none). */
  name: string;
  body: string;
  body_index: number | null;
  /** In its body's frame (m): the scene's, or the body's centre of mass. */
  point: V3;
  /** The scene leaves `point` out: the solver's point, its body's com. */
  at_com: boolean;
  /** [t, fx, fy, fz] rows (s, N, world), times increasing. */
  force: [number, number, number, number][];
  /** The scene's `color` ("#rrggbb"), or null: the loads' colour. */
  color: string | null;
  /** The scene's `draw`, or null where it gives none (or was not asked). */
  draw: boolean | null;
}

/** The largest load's arrow, as a share of the scene's size (module
 *  header): a sixth of it, long enough to read beside a part, short enough
 *  not to cross the scene. */
export const LOAD_ARROW_SHARE = 0.15;
/** The head's length, as a share of the scale (never more than half the
 *  arrow): one size for every arrow, so a small load's head is not lost. */
export const LOAD_HEAD_SHARE = 0.2;
/** The head's ring's radius, as a share of the head's length. */
export const LOAD_HEAD_WIDTH = 0.35;
/** The head's lines from the tip to its ring (and the ring's corners). */
export const LOAD_HEAD_LINES = 4;

const finite3 = (v: unknown): v is V3 => Array.isArray(v) && v.length === 3 && v.every((x) => typeof x === "number" && Number.isFinite(x));

/** The loads of an answer (`loads`), each read as the protocol gives it; an
 *  entry the app cannot read (a body index, a point or a table that is not
 *  numbers) is left out, never drawn half. */
export function loadsOf(j: unknown): LoadInfo[] {
  const list = j !== null && typeof j === "object" ? (j as { loads?: unknown }).loads : undefined;
  if (!Array.isArray(list)) return [];
  const out: LoadInfo[] = [];
  for (const e of list) {
    if (e === null || typeof e !== "object") continue;
    const o = e as Record<string, unknown>;
    if (typeof o.name !== "string" || typeof o.body !== "string" || !finite3(o.point)) continue;
    const bi = o.body_index;
    if (!(bi === null || (typeof bi === "number" && Number.isInteger(bi) && bi >= 0))) continue;
    if (!Array.isArray(o.force) || !o.force.length) continue;
    const rows = o.force.filter((r): r is [number, number, number, number] => Array.isArray(r) && r.length === 4 && r.every((x) => typeof x === "number" && Number.isFinite(x)));
    if (rows.length !== o.force.length) continue;
    const color = typeof o.color === "string" && /^#[0-9a-fA-F]{6}$/.test(o.color) ? o.color.toLowerCase() : null;
    out.push({ name: o.name, body: o.body, body_index: bi, point: [...o.point] as V3, at_com: o.at_com === true, force: rows, color, draw: typeof o.draw === "boolean" ? o.draw : null });
  }
  return out;
}

/** NumPy's `interp(x, xp, fp)` for one abscissa, as the solver reads a
 *  table (`crates/tendon/src/interp.rs`): held at the ends, the last row
 *  at or before `x` taken where two rows share a time. */
function interp(x: number, xp: readonly number[], fp: readonly number[]): number {
  const n = xp.length;
  if (n === 1 || x > xp[n - 1]!) return fp[n - 1]!;
  if (x < xp[0]!) return fp[0]!;
  // the last j with xp[j] <= x
  let j = 0;
  while (j + 1 < n && xp[j + 1]! <= x) j++;
  if (j === n - 1 || xp[j] === x) return fp[j]!;
  return fp[j]! + ((fp[j + 1]! - fp[j]!) * (x - xp[j]!)) / (xp[j + 1]! - xp[j]!);
}

/** Load `l`'s force at time `t` (N, world), its table read as the solver
 *  reads it. */
export function forceAt(l: { force: readonly (readonly [number, number, number, number])[] }, t: number): V3 {
  const ts = l.force.map((r) => r[0]);
  return [1, 2, 3].map((k) => interp(t, ts, l.force.map((r) => r[k]!))) as V3;
}

/** A force's size, |F| (N). */
export function forceSize(f: V3): number {
  return Math.hypot(f[0], f[1], f[2]);
}

/** The span a run's loads are read over (s): [t0, t1], or null where
 *  it is unknown (module header). */
export type LoadSpan = readonly [number, number] | null;

/** The span of a run's loads (module header): a trajectory's frames' first
 *  and last time; a scene alone's [0, its scenario's duration]; null where
 *  neither is known. */
export function loadSpan(run: { kind: string; time: { frames: number; t0: number; t1: number; scenario_duration: number | null } }): LoadSpan {
  if (run.kind === "trajectory" && run.time.frames > 0 && Number.isFinite(run.time.t0) && Number.isFinite(run.time.t1)) return [run.time.t0, run.time.t1];
  const d = run.time.scenario_duration;
  return typeof d === "number" && Number.isFinite(d) && d >= 0 ? [0, d] : null;
}

/** One load's largest |F| over the span (N): at its two ends and at every
 *  row strictly between (module header); every row where the span is
 *  unknown. */
export function loadPeak(l: Pick<LoadInfo, "force">, span: LoadSpan): number {
  if (span === null) return Math.max(0, ...l.force.map((r) => Math.hypot(r[1], r[2], r[3])));
  const [t0, t1] = span;
  let m = Math.max(forceSize(forceAt(l, t0)), forceSize(forceAt(l, t1)));
  for (const r of l.force) if (r[0] > t0 && r[0] < t1) m = Math.max(m, Math.hypot(r[1], r[2], r[3]));
  return m;
}

/** The run's largest load, F_max (N): the largest of every load's
 *  `loadPeak` over the span (module header). */
export function peakLoad(list: readonly Pick<LoadInfo, "force">[], span: LoadSpan): number {
  let m = 0;
  for (const l of list) m = Math.max(m, loadPeak(l, span));
  return m;
}

/** What F_max is the largest over, in words: "the run" where the span is
 *  known, "the table" where it is not (module header). */
export function spanWords(span: LoadSpan): string {
  return span === null ? "the table" : "the run";
}

/** The length the largest load's arrow is drawn at (m), for a scene of
 *  size `sceneSize`. */
export function loadScale(sceneSize: number): number {
  return LOAD_ARROW_SHARE * sceneSize;
}

/** An arrow's length (m): |F| / F_max of the scale; 0 where the run has no
 *  load of any size. */
export function arrowLength(size: number, peak: number, scale: number): number {
  return peak > 0 && Number.isFinite(size) ? (Math.abs(size) / peak) * scale : 0;
}

/** Two unit vectors square to `u` and to each other. */
function square(u: V3): [V3, V3] {
  const a: V3 = Math.abs(u[0]) < 0.9 ? [1, 0, 0] : [0, 1, 0];
  const d = a[0] * u[0] + a[1] * u[1] + a[2] * u[2];
  const e1: V3 = [a[0] - d * u[0], a[1] - d * u[1], a[2] - d * u[2]];
  const n = Math.hypot(...e1);
  const v: V3 = [e1[0] / n, e1[1] / n, e1[2] / n];
  return [v, [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]];
}

/** An arrow drawn: its tip (the load's point), its tail, and its lines
 *  (the shaft, then the head's LOAD_HEAD_LINES lines from the tip and its
 *  ring), each a polyline in the world (m). */
export interface Arrow {
  tip: V3;
  tail: V3;
  length: number;
  lines: V3[][];
}

/** The arrow of a force `f` at the world point `tip` (module header), or
 *  null where it has no length. */
export function arrowLines(tip: V3, f: V3, peak: number, scale: number): Arrow | null {
  const size = forceSize(f);
  const length = arrowLength(size, peak, scale);
  if (!(length > 0)) return null;
  const u: V3 = [f[0] / size, f[1] / size, f[2] / size];
  const back = (s: number): V3 => [tip[0] - u[0] * s, tip[1] - u[1] * s, tip[2] - u[2] * s];
  const tail = back(length);
  const h = Math.min(LOAD_HEAD_SHARE * scale, length / 2);
  const c = back(h);
  const r = LOAD_HEAD_WIDTH * h;
  const [e1, e2] = square(u);
  const ring: V3[] = [];
  for (let k = 0; k <= LOAD_HEAD_LINES; k++) {
    const a = (2 * Math.PI * k) / LOAD_HEAD_LINES;
    ring.push([c[0] + r * (Math.cos(a) * e1[0] + Math.sin(a) * e2[0]), c[1] + r * (Math.cos(a) * e1[1] + Math.sin(a) * e2[1]), c[2] + r * (Math.cos(a) * e1[2] + Math.sin(a) * e2[2])]);
  }
  const lines: V3[][] = [[tail, tip], ...ring.slice(0, LOAD_HEAD_LINES).map((p) => [tip, p]), ring];
  return { tip, tail, length, lines };
}

/** Load `l`'s arrow at time `t`, its point placed by its body's pose (null:
 *  its body hidden or unknown, or no force there). */
export function loadArrow(l: LoadInfo, t: number, peak: number, scale: number, pose: BodyPose | null): Arrow | null {
  if (!pose) return null;
  return arrowLines(endAt(l.point, pose), forceAt(l, t), peak, scale);
}

/** What the words take: a force's and a length's units. */
export interface LoadFmt {
  force: (n: number) => string;
  length: (m: number) => string;
}

/** Where a load is applied, in words: "at Weight's centre of mass", or "at
 *  (0.00 mm, 0.00 mm, -10.00 mm) in Weight's frame". */
export function loadPointWords(l: LoadInfo, fmt: (m: number) => string): string {
  return l.at_com ? `at ${l.body}'s centre of mass` : `at (${l.point.map((x) => fmt(x)).join(", ")}) in ${l.body}'s frame`;
}

/** How a load's arrow is sized, in words: "drawn 0.75 of the largest
 *  load's arrow (2.00 N)". */
export function loadScaleWords(size: number, peak: number, fmt: LoadFmt): string {
  const share = peak > 0 ? Math.abs(size) / peak : 0;
  return `arrow ${share.toFixed(2)} of the largest load's (${fmt.force(peak)}), its length the force's share`;
}

/** A load's row in Loads: its body beside its name, where and how big in
 *  its title. */
export function loadWords(l: LoadInfo, peak: number, fmt: LoadFmt, span: LoadSpan): { detail: string; title: string } {
  const over = spanWords(span);
  return {
    detail: l.body,
    title: `${l.name}: a force on ${l.body} ${loadPointWords(l, fmt.length)}, from a table of ${l.force.length} row${l.force.length === 1 ? "" : "s"}, at most ${fmt.force(loadPeak(l, span))} over ${over} (${over}'s largest load ${fmt.force(peak)}); drawn as an arrow along the force, its head on the point`,
  };
}

/** The tooltip of a load under the pointer at time `t`: its body and point,
 *  its force there, size and components, and its arrow's share. */
export function loadTip(l: LoadInfo, t: number, peak: number, fmt: LoadFmt): { name: string; lines: string[] } {
  const f = forceAt(l, t);
  const size = forceSize(f);
  return {
    name: l.name,
    lines: [
      `on ${l.body} ${loadPointWords(l, fmt.length)}`,
      `force ${fmt.force(size)}: (${f.map((x) => fmt.force(x)).join(", ")}) world`,
      loadScaleWords(size, peak, fmt),
    ],
  };
}

/** A load's read-out at time `t` (attempt 4 of AN.11, the stop's peer):
 *  its force there from the scene's table (its size and components, world),
 *  where it is applied, its arrow's share of the run's largest load; its
 *  force the value the pinned frame's comparison takes.  The same in a run
 *  and a scene alone: the force is the scene's, not a result of the run. */
export function loadReadout(l: LoadInfo, t: number, peak: number, span: LoadSpan, fmt: LoadFmt): ElementReadout {
  const f = forceAt(l, t);
  const size = forceSize(f);
  const lines = [
    `force: ${fmt.force(size)}, (${f.map((x) => fmt.force(x)).join(", ")}) world, from the scene's table`,
    `on ${l.body} ${loadPointWords(l, fmt.length)}`,
    `${loadScaleWords(size, peak, fmt)}; at most ${fmt.force(loadPeak(l, span))} over ${spanWords(span)}`,
  ];
  return { title: `${l.name} (load)`, lines, values: [{ label: "force", value: size, fmt: fmt.force }] };
}

/** The Loads section's markup (rung AN.11): the Stops section's
 *  (components.ts stopSectionHtml), its ids and title the loads', laid
 *  after the Stops section by main.ts before the sections' heads are wired
 *  (so it folds as theirs do). */
export function loadSectionHtml(): string {
  return (
    '<div class="section">' +
    '<h3 class="section-title"><button id="secLoads" class="section-head" aria-expanded="true" aria-controls="loadList">' +
    '<svg class="chev" aria-hidden="true"><use href="#i-chev-right"/></svg><span>Loads</span><span id="loadCount" class="section-count"></span></button></h3>' +
    '<div id="loadList" class="section-body"></div>' +
    "</div>"
  );
}
