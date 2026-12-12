// A cord's twisted segment as the viewer draws it (rung J.6, 1.9.0).
//
// What.  A twisted segment (`/api/nodes?twists=1`, PROTOCOL.md; the model's
// "Twisted segments" in docs/model.md) is a cord's segment whose length is
// the helix between its two nodes, P = sqrt(S^2 + (r theta)^2): S the reach
// between the nodes' tie points along the twist's axis, r the twist's
// radius, theta the twist angle (2 pi `turns` at the lay, then the run's
// `/api/turns?twists=1`).  The fabric it models (a stretch-fabric sleeve, a
// twisted string pair) lies on a cylinder: the twist's `point`, `axis` and
// `radius` in the first node's body's frame.  The viewer draws it as that:
//
// - **the tube**, rings of the twist's radius round its axis between the
//   two tie points' places along it, open at the first node (the ring the
//   fabric is bonded round) and closed by a flat disc at the far end (the
//   sleeve's closed end over the tip);
// - **its fibres**, FIBRES helices on its wall at the frame's twist: each
//   turns by `-theta + off` about the axis from the first tie point's angle
//   (`off` the tie points' angular offset, wrapped into (-pi, pi]), its
//   axial place linear, exactly as the solver lays the cord's own line
//   (crates/geom/src/twist.rs, `TwistEval::helix`), so fibre 0 is the
//   cord's line: circumferential when stowed (many turns over a short
//   reach), straight when untwisted;
// - **its colour**, by its stretch s = length / rest length, as a cable's
//   is by its tension: the theme's slack colour where the helix is not
//   longer than the rest length (the cord's law: no tension, the fabric
//   never pushes), the theme's load ramp at (s - 1) / (s_top - 1) above
//   it, s_top the scene's `max_stretch` or the viewer's STRETCH_TOP; in a
//   scene alone, or with the View's "colour cables by: scene", its cord's
//   scene colour, the route's grey where it has none (theme.ts
//   cableColour, rung F.9);
// - **its slack as folds**: where the helix is shorter than the rest
//   length by a slack d, the fabric has d more than its path takes.  The
//   folds fill the segment's own span, from its first node's place to
//   its second's (rung K.8, 1.10.0): a row of circumferential folds
//   whose wall is longer than the span by d (`foldPlan`).  A sleeve over
//   runners is a route of such segments, each between the places the
//   solve gives its two nodes (runner.ts), so the slack is drawn where
//   each segment is and the bunch is where the runners put it.  1.9.0
//   gathered every fold at the first node's end by a convention (its
//   owner's ruling 5 on J.6: "where slack fabric gathers" was out of that
//   batch); rung K.8 removed it.  The folds' shape (their count and
//   height) is still a drawing, as a spring's coil is; their span and
//   their slack are the run's.
//
// Everything here is plain numbers (no three.js), so it is unit tested
// (twist.test.ts); viewer.ts uploads the arrays and picks the tube, main.ts
// writes the tooltip from `twistTip`.

import type { NodeInfo } from "./api";
import type { BodyPose } from "./rope";
import { endAt } from "./spring";
import { hexToRgb, type RGB } from "./tension";
import { cableColour, deltaE, lineMarkOn, lit, litFactors, type CableColouring, type ColourUse, type LineMark, type Palette } from "./theme";

export type V3 = [number, number, number];

/** One twisted segment as `/api/nodes?twists=1` gives it (rung J.5,
 *  PROTOCOL.md): its cord, its two nodes' bodies, the surface (`point`,
 *  `axis`, `radius`, the first node's body's frame, as the scene writes
 *  them: the axis not unit, the point null where the scene leaves it out,
 *  the body's origin), the turns laid at the scene's pose, the design
 *  check's `max_stretch`, the rest length at the lay (null where the model
 *  refuses the scene) and its cord's colour. */
export interface TwistInfo {
  name: string;
  cable: string;
  cable_index: number;
  segment: number;
  body: string;
  body_index: number | null;
  body_b: string;
  body_b_index: number | null;
  point: V3 | null;
  axis: V3;
  radius: number;
  turns: number;
  max_stretch: number | null;
  rest_length: number | null;
  color: string | null;
}

/** Fibres drawn round the wall: eight, so that a quarter turn of twist
 *  moves each onto its neighbour's place after two, and the eye reads the
 *  pitch from their slope (a twisted string pair's two strands would read
 *  as a stripe). */
export const FIBRES = 8;
/** Points a turn of a fibre (the solver's own TWIST_PER_TURN, 24, rung
 *  J.3: a chord of a 24th of a turn sags under a hundredth of the radius). */
export const FIBRE_POINTS_PER_TURN = 24;
/** The fewest points a fibre is drawn with, whatever its twist: a straight
 *  fibre still follows the folds' wall. */
export const FIBRE_MIN_POINTS = 48;
/** The most points a fibre is drawn with (a fibre twisted past this many
 *  turns is drawn with its chords longer than a 24th of a turn). */
export const FIBRE_MAX_POINTS = 2400;
/** The tube's vertices round a ring: a sleeve is seen close up, wider
 *  than a cord, so rounder than tube.ts's eight. */
export const SLEEVE_RADIAL = 24;
/** The tube's rings along a reach with no fold (a straight wall needs no
 *  more; folds add FOLD_RINGS a fold). */
export const SLEEVE_RINGS = 2;
/** Rings across one fold: enough that a fold's crest reads round. */
export const FOLD_RINGS = 16;
/** A fold's wavelength along the axis, in twist radii: a ruck of fabric
 *  about as long as the sleeve is wide (half its diameter). */
export const FOLD_WAVELENGTH_RADII = 1;
/** Without the scene's `max_stretch`, the stretch drawn at the top of the
 *  load ramp: a stretch fabric's working range (half again its relaxed
 *  length); the tooltip says it is the viewer's. */
export const STRETCH_TOP = 1.5;

const TAU = 2 * Math.PI;
const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const mul = (a: V3, s: number): V3 => [a[0] * s, a[1] * s, a[2] * s];
const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const len = (a: V3): number => Math.sqrt(dot(a, a));

/** Any unit vector square to a unit vector t (the solver's `perp`: the
 *  same choice as glyphs.ts and spring.ts). */
function perp(t: V3): V3 {
  const o: V3 = Math.abs(t[0]) < 0.9 ? [1, 0, 0] : [0, 1, 0];
  const v = sub(o, mul(t, dot(o, t)));
  const n = len(v);
  return n > 0 ? mul(v, 1 / n) : [0, 0, 1];
}

/** A twisted segment at one frame: its surface in the world, its tie
 *  points' places, the twist and the lengths. */
export interface SleeveFrame {
  /** A point on the axis (the twist's `point` placed by the first node's
   *  body's pose), the unit axis, and the basis round it: e1 toward the
   *  first tie point (or `perp` of the axis for one on the axis). */
  centre: V3;
  u: V3;
  e1: V3;
  e2: V3;
  /** The two tie points' places along the axis from `centre` (m). */
  za: number;
  zb: number;
  /** The reach S = zb - za (m). */
  reach: number;
  radius: number;
  /** The twist angle theta (rad). */
  theta: number;
  /** The fibre's whole turn about u from the first tie point to the
   *  second, `-theta + off` (rad). */
  turn: number;
  /** The helix length now (m): the run's, or the scene's at the lay. */
  length: number;
  /** The rest length (m), or null where the model refused the scene. */
  rest: number | null;
  /** length / rest (null with no rest length). */
  stretch: number | null;
  /** rest - length where that is positive (m), else 0. */
  slack: number;
  /** Whether the tube is closed by a disc at its second tie point: the
   *  cord's last node (the sleeve's closed end over the tip).  A section
   *  at a runner (rung K.8) is open into the next segment's tube. */
  closed: boolean;
}

/** The world places a segment's two tie points are laid at instead of
 *  their nodes' own points (rung K.8: a runner's, at its place along its
 *  guide from the run and its angle chained from the segment before it,
 *  runner.ts `sleeveFrames`); absent: the node's point posed by its
 *  body. */
export interface TiePlaces {
  a?: V3;
  b?: V3;
}

/** The twisted segment `t` at a frame: its cord's two nodes (`nodes`,
 *  `/api/nodes`' cord, in the bodies' frames) placed by their bodies'
 *  poses (`pose`, null: the world or no pose), or at `tie`'s places where
 *  given (a runner's, rung K.8), its twist and helix length from the run's
 *  series at the frame (`angle`, `length`; null for a scene alone: 2 pi
 *  `turns` and the helix that gives).  Null when a body the segment names
 *  has no pose or the cord has no node there. */
export function sleeveAt(t: TwistInfo, nodes: readonly NodeInfo[], pose: (i: number) => BodyPose | null, angle: number | null = null, length: number | null = null, tie: TiePlaces = {}): SleeveFrame | null {
  const na = nodes[t.segment];
  const nb = nodes[t.segment + 1];
  if (!na || !nb) return null;
  const pa = na.body_index === null ? null : pose(na.body_index);
  const pb = nb.body_index === null ? null : pose(nb.body_index);
  if ((na.body_index !== null && !pa) || (nb.body_index !== null && !pb)) return null;
  const xa = tie.a ?? endAt(na.point, pa);
  const xb = tie.b ?? endAt(nb.point, pb);
  const centre = endAt(t.point ?? [0, 0, 0], pa);
  const ax = pa ? sub(endAt(t.axis, pa), endAt([0, 0, 0], pa)) : t.axis;
  const n = len(ax);
  if (!(n > 0) || !isFinite(n)) return null;
  const u = mul(ax, 1 / n);
  const radial = (x: V3): { z: number; r: V3 } => {
    const d = sub(x, centre);
    const z = dot(d, u);
    return { z, r: sub(d, mul(u, z)) };
  };
  const A = radial(xa);
  const B = radial(xb);
  const ra = len(A.r);
  const e1 = ra > 1e-12 * Math.max(t.radius, 1e-9) ? mul(A.r, 1 / ra) : perp(u);
  const e2 = cross(u, e1);
  const theta = angle ?? TAU * t.turns;
  const reach = B.z - A.z;
  const helix = Math.sqrt(reach * reach + (t.radius * theta) ** 2);
  const L = length ?? helix;
  const phiB = Math.atan2(dot(B.r, e2), dot(B.r, e1));
  let off = phiB + theta;
  off -= TAU * Math.round(off / TAU);
  const rest = t.rest_length !== null && isFinite(t.rest_length) && t.rest_length > 0 ? t.rest_length : null;
  return {
    centre, u, e1, e2, za: A.z, zb: B.z, reach, radius: t.radius, theta, turn: -theta + off, length: L, rest,
    stretch: rest === null ? null : L / rest,
    slack: rest !== null && L < rest ? rest - L : 0,
    closed: t.segment + 2 === nodes.length,
  };
}

/** The pitch of the fibres (m a turn): the reach over the turns the fibre
 *  makes, Infinity for an untwisted (straight) one. */
export function pitchOf(f: Pick<SleeveFrame, "reach" | "turn">): number {
  const turns = Math.abs(f.turn) / TAU;
  return Math.abs(f.turn) > STRAIGHT_TURN ? Math.abs(f.reach) / turns : Infinity;
}

/** A fibre turning less than this (rad) end to end is straight: the tie
 *  points' offset `off` is a difference of float64 angles, rounded at
 *  about 1e-15 rad, and a nanoradian over any reach a sleeve has is a
 *  pitch of thousands of kilometres. */
export const STRAIGHT_TURN = 1e-9;

// ---- the folds ---------------------------------------------------------------

/** The slack drawn as folds: `count` folds of `wavelength` (m) along the
 *  axis from the segment's first node's place, each a ridge `amplitude`
 *  (m) high off the tube's wall, together `zone` long: the segment's whole
 *  span (rung K.8); none (count 0) without slack. */
export interface FoldPlan {
  count: number;
  wavelength: number;
  amplitude: number;
  zone: number;
}

export const NO_FOLDS: FoldPlan = { count: 0, wavelength: 0, amplitude: 0, zone: 0 };

/** A fold's wall off the tube at x along it (0 .. wavelength): a ridge
 *  A (1 - cos(2 pi x / lambda)) / 2, its foot on the tube at each end, so
 *  the folds join one another and the plain wall with no step. */
export function foldHeight(x: number, amplitude: number, wavelength: number): number {
  return (amplitude * (1 - Math.cos((TAU * x) / wavelength))) / 2;
}

/** Simpson's intervals over one fold's meridian (an even count). */
const SIMPSON = 256;

/** The meridian of one fold less its wavelength: the fabric a fold takes
 *  beyond the axial length it covers (m), the integral of
 *  sqrt(1 + h'(x)^2) - 1 over a wavelength, h = foldHeight. */
export function foldExtra(amplitude: number, wavelength: number): number {
  if (!(amplitude > 0) || !(wavelength > 0)) return 0;
  const k = (Math.PI * amplitude) / wavelength; // h' = k sin(2 pi x / lambda)
  const g = (x: number): number => Math.sqrt(1 + (k * Math.sin((TAU * x) / wavelength)) ** 2) - 1;
  const dx = wavelength / SIMPSON;
  let s = g(0) + g(wavelength);
  for (let i = 1; i < SIMPSON; i++) s += (i % 2 ? 4 : 2) * g(i * dx);
  return (s * dx) / 3;
}

/** The folds that hold a slack `slack` (m) on a tube of radius `radius`
 *  over its span `reach` (m), filling the span (rung K.8: the segment's
 *  own, between the places the solve gives its two nodes): as many folds
 *  of about FOLD_WAVELENGTH_RADII radii as fit it, at least one, their
 *  wavelength stretched to fill it exactly, and their height solved (by
 *  bisection on `foldExtra`, which rises with it) so that their walls are
 *  longer than the span by the slack.  A span shorter than a fold takes
 *  one fold as long as the span. */
export function foldPlan(slack: number, radius: number, reach: number): FoldPlan {
  const S = Math.abs(reach);
  if (!(slack > 0) || !(radius > 0) || !(S > 0) || !isFinite(slack)) return NO_FOLDS;
  const count = Math.max(1, Math.round(S / (FOLD_WAVELENGTH_RADII * radius)));
  const wavelength = S / count;
  const want = slack / count;
  let lo = 0;
  let hi = radius;
  while (foldExtra(hi, wavelength) < want && hi < 1e6 * radius) hi *= 2;
  for (let i = 0; i < 80; i++) {
    const mid = (lo + hi) / 2;
    if (foldExtra(mid, wavelength) < want) lo = mid;
    else hi = mid;
  }
  return { count, wavelength, amplitude: (lo + hi) / 2, zone: S };
}

/** The wall's radius at a place `z` along the reach from the first node's
 *  end (m): the tube's radius plus the folds' height in their zone. */
export function wallRadius(z: number, radius: number, plan: FoldPlan): number {
  if (plan.count === 0 || z <= 0 || z >= plan.zone) return radius;
  return radius + foldHeight(z % plan.wavelength, plan.amplitude, plan.wavelength);
}

/** The places along the reach (0 .. |S|, from the first node's place) the
 *  tube lays a ring at: its two ends, and FOLD_RINGS across each fold. */
export function ringStations(reach: number, plan: FoldPlan): number[] {
  const S = Math.abs(reach);
  const out: number[] = [0];
  if (plan.count > 0) {
    const n = plan.count * FOLD_RINGS;
    const zone = Math.min(plan.zone, S);
    // the last at the zone's end exactly ((zone n) / n may round off it,
    // and a sliver of plain wall would follow the folds)
    for (let i = 1; i <= n; i++) out.push(i === n ? zone : (zone * i) / n);
  }
  const from = out[out.length - 1]!;
  const plain = Math.max(SLEEVE_RINGS - 1, 1);
  if (S > from) for (let i = 1; i <= plain; i++) out.push(from + ((S - from) * i) / plain);
  return out;
}

// ---- the mesh ----------------------------------------------------------------

/** A sleeve's mesh: positions and normals (3 a vertex), triangles, and
 *  each ring's first vertex, place along the reach and radius (the tests'
 *  read of the rings). */
export interface SleeveMesh {
  position: Float32Array;
  normal: Float32Array;
  index: Uint32Array;
  rings: { start: number; z: number; radius: number }[];
  /** The disc closing the far end: its centre vertex (-1: open, a
   *  section at a runner). */
  capCentre: number;
}

/** The point at a place `z` along the reach (from the first node's place),
 *  at an angle `phi` from e1 about u, `r` off the axis. */
function wallPoint(f: SleeveFrame, z: number, phi: number, r: number): V3 {
  const dir = f.reach < 0 ? -1 : 1;
  const along = f.za + dir * z;
  return add(add(f.centre, mul(f.u, along)), add(mul(f.e1, r * Math.cos(phi)), mul(f.e2, r * Math.sin(phi))));
}

/** The sleeve's tube at a frame: a ring of SLEEVE_RADIAL vertices at each
 *  of `ringStations`, at the wall's radius there (`wallRadius`), its
 *  normals the meridian's (the folds' slopes tilt them), quads between,
 *  open at the first node and, where the frame is `closed` (the cord's
 *  last node), closed at the far end by a flat disc whose normal is the
 *  axis outward; a segment ending at a runner is open into the next
 *  (rung K.8: the tube's sections are at the runners). */
export function sleeveMesh(f: SleeveFrame, plan: FoldPlan): SleeveMesh {
  const stations = ringStations(f.reach, plan);
  const R = SLEEVE_RADIAL;
  const cap = f.closed;
  const nv = stations.length * R + (cap ? R + 1 : 0);
  const position = new Float32Array(3 * nv);
  const normal = new Float32Array(3 * nv);
  const index = new Uint32Array(6 * R * (stations.length - 1) + (cap ? 3 * R : 0));
  let v = 0;
  let ix = 0;
  const put = (p: V3, n: V3): number => {
    position.set(p, 3 * v);
    normal.set(n, 3 * v);
    return v++;
  };
  const dir = f.reach < 0 ? -1 : 1;
  const ua = mul(f.u, dir); // along the reach, first node to far end
  const rings: SleeveMesh["rings"] = [];
  const h = 1e-6 * Math.max(f.radius, 1e-9);
  for (const z of stations) {
    const r = wallRadius(z, f.radius, plan);
    // the meridian's slope dr/dz there (a centred difference of the
    // profile): the normal is the radial direction tilted back by it
    const slope = (wallRadius(z + h, f.radius, plan) - wallRadius(z - h, f.radius, plan)) / (2 * h);
    const k = 1 / Math.sqrt(1 + slope * slope);
    const start = v;
    for (let j = 0; j < R; j++) {
      const phi = (TAU * j) / R;
      const rad = add(mul(f.e1, Math.cos(phi)), mul(f.e2, Math.sin(phi)));
      put(wallPoint(f, z, phi, r), add(mul(rad, k), mul(ua, -slope * k)));
    }
    rings.push({ start, z, radius: r });
  }
  for (let i = 0; i + 1 < rings.length; i++) {
    const a = rings[i]!.start;
    const b = rings[i + 1]!.start;
    for (let j = 0; j < R; j++) {
      const j1 = (j + 1) % R;
      index.set([a + j, b + j, a + j1, a + j1, b + j, b + j1], ix);
      ix += 6;
    }
  }
  // the far end's disc: its rim again (its own normals, the axis), and its
  // centre on the axis at the far tie point's place
  if (!cap) return { position, normal, index, rings, capCentre: -1 };
  const S = Math.abs(f.reach);
  const rim = v;
  for (let j = 0; j < R; j++) put(wallPoint(f, S, (TAU * j) / R, wallRadius(S, f.radius, plan)), ua);
  const capCentre = put(wallPoint(f, S, 0, 0), ua);
  for (let j = 0; j < R; j++) {
    index.set([rim + j, rim + ((j + 1) % R), capCentre], ix);
    ix += 3;
  }
  return { position, normal, index, rings, capCentre };
}

/** The points fibre `i` (0 .. FIBRES - 1) is drawn through: from the first
 *  node's place at the first tie point's angle plus i / FIBRES of a turn, to
 *  the far end, turning by the frame's `turn` with its axial place linear
 *  (twist.rs's helix), on the wall (`wallRadius`: over the folds where
 *  there are any).  3 numbers a point; FIBRE_POINTS_PER_TURN a turn, at
 *  least FIBRE_MIN_POINTS and FOLD_RINGS a fold's wavelength, at most
 *  FIBRE_MAX_POINTS. */
export function fibre(f: SleeveFrame, plan: FoldPlan, i: number): Float32Array {
  const turns = Math.abs(f.turn) / TAU;
  const S = Math.abs(f.reach);
  // over folds, FOLD_RINGS points a fold's wavelength (the wall's rings')
  const folds = plan.count > 0 ? Math.ceil((FOLD_RINGS * S) / plan.wavelength) : 0;
  const n = Math.min(FIBRE_MAX_POINTS, Math.max(FIBRE_MIN_POINTS, Math.ceil(turns * FIBRE_POINTS_PER_TURN), folds));
  const phi0 = (TAU * i) / FIBRES;
  const out = new Float32Array(3 * (n + 1));
  for (let k = 0; k <= n; k++) {
    const s = k / n;
    const z = s * S;
    out.set(wallPoint(f, z, phi0 + s * f.turn, wallRadius(z, f.radius, plan)), 3 * k);
  }
  return out;
}

/** A drawn fibre's turn about the axis read back from its points (rad):
 *  the angle each point's radial direction makes with the last, summed
 *  (each step under half a turn, as FIBRE_POINTS_PER_TURN makes it).  What
 *  the e2e suite reads off the drawing to hold the pitch to the twist. */
export function fibreTurn(points: ArrayLike<number>, centre: V3, u: V3): number {
  const e1 = perp(u);
  const e2 = cross(u, e1);
  let total = 0;
  let prev: number | null = null;
  for (let k = 0; 3 * k + 2 < points.length; k++) {
    const d: V3 = [points[3 * k]! - centre[0], points[3 * k + 1]! - centre[1], points[3 * k + 2]! - centre[2]];
    const a = Math.atan2(dot(d, e2), dot(d, e1));
    if (prev !== null) {
      let step = a - prev;
      step -= TAU * Math.round(step / TAU);
      total += step;
    }
    prev = a;
  }
  return total;
}

// ---- the colours -------------------------------------------------------------

/** Where a sleeve's colour comes from: its stretch (a run's frame, the View
 *  colouring by tension), or its cord's (`cableColour`'s rule). */
export type SleeveColourSource = "stretch" | ColourUse["source"];

/** The colour a sleeve is drawn in and why. */
export interface SleeveColour {
  colour: string;
  source: SleeveColourSource;
  /** The stretch's place on the ramp (0 .. 1), or null where the colour is
   *  not the ramp's. */
  fraction: number | null;
  slack: boolean;
}

/** The stretch at the top of the ramp: the scene's `max_stretch` where it
 *  declares one above 1, else STRETCH_TOP. */
export function stretchTop(t: Pick<TwistInfo, "max_stretch">): { top: number; from: "scene" | "viewer" } {
  const m = t.max_stretch;
  return m !== null && isFinite(m) && m > 1 ? { top: m, from: "scene" } : { top: STRETCH_TOP, from: "viewer" };
}

const toHex = (c: RGB): string => "#" + c.map((x) => Math.round(Math.min(1, Math.max(0, x)) * 255).toString(16).padStart(2, "0")).join("");

/** The ramp's colour at a fraction (0 .. 1) along it, as tension.ts's
 *  TensionScale interpolates it. */
export function rampAt(ramp: readonly string[], fraction: number): string {
  const rgb = ramp.map(hexToRgb);
  const x = Math.min(1, Math.max(0, fraction)) * (rgb.length - 1);
  const i = Math.min(Math.floor(x), rgb.length - 2);
  const f = x - i;
  const a = rgb[i]!;
  const b = rgb[i + 1]!;
  return toHex([a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f, a[2] + (b[2] - a[2]) * f]);
}

/** A sleeve's colour (the module's rule): a colour its cord's Components
 *  row was given for the session (`session`, rung AH.7: the twisted segment
 *  is carried by its cord's row, so one cable is drawn in one colour) over
 *  every other; in a scene alone (`routeOnly`) or coloured by the scene
 *  (`by`), its cord's scene colour or the route's grey; otherwise by its
 *  stretch: slack (not longer than its rest length, or no stretch known:
 *  never drawn as a load) in the theme's slack colour, loaded on the
 *  theme's ramp at (s - 1) / (top - 1), clamped at its top. */
export function sleeveColour(t: Pick<TwistInfo, "color" | "max_stretch">, stretch: number | null, by: CableColouring, routeOnly: boolean, p: Palette, session: string | null = null): SleeveColour {
  if (session !== null) return { colour: session, source: "session", fraction: null, slack: false };
  const use = cableColour(t.color, by, routeOnly, p);
  if (use.colour !== null) return { colour: use.colour, source: use.source, fraction: null, slack: false };
  if (stretch === null || !(stretch > 1)) return { colour: p.slack, source: "stretch", fraction: null, slack: true };
  const { top } = stretchTop(t);
  const fraction = Math.min(1, (stretch - 1) / (top - 1));
  return { colour: rampAt(p.ramp, fraction), source: "stretch", fraction, slack: false };
}

/** A marked tube's cage (rung J.7, 1.9.0): rings round the axis at
 *  MARK_CAGE_RINGS stations from the first tie point's place to the
 *  second's, and MARK_CAGE_LINES lines along the axis between the first
 *  and the last ring, each at `radius` (the wall's drawn radius, its
 *  folds' crests included, times the mark's margin).  The tube's mark as a
 *  selected body's is a box of lines (viewer.ts markBox) and not a
 *  see-through shell: a shell over a tube this wide covers the fabric it
 *  marks (attempt 1's screenshot, the light theme: the sleeve under the
 *  selection's and the event's shells one opaque blue).  Two points a
 *  line segment, three numbers a point, the world as `a` is. */
export function markCage(a: Pick<SleeveFrame, "centre" | "u" | "e1" | "e2" | "za" | "zb">, radius: number): number[] {
  const out: number[] = [];
  const at = (z: number, phi: number): V3 => add(add(a.centre, mul(a.u, z)), add(mul(a.e1, radius * Math.cos(phi)), mul(a.e2, radius * Math.sin(phi))));
  for (let r = 0; r < MARK_CAGE_RINGS; r++) {
    const z = a.za + ((a.zb - a.za) * r) / (MARK_CAGE_RINGS - 1);
    for (let k = 0; k < MARK_CAGE_RING_POINTS; k++) out.push(...at(z, (TAU * k) / MARK_CAGE_RING_POINTS), ...at(z, (TAU * (k + 1)) / MARK_CAGE_RING_POINTS));
  }
  for (let k = 0; k < MARK_CAGE_LINES; k++) out.push(...at(a.za, (TAU * k) / MARK_CAGE_LINES), ...at(a.zb, (TAU * k) / MARK_CAGE_LINES));
  return out;
}

/** A marked tube's cage colour (rung J.7): the theme's selection or
 *  event colour, moved the least step that shows on the tube's colour
 *  `tube` as drawn, opaque (lines, as a body's box), theme.ts lineMarkOn's
 *  rule for a mark over a line. */
export function twistMarkOn(p: Palette, which: "selection" | "event", tube: string): LineMark {
  return lineMarkOn(p, which === "selection" ? p.selection : p.eventMark, tube, "tube", 1);
}

/** The cage's rings: one at each end and one between, so a tube seen
 *  end on still shows a ring round it. */
export const MARK_CAGE_RINGS = 3;
/** The cage's lines along the axis: four, a quarter turn apart, so two
 *  bound the tube on screen from any side but end on. */
export const MARK_CAGE_LINES = 4;
/** Chords a cage ring is drawn with (round at any size a tube is seen). */
export const MARK_CAGE_RING_POINTS = 48;
/** The cage's radius in the wall's drawn radii: off the wall, so its
 *  lines are not hidden in the fibres', and close to it. */
export const MARK_CAGE_RADII = 1.2;

/** The legend's stretch scale (rung J.7, 1.9.0): a run with a twisted
 *  segment draws it by its stretch on a scale of its own (`sleeveColour`),
 *  and the legend says so beside the cables' tension, as the tension
 *  scale says its own: the ramp from a stretch of 1 (no stretch) to its
 *  top, the top's value and where it came from (the scene's `max_stretch`
 *  or the viewer's STRETCH_TOP; a run whose segments' tops differ names
 *  each), and the slack colour for a helix not longer than its rest
 *  length, drawn as folds.  Null for a run with none. */
export function stretchLegend(twists: readonly Pick<TwistInfo, "cable" | "max_stretch">[], p: Palette): { title: string; gradient: string; ticks: string[]; means: string; slack: string; slackColour: string } | null {
  if (!twists.length) return null;
  const tops = twists.map((t) => ({ cable: t.cable, ...stretchTop(t) }));
  const same = tops.every((t) => t.top === tops[0]!.top && t.from === tops[0]!.from);
  const stops = p.ramp.map((c, k) => `${c} ${((100 * k) / Math.max(p.ramp.length - 1, 1)).toFixed(3)}%`);
  const first = tops[0]!;
  const fromWords = (from: "scene" | "viewer"): string => (from === "scene" ? "the scene's max_stretch" : "the viewer's: no max_stretch given");
  return {
    title: "Twisted segment stretch",
    gradient: `linear-gradient(to right, ${stops.join(", ")})`,
    ticks: same ? [formatStretch(1), formatStretch((1 + first.top) / 2), `top ${formatStretch(first.top)}`] : ["1", "", "each one's top"],
    means: same ? `length over rest length; the top ${fromWords(first.from)}, the ramp's last colour past it` : `length over rest length, to each one's top: ${tops.map((t) => `${t.cable} ${formatStretch(t.top)} (${t.from === "scene" ? "max_stretch" : "the viewer's"})`).join(", ")}`,
    slack: "slack: the helix not longer than its rest length, drawn as folds",
    slackColour: p.slack,
  };
}

/** The fibres' two colours (`fibreColour`). */
export const FIBRE_LIGHT = "#ffffff";
/** See FIBRE_LIGHT. */
export const FIBRE_DARK = "#000000";

/** The fibres' colour on a sleeve of colour `tube` (rung J.6, its second
 *  attempt): white or black, whichever lies further (CIEDE2000) from the
 *  wall as drawn, its colour lit at the middle of the view's range
 *  (theme.ts `litFactors`, the rule a marked body's edges keep,
 *  `markedEdgesMark`).  The fibres are unlit lines on a Phong-lit wall, so
 *  they are chosen against the lit wall, not the colour the wall is given:
 *  the first attempt mixed 0.55 toward the end further from the unlit
 *  colour, and the dark theme's slack #35d0d0 (lit #1c7c7c at the middle)
 *  got fibres #185e5e, ΔE 10 off it, which the eye lost.  Pure white or
 *  black stands MIN_DELTA_E off the wall over its whole lit range (darkest,
 *  middle and brightest) for every colour of theme.ts's `colourSpread`:
 *  twist.test.ts holds it (the least met is 25.0, on #bbcccc lit darkest)
 *  and twist.spec.ts measures the drawn pixels. */
export function fibreColour(tube: string): string {
  const mid = lit(tube, litFactors()[1]!);
  return deltaE(FIBRE_LIGHT, mid) >= deltaE(FIBRE_DARK, mid) ? FIBRE_LIGHT : FIBRE_DARK;
}

/** What the tooltip says of a sleeve at a frame: its cord's name, the
 *  segment and its bodies, its stretch (or its slack, drawn as folds over
 *  the segment's own span) and its twist (turns, the angle and
 *  the fibres' pitch), and the ramp's top where the colour is the
 *  stretch's.  The colour's own words are main.ts's (theme.ts
 *  colourWords, or `sleeveColourWords`). */
export function twistTip(t: TwistInfo, f: SleeveFrame, fmtLength: (m: number) => string): { name: string; lines: string[] } {
  const lines = [`twisted segment ${t.segment}, ${t.body} to ${t.body_b}, radius ${fmtLength(t.radius)}`];
  const L = fmtLength(f.length);
  if (f.rest === null) lines.push(`length ${L} (no rest length: the model refused the scene)`);
  else if (f.slack > 0) lines.push(`slack by ${fmtLength(f.slack)}: length ${L}, rest ${fmtLength(f.rest)}; drawn as folds over its span`);
  else lines.push(`stretch ${formatStretch(f.stretch!)}: length ${L}, rest ${fmtLength(f.rest)}`);
  const turns = f.theta / TAU;
  const pitch = pitchOf(f);
  lines.push(`twist ${Number(turns.toPrecision(3))} ${Math.abs(turns) === 1 ? "turn" : "turns"} (${Number(f.theta.toPrecision(3))} rad), pitch ${isFinite(pitch) ? fmtLength(pitch) : "none (straight)"}`);
  return { name: t.cable, lines };
}

/** The colour's words for a sleeve coloured by its stretch (theme.ts
 *  colourWords says the scene's and the route's). */
export function stretchWords(t: Pick<TwistInfo, "max_stretch">, c: SleeveColour): string {
  const { top, from } = stretchTop(t);
  if (c.slack) return "coloured by its stretch: slack";
  return `coloured by its stretch, the ramp's top at ${formatStretch(top)} (${from === "scene" ? "the scene's max_stretch" : "the viewer's: the scene gives no max_stretch"})`;
}

/** A stretch as words show it: 1.234 (to four significant figures). */
export function formatStretch(s: number): string {
  return String(Number(s.toPrecision(4)));
}
