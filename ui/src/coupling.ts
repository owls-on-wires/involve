// The scene's couplings as the viewer draws and names them (rung U.7,
// 1.12.0: item 5's app half; the peer is the spring, CONTRIBUTING's peer
// table).
//
// What.  A coupling (`couplings[]`, `/api/nodes?couplings=1`, rung
// U.6) holds `q_b - ratio q_a = d` between two bodies' joint coordinates,
// `d` within the backlash's band: two gears, a rack and its pinion, a
// worm and its wheel.  It is drawn as what a maker draws for a gear pair:
// each hinge's pitch circle about its axis, a rack's pitch line along its
// slide, placed by its body's pose at every frame as a mesh is
// (PROTOCOL.md, "Placing a mesh": a body-frame point p is at X + R(Q) (p -
// com)), so the circles turn and the line slides with their bodies.  The
// circles meet where the teeth mesh.
//
// Why a spoke and ticks.  A circle turning about its own centre looks
// still.  Each pitch circle carries one spoke, from its centre toward
// the mesh point at the lay, and a rack's line carries ticks across it:
// the spokes turn by each body's own angle (the ratio between them seen),
// the ticks slide by the rack's travel.  Prior art (notes.md): Adams'
// gear joint draws the two pitch circles through the contact marker, its
// rack-and-pinion joint a circle and a line; CAD gear mates draw nothing.
//
// The radii.  The scene gives a hinge's pitch radius (`pitch_radius_a`,
// `pitch_radius_b`) when the ratio comes from the teeth (the owner's
// ruling 2 (a) of 1.12.0); a coupling given by a typed `ratio` has none
// (PROTOCOL.md).  So the radius drawn is, first that applies
// (`pitchRadii`, and the tooltip says which):
// 1. the scene's;
// 2. a rack's pinion with a typed ratio: the ratio itself, metres of rack
//    a radian (its inverse written slide first) - exact, not a drawing's
//    choice;
// 3. two hinges, the other's radius given: by the ratio (r_b = r_a /
//    |ratio|, the pitch circles rolling on one another);
// 4. two hinges, neither given: the distance between the two pitch points
//    at the lay (the centre distance) split by the ratio, an external mesh
//    meeting on the line of centres (Shigley, ch. 13: r_a + r_b = c);
// 5. that distance under the viewer's own radius (two gears on one axis,
//    or axes that meet): the viewer's radius, DEFAULT_PITCH_SCENE_FRACTION
//    of the scene's size, for b, and a by the ratio.
// A worm's pitch circles under 4 are a drawing (a worm's ratio is its
// lead over its wheel, not a quotient of radii): the tooltip says the
// radii came from the centre distance.
//
// The gears (rung AH.5, 1.23.0: item 3 of goal-v1.23.0, the turning
// parts).  The scene may say how a coupling is drawn (its display fields,
// `CouplingInfo.display`): each side's pitch radius beside a typed ratio
// (the owner's ruling Q2 (a): the ratio rules the solver, the radii are
// drawn; rule 1 above takes them, and rule 3 the other side's from the
// ratio when one is given), each side's `teeth`, the gears' `face_width`
// and a `color`.  Where it gives them a hinge's side is drawn as a gear:
// - teeth: a tooth outline round the pitch circle, `z` teeth of module
//   m = 2 r / z, addendum m and dedendum 1.25 m (ISO 53's basic rack),
//   each a trapezoid (a drawing that reads as a gear and counts right,
//   not an involute), a's tooth centred on the spoke toward b and b's gap
//   there, so the pair looks meshed at the lay; not drawn on crossed axes
//   (a worm's `teeth` are its starts), where the words still name them;
// - face width: the pitch circle, the spoke and the teeth on both faces,
//   `face_width` apart along the axis, joined by GEAR_GENERATORS lines
//   along it at the outline's outer radius (a glyph's cylinder, as
//   glyphs.ts draws a sheave); a rack's line and ticks on both faces,
//   across its slide;
// - colour: its lines in it (viewer.ts), the palette's brass otherwise.
// Every field left out is drawn by the rule above, so a scene without them
// is drawn point for point as before (turningcases.ts, the record).
//
// Sizes from the scene (rung AN.10, 2.0.0's item 4).  A coupling says what
// it is drawn as (`kind`: gear, rack, worm, bevel, belt) and where along its
// axes (`z`, or a `point` of its gears' plane), and a rack or a worm its
// `length`; each left out is the rule's, and the read-out says whose
// (readout.ts sizeWords).  Prior art in the rung's notes: Chrono's gear
// frames (the axial place is the coupling's, not the body's: one arbor, two
// gears, two couplings), its pulley's two spans, Shigley's bevel cones and
// worm's centre distance.
// - The place (`placed`): with `z`, the first hinge's centre is z along its
//   axis from its body's origin, the other hinge's centre that point's foot
//   on its own axis (a compound arbor's second gear on its gear); with
//   `point` (body_a's frame), each hinge's centre is its foot; a rack's line
//   moves along its pinion's axis into that plane.  Left out, the server's
//   pitch points (U.6: the plane through body_b's origin), and a worm's
//   centres the feet of its axes' common perpendicular.
// - The kind (`drawnKind`): the scene's where its axes fit it (a rack a
//   hinge and a slide, a gear or a belt parallel axes, a worm or a bevel
//   crossed ones), else the rule's: a rack on a hinge and a slide, a gear
//   pair on parallel axes, pitch circles on crossed ones, two lines on two
//   slides.
// - Each kind drawn (`couplingShape`): a gear as above; a rack's line its
//   `length` long; a belt two pulleys and the two spans tangent to both,
//   laid at every frame from the pulleys' places (`beltSpans`, crossed where
//   the ratio reverses the turn); a worm (body_a) a cylinder of its pitch
//   radius along its axis, `length` long (WORM_LENGTH_RADII of the wheel's
//   radius by the rule), across its wheel's pitch circle; a bevel two pitch
//   cones from the apex where the axes meet, each pitch circle where
//   Shigley's cone distance puts it for the two radii.
// - The radii by kind (`pitchRadii`'s rule 4): a belt's pulleys split half
//   the centre distance (they do not touch); a worm's WORM_RADIUS_SHARE of
//   the axes' distance and the wheel the rest (one given: the other the
//   rest); a bevel's the viewer's (rule 5).  Coaxial hinges with a typed
//   ratio (a motion work the scene does not model) draw at the radii the
//   scene gives beside it, the parts' (rule 1), concentric.
//
// Everything here is plain numbers (no three.js), so it is unit tested
// (coupling.test.ts); viewer.ts draws the lines (a screen-space line, the
// hairline's material: a pitch circle has no wire to draw at a true size)
// and picks them, main.ts writes the tooltip and the row from the words
// here.

import { decodeDisplay, decodeSizes, type CouplingDisplay, type CouplingKindWord, type SizesOf } from "./api";
import { sizeWords, type DrawnSize, type ElementReadout, type ElementValue, type SizeFrom } from "./readout";
import type { BodyPose } from "./rope";
import { endAt, type V3 } from "./spring";

/** A body's pitch geometry as `/api/nodes?couplings=1` gives it, in its
 *  own frame: its joint's unit axis and a point (m), on a hinge the pitch
 *  circle's centre, on a rack's slide its pitch line's point nearest the
 *  pinion's axis (PROTOCOL.md, "With `couplings=1`"). */
export interface CouplingPitch {
  axis: V3;
  point: V3;
}

/** A body's joint as the coupling reads it: a hinge or a slide (null: a
 *  body with none, a scene the model refuses). */
export type CouplingJoint = "hinge" | "slide" | null;

/** One coupling as `/api/nodes?couplings=1` gives it (rung U.6). */
export interface CouplingInfo {
  name: string;
  body_a: string;
  body_a_index: number | null;
  joint_a: CouplingJoint;
  body_b: string;
  body_b_index: number | null;
  joint_b: CouplingJoint;
  /** q_b per q_a, signed, as the run reads it; null where only the model
   *  could say (a scene it refuses, the ratio from the radii). */
  ratio: number | null;
  efficiency: number;
  /** In body_b's units: rad on a hinge, m on a slide. */
  backlash: number;
  pitch_radius_a: number | null;
  pitch_radius_b: number | null;
  pitch_a: CouplingPitch | null;
  pitch_b: CouplingPitch | null;
  /** How the scene says to draw it (rung AH.5, 1.23.0: `/api/nodes?
   *  couplings=1&display=1`, api.ts decodeDisplay): its face width, each
   *  side's teeth and pitch radius, its colour, each null where the scene
   *  gives none.  Absent (an answer asked without `display`, a server
   *  before AH.4) is every field null: drawn by the rule. */
  display?: CouplingDisplay;
  /** What the scene says it is drawn as and where (rung AN.10: `/api/
   *  nodes?couplings=1&sizes=1`, api.ts decodeSizes): its kind, a rack's or
   *  a worm's length, its gears' plane by `z` or `point`, each null where
   *  the scene gives none.  Absent (an answer asked without `sizes`) is
   *  every field null: drawn by the rule. */
  sizes?: SizesOf["coupling"];
}

/** The answer's `couplings` as the app reads it: each entry kept only
 *  where its name, its bodies and its numbers are of their kinds (a
 *  malformed entry is dropped, never drawn half), the rest as given. */
export function couplingsOf(j: unknown): CouplingInfo[] {
  const list = (j as { couplings?: unknown } | null)?.couplings;
  if (!Array.isArray(list)) return [];
  const num = (v: unknown): number | null => (typeof v === "number" && Number.isFinite(v) ? v : null);
  const idx = (v: unknown): number | null => (typeof v === "number" && Number.isInteger(v) && v >= 0 ? v : null);
  const joint = (v: unknown): CouplingJoint => (v === "hinge" || v === "slide" ? v : null);
  const v3 = (v: unknown): V3 | null => (Array.isArray(v) && v.length === 3 && v.every((x) => typeof x === "number" && Number.isFinite(x)) ? [v[0], v[1], v[2]] : null);
  const pitch = (v: unknown): CouplingPitch | null => {
    const o = v as { axis?: unknown; point?: unknown } | null;
    const axis = v3(o?.axis);
    const point = v3(o?.point);
    return axis && point ? { axis, point } : null;
  };
  const out: CouplingInfo[] = [];
  for (const x of list) {
    const o = x as Record<string, unknown> | null;
    if (!o || typeof o.name !== "string" || typeof o.body_a !== "string" || typeof o.body_b !== "string") continue;
    out.push({
      name: o.name,
      body_a: o.body_a,
      body_a_index: idx(o.body_a_index),
      joint_a: joint(o.joint_a),
      body_b: o.body_b,
      body_b_index: idx(o.body_b_index),
      joint_b: joint(o.joint_b),
      ratio: num(o.ratio),
      efficiency: num(o.efficiency) ?? 1,
      backlash: num(o.backlash) ?? 0,
      pitch_radius_a: num(o.pitch_radius_a),
      pitch_radius_b: num(o.pitch_radius_b),
      pitch_a: pitch(o.pitch_a),
      pitch_b: pitch(o.pitch_b),
      display: decodeDisplay("coupling", o),
      // rung AN.10: its sizes, where the answer was asked them
      ...(["kind", "length", "z", "point"].some((k) => k in o) ? { sizes: decodeSizes("coupling", o) } : {}),
    });
  }
  return out;
}

// ---- the radii ---------------------------------------------------------------------

/** Without a radius the scene or the ratio gives, the pitch circle's
 *  radius as a fraction of the scene's size (the model's largest extent,
 *  viewer.ts `size`), as a spring's coil without its diameter is
 *  (spring.ts DEFAULT_COIL_SCENE_FRACTION): the same for every coupling. */
export const DEFAULT_PITCH_SCENE_FRACTION = 0.02;
/** Points a pitch circle is drawn through: a circle reads round at any
 *  zoom the view allows (rope.ts lays a wrap at 12 a turn at its
 *  coarsest; a gear is looked at closer). */
export const CIRCLE_POINTS = 64;
/** A rack's pitch line is drawn this many turns of its pinion long (its
 *  travel for so many turns, 2 pi r each), centred on its pitch point at
 *  the lay. */
export const RACK_TURNS = 1;
/** Ticks across a rack's line, evenly along it, so its sliding shows. */
export const RACK_TICKS = 12;
/** A tick's length as a share of its pinion's pitch radius (the rack's
 *  tooth depth is about a quarter of the module, a tenth of a small
 *  pinion's radius; this is a mark, seen at the home view). */
export const TICK_FRACTION = 0.15;

/** Where a drawn pitch radius came from (the module's header, 1 to 5). */
export type RadiusFrom = "scene" | "ratio" | "centres" | "viewer";

/** A hinge's pitch radius as drawn (m) and where it came from. */
export interface PitchRadius {
  radius: number;
  from: RadiusFrom;
}

const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const mul = (a: V3, s: number): V3 => [a[0] * s, a[1] * s, a[2] * s];
const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const len = (a: V3): number => Math.sqrt(dot(a, a));
const unit = (a: V3): V3 | null => {
  const l = len(a);
  return l > 0 && Number.isFinite(l) ? mul(a, 1 / l) : null;
};

/** q (x y z w) applied to v; its conjugate (the inverse of a unit q)
 *  with `inverse`. */
export function rotate(q: readonly [number, number, number, number], v: V3, inverse = false): V3 {
  const s = inverse ? -1 : 1;
  const x = s * q[0];
  const y = s * q[1];
  const z = s * q[2];
  const w = q[3];
  // v + 2 w (u x v) + 2 u x (u x v), u the vector part
  const cx = y * v[2] - z * v[1];
  const cy = z * v[0] - x * v[2];
  const cz = x * v[1] - y * v[0];
  return [v[0] + 2 * (w * cx + (y * cz - z * cy)), v[1] + 2 * (w * cy + (z * cx - x * cz)), v[2] + 2 * (w * cz + (x * cy - y * cx))];
}

/** A direction of a body's frame in the world at `pose`. */
export function dirAt(v: V3, pose: BodyPose | null): V3 {
  return pose ? rotate(pose.Q, v) : [v[0], v[1], v[2]];
}

/** A world direction in a body's frame at `pose`. */
export function dirIn(v: V3, pose: BodyPose | null): V3 {
  return pose ? rotate(pose.Q, v, true) : [v[0], v[1], v[2]];
}

/** A worm's pitch radius by the rule, a share of its axis's distance from
 *  its wheel's (the wheel the rest): a single-start worm's pitch diameter is
 *  about a third of the centre distance for a wheel of 30 teeth or so
 *  (Shigley, ch. 13-11), a quarter of it reads as a worm across a wheel. */
export const WORM_RADIUS_SHARE = 0.25;
/** A worm's drawn length by the rule, in its wheel's pitch radii: a worm's
 *  threaded face is about the wheel's pitch diameter or a little less. */
export const WORM_LENGTH_RADII = 1.5;
/** A belt's two pulleys by the rule share this much of their centre
 *  distance (r_a + r_b), split by the ratio, so they do not touch. */
export const BELT_RADII_SHARE = 0.5;

/** What a coupling is drawn as (rung AN.10): one of the scene's kinds, or
 *  the rule's two that are no kind of the scene's (pitch circles on crossed
 *  axes the scene gives no kind, two pitch lines on two slides). */
export type DrawnKind = CouplingKindWord | "circles" | "lines";

/** What it is drawn as, whose, and the kind the scene gave (null none;
 *  given and not drawn where its axes do not fit it). */
export interface KindDrawn {
  kind: DrawnKind;
  from: SizeFrom;
  given: CouplingKindWord | null;
}

/** What coupling `c` is drawn as at the lay (the module's header): the
 *  scene's `kind` where its joints and axes fit it, else the rule's. */
export function drawnKind(c: CouplingInfo, lay: (i: number) => BodyPose | null): KindDrawn {
  const slides = (c.joint_a === "slide" ? 1 : 0) + (c.joint_b === "slide" ? 1 : 0);
  const crossed = crossedAxes(c, lay);
  const rule: DrawnKind = slides === 2 ? "lines" : slides === 1 ? "rack" : crossed ? "circles" : "gear";
  const given = c.sizes?.kind ?? null;
  const hinges = c.joint_a === "hinge" && c.joint_b === "hinge";
  const fits = given !== null && (given === "rack" ? slides === 1 : hinges && (given === "worm" || given === "bevel" ? crossed : !crossed));
  return fits ? { kind: given, from: "scene", given } : { kind: rule, from: "rule", given };
}

/** A world point in a body's frame at `pose` (endAt's inverse). */
function toBody(x: V3, pose: BodyPose | null): V3 {
  return pose ? add(dirIn(sub(x, pose.X), pose), pose.com) : [x[0], x[1], x[2]];
}

/** `x`'s foot on the line through `o` along unit `u`. */
function foot(x: V3, o: V3, u: V3): V3 {
  return add(o, mul(u, dot(sub(x, o), u)));
}

/** The closest points of the lines through `p` along unit `u` and through
 *  `q` along unit `v` (their common perpendicular's feet), or null where
 *  they are parallel. */
export function closestPoints(p: V3, u: V3, q: V3, v: V3): [V3, V3] | null {
  const b = dot(u, v);
  const den = 1 - b * b;
  if (!(den > GEAR_PARALLEL * GEAR_PARALLEL)) return null;
  const w = sub(p, q);
  const d = dot(u, w);
  const e = dot(v, w);
  const s = (b * e - d) / den;
  const t = (e - b * d) / den;
  return [add(p, mul(u, s)), add(q, mul(v, t))];
}

/** Coupling `c` with its pitch points moved to where the scene places its
 *  gears (rung AN.10, the module's header): by its `z`, or its `point`, or
 *  (a worm left unplaced) the feet of its axes' common perpendicular;
 *  otherwise `c` itself.  Everything downstream (the radii's centre
 *  distance, the shape, the mesh point) reads the moved points. */
export function placed(c: CouplingInfo, lay: (i: number) => BodyPose | null, kind: DrawnKind): CouplingInfo {
  if (!c.pitch_a || !c.pitch_b || c.body_a_index === null || c.body_b_index === null) return c;
  const pa = lay(c.body_a_index);
  const pb = lay(c.body_b_index);
  const A0 = endAt(c.pitch_a.point, pa);
  const B0 = endAt(c.pitch_b.point, pb);
  const ua = unit(dirAt(c.pitch_a.axis, pa));
  const ub = unit(dirAt(c.pitch_b.axis, pb));
  if (!ua || !ub) return c;
  const hingeA = c.joint_a === "hinge";
  const hingeB = c.joint_b === "hinge";
  const z = c.sizes?.z ?? null;
  const P = c.sizes?.point ?? null;
  let A = A0;
  let B = B0;
  if ((z !== null || P !== null) && (hingeA || hingeB)) {
    // each hinge's centre; a slide's line point moved along the pinion's axis into its plane
    if (z !== null) {
      if (hingeA) A = endAt(mul(unit(c.pitch_a.axis) ?? c.pitch_a.axis, z), pa);
      else B = endAt(mul(unit(c.pitch_b.axis) ?? c.pitch_b.axis, z), pb);
      if (hingeA && hingeB) B = foot(A, B0, ub);
    } else if (P !== null) {
      const Pw = endAt(P, pa);
      if (hingeA) A = foot(Pw, A0, ua);
      if (hingeB) B = foot(Pw, B0, ub);
    }
    if (hingeA && !hingeB) B = add(B0, mul(ua, dot(sub(A, B0), ua)));
    if (hingeB && !hingeA) A = add(A0, mul(ub, dot(sub(B, A0), ub)));
  } else if (kind === "worm") {
    const f = closestPoints(A0, ua, B0, ub);
    if (f) [A, B] = f;
  } else return c;
  return { ...c, pitch_a: { axis: c.pitch_a.axis, point: toBody(A, pa) }, pitch_b: { axis: c.pitch_b.axis, point: toBody(B, pb) } };
}

/** Each side's pitch radius as drawn (null: a slide, or a side with no
 *  pitch to draw): the module's header's rules 1 to 5, in order, rule 4 by
 *  the drawn `kind` (rung AN.10: a belt's, a worm's, a bevel's).  `lay`
 *  gives a body's pose at the lay (the scene's), `sceneSize` the model's
 *  largest extent (m). */
export function pitchRadii(c: CouplingInfo, lay: (i: number) => BodyPose | null, sceneSize: number, kind: DrawnKind | null = null): { a: PitchRadius | null; b: PitchRadius | null } {
  const hingeA = c.joint_a === "hinge" && c.pitch_a !== null;
  const hingeB = c.joint_b === "hinge" && c.pitch_b !== null;
  const rho = c.ratio !== null && c.ratio !== 0 ? Math.abs(c.ratio) : null;
  const fallback = DEFAULT_PITCH_SCENE_FRACTION * (sceneSize > 0 && Number.isFinite(sceneSize) ? sceneSize : 1);
  const given = (r: number | null | undefined): number | null => (r !== null && r !== undefined && r > 0 ? r : null);
  // 1: the scene's, the radii its ratio is derived from or (rung AH.5,
  // ruling Q2 (a)) those it draws beside a typed ratio
  const ra = given(c.pitch_radius_a) ?? given(c.display?.radius_a);
  const rb = given(c.pitch_radius_b) ?? given(c.display?.radius_b);
  let a: PitchRadius | null = hingeA && ra !== null ? { radius: ra, from: "scene" } : null;
  let b: PitchRadius | null = hingeB && rb !== null ? { radius: rb, from: "scene" } : null;
  // 2: a rack's pinion by its typed ratio (m of rack a radian; its
  // inverse, rad a metre, written slide first)
  if (hingeA && !a && c.joint_b === "slide" && rho !== null) a = { radius: rho, from: "ratio" };
  if (hingeB && !b && c.joint_a === "slide" && rho !== null) b = { radius: 1 / rho, from: "ratio" };
  if (!(hingeA && hingeB)) return { a: hingeA ? (a ?? { radius: fallback, from: "viewer" }) : null, b: hingeB ? (b ?? { radius: fallback, from: "viewer" }) : null };
  const k = rho ?? 1;
  const pa = c.body_a_index === null ? null : lay(c.body_a_index);
  const pb = c.body_b_index === null ? null : lay(c.body_b_index);
  const d = len(sub(endAt(c.pitch_a!.point, pa), endAt(c.pitch_b!.point, pb)));
  // rung AN.10: a worm's radii are its axes' distance, not a quotient of radii
  if (kind === "worm") {
    const rest = (r: PitchRadius): PitchRadius => (d > r.radius ? { radius: d - r.radius, from: "centres" } : { radius: fallback, from: "viewer" });
    if (a && !b) b = rest(a);
    if (b && !a) a = rest(b);
    if (a && b) return { a, b };
    if (Number.isFinite(d) && d >= fallback) return { a: { radius: WORM_RADIUS_SHARE * d, from: "centres" }, b: { radius: (1 - WORM_RADIUS_SHARE) * d, from: "centres" } };
    return { a: { radius: fallback * WORM_RADIUS_SHARE, from: "viewer" }, b: { radius: fallback, from: "viewer" } };
  }
  // 3: the other's given, by the ratio (r_a q_a = r_b q_b)
  if (a && !b) b = { radius: a.radius / k, from: "ratio" };
  if (b && !a) a = { radius: b.radius * k, from: "ratio" };
  if (a && b) return { a, b };
  // 4: the centre distance at the lay, split by the ratio (a belt's pulleys a share of it;
  // a bevel's axes meet, rule 5)
  const span = kind === "belt" ? BELT_RADII_SHARE * d : d;
  if (kind !== "bevel" && Number.isFinite(span) && span >= fallback) return { a: { radius: (span * k) / (1 + k), from: "centres" }, b: { radius: span / (1 + k), from: "centres" } };
  // 5: the viewer's
  return { a: { radius: fallback * k, from: "viewer" }, b: { radius: fallback, from: "viewer" } };
}

// ---- the shape -------------------------------------------------------------------------

/** One side of a coupling as drawn, in its body's frame: its polylines
 *  (a pitch circle closed on itself and its spoke, or a rack's line and
 *  its ticks), each a list of points (m). */
export interface CouplingSide {
  body: number;
  kind: "circle" | "line";
  lines: V3[][];
}

/** A unit vector across `axis` (any, where nothing better is given). */
function across(axis: V3): V3 {
  const t: V3 = Math.abs(axis[0]) < 0.9 ? [1, 0, 0] : [0, 1, 0];
  return unit(cross(axis, t)) ?? [0, 0, 1];
}

/** `v` less its part along unit `axis`, as a unit vector, or null. */
function acrossToward(v: V3, axis: V3): V3 | null {
  return unit(sub(v, mul(axis, dot(v, axis))));
}

/** A gear's addendum and dedendum in modules (rung AH.5; ISO 53's basic
 *  rack): its tip circle r + m, its root circle r - 1.25 m, m = 2 r / z. */
export const ADDENDUM_MODULES = 1;
export const DEDENDUM_MODULES = 1.25;
/** A drawn tooth's half-width at its root and at its tip, as shares of
 *  its angular pitch 2 pi / z: a trapezoid about 0.44 of the pitch thick
 *  at the pitch circle (a real tooth is half; the gap is drawn wider so
 *  the outline reads at a glance). */
export const TOOTH_ROOT_SHARE = 0.32;
export const TOOTH_TIP_SHARE = 0.14;
/** The least root circle, a share of the pitch radius: a gear of very few
 *  teeth (TEETH allows one) has a dedendum past its centre. */
export const ROOT_LEAST = 0.1;
/** Lines along a gear's axis joining its two faces (with `face_width`),
 *  evenly round it from its spoke, as glyphs.ts' GLYPH_GENERATORS round a
 *  sheave. */
export const GEAR_GENERATORS = 8;
/** Two hinges' axes at the lay are parallel when the sine of the angle
 *  between them is under this: a spur pair; otherwise crossed (a worm, a
 *  bevel), where the teeth are not drawn.  The scene's axes are typed
 *  (`[1, 0, 0]`), so a parallel pair is parallel to the float. */
export const GEAR_PARALLEL = 1e-6;

/** A gear's drawn circles (m) for a pitch radius `r` and `z` teeth: its
 *  module, tip and root (module constants). */
export function gearCircles(r: number, z: number): { module: number; tip: number; root: number } {
  const module = (2 * r) / z;
  return { module, tip: r + ADDENDUM_MODULES * module, root: Math.max(r - DEDENDUM_MODULES * module, ROOT_LEAST * r) };
}

/** A gear's tooth outline, closed, in the plane through `centre` spanned
 *  by unit e1 and e2: `z` trapezoidal teeth on its pitch radius `r`, the
 *  first centred at angle `phase` from e1 (module constants). */
export function toothOutline(centre: V3, e1: V3, e2: V3, r: number, z: number, phase: number): V3[] {
  const { tip, root } = gearCircles(r, z);
  const step = (2 * Math.PI) / z;
  const at = (rad: number, th: number): V3 => add(centre, add(mul(e1, rad * Math.cos(th)), mul(e2, rad * Math.sin(th))));
  const out: V3[] = [];
  for (let t = 0; t < z; t++) {
    const c = phase + t * step;
    out.push(at(root, c - TOOTH_ROOT_SHARE * step), at(tip, c - TOOTH_TIP_SHARE * step), at(tip, c + TOOTH_TIP_SHARE * step), at(root, c + TOOTH_ROOT_SHARE * step));
  }
  out.push(out[0]!);
  return out;
}

/** Whether a coupling's two hinges' axes cross at the lay (a worm, a
 *  bevel: GEAR_PARALLEL), false for anything else. */
export function crossedAxes(c: CouplingInfo, lay: (i: number) => BodyPose | null): boolean {
  if (c.joint_a !== "hinge" || c.joint_b !== "hinge" || !c.pitch_a || !c.pitch_b || c.body_a_index === null || c.body_b_index === null) return false;
  const ua = unit(dirAt(c.pitch_a.axis, lay(c.body_a_index)));
  const ub = unit(dirAt(c.pitch_b.axis, lay(c.body_b_index)));
  return !!ua && !!ub && len(cross(ua, ub)) > GEAR_PARALLEL;
}

/** A coupling's two sides in their bodies' frames, laid once (the scene's
 *  geometry and the radii): each hinge a pitch circle of its radius about
 *  its point across its axis, with a spoke from the centre toward the
 *  other side at the lay; each slide a line along its axis through its
 *  point, RACK_TURNS turns of its pinion long (of the viewer's radius for
 *  a slide coupled to a slide), ticked across toward the other side.
 *  With the scene's display fields (rung AH.5, the module's header): a
 *  hinge's teeth round its circle, and the face width's two faces joined
 *  along the axis (a rack's line and ticks on both faces).  None for a
 *  side whose body or pitch the answer does not give. */
export function couplingShape(c: CouplingInfo, radii: { a: PitchRadius | null; b: PitchRadius | null }, lay: (i: number) => BodyPose | null, sceneSize: number, kind: DrawnKind | null = null): CouplingSide[] {
  // rung AN.10: a worm and a bevel pair are drawn as themselves
  if (kind === "worm") return wormShape(c, radii, lay) ?? couplingShape(c, radii, lay, sceneSize);
  if (kind === "bevel") return bevelShape(c, radii, lay) ?? couplingShape(c, radii, lay, sceneSize);
  const fallback = DEFAULT_PITCH_SCENE_FRACTION * (sceneSize > 0 && Number.isFinite(sceneSize) ? sceneSize : 1);
  // a belt's pulleys carry no teeth (its spans are laid at each frame, beltSpans)
  const belt = kind === "belt";
  const sides = [
    { body: c.body_a_index, joint: c.joint_a, pitch: c.pitch_a, r: radii.a, teeth: belt ? null : (c.display?.teeth_a ?? null) },
    { body: c.body_b_index, joint: c.joint_b, pitch: c.pitch_b, r: radii.b, teeth: belt ? null : (c.display?.teeth_b ?? null) },
  ];
  const world = sides.map((s) => (s.body === null || !s.pitch ? null : endAt(s.pitch.point, lay(s.body))));
  // the hinge's radius beside a slide sizes the slide's line
  const pinion = sides.find((s) => s.joint === "hinge" && s.r)?.r?.radius ?? fallback;
  const width = c.display?.face_width ?? null;
  const faces = width !== null && width > 0 ? [-width / 2, width / 2] : null;
  const crossed = crossedAxes(c, lay);
  const out: CouplingSide[] = [];
  sides.forEach((s, k) => {
    if (s.body === null || !s.pitch || s.joint === null) return;
    const axis = unit(s.pitch.axis);
    if (!axis) return;
    const pose = lay(s.body);
    // toward the other side at the lay, in this body's frame
    const other = world[1 - k];
    const toward = other && world[k] ? acrossToward(dirIn(sub(other, world[k]!), pose), axis) : null;
    const e1 = toward ?? across(axis);
    const p = s.pitch.point;
    if (s.joint === "hinge" && s.r) {
      const e2 = cross(axis, e1);
      const r = s.r.radius;
      const plane = (q: V3): V3[][] => {
        const ring: V3[] = [];
        for (let i = 0; i <= CIRCLE_POINTS; i++) {
          const t = (2 * Math.PI * i) / CIRCLE_POINTS;
          ring.push(add(q, add(mul(e1, r * Math.cos(t)), mul(e2, r * Math.sin(t)))));
        }
        return [ring, [q, add(q, mul(e1, r))]];
      };
      if (!faces && s.teeth === null) {
        out.push({ body: s.body, kind: "circle", lines: plane(p) });
        return;
      }
      // a gear (rung AH.5): a's tooth on its spoke toward b, b's gap on
      // its spoke toward a
      const z = !crossed && s.teeth !== null ? s.teeth : null;
      const centres = faces ? faces.map((h) => add(p, mul(axis, h))) : [p];
      const lines: V3[][] = [];
      for (const q of centres) {
        lines.push(...plane(q));
        if (z !== null) lines.push(toothOutline(q, e1, e2, r, z, k === 0 ? 0 : Math.PI / z));
      }
      if (faces) {
        const outer = z !== null ? gearCircles(r, z).tip : r;
        for (let i = 0; i < GEAR_GENERATORS; i++) {
          const t = (2 * Math.PI * i) / GEAR_GENERATORS;
          const off = add(mul(e1, outer * Math.cos(t)), mul(e2, outer * Math.sin(t)));
          lines.push([add(centres[0]!, off), add(centres[1]!, off)]);
        }
      }
      out.push({ body: s.body, kind: "circle", lines });
      return;
    }
    // rung AN.10: the scene's `length`, else RACK_TURNS of its pinion
    const half = rackLength(c, pinion) / 2;
    const rack = (q: V3): V3[][] => {
      const lines: V3[][] = [[add(q, mul(axis, -half)), add(q, mul(axis, half))]];
      const tick = TICK_FRACTION * pinion;
      for (let i = 0; i < RACK_TICKS; i++) {
        const at = add(q, mul(axis, -half + (2 * half * (i + 0.5)) / RACK_TICKS));
        lines.push([at, add(at, mul(e1, -tick))]);
      }
      return lines;
    };
    // a rack's face width lies across its slide, along its pinion's axis
    // (rung AH.5)
    const e2 = cross(axis, e1);
    out.push({ body: s.body, kind: "line", lines: faces ? faces.flatMap((h) => rack(add(p, mul(e2, h)))) : rack(p) });
  });
  return out;
}

/** A rack's drawn line (m): the scene's `length` (rung AN.10), else
 *  RACK_TURNS turns of its pinion of radius `pinion`. */
export function rackLength(c: Pick<CouplingInfo, "sizes">, pinion: number): number {
  return c.sizes?.length ?? RACK_TURNS * 2 * Math.PI * pinion;
}

/** A worm's drawn length (m): the scene's `length` (rung AN.10), else
 *  WORM_LENGTH_RADII of its wheel's pitch radius. */
export function wormLength(c: Pick<CouplingInfo, "sizes">, wheel: number): number {
  return c.sizes?.length ?? WORM_LENGTH_RADII * wheel;
}

/** A circle of radius `r` about `q` in the plane of unit e1 and e2, closed,
 *  CIRCLE_POINTS a turn. */
function ring(q: V3, e1: V3, e2: V3, r: number): V3[] {
  const out: V3[] = [];
  for (let i = 0; i <= CIRCLE_POINTS; i++) {
    const t = (2 * Math.PI * i) / CIRCLE_POINTS;
    out.push(add(q, add(mul(e1, r * Math.cos(t)), mul(e2, r * Math.sin(t)))));
  }
  return out;
}

/** A worm and its wheel (rung AN.10), `c` placed (`placed`: its pitch
 *  points the feet of its axes' common perpendicular, or the scene's
 *  place): body_a the worm, a cylinder of its pitch radius about its axis
 *  through its point, `wormLength` long, its two end circles joined by
 *  GEAR_GENERATORS lines and its axis drawn through; body_b the wheel, its
 *  pitch circle about its point with a spoke toward the worm.  Null where a
 *  side is not a hinge with a radius, a body or a pitch. */
export function wormShape(c: CouplingInfo, radii: { a: PitchRadius | null; b: PitchRadius | null }, lay: (i: number) => BodyPose | null): CouplingSide[] | null {
  if (c.joint_a !== "hinge" || c.joint_b !== "hinge" || !c.pitch_a || !c.pitch_b || !radii.a || !radii.b || c.body_a_index === null || c.body_b_index === null) return null;
  const pa = lay(c.body_a_index);
  const pb = lay(c.body_b_index);
  const ua = unit(c.pitch_a.axis);
  const ub = unit(c.pitch_b.axis);
  if (!ua || !ub) return null;
  const W = endAt(c.pitch_a.point, pa);
  const C = endAt(c.pitch_b.point, pb);
  // the worm: across its axis toward the wheel's centre, in its own frame
  const e1 = acrossToward(dirIn(sub(C, W), pa), ua) ?? across(ua);
  const e2 = cross(ua, e1);
  const half = wormLength(c, radii.b.radius) / 2;
  const w = c.pitch_a.point;
  const ends = [add(w, mul(ua, -half)), add(w, mul(ua, half))];
  const worm: V3[][] = [ring(ends[0]!, e1, e2, radii.a.radius), ring(ends[1]!, e1, e2, radii.a.radius), [ends[0]!, ends[1]!]];
  for (let i = 0; i < GEAR_GENERATORS; i++) {
    const t = (2 * Math.PI * i) / GEAR_GENERATORS;
    const off = add(mul(e1, radii.a.radius * Math.cos(t)), mul(e2, radii.a.radius * Math.sin(t)));
    worm.push([add(ends[0]!, off), add(ends[1]!, off)]);
  }
  // the wheel: its pitch circle, its spoke toward the worm's axis
  const f1 = acrossToward(dirIn(sub(W, C), pb), ub) ?? across(ub);
  const f2 = cross(ub, f1);
  const q = c.pitch_b.point;
  const wheel: V3[][] = [ring(q, f1, f2, radii.b.radius), [q, add(q, mul(f1, radii.b.radius))]];
  return [
    { body: c.body_a_index, kind: "circle", lines: worm },
    { body: c.body_b_index, kind: "circle", lines: wheel },
  ];
}

/** A bevel pair's cones at the poses `pose` (rung AN.10; Shigley, ch.
 *  13-6), `c` placed: the apex where the two axes meet (the midpoint of
 *  their common perpendicular), each side's direction from the apex along
 *  its axis toward its placed point (+axis where the point is the apex),
 *  the shaft angle Sigma between them, tan(gamma_a) = sin(Sigma) / (r_b /
 *  r_a + cos(Sigma)), gamma_b = Sigma - gamma_a, the cone distance A = r_a /
 *  sin(gamma_a), each pitch circle's centre A cos(gamma) from the apex, and
 *  the mesh point A along the generator they share.  Null where a side is
 *  not a hinge with a radius, or the axes do not cross. */
export function bevelCones(
  c: CouplingInfo,
  radii: { a: PitchRadius | null; b: PitchRadius | null },
  pose: (i: number) => BodyPose | null,
): { apex: V3; centreA: V3; centreB: V3; axisA: V3; axisB: V3; mesh: V3 } | null {
  if (c.joint_a !== "hinge" || c.joint_b !== "hinge" || !c.pitch_a || !c.pitch_b || !radii.a || !radii.b || c.body_a_index === null || c.body_b_index === null) return null;
  const pa = pose(c.body_a_index);
  const pb = pose(c.body_b_index);
  const A0 = endAt(c.pitch_a.point, pa);
  const B0 = endAt(c.pitch_b.point, pb);
  const ua = unit(dirAt(c.pitch_a.axis, pa));
  const ub = unit(dirAt(c.pitch_b.axis, pb));
  if (!ua || !ub) return null;
  const f = closestPoints(A0, ua, B0, ub);
  if (!f) return null;
  const apex = mul(add(f[0], f[1]), 0.5);
  const side = (p: V3, u: V3): V3 => (dot(sub(p, apex), u) < 0 ? mul(u, -1) : u);
  const da = side(A0, ua);
  const db = side(B0, ub);
  const cosS = Math.max(-1, Math.min(1, dot(da, db)));
  const sinS = Math.sqrt(1 - cosS * cosS);
  const ra = radii.a.radius;
  const rb = radii.b.radius;
  const ga = Math.atan2(sinS, rb / ra + cosS);
  const gb = Math.atan2(sinS, ra / rb + cosS);
  const A = ra / Math.sin(ga);
  const q = unit(sub(db, mul(da, cosS)));
  if (!(A > 0) || !Number.isFinite(A) || !q) return null;
  const mesh = add(apex, mul(add(mul(da, Math.cos(ga)), mul(q, Math.sin(ga))), A));
  return { apex, centreA: add(apex, mul(da, A * Math.cos(ga))), centreB: add(apex, mul(db, A * Math.cos(gb))), axisA: da, axisB: db, mesh };
}

/** A bevel pair (rung AN.10): each side its pitch circle about its cone's
 *  centre (`bevelCones` at the lay) with a spoke toward the mesh point, and
 *  GEAR_GENERATORS lines from the apex to the circle (its pitch cone), in
 *  its body's frame.  Null where `bevelCones` is. */
export function bevelShape(c: CouplingInfo, radii: { a: PitchRadius | null; b: PitchRadius | null }, lay: (i: number) => BodyPose | null): CouplingSide[] | null {
  const g = bevelCones(c, radii, lay);
  if (!g || c.body_a_index === null || c.body_b_index === null || !radii.a || !radii.b) return null;
  const sides: [number, V3, V3, number][] = [
    [c.body_a_index, g.centreA, g.axisA, radii.a.radius],
    [c.body_b_index, g.centreB, g.axisB, radii.b.radius],
  ];
  return sides.map(([body, centre, axis, r]) => {
    const pose = lay(body);
    const e1 = acrossToward(sub(g.mesh, centre), axis) ?? across(axis);
    const e2 = cross(axis, e1);
    const lines: V3[][] = [ring(centre, e1, e2, r), [centre, add(centre, mul(e1, r))]];
    for (let i = 0; i < GEAR_GENERATORS; i++) {
      const t = (2 * Math.PI * i) / GEAR_GENERATORS;
      lines.push([g.apex, add(centre, add(mul(e1, r * Math.cos(t)), mul(e2, r * Math.sin(t))))]);
    }
    return { body, kind: "circle" as const, lines: lines.map((l) => l.map((x) => toBody(x, pose))) };
  });
}

/** A belt's two spans (rung AN.10; Chrono's pulley): the lines tangent to
 *  the pulleys of radius `ra` about `centreA` and `rb` about `centreB` in
 *  the plane normal to `normal` (the world, m).  With d the centres'
 *  distance, e the unit from a's to b's and f = n x e: an open belt's
 *  tangent points are centre + r m for m = cos(phi) e +/- sin(phi) f,
 *  cos(phi) = (r_a - r_b) / d; a crossed belt's (`crossed`, the turn
 *  reversed) a's at centreA + r_a m and b's at centreB - r_b m, cos(phi) =
 *  (r_a + r_b) / d.  Empty where the centres are one or the pulleys
 *  overlap past a tangent. */
export function beltSpans(centreA: V3, centreB: V3, normal: V3, ra: number, rb: number, crossed: boolean): [V3, V3][] {
  const v = sub(centreB, centreA);
  const d = len(v);
  const n = unit(normal);
  if (!(d > 0) || !n) return [];
  const e = mul(v, 1 / d);
  const f = cross(n, e);
  const cosP = crossed ? (ra + rb) / d : (ra - rb) / d;
  if (!(Math.abs(cosP) <= 1)) return [];
  const sinP = Math.sqrt(1 - cosP * cosP);
  return [1, -1].map((sg) => {
    const m = add(mul(e, cosP), mul(f, sg * sinP));
    return [add(centreA, mul(m, ra)), crossed ? sub(centreB, mul(m, rb)) : add(centreB, mul(m, rb))] as [V3, V3];
  });
}

/** Whether a belt is crossed at `pose`: its ratio reverses the turn about
 *  the pulleys' axes as they lie (the ratio's sign times the axes' dot
 *  product below 0); an open belt where the ratio is not known. */
export function beltCrossed(c: CouplingInfo, pose: (i: number) => BodyPose | null): boolean {
  if (c.ratio === null || !c.pitch_a || !c.pitch_b || c.body_a_index === null || c.body_b_index === null) return false;
  const ua = dirAt(c.pitch_a.axis, pose(c.body_a_index));
  const ub = dirAt(c.pitch_b.axis, pose(c.body_b_index));
  return c.ratio * dot(ua, ub) < 0;
}

/** A belt coupling's spans at the poses `pose` (the world, m), `c` placed:
 *  `beltSpans` from its pulleys' centres there, about a's axis; empty where
 *  a side has no pose, pitch or radius. */
export function beltAt(c: CouplingInfo, radii: { a: PitchRadius | null; b: PitchRadius | null }, pose: (i: number) => BodyPose | null, crossed: boolean): [V3, V3][] {
  if (!c.pitch_a || !c.pitch_b || !radii.a || !radii.b || c.body_a_index === null || c.body_b_index === null) return [];
  const pa = pose(c.body_a_index);
  const pb = pose(c.body_b_index);
  if (!pa || !pb) return [];
  return beltSpans(endAt(c.pitch_a.point, pa), endAt(c.pitch_b.point, pb), dirAt(c.pitch_a.axis, pa), radii.a.radius, radii.b.radius, crossed);
}

/** A side's polylines in the world at its body's pose. */
export function sideAt(side: CouplingSide, pose: BodyPose | null): V3[][] {
  return side.lines.map((l) => l.map((p) => endAt(p, pose)));
}

/** Where the teeth mesh at a pose (the world, m): for two hinges, on the
 *  line between the circles' centres, `r_a` from a's (where the circles
 *  touch on an external mesh); for a rack, its pinion's centre's foot on
 *  the rack's line; for two slides, midway between their points.  Null
 *  where a side has no pose or pitch.  The coupling_band event's dot is
 *  drawn here, and the popup's anchor. */
export function meshPoint(c: CouplingInfo, radii: { a: PitchRadius | null; b: PitchRadius | null }, pose: (i: number) => BodyPose | null, kind: DrawnKind | null = null): V3 | null {
  if (c.body_a_index === null || c.body_b_index === null || !c.pitch_a || !c.pitch_b) return null;
  // rung AN.10: a bevel pair's on the generator its cones share; a worm's on its wheel's
  // circle toward the worm's axis
  if (kind === "bevel") {
    const g = bevelCones(c, radii, pose);
    if (g) return g.mesh;
  }
  if (kind === "worm" && radii.b) {
    const W = endAt(c.pitch_a.point, pose(c.body_a_index));
    const C = endAt(c.pitch_b.point, pose(c.body_b_index));
    const u = unit(sub(W, C));
    return u ? add(C, mul(u, radii.b.radius)) : C;
  }
  const pa = pose(c.body_a_index);
  const pb = pose(c.body_b_index);
  const A = endAt(c.pitch_a.point, pa);
  const B = endAt(c.pitch_b.point, pb);
  if (c.joint_a === "hinge" && c.joint_b === "hinge" && radii.a) {
    const u = unit(sub(B, A));
    return u ? add(A, mul(u, radii.a.radius)) : A;
  }
  const foot = (centre: V3, linePoint: V3, axis: V3): V3 => {
    const a = unit(axis) ?? axis;
    return add(linePoint, mul(a, dot(sub(centre, linePoint), a)));
  };
  if (c.joint_a === "hinge" && c.joint_b === "slide") return foot(A, B, dirAt(c.pitch_b.axis, pb));
  if (c.joint_a === "slide" && c.joint_b === "hinge") return foot(B, A, dirAt(c.pitch_a.axis, pa));
  return mul(add(A, B), 0.5);
}

// ---- the words ---------------------------------------------------------------------------

/** A coupling's state in its band at a frame (the run's `coupling_force`
 *  and `coupling_d`): with no backlash, meshed; with one, "in the band"
 *  where the row is open (its multiplier exactly 0: the solver writes
 *  0.0 there, rung U.4, so no tolerance is needed), else at the edge the
 *  sign of d names.  Null where the frame's numbers are not known. */
export type BandState = "meshed" | "in the band" | "at the upper edge" | "at the lower edge";

export function bandState(backlash: number, force: number | null, d: number | null): BandState | null {
  if (!(backlash > 0)) return "meshed";
  if (force === null || !Number.isFinite(force) || d === null || !Number.isFinite(d)) return null;
  if (force === 0) return "in the band";
  return d >= 0 ? "at the upper edge" : "at the lower edge";
}

/** A band state in words for the tooltip and the read-out. */
export function bandWords(s: BandState | null, backlash: number, fmtD: (v: number) => string): string {
  if (s === null) return `backlash ${fmtD(backlash)}`;
  if (s === "meshed") return "meshed, no backlash";
  if (s === "in the band") return `in its backlash of ${fmtD(backlash)}: the teeth apart, nothing carried`;
  return `${s} of its backlash of ${fmtD(backlash)}: the teeth touching`;
}

/** The ratio in words: a number for two hinges or two slides (q_b per
 *  q_a), with its unit for a rack (the settings' length a radian written
 *  pinion first, radians a length written slide first); "from the pitch
 *  radii" where only the model could say (`ratio` null). */
export function ratioWords(c: Pick<CouplingInfo, "ratio" | "joint_a" | "joint_b">, fmtLength: (m: number) => string): string {
  if (c.ratio === null) return "ratio from the pitch radii";
  const r = Number(c.ratio.toPrecision(4));
  if (c.joint_a === "hinge" && c.joint_b === "slide") return `ratio ${fmtLength(c.ratio)} a radian`;
  if (c.joint_a === "slide" && c.joint_b === "hinge") return `ratio ${r} rad a metre`;
  return `ratio ${r}`;
}

/** What the coupling carries in words: a torque on a hinge `body_b`, a
 *  force on a slide (PROTOCOL.md: the multiplier lam, on body_b). */
export function carriedWords(c: Pick<CouplingInfo, "joint_b">, force: number, fmtForce: (n: number) => string, fmtTorque: (n: number) => string): string {
  return c.joint_b === "slide" ? `force ${fmtForce(force)}` : `torque ${fmtTorque(force)}`;
}

/** Where the drawn radii came from, in words ("the scene's pitch radii",
 *  "pitch radii from the centre distance and the ratio: the scene gives
 *  none", ...). */
export function radiiWords(radii: { a: PitchRadius | null; b: PitchRadius | null }, fmtLength: (m: number) => string): string | null {
  const rs = [radii.a, radii.b].filter((r): r is PitchRadius => r !== null);
  if (!rs.length) return null;
  const sizes = rs.map((r) => fmtLength(r.radius)).join(" and ");
  const from = new Set(rs.map((r) => r.from));
  const one = rs.length === 1;
  const what = one ? "pitch radius" : "pitch radii";
  if (from.size === 1 && from.has("scene")) return `${what} ${sizes}, the scene's`;
  if (from.has("viewer")) return `${what} drawn ${sizes}, the viewer's size: the scene gives none`;
  if (from.has("centres")) return `${what} drawn ${sizes}, from the centre distance and the ratio: the scene gives none`;
  return `${what} ${sizes}, from the ratio`;
}

/** How the scene says the coupling is drawn, in words (rung AH.5): its
 *  face width, each side's teeth (with "not drawn on crossed axes" where
 *  they are not), its colour (not `colour`: the tooltip, whose last line
 *  says the colour and whose); null where the scene gives none of them, so
 *  a coupling without display fields reads as it did.  Its pitch radii are
 *  `radiiWords`'. */
export function drawnWords(c: CouplingInfo, fmtLength: (m: number) => string, crossed = false, colour = true): string | null {
  const d = c.display;
  if (!d) return null;
  const parts: string[] = [];
  if (d.teeth_a !== null || d.teeth_b !== null) {
    const t = (n: number | null, body: string): string => `${n === null ? "not given" : n} on ${body}`;
    parts.push(`teeth ${t(d.teeth_a, c.body_a)} and ${t(d.teeth_b, c.body_b)}${crossed ? " (not drawn: its axes cross)" : ""}`);
  }
  if (d.face_width !== null) parts.push(`face width ${fmtLength(d.face_width)}`);
  if (colour && d.color !== null) parts.push(`colour ${d.color}`);
  return parts.length ? `drawn as gears, the scene's: ${parts.join(", ")}` : null;
}

/** Each kind in words, as the read-out names what a coupling is drawn as. */
export const KIND_WORDS: Readonly<Record<DrawnKind, string>> = {
  gear: "a gear pair",
  rack: "a rack and its pinion",
  worm: "a worm and its wheel",
  bevel: "a bevel pair",
  belt: "a belt over two pulleys",
  circles: "two pitch circles",
  lines: "two pitch lines",
};

/** The scene's fields each kind's drawing reads (rung AN.10): what
 *  `docs/viewer.md`'s "What the scene controls" lists as its sizes, one row
 *  a kind (symbols.ts).  `kind` and `draw` change every row. */
export const COUPLING_KIND_SIZES: Readonly<Record<CouplingKindWord, readonly string[]>> = {
  gear: ["pitch_radius_a", "pitch_radius_b", "face_width", "teeth_a", "teeth_b", "z", "point"],
  rack: ["pitch_radius_a", "pitch_radius_b", "face_width", "teeth_a", "teeth_b", "length", "z", "point"],
  worm: ["pitch_radius_a", "pitch_radius_b", "length", "z", "point"],
  bevel: ["pitch_radius_a", "pitch_radius_b", "z", "point"],
  belt: ["pitch_radius_a", "pitch_radius_b", "face_width", "z", "point"],
};

/** The sizes coupling `c` is drawn at (rung AN.10), each the scene's or the
 *  rule's (readout.ts): its kind (`kd`, `drawnKind`), its gears' plane (`z`
 *  along its first hinge's axis, a `point` in body_a's frame, or the rule's:
 *  the plane through body_b's origin, a worm's at its axes' closest
 *  approach), and a rack's line or a worm's length.  `radii` its drawn
 *  radii (a rack's pinion and a worm's wheel size the rule's lengths). */
export function couplingSizes(c: CouplingInfo, kd: KindDrawn, radii: { a: PitchRadius | null; b: PitchRadius | null } | null, fmtLength: (m: number) => string): DrawnSize[] {
  const misfit = kd.given !== null && kd.from === "rule" ? ` (its kind "${kd.given}" does not fit its joints' axes)` : "";
  const out: DrawnSize[] = [{ what: "as", value: `${KIND_WORDS[kd.kind]}${misfit}`, from: kd.from }];
  const hingeA = c.joint_a === "hinge";
  if (hingeA || c.joint_b === "hinge") {
    const z = c.sizes?.z ?? null;
    const p = c.sizes?.point ?? null;
    const first = hingeA ? c.body_a : c.body_b;
    if (z !== null) out.push({ what: "plane", value: `${fmtLength(z)} along ${first}'s axis`, from: "scene" });
    else if (p !== null) out.push({ what: "plane", value: `through (${p.map((x) => fmtLength(x)).join(", ")}) in ${c.body_a}'s frame`, from: "scene" });
    else out.push({ what: "plane", value: kd.kind === "worm" ? "where its axes pass closest" : `through ${c.body_b}'s origin`, from: "rule" });
  }
  const given = c.sizes?.length ?? null;
  if (kd.kind === "rack") {
    const pinion = (c.joint_a === "hinge" ? radii?.a : radii?.b)?.radius ?? null;
    if (pinion !== null || given !== null) out.push({ what: "rack line", value: fmtLength(rackLength(c, pinion ?? 0)), from: given === null ? "rule" : "scene" });
  }
  if (kd.kind === "worm" && radii?.b) out.push({ what: "worm", value: `${fmtLength(wormLength(c, radii.b.radius))} long`, from: given === null ? "rule" : "scene" });
  return out;
}

/** `couplingSizes` as the read-out's one line (readout.ts sizeWords). */
export function couplingSizesLine(c: CouplingInfo, kd: KindDrawn, radii: { a: PitchRadius | null; b: PitchRadius | null } | null, fmtLength: (m: number) => string): string | null {
  return sizeWords(couplingSizes(c, kd, radii, fmtLength));
}

/** The tooltip of a coupling under the pointer: its bodies, its ratio and
 *  efficiency, what it carries at the frame shown and its band state;
 *  without the run's numbers (a scene alone, or not loaded), its ratio,
 *  efficiency and backlash. */
export function couplingTip(
  c: CouplingInfo,
  at: { force: number | null; d: number | null } | null,
  fmt: { length: (m: number) => string; force: (n: number) => string; torque: (n: number) => string; d: (v: number) => string },
  radii: { a: PitchRadius | null; b: PitchRadius | null } | null = null,
  crossed = false,
  sizes: string | null = null,
): { name: string; lines: string[] } {
  const lines = [`coupling, ${c.body_a} to ${c.body_b}, ${ratioWords(c, fmt.length)}, efficiency ${effWords(c.efficiency)}`];
  const force = at?.force ?? null;
  if (force !== null && Number.isFinite(force)) lines.push(`${carriedWords(c, force, fmt.force, fmt.torque)} on ${c.body_b}`);
  lines.push(bandWords(bandState(c.backlash, force, at?.d ?? null), c.backlash, fmt.d));
  const r = radii ? radiiWords(radii, fmt.length) : null;
  if (r) lines.push(r);
  // rung AN.10: its kind, place and length, each the scene's or the rule's (before its gear
  // words, which main.ts's colour line follows)
  if (sizes) lines.push(sizes);
  const drawn = drawnWords(c, fmt.length, crossed, false);
  if (drawn) lines.push(drawn);
  return { name: c.name, lines };
}

/** An efficiency as a percentage, to 3 significant figures. */
export function effWords(eta: number): string {
  return `${Number((eta * 100).toPrecision(3))} %`;
}

/** A coupling's d (and its backlash) in its driven body's coordinate's
 *  unit: a length on a slide, in the settings' unit (`fmtLength`), and on a
 *  hinge degrees to three significant figures (rung U.8: U.7's verifier's
 *  minor note 4 moved it here from main.ts, which only wires). */
export function fmtCouplingD(c: CouplingInfo, fmtLength: (m: number) => string): (v: number) => string {
  return (v) => (c.joint_b === "slide" ? fmtLength(v) : `${Number(((v * 180) / Math.PI).toPrecision(3))} deg`);
}

/** A coupling's row in the column: its ratio beside its name, and its
 *  bodies and joints, efficiency and backlash in its title. */
export function couplingWords(c: CouplingInfo, fmtLength: (m: number) => string, fmtD: (v: number) => string): { detail: string; title: string } {
  const joint = (j: CouplingJoint): string => j ?? "no joint";
  const parts = [`coupling from ${c.body_a} (${joint(c.joint_a)}) to ${c.body_b} (${joint(c.joint_b)})`, ratioWords(c, fmtLength), `efficiency ${effWords(c.efficiency)}`, c.backlash > 0 ? `backlash ${fmtD(c.backlash)}` : "no backlash"];
  // rung AH.5: how the scene draws it, where it says
  const drawn = drawnWords(c, fmtLength);
  if (drawn) parts.push(drawn);
  return { detail: ratioWords(c, fmtLength), title: `${c.name}: ${parts.join(", ")}` };
}

/** One frame's couplings, in their names' order (tendon.npz
 *  `meta.couplings`): each one's force or torque (N or N m), its d (rad
 *  or m) and its loss since t = 0 (J); NaN where the server sent null. */
export interface FrameCouplings {
  force: number[];
  d: number[];
  loss: number[];
}

/** `/api/turns?couplings=1`'s `couplings` (rung U.6, PROTOCOL.md "The
 *  couplings' series"), a frame at a time as the runners' are: null when
 *  the answer has no `couplings` list; a value that is not a number, or a
 *  column shorter than the answer's `count`, is NaN. */
export function decodeCouplings(j: unknown): { names: string[]; frames: FrameCouplings[] } | null {
  const o = j as { count?: unknown; couplings?: unknown } | null;
  if (!o || !Array.isArray(o.couplings) || typeof o.count !== "number") return null;
  const list = o.couplings as { name?: unknown; force?: unknown; d?: unknown; loss?: unknown }[];
  const num = (v: unknown): number => (typeof v === "number" ? v : NaN);
  const col = (v: unknown, f: number): number => (Array.isArray(v) ? num(v[f]) : NaN);
  const frames: FrameCouplings[] = [];
  for (let f = 0; f < o.count; f++) frames.push({ force: list.map((s) => col(s?.force, f)), d: list.map((s) => col(s?.d, f)), loss: list.map((s) => col(s?.loss, f)) });
  return { names: list.map((s) => (typeof s?.name === "string" ? s.name : "")), frames };
}

/** A coupling's read-out at a frame (rung U.7, the spring's peer: selected,
 *  it is read out on the card as a spring is, and compared with the pinned
 *  frame, compare.ts): what it carries (`force`, N or N m on body_b), its
 *  `d` and band state, its loss since t = 0 (J), its ratio and efficiency;
 *  each null where not read (a scene alone, a frame not loaded). */
export function couplingReadout(
  c: CouplingInfo,
  o: { scene: boolean; force: number | null; d: number | null; loss: number | null },
  fmt: { length: (m: number) => string; force: (n: number) => string; torque: (n: number) => string; d: (v: number) => string },
  radii: { a: PitchRadius | null; b: PitchRadius | null } | null = null,
  crossed = false,
  sizes: string | null = null,
): ElementReadout {
  const known = (v: number | null): number | null => (v !== null && Number.isFinite(v) ? v : null);
  const force = known(o.force);
  const d = known(o.d);
  const loss = known(o.loss);
  const what = c.joint_b === "slide" ? "force" : "torque";
  const fmtF = c.joint_b === "slide" ? fmt.force : fmt.torque;
  const none = o.scene ? "none in a scene alone (open its run to see it)" : "- (not loaded yet)";
  const fmtJ = (v: number): string => `${Number(v.toPrecision(4))} J`;
  const lines = [
    `${what} on ${c.body_b}: ${force === null ? none : fmtF(force)}`,
    `${bandWords(bandState(c.backlash, force, d), c.backlash, fmt.d)}${d === null || !(c.backlash > 0) ? "" : `, d ${fmt.d(d)}`}`,
    `loss since t = 0: ${loss === null ? (o.scene ? "none in a scene alone" : "-") : fmtJ(loss)}`,
    `${ratioWords(c, fmt.length)}, efficiency ${effWords(c.efficiency)}`,
  ];
  // rung AH.5: its display fields named, where the scene gives them
  const r = radii ? radiiWords(radii, fmt.length) : null;
  if (r && radii && [radii.a, radii.b].some((x) => x?.from === "scene") && c.display && (c.display.radius_a !== null || c.display.radius_b !== null)) lines.push(r);
  const drawn = drawnWords(c, fmt.length, crossed);
  if (drawn) lines.push(drawn);
  // rung AN.10: its kind, place and length, each the scene's or the rule's
  if (sizes) lines.push(sizes);
  const values: ElementValue[] = [
    { label: what, value: force, fmt: fmtF },
    { label: "d", value: d, fmt: fmt.d },
    { label: "loss", value: loss, fmt: fmtJ },
  ];
  return { title: `${c.name} (coupling)`, lines, values };
}
