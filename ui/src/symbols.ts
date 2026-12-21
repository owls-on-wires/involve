// What the viewer draws by default, and what the scene and the View's
// symbols switches may say (rung AN.8, 2.0.0's item 4; the owner's
// decisions 3 and 11).  Pure: main.ts reads each element's `draw` from the
// server's answers (`/api/nodes?...&draw=1`), asks this module what each
// symbol's parts are, and hands the viewer the mask; the viewer only
// draws what the mask leaves on.
//
// The rule, one place.  A symbol is the viewer's drawing of an element the
// scene has no mesh for, or that it draws beside a mesh: a cord, a
// sheave, a spring's coil, a stop's block, a coupling's pitch circles.
// Each row of `SYMBOL_ROWS` is one such drawing, its default one of two:
//
// - "drawn": drawn unless the scene says `draw: false`.  A cord, a spring,
//   a force law, a pin and a slot are parts the scene has no mesh for; a
//   contact's mark carries the run's force; a law's follower point is a
//   point, never a part.
// - "meshless": drawn only where its body has no mesh or shape (decision
//   11: a box-and-cord ladder scene stays legible), unless the scene says.
//   A stop's block behind each face, a wrap's sheave, a drum's barrel, a
//   law's profile and a coupling's pitch circles draw a part the mesh
//   already shows, so on a meshed body they would overlap it (decision 3).
//
// The scene's `draw` overrides the default for its element, all its parts
// at once (a stop's two blocks, a coupling's two sides, a law's profile and
// point); a switch other than "as the scene says" overrides both for the
// session, every element of its kind.  The switches are never written to
// the scene.
//
// Rung AN.9 (2.0.0's item 4): a spring is drawn as the real spring, its
// `form`, so its row is one a form (and a damper), each reading the sizes
// spring.ts SPRING_FORM_SIZES lists, and changed by `form` as well as `draw`.
//
// Rung AN.10 (2.0.0's item 4): a coupling is drawn as its `kind`, so its
// row is one a kind (a gear pair's is the rule's on parallel axes and keeps
// the id `coupling`), each reading the sizes coupling.ts COUPLING_KIND_SIZES
// lists and changed by `kind` as well as `draw`; a slot's line, a law's
// point, a force law's damper and a contact's mark gain the sizes the scene
// may give them.
//
// Rung AN.11 (2.0.0's item 4): a load is drawn, an arrow at its point (its
// row `load`, its switch `loads`); and the table holds every element kind
// the format has, so a body (its mesh or shape, hidden by its own row's box,
// never a symbol) and a drive (not drawn: it moves its body) have a row each
// with no switch, `symbols.test.ts` holding the rows to the schema's lists.
//
// `docs/viewer.md`'s "What the scene controls" table is these rows, in
// their order: `symbols.test.ts` reads the page (`ui/README.md`'s "Using
// the viewer" section, copied there) and fails on a cell that differs.

import { COUPLING_KIND_SIZES } from "./coupling";
import { SPRING_FORM_SIZES, type DrawnForm } from "./spring";

/** One switch of the View's Symbols section: every element of its kind. */
export type SymbolKind = "cords" | "sheaves" | "springs" | "screws" | "couplings" | "pins" | "laws" | "forces" | "stops" | "contacts" | "loads";

/** A switch's three states: the scene's word and the defaults, every
 *  element drawn, none drawn. */
export type SymbolSetting = "scene" | "on" | "off";

/** A row's default (module header); "never" a drive's (rung AN.11): it
 *  moves its body and has nothing of its own to draw. */
export type SymbolDefault = "drawn" | "meshless" | "never";

/** One drawing of `docs/viewer.md`'s "What the scene controls". */
export interface SymbolRow {
  /** Its id, what main.ts asks a part's default by. */
  id: string;
  /** What is drawn, in the table's words. */
  element: string;
  /** The scene's list that holds the element. */
  list: string;
  /** Its default. */
  default: SymbolDefault;
  /** The scene's sizes it is drawn at (the rule's where the scene gives
   *  none); empty where its size is the run's or the rule's alone. */
  sizes: readonly string[];
  /** The switch it answers to; null: none (rung AN.11, a body and a drive:
   *  not symbols). */
  kind: SymbolKind | null;
  /** The sizes cell's words where they are not a list of the scene's
   *  fields (rung AN.11: a load's arrow, a drive's none). */
  sizesWords?: string;
  /** The scene's fields that change it: `draw`, a spring's `form` (rung
   *  AN.9) and a coupling's `kind` (rung AN.10); left out, `draw` alone;
   *  empty, none (a body, a drive: rung AN.11). */
  changedBy?: readonly string[];
}

/** A spring's row: one a form it may be drawn as, on a joint or between
 *  two points (rung AN.9), its sizes spring.ts SPRING_FORM_SIZES'. */
const springRow = (id: string, element: string, sizes: readonly string[]): SymbolRow => ({ id, element, list: "springs[]", default: "drawn", sizes, kind: "springs", changedBy: ["draw", "form"] });

/** A coupling's row: one a kind it may be drawn as (rung AN.10), its sizes
 *  coupling.ts COUPLING_KIND_SIZES'. */
const couplingRow = (id: string, element: string, sizes: readonly string[]): SymbolRow => ({ id, element, list: "couplings[]", default: "meshless", sizes, kind: "couplings", changedBy: ["draw", "kind"] });

export const SYMBOL_ROWS: readonly SymbolRow[] = [
  // rung AN.11: a body is drawn as its mesh or shape (else the rule's marks: glyphs.ts),
  // hidden by its own row's box in Bodies; a drive moves its body and draws nothing
  { id: "body", element: "a body's mesh or shape", list: "bodies[]", default: "drawn", sizes: ["mesh", "shape"], kind: null, changedBy: [] },
  { id: "drive", element: "a drive (it moves its body)", list: "drives[]", default: "never", sizes: [], sizesWords: "none", kind: null, changedBy: [] },
  { id: "cord", element: "a cord's spans", list: "cords[]", default: "drawn", sizes: ["diameter", "width"], kind: "cords" },
  { id: "sheave", element: "a wrap node's sheave", list: "cords[].nodes[]", default: "meshless", sizes: ["radius", "width"], kind: "sheaves" },
  { id: "barrel", element: "a drum node's barrel", list: "cords[].nodes[]", default: "meshless", sizes: ["radius", "length"], kind: "sheaves" },
  springRow("spring", "a spring's helical coil", SPRING_FORM_SIZES.points.helical),
  springRow("spring-leaf", "a spring's leaf", SPRING_FORM_SIZES.points.leaf),
  springRow("spring-strut", "a spring's strut", SPRING_FORM_SIZES.points.strut),
  springRow("joint-spring", "a joint spring's helical coil", SPRING_FORM_SIZES.joint.helical),
  springRow("joint-spring-spiral", "a joint spring's spiral", SPRING_FORM_SIZES.joint.spiral),
  springRow("joint-spring-leaf", "a joint spring's leaf", SPRING_FORM_SIZES.joint.leaf),
  springRow("joint-spring-strut", "a joint spring's strut", SPRING_FORM_SIZES.joint.strut),
  springRow("joint-spring-damper", "a joint spring's damper (stiffness 0, no form)", SPRING_FORM_SIZES.joint.damper),
  { id: "screw", element: "a screw's thread", list: "joints[]", default: "drawn", sizes: ["radius", "diameter"], kind: "screws" },
  couplingRow("coupling", "a gear pair's pitch circles", COUPLING_KIND_SIZES.gear),
  couplingRow("coupling-rack", "a rack's line and its pinion's circle", COUPLING_KIND_SIZES.rack),
  couplingRow("coupling-worm", "a worm's cylinder and its wheel's circle", COUPLING_KIND_SIZES.worm),
  couplingRow("coupling-bevel", "a bevel pair's pitch cones", COUPLING_KIND_SIZES.bevel),
  couplingRow("coupling-belt", "a belt's pulleys and its two spans", COUPLING_KIND_SIZES.belt),
  { id: "pin", element: "a pin", list: "pins[]", default: "drawn", sizes: ["diameter"], kind: "pins" },
  { id: "slot", element: "a slot's line and pin", list: "slots[]", default: "drawn", sizes: ["diameter", "length"], kind: "pins" },
  { id: "law-profile", element: "a law's profile", list: "laws[]", default: "meshless", sizes: [], kind: "laws" },
  { id: "law-point", element: "a law's follower point", list: "laws[]", default: "drawn", sizes: ["size"], kind: "laws" },
  { id: "force", element: "a force law's glyph", list: "forces[]", default: "drawn", sizes: ["size", "length"], kind: "forces" },
  { id: "stop", element: "a stop's blocks", list: "stops[]", default: "meshless", sizes: ["depth"], kind: "stops" },
  { id: "contact", element: "a contact's mark", list: "contacts[]", default: "drawn", sizes: ["size"], kind: "contacts" },
  // rung AN.11: its length its force's share of the run's largest load (loads.ts)
  { id: "load", element: "a load's arrow", list: "loads[]", default: "drawn", sizes: [], sizesWords: "the rule's, its length the force's share of the largest load's", kind: "loads" },
];

/** The row a spring drawn as `form` is drawn by (rung AN.9): `spring` or
 *  `joint-spring` for a coil, the form's own row otherwise. */
export function springRowId(onJoint: boolean, form: DrawnForm): string {
  const base = onJoint ? "joint-spring" : "spring";
  return form === "helical" ? base : `${base}-${form}`;
}

/** The switches in the View's Symbols section, in its order, with their
 *  labels. */
export const SYMBOL_KINDS: readonly { kind: SymbolKind; label: string }[] = [
  { kind: "cords", label: "cords" },
  { kind: "sheaves", label: "sheaves and barrels" },
  { kind: "springs", label: "springs" },
  { kind: "screws", label: "screws" },
  { kind: "couplings", label: "couplings" },
  { kind: "pins", label: "pins and slots" },
  { kind: "laws", label: "laws" },
  { kind: "forces", label: "force laws" },
  { kind: "stops", label: "stops" },
  { kind: "contacts", label: "contacts" },
  { kind: "loads", label: "loads" },
];

/** A switch's options: its value and its words. */
export const SYMBOL_SETTINGS: readonly { value: SymbolSetting; label: string }[] = [
  { value: "scene", label: "as the scene says" },
  { value: "on", label: "all drawn" },
  { value: "off", label: "none drawn" },
];

/** Every switch at "as the scene says": what a page opens with. */
export function sceneSettings(): Record<SymbolKind, SymbolSetting> {
  return Object.fromEntries(SYMBOL_KINDS.map(({ kind }) => [kind, "scene"])) as Record<SymbolKind, SymbolSetting>;
}

/** A switch's value as the app takes it: one of the three, else "scene". */
export function decodeSetting(v: unknown): SymbolSetting {
  return v === "on" || v === "off" ? v : "scene";
}

/** An answer's `draw` as the app takes it: `true` or `false`, null for
 *  anything else (left out by the scene, or by a server before it). */
export function decodeDraw(v: unknown): boolean | null {
  return typeof v === "boolean" ? v : null;
}

/** The row of `id`; an id this module does not have is a programming
 *  error, refused at once. */
export function symbolRow(id: string): SymbolRow {
  const row = SYMBOL_ROWS.find((r) => r.id === id);
  if (!row) throw new Error(`no symbol row ${id}`);
  return row;
}

/** One part of an element: the row it is drawn by, and the body whose mesh
 *  or shape a "meshless" row asks about (null: none, the world). */
export interface SymbolPart {
  row: string;
  body: number | null;
}

/** Whether each part of an element is drawn: the switch's word, else the
 *  scene's `draw` for the whole element, else each part's row's default
 *  (`onPart(i)`: body i has a mesh or a shape). */
export function symbolDrawn(parts: readonly SymbolPart[], draw: boolean | null, setting: SymbolSetting, onPart: (body: number) => boolean): boolean[] {
  if (setting !== "scene") return parts.map(() => setting === "on");
  if (draw !== null) return parts.map(() => draw);
  return parts.map((p) => {
    const d = symbolRow(p.row).default;
    return d === "drawn" || (d === "meshless" && (p.body === null || !onPart(p.body)));
  });
}

/** Each entry's `draw` in an answer's list, by name (`key` the list's,
 *  `name` the entry's naming field): what main.ts matches its parts by. */
export function drawsByName(answer: unknown, key: string, name = "name"): Map<string, boolean | null> {
  const out = new Map<string, boolean | null>();
  const list = answer !== null && typeof answer === "object" ? (answer as Record<string, unknown>)[key] : undefined;
  if (!Array.isArray(list)) return out;
  for (const e of list) {
    if (e === null || typeof e !== "object") continue;
    const n = (e as Record<string, unknown>)[name];
    if (typeof n === "string") out.set(n, decodeDraw((e as Record<string, unknown>).draw));
  }
  return out;
}

/** The kinds a scene has an element of (`counts`: each kind's count), in
 *  the Symbols section's order: the switches it shows. */
export function kindsPresent(counts: Partial<Record<SymbolKind, number>>): SymbolKind[] {
  return SYMBOL_KINDS.map(({ kind }) => kind).filter((k) => (counts[k] ?? 0) > 0);
}

/** What the viewer is told: each kind's elements, each element's parts
 *  drawn or not, in the viewer's own lists' order.  A kind or an element
 *  missing is drawn (a mask is only ever a narrowing). */
export interface SymbolMask {
  cords: boolean[];
  /** Each cord's nodes (a wrap's sheave, a drum's barrel). */
  nodes: boolean[][];
  springs: boolean[];
  jointSprings: boolean[];
  screws: boolean[];
  /** Each coupling's two sides, body_a's then body_b's. */
  couplings: [boolean, boolean][];
  /** Each pin and slot, in the viewer's one list. */
  pins: boolean[];
  /** Each law's profile and follower point. */
  laws: [boolean, boolean][];
  forces: boolean[];
  /** Each stop's two blocks, face a's then face b's. */
  stops: [boolean, boolean][];
  contacts: boolean[];
  /** Each load's arrow (rung AN.11). */
  loads: boolean[];
}

/** A mask that narrows nothing. */
export function noMask(): SymbolMask {
  return { cords: [], nodes: [], springs: [], jointSprings: [], screws: [], couplings: [], pins: [], laws: [], forces: [], stops: [], contacts: [], loads: [] };
}

/** Whether `mask`'s entry `k` (in a list of booleans) leaves it drawn. */
export function shown(list: readonly boolean[] | undefined, k: number): boolean {
  return list?.[k] !== false;
}
