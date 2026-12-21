// The scene's force laws as the viewer draws and names them (rung AD.7,
// 1.20.0: goal-v1.20.0's item 5, its app half; the peer is the spring).
//
// What.  A force law (`forces[]`, `/api/nodes?forces=1`, rung AD.6)
// is a force along the line between a point of `body_a` and a point of
// `body_b` (or of the world), a law of that line's length L and its rate,
// positive a pull: a magnet's pull `F0 (g0 / (g0 + L))^2` (or its table)
// with L its gap, a damper's `c dL/dt`, a bumper's push `k (L - L0) + c
// dL/dt` while `L < L0`, never a pull, 0 while open (ui/PROTOCOL.md).  Each
// frame the run gives its force and length (`/api/turns?forces=1`,
// tendon.npz's `force_law_force` and `force_law_length`).
//
// The glyphs.  Each is laid again every frame between its two points placed
// by their bodies' poses (spring.ts `springEnds`, the spring's rule), as
// polylines in the world (`forceGlyph`), drawn as the law's profile is, a
// screen-space line (viewer.ts), so a glyph has no wire to widen:
// - a magnet as its two faces at its gap (`magnetGlyph`): a disc square to
//   the line at each point with a back plate `MAGNET_THICKNESS_SHARE` of
//   its radius behind it, away from the other face, so the gap drawn
//   between the two faces is exactly L, the law's g (a pot magnet against
//   its armature plate, as a holding magnet's catalogue draws it);
// - a damper as a dashpot (`damperGlyph`): a cylinder on body_a's point of
//   a fixed length, `DAMPER_CYLINDER_SHARE` of its length at the scene's
//   lay, and a rod from body_b's point to a piston inside it; the piston
//   sits mid-cylinder at the lay and travels with L, clamped at the
//   cylinder's bottom and mouth, so the rod is seen to slide out as the
//   ends part and a damper that runs far still reads as one, its rod long
//   (the textbook dashpot, Simscape's translational damper; Adams scales
//   the whole glyph instead, which hides the stroke);
// - a bumper as a pad (`bumperGlyph`): a short cylinder on body_a's point,
//   its free face at L0 toward body_b's while open, at L (on body_b's
//   point) while compressed, its radius then grown as sqrt(L0 / L) (rubber
//   keeps its volume, pi r^2 L) up to `BUMPER_BULGE_MAX` times; body_b's
//   point a small striker disc.  A bumper whose free length the server
//   does not know (null: the model refused the scene) is drawn at its
//   length now, and its words say so.
// Their size is the spring's default: a radius of half
// `DEFAULT_COIL_SCENE_FRACTION` of the scene's size, so a force law reads
// as wide as a spring the scene gives no diameter.
//
// Coloured by its kind (`/api/nodes?forces=1&looks=1`'s `color`, the
// server's `FORCE_COLOURS`), as a spring by the scene's; the palette's
// spring colour where the answer gives none (theme.ts forceLawColour).
//
// The scene's display fields (rung AH.6, 1.23.0: goal-v1.23.0's item 3;
// `size` and `color` since AH.3, `/api/nodes?forces=1&looks=1&display=1`'s
// `size` and `scene_color` since AH.4): the glyph at the scene's `size`
// across its line (its radius half of it, `glyphRadius`), in the scene's
// colour before its kind's.  Without them each is drawn by the rule above,
// point for point (forcelaw.test.ts).
//
// Listed in a Force laws section of its own after the Laws
// (components.ts), a row each with show and hide, kept by a reload
// (viewmemory.ts `hiddenForces`), selected (selection.ts kind `force`),
// read out with its force and length and compared as an element, plotted
// and exported (plotted.ts `FORCE_PLOTTED`), and named by its
// `magnet_release` and `bumper_strike` events (rung AD.5), whose dot is
// drawn at the glyph's own place (`ForceGlyph.dot`).
//
// Plain numbers (no three.js): forcelaw.test.ts.

import { decodeDisplay, decodeSizes, type ForceDisplay, type SizesOf } from "./api";
import { sizeOr, sizeWords, type DrawnSize, type ElementReadout, type ElementValue, type SizeFrom } from "./readout";
import { DEFAULT_COIL_SCENE_FRACTION, endAt, formatStiffness, type V3 } from "./spring";
import type { BodyPose } from "./rope";

/** The kinds a force law is (the scene format's `kind`, the protocol's). */
export const FORCE_KINDS = ["magnet", "damper", "bumper"] as const;
export type ForceKind = (typeof FORCE_KINDS)[number];

/** One force law as `/api/nodes?forces=1` gives it (rung AD.6): its ends
 *  and its kind's parameters, each null where its kind has none or the
 *  answer gives none. */
export interface ForceInfo {
  name: string;
  kind: ForceKind;
  body_a: string;
  body_a_index: number | null;
  point_a: V3;
  /** null for the world. */
  body_b: string | null;
  body_b_index: number | null;
  point_b: V3;
  /** A magnet's holding force (N) at its contact gap g0 (m), or its table
   *  of [gap m, force N] rows (F0 and g0 then null). */
  F0: number | null;
  g0: number | null;
  table: [number, number][] | null;
  /** A damper's or a bumper's damping (N s/m). */
  damping: number | null;
  /** A bumper's stiffness (N/m) and its free length at the lay (m; null:
   *  not known, the model refused the scene). */
  stiffness: number | null;
  rest_length: number | null;
  /** The kind's colour with `looks=1` ("#rrggbb"), null without it. */
  color: string | null;
  /** Its display fields as the scene gives them (rung AH.6: `display=1`'s
   *  `size` and `scene_color`, api.ts decodeDisplay); absent or null where
   *  it gives none (the rule's). */
  display?: ForceDisplay;
  /** A damper's barrel `length` as the scene gives it (rung AN.10: `/api/
   *  nodes?forces=1&sizes=1`, api.ts decodeSizes); absent or null: the
   *  rule's (DAMPER_CYLINDER_SHARE of its laid length). */
  sizes?: SizesOf["force"];
}

const v3 = (v: unknown): V3 | null => (Array.isArray(v) && v.length === 3 && v.every((x) => typeof x === "number" && Number.isFinite(x)) ? [v[0], v[1], v[2]] : null);
const num = (v: unknown): number | null => (typeof v === "number" && Number.isFinite(v) ? v : null);
const index = (v: unknown): number | null => (typeof v === "number" && Number.isInteger(v) && v >= 0 ? v : null);
const isKind = (v: unknown): v is ForceKind => typeof v === "string" && (FORCE_KINDS as readonly string[]).includes(v);

/** The answer's `forces` as the app reads them: each entry kept where its
 *  name, kind, body_a and both points are of their kind (a malformed entry
 *  is dropped, never drawn half); a table with a row not two numbers is
 *  null. */
export function forcesOf(j: unknown): ForceInfo[] {
  const list = (j as { forces?: unknown } | null)?.forces;
  if (!Array.isArray(list)) return [];
  const out: ForceInfo[] = [];
  for (const x of list) {
    const e = x as Record<string, unknown> | null;
    if (!e || typeof e.name !== "string" || !isKind(e.kind) || typeof e.body_a !== "string") continue;
    const pa = v3(e.point_a);
    const pb = v3(e.point_b);
    if (!pa || !pb) continue;
    let table: [number, number][] | null = null;
    if (Array.isArray(e.table)) {
      const rows = e.table.map((r) => (Array.isArray(r) && r.length === 2 && num(r[0]) !== null && num(r[1]) !== null ? ([r[0], r[1]] as [number, number]) : null));
      table = rows.every((r): r is [number, number] => r !== null) && rows.length > 0 ? rows : null;
    }
    out.push({
      name: e.name,
      kind: e.kind,
      body_a: e.body_a,
      body_a_index: index(e.body_a_index),
      point_a: pa,
      body_b: typeof e.body_b === "string" ? e.body_b : null,
      body_b_index: index(e.body_b_index),
      point_b: pb,
      F0: num(e.F0),
      g0: num(e.g0),
      table,
      damping: num(e.damping),
      stiffness: num(e.stiffness),
      rest_length: num(e.rest_length),
      color: typeof e.color === "string" ? e.color : null,
      display: decodeDisplay("force", e),
      // rung AN.10: a damper's barrel length, where the answer was asked it
      ...("length" in e ? { sizes: decodeSizes("force", e) } : {}),
    });
  }
  return out;
}

// ---- the series -------------------------------------------------------------------------

/** One frame's force laws, an entry each in the series' order (tendon.npz's
 *  `meta.forces`): force along the line (N, a pull positive) and length
 *  between the points (m); NaN where the answer gave null. */
export interface FrameForces {
  force: number[];
  length: number[];
}

const numOrNaN = (v: unknown): number => (typeof v === "number" && Number.isFinite(v) ? v : NaN);

/** `/api/turns?forces=1`'s `forces` (rung AD.6): the names in the series'
 *  order and a frame each over the answer's `count`, or null where the
 *  answer has no such list (a server before AD.6, an answer not asked for
 *  it). */
export function decodeForces(j: unknown): { names: string[]; frames: FrameForces[] } | null {
  const o = j as { count?: unknown; forces?: unknown } | null;
  if (!o || !Array.isArray(o.forces)) return null;
  const list = o.forces as ({ name?: unknown; force?: unknown; length?: unknown } | null)[];
  const count = typeof o.count === "number" && Number.isInteger(o.count) && o.count >= 0 ? o.count : Math.max(0, ...list.map((c) => (Array.isArray(c?.force) ? c.force.length : 0)));
  const arr = (v: unknown, k: number): unknown => (Array.isArray(v) ? v[k] : undefined);
  const frames: FrameForces[] = [];
  for (let k = 0; k < count; k++) {
    frames.push({
      force: list.map((c) => numOrNaN(arr(c?.force, k))),
      length: list.map((c) => numOrNaN(arr(c?.length, k))),
    });
  }
  return { names: list.map((c) => (typeof c?.name === "string" ? c.name : "")), frames };
}

/** The force law an event names by its `force_law` value
 *  (`magnet_release`, `bumper_strike`, rung AD.5), as an index into
 *  `names`, or -1. */
export function forceOfEvent(values: Record<string, unknown> | undefined, names: readonly string[]): number {
  const s = values?.force_law;
  return typeof s === "string" ? names.indexOf(s) : -1;
}

// ---- the glyphs -------------------------------------------------------------------------

/** A glyph's radius as a share of the scene's size: half the spring's
 *  default coil diameter's share, so a force law reads as wide as a spring
 *  the scene gives no diameter. */
export const FORCE_GLYPH_SCENE_FRACTION = DEFAULT_COIL_SCENE_FRACTION / 2;
/** A magnet's plate thickness behind each face, as a share of its radius. */
export const MAGNET_THICKNESS_SHARE = 0.5;
/** A damper's cylinder length, as a share of the law's length at the
 *  scene's lay: the piston sits mid-cylinder there. */
export const DAMPER_CYLINDER_SHARE = 0.5;
/** A damper's piston radius, as a share of the cylinder's. */
export const DAMPER_PISTON_SHARE = 0.75;
/** A bumper's pad grows in radius as sqrt(L0 / L) while compressed, up to
 *  this many times its free radius. */
export const BUMPER_BULGE_MAX = 2;
/** A bumper's striker disc on body_b's point, as a share of the pad's
 *  radius. */
export const BUMPER_STRIKER_SHARE = 0.5;
/** Points a circle of a glyph (a polygon this many sided, closed). */
export const CIRCLE_POINTS = 24;
/** The generators drawn along a cylinder's side (a magnet's plate, a
 *  damper's cylinder, a bumper's pad), at equal angles. */
export const SIDE_LINES = 4;

/** A glyph as drawn: its polylines in the world (m) and its dot, where an
 *  event's dot is drawn on it (a magnet's gap's middle, a damper's piston,
 *  a bumper's pad face). */
export interface ForceGlyph {
  lines: V3[][];
  dot: V3;
}

const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const mul = (a: V3, s: number): V3 => [a[0] * s, a[1] * s, a[2] * s];
const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const len = (a: V3): number => Math.sqrt(dot(a, a));

/** Any unit vector square to a unit vector t (spring.ts's and glyphs.ts's
 *  choice, so a vertical glyph's first side line is on +x). */
function perp(t: V3): V3 {
  const o: V3 = Math.abs(t[0]) < 0.9 ? [1, 0, 0] : [0, 1, 0];
  const v = sub(o, mul(t, dot(o, t)));
  const n = len(v);
  return n > 0 ? mul(v, 1 / n) : [0, 0, 1];
}

/** The line from a to b: its length, its unit direction and a basis
 *  square to it; null where the points are one (or not finite). */
export function lineFrame(a: V3, b: V3): { L: number; u: V3; e1: V3; e2: V3 } | null {
  const d = sub(b, a);
  const L = len(d);
  if (!(L > 0) || !Number.isFinite(L)) return null;
  const u = mul(d, 1 / L);
  const e1 = perp(u);
  return { L, u, e1, e2: cross(u, e1) };
}

/** A circle square to the line about `c`, radius `r`, closed (its first
 *  point again last). */
function circle(c: V3, f: { e1: V3; e2: V3 }, r: number): V3[] {
  const out: V3[] = [];
  for (let k = 0; k <= CIRCLE_POINTS; k++) {
    const th = (2 * Math.PI * (k % CIRCLE_POINTS)) / CIRCLE_POINTS;
    out.push(add(c, add(mul(f.e1, r * Math.cos(th)), mul(f.e2, r * Math.sin(th)))));
  }
  return out;
}

/** A cylinder's side lines between the circles about `c0` (radius r0) and
 *  `c1` (radius r1), `SIDE_LINES` of them at equal angles. */
function sides(c0: V3, r0: number, c1: V3, r1: number, f: { e1: V3; e2: V3 }): V3[][] {
  const out: V3[][] = [];
  for (let k = 0; k < SIDE_LINES; k++) {
    const th = (2 * Math.PI * k) / SIDE_LINES;
    const w = add(mul(f.e1, Math.cos(th)), mul(f.e2, Math.sin(th)));
    out.push([add(c0, mul(w, r0)), add(c1, mul(w, r1))]);
  }
  return out;
}

/** A magnet between `a` and `b` (world, m), its faces of radius `r`: a
 *  face square to the line at each point, a back plate
 *  `MAGNET_THICKNESS_SHARE` r behind it away from the other face, joined
 *  by side lines.  Its dot the gap's middle.  Points at one place: no
 *  lines, the dot there. */
export function magnetGlyph(a: V3, b: V3, r: number): ForceGlyph {
  const f = lineFrame(a, b);
  if (!f) return { lines: [], dot: [a[0], a[1], a[2]] };
  const t = MAGNET_THICKNESS_SHARE * r;
  const backA = sub(a, mul(f.u, t));
  const backB = add(b, mul(f.u, t));
  return {
    lines: [circle(a, f, r), circle(backA, f, r), ...sides(a, r, backA, r, f), circle(b, f, r), circle(backB, f, r), ...sides(b, r, backB, r, f)],
    dot: add(a, mul(f.u, f.L / 2)),
  };
}

/** Where a damper's piston sits along the line from body_a's point (m),
 *  its length now `L` and at the lay `lay`: mid-cylinder at the lay,
 *  moving with L, clamped to the cylinder ([0, cylinder]). */
export function pistonAt(L: number, lay: number, given: number | null = null): { cylinder: number; piston: number } {
  const ref = lay > 0 && Number.isFinite(lay) ? lay : L;
  // rung AN.10: the scene's barrel `length` where it gives one (barrelLength)
  const cylinder = barrelLength(given, ref).value;
  const piston = Math.min(cylinder, Math.max(0, L - (ref - cylinder / 2)));
  return { cylinder, piston };
}

/** A damper between `a` and `b` (world, m), its cylinder of radius `r`
 *  on `a`, `lay` its length at the scene's lay (m): the cylinder's bottom
 *  and mouth circles and side lines, the piston's disc at `pistonAt`, the
 *  rod from the piston to `b`.  Its dot the piston's centre. */
export function damperGlyph(a: V3, b: V3, r: number, lay: number, given: number | null = null): ForceGlyph {
  const f = lineFrame(a, b);
  if (!f) return { lines: [], dot: [a[0], a[1], a[2]] };
  const { cylinder, piston } = pistonAt(f.L, lay, given);
  const mouth = add(a, mul(f.u, cylinder));
  const p = add(a, mul(f.u, piston));
  return {
    lines: [circle(a, f, r), circle(mouth, f, r), ...sides(a, r, mouth, r, f), circle(p, f, DAMPER_PISTON_SHARE * r), [p, [b[0], b[1], b[2]]]],
    dot: p,
  };
}

/** A bumper's pad at its length now `L` (m), its free length `L0` (null:
 *  not known, the pad drawn at L) and free radius `r`: its face's place
 *  along the line from body_a's point (L0 while open, L while compressed)
 *  and its radius (r open, r sqrt(L0 / L) compressed, at most
 *  `BUMPER_BULGE_MAX` r), and whether it is compressed. */
export function padAt(L: number, L0: number | null, r: number): { face: number; radius: number; closed: boolean } {
  const free = L0 !== null && L0 > 0 && Number.isFinite(L0) ? L0 : L;
  if (L >= free) return { face: free, radius: r, closed: false };
  return { face: L, radius: r * Math.min(BUMPER_BULGE_MAX, Math.sqrt(free / L)), closed: true };
}

/** A bumper between `a` and `b` (world, m), free radius `r` and free
 *  length `L0`: the pad, a short cylinder from `a` to its face
 *  (`padAt`), and the striker disc on `b`.  Its dot the face's centre. */
export function bumperGlyph(a: V3, b: V3, r: number, L0: number | null): ForceGlyph {
  const f = lineFrame(a, b);
  if (!f) return { lines: [], dot: [a[0], a[1], a[2]] };
  const pad = padAt(f.L, L0, r);
  const face = add(a, mul(f.u, pad.face));
  return {
    lines: [circle(a, f, pad.radius), circle(face, f, pad.radius), ...sides(a, pad.radius, face, pad.radius, f), circle(b, f, BUMPER_STRIKER_SHARE * r)],
    dot: face,
  };
}

/** A damper's barrel (m) and whose (rung AN.10): the scene's `length`
 *  (`given`), else DAMPER_CYLINDER_SHARE of `ref`, its length at the lay. */
export function barrelLength(given: number | null | undefined, ref: number): { value: number; from: SizeFrom } {
  return sizeOr(given, DAMPER_CYLINDER_SHARE * ref);
}

/** A force law's sizes in the read-out's one line (rung AN.10, readout.ts
 *  sizeWords): its glyph across its line, and a damper's barrel along it
 *  (`lay` its length at the scene's lay, m), each the scene's or the
 *  rule's. */
export function forceSizeWords(f: Pick<ForceInfo, "kind" | "display" | "sizes">, sceneSize: number, lay: number, fmtLength: (m: number) => string): string | null {
  const across = sizeOr(givenSize(f) ?? null, 2 * glyphRadius({ display: undefined }, sceneSize));
  const out: DrawnSize[] = [{ what: "glyph", value: `${fmtLength(across.value)} across its line`, from: across.from }];
  if (f.kind === "damper") {
    const b = barrelLength(f.sizes?.length, lay);
    out.push({ what: "barrel", value: `${fmtLength(b.value)} long`, from: b.from });
  }
  return sizeWords(out);
}

/** The size the scene gives a force law's glyph across its line (m, rung
 *  AH.6), or undefined where it gives none (the rule's). */
export function givenSize(info: Pick<ForceInfo, "display">): number | undefined {
  const d = info.display?.size;
  return typeof d === "number" && d > 0 && Number.isFinite(d) ? d : undefined;
}

/** A glyph's radius (m): half the scene's `size` where it gives one (rung
 *  AH.6), else `FORCE_GLYPH_SCENE_FRACTION` of the scene's extent. */
export function glyphRadius(info: Pick<ForceInfo, "display">, extent: number): number {
  const given = givenSize(info);
  return given !== undefined ? given / 2 : FORCE_GLYPH_SCENE_FRACTION * (extent > 0 && Number.isFinite(extent) ? extent : 1);
}

/** A force law's glyph between its placed points: its radius `glyphRadius`
 *  (the scene's `size` where given, else a share of the scene's extent
 *  `sceneSize`), `lay` its length at the scene's lay (a damper's
 *  cylinder). */
export function forceGlyph(info: Pick<ForceInfo, "kind" | "rest_length" | "display" | "sizes">, a: V3, b: V3, sceneSize: number, lay: number): ForceGlyph {
  const r = glyphRadius(info, sceneSize);
  switch (info.kind) {
    case "magnet":
      return magnetGlyph(a, b, r);
    case "damper":
      return damperGlyph(a, b, r, lay, info.sizes?.length ?? null);
    case "bumper":
      return bumperGlyph(a, b, r, info.rest_length);
  }
}

/** A force law's two points in the world at a frame, its bodies' poses
 *  given by `pose` (a body index; null where there is none); null when a
 *  body it names has no pose (it is not drawn). The spring's rule
 *  (spring.ts springEnds). */
export function forceEnds(f: Pick<ForceInfo, "body_a_index" | "point_a" | "body_b_index" | "point_b">, pose: (i: number) => BodyPose | null): [V3, V3] | null {
  const pa = f.body_a_index === null ? null : pose(f.body_a_index);
  if (!pa) return null;
  let pb: BodyPose | null = null;
  if (f.body_b_index !== null) {
    pb = pose(f.body_b_index);
    if (!pb) return null;
  }
  return [endAt(f.point_a, pa), endAt(f.point_b, pb)];
}

// ---- the words --------------------------------------------------------------------------

/** The units the words use (units.ts: the settings' force and length). */
export interface ForceFmt {
  force: (n: number) => string;
  length: (m: number) => string;
}

const known = (v: number | null | undefined): v is number => typeof v === "number" && Number.isFinite(v);
const sig = (v: number): string => String(Number(v.toPrecision(3)));

/** A damping coefficient in words: "0.5 N s/m". */
export function formatDamping(c: number): string {
  return `${sig(c)} N s/m`;
}

/** Its kind's law in words, from its parameters: "magnet, F0 12.5 N at
 *  g0 4 mm", "magnet, a table of 5 rows", "damper, c 0.5 N s/m", "bumper,
 *  k 1 kN/m, c 20 N s/m, free length 10 mm". */
export function lawWords(f: ForceInfo, fmt: ForceFmt): string {
  switch (f.kind) {
    case "magnet":
      if (f.table) return `magnet, a table of ${f.table.length} ${f.table.length === 1 ? "row" : "rows"}`;
      return `magnet, F0 ${known(f.F0) ? fmt.force(f.F0) : "-"} at g0 ${known(f.g0) ? fmt.length(f.g0) : "-"}`;
    case "damper":
      return `damper, c ${known(f.damping) ? formatDamping(f.damping) : "-"}`;
    case "bumper":
      return `bumper, k ${known(f.stiffness) ? formatStiffness(f.stiffness) : "-"}, c ${known(f.damping) ? formatDamping(f.damping) : "-"}, free length ${known(f.rest_length) ? fmt.length(f.rest_length) : "not known"}`;
  }
}

/** Its two ends in words: "Door to Frame", "Part to the world". */
export function endWords(f: Pick<ForceInfo, "body_a" | "body_b">): string {
  return `${f.body_a} to ${f.body_b ?? "the world"}`;
}

/** A force law's reading at a frame: its force (N, a pull positive) and
 *  length (m), null where not read (a scene alone, a frame not loaded). */
export interface ForceReading {
  force: number | null;
  length: number | null;
}

/** Its state at a frame, from its force and length: a magnet "pulling"; a
 *  damper "lengthening", "shortening" or "still" by its force's sign; a
 *  bumper "closed" while shorter than its free length (or pushing, where
 *  that is not known), "open" otherwise. */
export function stateWords(f: Pick<ForceInfo, "kind" | "rest_length">, r: ForceReading): string {
  switch (f.kind) {
    case "magnet":
      return "pulling";
    case "damper":
      return !known(r.force) ? "-" : r.force > 0 ? "lengthening" : r.force < 0 ? "shortening" : "still";
    case "bumper":
      if (known(r.length) && known(f.rest_length)) return r.length < f.rest_length ? "closed" : "open";
      return !known(r.force) ? "-" : r.force < 0 ? "closed" : "open";
  }
}

/** Its length's name: a magnet's is its gap. */
export function lengthName(kind: ForceKind): string {
  return kind === "magnet" ? "gap" : "length";
}

/** The size the scene gives a force law, in words (rung AH.6): "drawn
 *  12.00 mm across its line, the scene's"; null where it gives none (its
 *  colour is said by the colour's own line, theme.ts colourWords). */
export function forceDisplayWords(f: Pick<ForceInfo, "display">, fmt: (m: number) => string): string | null {
  const d = givenSize(f);
  return d === undefined ? null : `drawn ${fmt(d)} across its line, the scene's`;
}

/** The tooltip of a force law under the pointer: its law and its ends; at
 *  the frame shown, its state, force and length (the run's series); in a
 *  scene alone, what its law does; the size the scene gives (rung AH.6). */
export function forceTip(f: ForceInfo, r: ForceReading, fmt: ForceFmt, sizes: string | null = null): { name: string; lines: string[] } {
  const lines = [lawWords(f, fmt), endWords(f)];
  // rung AH.6: the size the scene gives
  const shown = forceDisplayWords(f, fmt.length);
  if (shown) lines.push(shown);
  if (known(r.force) || known(r.length)) {
    lines.push(`${stateWords(f, r)}: force ${known(r.force) ? fmt.force(r.force) : "-"}, ${lengthName(f.kind)} ${known(r.length) ? fmt.length(r.length) : "-"}`);
  } else lines.push(sceneWords(f.kind));
  // rung AN.10: every size and whose, where the caller gives them (forceSizeWords)
  if (sizes) lines.push(sizes);
  return { name: f.name, lines };
}

/** What a force law of a kind does, said where no frame reads it. */
export function sceneWords(kind: ForceKind): string {
  switch (kind) {
    case "magnet":
      return "a pull falling steeply with the gap";
    case "damper":
      return "a force resisting its rate, no stiffness";
    case "bumper":
      return "a push while shorter than its free length, never a pull";
  }
}

/** A force law's row in Force laws: its kind beside its name, its law,
 *  ends and how it is drawn in its title. */
export function forceWords(f: ForceInfo, fmt: ForceFmt): { detail: string; title: string } {
  const drawn = f.kind === "magnet" ? "its two faces at its gap" : f.kind === "damper" ? "a dashpot, its rod sliding with its length" : "a pad at its free length, pressed when shorter";
  const shown = forceDisplayWords(f, fmt.length);
  return { detail: f.kind, title: `${f.name}: ${lawWords(f, fmt)}, ${endWords(f)}; drawn as ${drawn}${shown ? ` (${shown})` : ""}` };
}

/** A force law's read-out at a frame (the spring's peer): its force and
 *  state and its length, each null where not read; its values the pinned
 *  frame's comparison takes (compare.ts elementCompareLines). */
export function forceReadout(f: ForceInfo, o: { scene: boolean } & ForceReading, fmt: ForceFmt, sizes: string | null = null): ElementReadout {
  const none = o.scene ? "none in a scene alone (open its run to see it)" : "- (not loaded yet)";
  const F = known(o.force) ? o.force : null;
  const L = known(o.length) ? o.length : null;
  const lines = [`force: ${F === null ? none : `${fmt.force(F)}, ${stateWords(f, o)}`}`, `${lengthName(f.kind)}: ${L === null ? none : fmt.length(L)}`, `${lawWords(f, fmt)}, ${endWords(f)}`];
  // rung AH.6: the size the scene gives, nothing new without it
  const shown = forceDisplayWords(f, fmt.length);
  if (shown) lines.push(shown);
  // rung AN.10: every size and whose, where the caller gives them (forceSizeWords)
  if (sizes) lines.push(sizes);
  const values: ElementValue[] = [
    { label: "force", value: F, fmt: fmt.force },
    { label: lengthName(f.kind), value: L, fmt: fmt.length },
  ];
  return { title: `${f.name} (${f.kind})`, lines, values };
}
