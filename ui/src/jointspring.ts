// The scene's joint springs as the viewer draws and names them (rung X.7,
// 1.14.0: item 6's app half; the peer is the spring, CONTRIBUTING's peer
// table).
//
// What.  A joint spring (`springs[]` naming a `joint`,
// `/api/nodes?joint_springs=1`, rung X.6) acts on one body's joint
// coordinate q: M = k (q - q0) + c dq/dt, a torsion spring on a hinge (N m),
// a linear one on a slide or a screw (N).  It has no two ends to coil
// between, so it is drawn as a coil about its joint's axis (notes: Adams'
// torsion spring icon), centred on the axis's point, in the body's own
// frame: placed by the body's pose each frame, it turns with a hinge and
// travels with a slide.  Its sizes are the scene's `diameter`,
// `wire_diameter` and `turns` where given, else the point spring's viewer
// rule (spring.ts coilSize), so a joint spring reads beside a point spring;
// its turns lie JOINT_COIL_PITCH_WIRES wires apart along the axis.
//
// Coloured by its moment.  The coil is drawn in the cords' tension ramp
// (tension.ts TensionScale) at |M| over the largest |M| this spring carries
// over the run's frames loaded (`momentPeaks`: the run's own once the run
// is complete; no server field gives a joint spring's largest moment), so
// the colour says how hard it is wound now against how hard it is wound at
// most; in a scene alone (no moment) it is drawn in its scene colour or the
// palette's spring magenta, as a point spring is.
//
// Listed in Springs (components.ts `LISTED_IN`): a row each after the
// point springs', with show and hide, selected (selection.ts kind
// `joint_spring`), read out, plotted and exported (its moment and its
// joint's coordinate, tendon.npz's `joint_spring_moment` and
// `joint_spring_q`), and named by its `spring_travel` event.
//
// Plain numbers (no three.js): jointspring.test.ts.

import type { ElementReadout, ElementValue } from "./readout";
import { coordinateUnit, fmtNumber, shownCoordinate } from "./readout";
import { coilSize, drawnForm, formLooks, formSize, helixRadius, SPIRAL_ARBOR_FRACTION, type CoilSize, type FormLooks, type FormSize, type V3 } from "./spring";
import { perpOf } from "./screw";

/** The joint a joint spring acts on: a driven body's is a hinge. */
export type JointKind = "hinge" | "slide" | "screw";

/** One joint spring as `/api/nodes?joint_springs=1` gives it (rung X.6). */
export interface JointSpringInfo {
  name: string;
  body: string;
  body_index: number | null;
  joint: JointKind;
  axis: V3;
  point: V3;
  stiffness: number;
  damping: number;
  rest: number;
  travel: number | null;
  diameter: number | null;
  wire_diameter: number | null;
  turns: number | null;
  color: string | null;
  /** Its drawn form (rung AN.9, `form=1`; spring.ts FormLooks), each
   *  field null where the scene gives none or the server does not say. */
  form: FormLooks;
}

const v3 = (v: unknown): V3 | null => (Array.isArray(v) && v.length === 3 && v.every((x) => typeof x === "number" && Number.isFinite(x)) ? [v[0], v[1], v[2]] : null);
const posOrNull = (v: unknown): number | null => (typeof v === "number" && v > 0 && Number.isFinite(v) ? v : null);

/** The answer's `joint_springs` as the app reads them: each entry kept only
 *  where its name, body, joint, vectors and numbers are of their kinds (a
 *  malformed entry is dropped, never drawn half). */
export function jointSpringsOf(j: unknown): JointSpringInfo[] {
  const list = (j as { joint_springs?: unknown } | null)?.joint_springs;
  if (!Array.isArray(list)) return [];
  const out: JointSpringInfo[] = [];
  for (const x of list) {
    const e = x as Record<string, unknown> | null;
    if (!e || typeof e.name !== "string" || typeof e.body !== "string") continue;
    if (e.joint !== "hinge" && e.joint !== "slide" && e.joint !== "screw") continue;
    const axis = v3(e.axis);
    const point = v3(e.point);
    const num = (v: unknown): number | null => (typeof v === "number" && Number.isFinite(v) ? v : null);
    const stiffness = num(e.stiffness);
    const damping = num(e.damping);
    const rest = num(e.rest);
    if (!axis || !point || stiffness === null || damping === null || rest === null) continue;
    const idx = typeof e.body_index === "number" && Number.isInteger(e.body_index) && e.body_index >= 0 ? e.body_index : null;
    out.push({
      name: e.name,
      body: e.body,
      body_index: idx,
      joint: e.joint,
      axis,
      point,
      stiffness,
      damping,
      rest,
      travel: posOrNull(e.travel),
      diameter: posOrNull(e.diameter),
      wire_diameter: posOrNull(e.wire_diameter),
      turns: posOrNull(e.turns),
      color: typeof e.color === "string" ? e.color : null,
      form: formLooks(e),
    });
  }
  return out;
}

/** The read-out's kind for a joint's coordinate: a hinge's in degrees, a
 *  slide's or a screw's in the settings' length (readout.ts). */
export function coordinateKind(joint: JointKind): "hinge" | "slide" {
  return joint === "hinge" ? "hinge" : "slide";
}

// ---- the shape ---------------------------------------------------------------------

/** The coil's turns lie this many wires apart along the axis: open, so the
 *  turns read as a coil, not a tube. */
export const JOINT_COIL_PITCH_WIRES = 2;

/** A joint spring's coil as drawn (spring.ts coilSize: the scene's sizes
 *  where given, the viewer's rule otherwise). */
export function jointCoilSize(js: Pick<JointSpringInfo, "diameter" | "wire_diameter" | "turns">, sceneSize: number): CoilSize {
  return coilSize({ diameter: js.diameter, wire_diameter: js.wire_diameter, turns: js.turns }, sceneSize);
}

/** The coil's length along the axis (m): its turns JOINT_COIL_PITCH_WIRES
 *  wires apart. */
export function jointCoilLength(size: Pick<CoilSize, "wire" | "turns">): number {
  return size.turns * JOINT_COIL_PITCH_WIRES * size.wire;
}

/** The coil's centre line in the body's frame (3 numbers a point):
 *  `size.turns` turns about the unit axis through `point`, centred on it,
 *  at the helix's radius (spring.ts helixRadius), POINTS_PER_TURN points a
 *  turn (spring.ts' count), `length` long along the axis (rung AN.9: the
 *  scene's drawn `length`; left out, jointCoilLength's two wires a turn). */
export function jointCoil(js: Pick<JointSpringInfo, "axis" | "point">, size: CoilSize, pointsPerTurn = 24, length: number | null = null): Float32Array {
  const l = Math.hypot(js.axis[0], js.axis[1], js.axis[2]);
  const u: V3 = l > 0 ? [js.axis[0] / l, js.axis[1] / l, js.axis[2] / l] : [0, 0, 1];
  const e1 = perpOf(u);
  const e2: V3 = [u[1] * e1[2] - u[2] * e1[1], u[2] * e1[0] - u[0] * e1[2], u[0] * e1[1] - u[1] * e1[0]];
  const r = helixRadius(size);
  const turns = size.turns > 0 && Number.isFinite(size.turns) ? size.turns : 1;
  const L = length !== null && length > 0 && Number.isFinite(length) ? length : jointCoilLength({ wire: size.wire, turns });
  const n = Math.max(2, Math.ceil(turns * pointsPerTurn));
  const out = new Float32Array(3 * (n + 1));
  for (let k = 0; k <= n; k++) {
    const s = k / n;
    const th = 2 * Math.PI * turns * s;
    const z = -L / 2 + s * L;
    for (let c = 0; c < 3; c++) out[3 * k + c] = js.point[c]! + u[c]! * z + r * (e1[c]! * Math.cos(th) + e2[c]! * Math.sin(th));
  }
  return out;
}

// ---- the real spring (rung AN.9, 2.0.0's item 4; spring.ts' forms) -------------------

/** What a joint spring is drawn as and at what sizes (spring.ts drawnForm
 *  and formSize): its form, a damper where it has none and a stiffness of
 *  0, a helical coil otherwise. */
export function jointFormSize(js: Pick<JointSpringInfo, "diameter" | "wire_diameter" | "turns" | "stiffness" | "form">, sceneSize: number): FormSize {
  const coil = jointCoilSize(js, sceneSize);
  return formSize(drawnForm(js.form, true, js.stiffness), coil, js.form, true);
}

/** Points of a circle drawn as lines: this many a turn. */
export const CIRCLE_POINTS = 24;
/** A barrel's and a rod's generators (lines along the axis on the
 *  cylinder), so the wireframe reads as a cylinder at any turn of the view. */
export const STRUT_GENERATORS = 4;

/** The spiral's centre line (3 numbers a point) in the plane normal to the
 *  unit axis through `point`: from its arbor, SPIRAL_ARBOR_FRACTION of its
 *  outer radius, out to the helix's radius (spring.ts helixRadius: the
 *  outside of the wire at diameter / 2), `turns` turns, Archimedean. */
export function jointSpiral(js: Pick<JointSpringInfo, "axis" | "point">, size: CoilSize, pointsPerTurn = 24): Float32Array {
  const { e1, e2 } = frameOf(js.axis);
  const rOut = helixRadius(size);
  const rIn = SPIRAL_ARBOR_FRACTION * rOut;
  const turns = size.turns > 0 && Number.isFinite(size.turns) ? size.turns : 1;
  const n = Math.max(2, Math.ceil(turns * pointsPerTurn));
  const out = new Float32Array(3 * (n + 1));
  for (let k = 0; k <= n; k++) {
    const s = k / n;
    const th = 2 * Math.PI * turns * s;
    const r = rIn + (rOut - rIn) * s;
    for (let c = 0; c < 3; c++) out[3 * k + c] = js.point[c]! + r * (e1[c]! * Math.cos(th) + e2[c]! * Math.sin(th));
  }
  return out;
}

/** The unit axis and two unit vectors square to it and each other (e1
 *  screw.ts perpOf's choice, e2 = axis x e1). */
function frameOf(axis: V3): { u: V3; e1: V3; e2: V3 } {
  const l = Math.hypot(axis[0], axis[1], axis[2]);
  const u: V3 = l > 0 ? [axis[0] / l, axis[1] / l, axis[2] / l] : [0, 0, 1];
  const e1 = perpOf(u);
  const e2: V3 = [u[1] * e1[2] - u[2] * e1[1], u[2] * e1[0] - u[0] * e1[2], u[0] * e1[1] - u[1] * e1[0]];
  return { u, e1, e2 };
}

/** A polyline's points as segments (two points each). */
function segmentsOf(line: Float32Array): number[] {
  const out: number[] = [];
  for (let k = 3; k < line.length; k += 3) out.push(line[k - 3]!, line[k - 2]!, line[k - 1]!, line[k]!, line[k + 1]!, line[k + 2]!);
  return out;
}

/** A cylinder's wireframe about the unit axis `u` (e1, e2 square to it):
 *  radius `r` from `z0` to `z1` along it from `p`, a circle at each end and
 *  STRUT_GENERATORS lines between them. */
function cylinderSegments(p: V3, f: { u: V3; e1: V3; e2: V3 }, r: number, z0: number, z1: number): number[] {
  const at = (z: number, th: number): V3 => [0, 1, 2].map((c) => p[c]! + f.u[c]! * z + r * (f.e1[c]! * Math.cos(th) + f.e2[c]! * Math.sin(th))) as V3;
  const out: number[] = [];
  for (const z of [z0, z1]) {
    for (let k = 0; k < CIRCLE_POINTS; k++) out.push(...at(z, (2 * Math.PI * k) / CIRCLE_POINTS), ...at(z, (2 * Math.PI * (k + 1)) / CIRCLE_POINTS));
  }
  for (let g = 0; g < STRUT_GENERATORS; g++) {
    const th = (2 * Math.PI * g) / STRUT_GENERATORS;
    out.push(...at(z0, th), ...at(z1, th));
  }
  return out;
}

/** A joint spring as drawn, in its body's frame: line segments, six
 *  numbers each (two points), by its form (spring.ts FormSize):
 *  - helical: the coil about the axis, centred on its point, its length
 *    the scene's or two wires a turn (jointCoil);
 *  - spiral: the flat spiral in the plane normal to the axis (jointSpiral);
 *  - leaf: a blade from the point along e1 (screw.ts perpOf of the axis)
 *    for its length, its width along the axis, its thickness along e2: the
 *    outline of its two faces and their four long edges' ends joined;
 *  - strut, damper: a barrel of radius diameter / 2 along the axis centred
 *    on the point for its length, and a rod of radius rod / 2 from the
 *    barrel's +axis end out for half the barrel's length. */
export function jointSpringSegments(js: Pick<JointSpringInfo, "axis" | "point">, z: FormSize): Float32Array {
  const f = frameOf(js.axis);
  const p = js.point;
  if (z.form === "spiral") return Float32Array.from(segmentsOf(jointSpiral(js, z.coil)));
  if (z.form === "leaf") {
    const L = z.length!;
    const w = z.width! / 2;
    const t = z.thickness! / 2;
    const at = (x: number, y: number, s: number): V3 => [0, 1, 2].map((c) => p[c]! + f.e1[c]! * x + f.u[c]! * y + f.e2[c]! * s) as V3;
    const out: number[] = [];
    for (const s of [-t, t]) {
      const q = [at(0, -w, s), at(L, -w, s), at(L, w, s), at(0, w, s)];
      for (let k = 0; k < 4; k++) out.push(...q[k]!, ...q[(k + 1) % 4]!);
    }
    for (const [x, y] of [[0, -w], [L, -w], [L, w], [0, w]] as const) out.push(...at(x, y, -t), ...at(x, y, t));
    return Float32Array.from(out);
  }
  if (z.form === "strut" || z.form === "damper") {
    const L = z.length!;
    const out = cylinderSegments(p, f, z.coil.diameter / 2, -L / 2, L / 2);
    out.push(...cylinderSegments(p, f, z.rod! / 2, L / 2, L));
    return Float32Array.from(out);
  }
  return Float32Array.from(segmentsOf(jointCoil(js, z.coil, 24, z.length)));
}

// ---- the moment's colour ----------------------------------------------------------

/** Each joint spring's largest |moment| over `frames` (the frames loaded:
 *  the run's once it is complete), 0 where none is known: the top of its
 *  colour's scale. */
export function momentPeaks(n: number, frames: Iterable<{ moment: readonly number[] } | undefined>): number[] {
  const out = new Array<number>(n).fill(0);
  for (const f of frames) {
    if (!f) continue;
    for (let k = 0; k < n; k++) {
      const m = Math.abs(f.moment[k] ?? NaN);
      if (m > out[k]!) out[k] = m;
    }
  }
  return out;
}

// ---- the words ------------------------------------------------------------------------

/** The stiffness in its joint's units: "0.2 N m/rad" on a hinge, "500 N/m"
 *  on a slide or a screw. */
export function stiffnessWords(js: Pick<JointSpringInfo, "joint" | "stiffness">): string {
  return `${Number(js.stiffness.toPrecision(3))} ${js.joint === "hinge" ? "N m/rad" : "N/m"}`;
}

/** Its joint's coordinate in the settings' units: "68.8 deg" on a hinge,
 *  "12.5 mm" on a slide or a screw. */
export function qWords(joint: JointKind, q: number): string {
  const kind = coordinateKind(joint);
  return `${fmtNumber(shownCoordinate(kind, q), kind)} ${coordinateUnit(kind)}`;
}

/** What it is, in words: "torsion spring on Lid's hinge" or "spring on
 *  Nut's screw". */
export function jointSpringKindWords(js: Pick<JointSpringInfo, "joint" | "body">): string {
  return `${js.joint === "hinge" ? "torsion spring" : "spring"} on ${js.body}'s ${js.joint}`;
}

/** The moment (or a slide's force) in its unit. */
export function momentWords(js: Pick<JointSpringInfo, "joint">, m: number, fmt: { force: (n: number) => string; torque: (n: number) => string }): string {
  return js.joint === "hinge" ? fmt.torque(m) : fmt.force(m);
}

/** The tooltip of a joint spring under the pointer: what it is, its
 *  stiffness and rest; at the frame shown, its moment and its joint's
 *  coordinate (the run's series); without them, what it holds. */
export function jointSpringTip(
  js: JointSpringInfo,
  moment: number | null,
  q: number | null,
  fmt: { force: (n: number) => string; torque: (n: number) => string },
): { name: string; lines: string[] } {
  const lines = [`${jointSpringKindWords(js)}, k ${stiffnessWords(js)}, rest ${qWords(js.joint, js.rest)}`];
  const known = (v: number | null): v is number => v !== null && Number.isFinite(v);
  if (known(moment) || known(q)) {
    lines.push(`${js.joint === "hinge" ? "moment" : "force"} ${known(moment) ? momentWords(js, moment, fmt) : "-"}`);
    lines.push(`q ${known(q) ? `${qWords(js.joint, q)}, ${qWords(js.joint, q - js.rest)} from its rest` : "-"}`);
  } else lines.push(`k (q - rest)${js.damping ? " + c dq/dt" : ""} on its joint`);
  return { name: js.name, lines };
}

/** What a joint spring is drawn as, in its row's title. */
const FORM_WORDS: Record<string, string> = {
  helical: "a coil about its axis",
  spiral: "a flat spiral about its axis",
  leaf: "a leaf from its pivot",
  strut: "a strut along its axis",
  damper: "a damper along its axis",
};

/** A joint spring's row in Springs: its stiffness beside its name, its
 *  joint, damping, rest and travel in its title. */
export function jointSpringWords(js: JointSpringInfo): { detail: string; title: string } {
  const parts = [jointSpringKindWords(js), `k ${stiffnessWords(js)}`];
  if (js.damping) parts.push(`c ${Number(js.damping.toPrecision(3))} ${js.joint === "hinge" ? "N m s/rad" : "N s/m"}`);
  parts.push(`rest ${qWords(js.joint, js.rest)}`);
  if (js.travel !== null) parts.push(`travel ${qWords(js.joint, js.travel)} either side of its rest`);
  parts.push(`drawn as ${FORM_WORDS[drawnForm(js.form, true, js.stiffness)]}, coloured by its moment`);
  return { detail: stiffnessWords(js), title: `${js.name}: ${parts.join(", ")}` };
}

/** A joint spring's read-out at a frame (the spring's peer): its moment
 *  (or force) and its joint's coordinate, each null where not read (a
 *  scene alone, a frame not loaded). */
export function jointSpringReadout(
  js: JointSpringInfo,
  o: { scene: boolean; moment: number | null; q: number | null },
  fmt: { force: (n: number) => string; torque: (n: number) => string },
): ElementReadout {
  const known = (v: number | null): number | null => (v !== null && Number.isFinite(v) ? v : null);
  const m = known(o.moment);
  const q = known(o.q);
  const none = o.scene ? "none in a scene alone (open its run to see it)" : "- (not loaded yet)";
  const what = js.joint === "hinge" ? "moment" : "force";
  const lines = [`${what}: ${m === null ? none : momentWords(js, m, fmt)}`, `q: ${q === null ? none : `${qWords(js.joint, q)}, ${qWords(js.joint, q - js.rest)} from its rest`}`, `${jointSpringKindWords(js)}, k ${stiffnessWords(js)}`];
  const fmtM = (v: number): string => momentWords(js, v, fmt);
  const values: ElementValue[] = [
    { label: what, value: m, fmt: fmtM },
    { label: "q", value: q, fmt: (v: number) => qWords(js.joint, v) },
  ];
  return { title: `${js.name} (joint spring)`, lines, values };
}

/** The joint spring an event names by its `spring` value (`spring_travel`
 *  on a joint spring, rung X.5), as an index into `names`, or -1. */
export function jointSpringOfEvent(values: Record<string, unknown> | undefined, names: readonly string[]): number {
  const s = values?.spring;
  return typeof s === "string" ? names.indexOf(s) : -1;
}
