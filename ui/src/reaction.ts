// The joints' reactions in the viewer (rung AA.7, 1.17.0; goal-v1.17.0's
// item 6, the app half).  Pure: the series' decoding, a reaction's size
// and the body's hover line; frames.ts asks for the series, plot.ts and
// export.ts plot and export it, main.ts only wires.
//
// Why.  1.17.0 writes, for a run with a chained body or a pin (the owner's
// ruling 5 (a)), each body's joint reaction: `reaction_force` and
// `reaction_moment` in tendon.npz (F x bodies x 3, world vectors, named by
// `meta.reactions`, every body of the scene in its order), what a printed
// pin carries.  AA.6 serves them (`/api/turns?reactions=1`, the last
// field, `reactions: []` for a run whose file has none).  Here they become
// what a maker reads: each body's reaction force and moment plotted at
// their size (the vector's length, as a contact's friction is: the vector
// turns with the bodies, so no fixed component says what the pin
// carries), exported in the CSV, and named in the body's hover at the
// frame shown (the owner's ruling 7 (a): the body's hover names its
// joint's reaction; the peer of a cord's hover naming its tension).

import { quiet } from "./units";

export type V3 = [number, number, number];

/** One frame's reactions, an entry each in the series' order
 *  (`meta.reactions`, the scene's bodies): the force the body's parent (or
 *  the world) exerts on it through its joint (N, world) and its moment
 *  about the joint's point (N m, world); NaN where the answer gave null. */
export interface FrameReactions {
  force: V3[];
  moment: V3[];
}

const NAN3: V3 = [NaN, NaN, NaN];
const numOrNaN = (v: unknown): number => (typeof v === "number" && Number.isFinite(v) ? v : NaN);
const v3OrNaN = (v: unknown): V3 => (Array.isArray(v) && v.length === 3 ? [numOrNaN(v[0]), numOrNaN(v[1]), numOrNaN(v[2])] : NAN3);

/** `/api/turns?reactions=1`'s `reactions` (rung AA.6): the bodies' names
 *  in the series' order and a frame each over the answer's `count`, or
 *  null where the answer has no such list (a server before AA.6, an answer
 *  not asked for it).  A run that wrote none answers `[]`: no names, and
 *  `count` empty frames. */
export function decodeReactions(j: unknown): { names: string[]; frames: FrameReactions[] } | null {
  const o = j as { count?: unknown; reactions?: unknown } | null;
  if (!o || !Array.isArray(o.reactions)) return null;
  const list = o.reactions as ({ name?: unknown; force?: unknown; moment?: unknown } | null)[];
  const count = typeof o.count === "number" && Number.isInteger(o.count) && o.count >= 0 ? o.count : Math.max(0, ...list.map((r) => (Array.isArray(r?.force) ? r.force.length : 0)));
  const arr = (v: unknown, k: number): unknown => (Array.isArray(v) ? v[k] : undefined);
  const frames: FrameReactions[] = [];
  for (let k = 0; k < count; k++) {
    frames.push({
      force: list.map((r) => v3OrNaN(arr(r?.force, k))),
      moment: list.map((r) => v3OrNaN(arr(r?.moment, k))),
    });
  }
  return { names: list.map((r) => (typeof r?.name === "string" ? r.name : "")), frames };
}

/** A reaction's size: the world vector's length (N for the force, N m for
 *  the moment), the one value a frame the plot and the export show; NaN
 *  where not known. */
export function reactionSize(v: readonly number[] | null | undefined): number {
  if (!v || v.length !== 3) return NaN;
  return Math.hypot(v[0]!, v[1]!, v[2]!);
}

/** A body's reaction at a frame: its force's and its moment's size, or
 *  null where the series does not name the body (none asked, refused, a
 *  run without reactions) or the frame does not hold it. */
export function reactionAt(names: readonly string[] | null, body: string, f: FrameReactions | null | undefined): { force: number; moment: number } | null {
  const i = names ? names.indexOf(body) : -1;
  if (i < 0 || !f) return null;
  const force = reactionSize(f.force[i]);
  const moment = reactionSize(f.moment[i]);
  return Number.isFinite(force) || Number.isFinite(moment) ? { force, moment } : null;
}

/** The body's hover line for its joint's reaction (the owner's ruling 7
 *  (a)): "its joint's reaction: force <F>, moment <M>" in the
 *  settings' units (`fmt`: units.ts fmtForce and fmtTorque), a size each;
 *  a fixed body's "joint" is what holds it to the world.  Empty where
 *  `at` is null: the hover says nothing it does not know.  `scale`: each
 *  quantity's size in the run (plot.ts quantityScale), under a millionth
 *  of which a size is the solver's residue and reads 0 (units.ts `quiet`,
 *  the read-out's and the plot's rule): a planar chain's moment across
 *  its hinges is residue, 4.5e-9 N m on the ladder's chain, not a load
 *  worth naming.  Text, not markup. */
export function reactionLine(at: { force: number; moment: number } | null, fmt: { force: (n: number) => string; torque: (nm: number) => string }, scale: { force: number; moment: number } = { force: 0, moment: 0 }): string {
  if (!at) return "";
  const w = (v: number, s: number, f: (x: number) => string): string => (Number.isFinite(v) ? f(quiet(v, s)) : "-");
  return `its joint's reaction: force ${w(at.force, scale.force, fmt.force)}, moment ${w(at.moment, scale.moment, fmt.torque)}`;
}

/** Whether a run's store asks for the reactions (rung AA.7): where it
 *  reads the run's tendon.npz for another series already (`tendonRead`:
 *  its cords' turns, its springs', twists', couplings', pins', screws',
 *  contacts' or laws'), or where a body sits on another (`parent`: a
 *  chain, the run that writes them, AA.3).  A run with neither may have
 *  no tendon.npz at all (a particle run), and the server answers its
 *  turns 404, a failed load in the console: not asked.  Whether the run
 *  wrote reactions is said by the first answer (`[]`: none, frames.ts asks
 *  no more). */
export function reactionsAsked(tendonRead: boolean, bodies: readonly { parent?: string | null }[]): boolean {
  return tendonRead || bodies.some((b) => typeof b.parent === "string" && b.parent !== "");
}
