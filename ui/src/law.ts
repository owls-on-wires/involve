// The scene's laws as the viewer draws and names them (rung Z.7, 1.16.0:
// item 5's app half; the peer is the contact of 1.15.0, Z.0's map, and the
// joint spring's line for the drawing).
//
// What.  A law (`laws[]`, `/api/nodes?laws=1`, rung Z.6) is a
// one-sided relation between two joint coordinates, `q_b >= f(q_a)` (or
// `<=`), `f` a table: a cam lifting a follower, a ratchet's wheel under its
// pawl.  It has no shape of its own, so the server lays its drawing: its
// `profile`, the locus of the follower's `point` in `body_a`'s own frame
// as `q_a` runs over the table's rows with `q_b = f(q_a)` (PROTOCOL.md).
// For a cam under a radial follower that is the cam's polar plot, the
// pitch curve `R + f(q)` at angle `-q` about the cam's axis; for a
// ratchet, one tooth about the wheel's axis.  Each frame the run gives its
// force on b's coordinate (never pressing the wrong way, zero while open),
// its gap (above zero: the follower lifted off), its friction at the
// point and `body_a`'s coordinate wrapped into the table
// (`/api/turns?laws=1`, tendon.npz's `law_force`, `law_gap`,
// `law_friction` and `q`).
//
// The profile.  Drawn as a line fixed to `body_a` (placed by its pose each
// frame, so it turns with a hinge, travels with a slide), as a joint
// spring's coil is fixed to its body; a periodic table's drawn period is
// repeated (`profileCopies`): about `axis` by -period a copy for a hinge
// `body_a` until the wheel is closed (the polar plot's sign: the copy a
// period on is the drawn one turned back by the period, Z.6's
// `the_ratchets_tooth_closes_over_its_period`), along it for a slide.
// Coloured on the cords' ramp at its force over the largest it carries
// over the frames loaded (`forcePeaks`), as a joint spring's coil is; in a
// scene alone (no force) in the palette's coupling colour.
//
// The follower's point.  A round mark at `point` on `body_b` (its origin
// where the scene gives none), placed by `body_b`'s pose: on the profile
// while the law is closed, off it once the follower lifts.  It is drawn in
// the profile's colour while closed and the ramp's slack colour while
// open, so the state reads from the view.
//
// Listed in a Laws section of its own after the Contacts (components.ts),
// a row each with show and hide, selected (selection.ts kind `law`), read
// out with its force, gap and friction and compared as an element,
// plotted and exported (plotted.ts `LAW_PLOTTED`), and named by its
// `law_open`, `law_close` and `law_past` events (rung Z.5), whose dot is
// drawn at the follower's point.
//
// Plain numbers (no three.js): law.test.ts.

import type { BodyLaw, ElementReadout, ElementValue, SizeFrom } from "./readout";
import { coordinateUnit, fmtNumber, shownCoordinate, sizeOr, sizeWords } from "./readout";
import { decodeSizes, type SizesOf } from "./api";
import { endAt, type V3 } from "./spring";
import type { BodyPose } from "./rope";

/** One law as `/api/nodes?laws=1` gives it (rung Z.6). */
export interface LawInfo {
  name: string;
  body_a: string;
  body_a_index: number | null;
  body_b: string;
  body_b_index: number | null;
  /** `body_a`'s joint axis (unit) and a point of it, in its own frame
   *  (null: not given). */
  axis: V3 | null;
  axis_point: V3 | null;
  /** ">=" or "<=", as the scene writes it. */
  sense: string;
  /** "linear" or "spline". */
  interp: string;
  /** The table's period in q_a (rad or m), null for none. */
  period: number | null;
  /** The follower's point on `body_b`, in its frame, null for none (its
   *  origin then). */
  point: V3 | null;
  /** The friction coefficient the run uses (null: not a number). */
  mu: number | null;
  /** The profile as drawn, a polyline in `body_a`'s own frame (null:
   *  the model refused the scene, or not of its kind). */
  profile: V3[] | null;
  /** Its follower mark's `size` as the scene gives it (rung AN.10: `/api/
   *  nodes?laws=1&sizes=1`, api.ts decodeSizes); absent or null: the
   *  rule's (lawMarkSize). */
  sizes?: SizesOf["law"];
}

const v3 = (v: unknown): V3 | null => (Array.isArray(v) && v.length === 3 && v.every((x) => typeof x === "number" && Number.isFinite(x)) ? [v[0], v[1], v[2]] : null);
const num = (v: unknown): number | null => (typeof v === "number" && Number.isFinite(v) ? v : null);
const index = (v: unknown): number | null => (typeof v === "number" && Number.isInteger(v) && v >= 0 ? v : null);

/** The answer's `laws` as the app reads them: each entry kept where its
 *  name and bodies' names are strings (a malformed entry is dropped, never
 *  drawn half); a profile with a point not of its kind is null (not
 *  drawn), a period at or under zero none. */
export function lawsOf(j: unknown): LawInfo[] {
  const list = (j as { laws?: unknown } | null)?.laws;
  if (!Array.isArray(list)) return [];
  const out: LawInfo[] = [];
  for (const x of list) {
    const e = x as Record<string, unknown> | null;
    if (!e || typeof e.name !== "string" || typeof e.body_a !== "string" || typeof e.body_b !== "string") continue;
    let profile: V3[] | null = null;
    if (Array.isArray(e.profile)) {
      const pts = e.profile.map(v3);
      profile = pts.every((p): p is V3 => p !== null) && pts.length >= 2 ? pts : null;
    }
    const period = num(e.period);
    out.push({
      name: e.name,
      body_a: e.body_a,
      body_a_index: index(e.body_a_index),
      body_b: e.body_b,
      body_b_index: index(e.body_b_index),
      axis: unit(v3(e.axis)),
      axis_point: v3(e.axis_point),
      sense: typeof e.sense === "string" ? e.sense : ">=",
      interp: typeof e.interp === "string" ? e.interp : "linear",
      period: period !== null && period > 0 ? period : null,
      point: v3(e.point),
      // rung AN.10: its mark's size, where the answer was asked it
      ...("size" in e ? { sizes: decodeSizes("law", e) } : {}),
      mu: num(e.mu),
      profile,
    });
  }
  return out;
}

// ---- the series -------------------------------------------------------------------------

/** One frame's laws, an entry each in the series' order (tendon.npz's
 *  `meta.laws`): force on b's coordinate (N or N m), gap (m or rad),
 *  friction at the point (N) and `body_a`'s coordinate wrapped into the
 *  table (rad or m); NaN where the answer gave null. */
export interface FrameLaws {
  force: number[];
  gap: number[];
  friction: number[];
  qa: number[];
}

const numOrNaN = (v: unknown): number => (typeof v === "number" && Number.isFinite(v) ? v : NaN);

/** `/api/turns?laws=1`'s `laws` (rung Z.6): the names in the series'
 *  order and a frame each over the answer's `count`, or null where the
 *  answer has no such list (a server before Z.6, an answer not asked for
 *  it). */
export function decodeLaws(j: unknown): { names: string[]; frames: FrameLaws[] } | null {
  const o = j as { count?: unknown; laws?: unknown } | null;
  if (!o || !Array.isArray(o.laws)) return null;
  const list = o.laws as ({ name?: unknown; force?: unknown; gap?: unknown; friction?: unknown; q_a?: unknown } | null)[];
  const count = typeof o.count === "number" && Number.isInteger(o.count) && o.count >= 0 ? o.count : Math.max(0, ...list.map((c) => (Array.isArray(c?.force) ? c.force.length : 0)));
  const arr = (v: unknown, k: number): unknown => (Array.isArray(v) ? v[k] : undefined);
  const frames: FrameLaws[] = [];
  for (let k = 0; k < count; k++) {
    frames.push({
      force: list.map((c) => numOrNaN(arr(c?.force, k))),
      gap: list.map((c) => numOrNaN(arr(c?.gap, k))),
      friction: list.map((c) => numOrNaN(arr(c?.friction, k))),
      qa: list.map((c) => numOrNaN(arr(c?.q_a, k))),
    });
  }
  return { names: list.map((c) => (typeof c?.name === "string" ? c.name : "")), frames };
}

/** crates/geom's `consts::GAP_HOLD` (1e-12): a law is open where its gap
 *  is above it, the monitors' `law_open` threshold (rung Z.5); held to the
 *  Rust constant by law.test.ts. */
export const LAW_GAP_HOLD = 1e-12;

/** Whether a law is open at a frame (the follower lifted off its
 *  profile, the pawl off its tooth): its gap above `LAW_GAP_HOLD`. */
export function isOpen(gap: number | null | undefined): boolean {
  return typeof gap === "number" && Number.isFinite(gap) && gap > LAW_GAP_HOLD;
}

/** Its state in words: "open" or "closed", "-" where not known. */
export function stateWords(gap: number | null): string {
  return gap === null || !Number.isFinite(gap) ? "-" : isOpen(gap) ? "open" : "closed";
}

/** Each law's largest |force| over `frames` (the frames loaded: the run's
 *  once it is complete), 0 where none is known: the top of its colour's
 *  scale (jointspring.ts momentPeaks, the same rule). */
export function forcePeaks(n: number, frames: Iterable<{ force: readonly number[] } | undefined>): number[] {
  const out = new Array<number>(n).fill(0);
  for (const f of frames) {
    if (!f) continue;
    for (let k = 0; k < n; k++) {
      const v = Math.abs(f.force[k] ?? NaN);
      if (Number.isFinite(v) && v > out[k]!) out[k] = v;
    }
  }
  return out;
}

/** The share of its largest |force| a law holds at a frame, in [0, 1]
 *  (null: its force not known).  A peak at or under zero (no force known
 *  yet) reads as 0. */
export function forceShare(force: number | null | undefined, peak: number | null | undefined): number | null {
  if (typeof force !== "number" || !Number.isFinite(force)) return null;
  const p = typeof peak === "number" && Number.isFinite(peak) && peak > 0 ? peak : 0;
  return p > 0 ? Math.min(1, Math.abs(force) / p) : 0;
}

// ---- the profile ------------------------------------------------------------------------

const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const mul = (a: V3, s: number): V3 => [a[0] * s, a[1] * s, a[2] * s];
const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
function unit(a: V3 | null): V3 | null {
  if (!a) return null;
  const l = Math.hypot(a[0], a[1], a[2]);
  return l > 0 && Number.isFinite(l) ? mul(a, 1 / l) : null;
}

const TAU = 2 * Math.PI;
/** A period whose turn over it is within this of a whole number is taken
 *  as whole teeth (the scene's period is `2 pi / n` in float64, so `2 pi /
 *  P` misses `n` by a few ulps). */
export const WHOLE_TEETH_TOL = 1e-9;
/** The most points the profiles' copies of one law draw (a ratchet of fine
 *  teeth under a fine profile would otherwise multiply the server's cap
 *  by its tooth count): copies past it are not drawn (law.ts
 *  profileCopies; README.md says so). */
export const LAW_POINTS_MAX = 200_000;
/** A periodic table on a slide `body_a` (a rack) is drawn this many
 *  periods either side of the drawn one: a rack has no closing turn. */
export const LAW_SLIDE_REPEAT = 2;

/** The offsets in q_a (rad or m) of the drawn copies of a law's profile,
 *  the drawn period first (0): none more for a table without a period; a
 *  hinge `body_a`'s whole turn of teeth (`round(2 pi / P)` where whole,
 *  else `ceil`, the last overlapping the first) at -P, -2P, ...; a slide
 *  `body_a`'s `LAW_SLIDE_REPEAT` periods either side.  Capped so the
 *  copies' points stay within `LAW_POINTS_MAX`. */
export function profileCopies(period: number | null, slideA: boolean, points: number): number[] {
  if (period === null || !(period > 0) || !Number.isFinite(period)) return [0];
  const cap = Math.max(1, Math.floor(LAW_POINTS_MAX / Math.max(points, 1)));
  if (slideA) {
    const out = [0];
    for (let k = 1; k <= LAW_SLIDE_REPEAT && out.length + 2 <= cap; k++) out.push(-k * period, k * period);
    return out;
  }
  const turns = TAU / period;
  const n = Math.abs(turns - Math.round(turns)) <= WHOLE_TEETH_TOL * Math.max(1, turns) ? Math.round(turns) : Math.ceil(turns);
  const out: number[] = [];
  for (let k = 0; k < Math.min(Math.max(n, 1), cap); k++) out.push(-k * period);
  return out;
}

/** `p` turned by `angle` (rad, right-handed) about the line through `c`
 *  along the unit `k` (Rodrigues). */
export function turnAbout(p: V3, c: V3, k: V3, angle: number): V3 {
  const v = sub(p, c);
  const cs = Math.cos(angle);
  const sn = Math.sin(angle);
  const r = add(add(mul(v, cs), mul(cross(k, v), sn)), mul(k, dot(k, v) * (1 - cs)));
  return add(c, r);
}

/** A law's profile as the view draws it, in `body_a`'s own frame: the
 *  server's polyline and its periodic copies (`profileCopies`), each a
 *  polyline; a hinge `body_a`'s copies turned about its axis through its
 *  axis point, a slide's moved along its axis.  Empty where the answer
 *  gave no profile; the drawn period alone where it gave no axis. */
export function profileLines(law: Pick<LawInfo, "profile" | "period" | "axis" | "axis_point">, slideA: boolean): V3[][] {
  const pr = law.profile;
  if (!pr || pr.length < 2) return [];
  const k = law.axis;
  if (!k) return [pr];
  const c = law.axis_point ?? [0, 0, 0];
  return profileCopies(law.period, slideA, pr.length).map((off) => (off === 0 ? pr : pr.map((p) => (slideA ? add(p, mul(k, off)) : turnAbout(p, c, k, off)))));
}

/** The follower's point on `body_b`, in its frame: the law's `point`, its
 *  origin where it gives none. */
export function followerPoint(law: Pick<LawInfo, "point">): V3 {
  return law.point ?? [0, 0, 0];
}

/** A law at a frame in the world: its profile's lines (`profileLines`, in
 *  body_a's frame) placed by body_a's pose, so they turn with a hinge
 *  body_a about its axis and travel with a slide's along it, and the
 *  follower's point (`followerPoint`, in body_b's frame) placed by body_b's
 *  pose; null where either body has no pose (hidden, or not placed). */
export function lawAt(lines: readonly V3[][], law: Pick<LawInfo, "point">, poseA: BodyPose | null, poseB: BodyPose | null): { lines: V3[][]; point: V3 } | null {
  if (!poseA || !poseB) return null;
  return { lines: lines.map((line) => line.map((q) => endAt(q, poseA))), point: endAt(followerPoint(law), poseB) };
}

/** The follower's mark is a ball of this share of the scene's size in
 *  radius (contact.ts CONTACT_MARK_SCENE_FRACTION, a mark the size of a
 *  contact's at its largest). */
export const LAW_POINT_SCENE_FRACTION = 0.01;
/** The follower's mark is never less than this many pixels in radius on
 *  screen (contact.ts CONTACT_MIN_PX). */
export const LAW_POINT_MIN_PX = 4;

/** A law's follower mark's diameter (m) and whose (rung AN.10): the
 *  scene's `size`, else twice LAW_POINT_SCENE_FRACTION of the scene's size
 *  `sceneSize` (the rule's radius across). */
export function lawMarkSize(law: Pick<LawInfo, "sizes">, sceneSize: number): { value: number; from: SizeFrom } {
  const s = sceneSize > 0 && Number.isFinite(sceneSize) ? sceneSize : 1;
  return sizeOr(law.sizes?.size, 2 * LAW_POINT_SCENE_FRACTION * s);
}

/** A law's sizes in the read-out's one line (rung AN.10, readout.ts
 *  sizeWords): its follower's mark across, the scene's or the rule's. */
export function lawSizeWords(law: Pick<LawInfo, "sizes">, sceneSize: number, fmtLength: (m: number) => string): string | null {
  const m = lawMarkSize(law, sceneSize);
  return sizeWords([{ what: "follower's mark", value: `${fmtLength(m.value)} across`, from: m.from }]);
}

// ---- the words ------------------------------------------------------------------------------

/** A law's coordinate kinds: whether `body_a` and `body_b` are slides (a
 *  slide's or a screw's coordinate, m; a hinge's, rad). */
export interface LawKinds {
  slideA: boolean;
  slideB: boolean;
}

/** The units the words use (units.ts: the settings' force and torque). */
export interface LawFmt {
  force: (n: number) => string;
  torque: (n: number) => string;
}

const kindOf = (slide: boolean): "slide" | "hinge" => (slide ? "slide" : "hinge");
/** A coordinate in the settings' units: "12.5 mm" or "30 deg". */
export function coordWords(slide: boolean, v: number): string {
  const k = kindOf(slide);
  return `${fmtNumber(shownCoordinate(k, v), k)} ${coordinateUnit(k)}`;
}

/** The law's force in its unit: a force on a slide `body_b`, a moment on
 *  a hinge's. */
export function forceWords(slideB: boolean, v: number, fmt: LawFmt): string {
  return slideB ? fmt.force(v) : fmt.torque(v);
}

/** What it bounds, in words: "Pawl >= f(Wheel), linear, period 30 deg". */
export function relationWords(law: Pick<LawInfo, "body_a" | "body_b" | "sense" | "interp" | "period">, kinds: LawKinds): string {
  const parts = [`${law.body_b} ${law.sense} f(${law.body_a})`, law.interp];
  if (law.period !== null) parts.push(`period ${coordWords(kinds.slideA, law.period)}`);
  return parts.join(", ");
}

/** Its friction coefficient in words: "mu 0.2", "no friction". */
export function muWords(law: Pick<LawInfo, "mu">): string {
  if (law.mu === null) return "mu not known";
  return law.mu === 0 ? "no friction" : `mu ${Number(law.mu.toPrecision(3))}`;
}

/** A law's reading at a frame: its force, gap, friction and `body_a`'s
 *  coordinate in its table, null where not read (a scene alone, a frame
 *  not loaded). */
export interface LawReading {
  force: number | null;
  gap: number | null;
  friction: number | null;
  qa: number | null;
}

const known = (v: number | null): v is number => v !== null && Number.isFinite(v);

/** The tooltip of a law under the pointer: what it bounds and its
 *  friction; at the frame shown, its state and force, its gap and
 *  friction, and where `body_a` reads its table (the run's series); in a
 *  scene alone, what it holds. */
export function lawTip(law: LawInfo, r: LawReading, kinds: LawKinds, fmt: LawFmt, sizes: string | null = null): { name: string; lines: string[] } {
  const lines = [relationWords(law, kinds), muWords(law)];
  if (known(r.force) || known(r.gap)) {
    lines.push(`${stateWords(r.gap)}: force ${known(r.force) ? forceWords(kinds.slideB, r.force, fmt) : "-"}, gap ${known(r.gap) ? coordWords(kinds.slideB, r.gap) : "-"}`);
    lines.push(`friction ${known(r.friction) ? fmt.force(r.friction) : "-"}, ${law.body_a} at ${known(r.qa) ? coordWords(kinds.slideA, r.qa) : "-"} in its table`);
  } else lines.push("a force never pulling, zero while the follower is off its profile");
  // rung AN.10: its mark's size and whose (lawSizeWords), where the caller gives it
  if (sizes) lines.push(sizes);
  return { name: law.name, lines };
}

/** A law's row in Laws: its sense beside its name, what it bounds and how
 *  it is drawn in its title. */
export function lawWords(law: LawInfo, kinds: LawKinds): { detail: string; title: string } {
  return {
    detail: `${law.sense} f(${law.body_a})`,
    title: `${law.name}: ${relationWords(law, kinds)}, ${muWords(law)}; drawn as its profile on ${law.body_a}, turning with it, the follower's point on ${law.body_b}`,
  };
}

/** A law's read-out at a frame (the contact's peer): its force and state,
 *  gap and friction, each null where not read; its values the pinned
 *  frame's comparison takes (compare.ts elementCompareLines). */
export function lawReadout(law: LawInfo, o: { scene: boolean } & LawReading, kinds: LawKinds, fmt: LawFmt, sizes: string | null = null): ElementReadout {
  const none = o.scene ? "none in a scene alone (open its run to see it)" : "- (not loaded yet)";
  const f = known(o.force) ? o.force : null;
  const g = known(o.gap) ? o.gap : null;
  const fr = known(o.friction) ? o.friction : null;
  const fmtF = (v: number): string => forceWords(kinds.slideB, v, fmt);
  const fmtG = (v: number): string => coordWords(kinds.slideB, v);
  const lines = [
    `force: ${f === null ? none : `${fmtF(f)}${g === null ? "" : `, ${stateWords(g)}`}`}`,
    `gap: ${g === null ? none : fmtG(g)}`,
    `friction: ${fr === null ? none : fmt.force(fr)}`,
    `${relationWords(law, kinds)}, ${muWords(law)}`,
  ];
  const values: ElementValue[] = [
    { label: "force", value: f, fmt: fmtF },
    { label: "gap", value: g, fmt: fmtG },
    { label: "friction", value: fr, fmt: fmt.force },
  ];
  // rung AN.10: its mark's size and whose, where the caller gives it
  if (sizes) lines.push(sizes);
  return { title: `${law.name} (law)`, lines, values };
}

/** The law an event names by its `law` value (`law_open`, `law_close`,
 *  `law_past`, rung Z.5), as an index into `names`, or -1. */
export function lawOfEvent(values: Record<string, unknown> | undefined, names: readonly string[]): number {
  const s = values?.law;
  return typeof s === "string" ? names.indexOf(s) : -1;
}

/** The laws on a body at a frame, as its read-out lists its stops and
 *  contacts (readout.ts: "law NAME: force"; the contact's peer, a law a
 *  stop on body_b's coordinate): each law whose `body_a` or `body_b` is
 *  `body`, with its force at the frame (NaN where not read), `slideB` its
 *  unit's and, read on body_a, body_b's name (`on`: the force is the one
 *  on b's coordinate).  `seriesIndex(k)` is law k's place in the frame's
 *  series (-1: not in it); `kinds(k)` its bodies' kinds. */
export function bodyLaws(
  body: string,
  laws: readonly Pick<LawInfo, "name" | "body_a" | "body_b">[],
  seriesIndex: (k: number) => number,
  kinds: (k: number) => LawKinds,
  frame: { force: ArrayLike<number> } | null | undefined,
): BodyLaw[] {
  const out: BodyLaw[] = [];
  laws.forEach((l, k) => {
    if (l.body_a !== body && l.body_b !== body) return;
    const i = seriesIndex(k);
    const v = i >= 0 ? frame?.force[i] : undefined;
    out.push({ name: l.name, force: typeof v === "number" ? v : NaN, slideB: kinds(k).slideB, on: l.body_b === body ? null : l.body_b });
  });
  return out;
}
