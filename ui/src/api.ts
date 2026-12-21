// The server's JSON (PROTOCOL.md) as types, and the fetch helpers.  URLs are
// relative ("api/..."), never absolute: the app is served at / by the server
// and through Vite's proxy in development, and a forwarded port may put a
// path prefix in front of both.

import type { TwistInfo } from "./twist";

export interface RunListing {
  id: string;
  name: string;
  kind: "trajectory" | "scene";
  root: string;
  path: string;
  scene?: string | null;
  frames: number;
  t0?: number;
  t1?: number;
  duration?: number | null;
  output_rate?: number | null;
  scenario_duration?: number | null;
  bodies: number;
  cables: number;
  has_events: boolean;
  events: number;
  error?: string;
}

export interface BodyInfo {
  index: number;
  name: string;
  kind: string;
  colour: string;
  material: string | null;
  position: [number, number, number];
  quaternion: [number, number, number, number];
  /** The mesh's centre of mass in the body frame; null when the server
   *  has none (a scene's fixed body that names no com): the body frame's
   *  origin: the mesh is drawn in its body frame as written. */
  com: [number, number, number] | null;
  axis: [number, number, number] | null;
  mesh: { url: string; faces: number; display_faces: number } | { error: string } | null;
  /** The body its joint is on (rung M.4b, serial joints), null for the
   *  world; asked for with `chain=1`, absent from an answer without it. */
  parent?: string | null;
  /** The scene's own colour, `"#rrggbb"` (rung F.3's `bodies[].color`),
   *  null where it gives none; asked for with `looks=1` (rung F.4), absent
   *  from an answer without it.  Not `colour`, the kind's. */
  color?: string | null;
  /** A tendon body of more than one coordinate's joint (rung AC.8: its
   *  kind, its coordinates' names, the scene's point and axes), absent
   *  from every other body; the app reads it through coords.ts jointOf
   *  (rung AC.9). */
  joint?: unknown;
  /** The box or cylinder the scene gives the body to draw where it has no
   *  mesh (rung AH.8's `bodies[].shape`), as the scene file gives it, null
   *  where it gives none; asked for with `display=1`, absent from an answer
   *  without it.  The app reads it through shape.ts decodeShape (rung
   *  AH.9). */
  shape?: unknown;
}

export interface CableInfo {
  index: number;
  name: string;
  diameter: number | null;
  route: [number, number, number][] | null;
  start: number | null;
  end: number | null;
  points: number | null;
  break_load: number | null;
  safety_factor: number | null;
  tension_max: number | null;
  /** A closed cord, a belt (rung AB.6's field, drawn from rung AB.7,
   *  1.18.0): its route's last node joins its first, and its polyline
   *  holds the first point again.  Absent on every other cord. */
  closed?: boolean;
  /** The scene's colour of a cord (`cords[].color`, version 18's
   *  `tendons.cables[].color`), null
   *  where it gives none or for a particle cable; `looks=1` (rung F.4). */
  color?: string | null;
  /** A cord's display width (`cords[].width`, version 18's
   *  `tendons.cables[].width`), null where
   *  the scene gives none or for a particle cable; `display=1` (rung AH.4,
   *  asked since AH.6: read through `decodeDisplay("cable", ...)`). */
  width?: unknown;
}

export interface RunSummary {
  id: string;
  name: string;
  kind: "trajectory" | "scene";
  scene: string;
  bodies: BodyInfo[];
  cables: CableInfo[];
  states: Record<string, string>;
  kind_colours: Record<string, string>;
  gravity: [number, number, number];
  time: {
    frames: number;
    t0: number;
    t1: number;
    output_rate: number | null;
    scenario_duration: number | null;
    t: number[] | null;
  };
  tension: { max: number; unit: string };
  frames: { url: string; record_bytes: number; chunk_frames: number; protocol: number };
  events: { url: string; present: boolean };
  summary_md: boolean;
}

/** One node of a tendon cord as `/api/nodes` gives it (rung N.4): the
 *  scene's own fields, in its body's frame, plus a wrap's or drum's
 *  in-plane basis `e1` and a drum's take-off angle from its anchor at the
 *  lay (`psi`, rad).  Fields a node type does not have are absent. */
export interface NodeInfo {
  type: "end" | "via" | "wrap" | "drum" | "runner";
  body: string;
  body_index: number | null;
  point: [number, number, number];
  normal?: [number, number, number] | null;
  turns?: number;
  axis?: [number, number, number] | null;
  e1?: [number, number, number] | null;
  radius?: number;
  pitch?: number;
  anchor?: number;
  /** A drum's axial place as the scene writes it; a runner's laid place
   *  along its guide's axis (rung K.7), null where the model refused the
   *  scene. */
  z?: number | null;
  wound?: number;
  psi?: number | null;
  /** A via's bend radius as the scene gives it (an edge or rim guide at
   *  it), the cord's centre line's; null where it gives none (rung N.3,
   *  `/api/nodes?bends=1`). */
  bend_radius?: number | null;
  /** A runner's guide (rung K.7, 1.10.0; the app draws it from rung K.8:
   *  runner.ts): the `cylinder` it slides along, in its body's frame, the
   *  axis unit, the track's ends `z0` .. `z1` along it from `point`.  A
   *  runner's laid place along that axis is `z` (null where the model
   *  refused the scene). */
  guide?: GuideInfo;
  /** A toothed wrap (rung AB.6's field, drawn from rung AB.7, 1.18.0: a
   *  timing belt's pulley, on which the cord does not slip); absent on a
   *  smooth one. */
  teeth?: boolean;
}

/** A runner's guide as `/api/nodes` gives it (rung K.7, PROTOCOL.md "A
 *  runner"). */
export interface GuideInfo {
  name: string;
  axis: [number, number, number];
  point: [number, number, number];
  radius: number;
  z0: number;
  z1: number;
}

export interface CableNodes {
  name: string;
  diameter: number;
  nodes: NodeInfo[];
  /** A closed cord (rung AB.6's `/api/nodes` field, 1.18.0): absent on
   *  every other cord. */
  closed?: boolean;
}

/** One linear spring as `/api/nodes?springs=1` gives it (rung E.3, 1.6.0):
 *  its ends as the scene writes them (`body_b` null: the world, `point_b`
 *  then a world point), k (N/m), c (N s/m), its rest length at the lay (m;
 *  null where only the model could say) and its travel (null: none). */
export interface SpringInfo {
  name: string;
  body_a: string;
  body_a_index: number | null;
  point_a: [number, number, number];
  body_b: string | null;
  body_b_index: number | null;
  point_b: [number, number, number];
  stiffness: number;
  damping: number;
  rest_length: number | null;
  min_length: number | null;
  max_length: number | null;
  /** The coil's outer diameter, the wire's (m), the active coils and the
   *  colour as the scene gives them (rung F.3), each null where it does
   *  not; asked for with `looks=1` (rung F.4), absent without it. */
  diameter?: number | null;
  wire_diameter?: number | null;
  turns?: number | null;
  color?: string | null;
  /** Its drawn form and the sizes only a form reads (rung AN.9; spring.ts
   *  formLooks), asked for with `form=1`, absent without it. */
  form?: string | null;
  length?: number | null;
  width?: number | null;
  rod?: number | null;
}

/** `/api/nodes`: every tendon cord of the run's scene (none for a particle
 *  scene); `exact` false when the server could only sketch the lay; the
 *  springs when asked for (`springs=1`; absent from a server before rung
 *  E.3, which refuses the parameter: `getNodes` asks again without it). */
export interface NodesAnswer {
  cables: CableNodes[];
  exact: boolean;
  springs?: SpringInfo[];
  /** The twisted segments when asked for (`twists=1`, rung J.5; the app
   *  draws them from rung J.6: twist.ts); absent from a server before J.5,
   *  which refuses the parameter, and getNodes asks again without it. */
  twists?: TwistInfo[];
  /** The couplings when asked for (`couplings=1`, rung U.6; the app draws
   *  them from rung U.7: coupling.ts, which reads the list, `couplingsOf`);
   *  absent from a server before U.6, which refuses the parameter, and
   *  getNodes asks again without it. */
  couplings?: unknown;
  /** The pins and the slots when asked for (`pins=1`, rung W.6; the app
   *  draws them from rung W.7: pin.ts, which reads both lists, `pinsOf`),
   *  each only in a scene with one of its kind; absent from a server
   *  before W.6, which refuses the parameter, and getNodes asks again
   *  without it. */
  pins?: unknown;
  slots?: unknown;
  /** The screws and the joint springs when asked for (`screws=1&
   *  joint_springs=1`, rung X.6; the app draws them from rung X.7:
   *  screw.ts screwsOf, jointspring.ts jointSpringsOf), each only in a
   *  scene with one; absent from a server before X.6, which refuses the
   *  parameters, and getNodes asks again without them. */
  screws?: unknown;
  joint_springs?: unknown;
  /** The contacts when asked for (`contacts=1`, rung Y.7; the app draws
   *  them from rung Y.8: contact.ts contactsOf), `[]` for a scene with
   *  none; absent from a server before Y.7, which refuses the parameter,
   *  and getNodes asks again without it. */
  contacts?: unknown;
  /** The laws when asked for (`laws=1`, rung Z.6; the app draws them from
   *  rung Z.7: law.ts lawsOf), `[]` for a scene with none; absent from a
   *  server before Z.6, which refuses the parameter, and getNodes asks
   *  again without it. */
  laws?: unknown;
}

/** `/api/nodes`' URL for the force laws alone (rung AD.7, 1.20.0): `forces=1`
 *  with `looks=1`, each one's kind's colour (rung AD.6).  Its own request,
 *  not a parameter of `nodesUrl`'s chain: a server before AD.6 refuses
 *  `forces` by name (422), and a refusal then costs the force laws alone
 *  (`getForces`), never the cords' answer. */
export function forcesUrl(id: string, display = false): string {
  // rung AH.6: the display fields last (each force law's size and
  // scene_color, PROTOCOL.md "The display fields")
  // rung AN.10: `sizes=1` after the draws, a damper's barrel `length`
  return `/api/nodes?run=${q(id)}&forces=1&looks=1${display ? `${DISPLAY_AND_DRAW}&sizes=1` : ""}`;
}

/** An answer asked with `display=1` (rung AH.6, AH.5's rule for the
 *  nodes): a server that refuses `display` by name (422 naming it, a
 *  server that knows the parameter and not this value) is asked again
 *  once without it, and each part is then drawn by the rule; any other
 *  refusal is the caller's. */
async function withDisplay(url: (display: boolean) => string): Promise<unknown> {
  try {
    return (await (await get(url(true))).json()) as unknown;
  } catch (e) {
    if (!refusesParam(e, "display")) throw e;
    console.warn(`display refused, asked without it: ${e instanceof Error ? e.message : String(e)}`);
    return (await (await get(url(false))).json()) as unknown;
  }
}

/** The run's force laws as `/api/nodes?forces=1&looks=1&display=1` answers
 *  them (the answer whole; forcelaw.ts forcesOf reads its `forces`), or
 *  null where the server refuses the parameter (a server before rung
 *  AD.6: 422, said); `display` dropped on a refusal naming it (rung AH.6,
 *  `withDisplay`). */
export async function getForces(id: string): Promise<unknown> {
  try {
    return await withDisplay((d) => forcesUrl(id, d));
  } catch (e) {
    if (!(e instanceof ApiError && e.status === 422)) throw e;
    console.warn(`forces refused, no force law drawn or listed: ${e.message}`);
    return null;
  }
}

/** `/api/nodes`' URL for the stops alone (rung AH.1, 1.23.0): `stops=1`.
 *  Its own request, as the force laws' (`forcesUrl`): a server before AH.1
 *  refuses `stops` by name (422), and a refusal then costs the stops alone
 *  (`getStops`), never the cords' answer. */
export function stopsUrl(id: string, display = false): string {
  // rung AH.6: the display fields last (each stop's depth and color)
  return `/api/nodes?run=${q(id)}&stops=1${display ? DISPLAY_AND_DRAW : ""}`;
}

/** The run's stops as `/api/nodes?stops=1&display=1` answers them (the
 *  answer whole; stop.ts stopsOf reads its `stops`), or null where the
 *  server refuses the parameter (a server before rung AH.1: 422, said);
 *  `display` dropped on a refusal naming it (rung AH.6, `withDisplay`). */
export async function getStops(id: string): Promise<unknown> {
  try {
    return await withDisplay((d) => stopsUrl(id, d));
  } catch (e) {
    if (!(e instanceof ApiError && e.status === 422)) throw e;
    console.warn(`stops refused, no stop drawn or listed: ${e.message}`);
    return null;
  }
}

/** `/api/nodes`' URL for the loads alone (rung AN.11, 2.0.0's item 4):
 *  `loads=1`, with the display fields and the draws (each load's `color`
 *  and `draw`).  Its own request, as the stops' (`stopsUrl`): a server
 *  before AN.11 refuses `loads` by name (422), and a refusal then costs the
 *  loads alone (`getLoads`), never the cords' answer. */
export function loadsUrl(id: string, display = false): string {
  return `/api/nodes?run=${q(id)}&loads=1${display ? DISPLAY_AND_DRAW : ""}`;
}

/** The run's loads as `/api/nodes?loads=1&display=1&draw=1` answers them
 *  (the answer whole; loads.ts loadsOf reads its `loads`), or null where
 *  the server refuses the parameter (a server before rung AN.11: 422,
 *  said); `display` dropped on a refusal naming it (`withDisplay`). */
export async function getLoads(id: string): Promise<unknown> {
  try {
    return await withDisplay((d) => loadsUrl(id, d));
  } catch (e) {
    if (!(e instanceof ApiError && e.status === 422)) throw e;
    console.warn(`loads refused, no load drawn or listed: ${e.message}`);
    return null;
  }
}

export interface RunEvent {
  t: number;
  kind: string;
  cable: string | null;
  body: string | null;
  where: string;
  values: Record<string, number | string>;
  /** The tendon cord `where` names, or null (`cords=1`, rung M.4a; absent
   *  from an answer asked without it). */
  cord?: string | null;
}

export class ApiError extends Error {
  /** `detail` (rung AH.5): the answer's own `detail`, as the server sent
   *  it, where it sent one (a refusal's list of what it refused, each
   *  naming its parameter by `loc`). */
  constructor(readonly status: number, message: string, readonly detail: unknown = undefined) {
    super(message);
  }
}

/** Whether `e` is a refusal (422) that names query parameter `name` among
 *  what it refused (each entry's `loc`, `["query", name]`, app.rs
 *  int_param), so a caller drops that parameter alone (rung AH.5). */
export function refusesParam(e: unknown, name: string): boolean {
  if (!(e instanceof ApiError && e.status === 422) || !Array.isArray(e.detail)) return false;
  return e.detail.some((d) => {
    const loc = (d as { loc?: unknown } | null)?.loc;
    return Array.isArray(loc) && loc[0] === "query" && loc[1] === name;
  });
}

/** A server path ("/api/...") as a URL relative to the page. */
export function rel(path: string): string {
  return path.startsWith("/") ? path.slice(1) : path;
}

async function get(path: string, signal?: AbortSignal): Promise<Response> {
  const r = await fetch(rel(path), { signal });
  if (!r.ok) {
    let detail = r.statusText;
    let raw: unknown = undefined;
    try {
      const j = (await r.json()) as { detail?: unknown };
      if (j.detail !== undefined) {
        detail = String(j.detail);
        raw = j.detail;
      }
    } catch {
      /* not JSON: keep the status text */
    }
    throw new ApiError(r.status, `${r.status} ${detail}`, raw);
  }
  return r;
}

export const q = encodeURIComponent;

/** `/api/runs` whole: the server's roots (in the order the ids number
 *  them) and every run under them.  The server walks its roots again for
 *  each one, so asking again is a refresh (rung N.2's file tree). */
export interface RunList {
  roots: string[];
  runs: RunListing[];
}

export async function getRunList(): Promise<RunList> {
  const j = (await (await get("/api/runs")).json()) as Partial<RunList>;
  return { roots: Array.isArray(j.roots) ? j.roots : [], runs: Array.isArray(j.runs) ? j.runs : [] };
}

/** The server's version and commit (`/api/status`: the app's title, rung
 *  N.7); null for a field an older server does not send. */
export async function getStatus(): Promise<{ involve: string | null; commit: string | null }> {
  const j = (await (await get("/api/status")).json()) as { involve?: unknown; commit?: unknown };
  const str = (v: unknown): string | null => (typeof v === "string" && v ? v : null);
  return { involve: str(j.involve), commit: str(j.commit) };
}

export async function getRuns(): Promise<RunListing[]> {
  return (await getRunList()).runs;
}

/** `/api/run`'s URL: `chain=1` always (rung M.4b), `looks=1` (rung F.4)
 *  when asked: each body's and cable's scene colour; `display=1` (rung
 *  AH.4) when asked: each cable's display `width` (`decodeDisplay`). */
export function runUrl(id: string, looks = false, display = false): string {
  return `/api/run?run=${q(id)}&chain=1${looks ? "&looks=1" : ""}${display ? "&display=1" : ""}`;
}

export async function getRun(id: string, looks = false, display = false): Promise<RunSummary> {
  // chain=1 (rung M.4b): each body's parent, so the read-out can name it and measure a chained
  // slide on it; rung AH.6: display=1 when asked, each cable's `width`,
  // dropped on a refusal naming it (`withDisplay`)
  return (await withDisplay((d) => runUrl(id, looks, display && d))) as RunSummary;
}

/** `/api/nodes`' last parameters when the display fields are asked (rung
 *  AH.5): `display=1`, and since rung AN.8 `draw=1` after it, each entry's
 *  scene `draw` (symbols.ts).  Asked together: a server before AN.8 reads
 *  only the parameters it knows and answers without `draw` (each symbol
 *  then as its default), and one that refuses `display` is asked again
 *  without both (`withDisplay`, the nodes' chain). */
const DISPLAY_AND_DRAW = "&display=1&draw=1";
/** The nodes' own: since rung AN.9 `form=1` after `draw=1`, each spring's
 *  and joint spring's drawn form (spring.ts formLooks), asked with them (a
 *  server before AN.9 answers without it: every spring then a coil); since
 *  rung AN.10 `sizes=1` after it, each slot's, contact's, law's and
 *  coupling's sizes from the scene (`decodeSizes`; a server before AN.10
 *  answers without them: each then the rule's). */
const DISPLAY_DRAW_AND_FORM = `${DISPLAY_AND_DRAW}&form=1&sizes=1`;

/** `/api/nodes`' URL: `bends`, `springs` and (rung F.4, with `springs`)
 *  `looks`, each spring's sizes and colour; `display` (rung AH.5, the
 *  server's since AH.4) last, each node's and entry's display fields. */
export function nodesUrl(id: string, bends = false, springs = false, looks = false, twists = false, couplings = false, pins = false, screws = false, contacts = false, laws = false, display = false): string {
  // rung X.7: the screws and the joint springs asked together (one rung of
  // the server gave both, X.6); rung Y.8: the contacts; rung Z.7: the laws;
  // rung AH.5: the display fields last (rung AN.8 the draws, AN.9 the forms)
  return `/api/nodes?run=${q(id)}${bends ? "&bends=1" : ""}${springs ? "&springs=1" : ""}${springs && looks ? "&looks=1" : ""}${twists ? "&twists=1" : ""}${couplings ? "&couplings=1" : ""}${pins ? "&pins=1" : ""}${screws ? "&screws=1&joint_springs=1" : ""}${contacts ? "&contacts=1" : ""}${laws ? "&laws=1" : ""}${display ? DISPLAY_DRAW_AND_FORM : ""}`;
}

/** Whether a call of `getNodes` still asks for the display fields (rung
 *  AH.5): shared by its whole chain, so a refusal turns them off once for
 *  every request after it rather than at each of the chain's layers. */
interface DisplayAsk {
  on: boolean;
}

export async function getNodes(id: string, bends = false, springs = false, looks = false, twists = false, couplings = false, pins = false, screws = false, contacts = false, laws = false, display = false): Promise<NodesAnswer> {
  const ask: DisplayAsk = { on: display };
  if (!laws) return getNodesTouching(id, bends, springs, looks, twists, couplings, pins, screws, contacts, false, ask);
  try {
    return await getNodesTouching(id, bends, springs, looks, twists, couplings, pins, screws, contacts, true, ask);
  } catch (e) {
    // rung Z.7: a server before rung Z.6 refuses `laws` by name (422):
    // asked again without it, everything else as before and no law drawn
    // or listed, the refusal said
    if (!(e instanceof ApiError && e.status === 422)) throw e;
    console.warn(`laws refused, nodes asked without them: ${e.message}`);
    return getNodesTouching(id, bends, springs, looks, twists, couplings, pins, screws, contacts, false, ask);
  }
}

async function getNodesTouching(id: string, bends: boolean, springs: boolean, looks: boolean, twists: boolean, couplings: boolean, pins: boolean, screws: boolean, contacts: boolean, laws: boolean, display: DisplayAsk = { on: false }): Promise<NodesAnswer> {
  if (!contacts) return getNodesScrewed(id, bends, springs, looks, twists, couplings, pins, screws, false, laws, display);
  try {
    return await getNodesScrewed(id, bends, springs, looks, twists, couplings, pins, screws, true, laws, display);
  } catch (e) {
    // rung Y.8: a server before rung Y.7 refuses `contacts` by name (422):
    // asked again without it, everything else as before and no contact
    // drawn or listed, the refusal said
    if (!(e instanceof ApiError && e.status === 422)) throw e;
    console.warn(`contacts refused, nodes asked without them: ${e.message}`);
    return getNodesScrewed(id, bends, springs, looks, twists, couplings, pins, screws, false, laws, display);
  }
}

async function getNodesScrewed(id: string, bends: boolean, springs: boolean, looks: boolean, twists: boolean, couplings: boolean, pins: boolean, screws: boolean, contacts: boolean, laws = false, display: DisplayAsk = { on: false }): Promise<NodesAnswer> {
  if (!screws) return getNodesPinned(id, bends, springs, looks, twists, couplings, pins, false, contacts, laws, display);
  try {
    return await getNodesPinned(id, bends, springs, looks, twists, couplings, pins, true, contacts, laws, display);
  } catch (e) {
    // rung X.7: a server before rung X.6 refuses `screws` by name (422):
    // asked again without the screws and the joint springs, everything
    // else as before and neither drawn nor listed, the refusal said
    if (!(e instanceof ApiError && e.status === 422)) throw e;
    console.warn(`screws and joint springs refused, nodes asked without them: ${e.message}`);
    return getNodesPinned(id, bends, springs, looks, twists, couplings, pins, false, contacts, laws, display);
  }
}

async function getNodesPinned(id: string, bends: boolean, springs: boolean, looks: boolean, twists: boolean, couplings: boolean, pins: boolean, screws: boolean, contacts = false, laws = false, display: DisplayAsk = { on: false }): Promise<NodesAnswer> {
  if (!pins) return getNodesCoupled(id, bends, springs, looks, twists, couplings, false, screws, contacts, laws, display);
  try {
    return await getNodesCoupled(id, bends, springs, looks, twists, couplings, true, screws, contacts, laws, display);
  } catch (e) {
    // rung W.7: a server before rung W.6 refuses `pins` by name (422):
    // asked again without it, everything else as before and no pin or
    // slot drawn or listed, the refusal said
    if (!(e instanceof ApiError && e.status === 422)) throw e;
    console.warn(`pins refused, nodes asked without them: ${e.message}`);
    return getNodesCoupled(id, bends, springs, looks, twists, couplings, false, screws, contacts, laws, display);
  }
}

async function getNodesCoupled(id: string, bends: boolean, springs: boolean, looks: boolean, twists: boolean, couplings: boolean, pins: boolean, screws = false, contacts = false, laws = false, display: DisplayAsk = { on: false }): Promise<NodesAnswer> {
  if (!couplings) return getNodesWith(id, bends, springs, looks, twists, false, pins, screws, contacts, laws, display);
  try {
    return await getNodesWith(id, bends, springs, looks, twists, true, pins, screws, contacts, laws, display);
  } catch (e) {
    // rung U.7: a server before rung U.6 refuses `couplings` by name
    // (422): asked again without it, everything else as before and no
    // coupling drawn or listed, the refusal said
    if (!(e instanceof ApiError && e.status === 422)) throw e;
    console.warn(`couplings refused, nodes asked without them: ${e.message}`);
    return getNodesWith(id, bends, springs, looks, twists, false, pins, screws, contacts, laws, display);
  }
}

async function getNodesWith(id: string, bends: boolean, springs: boolean, looks: boolean, twists: boolean, couplings: boolean, pins = false, screws = false, contacts = false, laws = false, display: DisplayAsk = { on: false }): Promise<NodesAnswer> {
  const refused = (e: unknown): boolean => e instanceof ApiError && e.status === 422;
  const fetchNodes = async (sp: boolean, tw: boolean, d: boolean): Promise<NodesAnswer> =>
    (await (await get(nodesUrl(id, bends, sp, looks, tw, couplings, pins, screws, contacts, laws, d))).json()) as NodesAnswer;
  const ask = async (sp: boolean, tw: boolean): Promise<NodesAnswer> => {
    if (display.on) {
      try {
        return await fetchNodes(sp, tw, true);
      } catch (e) {
        // rung AH.5: a server that refuses `display` by name (422; one
        // before AH.4 reads only the parameters it knows, and answers
        // without the fields): asked again without it, and not again by
        // this call, each part then drawn by the rule, the refusal said.
        // A refusal of another parameter is its own layer's (above).
        if (!refusesParam(e, "display")) throw e;
        display.on = false;
        console.warn(`display refused, nodes asked without it: ${e instanceof Error ? e.message : String(e)}`);
      }
    }
    return fetchNodes(sp, tw, false);
  };
  const withSprings = async (tw: boolean): Promise<NodesAnswer> => {
    if (!springs) return ask(false, tw);
    try {
      return await ask(true, tw);
    } catch (e) {
      // a server before rung E.3 refuses the parameter by name (422): the
      // cords as it gives them, and no springs (as the joints are asked
      // again without them, frames.ts)
      if (refused(e)) return ask(false, tw);
      throw e;
    }
  };
  if (!twists) return withSprings(false);
  try {
    return await withSprings(true);
  } catch (e) {
    // rung J.6: a server before rung J.5 refuses `twists` by name (422):
    // asked again without it, the cords and the springs as before and no
    // twisted tube (the cord's own line still drawn), the refusal said
    if (!refused(e)) throw e;
    console.warn(`twists refused, nodes asked without them: ${e instanceof Error ? e.message : String(e)}`);
    return withSprings(false);
  }
}

/** `/api/turns` for frames start .. start + count - 1 (rung N.3): each
 *  wrap's theta and each drum's wound length a frame, from tendon.npz;
 *  `joints` (rung N.6) adds each moving body's drive and each stop's
 *  force over the same frames; `springs` (rung F.4) each spring's force
 *  and length. */
export function turnsUrl(id: string, start: number, count: number, joints = false, springs = false, twists = false, runners = false, couplings = false, pins = false, screws = false, contacts = false, laws = false, reactions = false, coords = false, forces = false): string {
  // the joints with their rates (rung M.6: the speed at the run's ends);
  // the couplings' series (rung U.7), the pins' (rung W.7), the contacts'
  // (rung Y.8), the laws' (rung Z.7), the joints' reactions (rung AA.7)
  // and the force laws' (rung AD.7) each on a request of its own
  return `/api/turns?run=${q(id)}&start=${start}&count=${count}${joints ? "&joints=1&rates=1" : ""}${springs ? "&springs=1" : ""}${twists ? "&twists=1" : ""}${runners ? "&runners=1" : ""}${couplings ? "&couplings=1" : ""}${pins ? "&pins=1" : ""}${screws ? "&screws=1&joint_springs=1" : ""}${contacts ? "&contacts=1" : ""}${laws ? "&laws=1" : ""}${reactions ? "&reactions=1" : ""}${coords ? "&coords=1" : ""}${forces ? "&forces=1" : ""}`;
}

/** One frame's runners, in their `names`' order (tendon.npz
 *  `meta.runners`, rung K.7): each one's place along its guide's axis (m),
 *  its normal force on the core and the friction along the axis (N); NaN
 *  where the server sent null. */
export interface FrameRunners {
  z: number[];
  normal: number[];
  friction: number[];
}

/** `/api/turns?runners=1`'s `runners` (rung K.7, PROTOCOL.md "The
 *  runners' series"), a frame at a time as the twists' are
 *  (`decodeTwists`): null when the answer has no `runners` list; a value
 *  that is not a number, or a column shorter than the answer's `count`,
 *  is NaN. */
export function decodeRunners(j: unknown): { names: string[]; frames: FrameRunners[] } | null {
  const o = j as { count?: unknown; runners?: unknown } | null;
  if (!o || !Array.isArray(o.runners) || typeof o.count !== "number") return null;
  const list = o.runners as { name?: unknown; z?: unknown; normal?: unknown; friction?: unknown }[];
  const num = (v: unknown): number => (typeof v === "number" ? v : NaN);
  const col = (v: unknown, f: number): number => (Array.isArray(v) ? num(v[f]) : NaN);
  const frames: FrameRunners[] = [];
  for (let f = 0; f < o.count; f++) frames.push({ z: list.map((s) => col(s?.z, f)), normal: list.map((s) => col(s?.normal, f)), friction: list.map((s) => col(s?.friction, f)) });
  return { names: list.map((s) => (typeof s?.name === "string" ? s.name : "")), frames };
}

/** One frame's twisted segments, in their `names`' order (tendon.npz
 *  `meta.twists`): each one's twist angle (rad) and helix length (m); NaN
 *  where the server sent null. */
export interface FrameTwists {
  angle: number[];
  length: number[];
}

/** `/api/turns?twists=1`'s `twists` (rung J.5, PROTOCOL.md "The twists'
 *  series"), a frame at a time as the springs' are (`decodeSprings`): null
 *  when the answer has no `twists` list; a value that is not a number, or
 *  a column shorter than the answer's `count`, is NaN. */
export function decodeTwists(j: unknown): { names: string[]; frames: FrameTwists[] } | null {
  const o = j as { count?: unknown; twists?: unknown } | null;
  if (!o || !Array.isArray(o.twists) || typeof o.count !== "number") return null;
  const list = o.twists as { name?: unknown; angle?: unknown; length?: unknown }[];
  const num = (v: unknown): number => (typeof v === "number" ? v : NaN);
  const col = (v: unknown, f: number): number => (Array.isArray(v) ? num(v[f]) : NaN);
  const frames: FrameTwists[] = [];
  for (let f = 0; f < o.count; f++) frames.push({ angle: list.map((s) => col(s?.angle, f)), length: list.map((s) => col(s?.length, f)) });
  return { names: list.map((s) => (typeof s?.name === "string" ? s.name : "")), frames };
}

/** One frame's springs, in `SpringsMeta`'s order: each one's force (N,
 *  positive stretched) and length (m); NaN where the server sent null. */
export interface FrameSprings {
  force: number[];
  length: number[];
}

/** The springs a turns answer names (tendon.npz `meta.springs`, the
 *  scene's order). */
export interface SpringsMeta {
  names: string[];
}

/** `/api/turns?springs=1`'s `springs` (rung F.4, PROTOCOL.md "The springs'
 *  series"), a frame at a time as the joints are (`parseJoints`): null when
 *  the answer has no `springs` list (not asked, or a server before F.4,
 *  which leaves the parameter unread); a value that is not a number, or a
 *  column shorter than the answer's `count`, is NaN. */
export function decodeSprings(j: unknown): { meta: SpringsMeta; frames: FrameSprings[] } | null {
  const o = j as { count?: unknown; springs?: unknown } | null;
  if (!o || !Array.isArray(o.springs) || typeof o.count !== "number") return null;
  const list = o.springs as { name?: unknown; force?: unknown; length?: unknown }[];
  const num = (v: unknown): number => (typeof v === "number" ? v : NaN);
  const col = (v: unknown, f: number): number => (Array.isArray(v) ? num(v[f]) : NaN);
  const frames: FrameSprings[] = [];
  for (let f = 0; f < o.count; f++) {
    frames.push({ force: list.map((s) => col(s?.force, f)), length: list.map((s) => col(s?.length, f)) });
  }
  return { meta: { names: list.map((s) => (typeof s?.name === "string" ? s.name : "")) }, frames };
}

/** A scene colour as the server sends it (rung F.3's `"#rrggbb"`), or
 *  null: anything else (absent, null, another form) is no colour, and the
 *  viewer colours by kind as before. */
export function decodeColor(v: unknown): string | null {
  return typeof v === "string" && /^#[0-9a-fA-F]{6}$/.test(v) ? v : null;
}

/** A spring's sizes and colour (`/api/nodes?springs=1&looks=1`, rung
 *  F.4): each the scene's, or null where it gives none (or the answer was
 *  asked without `looks`); a size that is not a positive finite number is
 *  null, so the viewer draws its own and says so. */
export interface SpringLooks {
  diameter: number | null;
  wire_diameter: number | null;
  turns: number | null;
  color: string | null;
}

export function springLooks(s: SpringInfo): SpringLooks {
  const size = (v: unknown): number | null => (typeof v === "number" && Number.isFinite(v) && v > 0 ? v : null);
  return { diameter: size(s.diameter), wire_diameter: size(s.wire_diameter), turns: size(s.turns), color: decodeColor(s.color) };
}

/** The kinds whose display fields `display=1` adds (rung AH.4, 1.23.0;
 *  PROTOCOL.md "The display fields"): a cable of `/api/run`, and in
 *  `/api/nodes` a `wrap` or `drum` node and an entry of `couplings`, `pins`,
 *  `slots`, `screws`, `contacts`, `forces` or `stops`. */
export type DisplayKind = "cable" | "wrap" | "drum" | "coupling" | "pin" | "slot" | "screw" | "contact" | "force" | "stop";

/** The kinds whose sizes `sizes=1` adds (rung AN.10, PROTOCOL.md "The sizes
 *  from the scene"). */
export type SizesKind = "slot" | "contact" | "law" | "force" | "coupling";

/** A coupling's `kind` as the scene gives it. */
export const COUPLING_KIND_WORDS = ["gear", "rack", "worm", "bevel", "belt"] as const;
export type CouplingKindWord = (typeof COUPLING_KIND_WORDS)[number];

/** Each kind's sizes from the scene as the app reads them (null where the
 *  scene gives none, or the answer's value is not one the app can draw: the
 *  rule's is drawn for that size). */
export interface SizesOf {
  slot: { length: number | null };
  contact: { size: number | null };
  law: { size: number | null };
  force: { length: number | null };
  coupling: { kind: CouplingKindWord | null; length: number | null; z: number | null; point: [number, number, number] | null };
}

/** One entry's sizes (`/api/nodes?...&sizes=1`, rung AN.10), each read on
 *  its own, null where absent, null or not drawable (a length not a
 *  positive finite number, a `z` not finite, a `point` not three finite
 *  numbers, a `kind` not one of COUPLING_KIND_WORDS); every other field of
 *  the entry is not read. */
export function decodeSizes<K extends SizesKind>(kind: K, entry: unknown): SizesOf[K] {
  const e = (typeof entry === "object" && entry !== null ? entry : {}) as Record<string, unknown>;
  const finite = (v: unknown): number | null => (typeof v === "number" && Number.isFinite(v) ? v : null);
  const point = (v: unknown): [number, number, number] | null => (Array.isArray(v) && v.length === 3 && v.every((x) => typeof x === "number" && Number.isFinite(x)) ? [v[0], v[1], v[2]] : null);
  const word = (v: unknown): CouplingKindWord | null => ((COUPLING_KIND_WORDS as readonly unknown[]).includes(v) ? (v as CouplingKindWord) : null);
  const out: { [k in SizesKind]: () => SizesOf[k] } = {
    slot: () => ({ length: displayLength(e.length) }),
    contact: () => ({ size: displayLength(e.size) }),
    law: () => ({ size: displayLength(e.size) }),
    force: () => ({ length: displayLength(e.length) }),
    coupling: () => ({ kind: word(e.kind), length: displayLength(e.length), z: finite(e.z), point: point(e.point) }),
  };
  return out[kind]();
}

/** Each kind's display fields as the app reads them: lengths in metres,
 *  tooth counts, a colour.  A field is null where the scene gives none, or
 *  where the answer's value is not one the app can draw: the rule's default
 *  is drawn for that field, never a half-read value. */
export interface CableDisplay { width: number | null }
export interface WrapDisplay { width: number | null; color: string | null }
export interface DrumDisplay { length: number | null; color: string | null }
export interface CouplingDisplay {
  face_width: number | null;
  teeth_a: number | null;
  teeth_b: number | null;
  /** Each side's pitch radius as the scene gives it (deriving the ratio,
   *  or drawn beside a typed one: ruling Q2 (a)); the server's
   *  `drawn_radius_a` and `drawn_radius_b`. */
  radius_a: number | null;
  radius_b: number | null;
  color: string | null;
}
export interface DiameterDisplay { diameter: number | null }
export interface ContactDisplay { color: string | null }
/** A force law's: its glyph's size and the scene's colour (the server's
 *  `scene_color`; its `color` is `looks=1`'s, the kind's palette colour). */
export interface ForceDisplay { size: number | null; color: string | null }
export interface StopDisplay { depth: number | null; color: string | null }

export interface DisplayOf {
  cable: CableDisplay;
  wrap: WrapDisplay;
  drum: DrumDisplay;
  coupling: CouplingDisplay;
  pin: DiameterDisplay;
  slot: DiameterDisplay;
  screw: DiameterDisplay;
  contact: ContactDisplay;
  force: ForceDisplay;
  stop: StopDisplay;
}

/** A display length as the app takes it: a positive finite number, else
 *  null (the rule's). */
function displayLength(v: unknown): number | null {
  return typeof v === "number" && Number.isFinite(v) && v > 0 ? v : null;
}

/** A tooth count as the app takes it: a whole number of at least one, else
 *  null. */
function displayCount(v: unknown): number | null {
  return typeof v === "number" && Number.isInteger(v) && v >= 1 ? v : null;
}

/** One entry's display fields (`/api/run?display=1`'s cable, `/api/nodes?
 *  ...&display=1`'s node or item, rung AH.4), decoded into its kind's info:
 *  each field the kind has read on its own, null where it is absent, null,
 *  or not a value the app can draw (a length not a positive finite number,
 *  a count not whole, a colour not `#rrggbb`), so a malformed field is
 *  dropped and drawn by the rule, never drawn half; every other field of
 *  the entry, a newer release's among them, is not read. */
export function decodeDisplay<K extends DisplayKind>(kind: K, entry: unknown): DisplayOf[K] {
  const e = (typeof entry === "object" && entry !== null ? entry : {}) as Record<string, unknown>;
  const out: { [k in DisplayKind]: () => DisplayOf[k] } = {
    cable: () => ({ width: displayLength(e.width) }),
    wrap: () => ({ width: displayLength(e.width), color: decodeColor(e.color) }),
    drum: () => ({ length: displayLength(e.length), color: decodeColor(e.color) }),
    coupling: () => ({
      face_width: displayLength(e.face_width),
      teeth_a: displayCount(e.teeth_a),
      teeth_b: displayCount(e.teeth_b),
      radius_a: displayLength(e.drawn_radius_a),
      radius_b: displayLength(e.drawn_radius_b),
      color: decodeColor(e.color),
    }),
    pin: () => ({ diameter: displayLength(e.diameter) }),
    slot: () => ({ diameter: displayLength(e.diameter) }),
    screw: () => ({ diameter: displayLength(e.diameter) }),
    contact: () => ({ color: decodeColor(e.color) }),
    force: () => ({ size: displayLength(e.size), color: decodeColor(e.scene_color) }),
    stop: () => ({ depth: displayLength(e.depth), color: decodeColor(e.color) }),
  };
  return out[kind]();
}

/** Every body's and cable's scene colour in the summary's order (`/api/run
 *  ?looks=1`, rung F.4), null where it has none. */
export function runColors(r: RunSummary): { bodies: (string | null)[]; cables: (string | null)[] } {
  return { bodies: r.bodies.map((b) => decodeColor(b.color)), cables: r.cables.map((c) => decodeColor(c.color)) };
}

export async function getJson(path: string, signal?: AbortSignal): Promise<unknown> {
  return (await get(path, signal)).json();
}

export async function getEvents(id: string): Promise<RunEvent[]> {
  // cords=1 (rung M.4a): each event's tendon cord named by the server, where `cable` is null for
  // a tendon run (its cords are not the scene's top-level cables)
  return ((await (await get(`/api/events?run=${q(id)}&cords=1`)).json()) as { events: RunEvent[] }).events;
}

export async function getBinary(path: string, signal?: AbortSignal): Promise<ArrayBuffer> {
  return (await get(path, signal)).arrayBuffer();
}

export function framesUrl(id: string, start: number, count: number): string {
  return `/api/frames?run=${q(id)}&start=${start}&count=${count}`;
}

/** The server builds mesh URLs with the run id and body name unescaped
 *  (they hold '/', and a body name may hold anything); re-escape the query
 *  values so a '&' or '#' in a name cannot cut the URL short. */
export function meshUrl(id: string, body: string, faces?: number): string {
  return `/api/mesh?run=${q(id)}&body=${q(body)}` + (faces !== undefined ? `&faces=${faces}` : "");
}
