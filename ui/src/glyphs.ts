// What to draw for a body that has no mesh (rung N.4): its cords' wraps
// and drums from the nodes' own geometry, its cords' ends and holes, and
// a marker for a moving body - each sized to the mechanism it belongs to.
//
// Why.  A scene need not name meshes: Involve's shipped examples do not
// (they are its smoke tests' scenes, kept to kilobytes), and a stranger's
// first scene will not either.  The viewer used to draw such a body as a
// sphere 1 % of the whole scene's size at the body's origin, so a drum was
// a dot with a line leaving it, a capstan's post a dot with the cord
// making a pointed roof over nothing, and a fixed body whose cord ends sat
// far from its origin a dot in the wrong place.  The scene says where each
// wrap and drum is and how big (its point, axis and radius in the body's
// frame; a drum's pitch, anchor and the turns wound at the lay), so that
// is drawn instead, in a style the viewer keeps for geometry that comes
// from the scene and not from a part (viewer.ts: see-through, dashed).
//
// Sizes.  A wrap or drum is drawn at its own radius: the cord's centre
// runs at `radius`, so the surface it lies on is `radius` less half the
// cord.  What has no size in the scene (a mass, a cord's end, a hole) is
// sized to its mechanism, not to the whole scene: a scene of five small
// set-ups spread over two metres (the shipped faults example) is not five
// set-ups the size of the floor.  A mechanism here is the bodies a cord
// joins (joined through any shared cord, transitively); its scale is the
// diagonal of the box round its cords' nodes and its moving bodies at the
// lay.  A body no cord touches is sized to the whole scene, as before.
//
// The scene's own sizes (rung AH.5, 1.23.0: item 3 of goal-v1.23.0, the
// turning parts).  A `wrap` node may give its sheave's `width` along its
// axis and a `drum` node its barrel's `length`, each with a `color` (its
// display fields, `/api/nodes?display=1`).  Where given, the sheave is
// drawn that wide (centred on its node's point, as the rule's is) and the
// barrel that long, centred on the winding's span at the lay as the rule's
// is, and not widened in a run: it is the scene's part, and a take-off
// past it is drawn leaving it (extendDrum); each in its `color`, else its
// body's.  Where not, the rule's sizes below, as before (turningcases.ts,
// the record).  As before, only a body with no mesh is drawn by its
// glyphs: a meshed body's sheave is its mesh.
//
// Everything here is plain numbers (no three.js), so it is unit tested
// (glyphs.test.ts); viewer.ts turns a plan into objects.

import { decodeDisplay, type CableNodes, type NodeInfo } from "./api";

export type V3 = [number, number, number];
export type Quat = [number, number, number, number]; // x y z w

/** A marker's radius as a fraction of its mechanism's scale: a mass
 *  reads as a body beside its cord, not a speck. */
export const MARKER_FRACTION = 0.04;
/** A cord's end on a mesh-less body: a knot this fraction of the scale,
 *  and never thinner than KNOT_DIAMETERS cord diameters. */
export const KNOT_FRACTION = 0.012;
export const KNOT_DIAMETERS = 1.5;
/** A hole (via) on a mesh-less body: a ring this fraction of the scale
 *  (at least RING_DIAMETERS cord diameters across its centre line). */
export const RING_FRACTION = 0.02;
export const RING_DIAMETERS = 3;
/** A wrap's drawn width along its axis: its radius, and never under
 *  WRAP_DIAMETERS cord diameters (a pulley is about as wide as it is
 *  round; a cord must be seen to sit on it). */
export const WRAP_DIAMETERS = 4;
/** A drum's drawn span: the winding at the lay, padded each side by
 *  DRUM_PAD_DIAMETERS cord diameters (or DRUM_PAD_RADIUS of its radius,
 *  whichever is more), and never shorter than its radius. */
export const DRUM_PAD_DIAMETERS = 2;
export const DRUM_PAD_RADIUS = 0.1;

/** The outline's generators (lines along a wrap's or drum's cylinder),
 *  evenly round it; a drum's first, at its anchor's angle, is drawn solid
 *  so its turning is seen (viewer.ts draws them: `generators`). */
export const GLYPH_GENERATORS = 8;
/** A toothed wrap's generators (rung AB.7, 1.18.0: a timing belt's
 *  pulley, `teeth: true`), every one solid: its teeth as ridges across its
 *  face, as a CAD timing pulley shows them.  A sign that it is toothed,
 *  not its tooth count: the scene gives none (nor a pitch). */
export const TOOTH_GENERATORS = 24;

export type GlyphRole = "wrap" | "drum" | "end" | "via" | "marker";

/** One thing to draw, in its body's frame (the frame the scene writes the
 *  body's mesh and nodes in; the viewer moves it by -com as it does a
 *  mesh).  A cylinder (wrap, drum) runs along `axis` centred on `centre`,
 *  `length` long; a ring (via) lies round `axis`; a sphere (end, marker)
 *  has only a centre and radius. */
export interface Glyph {
  body: number;
  role: GlyphRole;
  /** The cord and node it draws (null for a marker). */
  cable: number | null;
  node: number | null;
  centre: V3;
  /** The node's point (the body's centre of mass for a marker). */
  point: V3;
  axis: V3;
  /** Where a drum's angles start (its anchor's generator is drawn). */
  e1: V3;
  radius: number;
  length: number;
  /** A drum: the anchor's angle from e1 (rad), and the span along the
   *  axis from the node's point (m) - extendDrum widens it. */
  anchor?: number;
  span?: [number, number];
  /** A toothed wrap (rung AB.7: the node's `teeth: true`); absent on any
   *  other glyph. */
  teeth?: true;
  /** A sheave's or drum's colour as the scene gives it (rung AH.5, its
   *  `color`, "#rrggbb"); absent: its body's. */
  colour?: string;
  /** A drum whose barrel's length the scene gives (rung AH.5, its
   *  `length`): drawn at it, never widened; absent: the rule's. */
  barrel?: number;
  /** A sheave whose width the scene gives (rung AH.5, its `width`);
   *  absent: the rule's. */
  width?: number;
}

/** The summary's body, as far as the plan needs it. */
export interface GlyphBody {
  kind: string;
  hasMesh: boolean;
  position: V3;
  quaternion: Quat;
  com: V3 | null;
}

export interface GlyphPlan {
  glyphs: Glyph[];
  /** Each body's marker radius (m): what a mesh that fails to load is
   *  drawn as, too. */
  markerRadius: number[];
  /** Each body's mechanism scale (m). */
  scale: number[];
}

// ---- small vector helpers ----------------------------------------------------

const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const mul = (a: V3, s: number): V3 => [a[0] * s, a[1] * s, a[2] * s];
const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const len = (a: V3): number => Math.sqrt(dot(a, a));

/** q (x y z w) applied to v. */
export function rotate(q: Quat, v: V3): V3 {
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

/** q's inverse (a unit quaternion's conjugate) applied to v. */
export function unrotate(q: Quat, v: V3): V3 {
  return rotate([-q[0], -q[1], -q[2], q[3]], v);
}

function unit(v: V3 | null | undefined): V3 | null {
  if (!v) return null;
  const n = len(v);
  return n > 0 && isFinite(n) ? mul(v, 1 / n) : null;
}

/** Any unit vector square to a (the solver's own perpendicular, pose.rs
 *  `perp`, so a drum without a `ref` starts its angles where the solver
 *  does). */
export function perp(a: V3): V3 {
  const t: V3 = Math.abs(a[0]) < 0.9 ? [1, 0, 0] : [0, 1, 0];
  return unit(sub(t, mul(a, dot(t, a)))) ?? [1, 0, 0];
}

/** A body-frame point in the world at the scene's pose. */
function world(b: GlyphBody, p: V3): V3 {
  return add(b.position, rotate(b.quaternion, p));
}

function diagonal(pts: V3[]): number {
  if (!pts.length) return 0;
  const lo: V3 = [Infinity, Infinity, Infinity];
  const hi: V3 = [-Infinity, -Infinity, -Infinity];
  for (const p of pts)
    for (let k = 0; k < 3; k++) {
      lo[k] = Math.min(lo[k]!, p[k]!);
      hi[k] = Math.max(hi[k]!, p[k]!);
    }
  return len(sub(hi, lo));
}

const moves = (b: GlyphBody): boolean => b.kind !== "fixed";

/** The drum's winding at the lay along its axis from the node's point
 *  (m): from the anchor's place `z` to the take-off's, `z + pitch / 2 pi
 *  x psi` (psi the take-off's angle from the anchor; the scene's `wound`
 *  when the server gave none). */
export function drumSpan(n: NodeInfo): [number, number] {
  const z = n.z ?? 0;
  const psi = n.psi ?? n.wound ?? 0;
  const z1 = z + ((n.pitch ?? 0) / (2 * Math.PI)) * psi;
  return [Math.min(z, z1), Math.max(z, z1)];
}

/** The plan for a run's or a scene's bodies and cords (module header). */
/** `curvedDrawn` (rung AN.8, symbols.ts): whether cord `ci`'s node `k`, a
 *  wrap or a drum on a body with a mesh or a shape (`onPart`) or without,
 *  is drawn as its sheave or barrel: the scene's `draw`, the default and
 *  the View's switch.  Left out, the rule before it: drawn on a body
 *  without either, never on one with. */
export function planGlyphs(bodies: GlyphBody[], cables: CableNodes[], curvedDrawn?: (ci: number, k: number, onPart: boolean) => boolean): GlyphPlan {
  const nb = bodies.length;
  // the mechanisms: bodies joined by a cord, transitively (union-find)
  const parent = bodies.map((_, i) => i);
  const find = (i: number): number => {
    while (parent[i] !== i) {
      parent[i] = parent[parent[i]!]!;
      i = parent[i]!;
    }
    return i;
  };
  const valid = (n: NodeInfo): boolean => n.body_index !== null && n.body_index >= 0 && n.body_index < nb;
  for (const c of cables) {
    const on = c.nodes.filter(valid).map((n) => n.body_index!);
    for (let k = 1; k < on.length; k++) parent[find(on[k]!)] = find(on[0]!);
  }
  // each mechanism's points at the lay: its cords' nodes, its moving bodies
  const pts = new Map<number, V3[]>();
  const all: V3[] = [];
  const put = (i: number, p: V3): void => {
    if (!p.every(isFinite)) return;
    const r = find(i);
    if (!pts.has(r)) pts.set(r, []);
    pts.get(r)!.push(p);
    all.push(p);
  };
  for (const c of cables) for (const n of c.nodes) if (valid(n)) put(n.body_index!, world(bodies[n.body_index!]!, n.point));
  bodies.forEach((b, i) => {
    if (moves(b) || !cables.some((c) => c.nodes.some((n) => n.body_index === i))) put(i, b.position);
  });
  const whole = diagonal(all) || 1;
  const scale = bodies.map((_, i) => diagonal(pts.get(find(i)) ?? []) || whole);
  const markerRadius = scale.map((s) => MARKER_FRACTION * s);

  const glyphs: Glyph[] = [];
  const curved = new Set<number>(); // bodies drawn by a wrap or drum
  cables.forEach((c, ci) => {
    const d = c.diameter > 0 ? c.diameter : 0;
    c.nodes.forEach((n, k) => {
      if (!valid(n)) return;
      const bi = n.body_index!;
      const b = bodies[bi]!;
      if (curvedDrawn && (n.type === "wrap" || n.type === "drum")) {
        // rung AN.8: a sheave or a barrel as its symbol says
        if (!curvedDrawn(ci, k, b.hasMesh)) return;
      } else if (b.hasMesh) return; // the part itself shows it
      // a runner (rung K.8, 1.10.0) is not fixed to its body: the solve
      // moves it along its guide, and its sleeve draws it there a frame at
      // a time (runner.ts, a collar).  A knot at its laid point would stay
      // where the scene laid it while the sleeve's section moved away.
      if (n.type === "runner") return;
      const s = scale[bi]!;
      const axis = unit(n.axis) ?? unit(n.normal) ?? [0, 0, 1];
      const e1 = unit(n.e1) ?? perp(axis);
      if (n.type === "wrap" || n.type === "drum") {
        const r = n.radius ?? 0;
        if (!(r > 0)) return;
        // the surface the cord's centre line runs on, less half the cord
        const rs = r - d / 2 > 0 ? r - d / 2 : r;
        curved.add(bi);
        if (n.type === "wrap") {
          // rung AH.5: the scene's width and colour where it gives them
          const look = decodeDisplay("wrap", n);
          const g: Glyph = { body: bi, role: "wrap", cable: ci, node: k, centre: n.point, point: n.point, axis, e1, radius: rs, length: look.width ?? Math.max(r, WRAP_DIAMETERS * d) };
          if (look.width !== null) g.width = look.width;
          if (look.color !== null) g.colour = look.color;
          // a timing belt's pulley drawn toothed (rung AB.7)
          if (n.teeth === true) g.teeth = true;
          glyphs.push(g);
        } else {
          const look = decodeDisplay("drum", n);
          const [lo, hi] = drumSpan(n);
          const g: Glyph = { body: bi, role: "drum", cable: ci, node: k, centre: n.point, point: n.point, axis, e1, radius: rs, length: 0, anchor: n.anchor ?? 0, span: [lo, hi] };
          if (look.length !== null) g.barrel = look.length;
          if (look.color !== null) g.colour = look.color;
          glyphs.push(fitDrum(g, d));
        }
        return;
      }
      if (n.type === "via") {
        const rr = Math.max(RING_FRACTION * s, RING_DIAMETERS * d);
        glyphs.push({ body: bi, role: "via", cable: ci, node: k, centre: n.point, point: n.point, axis: unit(n.normal) ?? axis, e1, radius: rr, length: Math.max(rr * 0.3, d) });
        return;
      }
      // an end: a knot, unless the body's own marker already sits there
      const com: V3 = b.com ?? [0, 0, 0];
      if (moves(b) && len(sub(n.point, com)) <= markerRadius[bi]!) return;
      glyphs.push({ body: bi, role: "end", cable: ci, node: k, centre: n.point, point: n.point, axis, e1, radius: Math.max(KNOT_FRACTION * s, KNOT_DIAMETERS * d), length: 0 });
    });
  });
  // markers: a moving body's centre of mass; a fixed body that no cord
  // touches (where its origin is all the scene says of it).  A fixed
  // body with nodes is drawn by them; a body drawn as a wrap or drum is
  // that wrap or drum.
  bodies.forEach((b, i) => {
    if (b.hasMesh || curved.has(i)) return;
    const touched = cables.some((c) => c.nodes.some((n) => n.body_index === i));
    if (!moves(b) && touched) return;
    glyphs.push({ body: i, role: "marker", cable: null, node: null, centre: b.com ?? [0, 0, 0], point: b.com ?? [0, 0, 0], axis: [0, 0, 1], e1: [1, 0, 0], radius: markerRadius[i]!, length: 0 });
  });
  return { glyphs, markerRadius, scale };
}

/** A wrap's or drum's generators: each one's angle from e1 (rad) and
 *  whether it is drawn solid (else dashed).  A drum's first, at its
 *  anchor, solid; a toothed wrap's TOOTH_GENERATORS, all solid (rung
 *  AB.7); every other GLYPH_GENERATORS dashed. */
export function generators(g: Pick<Glyph, "role" | "anchor" | "teeth">): { angle: number; solid: boolean }[] {
  const toothed = g.role === "wrap" && g.teeth === true;
  const n = toothed ? TOOTH_GENERATORS : GLYPH_GENERATORS;
  const a0 = g.anchor ?? 0;
  return Array.from({ length: n }, (_, k) => ({ angle: a0 + (2 * Math.PI * k) / n, solid: toothed || (k === 0 && g.role === "drum") }));
}

/** A drum's cylinder over its span, padded (module constants), its centre
 *  on the axis at the span's middle, measured from the node's point; a
 *  barrel the scene gives (rung AH.5, `barrel`) at its own length about
 *  that middle. */
export function fitDrum(g: Glyph, diameter: number): Glyph {
  const [lo, hi] = g.span ?? [0, 0];
  if (g.barrel !== undefined) return { ...g, centre: add(g.point, mul(g.axis, (lo + hi) / 2)), length: g.barrel };
  const pad = Math.max(DRUM_PAD_DIAMETERS * diameter, DRUM_PAD_RADIUS * g.radius);
  let a = lo - pad;
  let b = hi + pad;
  if (b - a < g.radius) {
    const m = (a + b) / 2;
    a = m - g.radius / 2;
    b = m + g.radius / 2;
  }
  return { ...g, centre: add(g.point, mul(g.axis, (a + b) / 2)), length: b - a };
}

/** A drum widened to hold a take-off seen at `axial` (m along its axis
 *  from the node's point): a run that winds on more than the lay held
 *  must not leave the drawn drum.  The glyph itself when the take-off is
 *  inside the span already, or when the scene gives its barrel (rung
 *  AH.5). */
export function extendDrum(g: Glyph, axial: number, diameter: number): Glyph {
  const [lo, hi] = g.span ?? [0, 0];
  // rung AH.5: the scene's barrel is a part, as long as it says
  if (g.barrel !== undefined) return g;
  if (!isFinite(axial) || (axial >= lo && axial <= hi)) return g;
  return fitDrum({ ...g, span: [Math.min(lo, axial), Math.max(hi, axial)] }, diameter);
}

/** A world point in a body's frame, given the body's pose in a frame of a
 *  run (X its centre of mass, Q its orientation) and its com in the body
 *  frame: v = R(Q)^T (p - X) + com (PROTOCOL.md: a body-frame vertex v is
 *  at X + R(Q) (v - com)). */
export function toBody(p: V3, X: V3, Q: Quat, com: V3 | null): V3 {
  return add(unrotate(Q, sub(p, X)), com ?? [0, 0, 0]);
}

/** A point's place along a node's axis from the node's point (m). */
export function axialOf(p: V3, point: V3, axis: V3): number {
  return dot(sub(p, point), axis);
}

/** What the scene says of body `body`'s sheaves and drums, in words (rung
 *  AH.5: its hover and read-out name its display fields): a line each
 *  for a glyph whose width, length or colour the scene gives, "sheave of
 *  hoist: width 8 mm, colour #2e8b57, the scene's"; none for a glyph drawn
 *  by the rule, so a body without the fields reads as it did.  `cables`
 *  names the cords by index. */
export function glyphWords(glyphs: readonly Glyph[], body: number, cables: readonly string[], fmtLength: (m: number) => string): string[] {
  const out: string[] = [];
  for (const g of glyphs) {
    if (g.body !== body || (g.role !== "wrap" && g.role !== "drum")) continue;
    const parts: string[] = [];
    if (g.role === "wrap" && g.width !== undefined) parts.push(`width ${fmtLength(g.width)}`);
    if (g.role === "drum" && g.barrel !== undefined) parts.push(`length ${fmtLength(g.barrel)}`);
    if (g.colour !== undefined) parts.push(`colour ${g.colour}`);
    if (!parts.length) continue;
    const cord = g.cable !== null ? (cables[g.cable] ?? null) : null;
    out.push(`${g.role === "wrap" ? "sheave" : "drum's barrel"}${cord ? ` of ${cord}` : ""}: ${parts.join(", ")}, the scene's`);
  }
  return out;
}
