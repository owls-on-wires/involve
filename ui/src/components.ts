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
// A kind carried by another (rung J.7, 1.9.0).  `/api/nodes?twists=1`
// reports the twisted segments, a list of named objects (`"sleeve:0"`), so
// they are a kind of the answers' as the springs are.  But a twisted
// segment is a segment of a cord, not an element of its own: everything a
// sleeve needs a cord already has (the batch's "Why"), so it is listed,
// shown, hidden and selected through its cord's row, as a sketch is under
// its feature in Onshape's and Fusion 360's browsers.  `CARRIED` names
// such a kind and the kind that carries it; `unlisted` counts it as listed
// when every one of its elements names (`cable`) a cord the answers list,
// and not otherwise, so a twist on a cord the column does not show still
// fails the column.  Its cord's row says it carries one (`twistWords`).
//
// A runner (rung K.8, 1.10.0) is carried by its cord too: it is a node of
// the cord's route (`/api/nodes`' `type: "runner"`), not a list of its own,
// so no kind of the answers names it; its cord's row counts its runners in
// its title (`twistWords`), and shows and hides them with the cord's tubes
// and line (`runnerShown`): the whole cord, runners included.
//
// A coupling (rung U.7, 1.12.0) is an element of its own, the spring's
// peer: `/api/nodes?couplings=1` reports `couplings`, a list of named
// objects, and the column lists it in a Couplings section after Springs,
// a row each with show and hide (`couplingWords` in coupling.ts says the
// row's words).
//
// Its section is written into index.html after the springs' (rung U.9;
// U.7, which could not change the page, laid it from the script), the
// springs' markup with its ids (`components.test.ts` holds the two to one
// shape, and the page's titles to `COMPONENTS_TITLE` and
// `COMPONENTS_ICON_TITLE`).
//
// A pin and a slot (rung W.7, 1.13.0) are elements of one section, the
// spring's peer: `/api/nodes?pins=1` reports `pins` and `slots`, two lists
// of named objects (each only in a scene with one of its kind), and the
// column lists both in a Pins section after the Couplings (so after
// Springs), the pins' rows first then the slots', a row each with show and
// hide (`pinWords` in pin.ts says the row's words).  So `slots` is a kind
// the answers report and the column lists in another kind's section
// (`LISTED_IN`): not carried (a slot names no pin), listed beside the pins.
//
// A screw and a joint spring (rung X.7, 1.14.0).  `/api/nodes?screws=1`
// reports `screws`, a list named by each screw's body: a screw is its
// body's joint, not an element of its own, so it is carried by its body's
// row (`CARRIED`, the field `name`): the body's row shows and hides its
// pitch line, and a click on the line chooses the body.  `/api/nodes?
// joint_springs=1` reports `joint_springs`, springs on a body's joint: the
// spring's peer, listed in the Springs section after the point springs'
// rows (`LISTED_IN`), a row each with show and hide (jointspring.ts says
// the row's words).
//
// A contact (rung Y.8, 1.15.0) is an element of its own, the spring's
// peer: `/api/nodes?contacts=1` reports `contacts`, a list of named
// objects (`[]` in a scene with none), and the column lists it in a
// Contacts section after the Pins, a row each with show and hide
// (contact.ts contactWords says the row's words).
//
// A law (rung Z.7, 1.16.0) is an element of its own, the contact's peer:
// `/api/nodes?laws=1` reports `laws`, a list of named objects (`[]` in a
// scene with none), and the column lists it in a Laws section after the
// Contacts, a row each with show and hide (law.ts lawWords says the row's
// words).
//
// A force law (rung AD.7, 1.20.0) is an element of its own, the spring's
// peer: `/api/nodes?forces=1` reports `forces`, a list of named objects
// (`[]` in a scene with none), and the column lists it in a Force laws
// section after the Laws, a row each with show and hide (forcelaw.ts
// forceWords says the row's words).  Its title is "Force laws", not the
// key's "Forces" (`SECTION_TITLES`): the read-out says "forces" of a body's
// drives and stops, and the section lists laws of force between points.
//
// A stop (rung AH.1, 1.23.0) is an element of its own, the contact's
// peer: `/api/nodes?stops=1` reports `stops`, a list of named objects
// (`[]` in a scene with none; each named as the run names it,
// `A.fa|B.fb`), and the column lists it in a Stops section after the Force
// laws, a row each with show and hide (stop.ts stopWords says the row's
// words).  Its section is not written into index.html, as the couplings'
// was not at first (rung U.7): the rung that draws it (AH.1) may change
// `ui/src/**` and not the page, so its markup is `stopSectionHtml` below,
// the Force laws' section's shape with its ids, laid after it by main.ts
// before anything is wired (`components.test.ts` holds it to the page's
// Springs section, so the two stay one shape).  Before 1.23.0 a stop had no drawing and no row: its force was
// read out only in each of its bodies' read-outs.
//
// A load (rung AN.11, 2.0.0's item 4) is an element of its own, the stop's
// peer: `/api/nodes?loads=1` reports `loads`, a list of named objects
// (`[]` in a scene with none; each named by its place, `load 1`), and the
// column lists it in a Loads section after the Stops, a row each with show
// and hide, its colour picker and its name choosing it (loads.ts loadWords
// says the row's words; its markup loadSectionHtml, as the stops').
//
// A belt (rung AB.7, 1.18.0) is a cord, its peer the cable: `/api/run`
// lists it in `cables`, so its row is a cable's, in Cables, shown, hidden
// and chosen as a cable's.  It is no kind of its own (no list of the
// answers names it): the summary's `closed: true` (rung AB.6) says it is
// closed, and its row says so (`beltWords`: "belt" beside its peak, and
// in its title the pulleys it runs over, the toothed ones named, and that
// it has no end).
//
// Plain data, no DOM: main.ts builds each row's elements from it (ground
// rule 10).

import type { NodeInfo, SpringInfo } from "./api";
import { drawnForm, formLooks, formatStiffness, type DrawnForm } from "./spring";
import type { RunnerInfo } from "./runner";
import type { TwistInfo } from "./twist";
import { MARK_STEP, bodyColour, cableColour, contactColour, couplingColour, forceLawColour, lawColour, jointSpringColour, lineMarkColour, loadColour, pinColour, springColour, stopColour, type CableColouring, type ColourUse, type Palette } from "./theme";
import { jointOf, jointWords, markWords, type JointInfo } from "./coords";

/** The kinds the column lists, in its order: the field each comes from in
 *  the server's answers (`/api/run`'s `bodies` and `cables`,
 *  `/api/nodes?springs=1`'s `springs`, `/api/nodes?couplings=1`'s
 *  `couplings` since rung U.7, `/api/nodes?pins=1`'s `pins` since rung W.7,
 *  with its `slots` in the same section: `LISTED_IN`). */
export const COLUMN_KINDS = ["bodies", "cables", "springs", "couplings", "pins", "contacts", "laws", "forces", "stops", "loads"] as const;
export type ColumnKind = (typeof COLUMN_KINDS)[number];

/** The kinds the answers report that the column lists in another kind's
 *  section, after its own rows (rung W.7: the slots in the Pins section,
 *  after the pins). */
export const LISTED_IN = { slots: "pins", joint_springs: "springs" } as const satisfies Record<string, ColumnKind>;

/** The section `kind`'s elements are rows of, other than its own, or null. */
export function listedIn(kind: string): ColumnKind | null {
  return Object.hasOwn(LISTED_IN, kind) ? LISTED_IN[kind as keyof typeof LISTED_IN] : null;
}

/** A section of the column: its kind, its title (the kind's key with its
 *  first letter raised: the e2e test finds it so), and its rows' names. */
export interface ColumnSection {
  kind: ColumnKind;
  title: string;
  names: string[];
}

/** The sections whose title is not their key's first letter raised (rung
 *  AD.7: `forces`, "Force laws"). */
export const SECTION_TITLES: Readonly<Record<string, string>> = { forces: "Force laws" };

/** A section's title: "springs" -> "Springs"; one `SECTION_TITLES` names,
 *  its own. */
export function sectionTitle(kind: string): string {
  return SECTION_TITLES[kind] ?? kind.charAt(0).toUpperCase() + kind.slice(1);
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

/** The column for a run: its bodies and cables (`/api/run`), its
 *  springs (`/api/nodes?springs=1`; none from a server before rung E.3)
 *  and its couplings (`/api/nodes?couplings=1`; none from a server before
 *  rung U.6) and its pins and slots (`/api/nodes?pins=1`, pin.ts pinsOf:
 *  the pins then the slots; none from a server before rung W.6), a
 *  section each, in `COLUMN_KINDS`' order. */
export function columnSections(
  run: { bodies: readonly { name: string }[]; cables: readonly { name: string }[] },
  springs: readonly { name: string }[],
  couplings: readonly { name: string }[] = [],
  pins: readonly { name: string }[] = [],
  jointSprings: readonly { name: string }[] = [],
  contacts: readonly { name: string }[] = [],
  laws: readonly { name: string }[] = [],
  forces: readonly { name: string }[] = [],
  stops: readonly { name: string }[] = [],
  loads: readonly { name: string }[] = [],
): ColumnSection[] {
  // rung X.7: the joint springs listed in Springs, after the point springs
  const of: Record<ColumnKind, readonly { name: string }[]> = { bodies: run.bodies, cables: run.cables, springs: [...springs, ...jointSprings], couplings, pins, contacts, laws, forces, stops, loads };
  return COLUMN_KINDS.map((kind) => ({ kind, title: sectionTitle(kind), names: of[kind].map((e) => e.name) }));
}

/** The kinds the column lists through another's rows (rung J.7): each
 *  one's carrier, and the field of its elements naming the carrier's
 *  element.  A twisted segment is its cord's (`cable`, the cord's name). */
export const CARRIED = { twists: { by: "cables", field: "cable" }, screws: { by: "bodies", field: "name" } } as const satisfies Record<string, { by: ColumnKind; field: string }>;
export type CarriedKind = keyof typeof CARRIED;

/** The kind that carries `kind` in the column, or null: one it lists in a
 *  section of its own, or none it knows. */
export function carriedBy(kind: string): ColumnKind | null {
  return Object.hasOwn(CARRIED, kind) ? CARRIED[kind as CarriedKind].by : null;
}

/** For each element of a carried kind in `answers` (`CARRIED`), the name
 *  of the element carrying it (its field's), in the answer's order; the
 *  kinds keyed as `elementKinds` keys them.  An element without the field
 *  (a string) has "" there, which names no carrier. */
export function carriers(answers: readonly unknown[]): Map<string, string[]> {
  const out = new Map<string, string[]>();
  for (const a of answers) {
    if (a === null || typeof a !== "object") continue;
    for (const [key, v] of Object.entries(a)) {
      if (out.has(key) || !Object.hasOwn(CARRIED, key) || !Array.isArray(v)) continue;
      const field = CARRIED[key as CarriedKind].field;
      out.set(key, v.map((x) => (x !== null && typeof x === "object" && typeof (x as Record<string, unknown>)[field] === "string" ? ((x as Record<string, unknown>)[field] as string) : "")));
    }
  }
  return out;
}

/** The kinds the answers report that the column does not list (none,
 *  while the column keeps up with the server).  A carried kind (`CARRIED`)
 *  is listed when every one of its elements names an element of its
 *  carrier's kind the answers report (`carried`: `carriers`' answer; a
 *  carried kind with no element is listed). */
export function unlisted(kinds: Map<string, string[]>, carried: Map<string, string[]> = new Map()): string[] {
  const listed: readonly string[] = COLUMN_KINDS;
  return [...kinds.keys()].filter((k) => {
    if (listed.includes(k) || listedIn(k) !== null) return false;
    const by = carriedBy(k);
    if (by === null) return true;
    // every element named with its carrier, each carrier one the answers list
    const names = kinds.get(by) ?? [];
    const c = carried.get(k) ?? [];
    return c.length !== (kinds.get(k)?.length ?? 0) || !c.every((n) => names.includes(n));
  });
}

/** The bodies whose rows carry a joint's mark (rung AC.9, 1.19.0): each
 *  body of more than one coordinate but a free one (coords.ts jointOf; a
 *  free body is drawn as itself, no mark), by its index, the row that
 *  shows and hides its mark as a screw's body's row shows its pitch line
 *  (`CARRIED`'s rule, for a mark the summary gives rather than an answer
 *  of /api/nodes). */
export function jointRows(bodies: readonly { joint?: unknown }[]): number[] {
  const out: number[] = [];
  bodies.forEach((b, i) => {
    const j = jointOf(b);
    if (j && j.kind !== "free") out.push(i);
  });
  return out;
}

/** Whether a joint's mark is drawn, its body's row's box being
 *  `bodyVisible[body]` (undefined: shown): with its body, as the body's
 *  row says. */
export function jointMarkShown(body: number, bodyVisible: readonly (boolean | undefined)[]): boolean {
  return bodyVisible[body] !== false;
}

/** What a body of several coordinates' row adds to its title: what its
 *  joint is and how it is drawn (coords.ts jointWords, markWords). */
export function jointRowWords(j: JointInfo): string {
  return `${jointWords(j)}; ${markWords(j)}`;
}

/** The twisted segments a cord carries (rung J.7), by their index in
 *  `/api/nodes?twists=1`'s list. */
export function twistsOf(twists: readonly Pick<TwistInfo, "cable_index">[], cable: number): number[] {
  const out: number[] = [];
  twists.forEach((t, k) => {
    if (t.cable_index === cable) out.push(k);
  });
  return out;
}

/** Whether a twisted segment is drawn (rung J.7): exactly when its cord
 *  is shown, its tube hidden and shown with its cord's row (viewer.ts
 *  layTwists draws none for a hidden cord). */
export function twistShown(t: Pick<TwistInfo, "cable_index">, cableVisible: readonly (boolean | undefined)[]): boolean {
  return cableVisible[t.cable_index] !== false;
}

/** The runners a cord carries (rung K.8), by their index in runner.ts
 *  `runnersOf`'s list. */
export function cordRunners(runners: readonly Pick<RunnerInfo, "cable_index">[], cable: number): number[] {
  const out: number[] = [];
  runners.forEach((r, k) => {
    if (r.cable_index === cable) out.push(k);
  });
  return out;
}

/** Whether a runner is drawn (rung K.8): exactly when its cord is shown,
 *  its collar hidden and shown with its cord's row, as the cord's tubes
 *  are (`twistShown`; viewer.ts layRunners). */
export function runnerShown(r: Pick<RunnerInfo, "cable_index">, cableVisible: readonly (boolean | undefined)[]): boolean {
  return cableVisible[r.cable_index] !== false;
}

/** What a cord's row says of the twisted segments it carries (rung J.7):
 *  its detail beside the name ("twisted", after its peak and limit) and a
 *  sentence for its title, each segment's surface and laid turns in the
 *  settings' units ("twisted segment 0: 5 turns at radius 10 mm about
 *  Ring's axis, drawn as a tube"), and since rung K.8 its runners ("3
 *  runners on CoreRough's guide sleeve, laid at 100, 200 and 300 mm, drawn
 *  as collars where the solve puts them"); empty for a cord with none. */
export function twistWords(twists: readonly TwistInfo[], fmtLength: (m: number) => string, runners: readonly RunnerInfo[] = []): { detail: string; title: string } {
  if (!twists.length) return { detail: "", title: "" };
  const each = twists.map((t) => `twisted segment ${t.segment}: ${Number(t.turns.toPrecision(4))} ${Math.abs(t.turns) === 1 ? "turn" : "turns"} laid at radius ${fmtLength(t.radius)} about ${t.body}'s axis, drawn as a tube`);
  if (runners.length) {
    const r0 = runners[0]!;
    const at = runners.map((r) => fmtLength(r.z));
    const list = at.length === 1 ? at[0]! : `${at.slice(0, -1).join(", ")} and ${at[at.length - 1]!}`;
    each.push(`${runners.length} ${runners.length === 1 ? "runner" : "runners"} on ${r0.body}'s guide ${r0.guide.name}, laid at ${list}, drawn as ${runners.length === 1 ? "a collar" : "collars"} where the solve puts them`);
  }
  return { detail: runners.length ? "sleeve" : "twisted", title: each.join("; ") };
}

/** A list in words: "a", "a and b", "a, b and c". */
function listWords(xs: readonly string[]): string {
  return xs.length < 2 ? (xs[0] ?? "") : `${xs.slice(0, -1).join(", ")} and ${xs[xs.length - 1]!}`;
}

/** What a cord's row says of a belt (rung AB.7, 1.18.0): "belt" beside its
 *  name, and for its title the closed route's pulleys (its wraps, by
 *  their bodies, the toothed ones named) and vias, and that it has no end
 *  ("a belt: a closed cord over 2 pulleys, SmallSlip and LargeSlip, with
 *  no end"); empty for an open cord.  `nodes` is the cord's route
 *  (`/api/nodes`), null where it is not known (a sketch). */
export function beltWords(c: { closed?: boolean }, nodes: readonly NodeInfo[] | null): { detail: string; title: string } {
  if (c.closed !== true) return { detail: "", title: "" };
  const route = nodes ?? [];
  const wraps = route.filter((n) => n.type === "wrap");
  const vias = route.filter((n) => n.type === "via").length;
  const toothed = wraps.filter((n) => n.teeth === true).map((n) => n.body);
  const over: string[] = [];
  if (wraps.length) over.push(`${wraps.length} ${wraps.length === 1 ? "pulley" : "pulleys"}, ${listWords(wraps.map((n) => n.body))}`);
  if (vias) over.push(`${vias} ${vias === 1 ? "via" : "vias"}`);
  const parts = [`a belt: a closed cord${over.length ? ` over ${over.join(" and ")}` : ""}`];
  if (toothed.length) parts.push(`toothed on ${listWords(toothed)} (no slip there)`);
  parts.push("with no end");
  return { detail: "belt", title: parts.join(", ") };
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
  // rung AN.10: its drawn form, as a joint spring's row says its own (AN.9's verifier's note 3)
  parts.push(`drawn as ${SPRING_FORM_WORDS[drawnForm(formLooks(s), false, s.stiffness)]}`);
  return { detail: `k ${formatStiffness(s.stiffness)}`, title: `${s.name}: ${parts.join(", ")}` };
}

/** What a spring between two points is drawn as, in its row's title (a
 *  spiral there is drawn as a coil, spring.ts drawnForm; a damper is a
 *  joint spring's alone). */
const SPRING_FORM_WORDS: Record<DrawnForm, string> = {
  helical: "a coil between its ends",
  spiral: "a coil between its ends",
  leaf: "a leaf between its ends",
  strut: "a strut, its barrel from its first end",
  damper: "a damper between its ends",
};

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
  couplings: readonly unknown[] = [],
  pins: readonly unknown[] = [],
  jointSprings: readonly { color?: string | null }[] = [],
  contacts: readonly unknown[] = [],
  laws: readonly unknown[] = [],
  forces: readonly { color?: string | null }[] = [],
  stops: readonly unknown[] = [],
  loads: readonly { color?: string | null }[] = [],
): Record<ColumnKind, ColourUse[]> {
  return {
    bodies: run.bodies.map((b) => bodyColour(b)),
    cables: run.cables.map((c) => cableColour(c.color, by, routeOnly, p)),
    // rung X.7: the joint springs' rows after the point springs', each
    // coloured by its moment in a run (routeOnly: a scene alone, no moment)
    springs: [...springs.map((s) => springColour(s.color, p)), ...jointSprings.map((js) => jointSpringColour(js.color, !routeOnly, p))],
    // rung U.7: the viewer's brass; rung AH.5: the scene's `color` where it
    // gives one (its display field)
    couplings: couplings.map((c) => couplingColour(p, (c as { display?: { color?: string | null } } | null)?.display?.color)),
    // rung W.7: the viewer's (a pin has no `color` in the scene)
    pins: pins.map(() => pinColour(p)),
    // rung Y.8: on the ramp at its normal force; rung AH.6: the scene's
    // `color` where it gives one
    contacts: contacts.map((c) => contactColour((c as { display?: { color?: string | null } } | null)?.display?.color)),
    // rung Z.7: on the ramp at its force in a run, the coupling's colour in
    // a scene alone (a law has no `color`)
    laws: laws.map(() => lawColour(!routeOnly, p)),
    // rung AD.7: its kind's, the server's (the spring's peer: a spring's is
    // the scene's), in a run and a scene alone alike
    // rung AH.6: the scene's own `color` before its kind's
    forces: forces.map((f) => forceLawColour(f.color, p, (f as { display?: { color?: string | null } }).display?.color)),
    // rung AH.1: on the ramp at its force in a run, the viewer's grey in a
    // scene alone; rung AH.6: the scene's `color` where it gives one
    stops: stops.map((st) => stopColour(!routeOnly, p, (st as { display?: { color?: string | null } } | null)?.display?.color)),
    // rung AN.11: the scene's `color` (loads.ts LoadInfo's own field), else
    // the loads' colour, in a run and a scene alone alike
    loads: loads.map((l) => loadColour(p, l.color)),
  };
}


/** The Components pane's heading's title, the couplings listed (rung
 *  U.7; index.html's own since rung U.9, held to it by
 *  components.test.ts), the pins (rung W.7), the contacts (rung Y.8) and
 *  the laws (rung Z.7) and the force laws (rung AD.7) and the stops (rung
 *  AH.1: set by main.ts at start, the page's own naming the force laws
 *  last, `PAGE_COMPONENTS_TITLE`) and the loads (rung AN.11). */
export const COMPONENTS_TITLE = "the run's bodies, cables, springs, couplings, pins, contacts, laws, force laws, stops and loads";
/** index.html's own Components titles (the heading's and the icon's), as
 *  rung AD.7 wrote them; main.ts sets `COMPONENTS_TITLE` and VIEW_EL
 *  `COMPONENTS_ICON_TITLE` over them (rung AH.1, which may not change the
 *  page; components.test.ts holds both pairs to each other). */
export const PAGE_COMPONENTS_TITLE = "the run's bodies, cables, springs, couplings, pins, contacts, laws and force laws";
export const PAGE_COMPONENTS_ICON_TITLE = "Components: bodies, cables, springs, couplings, pins, contacts, laws, force laws";

/** The Stops section's markup (rung AH.1): index.html's Springs section,
 *  its ids and title the stops', laid after the Force laws' section by
 *  main.ts before the sections' heads are wired (so it folds as theirs
 *  do).  Its ids are `kindSection("stop")`'s. */
export function stopSectionHtml(): string {
  return (
    '<div class="section">' +
    '<h3 class="section-title"><button id="secStops" class="section-head" aria-expanded="true" aria-controls="stopList">' +
    '<svg class="chev" aria-hidden="true"><use href="#i-chev-right"/></svg><span>Stops</span><span id="stopCount" class="section-count"></span></button></h3>' +
    '<div id="stopList" class="section-body"></div>' +
    "</div>"
  );
}

/** The Components icon's title (main.ts' VIEW_EL). */
export const COMPONENTS_ICON_TITLE = "Components: bodies, cables, springs, couplings, pins, contacts, laws, force laws, stops, loads";
