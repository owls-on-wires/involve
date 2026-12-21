// What a reload keeps of the view (rung M.2, 1.2.0; U-7's deferral: a
// reload kept the run and the frame, while the bodies hidden and the
// camera were lost).  Pure: main.ts writes the memory as the view changes
// and reads it back when the page is reloaded on the same run.
//
// Where.  The browser's session storage (one tab's, kept across a reload,
// gone with the tab): a reload is the same tab, while a link opened in
// another tab is a fresh look and frames the run as its first open does.
// One run's view is kept, the last one shown.  The camera is kept in the
// world's metres, not the display's units: the display's scale and centre
// come from the run's framing, which a reload makes again, maybe at
// another point of its loading (the meshes in, the stroke in), and a pose
// in metres is the same picture under any of them.
//
// Bounded: what is read back is checked field by field (names that are
// strings, at most MEMORY_NAMES of them; finite coordinates), and anything
// else - a hand-edited value, another version's shape, more than
// MEMORY_MAX_CHARS - is no memory at all, never an error.

import { readColourChoices, type ColourChoices } from "./partchoices";

export type V3 = [number, number, number];

export interface ViewMemory {
  /** The run's id. */
  run: string;
  /** The bodies and cords hidden, by name. */
  hiddenBodies: string[];
  hiddenCables: string[];
  /** The springs hidden, by name (rung F.5, 1.7.0: the peer rule, a
   *  spring kept hidden as a cable is).  Optional: a memory written
   *  before 1.7.0 has none, and is read with none hidden, the rest of it
   *  kept (a reload just after an upgrade still restores the bodies and
   *  cables). */
  hiddenSprings?: string[];
  /** The couplings hidden, by name (rung U.7, 1.12.0: the spring's peer,
   *  kept hidden as a spring is).  Optional, and written only where one is
   *  hidden: a memory with none, or one an older app wrote, is read and
   *  written as it was. */
  hiddenCouplings?: string[];
  /** The pins and slots hidden, by name (rung W.7, 1.13.0: the spring's
   *  peer, kept hidden as a spring is; a pin's and a slot's names are one
   *  list's, the scene's reader refusing a name used twice across them).
   *  Optional, written only where one is hidden, as the couplings'. */
  hiddenPins?: string[];
  /** The joint springs hidden, by name (rung X.7, 1.14.0: the spring's
   *  peer, kept hidden as a spring is).  Optional, written only where one
   *  is hidden, as the pins'. */
  hiddenJointSprings?: string[];
  /** The contacts hidden, by name (rung Y.8, 1.15.0: the spring's peer,
   *  kept hidden as a spring is).  Optional, written only where one is
   *  hidden, as the pins'. */
  hiddenContacts?: string[];
  /** The laws hidden, by name (rung Z.7, 1.16.0: the contact's peer, kept
   *  hidden as a contact is).  Optional, written only where one is
   *  hidden. */
  hiddenLaws?: string[];
  /** The force laws hidden, by name (rung AD.7, 1.20.0: the spring's peer,
   *  kept hidden as a spring is).  Optional, written only where one is
   *  hidden, as the laws'. */
  hiddenForces?: string[];
  /** The stops hidden, by name (rung AH.1, 1.23.0: the contact's peer,
   *  kept hidden as a contact is).  Optional, written only where one is
   *  hidden, as the force laws'. */
  hiddenStops?: string[];
  /** The loads hidden, by name (rung AN.11, 2.0.0: the stop's peer, kept
   *  hidden as a stop is).  Optional, written only where one is hidden. */
  hiddenLoads?: string[];
  /** The camera, world metres: where it is and what it looks at; null
   *  while the camera is as the run's framing left it (a reload frames it
   *  afresh). */
  camera: { position: V3; target: V3 } | null;
  /** The projection (rung M.2's orthographic toggle). */
  orthographic: boolean;
  /** The bodies faded, by name: each one's opacity, below 1 (rung L.3,
   *  1.8.0, the owner's ruling 5 (a): the popup's slider, and the row's,
   *  kept across a reload as the hidden boxes are).  Optional, and written
   *  only where a body is below 1 (no entry, and no field when none is):
   *  a body absent reads as 1, and a memory written before 1.8.0, or one
   *  with nothing faded, is read and written as it was. */
  opacity?: Record<string, number>;
  /** The colours chosen for the session in Components, by section and
   *  name (rung AH.7, 1.23.0, the owner's ruling Q3 (a): a row's colour for
   *  the session only, so kept in the tab's storage with the hidden boxes,
   *  never in the settings, the scene or a request; partchoices.ts).
   *  Optional, written only where one is chosen: a memory with none, or one
   *  an older app wrote, is read and written as it was. */
  colours?: ColourChoices;
}

/** The session storage key. */
export const MEMORY_KEY = "involve.view";
/** The most characters read back, and the most names a list holds. */
export const MEMORY_MAX_CHARS = 65536;
export const MEMORY_NAMES = 4096;

function v3(x: unknown): V3 | null {
  if (!Array.isArray(x) || x.length !== 3) return null;
  return x.every((v) => typeof v === "number" && Number.isFinite(v)) ? (x as V3) : null;
}

function names(x: unknown): string[] | null {
  if (!Array.isArray(x) || x.length > MEMORY_NAMES) return null;
  return x.every((v) => typeof v === "string" && v.length <= 1024) ? (x as string[]) : null;
}

/** The opacities by name: at most MEMORY_NAMES of them, each name a
 *  bounded string, each value a finite number in [0, 1) (a body at 1 has
 *  no entry); null for anything else. */
function opacities(x: unknown): Record<string, number> | null {
  if (typeof x !== "object" || x === null || Array.isArray(x)) return null;
  const e = Object.entries(x as Record<string, unknown>);
  if (e.length > MEMORY_NAMES) return null;
  const out: Record<string, number> = {};
  for (const [k, v] of e) {
    if (k.length > 1024 || typeof v !== "number" || !Number.isFinite(v) || v < 0 || v >= 1) return null;
    out[k] = v;
  }
  return out;
}

/** What `opacity` holds for the bodies named (rung L.3): each one below 1
 *  by name, or undefined when none is (the field left out). */
export function fadedOf(bodies: readonly { name: string; opacity: number }[]): Record<string, number> | undefined {
  const out: Record<string, number> = {};
  let any = false;
  for (const b of bodies) {
    if (!(b.opacity < 1) || !Number.isFinite(b.opacity)) continue;
    out[b.name] = Math.max(0, b.opacity);
    any = true;
  }
  return any ? out : undefined;
}

/** A body's opacity as the memory keeps it: its entry, or 1 (rung L.3). */
export function opacityOf(m: ViewMemory, name: string): number {
  const o = m.opacity && Object.prototype.hasOwnProperty.call(m.opacity, name) ? m.opacity[name] : undefined;
  return o ?? 1;
}

/** The memory as kept, for `run`; null when there is none for it or what
 *  is kept is not a memory (the module's comment). */
export function readMemory(raw: string | null, run: string): ViewMemory | null {
  if (raw === null || raw.length > MEMORY_MAX_CHARS) return null;
  let o: unknown;
  try {
    o = JSON.parse(raw);
  } catch {
    return null;
  }
  if (typeof o !== "object" || o === null || Array.isArray(o)) return null;
  const m = o as Record<string, unknown>;
  if (m.run !== run) return null;
  const hb = names(m.hiddenBodies);
  const hc = names(m.hiddenCables);
  // absent in a memory an older app wrote (none hidden then); present and
  // not a list of names, no memory at all, as for the other lists
  const hs = m.hiddenSprings === undefined ? undefined : names(m.hiddenSprings);
  const hk = m.hiddenCouplings === undefined ? undefined : names(m.hiddenCouplings);
  const hp = m.hiddenPins === undefined ? undefined : names(m.hiddenPins);
  const hj = m.hiddenJointSprings === undefined ? undefined : names(m.hiddenJointSprings);
  const ht = m.hiddenContacts === undefined ? undefined : names(m.hiddenContacts);
  const hl = m.hiddenLaws === undefined ? undefined : names(m.hiddenLaws);
  const hf = m.hiddenForces === undefined ? undefined : names(m.hiddenForces);
  const hst = m.hiddenStops === undefined ? undefined : names(m.hiddenStops);
  const hld = m.hiddenLoads === undefined ? undefined : names(m.hiddenLoads);
  // rung L.3: absent, every body at 1; present and not opacities by name,
  // no memory at all
  const op = m.opacity === undefined ? undefined : opacities(m.opacity);
  // rung AH.7: absent, none chosen; present and not colours by section and
  // name (partchoices.ts readColourChoices), no memory at all
  const cc = m.colours === undefined ? undefined : readColourChoices(m.colours);
  if (cc === null) return null;
  if (hb === null || hc === null || hs === null || hk === null || hp === null || hj === null || ht === null || hl === null || hf === null || hst === null || hld === null || op === null || typeof m.orthographic !== "boolean") return null;
  let camera: ViewMemory["camera"] = null;
  if (m.camera !== null) {
    if (typeof m.camera !== "object" || m.camera === undefined) return null;
    const c = m.camera as Record<string, unknown>;
    const position = v3(c.position);
    const target = v3(c.target);
    if (!position || !target) return null;
    // a camera on its target looks nowhere
    if (position.every((v, k) => v === target[k])) return null;
    camera = { position, target };
  }
  const out: ViewMemory = { run, hiddenBodies: hb, hiddenCables: hc, camera, orthographic: m.orthographic };
  if (hs !== undefined) out.hiddenSprings = hs;
  if (hk !== undefined) out.hiddenCouplings = hk;
  if (hp !== undefined) out.hiddenPins = hp;
  if (hj !== undefined) out.hiddenJointSprings = hj;
  if (ht !== undefined) out.hiddenContacts = ht;
  if (hl !== undefined) out.hiddenLaws = hl;
  if (hf !== undefined) out.hiddenForces = hf;
  if (hst !== undefined) out.hiddenStops = hst;
  if (hld !== undefined) out.hiddenLoads = hld;
  if (op !== undefined) out.opacity = op;
  if (cc !== undefined && Object.keys(cc).length) out.colours = cc;
  return out;
}

/** The memory as kept (JSON). */
export function writeMemory(m: ViewMemory): string {
  return JSON.stringify(m);
}

/** Whether a page's first run takes the memory: when the page was
 *  reloaded (the browser's navigation type) and opens the run kept. */
export function restores(navigation: string, memoryRun: string | null, run: string): boolean {
  return navigation === "reload" && memoryRun === run;
}
