// The Components panel's choices (rung AH.7, 1.23.0; the batch's item 4,
// the owner's ruling Q3 (a)): for every kind the panel lists, shown or
// hidden (each row's box, as since rung F.5), a colour for the session (a
// row's own, over the scene's and the viewer's), and one Settings choice,
// "Parts drawn: as the scene says / as the rule sizes", so a scene that
// gives its parts display fields can still be read as one without them.
// Labels: every row's controls are named by its element's name.
//
// Where the choices live.  The colours in the view's memory (viewmemory.ts:
// the tab's session storage, per run, as the hidden boxes are), "Parts
// drawn" in the settings (settings.ts: the browser's, as "Cable colours"
// is).  Never in the scene and never in a request: the solver, the check
// and the outputs see the scene the file holds (FreeCAD's split of a
// document's geometry from its view providers' colours, the notes' prior
// art).  The e2e test records every request and fails on one that carries
// a choice.
//
// Why a table of kinds.  1.6.0 drew a spring that the column listed
// nowhere (components.ts' header), so the column's kinds are found in the
// server's own answers; the choices are held to them the same way:
// `KIND_CHOICES` says, for every kind the answers report, which row
// carries its choices and which of its fields are the scene's sizes, and
// `choicesMissing` returns a kind the answers report that the table does
// not know: `partchoices.test.ts` fails on it, so a kind the panel misses
// fails.
//
// "As the rule sizes".  The scene's sizes reach the app as fields of the
// server's answers (`looks=1`'s springs, `joint_springs`' coil, `display=1`'s
// fields, rung AH.4); every drawing module draws the rule's size where a
// field is null (rungs AH.5, AH.6: "a scene without them looks as it does
// today").  So the rule's picture is the scene's answers with those
// fields null (`ruleSized`), decoded and drawn by the same code: nothing
// of the rule is written twice, and a scene without the fields draws the
// same either way.  The colours are not sizes and stay (the cables' are
// "Cable colours"' to say, and a row's own colour is this panel's).
//
// Plain data, no DOM (ground rule 10): main.ts builds the controls.

import { COLUMN_KINDS, type ColumnKind } from "./components";
import type { ColourUse } from "./theme";

/** "Parts drawn" (Settings, ruling Q3 (a)): each part at the sizes the
 *  scene gives it, or every one at the rule's. */
export type PartsDrawn = "scene" | "rule";

/** What the panel offers a kind the server's answers report. */
export interface KindChoices {
  /** The section whose rows carry its choices: its own, the one it is
   *  listed in (components.ts LISTED_IN), or its carrier's (CARRIED). */
  section: ColumnKind;
  /** Whether its elements are rows of their own (their own box, colour and
   *  label), or are shown, hidden and coloured with their carrier's row. */
  rows: "own" | "carrier";
  /** The scene's size fields of its entries, by the answer's own names,
   *  that "as the rule sizes" sets aside; empty for a kind whose size is
   *  its own kinematics' or its force's (a body's mesh, a contact's mark,
   *  a law's profile).  A body's `shape` is not one: it is the body's
   *  geometry where it has no mesh, and the rule keeps it as it keeps a
   *  mesh (goal-v1.23.1 item 11, rung AJ.12; partchoices.test.ts "keeps a
   *  body's shape"). */
  sizes: readonly string[];
}

/** Every kind of the server's answers (components.ts elementKinds' keys,
 *  `/api/run`'s and `/api/nodes`'s, `/api/nodes?forces=1`'s and
 *  `?stops=1`'s) and its choices.  The sizes are each kind's display
 *  fields (PROTOCOL.md "The display fields") and the springs' looks. */
export const KIND_CHOICES = {
  bodies: { section: "bodies", rows: "own", sizes: [] },
  // display=1: a tendon cord's width (rung AH.4), a flat belt's band
  cables: { section: "cables", rows: "own", sizes: ["width"] },
  // looks=1 (rung F.4): the coil's sizes
  springs: { section: "springs", rows: "own", sizes: ["diameter", "wire_diameter", "turns"] },
  // rung X.6: the coil's sizes, as the springs'
  joint_springs: { section: "springs", rows: "own", sizes: ["diameter", "wire_diameter", "turns"] },
  // rung AH.4: the gears' face width, teeth and radii as the scene gives
  // them (its `pitch_radius_a`/`_b`, the ratio's source, are not display
  // fields and stay: the rule draws from them as it always has)
  couplings: { section: "couplings", rows: "own", sizes: ["face_width", "teeth_a", "teeth_b", "drawn_radius_a", "drawn_radius_b"] },
  pins: { section: "pins", rows: "own", sizes: ["diameter"] },
  slots: { section: "pins", rows: "own", sizes: ["diameter"] },
  contacts: { section: "contacts", rows: "own", sizes: [] },
  laws: { section: "laws", rows: "own", sizes: [] },
  forces: { section: "forces", rows: "own", sizes: ["size"] },
  stops: { section: "stops", rows: "own", sizes: ["depth"] },
  // rung AN.11 (attempt 4): a load's arrow is sized by its force against
  // the run's largest load, never by a field of the scene's
  loads: { section: "loads", rows: "own", sizes: [] },
  // carried (components.ts CARRIED): a twisted segment by its cord, a
  // screw by its body (its thread's diameter, rung AH.4)
  twists: { section: "cables", rows: "carrier", sizes: [] },
  screws: { section: "bodies", rows: "carrier", sizes: ["diameter"] },
} as const satisfies Record<string, KindChoices>;
export type ChoiceKind = keyof typeof KIND_CHOICES;

/** The nodes of a cord's route that carry the scene's sizes (rung AH.4: a
 *  `wrap` node's sheave width, a `drum` node's barrel length): carried by
 *  their bodies' rows (the sheave is the body's glyph, glyphs.ts). */
export const NODE_SIZES: Readonly<Record<string, readonly string[]>> = { wrap: ["width"], drum: ["length"] };

/** The kind's choices, or null for one the table does not know. */
export function choicesOf(kind: string): KindChoices | null {
  return Object.hasOwn(KIND_CHOICES, kind) ? KIND_CHOICES[kind as ChoiceKind] : null;
}

/** The kinds `kinds` (components.ts elementKinds' answer: the server's)
 *  reports that the panel offers no choices for: none while the panel
 *  keeps up with the server. */
export function choicesMissing(kinds: ReadonlyMap<string, readonly string[]>): string[] {
  return [...kinds.keys()].filter((k) => choicesOf(k) === null);
}

/** Every size field of the table, by kind, then the nodes': the fields
 *  "as the rule sizes" sets aside. */
export function sizeFields(): { kind: string; fields: readonly string[] }[] {
  return [
    ...Object.entries(KIND_CHOICES).map(([kind, c]) => ({ kind, fields: c.sizes as readonly string[] })),
    ...Object.entries(NODE_SIZES).map(([type, fields]) => ({ kind: `node:${type}`, fields })),
  ];
}

/** An entry with `fields` null where it has them (a copy; the entry
 *  itself where it has none). */
function nulled(e: unknown, fields: readonly string[]): unknown {
  if (e === null || typeof e !== "object" || Array.isArray(e) || !fields.some((f) => Object.hasOwn(e, f))) return e;
  const out: Record<string, unknown> = { ...(e as Record<string, unknown>) };
  for (const f of fields) if (Object.hasOwn(out, f)) out[f] = null;
  return out;
}

/** A server answer (`/api/run`'s, `/api/nodes`', `?forces=1`'s,
 *  `?stops=1`'s) as "as the rule sizes" draws it: a copy with every size
 *  field of `KIND_CHOICES` null in each entry of its kind's list, and a
 *  cord's `wrap` and `drum` nodes' (`NODE_SIZES`); every other field, and
 *  an answer that is not an object, as it was.  Decoded by the same code
 *  as the scene's answer, so each part is drawn at the rule's size, as a
 *  scene that gives none is. */
export function ruleSized<T>(answer: T): T {
  if (answer === null || typeof answer !== "object" || Array.isArray(answer)) return answer;
  const out: Record<string, unknown> = { ...(answer as Record<string, unknown>) };
  for (const [key, v] of Object.entries(out)) {
    const c = choicesOf(key);
    if (!c || !Array.isArray(v)) continue;
    out[key] = v.map((e) => {
      let x = nulled(e, c.sizes);
      // a cord's route: its sheaves' and drums' sizes
      const nodes = (x as { nodes?: unknown } | null)?.nodes;
      if (key === "cables" && Array.isArray(nodes)) {
        x = { ...(x as Record<string, unknown>), nodes: nodes.map((n) => nulled(n, NODE_SIZES[(n as { type?: unknown } | null)?.type as string] ?? [])) };
      }
      return x;
    });
  }
  return out as T;
}

/** The answer as "Parts drawn" says to draw it. */
export function asDrawn<T>(answer: T, parts: PartsDrawn): T {
  return parts === "rule" ? ruleSized(answer) : answer;
}

// ---- a colour for the session, a row's own --------------------------------

/** The colours chosen, by section and element name ("#rrggbb"). */
export type ColourChoices = Partial<Record<ColumnKind, Record<string, string>>>;

const HEX = /^#[0-9a-f]{6}$/;

/** A colour as a choice takes it: "#rrggbb" in lower case (what an
 *  `<input type="color">` gives), else null. */
export function choiceColour(v: unknown): string | null {
  return typeof v === "string" && HEX.test(v.toLowerCase()) ? v.toLowerCase() : null;
}

/** `choices` with element `name` of section `kind` coloured `colour`
 *  (null: its own colour again); a new object, a section left out when it
 *  has none. */
export function withColour(choices: ColourChoices, kind: ColumnKind, name: string, colour: string | null): ColourChoices {
  const own: Record<string, string> = { ...(choices[kind] ?? {}) };
  const c = choiceColour(colour);
  if (c === null) delete own[name];
  else own[name] = c;
  const out: ColourChoices = { ...choices };
  if (Object.keys(own).length) out[kind] = own;
  else delete out[kind];
  return out;
}

/** How many colours are chosen. */
export function chosenCount(choices: ColourChoices): number {
  return COLUMN_KINDS.reduce((n, k) => n + Object.keys(choices[k] ?? {}).length, 0);
}

/** Each section's rows' chosen colours, by row index (null: none chosen),
 *  for the rows `names` lists (components.ts columnSections' names). */
export function rowColours(choices: ColourChoices, names: Readonly<Record<ColumnKind, readonly string[]>>): Record<ColumnKind, (string | null)[]> {
  const out = {} as Record<ColumnKind, (string | null)[]>;
  for (const k of COLUMN_KINDS) {
    const own = choices[k] ?? {};
    out[k] = names[k].map((n) => (Object.hasOwn(own, n) ? own[n]! : null));
  }
  return out;
}

/** A row's colour as drawn: its chosen one over what the scene and the
 *  viewer say (`use`). */
export function sessionUse(use: ColourUse, chosen: string | null | undefined): ColourUse {
  return chosen ? { colour: chosen, source: "session" } : use;
}

/** Every row's colour use (components.ts columnColours' answer) with the
 *  chosen ones over it. */
export function withSessionColours(uses: Record<ColumnKind, ColourUse[]>, rows: Record<ColumnKind, (string | null)[]>): Record<ColumnKind, ColourUse[]> {
  const out = {} as Record<ColumnKind, ColourUse[]>;
  for (const k of COLUMN_KINDS) out[k] = uses[k].map((u, i) => sessionUse(u, rows[k]?.[i]));
  return out;
}

/** The chosen colours as viewer.ts setColourOverrides takes them: the
 *  springs' rows split into the point springs' (the first `pointSprings`)
 *  and the joint springs' (rung X.7: listed after them). */
export interface ViewerColours {
  bodies: (string | null)[];
  cables: (string | null)[];
  springs: (string | null)[];
  jointSprings: (string | null)[];
  couplings: (string | null)[];
  pins: (string | null)[];
  contacts: (string | null)[];
  laws: (string | null)[];
  forces: (string | null)[];
  stops: (string | null)[];
  /** The loads' (attempt 4 of AN.11: a section of the choices). */
  loads: (string | null)[];
}

export function viewerColours(rows: Record<ColumnKind, (string | null)[]>, pointSprings: number): ViewerColours {
  return {
    bodies: rows.bodies,
    cables: rows.cables,
    springs: rows.springs.slice(0, pointSprings),
    jointSprings: rows.springs.slice(pointSprings),
    couplings: rows.couplings,
    pins: rows.pins,
    contacts: rows.contacts,
    laws: rows.laws,
    forces: rows.forces,
    stops: rows.stops,
    loads: rows.loads,
  };
}

/** The most colours the memory reads back (as MEMORY_NAMES bounds the
 *  hidden lists), and a name's longest. */
export const CHOICES_MAX = 4096;
const NAME_MAX = 1024;

/** The colours as the memory keeps them, read back field by field: a
 *  section the column has, a bounded name, a "#rrggbb"; null for anything
 *  else (another version's shape, a hand edit): no choice at all, never an
 *  error. */
export function readColourChoices(x: unknown): ColourChoices | null {
  if (x === null || typeof x !== "object" || Array.isArray(x)) return null;
  const out: ColourChoices = {};
  let n = 0;
  for (const [k, v] of Object.entries(x as Record<string, unknown>)) {
    if (!(COLUMN_KINDS as readonly string[]).includes(k) || v === null || typeof v !== "object" || Array.isArray(v)) return null;
    const own: Record<string, string> = {};
    for (const [name, c] of Object.entries(v as Record<string, unknown>)) {
      const col = choiceColour(c);
      if (name.length > NAME_MAX || col === null || ++n > CHOICES_MAX) return null;
      own[name] = col;
    }
    if (Object.keys(own).length) out[k as ColumnKind] = own;
  }
  return out;
}

/** The colours chosen among the rows a run has (a name the run does not
 *  have dropped: a memory of another version of the scene). */
export function choicesFor(choices: ColourChoices, names: Readonly<Record<ColumnKind, readonly string[]>>): ColourChoices {
  let out: ColourChoices = {};
  for (const k of COLUMN_KINDS) for (const [n, c] of Object.entries(choices[k] ?? {})) if (names[k].includes(n)) out = withColour(out, k, n, c);
  return out;
}

// ---- the labels ------------------------------------------------------------

/** A row's controls' names (a label where the kind has a name: every
 *  column kind's element has one, the scene's): its show box, its colour
 *  control and the colour's title. */
export function rowLabels(name: string, chosen: string | null): { show: string; colour: string; colourTitle: string } {
  return {
    show: `show ${name}`,
    colour: `colour of ${name} for this session`,
    colourTitle: chosen
      ? `${name} drawn in ${chosen} for this session; Reset colours in Components gives it its own again (the scene is not changed)`
      : `choose a colour for ${name} for this session (the scene is not changed)`,
  };
}

/** The Components pane's reset's words: how many colours it drops. */
export function resetWords(count: number): { text: string; title: string } {
  return {
    text: "Reset colours",
    title: count === 1 ? "give the one part coloured for this session its own colour again" : `give the ${count} parts coloured for this session their own colours again`,
  };
}

/** "Parts drawn"'s words (Settings' help, settings.ts). */
export const PARTS_DRAWN_HELP =
  "Each part at the sizes the scene gives it (a gear's radii and teeth, a sheave's width, a stop's depth, a spring's coil), or every part at the sizes the viewer's rule gives a scene that says none; the scene itself is not changed";
