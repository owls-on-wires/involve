// The settings (rung N.7): one panel, remembered per browser, each with a
// reset.  Pure: what there is to set, its choices and default, reading a
// stored copy back (anything unknown or garbled is the default, never an
// error), and what "system" means for the theme and for motion; main.ts
// draws the panel from SETTING_FIELDS and applies the values.
//
// The list is 1.1.0's (N.7, owner item 11's default) with the audit's
// one addition, the defaults the controls open with (the U-7 ruling:
// speed, cord width, mesh detail, edges; rung F.9 added the cables'
// colouring beside them, a View control as they are), and nothing else: each is a
// thing someone would change - a light room, a small or a large screen, a
// shop that works in inches, a slow machine (mesh detail), a reader who
// gets seasick (reduced motion).  It is not a place for every control:
// the section, the camera and what is hidden stay where they are and are
// not remembered (the U-7 ruling).
//
// Storage.  localStorage, which a browser may refuse (a private window, a
// sandboxed frame, storage switched off: reading it then throws).  Every
// read and write is guarded; with no storage the settings hold for the
// page's life and the app works as it would on a first visit.

import { CAMERA_SCHEMES, bindingsText, touchText, type MouseScheme } from "./keys";
import type { CableColouring } from "./theme";
import { PARTS_DRAWN_HELP, type PartsDrawn } from "./partchoices";

/** Where the settings are kept (one JSON object). */
export const SETTINGS_KEY = "involve.settings";

export type ThemeChoice = "system" | "light" | "dark";
export type MotionChoice = "system" | "reduce" | "full";

/** The width control's steps (the View's slider and this setting): the
 *  cables and the springs' wire drawn this many times their diameter. */
export const CORD_WIDTHS = ["1", "1.5", "2", "3", "4", "6", "8"];

/** What the width control reads (rung F.7: an explicit "drawn N× its
 *  diameter", 1× by default, since every cable and spring is drawn at its
 *  true size; until then "Nx", over a 3 px floor). */
export function widthLabel(v: string | number): string {
  return `drawn ${Number(Number(v).toPrecision(3))}× its diameter`;
}

/** What the cables' colouring does, in a sentence (the setting's and the
 *  View control's title, rung F.9). */
export const CABLE_COLOURING_HELP =
  "Cables coloured by their tension (each at its largest now), or in the scene's colours, the route's grey where the scene gives a cable none; a scene alone, with no tension to show, is drawn in the scene's colours";

export interface Settings {
  theme: ThemeChoice;
  /** The interface's typeface: a stack of faces every system has (the
   *  binary serves the app offline: no web fonts are fetched). */
  font: "system" | "neutral" | "serif";
  /** The interface's text size, in percent of the standard. */
  textSize: "90" | "100" | "115" | "130";
  /** Numbers in the interface's face with tabular figures, or in a
   *  monospaced face. */
  numbers: "tabular" | "mono";
  lengthUnit: "mm" | "m" | "in";
  forceUnit: "auto" | "N" | "lbf";
  timeUnit: "auto" | "s" | "ms";
  /** Digits more (or fewer) than the standard, each kind its own. */
  lengthDigits: "-1" | "0" | "1" | "2";
  forceDigits: "-1" | "0" | "1" | "2";
  timeDigits: "-1" | "0" | "1" | "2";
  /** The playback speed a run opens with: "fit" is the one that makes it
   *  last about eight seconds (playback.ts, defaultSpeed); else an index
   *  into SPEEDS. */
  speed: string;
  cordWidth: string;
  /** Index into the mesh detail menu (main.ts's DETAIL_FRACTIONS). */
  detail: "0" | "1" | "2";
  edges: "on" | "off";
  /** How a run's cables open coloured (rung F.9, the View's "colour
   *  cables by"): by their tension, a run's main reading, or by the
   *  scene's colours (the route's grey where a cable has none). */
  cableColours: CableColouring;
  /** Whether each part is drawn at the sizes the scene gives it or at the
   *  viewer's rule's (rung AH.7, the owner's ruling Q3 (a): beside "Cable
   *  colours" and kept as it is; partchoices.ts ruleSized). */
  partsDrawn: PartsDrawn;
  /** The world's direction drawn up the screen: against gravity (the
   *  scene's own up), or a world axis whatever gravity says. */
  up: "gravity" | "z" | "y" | "x";
  grid: "on" | "off";
  /** How the mouse moves the 3-D view (rung B.3, keys.ts's table): the
   *  bindings 1.4.1 had, or Fusion 360's. */
  mouse: MouseScheme;
  motion: MotionChoice;
}

export type SettingId = keyof Settings;

export interface SettingField {
  id: SettingId;
  /** Its label in the panel. */
  label: string;
  /** What it does, in a sentence (the control's title). */
  help: string;
  /** The panel's group it is shown under. */
  group: "Appearance" | "Units" | "Controls open with" | "View";
  options: { value: string; label: string }[];
}

const opts = (pairs: [string, string][]): { value: string; label: string }[] => pairs.map(([value, label]) => ({ value, label }));

/** The playback speeds' labels, in SPEEDS's order (passed in, so this
 *  module does not import the timeline's). */
export function settingFields(speedLabels: readonly string[], detailLabels: readonly string[]): SettingField[] {
  const digits = opts([["-1", "fewer"], ["0", "standard"], ["1", "more"], ["2", "most"]]);
  return [
    { id: "theme", group: "Appearance", label: "Theme", help: "Light or dark; System follows the system's choice (in VS Code, the editor's theme)", options: opts([["system", "System"], ["light", "Light"], ["dark", "Dark"]]) },
    { id: "font", group: "Appearance", label: "Typeface", help: "The typeface of the panels' words", options: opts([["system", "System sans-serif"], ["neutral", "Helvetica / Arial"], ["serif", "Serif"]]) },
    { id: "textSize", group: "Appearance", label: "Text size", help: "The size of the panels' words", options: opts([["90", "Small (90 %)"], ["100", "Standard"], ["115", "Large (115 %)"], ["130", "Larger (130 %)"]]) },
    { id: "numbers", group: "Appearance", label: "Numbers", help: "Numbers in the panels' typeface with figures of one width, or in a monospaced face", options: opts([["tabular", "Even-width figures"], ["mono", "Monospaced"]]) },
    { id: "motion", group: "Appearance", label: "Motion", help: "Panels, folders and the camera move briefly to their place; Reduced shows each at once. System follows the system's choice. The simulation itself is never smoothed", options: opts([["system", "System"], ["reduce", "Reduced"], ["full", "Full"]]) },
    { id: "lengthUnit", group: "Units", label: "Lengths", help: "The unit of lengths: travel, the section's offset, the grid, a cable's diameter", options: opts([["mm", "mm"], ["m", "m"], ["in", "in"]]) },
    { id: "lengthDigits", group: "Units", label: "Length digits", help: "How many digits lengths are shown with", options: digits },
    { id: "forceUnit", group: "Units", label: "Forces", help: "The unit of forces: tensions, drives and stops (a hinge's torque in the matching N m or lbf in)", options: opts([["auto", "N (mN under 1 N)"], ["N", "N"], ["lbf", "lbf"]]) },
    { id: "forceDigits", group: "Units", label: "Force digits", help: "How many significant figures forces are shown with", options: digits },
    { id: "timeUnit", group: "Units", label: "Times", help: "The unit of times: the clock, events, the plot; the standard choice gives a run shorter than a second in ms", options: opts([["auto", "s (ms under 1 s)"], ["s", "s"], ["ms", "ms"]]) },
    { id: "timeDigits", group: "Units", label: "Time digits", help: "How many decimals times are shown with", options: digits },
    { id: "speed", group: "Controls open with", label: "Playback speed", help: "The speed a run opens with; Fitted is the one that plays the run in about eight seconds", options: [{ value: "fit", label: "Fitted to the run" }, ...speedLabels.map((l, i) => ({ value: String(i), label: l }))] },
    { id: "cordWidth", group: "Controls open with", label: "Cable width", help: "The cables and the springs' wire drawn this many times their diameter when a run opens (1×: their true size; under a couple of pixels a hairline carries the colour)", options: CORD_WIDTHS.map((v) => ({ value: v, label: widthLabel(v) })) },
    { id: "detail", group: "Controls open with", label: "Mesh detail", help: "The mesh detail a run opens with: each body at most that share of the server's faces, and fewer faces draw faster on a slow machine (a mesh already under a level's cap is drawn whole, so on a small run the levels can draw alike)", options: detailLabels.map((l, i) => ({ value: String(i), label: l })) },
    { id: "cableColours", group: "Controls open with", label: "Cable colours", help: CABLE_COLOURING_HELP, options: opts([["tension", "By tension"], ["scene", "The scene's"]]) },
    // rung AH.7 (ruling Q3 (a)): beside the cables' colours, kept as they
    // are; it applies to the run open at once, as they do
    { id: "partsDrawn", group: "Controls open with", label: "Parts drawn", help: PARTS_DRAWN_HELP, options: opts([["scene", "As the scene says"], ["rule", "As the rule sizes"]]) },
    { id: "edges", group: "Controls open with", label: "Edges", help: "Whether a run opens with the parts' edges drawn", options: opts([["on", "Drawn"], ["off", "Hidden"]]) },
    { id: "up", group: "View", label: "Up", help: "The world's direction drawn up the screen: against gravity (the scene's up), or a world axis", options: opts([["gravity", "Against gravity"], ["z", "+Z"], ["y", "+Y"], ["x", "+X"]]) },
    { id: "grid", group: "View", label: "Grid", help: "The floor grid under the model", options: opts([["on", "Shown"], ["off", "Hidden"]]) },
    { id: "mouse", group: "View", label: "Mouse", help: mouseHelp(), options: (Object.keys(CAMERA_SCHEMES) as MouseScheme[]).map((k) => ({ value: k, label: CAMERA_SCHEMES[k].label })) },
  ];
}

/** The mouse setting's words: each scheme's bindings, from keys.ts's
 *  table (rung B.3), then the touch screen's. */
export function mouseHelp(): string {
  const schemes = Object.keys(CAMERA_SCHEMES) as MouseScheme[];
  return `How the mouse moves the 3-D view. ${schemes.map(bindingsText).join(" ")} ${touchText()}`;
}

/** A setting's name for a screen reader (rung M.6, the stranger's walk 3,
 *  finding 12: Settings' "Playback speed" and the player's were two
 *  comboboxes of one name; so were the View's cable width, mesh detail and
 *  edges).  A control a run opens with says so; its visible label is the
 *  start of the name, as WCAG's label-in-name asks. */
export function settingName(f: Pick<SettingField, "group" | "label">): string {
  return f.group === "Controls open with" ? `${f.label} a run opens with` : f.label;
}

export const DEFAULT_SETTINGS: Readonly<Settings> = {
  theme: "system",
  font: "system",
  textSize: "100",
  numbers: "tabular",
  lengthUnit: "mm",
  forceUnit: "auto",
  timeUnit: "auto",
  lengthDigits: "0",
  forceDigits: "0",
  timeDigits: "0",
  speed: "fit",
  cordWidth: "1",
  detail: "0",
  edges: "on",
  cableColours: "tension",
  partsDrawn: "scene",
  up: "gravity",
  grid: "on",
  mouse: "involve",
  motion: "system",
};

/** Settings from what was stored: each field kept if it is one of its
 *  choices, else the default (an old or hand-edited copy, a field a later
 *  version dropped, anything not JSON). */
export function parseSettings(raw: string | null, fields: readonly SettingField[]): Settings {
  const out: Settings = { ...DEFAULT_SETTINGS };
  if (raw === null) return out;
  let o: unknown;
  try {
    o = JSON.parse(raw);
  } catch {
    return out;
  }
  if (typeof o !== "object" || o === null || Array.isArray(o)) return out;
  const rec = o as Record<string, unknown>;
  for (const f of fields) {
    const v = rec[f.id];
    if (typeof v === "string" && f.options.some((x) => x.value === v)) (out as unknown as Record<string, string>)[f.id] = v;
  }
  return out;
}

/** What is stored: only the fields that differ from the default, so a
 *  default changed by a later version reaches those who never chose. */
export function serialiseSettings(s: Settings): string {
  const o: Record<string, string> = {};
  for (const k of Object.keys(DEFAULT_SETTINGS) as SettingId[]) if (s[k] !== DEFAULT_SETTINGS[k]) o[k] = s[k];
  return JSON.stringify(o);
}

/** The theme drawn: the choice, or for "system" the address's (the VS
 *  Code pane passes the editor's) and else the system's. */
export function resolveTheme(choice: ThemeChoice, addressTheme: "light" | "dark" | null, systemDark: boolean): "light" | "dark" {
  if (choice !== "system") return choice;
  return addressTheme ?? (systemDark ? "dark" : "light");
}

/** Whether motion is reduced: the choice, or the system's. */
export function resolveReduced(choice: MotionChoice, systemReduce: boolean): boolean {
  return choice === "system" ? systemReduce : choice === "reduce";
}

/** A storage that may be missing or refuse (localStorage's reads and
 *  writes throw in a private or sandboxed window). */
export interface Store {
  getItem(k: string): string | null;
  setItem(k: string, v: string): void;
}

export function loadSettings(store: Store | null, fields: readonly SettingField[]): Settings {
  let raw: string | null = null;
  try {
    raw = store ? store.getItem(SETTINGS_KEY) : null;
  } catch {
    raw = null;
  }
  return parseSettings(raw, fields);
}

/** Whether the settings were kept (false: no storage; they hold for the
 *  page's life only). */
export function saveSettings(store: Store | null, s: Settings): boolean {
  try {
    if (!store) return false;
    store.setItem(SETTINGS_KEY, serialiseSettings(s));
    return true;
  } catch {
    return false;
  }
}

/** What Settings' Up says beside the choice when the scene's gravity is
 *  not along the axis chosen (rung M.2; walk 6: "+Y" on a Z-up scene laid
 *  the relay's back plate flat over the mechanism, a grey slab, with
 *  nothing to say why).  Null when Up follows gravity, when the axis is
 *  gravity's (either way along it), and when there is no run or no
 *  gravity to compare with.  `gravity` is the scene's vector. */
export function upWarning(up: Settings["up"], gravity: readonly [number, number, number] | null): string | null {
  if (up === "gravity" || !gravity) return null;
  const g = Math.hypot(gravity[0], gravity[1], gravity[2]);
  if (!(g > 0) || !Number.isFinite(g)) return null;
  const k = up === "x" ? 0 : up === "y" ? 1 : 2;
  // along the axis to a part in a million: gravity's own up, or its down
  if (Math.abs(Math.abs(gravity[k]!) / g - 1) < 1e-6) return null;
  // gravity named by its largest component, or as a vector when it lies
  // between axes
  const names = ["X", "Y", "Z"];
  const big = [0, 1, 2].reduce((a, b) => (Math.abs(gravity[b]!) > Math.abs(gravity[a]!) ? b : a), 0);
  const along = Math.abs(Math.abs(gravity[big]!) / g - 1) < 1e-6;
  const gWords = along ? `along ${gravity[big]! < 0 ? "-" : "+"}${names[big]}` : `(${gravity.map((v) => +(v / g).toFixed(3)).join(", ")})`;
  return `This scene's gravity is ${gWords}, not along ${names[k]}: with +${names[k]} up the mechanism is drawn on its side, the floor grid not under it.`;
}
