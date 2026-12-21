// The scene's pins and slots as the viewer draws and names them (rung W.7,
// 1.13.0: item 6's app half; the peer is the spring, CONTRIBUTING's peer
// table).
//
// What.  A pin (`pins[]`, `/api/nodes?pins=1`, rung W.6) holds a
// point of `body_a` and a point of `body_b` together in the plane normal
// to its `axis`: it closes a loop of the bodies' tree (a four-bar, a
// crank and slider).  A slot (`slots[]`) holds a point of `body_a`
// on a line of `body_b`.  Each is drawn as a maker draws the joint (notes:
// Adams draws a revolute joint as a short cylinder along its axis at its
// marker, Chrono a ChVisualShapeCylinder on the link):
// - a pin: a short pin (a cylinder) along its axis at the joined point,
//   laid from `body_a`'s pose at every frame (PROTOCOL.md, "Placing a
//   mesh": a body-frame point p is at X + R(Q) (p - com)); `point_b` of
//   `body_b` meets it to the solve's tolerance;
// - a slot: its line on `body_b`, placed by `body_b`'s pose, and the
//   riding point as a pin at `point_a` of `body_a`, so the point is seen
//   to ride the line.
//
// Why one kind for two lists.  The server answers `pins` and `slots`
// apart (W.6: each only in a scene with one of its kind); the column lists
// them in one Pins section, a row each (the pass line), so the app reads
// both into one list, the pins first then the slots (`pinsOf`), and a
// selection, a row, a hidden one are an index into it.
//
// The reaction.  `/api/turns?pins=1` gives each one's normals (fixed for
// the run: a pin's two across its axis, a slot's one at the scene's pose)
// and its reaction's components along them a frame: tendon.npz's
// `pin_reaction` (two columns a pin) and `slot_reaction` (one a slot), the
// force on `body_a`, its negative on `body_b`.  The magnitude the tooltip
// and the read-out give is the root sum of the squares of the components:
// a pin's two normals are orthonormal (crates/tendon's t1, t2), so it is
// the force's size exactly; a slot's is its one component's size.
//
// Their diameters (rung AH.5, 1.23.0: item 3 of goal-v1.23.0, the turning
// parts).  The scene may give a pin's or a slot's `diameter` (a display
// field).  Where it does the pin is drawn at it, PIN_LENGTH_DIAMETERS of it
// long as the rule's is; a slot is drawn as its two walls, `diameter`
// apart across its line in the plane square to its axis, its riding pin at
// the diameter between them (a slot is as wide as the pin that rides it).
// Where it does not, the pin is the viewer's size and the slot its one
// line, as before (turningcases.ts, the record).
//
// Everything here is plain numbers (no three.js), so it is unit tested
// (pin.test.ts); viewer.ts draws the pins (a cylinder mesh each) and the
// slots' lines (a screen-space line, the couplings' material) and picks
// them, main.ts writes the tooltip and the row from the words here.

import { decodeDisplay, decodeSizes, type DiameterDisplay, type SizesOf } from "./api";
import { sizeOr, sizeWords, type ElementReadout, type ElementValue, type SizeFrom } from "./readout";
import type { BodyPose } from "./rope";
import { endAt, type V3 } from "./spring";
import { dirAt } from "./coupling";

/** Which of the server's two lists an entry came from. */
export type PinKind = "pin" | "slot";

/** One pin or slot as `/api/nodes?pins=1` gives it (rung W.6), in one
 *  shape: `point_b` a pin's only, `line_point` and `line_dir` a slot's
 *  only (null on the other).  `axis` is in `body_a`'s frame for a pin and
 *  in `body_b`'s for a slot, made unit by the server (PROTOCOL.md, "With
 *  `pins=1`"). */
export interface PinInfo {
  kind: PinKind;
  name: string;
  body_a: string;
  body_a_index: number | null;
  point_a: V3;
  body_b: string;
  body_b_index: number | null;
  point_b: V3 | null;
  line_point: V3 | null;
  line_dir: V3 | null;
  axis: V3;
  /** Its diameter as the scene gives it (rung AH.5: `/api/nodes?pins=1&
   *  display=1`, api.ts decodeDisplay); absent or null where it gives
   *  none: the viewer's size. */
  display?: DiameterDisplay;
  /** A slot's drawn line's length as the scene gives it (rung AN.10:
   *  `/api/nodes?pins=1&sizes=1`, api.ts decodeSizes); absent or null where
   *  it gives none: the rule's (SLOT_SCENE_FRACTION of the scene). */
  sizes?: SizesOf["slot"];
}

/** The answer's `pins` and `slots` as the app reads them, the pins first:
 *  each entry kept only where its name, its bodies and its vectors are of
 *  their kinds (a malformed entry is dropped, never drawn half). */
export function pinsOf(j: unknown): PinInfo[] {
  const o = j as { pins?: unknown; slots?: unknown } | null;
  const idx = (v: unknown): number | null => (typeof v === "number" && Number.isInteger(v) && v >= 0 ? v : null);
  const v3 = (v: unknown): V3 | null => (Array.isArray(v) && v.length === 3 && v.every((x) => typeof x === "number" && Number.isFinite(x)) ? [v[0], v[1], v[2]] : null);
  const out: PinInfo[] = [];
  const read = (list: unknown, kind: PinKind): void => {
    if (!Array.isArray(list)) return;
    for (const x of list) {
      const e = x as Record<string, unknown> | null;
      if (!e || typeof e.name !== "string" || typeof e.body_a !== "string" || typeof e.body_b !== "string") continue;
      const point_a = v3(e.point_a);
      const axis = v3(e.axis);
      if (!point_a || !axis) continue;
      const point_b = kind === "pin" ? v3(e.point_b) : null;
      const line_point = kind === "slot" ? v3(e.line_point) : null;
      const line_dir = kind === "slot" ? v3(e.line_dir) : null;
      if (kind === "pin" ? !point_b : !line_point || !line_dir) continue;
      out.push({
        kind,
        name: e.name,
        body_a: e.body_a,
        body_a_index: idx(e.body_a_index),
        point_a,
        body_b: e.body_b,
        body_b_index: idx(e.body_b_index),
        point_b,
        line_point,
        line_dir,
        axis,
        display: decodeDisplay(kind, e),
        // rung AN.10: a slot's line's length, where the answer was asked it
        ...(kind === "slot" && "length" in e ? { sizes: decodeSizes("slot", e) } : {}),
      });
    }
  };
  read(o?.pins, "pin");
  read(o?.slots, "slot");
  return out;
}

// ---- the shape ---------------------------------------------------------------------

/** A pin's diameter as drawn, a fraction of the scene's size (the model's
 *  largest extent, viewer.ts `size`): a spring's coil's own default
 *  (spring.ts DEFAULT_COIL_SCENE_FRACTION), so a pin reads beside a coil
 *  drawn at the viewer's size.  The scene gives a pin no size (a pin is a
 *  constraint, not a part). */
export const PIN_DIAMETER_SCENE_FRACTION = 0.01;
/** A pin's length as drawn, in its diameters: short, as a clevis pin is
 *  (a few diameters), long enough that its axis reads from the side. */
export const PIN_LENGTH_DIAMETERS = 3;
/** A slot's line as drawn, a fraction of the scene's size, centred on the
 *  riding point's foot on it at the lay (the scene gives the line, not
 *  the slot's ends: the point may ride anywhere along it). */
export const SLOT_SCENE_FRACTION = 0.5;

const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const mul = (a: V3, s: number): V3 => [a[0] * s, a[1] * s, a[2] * s];
const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a: V3): V3 | null => {
  const l = Math.sqrt(dot(a, a));
  return l > 0 && Number.isFinite(l) ? mul(a, 1 / l) : null;
};

/** A pin's drawn size (m) for a scene of `sceneSize` (m): at the scene's
 *  `diameter` where given (rung AH.5), else the viewer's share of the
 *  scene; PIN_LENGTH_DIAMETERS of it long either way. */
export function pinSize(sceneSize: number, given: number | null = null): { diameter: number; length: number } {
  const s = sceneSize > 0 && Number.isFinite(sceneSize) ? sceneSize : 1;
  const diameter = given !== null && given > 0 && Number.isFinite(given) ? given : PIN_DIAMETER_SCENE_FRACTION * s;
  return { diameter, length: PIN_LENGTH_DIAMETERS * diameter };
}

/** Pin or slot `p`'s drawn size (pinSize at its scene's `diameter`). */
export function pinSizeOf(p: Pick<PinInfo, "display">, sceneSize: number): { diameter: number; length: number } {
  return pinSize(sceneSize, p.display?.diameter ?? null);
}

/** A slot's lines in `body_b`'s frame as drawn (rung AH.5): its one line
 *  (`slotLine`) where the scene gives no `diameter`; with one, its two
 *  walls, the line moved half the diameter either way across it in the
 *  plane square to its axis.  Null where `slotLine` is. */
export function slotLines(p: PinInfo, lay: (i: number) => BodyPose | null, sceneSize: number): [V3, V3][] | null {
  const line = slotLine(p, lay, sceneSize);
  if (!line) return null;
  const d = p.display?.diameter ?? null;
  if (d === null || !(d > 0)) return [line];
  const u = unit(p.line_dir ?? [0, 0, 0]);
  const across = u ? unit(cross(p.axis, u)) : null;
  if (!across) return [line];
  const off = mul(across, d / 2);
  return [
    [add(line[0], off), add(line[1], off)],
    [sub(line[0], off), sub(line[1], off)],
  ];
}

/** A pin or slot's drawn pin at a frame: its centre (the joined point,
 *  `point_a` placed by `body_a`'s pose) and its unit axis in the world
 *  (a pin's from `body_a`'s frame, a slot's from `body_b`'s); null where
 *  the body it is laid from has no pose (not drawn). */
export function pinAt(p: PinInfo, pose: (i: number) => BodyPose | null): { centre: V3; axis: V3 } | null {
  if (p.body_a_index === null) return null;
  const pa = pose(p.body_a_index);
  if (!pa) return null;
  let frame: BodyPose | null = pa;
  if (p.kind === "slot") {
    if (p.body_b_index === null) return null;
    frame = pose(p.body_b_index);
    if (!frame) return null;
  }
  const axis = unit(dirAt(p.axis, frame)) ?? [0, 0, 1];
  return { centre: endAt(p.point_a, pa), axis };
}

/** A pin's `point_b` of `body_b` in the world at a frame (the point the
 *  drawn pin's centre meets to the solve's tolerance), or null (a slot, or
 *  no pose). */
export function pointBAt(p: PinInfo, pose: (i: number) => BodyPose | null): V3 | null {
  if (p.kind !== "pin" || !p.point_b || p.body_b_index === null) return null;
  const pb = pose(p.body_b_index);
  return pb ? endAt(p.point_b, pb) : null;
}

/** A slot's line in `body_b`'s frame, laid once: SLOT_SCENE_FRACTION of
 *  the scene long, centred on the foot of the riding point's place at the
 *  lay on it (`lay` the scene's poses); null for a pin or where a body has
 *  no pose at the lay. */
export function slotLine(p: PinInfo, lay: (i: number) => BodyPose | null, sceneSize: number): [V3, V3] | null {
  if (p.kind !== "slot" || !p.line_point || !p.line_dir || p.body_a_index === null || p.body_b_index === null) return null;
  const u = unit(p.line_dir);
  const pa = lay(p.body_a_index);
  const pb = lay(p.body_b_index);
  if (!u || !pa || !pb) return null;
  // the riding point at the lay, in body_b's frame: R_b^T (x - X_b) + com_b
  const world = endAt(p.point_a, pa);
  const inB = add(rotateInverse(pb.Q, sub(world, pb.X)), pb.com);
  const foot = add(p.line_point, mul(u, dot(sub(inB, p.line_point), u)));
  const half = slotLength(p, sceneSize).value / 2;
  return [add(foot, mul(u, -half)), add(foot, mul(u, half))];
}

/** A slot's drawn line's length (m) and whose (rung AN.10): the scene's
 *  `length`, else SLOT_SCENE_FRACTION of the scene's size `sceneSize`. */
export function slotLength(p: Pick<PinInfo, "sizes">, sceneSize: number): { value: number; from: SizeFrom } {
  return sizeOr(p.sizes?.length, SLOT_SCENE_FRACTION * (sceneSize > 0 && Number.isFinite(sceneSize) ? sceneSize : 1));
}

/** A slot's sizes in the read-out's one line (rung AN.10, readout.ts
 *  sizeWords): its line's length and its pin's diameter, each the scene's
 *  or the rule's; null for a pin (its diameter is `diameterWords`'). */
export function slotSizeWords(p: PinInfo, sceneSize: number, fmtLength: (m: number) => string): string | null {
  if (p.kind !== "slot") return null;
  const line = slotLength(p, sceneSize);
  const d = p.display?.diameter ?? null;
  const pin = sizeOr(d, pinSize(sceneSize).diameter);
  return sizeWords([
    { what: "line", value: fmtLength(line.value), from: line.from },
    { what: "pin", value: `${fmtLength(pin.value)} across`, from: pin.from },
  ]);
}

/** A world vector in a body's frame: the conjugate of unit q (x y z w)
 *  applied to v. */
function rotateInverse(q: readonly [number, number, number, number], v: V3): V3 {
  const x = -q[0];
  const y = -q[1];
  const z = -q[2];
  const w = q[3];
  const cx = y * v[2] - z * v[1];
  const cy = z * v[0] - x * v[2];
  const cz = x * v[1] - y * v[0];
  return [v[0] + 2 * (w * cx + (y * cz - z * cy)), v[1] + 2 * (w * cy + (z * cx - x * cz)), v[2] + 2 * (w * cz + (x * cy - y * cx))];
}

// ---- the series ---------------------------------------------------------------------

/** One entry of `/api/turns?pins=1`'s `pins` or `slots` (PROTOCOL.md "The
 *  pins' and slots' series"): its name, its normals (unit, the world at
 *  the scene's pose) and, a frame at a time, its components along them. */
export interface PinSeries {
  kind: PinKind;
  name: string;
  normals: V3[];
}

/** One frame's reactions, an entry each in the series' order (the pins
 *  then the slots, `PinSeries`'): its components along its normals (N),
 *  NaN where the server sent null. */
export type FramePins = number[][];

/** `/api/turns?pins=1`'s `pins` and `slots` (rung W.6), a frame at a time
 *  as the couplings' are: null when the answer has neither list (a run
 *  with no pin or slot); a value that is not a number, or a column shorter
 *  than the answer's `count`, is NaN. */
export function decodePins(j: unknown): { series: PinSeries[]; frames: FramePins[] } | null {
  const o = j as { count?: unknown; pins?: unknown; slots?: unknown } | null;
  if (!o || typeof o.count !== "number" || (!Array.isArray(o.pins) && !Array.isArray(o.slots))) return null;
  const entries: { kind: PinKind; e: { name?: unknown; normals?: unknown; reaction?: unknown } }[] = [];
  for (const [kind, list] of [
    ["pin", o.pins],
    ["slot", o.slots],
  ] as const)
    if (Array.isArray(list)) for (const e of list) entries.push({ kind, e: (e ?? {}) as { name?: unknown; normals?: unknown; reaction?: unknown } });
  const v3 = (v: unknown): V3 => (Array.isArray(v) && v.length === 3 ? [Number(v[0]), Number(v[1]), Number(v[2])] : [NaN, NaN, NaN]);
  const series: PinSeries[] = entries.map(({ kind, e }) => ({ kind, name: typeof e.name === "string" ? e.name : "", normals: Array.isArray(e.normals) ? e.normals.map(v3) : [] }));
  const num = (v: unknown): number => (typeof v === "number" ? v : NaN);
  const frames: FramePins[] = [];
  for (let f = 0; f < o.count; f++)
    frames.push(
      entries.map(({ e }, k) => {
        const r = Array.isArray(e.reaction) ? e.reaction : [];
        return series[k]!.normals.map((_, c) => (Array.isArray(r[c]) ? num((r[c] as unknown[])[f]) : NaN));
      }),
    );
  return { series, frames };
}

/** The reaction's size from its components (N): the root sum of their
 *  squares (a pin's normals are orthonormal); null where one is not
 *  known. */
export function reactionMagnitude(components: readonly number[] | null | undefined): number | null {
  if (!components || !components.length) return null;
  let s = 0;
  for (const c of components) {
    if (!Number.isFinite(c)) return null;
    s += c * c;
  }
  return Math.sqrt(s);
}

// ---- the words ------------------------------------------------------------------------

/** A direction in words, to 3 decimals, its components apart by spaces:
 *  "(0 0 1)".  No commas: the plot's label names a component by its
 *  normal, and a table's file name is that label up to its first comma
 *  (export.ts tableName), so "(0, 0, 1)" and "(0, 1, 0)" named one file. */
export function dirWords(v: readonly number[]): string {
  return `(${v.map((x) => String(Number(x.toFixed(3)) + 0)).join(" ")})`;
}

/** What it is, in words: "pin, Coupler to Rocker" or "slot, Slider's
 *  point on Crank's line". */
export function kindWords(p: Pick<PinInfo, "kind" | "body_a" | "body_b">): string {
  return p.kind === "pin" ? `pin, ${p.body_a} to ${p.body_b}` : `slot, ${p.body_a}'s point on ${p.body_b}'s line`;
}

/** The components along the normals in words: "0.12 N along (1 0 0),
 *  -0.05 N along (0 0 1)" (a slot's normal turns with its body_b: "along
 *  its normal"). */
export function componentWords(kind: PinKind, components: readonly number[], normals: readonly V3[] | null, fmtForce: (n: number) => string): string {
  return components.map((c, k) => `${fmtForce(c)} along ${kind === "slot" ? "its normal" : normals?.[k] ? dirWords(normals[k]!) : `normal ${k + 1}`}`).join(", ");
}

/** Its diameter in words where the scene gives it (rung AH.5): "diameter
 *  4 mm, the scene's"; null where not, so a pin without it reads as it
 *  did. */
export function diameterWords(p: Pick<PinInfo, "display">, fmtLength: (m: number) => string): string | null {
  const d = p.display?.diameter ?? null;
  return d === null ? null : `diameter ${fmtLength(d)}, the scene's`;
}

/** The tooltip of a pin or slot under the pointer: what it is and its
 *  axis; at the frame shown, its reaction's size on `body_a` and its
 *  components; without the run's numbers (a scene alone, or not loaded),
 *  what it holds. */
export function pinTip(p: PinInfo, components: readonly number[] | null, normals: readonly V3[] | null, fmtForce: (n: number) => string, fmtLength: ((m: number) => string) | null = null, sizes: string | null = null): { name: string; lines: string[] } {
  const lines = [`${kindWords(p)}, about ${dirWords(p.axis)} in ${p.kind === "pin" ? p.body_a : p.body_b}'s frame`];
  // rung AN.10: a slot's sizes, its line's and its pin's, each the scene's or the rule's
  // (slotSizeWords), where the caller gives them; else its diameter where the scene gives it
  const dia = sizes ?? (fmtLength ? diameterWords(p, fmtLength) : null);
  if (dia) lines.push(dia);
  const m = reactionMagnitude(components);
  if (m !== null && components) {
    lines.push(`reaction ${fmtForce(m)} on ${p.body_a}`);
    lines.push(componentWords(p.kind, components, normals, fmtForce));
  } else lines.push(p.kind === "pin" ? "holds its two points together across its axis" : "holds its point on the line");
  return { name: p.name, lines };
}

/** A pin's or slot's row in the column: its kind beside its name, its
 *  bodies, points and axis in its title. */
export function pinWords(p: PinInfo, fmtLength: (m: number) => string): { detail: string; title: string } {
  const pt = (v: V3): string => `(${v.map((x) => fmtLength(x)).join(", ")})`;
  const parts =
    p.kind === "pin"
      ? [`pin joining ${p.body_a} at ${pt(p.point_a)} to ${p.body_b} at ${pt(p.point_b ?? [0, 0, 0])}`, `axis ${dirWords(p.axis)} in ${p.body_a}'s frame`]
      : [`slot holding ${p.body_a}'s point ${pt(p.point_a)} on ${p.body_b}'s line through ${pt(p.line_point ?? [0, 0, 0])} along ${dirWords(p.line_dir ?? [0, 0, 0])}`, `axis ${dirWords(p.axis)} in ${p.body_b}'s frame`];
  // rung AH.5: its diameter, where the scene gives it
  const dia = diameterWords(p, fmtLength);
  if (dia) parts.push(dia);
  return { detail: p.kind, title: `${p.name}: ${parts.join(", ")}` };
}

/** A pin's or slot's read-out at a frame (rung W.7, the spring's peer:
 *  selected, it is read out on the card as a spring is, and compared with
 *  the pinned frame, compare.ts): its reaction's size on `body_a` and each
 *  component; each null where not read (a scene alone, a frame not
 *  loaded). */
export function pinReadout(
  p: PinInfo,
  o: { scene: boolean; components: readonly number[] | null; normals: readonly V3[] | null },
  fmtForce: (n: number) => string,
  fmtLength: ((m: number) => string) | null = null,
  sizes: string | null = null,
): ElementReadout {
  const n = p.kind === "pin" ? 2 : 1;
  const comps = o.components && o.components.length === n ? o.components : null;
  const m = reactionMagnitude(comps);
  const none = o.scene ? "none in a scene alone (open its run to see it)" : "- (not loaded yet)";
  const lines = [`reaction on ${p.body_a}: ${m === null ? none : fmtForce(m)}`];
  if (m !== null && comps) lines.push(componentWords(p.kind, comps, o.normals, fmtForce));
  lines.push(kindWords(p));
  // rung AN.10: a slot's sizes where the caller gives them (pinTip's rule)
  const dia = sizes ?? (fmtLength ? diameterWords(p, fmtLength) : null);
  if (dia) lines.push(dia);
  const values: ElementValue[] = [{ label: "reaction", value: m, fmt: fmtForce }];
  for (let k = 0; k < n; k++) {
    const c = comps?.[k];
    values.push({ label: n === 1 ? "component" : `component ${k + 1}`, value: c !== undefined && Number.isFinite(c) ? c : null, fmt: fmtForce });
  }
  return { title: `${p.name} (${p.kind})`, lines, values };
}

/** The first pin or slot a `loop_singular` event names (its `pins` value:
 *  the loop's pins and slots, joined by `|`), as an index into `names`
 *  (`pinsOf`'s order), or -1. */
export function singularPin(pinsValue: unknown, names: readonly string[]): number {
  if (typeof pinsValue !== "string" || pinsValue === "") return -1;
  for (const n of pinsValue.split("|")) {
    const k = names.indexOf(n);
    if (k >= 0) return k;
  }
  return -1;
}
