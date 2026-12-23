// The scene's linear springs as the viewer draws them (1.6.0).
//
// What.  A spring (`springs[]`, `/api/nodes?springs=1`) joins a point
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
// 1.7.0 (issue 0002).  1.6.0 drew every coil at 8 % of its length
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
 *  With the coil as drawn (`size`, 1.7.0): its sizes and whether they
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

// ---- the real spring (2.0.0) ------------------------------------------------
//
// A spring is drawn as the spring it is: the scene's `form` (`/api/nodes?
// ...&form=1`, PROTOCOL.md "The springs' forms") is a helical coil (as
// above), a flat spiral about a joint's axis (a clock spring: Chrono's
// ChVisualShapeRotSpring), a leaf's blade, or a strut's barrel and rod (a gas
// strut; Adams' spring-damper graphic), and a joint spring of stiffness 0
// with no form, a pure damper, is drawn as its damper, a barrel and a rod.
// Each form reads the sizes `SPRING_FORM_SIZES` lists and no other (the
// viewer.md table, "What the scene controls", is written from that list and
// spring.test.ts moves each size to see the shape move); where the scene
// leaves one out, the rule's below sizes it, and the read-out says so.
// The prior art is the multibody codes' spring graphics named here; the
// sizes are the ones the standard spring formulas read (a helical coil's
// k = G d^4 / (8 D^3 n), a spiral's k = E b t^3 / (12 L), as
// docs/building-scenes.md gives them), so a spring is drawn at the sizes
// its stiffness is worked out from.

/** A spring's `form` as the scene gives it. */
export type SpringForm = "helical" | "spiral" | "leaf" | "strut";
/** What a spring is drawn as: its form, or a damper (a joint spring of
 *  stiffness 0 with no form). */
export type DrawnForm = SpringForm | "damper";

/** The scene's form fields as the app reads them (`form=1`'s four), each
 *  null where the scene gives none or the answer's value is not one the
 *  app can draw. */
export interface FormLooks {
  form: SpringForm | null;
  length: number | null;
  width: number | null;
  rod: number | null;
}

/** The sizes each form reads, on a joint spring and on a spring between
 *  two points (a spiral and a damper are a joint spring's only): the one
 *  list the viewer.md table and the geometry are held to. */
export const SPRING_FORM_SIZES: {
  joint: Record<DrawnForm, readonly string[]>;
  points: Record<"helical" | "leaf" | "strut", readonly string[]>;
} = {
  joint: {
    helical: ["diameter", "wire_diameter", "turns", "length"],
    spiral: ["diameter", "wire_diameter", "turns"],
    leaf: ["length", "width", "wire_diameter"],
    strut: ["diameter", "rod", "length"],
    damper: ["diameter", "rod", "length"],
  },
  points: {
    helical: ["diameter", "wire_diameter", "turns"],
    leaf: ["width", "wire_diameter"],
    strut: ["diameter", "rod", "length"],
  },
};

/** A spiral's inner end, on its arbor, as a share of its outer radius
 *  (a clock spring's arbor is a quarter of its barrel, near enough). */
export const SPIRAL_ARBOR_FRACTION = 0.25;
/** Without the scene's `length`, a leaf on a joint is this many coil
 *  diameters long (the coil's size: the scene's `diameter` or the rule's). */
export const LEAF_OF_DIAMETER = 5;
/** Without the scene's `width`, a leaf is this share of a coil diameter
 *  wide. */
export const LEAF_WIDTH_OF_DIAMETER = 0.5;
/** Without the scene's `wire_diameter`, a leaf is its width over this
 *  thick (a blade, not a bar). */
export const LEAF_WIDTH_OF_THICKNESS = 10;
/** Without the scene's `length`, a strut's or a damper's barrel on a joint
 *  is this many of its diameters long. */
export const STRUT_OF_DIAMETER = 3;
/** Without the scene's `length`, a strut's barrel between two points is
 *  this share of its rest length (of its ends' distance where none is
 *  known), never longer than the ends' distance. */
export const STRUT_BARREL_SHARE = 0.5;
/** Without the scene's `rod`, the rod is this share of the barrel's
 *  diameter (gas struts' catalogues: 15/6, 18/8, 22/10 mm). */
export const ROD_OF_DIAMETER = 0.4;

const FORMS: readonly SpringForm[] = ["helical", "spiral", "leaf", "strut"];

/** An answer entry's form fields as the app reads them (`form=1`; a server
 *  before 2.0.0 gives none: every field null, the coil drawn). */
export function formLooks(e: { form?: unknown; length?: unknown; width?: unknown; rod?: unknown } | null | undefined): FormLooks {
  const size = (v: unknown): number | null => (typeof v === "number" && Number.isFinite(v) && v > 0 ? v : null);
  const f = e?.form;
  return { form: FORMS.includes(f as SpringForm) ? (f as SpringForm) : null, length: size(e?.length), width: size(e?.width), rod: size(e?.rod) };
}

/** What a spring is drawn as: its form; with none, a damper on a joint
 *  spring of stiffness 0 and a helical coil otherwise.  A spiral between
 *  two points (which the reader refuses) is drawn as a coil. */
export function drawnForm(looks: Pick<FormLooks, "form">, onJoint: boolean, stiffness: number): DrawnForm {
  if (looks.form === null) return onJoint && stiffness === 0 ? "damper" : "helical";
  if (looks.form === "spiral" && !onJoint) return "helical";
  return looks.form;
}

/** A form's sizes as drawn (m) and where each came from: the coil's three
 *  (spring.ts coilSize) and the form's own. */
export interface FormSize {
  form: DrawnForm;
  coil: CoilSize;
  /** The drawn length: a coil's along its axis (a joint's), a leaf's, a
   *  barrel's; null where the form has none of its own. */
  length: number | null;
  /** A leaf's width and thickness (m), else null. */
  width: number | null;
  thickness: number | null;
  /** A strut's or a damper's rod diameter (m), else null. */
  rod: number | null;
  from: { length: SizeFrom; width: SizeFrom; thickness: SizeFrom; rod: SizeFrom };
}

/** The sizes a spring of form `form` is drawn at: each the scene's where
 *  `looks` gives it, the rule's above otherwise.  `coil` is the spring's
 *  coil size (coilSize), `wireGiven` whether its wire is the scene's (a
 *  leaf's thickness), `lengthHint` the rule's length for a strut between
 *  two points (its rest length, or its ends' distance). */
export function formSize(form: DrawnForm, coil: CoilSize, looks: FormLooks, onJoint: boolean, lengthHint: number | null = null): FormSize {
  const out: FormSize = { form, coil, length: null, width: null, thickness: null, rod: null, from: { length: "viewer", width: "viewer", thickness: "viewer", rod: "viewer" } };
  const take = (k: "length" | "width" | "rod", given: number | null, rule: number): number => {
    out.from[k] = given !== null ? "scene" : "viewer";
    return given ?? rule;
  };
  if (form === "helical" && onJoint) out.length = take("length", looks.length, jointCoilRuleLength(coil));
  if (form === "leaf") {
    if (onJoint) out.length = take("length", looks.length, LEAF_OF_DIAMETER * coil.diameter);
    out.width = take("width", looks.width, LEAF_WIDTH_OF_DIAMETER * coil.diameter);
    out.from.thickness = coil.from.wire;
    out.thickness = coil.from.wire === "scene" ? coil.wire : out.width / LEAF_WIDTH_OF_THICKNESS;
  }
  if (form === "strut" || form === "damper") {
    const rule = onJoint ? STRUT_OF_DIAMETER * coil.diameter : STRUT_BARREL_SHARE * (lengthHint !== null && lengthHint > 0 ? lengthHint : 0);
    out.length = take("length", looks.length, rule);
    out.rod = take("rod", looks.rod, ROD_OF_DIAMETER * coil.diameter);
  }
  return out;
}

/** A joint spring's coil length along its axis by the rule (1.14.0): its
 *  turns two wires apart (jointspring.ts JOINT_COIL_PITCH_WIRES, the same
 *  number, kept here so spring.ts imports nothing of jointspring.ts). */
export function jointCoilRuleLength(size: Pick<CoilSize, "wire" | "turns">): number {
  return size.turns * 2 * size.wire;
}

/** A spring between two points as its tube is drawn (viewer.ts lays it
 *  with tube.ts `add`): the centre line's points (world, m), each segment's
 *  radius (m, before the width control), and a leaf's band (its half width
 *  and the direction it lies across), null for a round tube. */
export interface SpringTube {
  points: Float32Array;
  radii: number[];
  band: { half: number; across: V3 } | null;
}

/** The tube of a spring between `a` and `b` (world, m) drawn as `z`: a
 *  helical coil (coil, the wire's radius each segment); a leaf, one
 *  segment from a to b, a band `width` across (square to the line, the
 *  coil's own first direction) and as thick as its `thickness`; a strut, a
 *  barrel of radius diameter / 2 from a toward b for its length (never past
 *  b), then the rod of radius rod / 2 on to b. */
export function springTube(a: V3, b: V3, z: FormSize): SpringTube {
  const d = sub(b, a);
  const L = len(d);
  if (z.form === "leaf" && L > 0 && isFinite(L)) {
    const u = mul(d, 1 / L);
    return { points: Float32Array.from([...a, ...b]), radii: [z.thickness! / 2], band: { half: z.width! / 2, across: perp(u) } };
  }
  if ((z.form === "strut" || z.form === "damper") && L > 0 && isFinite(L)) {
    const u = mul(d, 1 / L);
    const lb = Math.min(Math.max(z.length ?? 0, 0), L);
    if (lb >= L) return { points: Float32Array.from([...a, ...b]), radii: [z.coil.diameter / 2], band: null };
    if (!(lb > 0)) return { points: Float32Array.from([...a, ...b]), radii: [z.rod! / 2], band: null };
    const m = add(a, mul(u, lb));
    return { points: Float32Array.from([...a, ...m, ...b]), radii: [z.coil.diameter / 2, z.rod! / 2], band: null };
  }
  const c = coil(a, b, helixRadius(z.coil), z.coil.turns);
  return { points: c, radii: new Array<number>(c.length / 3 - 1).fill(z.coil.wire / 2), band: null };
}

/** The tooltip's and the read-out's line for a form other than the coil:
 *  what it is drawn as and its sizes, each named the scene's or the rule's
 *  (the coil's own lines are coilLines'). */
export function formLines(z: FormSize, fmtLength: (m: number) => string, factor = 1): string[] {
  const whose = (w: SizeFrom): string => (w === "scene" ? "the scene's" : "the rule's");
  // the width control's factor (viewer.ts laySprings scales a spring between two points' every
  // radius by it), said beside the sizes it scales as coilLines says a coil's, so a
  // drawn size is never called the scene's: a strut's barrel and rod, a leaf's band
  const scaled = factor !== 1 && (z.form === "strut" || z.form === "damper" || z.form === "leaf");
  const lines = formSizeLines(z, fmtLength, whose);
  if (scaled) lines.push(z.form === "leaf" ? `drawn ${formatFactor(factor)}× its width and thickness` : `barrel and rod drawn ${formatFactor(factor)}× their diameters`);
  return lines;
}

/** `formLines`' sizes, before the width control's factor. */
function formSizeLines(z: FormSize, fmtLength: (m: number) => string, whose: (w: SizeFrom) => string): string[] {
  switch (z.form) {
    case "helical":
      return z.length === null ? [] : [`a helical coil ${fmtLength(z.length)} long (${whose(z.from.length)})`];
    case "spiral":
      return [`a flat spiral ${fmtLength(z.coil.diameter)} across (${whose(z.coil.from.diameter)}), ${Number(z.coil.turns.toPrecision(3))} turns`];
    case "leaf": {
      const along = z.length === null ? "between its ends" : `${fmtLength(z.length)} long (${whose(z.from.length)})`;
      return [`a leaf ${along}, ${fmtLength(z.width!)} wide (${whose(z.from.width)}), ${fmtLength(z.thickness!)} thick (${whose(z.from.thickness)})`];
    }
    case "strut":
    case "damper":
      return [`${z.form === "strut" ? "a strut" : "a damper"}: barrel ${fmtLength(z.coil.diameter)} across (${whose(z.coil.from.diameter)}), ${fmtLength(z.length ?? 0)} long (${whose(z.from.length)}); rod ${fmtLength(z.rod!)} (${whose(z.from.rod)})`];
  }
}
