// The scene's contacts as the viewer draws and names them (rung Y.8,
// 1.15.0: item 5's app half; the peers are the runner's per-frame mark for
// the drawing and the spring for the listing, ruling 2 (a)).
//
// What.  A contact (`scenario.contacts[]`, `/api/nodes?contacts=1`, rung
// Y.7) is two guides on two bodies that touch: `guide_a` the convex patch
// (a face's point, a cylinder, an edge) on `body_a`, `guide_b` the surface
// it meets (a face, or a bore) on `body_b`.  Each frame the run gives its
// normal force (never negative, zero while the gap is open), its friction
// on body_a (a world vector in the tangent plane), its gap and its contact
// point (a world point the step found on the two patches:
// `/api/turns?contacts=1`, tendon.npz's `contact_normal`,
// `contact_friction`, `contact_gap` and `contact_point`).
//
// The mark.  A closed contact (its normal force above zero, PROTOCOL.md)
// is drawn as a round mark at its point, as the runner's collar is drawn
// at the solve's place each frame (runner.ts): the point is the run's, not
// found again from the poses, since a cylinder's or an edge's point moves
// on its patch and the step found it.  Its size and its colour are its
// normal force: its area in proportion to the force over the largest this
// contact carries over the frames loaded (`normalPeaks`, the run's own
// once the run is complete), held to at least `CONTACT_MARK_LEAST` of the
// full area so a contact just closed is seen, its colour on the cords'
// ramp at the same fraction (tension.ts TensionScale, the joint spring's
// rule).  An open contact is not drawn: the mark says "these two touch
// here, this hard".  A scene alone has no force and draws none.
//
// Its patches.  Each guide as an outline in its body's own frame
// (`guideOutline`: a rectangle's edges, an annulus's circles, a
// cylinder's or a fillet's end arcs and the span's edges, a torus's
// rings), placed by its body's pose at the frame, drawn while the contact
// is hovered or selected, so the pair it names can be seen.
//
// Listed in a Contacts section of its own after the Pins (components.ts),
// a row each with show and hide, selected (selection.ts kind `contact`),
// read out with its normal force, friction and gap and compared as a stop
// is (compare.ts: in each of its bodies' read-out, as a stop's force, and
// as an element with its three values), plotted and exported
// (plotted.ts `CONTACT_PLOTTED`), and named by its `contact_close`,
// `contact_open` and `contact_past` events, whose dot is drawn at its
// point.
//
// Plain numbers (no three.js): contact.test.ts.

import { decodeColor, decodeDisplay, decodeSizes, type ContactDisplay, type SizesOf } from "./api";
import { sizeOr, sizeWords, type ElementReadout, type ElementValue, type SizeFrom } from "./readout";
import type { V3 } from "./spring";

/** The data of a guide as `/api/nodes?contacts=1` gives it (PROTOCOL.md,
 *  "the contacts"): its name, the scene's kind, the reader's shape, its
 *  point, and the shape's parameters (directions unit, as the solver
 *  takes them), all in its body's own frame. */
export interface ContactGuide {
  name: string;
  kind: string;
  shape: string;
  point: V3;
  normal?: V3;
  u?: V3;
  axis?: V3;
  ref?: V3;
  u0?: number;
  u1?: number;
  v0?: number;
  v1?: number;
  radius?: number;
  radius_in?: number;
  radius_out?: number;
  radius_major?: number;
  radius_minor?: number;
  z0?: number;
  z1?: number;
  a0?: number;
  a1?: number;
  b0?: number;
  b1?: number;
}

/** One contact as `/api/nodes?contacts=1` gives it (rung Y.7). */
export interface ContactInfo {
  name: string;
  body_a: string;
  body_a_index: number | null;
  guide_a: ContactGuide | null;
  body_b: string;
  body_b_index: number | null;
  guide_b: ContactGuide | null;
  /** The friction coefficient the run uses (null: not a number). */
  mu: number | null;
  /** Whether the scene gives the contact its own mu (else the friction
   *  table's for the two bodies' materials). */
  mu_given: boolean;
  /** Its display fields as the scene gives them (rung AH.6:
   *  `/api/nodes?contacts=1&display=1`'s `color`, api.ts decodeDisplay):
   *  the mark's colour; absent or null where it gives none (the ramp's).
   *  Its mark's size stays its force's (the scene format's words). */
  display?: ContactDisplay;
  /** Its mark's `size` as the scene gives it (rung AN.10: `/api/nodes?
   *  contacts=1&sizes=1`, api.ts decodeSizes); absent or null: the rule's. */
  sizes?: SizesOf["contact"];
}

const v3 = (v: unknown): V3 | null => (Array.isArray(v) && v.length === 3 && v.every((x) => typeof x === "number" && Number.isFinite(x)) ? [v[0], v[1], v[2]] : null);
const num = (v: unknown): number | null => (typeof v === "number" && Number.isFinite(v) ? v : null);
const index = (v: unknown): number | null => (typeof v === "number" && Number.isInteger(v) && v >= 0 ? v : null);

const GUIDE_VECTORS = ["normal", "u", "axis", "ref"] as const;
const GUIDE_NUMBERS = ["u0", "u1", "v0", "v1", "radius", "radius_in", "radius_out", "radius_major", "radius_minor", "z0", "z1", "a0", "a1", "b0", "b1"] as const;

/** A guide as the app reads it, or null where its name, kind, shape or
 *  point is not of its kind (its parameters kept where they are). */
export function guideOf(g: unknown): ContactGuide | null {
  const e = g as Record<string, unknown> | null;
  if (!e || typeof e.name !== "string" || typeof e.kind !== "string" || typeof e.shape !== "string") return null;
  const point = v3(e.point);
  if (!point) return null;
  const out: ContactGuide = { name: e.name, kind: e.kind, shape: e.shape, point };
  for (const k of GUIDE_VECTORS) {
    const v = v3(e[k]);
    if (v) out[k] = v;
  }
  for (const k of GUIDE_NUMBERS) {
    const v = num(e[k]);
    if (v !== null) out[k] = v;
  }
  return out;
}

/** The answer's `contacts` as the app reads them: each entry kept where
 *  its name and bodies' names are strings (a malformed entry is dropped,
 *  never drawn half); a guide not of its kind is null (not outlined). */
export function contactsOf(j: unknown): ContactInfo[] {
  const list = (j as { contacts?: unknown } | null)?.contacts;
  if (!Array.isArray(list)) return [];
  const out: ContactInfo[] = [];
  for (const x of list) {
    const e = x as Record<string, unknown> | null;
    if (!e || typeof e.name !== "string" || typeof e.body_a !== "string" || typeof e.body_b !== "string") continue;
    out.push({
      name: e.name,
      body_a: e.body_a,
      body_a_index: index(e.body_a_index),
      guide_a: guideOf(e.guide_a),
      body_b: e.body_b,
      body_b_index: index(e.body_b_index),
      guide_b: guideOf(e.guide_b),
      mu: num(e.mu),
      mu_given: e.mu_given === true,
      display: decodeDisplay("contact", e),
      // rung AN.10: its mark's size, where the answer was asked it
      ...("size" in e ? { sizes: decodeSizes("contact", e) } : {}),
    });
  }
  return out;
}

// ---- the series -------------------------------------------------------------------------

/** One frame's contacts, an entry each in the series' order (tendon.npz's
 *  `meta.contacts`): normal force (N), friction on body_a (N, world),
 *  gap (m), contact point (m, world); NaN where the answer gave null. */
export interface FrameContacts {
  normal: number[];
  friction: V3[];
  gap: number[];
  point: V3[];
}

const NAN3: V3 = [NaN, NaN, NaN];
const numOrNaN = (v: unknown): number => (typeof v === "number" && Number.isFinite(v) ? v : NaN);
const v3OrNaN = (v: unknown): V3 => (Array.isArray(v) && v.length === 3 ? [numOrNaN(v[0]), numOrNaN(v[1]), numOrNaN(v[2])] : NAN3);

/** `/api/turns?contacts=1`'s `contacts` (rung Y.7): the names in the
 *  series' order and a frame each over the answer's `count`, or null where
 *  the answer has no such list (a server before Y.7, an answer not asked
 *  for it). */
export function decodeContacts(j: unknown): { names: string[]; frames: FrameContacts[] } | null {
  const o = j as { count?: unknown; contacts?: unknown } | null;
  if (!o || !Array.isArray(o.contacts)) return null;
  const list = o.contacts as ({ name?: unknown; normal?: unknown; friction?: unknown; gap?: unknown; point?: unknown } | null)[];
  const count = typeof o.count === "number" && Number.isInteger(o.count) && o.count >= 0 ? o.count : Math.max(0, ...list.map((c) => (Array.isArray(c?.normal) ? c.normal.length : 0)));
  const arr = (v: unknown, k: number): unknown => (Array.isArray(v) ? v[k] : undefined);
  const frames: FrameContacts[] = [];
  for (let k = 0; k < count; k++) {
    frames.push({
      normal: list.map((c) => numOrNaN(arr(c?.normal, k))),
      friction: list.map((c) => v3OrNaN(arr(c?.friction, k))),
      gap: list.map((c) => numOrNaN(arr(c?.gap, k))),
      point: list.map((c) => v3OrNaN(arr(c?.point, k))),
    });
  }
  return { names: list.map((c) => (typeof c?.name === "string" ? c.name : "")), frames };
}

/** Whether a contact is closed at a frame: its normal force above zero
 *  (PROTOCOL.md: the force is zero while the gap is open). */
export function isClosed(normal: number | null | undefined): boolean {
  return typeof normal === "number" && Number.isFinite(normal) && normal > 0;
}

/** The size of a contact's friction force (N): the world vector's length,
 *  the one value a frame the plot and the export show (the vector lies in
 *  the tangent plane, which moves with the bodies); NaN where not known. */
export function frictionSize(f: readonly number[] | null | undefined): number {
  if (!f || f.length !== 3) return NaN;
  return Math.hypot(f[0]!, f[1]!, f[2]!);
}

/** Each contact's largest normal force over `frames` (the frames loaded:
 *  the run's once it is complete), 0 where none is known: the top of its
 *  mark's scale (jointspring.ts momentPeaks, the same rule). */
export function normalPeaks(n: number, frames: Iterable<{ normal: readonly number[] } | undefined>): number[] {
  const out = new Array<number>(n).fill(0);
  for (const f of frames) {
    if (!f) continue;
    for (let k = 0; k < n; k++) {
      const v = f.normal[k] ?? NaN;
      if (Number.isFinite(v) && v > out[k]!) out[k] = v;
    }
  }
  return out;
}

// ---- the mark ---------------------------------------------------------------------------

/** A closed contact's mark at its largest force is a disc of this share of
 *  the scene's size in radius (the pin's diameter share, pin.ts
 *  PIN_DIAMETER_SCENE_FRACTION, a mark the size of a pin). */
export const CONTACT_MARK_SCENE_FRACTION = 0.01;
/** The least share of the full area a closed contact's mark is drawn at
 *  (so its radius at least sqrt of it, half the full radius): a contact
 *  just closed, or holding a force small against its own peak, is still
 *  seen as a contact. */
export const CONTACT_MARK_LEAST = 0.25;
/** A contact's mark is never less than this many pixels in radius on
 *  screen (the markers' rule, the pin's PIN_MIN_PX). */
export const CONTACT_MIN_PX = 4;

/** The share of its largest force a contact holds at a frame, in [0, 1]
 *  (null: open, or its force not known).  `peak` at or under zero (no
 *  frame known with a force yet) reads as the force itself being the
 *  largest. */
export function forceShare(normal: number | null | undefined, peak: number | null | undefined): number | null {
  if (!isClosed(normal)) return null;
  const p = typeof peak === "number" && Number.isFinite(peak) && peak > 0 ? peak : normal!;
  return Math.min(1, normal! / p);
}

/** A closed contact's mark's colour (rung AH.6): the scene's `color` where
 *  it gives one, else `ramp` at its force's share (the cords' tension ramp,
 *  as Y.8 coloured every mark); its size is its force's either way
 *  (`markRadius`). */
export function markColour(c: Pick<ContactInfo, "display">, share: number, ramp: (share: number) => string): string {
  return decodeColor(c.display?.color) ?? ramp(share);
}

/** A closed contact's mark radius (m) at a frame, or null where it is not
 *  drawn (open, or its force not known): `CONTACT_MARK_SCENE_FRACTION` of
 *  `sceneSize` at its largest force, its area in proportion to the force
 *  (the radius as the square root of the share), never under
 *  `CONTACT_MARK_LEAST` of the full area. */
export function markRadius(sceneSize: number, normal: number | null | undefined, peak: number | null | undefined, given: number | null = null): number | null {
  const share = forceShare(normal, peak);
  if (share === null) return null;
  // rung AN.10: the scene's `size` across at the largest force (markSize)
  return (markSize({ sizes: { size: given } }, sceneSize).value / 2) * Math.sqrt(Math.max(share, CONTACT_MARK_LEAST));
}

/** A contact's mark's diameter at its largest force (m) and whose (rung
 *  AN.10): the scene's `size`, else twice CONTACT_MARK_SCENE_FRACTION of
 *  the scene's size `sceneSize` (the rule's radius across). */
export function markSize(c: Pick<ContactInfo, "sizes">, sceneSize: number): { value: number; from: SizeFrom } {
  const s = sceneSize > 0 && Number.isFinite(sceneSize) ? sceneSize : 1;
  return sizeOr(c.sizes?.size, 2 * CONTACT_MARK_SCENE_FRACTION * s);
}

/** A contact's sizes in the read-out's one line (rung AN.10, readout.ts
 *  sizeWords): its mark across at its largest force, the scene's or the
 *  rule's. */
export function contactSizeWords(c: Pick<ContactInfo, "sizes">, sceneSize: number, fmtLength: (m: number) => string): string | null {
  const m = markSize(c, sceneSize);
  return sizeWords([{ what: "mark", value: `${fmtLength(m.value)} across at its largest force`, from: m.from }]);
}

// ---- the patches' outlines ----------------------------------------------------------------

const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const mul = (a: V3, s: number): V3 => [a[0] * s, a[1] * s, a[2] * s];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a: V3): V3 | null => {
  const l = Math.hypot(a[0], a[1], a[2]);
  return l > 0 && Number.isFinite(l) ? mul(a, 1 / l) : null;
};
/** crates/geom's `consts::REF_FALLBACK_X`: `pose::perp` takes y, not x,
 *  where |k_x| is this or more; held to the Rust constant by
 *  contact.test.ts (Y.8 attempt 2, the verifier's note 3). */
export const REF_FALLBACK_X = 0.9;
/** The server answers a guide's `ref` always (PROTOCOL.md: the solver's
 *  pose::perp where the scene gives none); an answer without one is drawn
 *  from this one, perpendicular to `k`, as pose::perp finds it. */
function perp(k: V3): V3 {
  const x: V3 = Math.abs(k[0]) < REF_FALLBACK_X ? [1, 0, 0] : [0, 1, 0];
  const d = x[0] * k[0] + x[1] * k[1] + x[2] * k[2];
  return unit([x[0] - d * k[0], x[1] - d * k[1], x[2] - d * k[2]]) ?? [1, 0, 0];
}
/** A radius or extent this far or more is unbounded (PROTOCOL.md: an
 *  annulus's `radius_out` 1e30). */
const UNBOUNDED = 1e29;
const TAU = 2 * Math.PI;

/** A span's end at most a turn past its start (the solver's clamp, which
 *  the server has applied: PROTOCOL.md). */
function span(a0: number | undefined, a1: number | undefined): [number, number] {
  const s = a0 ?? 0;
  const e = a1 ?? s + TAU;
  return [s, s + Math.min(Math.max(e - s, 0), TAU)];
}

/** The points of an arc about `c` in the plane of `e1`, `e2`, radius `r`,
 *  from `a0` to `a1`, `perTurn` points a whole turn (at least 2). */
function arc(c: V3, e1: V3, e2: V3, r: number, a0: number, a1: number, perTurn: number): V3[] {
  const n = Math.max(2, Math.ceil(((a1 - a0) / TAU) * perTurn));
  const out: V3[] = [];
  for (let j = 0; j <= n; j++) {
    const a = a0 + ((a1 - a0) * j) / n;
    out.push(add(c, add(mul(e1, r * Math.cos(a)), mul(e2, r * Math.sin(a)))));
  }
  return out;
}

/** A guide's outline in its body's own frame: polylines (each a list of
 *  points, drawn joined), from its shape's parameters as the server gives
 *  them (PROTOCOL.md):
 *
 *  - a rectangle (a face): its four edges, `point + x u + y (normal x u)`;
 *  - an annulus (a face): its inner circle (where its inner radius is
 *    above zero) and its outer one (where bounded) over its span, about
 *    `point` from `ref`; a face bounded by neither, a circle of `reach`
 *    about its point, so it is seen;
 *  - a cylinder (a cylinder or a bore) and a fillet (an edge along a
 *    line): its two end arcs at `z0` and `z1` about the axis from `ref`
 *    over its span, and the span's two edges along the axis where it is
 *    less than a turn (else one line along it at `ref`, so the axis reads);
 *  - a torus (an edge round an axis): its rings at the tube's span's ends
 *    and middle, each over the span about the axis, and the tube's arcs at
 *    the ring span's ends where it is less than a turn.
 *
 *  An extent the server gives unbounded is drawn `reach` long (m; the
 *  caller's share of the scene's size).  Empty for a shape it does not
 *  know or a guide whose directions are missing. */
export function guideOutline(g: ContactGuide, reach: number, perTurn = 48): V3[][] {
  const P = g.point;
  const bound = (v: number | undefined, fallback: number): number => (v === undefined || !Number.isFinite(v) || Math.abs(v) >= UNBOUNDED ? fallback : v);
  switch (g.shape) {
    case "rectangle": {
      const n = g.normal && unit(g.normal);
      const u = g.u && unit(g.u);
      if (!n || !u) return [];
      const v = cross(n, u);
      const u0 = bound(g.u0, -reach);
      const u1 = bound(g.u1, reach);
      const v0 = bound(g.v0, -reach);
      const v1 = bound(g.v1, reach);
      const at = (x: number, y: number): V3 => add(P, add(mul(u, x), mul(v, y)));
      return [[at(u0, v0), at(u1, v0), at(u1, v1), at(u0, v1), at(u0, v0)]];
    }
    case "annulus": {
      const n = g.normal && unit(g.normal);
      if (!n) return [];
      const e1 = (g.ref && unit(g.ref)) ?? perp(n);
      const e2 = cross(n, e1);
      const [a0, a1] = span(g.a0, g.a1);
      const out: V3[][] = [];
      const rin = g.radius_in ?? 0;
      const rout = g.radius_out ?? Infinity;
      if (rin > 0 && Number.isFinite(rin)) out.push(arc(P, e1, e2, rin, a0, a1, perTurn));
      if (Number.isFinite(rout) && rout < UNBOUNDED && rout > 0) out.push(arc(P, e1, e2, rout, a0, a1, perTurn));
      if (!out.length) out.push(arc(P, e1, e2, reach, a0, a1, perTurn));
      return out;
    }
    case "cylinder":
    case "fillet": {
      const k = g.axis && unit(g.axis);
      const r = g.shape === "cylinder" ? g.radius : g.radius_minor;
      if (!k || r === undefined || !(r > 0)) return [];
      const e1 = (g.ref && unit(g.ref)) ?? perp(k);
      const e2 = cross(k, e1);
      const [a0, a1] = g.shape === "cylinder" ? span(g.a0, g.a1) : span(g.b0, g.b1);
      const z0 = bound(g.z0, -reach);
      const z1 = bound(g.z1, reach);
      const out = [arc(add(P, mul(k, z0)), e1, e2, r, a0, a1, perTurn), arc(add(P, mul(k, z1)), e1, e2, r, a0, a1, perTurn)];
      const edge = (a: number): V3[] => {
        const off = add(mul(e1, r * Math.cos(a)), mul(e2, r * Math.sin(a)));
        return [add(add(P, mul(k, z0)), off), add(add(P, mul(k, z1)), off)];
      };
      if (a1 - a0 < TAU) out.push(edge(a0), edge(a1));
      else out.push(edge(a0));
      return out;
    }
    case "torus": {
      const k = g.axis && unit(g.axis);
      const R = g.radius_major;
      const rho = g.radius_minor;
      if (!k || R === undefined || rho === undefined || !(R > 0) || !(rho >= 0)) return [];
      const e1 = (g.ref && unit(g.ref)) ?? perp(k);
      const e2 = cross(k, e1);
      const [a0, a1] = span(g.a0, g.a1);
      const [b0, b1] = span(g.b0, g.b1);
      // a point of the torus at angle a about the axis and b round the
      // tube, b measured from the radial direction toward the axis's k
      // (crates/geom contact.rs: (R + rho cos b) e_r + rho sin b k)
      const ring = (b: number): V3[] => arc(add(P, mul(k, rho * Math.sin(b))), e1, e2, R + rho * Math.cos(b), a0, a1, perTurn);
      const out = [ring(b0), ring((b0 + b1) / 2), ring(b1)];
      if (a1 - a0 < TAU) {
        for (const a of [a0, a1]) {
          const er = add(mul(e1, Math.cos(a)), mul(e2, Math.sin(a)));
          out.push(arc(add(P, mul(er, R)), er, k, rho, b0, b1, perTurn));
        }
      }
      return out;
    }
    default:
      return [];
  }
}

// ---- the words ------------------------------------------------------------------------------

/** A guide in words: "Bar's nose (a face)". */
function guideWords(body: string, g: ContactGuide | null): string {
  return g ? `${body}'s ${g.name} (${/^[aeiou]/.test(g.kind) ? "an" : "a"} ${g.kind})` : body;
}

/** The pair in words: "Bar's nose (a face) on Hook's tooth (a face)". */
export function pairWords(c: Pick<ContactInfo, "body_a" | "guide_a" | "body_b" | "guide_b">): string {
  return `${guideWords(c.body_a, c.guide_a)} on ${guideWords(c.body_b, c.guide_b)}`;
}

/** Its friction coefficient in words: "mu 0.2, its own" or "mu 0.3, the
 *  friction table's" (none: "no friction"). */
export function muWords(c: Pick<ContactInfo, "mu" | "mu_given">): string {
  if (c.mu === null) return "mu not known";
  if (c.mu === 0) return `no friction (mu 0${c.mu_given ? ", its own" : ""})`;
  return `mu ${Number(c.mu.toPrecision(3))}, ${c.mu_given ? "its own" : "the friction table's"}`;
}

/** What the read-out, the tooltip and the plot say a contact's state is at
 *  a frame: "closed" with a force, "open" without, "-" where not known. */
export function stateWords(normal: number | null): string {
  return normal === null || !Number.isFinite(normal) ? "-" : isClosed(normal) ? "closed" : "open";
}

/** A contact's reading at a frame: its normal force, friction's size (N)
 *  and gap (m), null where not read (a scene alone, a frame not loaded). */
export interface ContactReading {
  normal: number | null;
  friction: number | null;
  gap: number | null;
}

/** The units the words use (units.ts: the settings' force and length). */
export interface ContactFmt {
  force: (n: number) => string;
  length: (m: number) => string;
}

const known = (v: number | null): v is number => v !== null && Number.isFinite(v);

/** The tooltip of a contact under the pointer: its pair and its friction
 *  coefficient; at the frame shown, its state, normal force, friction and
 *  gap (the run's series); in a scene alone, what it holds. */
export function contactTip(c: ContactInfo, r: ContactReading, fmt: ContactFmt, sizes: string | null = null): { name: string; lines: string[] } {
  const lines = [pairWords(c), muWords(c)];
  if (known(r.normal) || known(r.friction) || known(r.gap)) {
    lines.push(`${stateWords(r.normal)}: normal ${known(r.normal) ? fmt.force(r.normal) : "-"}, friction ${known(r.friction) ? fmt.force(r.friction) : "-"}`);
    lines.push(`gap ${known(r.gap) ? fmt.length(r.gap) : "-"}`);
  } else lines.push("a normal force never negative, Coulomb friction up to mu times it");
  // rung AN.10: its mark's size and whose (contactSizeWords), where the caller gives it
  if (sizes) lines.push(sizes);
  return { name: c.name, lines };
}

/** A contact's row in Contacts: its friction coefficient beside its name,
 *  its pair and how it is drawn in its title. */
export function contactWords(c: ContactInfo): { detail: string; title: string } {
  return {
    detail: c.mu === null ? "" : `mu ${Number(c.mu.toPrecision(3))}`,
    title: `${c.name}: ${pairWords(c)}, ${muWords(c)}; drawn as a mark at its point while it is closed, its size and colour its normal force`,
  };
}

/** A contact's read-out at a frame (the spring's peer): its normal force,
 *  friction and gap, each null where not read; its values the pinned
 *  frame's comparison takes (compare.ts elementCompareLines). */
export function contactReadout(c: ContactInfo, o: { scene: boolean } & ContactReading, fmt: ContactFmt, sizes: string | null = null): ElementReadout {
  const none = o.scene ? "none in a scene alone (open its run to see it)" : "- (not loaded yet)";
  const n = known(o.normal) ? o.normal : null;
  const f = known(o.friction) ? o.friction : null;
  const g = known(o.gap) ? o.gap : null;
  const lines = [
    `normal: ${n === null ? none : `${fmt.force(n)}, ${stateWords(n)}`}`,
    `friction: ${f === null ? none : fmt.force(f)}`,
    `gap: ${g === null ? none : fmt.length(g)}`,
    `${pairWords(c)}, ${muWords(c)}`,
  ];
  const values: ElementValue[] = [
    { label: "normal", value: n, fmt: fmt.force },
    { label: "friction", value: f, fmt: fmt.force },
    { label: "gap", value: g, fmt: fmt.length },
  ];
  // rung AN.10: its mark's size and whose, where the caller gives it
  if (sizes) lines.push(sizes);
  return { title: `${c.name} (contact)`, lines, values };
}

/** The contacts on a body at a frame, as its read-out lists its stops
 *  (readout.ts: "stop NAME: force"; ruling 2 (a), a contact compared as a
 *  stop is): each contact whose `body_a` or `body_b` is `body`, with its
 *  normal force at the frame (NaN where not read).  `seriesIndex(k)` is
 *  contact k's place in the frame's series (-1: not in it). */
export function bodyContacts(
  body: string,
  contacts: readonly Pick<ContactInfo, "name" | "body_a" | "body_b">[],
  seriesIndex: (k: number) => number,
  frame: { normal: ArrayLike<number> } | null | undefined,
): { name: string; force: number }[] {
  const out: { name: string; force: number }[] = [];
  contacts.forEach((c, k) => {
    if (c.body_a !== body && c.body_b !== body) return;
    const i = seriesIndex(k);
    const v = i >= 0 ? frame?.normal[i] : undefined;
    out.push({ name: c.name, force: typeof v === "number" ? v : NaN });
  });
  return out;
}

/** The contact an event names by its `contact` value (`contact_close`,
 *  `contact_open`, `contact_past`, rung Y.6), as an index into `names`,
 *  or -1. */
export function contactOfEvent(values: Record<string, unknown> | undefined, names: readonly string[]): number {
  const s = values?.contact;
  return typeof s === "string" ? names.indexOf(s) : -1;
}
