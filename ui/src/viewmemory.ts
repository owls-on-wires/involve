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
  /** The camera, world metres: where it is and what it looks at; null
   *  while the camera is as the run's framing left it (a reload frames it
   *  afresh). */
  camera: { position: V3; target: V3 } | null;
  /** The projection (rung M.2's orthographic toggle). */
  orthographic: boolean;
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
  if (hb === null || hc === null || hs === null || typeof m.orthographic !== "boolean") return null;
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
