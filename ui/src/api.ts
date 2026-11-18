// The server's JSON (PROTOCOL.md) as types, and the fetch helpers.  URLs are
// relative ("api/..."), never absolute: the app is served at / by the server
// and through Vite's proxy in development, and a forwarded port may put a
// path prefix in front of both.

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
  type: "end" | "via" | "wrap" | "drum";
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
  z?: number;
  wound?: number;
  psi?: number | null;
  /** A via's bend radius as the scene gives it (an edge or rim guide at
   *  it), the cord's centre line's; null where it gives none (rung N.3,
   *  `/api/nodes?bends=1`). */
  bend_radius?: number | null;
}

export interface CableNodes {
  name: string;
  diameter: number;
  nodes: NodeInfo[];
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
}

/** `/api/nodes`: every tendon cord of the run's scene (none for a particle
 *  scene); `exact` false when the server could only sketch the lay; the
 *  springs when asked for (`springs=1`; absent from a server before rung
 *  E.3, which refuses the parameter: `getNodes` asks again without it). */
export interface NodesAnswer {
  cables: CableNodes[];
  exact: boolean;
  springs?: SpringInfo[];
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
  constructor(readonly status: number, message: string) {
    super(message);
  }
}

/** A server path ("/api/...") as a URL relative to the page. */
export function rel(path: string): string {
  return path.startsWith("/") ? path.slice(1) : path;
}

async function get(path: string, signal?: AbortSignal): Promise<Response> {
  const r = await fetch(rel(path), { signal });
  if (!r.ok) {
    let detail = r.statusText;
    try {
      const j = (await r.json()) as { detail?: unknown };
      if (j.detail !== undefined) detail = String(j.detail);
    } catch {
      /* not JSON: keep the status text */
    }
    throw new ApiError(r.status, `${r.status} ${detail}`);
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

export async function getRun(id: string): Promise<RunSummary> {
  // chain=1 (rung M.4b): each body's parent, so the read-out can name it and measure a chained
  // slide on it
  return (await (await get(`/api/run?run=${q(id)}&chain=1`)).json()) as RunSummary;
}

export async function getNodes(id: string, bends = false, springs = false): Promise<NodesAnswer> {
  const ask = async (sp: boolean): Promise<NodesAnswer> =>
    (await (await get(`/api/nodes?run=${q(id)}${bends ? "&bends=1" : ""}${sp ? "&springs=1" : ""}`)).json()) as NodesAnswer;
  if (!springs) return ask(false);
  try {
    return await ask(true);
  } catch (e) {
    // a server before rung E.3 refuses the parameter by name (422): the
    // cords as it gives them, and no springs (as the joints are asked
    // again without them, frames.ts)
    if (e instanceof ApiError && e.status === 422) return ask(false);
    throw e;
  }
}

/** `/api/turns` for frames start .. start + count - 1 (rung N.3): each
 *  wrap's theta and each drum's wound length a frame, from tendon.npz;
 *  `joints` (rung N.6) adds each moving body's drive and each stop's
 *  force over the same frames. */
export function turnsUrl(id: string, start: number, count: number, joints = false): string {
  // the joints with their rates (rung M.6: the speed at the run's ends)
  return `/api/turns?run=${q(id)}&start=${start}&count=${count}${joints ? "&joints=1&rates=1" : ""}`;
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
