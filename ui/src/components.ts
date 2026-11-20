// The side column "Components" (rung F.5, 1.7.0): a section a kind of
// element the server reports for a run, each with its count and a row an
// element, in the server's order.
//
// Why a module.  1.6.0 drew a spring and named it on hover, but the
// column, then "Bodies and cables", listed it nowhere: its two sections
// were written into index.html and main.ts, and nothing compared them with
// what the server reported (the goal's "Why it was missed").  Here the
// kinds the server reports are found in its own answers (`elementKinds`:
// every top-level array of named objects in `/api/run` and
// `/api/nodes?springs=1`), and the column is built from `COLUMN_KINDS`;
// `components.test.ts` and the e2e test `components.spec.ts` (the goal's
// test (a)) fail on a kind the answers report and the column does not list.
// A new kind (a damper, a torsion spring) joins `COLUMN_KINDS`, its
// section in index.html after the last, and its rows in main.ts, as the
// springs did (CONTRIBUTING, "Adding a capability", the viewer's peer
// rule).
//
// Plain data, no DOM: main.ts builds each row's elements from it (ground
// rule 10).

import type { SpringInfo } from "./api";
import { formatStiffness } from "./spring";
import { MARK_STEP, bodyColour, cableColour, lineMarkColour, springColour, type CableColouring, type ColourUse, type Palette } from "./theme";

/** The kinds the column lists, in its order: the field each comes from in
 *  the server's answers (`/api/run`'s `bodies` and `cables`,
 *  `/api/nodes?springs=1`'s `springs`). */
export const COLUMN_KINDS = ["bodies", "cables", "springs"] as const;
export type ColumnKind = (typeof COLUMN_KINDS)[number];

/** A section of the column: its kind, its title (the kind's key with its
 *  first letter raised: the e2e test finds it so), and its rows' names. */
export interface ColumnSection {
  kind: ColumnKind;
  title: string;
  names: string[];
}

/** A section's title: "springs" -> "Springs". */
export function sectionTitle(kind: string): string {
  return kind.charAt(0).toUpperCase() + kind.slice(1);
}

/** The kinds of element the server's answers report: every top-level
 *  array whose items are all objects with a string `name`, keyed by its
 *  field, with its names in order; in order of first appearance, a key met
 *  again (the cords, in both `/api/run` and `/api/nodes`) kept from its
 *  first answer.  An empty array is a kind with no element (a run with no
 *  spring still reports `springs: []`). */
export function elementKinds(answers: readonly unknown[]): Map<string, string[]> {
  const kinds = new Map<string, string[]>();
  for (const a of answers) {
    if (a === null || typeof a !== "object") continue;
    for (const [key, v] of Object.entries(a)) {
      if (kinds.has(key) || !Array.isArray(v)) continue;
      if (!v.every((x) => x !== null && typeof x === "object" && typeof (x as { name?: unknown }).name === "string")) continue;
      kinds.set(key, v.map((x) => (x as { name: string }).name));
    }
  }
  return kinds;
}

/** The column for a run: its bodies and cables (`/api/run`) and its
 *  springs (`/api/nodes?springs=1`; none from a server before rung E.3),
 *  a section each, in `COLUMN_KINDS`' order. */
export function columnSections(run: { bodies: readonly { name: string }[]; cables: readonly { name: string }[] }, springs: readonly { name: string }[]): ColumnSection[] {
  const of: Record<ColumnKind, readonly { name: string }[]> = { bodies: run.bodies, cables: run.cables, springs };
  return COLUMN_KINDS.map((kind) => ({ kind, title: sectionTitle(kind), names: of[kind].map((e) => e.name) }));
}

/** The kinds the answers report that the column does not list (none,
 *  while the column keeps up with the server). */
export function unlisted(kinds: Map<string, string[]>): string[] {
  const listed: readonly string[] = COLUMN_KINDS;
  return [...kinds.keys()].filter((k) => !listed.includes(k));
}

/** A spring's row: its detail beside the name (its stiffness, as the
 *  tooltip gives it) and its title (its ends, damping, rest length and
 *  travel, in the settings' units through `fmtLength`). */
export function springWords(s: SpringInfo, fmtLength: (m: number) => string): { detail: string; title: string } {
  const ends = `${s.body_a} to ${s.body_b ?? "the world"}`;
  const parts = [`spring from ${ends}`, `k ${formatStiffness(s.stiffness)}`];
  if (s.damping) parts.push(`c ${Number(s.damping.toPrecision(3))} N s/m`);
  if (s.rest_length !== null && isFinite(s.rest_length)) parts.push(`rest length ${fmtLength(s.rest_length)}`);
  if (s.min_length !== null || s.max_length !== null) {
    parts.push(`travel ${s.min_length !== null ? fmtLength(s.min_length) : "-"} to ${s.max_length !== null ? fmtLength(s.max_length) : "-"}`);
  }
  return { detail: `k ${formatStiffness(s.stiffness)}`, title: `${s.name}: ${parts.join(", ")}` };
}

/** The step the hovered spring's mix is searched in (springMarkColour). */
export const SPRING_MARK_STEP = MARK_STEP;

/** A hovered spring's colour (rung F.5): the palette's spring colour mixed
 *  away from the background (toward white on a dark one, black on a light
 *  one) by the least multiple of SPRING_MARK_STEP that sets it
 *  MIN_DELTA_E (CIEDE2000) from the spring's own colour, the palette's
 *  rule for two colours told apart (theme.ts).  Searched, not chosen: a
 *  fixed share toward the marked edges' grey, the first try, left it
 *  12 apart on the dark theme and 18 on the light (rung F.5's record), a
 *  mark a user could miss beside an unmarked coil.  "#rrggbb". */
export function springMarkColour(p: Palette, base: string = p.spring): string {
  // rung F.9: the search for any spring's colour (a scene's own among
  // them), and both ways where away from the background runs out
  return lineMarkColour(base, p);
}

/** The element marked as hovered: the one whose row the pointer (or the
 *  keyboard's focus) is on, else the one under the pointer in the view. */
export function hovered(row: number | null, view: number | null): number | null {
  return row ?? view;
}

/** Each row's colour as drawn and where it came from (rung F.9): a body's
 *  scene colour or its kind's, a cable's tension or scene colour (the
 *  route's grey where it has none; a scene alone, `routeOnly`, by the
 *  scene's whatever `by` says), a spring's scene colour or the viewer's.
 *  The column's swatch shows `colour` and its title says theme.ts's
 *  `colourWords`;
 *  the hover and the export say the same words. */
export function columnColours(
  run: { bodies: readonly { colour: string; color?: string | null }[]; cables: readonly { color?: string | null }[] },
  springs: readonly { color?: string | null }[],
  by: CableColouring,
  routeOnly: boolean,
  p: Palette,
): Record<ColumnKind, ColourUse[]> {
  return {
    bodies: run.bodies.map((b) => bodyColour(b)),
    cables: run.cables.map((c) => cableColour(c.color, by, routeOnly, p)),
    springs: springs.map((s) => springColour(s.color, p)),
  };
}

