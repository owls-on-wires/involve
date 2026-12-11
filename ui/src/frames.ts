// FrameStore: a run's frames, streamed from the server in chunks.
//
// A finished run is fetched chunk by chunk (the server's chunk_frames at a
// time, ~1 MB) in the background, starting at the frame being looked at and
// running to the end, then wrapping to fill what lies before it.  Playback
// starts as soon as the first chunk is in; the timeline draws the loaded
// ranges; a scrub to a frame not yet loaded moves that frame's chunk to the
// front of the queue.  Chunks are aligned to multiples of chunk_frames so a
// re-prioritised fetch never overlaps one already in flight.
//
// Phase 2 (a live run): the same decoder's output arrives over a WebSocket,
// one chunk per message, through add() - nothing else here changes.
//
// A tendon run's cords are drawn through their wraps and round their drums
// (rope.ts), which takes each frame's turns as well as its points: for such
// a run (`turnsFor`, the cords' names) each chunk's /api/turns is fetched
// beside its frames and the two arrive together, so a frame is never shown
// without them.  A turns request the server refuses (a 4xx, a 500) leaves
// its frames drawn through their points (the message kept in
// `turnsError`), never unshown; one that fails for a reason the server may
// get over (no answer, a 503) fails its chunk, asked again with its frames
// (rung AE.3: before it, such a chunk was counted loaded without its turns
// and joints for good, issue 0005's F-2 nulls).  The
// same request carries the run's joints (`&joints=1`, rung N.6: each
// moving body's drive and each stop's force, what the read-out and the
// plot show); their names come once, in `jointsMeta`.  A server that
// refuses the joints (a 422: the file's `dofs` or `stops` are not the
// scene's joints, a scene edited after its run) refuses the whole answer,
// so the chunk's turns are asked for again without them and every later
// chunk asks without them: a joints refusal costs the forces alone, never
// the cords' wraps (N.3's drawing; the verifier of N.6 part 2 found a
// pulley's wrap lost to it).  The refusal is kept in `jointsError`, and
// the read-out says the forces were not read.
//
// A run with springs (rung F.6, 1.7.0) asks each chunk's springs on the
// same request (`&springs=1`, rung F.4: each spring's force and length a
// frame, tendon.npz's `spring_force` and `spring_length`), their names
// once in `springsMeta`, so a spring is a quantity of the plot and the
// export as a stop's force is.  A 422 of a request carrying both is
// asked again without the springs: read so, the springs were the
// refusal (`springsError`, never asked again) and the joints are kept;
// refused again, the joints were (`jointsError`), and the springs are
// asked alone.  So a refusal costs what the server refuses and nothing
// beside it: the springs' series, the joints' forces, never the cords'
// wraps.
//
// A chunk that fails because the server could not be reached or was busy
// (no answer, a 502, 503, 504 or 429: retry.ts) is asked for again after
// a delay that doubles, for as long as the run is open; one the server
// refused (a 4xx, a 500) is not - a broken file stays broken - and a scrub
// there asks again.  Before rung N.6a no failed chunk was asked again, so
// a server stopped and started under a streaming run left a gap in the
// timeline and its red message for good (REPORT.md, the checker's B-12).
// `error` holds the last failure while any chunk is still failing; it is
// cleared when the last of them comes in.

import { decodeChunk, type Frame } from "./decode";
import { getBinary, framesUrl, getJson, turnsUrl } from "./api";
import { parseTurns, type CordTurns } from "./rope";
import { parseJoints, type FrameJoints, type JointsMeta } from "./readout";
import { decodeRunners, decodeSprings, decodeTwists, type FrameRunners, type FrameSprings, type FrameTwists, type SpringsMeta } from "./api";
import { decodeCouplings, type FrameCouplings } from "./coupling";
import { decodePins, type FramePins, type PinSeries } from "./pin";
import { decodeScrewParts, type FrameJointSprings, type FrameScrews } from "./screw";
import { momentPeaks } from "./jointspring";
import { decodeContacts, normalPeaks, type FrameContacts } from "./contact";
import { decodeLaws, forcePeaks, type FrameLaws } from "./law";
import { decodeForces, type FrameForces } from "./forcelaw";
import { stopPeaks } from "./stop";
import { decodeReactions, type FrameReactions } from "./reaction";
import { decodeCoords, type CoordsBody, type FrameCoords } from "./coords";
import type { PlotFrame } from "./plot";
import { failureStatus, retryDelay, retryable, turnsWithoutJoints } from "./retry";

/** A chunk's answer from /api/turns: its turns, and its joints and its
 *  springs where they were asked and read. */
interface TurnsAnswer {
  turns: (CordTurns | null)[][];
  joints: FrameJoints[] | null;
  springs: FrameSprings[] | null;
}

// Chunks in flight at once: two keep the connection busy while one decodes,
// without letting a scrub's chunk queue behind many others.
const PARALLEL = 2;

export class FrameStore {
  readonly frames: (Frame | undefined)[];
  private readonly nChunks: number;
  private readonly chunkState: Uint8Array; // 0 wanted, 1 in flight, 2 loaded
  private readonly order: number[] = [];
  private inFlight = 0;
  private readonly abort = new AbortController();
  loaded = 0;
  error: string | null = null;
  // the chunks whose last fetch failed and are asked again, and how many
  // times each has; and every chunk whose last fetch failed
  private readonly failing = new Map<number, number>();
  private readonly failed = new Set<number>();
  private readonly timers = new Set<ReturnType<typeof setTimeout>>();
  onChange: () => void = () => {};

  turnsError: string | null = null;
  /** The run's joints as its tendon.npz names them (the first turns
   *  answer's), or null: not known yet, or a run with none. */
  jointsMeta: JointsMeta | null = null;
  /** The server's refusal of the joints (the turns read without them),
   *  or null; once set, no chunk asks for the joints again. */
  jointsError: string | null = null;
  private askJoints = true;

  /** The run's springs as its tendon.npz names them (the first answer
   *  that carried them), or null: not known yet, none asked, or refused. */
  springsMeta: SpringsMeta | null = null;
  /** The server's refusal of the springs' series, or null; once set, no
   *  chunk asks for them again. */
  springsError: string | null = null;
  /** Each frame's springs (rung F.6), beside `frames` (decode.ts's Frame
   *  is the frames' own record): undefined until its chunk is in. */
  readonly springFrames: (FrameSprings | undefined)[];
  private askSprings: boolean;

  /** Rung J.6: the run's twisted segments as its tendon.npz names them
   *  (`meta.twists`, the first answer's), or null: not known yet, none
   *  asked, or refused.  Each chunk's twists are their own request
   *  (`/api/turns?twists=1`), beside the frames: a failure the server may
   *  get over fails the chunk, which is asked again as its frames are; a
   *  refusal costs the twisted tube alone (`twistsError`, never asked
   *  again), the cords still drawn through their points. */
  twistNames: string[] | null = null;
  twistsError: string | null = null;
  private askTwists: boolean;

  /** Rung K.8: the run's runners as its tendon.npz names them
   *  (`meta.runners`, `cable:k:body:guide`, the first answer's), or null:
   *  not known yet, none asked, or refused.  Asked in the twists' request
   *  (`&runners=1`, rung K.7), for a run whose scene has a runner: a
   *  sleeve's sections are laid at its runners' places, so a refusal of
   *  the runners is asked again without them (the tubes then not drawn:
   *  a section laid where the scene put it would be a silent lay in the
   *  solve's place, `runnersError` says why). */
  runnerNames: string[] | null = null;
  runnersError: string | null = null;
  private askRunners: boolean;

  /** Rung U.7 (1.12.0): the run's couplings as its tendon.npz names them
   *  (`meta.couplings`, the first answer's), or null: not known yet, none
   *  asked, or refused.  Each chunk's couplings are their own request
   *  (`/api/turns?couplings=1`), as the twists' are: a failure the server
   *  may get over fails the chunk, which is asked again; a refusal costs
   *  the couplings' numbers alone (`couplingsError`, never asked again),
   *  the circles still drawn from the poses. */
  couplingNames: string[] | null = null;
  couplingsError: string | null = null;
  private askCouplings: boolean;

  /** Rung W.7 (1.13.0): the run's pins and slots as `/api/turns?pins=1`
   *  names them (the pins then the slots, each with its normals: pin.ts
   *  decodePins, the first answer's), or null: not known yet, none asked,
   *  or refused.  Their own request each chunk, as the couplings'; a
   *  refusal costs their numbers alone (`pinsError`, never asked again),
   *  the pins still drawn from the poses. */
  pinSeries: PinSeries[] | null = null;
  pinsError: string | null = null;
  private askPins: boolean;

  /** Rung X.7 (1.14.0): the run's screws (each one's body) and joint
   *  springs as `/api/turns?screws=1&joint_springs=1` names them (the
   *  first answer's meta.screws and meta.joint_springs), or null: not
   *  known yet, none asked, or refused.  Their own request each chunk, as
   *  the pins'; a refusal costs their numbers alone (`screwsError`, never
   *  asked again), the pitch lines and coils still drawn from the poses. */
  screwNames: string[] | null = null;
  jointSpringNames: string[] | null = null;
  screwsError: string | null = null;
  private askScrews: boolean;
  /** Each joint spring's largest |moment| over the frames loaded (the
   *  run's once it is complete: jointspring.ts momentPeaks), the top of
   *  its coil's colour scale. */
  jointSpringPeaks: number[] = [];

  /** Rung Y.8 (1.15.0): the run's contacts as `/api/turns?contacts=1`
   *  names them (the first answer's meta.contacts), or null: not known yet,
   *  none asked, or refused.  Their own request each chunk, as the pins';
   *  a refusal costs their numbers alone (`contactsError`, never asked
   *  again): no mark is drawn without a force. */
  contactNames: string[] | null = null;
  contactsError: string | null = null;
  private askContacts: boolean;
  /** Each contact's largest normal force over the frames loaded (the
   *  run's once it is complete: contact.ts normalPeaks), the top of its
   *  mark's scale. */
  contactPeaks: number[] = [];
  /** Each stop's largest |force| over the frames loaded (rung AH.1, 1.23.0:
   *  stop.ts stopPeaks over the joints' `force`, in `jointsMeta.stops`'
   *  order; the run's once it is complete), the top of its colour's scale. */
  stopPeaks: number[] = [];

  /** Rung Z.7 (1.16.0): the run's laws as `/api/turns?laws=1` names them
   *  (the first answer's meta.laws), or null: not known yet, none asked,
   *  or refused.  Their own request each chunk, as the contacts'; a
   *  refusal costs their numbers alone (`lawsError`, never asked again). */
  lawNames: string[] | null = null;
  lawsError: string | null = null;
  private askLaws: boolean;
  /** Each law's largest |force| over the frames loaded (the run's once it
   *  is complete: law.ts forcePeaks), the top of its profile's colour
   *  scale. */
  lawPeaks: number[] = [];

  /** Rung AA.7 (1.17.0): the bodies whose joint reactions the run wrote,
   *  as `/api/turns?reactions=1` names them (the first answer's
   *  meta.reactions: every body of the scene), or null: not known yet,
   *  none asked, refused, or a run that wrote none.  Their own request each
   *  chunk, as the laws'.  Whether a run wrote them is not known before
   *  its first answer (the owner's ruling 5 (a): only a run with a chained
   *  body or a pin, and a world joint's pin is in no answer the app has
   *  before), so they are asked of every run whose tendon.npz the store
   *  reads, and no more after the first answer naming none (`[]`): at most
   *  the chunks in flight with it (`PARALLEL`) ask in vain.  A refusal
   *  costs their numbers alone (`reactionsError`, never asked again). */
  reactionNames: string[] | null = null;
  reactionsError: string | null = null;
  private askReactions: boolean;
  /** Rung AC.9 (1.19.0): the run's bodies of more than one coordinate as
   *  `/api/turns?coords=1` names them (the first answer's: each body, its
   *  kind and its columns' meta.coords names), or null: not known yet,
   *  none asked, or refused.  Asked, a request of its own each chunk as
   *  the reactions', only of a run whose summary has such a body (a
   *  `joint`, rung AC.8), so no other run's requests change; a refusal
   *  costs their numbers alone (`coordsError`, never asked again). */
  coordsBodies: CoordsBody[] | null = null;
  coordsError: string | null = null;
  private askCoords: boolean;
  /** Rung AD.7 (1.20.0): the run's force laws as `/api/turns?forces=1`
   *  names them (the first answer's meta.forces), or null: not known yet,
   *  none asked, or refused.  Asked, a request of its own each chunk as the
   *  laws', only of a run whose scene has a force law (`/api/nodes?forces=1`
   *  listed one), so no other run's requests change; a refusal costs their
   *  numbers alone (`forcesError`, never asked again). */
  forceNames: string[] | null = null;
  forcesError: string | null = null;
  private askForces: boolean;

  constructor(
    readonly runId: string,
    readonly total: number,
    readonly chunkFrames: number,
    startAt = 0,
    readonly turnsFor: string[] | null = null,
    springs = false,
    twists = false,
    runners = false,
    couplings = false,
    pins = false,
    screws = false,
    contacts = false,
    laws = false,
    reactions = false,
    coords = false,
    forces = false,
  ) {
    this.frames = new Array<Frame | undefined>(total);
    this.springFrames = new Array<FrameSprings | undefined>(total);
    this.askSprings = springs;
    this.askTwists = twists;
    this.askRunners = twists && runners;
    this.askCouplings = couplings;
    this.askPins = pins;
    this.askScrews = screws;
    this.askContacts = contacts;
    this.askLaws = laws;
    this.askReactions = reactions;
    this.askCoords = coords;
    this.askForces = forces;
    this.nChunks = Math.ceil(total / chunkFrames);
    this.chunkState = new Uint8Array(this.nChunks);
    const c0 = Math.min(Math.floor(startAt / chunkFrames), Math.max(this.nChunks - 1, 0));
    for (let k = 0; k < this.nChunks; k++) this.order.push((c0 + k) % this.nChunks);
    this.pump();
  }

  get complete(): boolean {
    return this.loaded >= this.total;
  }

  has(i: number): boolean {
    return this.frames[i] !== undefined;
  }

  /** Fetch the chunk holding frame i next (a scrub ahead of the stream). */
  prioritise(i: number): void {
    const c = Math.floor(i / this.chunkFrames);
    if (c < 0 || c >= this.nChunks || this.chunkState[c] !== 0) return;
    // (a chunk whose fetch failed is no longer queued: a scrub there asks again)
    const at = this.order.indexOf(c);
    if (at >= 0) this.order.splice(at, 1);
    this.order.unshift(c);
    this.pump();
  }

  /** The loaded frames as [first, last] ranges, for the timeline. */
  ranges(): [number, number][] {
    const out: [number, number][] = [];
    let s = -1;
    for (let c = 0; c <= this.nChunks; c++) {
      const ok = c < this.nChunks && this.chunkState[c] === 2;
      if (ok && s < 0) s = c;
      if (!ok && s >= 0) {
        out.push([s * this.chunkFrames, Math.min(c * this.chunkFrames, this.total) - 1]);
        s = -1;
      }
    }
    return out;
  }

  /** A decoded chunk, from a fetch now or (phase 2) a live push, with
   *  its frames' turns if it has them (one a frame, from its first). */
  add(
    buf: ArrayBuffer,
    turns: (CordTurns | null)[][] | null = null,
    joints: FrameJoints[] | null = null,
    springs: FrameSprings[] | null = null,
    twists: FrameTwists[] | null = null,
    runners: FrameRunners[] | null = null,
    couplings: FrameCouplings[] | null = null,
    pins: FramePins[] | null = null,
    screws: { screws: FrameScrews[] | null; jointSprings: FrameJointSprings[] | null } | null = null,
    contacts: FrameContacts[] | null = null,
    laws: FrameLaws[] | null = null,
    reactions: FrameReactions[] | null = null,
    coords: FrameCoords[] | null = null,
    forces: FrameForces[] | null = null,
  ): void {
    const { header, frames } = decodeChunk(buf);
    frames.forEach((f, k) => {
      const i = header.first + k;
      if (turns?.[k]) f.turns = turns[k];
      if (joints?.[k]) f.joints = joints[k];
      if (twists?.[k]) f.twists = twists[k];
      if (runners?.[k]) f.runners = runners[k];
      if (couplings?.[k]) f.couplings = couplings[k];
      if (pins?.[k]) f.pins = pins[k];
      if (screws?.screws?.[k]) f.screws = screws.screws[k];
      if (screws?.jointSprings?.[k]) f.jointSprings = screws.jointSprings[k];
      if (contacts?.[k]) f.contacts = contacts[k];
      if (laws?.[k]) f.laws = laws[k];
      if (reactions?.[k]) f.reactions = reactions[k];
      if (coords?.[k]) f.coords = coords[k];
      if (forces?.[k]) f.forces = forces[k];
      if (i < this.total && this.frames[i] === undefined) {
        this.frames[i] = f;
        if (springs?.[k]) this.springFrames[i] = springs[k];
        this.loaded++;
      }
    });
    // the joint springs' colour scale grows with the frames come in
    // (rung X.7)
    if (screws?.jointSprings?.length) {
      const n = screws.jointSprings[0]!.moment.length;
      const now = momentPeaks(n, screws.jointSprings);
      this.jointSpringPeaks = now.map((m, k) => Math.max(m, this.jointSpringPeaks[k] ?? 0));
    }
    // the stops' colour scale likewise, from the joints (rung AH.1)
    if (joints?.length) {
      const now = stopPeaks(joints[0]!.force.length, joints);
      this.stopPeaks = now.map((m, k) => Math.max(m, this.stopPeaks[k] ?? 0));
    }
    // the contacts' marks' scale likewise (rung Y.8)
    if (contacts?.length) {
      const now = normalPeaks(contacts[0]!.normal.length, contacts);
      this.contactPeaks = now.map((m, k) => Math.max(m, this.contactPeaks[k] ?? 0));
    }
    // the laws' colour scale likewise (rung Z.7)
    if (laws?.length) {
      const now = forcePeaks(laws[0]!.force.length, laws);
      this.lawPeaks = now.map((m, k) => Math.max(m, this.lawPeaks[k] ?? 0));
    }
  }

  /** Frame i as the plot reads it (plot.ts `PlotFrame`): the frame with
   *  its springs when the run has them; undefined when not loaded. */
  plotFrame(i: number): PlotFrame | undefined {
    const f = this.frames[i];
    if (!f) return undefined;
    const s = this.springFrames[i];
    return s ? { ...f, springs: s } : f;
  }

  dispose(): void {
    this.abort.abort();
    this.order.length = 0;
    for (const h of this.timers) clearTimeout(h);
    this.timers.clear();
  }

  /** Whether the last fetch of the chunk holding frame i failed (the
   *  first frame's wait gives up on its own chunk's failure, not on
   *  another's). */
  failedAt(i: number): boolean {
    return this.failed.has(Math.floor(i / this.chunkFrames));
  }

  /** Chunks waiting to be asked again after a failure the server may get
   *  over (for the tests and the clock). */
  get retrying(): number {
    return this.failing.size;
  }

  /** One chunk's turns, with the joints and the springs while the server
   *  has not refused them; on a refusal, asked again without what it
   *  refused (the header's last paragraphs). */
  private turnsAndJoints(start: number, count: number, names: string[]): Promise<TurnsAnswer> {
    const refused = (e: unknown): boolean => !this.abort.signal.aborted && turnsWithoutJoints(failureStatus(e));
    // one request, read; no asking again (`ask`'s)
    const once = (joints: boolean, springs: boolean): Promise<TurnsAnswer> =>
      getJson(turnsUrl(this.runId, start, count, joints, springs), this.abort.signal).then((j) => {
        const jt = joints ? parseJoints(j) : null;
        if (jt && !this.jointsMeta) this.jointsMeta = jt.meta;
        const sp = springs ? decodeSprings(j) : null;
        if (sp && !this.springsMeta) this.springsMeta = sp.meta;
        return { turns: parseTurns(j, names), joints: jt?.frames ?? null, springs: sp?.frames ?? null };
      });
    const ask = (joints: boolean, springs: boolean): Promise<TurnsAnswer> =>
      once(joints, springs).catch((e: unknown) => {
        if (!refused(e)) throw e;
        if (springs) {
          // which was refused: one request without the springs, read as
          // is (attempt 3: through `ask`, its own recovery from a joints
          // refusal came back as an answer, and the springs were blamed
          // and dropped for the joints' refusal; frames.test.ts)
          return once(joints, false).then(
            (r) => {
              this.refuseSprings(e);
              return r;
            },
            (e2: unknown) => {
              // without the springs refused again: the joints were (or,
              // with none asked, the turns themselves, which fail the
              // chunk's turns as before)
              if (!joints || !refused(e2)) throw e2;
              this.refuseJoints(e2);
              return ask(false, true);
            },
          );
        }
        if (joints) {
          this.refuseJoints(e);
          return ask(false, false);
        }
        throw e;
      });
    return ask(this.askJoints, this.askSprings);
  }

  private refuseJoints(e: unknown): void {
    this.askJoints = false;
    this.jointsError ??= e instanceof Error ? e.message : String(e);
    console.warn(`joints refused, turns asked without them: ${this.jointsError}`);
  }

  private refuseTwists(e: unknown): void {
    this.askTwists = false;
    this.twistsError ??= e instanceof Error ? e.message : String(e);
    console.warn(`twists refused, the twisted tube not drawn: ${this.twistsError}`);
  }

  private refuseRunners(e: unknown): void {
    this.askRunners = false;
    this.runnersError ??= e instanceof Error ? e.message : String(e);
    console.warn(`runners refused, the sleeves' sections not laid: ${this.runnersError}`);
  }

  /** One chunk's twisted segments (rung J.6) and runners (rung K.8), or
   *  null: none asked, or refused (`refuseTwists`, `refuseRunners`); a
   *  failure worth asking again fails the chunk.  The runners ride on the
   *  twists' request: refused, it is asked again without them. */
  private twistsOf(start: number, count: number): Promise<{ twists: FrameTwists[] | null; runners: FrameRunners[] | null } | null> {
    if (!this.askTwists) return Promise.resolve(null);
    const ask = (runners: boolean): Promise<{ twists: FrameTwists[] | null; runners: FrameRunners[] | null } | null> =>
      getJson(turnsUrl(this.runId, start, count, false, false, true, runners), this.abort.signal).then(
        (j) => {
          const tw = decodeTwists(j);
          if (tw && !this.twistNames) this.twistNames = tw.names;
          const rn = runners ? decodeRunners(j) : null;
          if (rn && !this.runnerNames) this.runnerNames = rn.names;
          return { twists: tw?.frames ?? null, runners: rn?.frames ?? null };
        },
        (e: unknown) => {
          if (this.abort.signal.aborted || retryable(failureStatus(e))) throw e;
          if (runners) {
            this.refuseRunners(e);
            return ask(false);
          }
          this.refuseTwists(e);
          return null;
        },
      );
    return ask(this.askRunners);
  }

  /** One chunk's pins and slots (rung W.7), or null: none asked, or
   *  refused (`pinsError`); a failure worth asking again fails the chunk. */
  private pinsOf(start: number, count: number): Promise<FramePins[] | null> {
    if (!this.askPins) return Promise.resolve(null);
    return getJson(turnsUrl(this.runId, start, count, false, false, false, false, false, true), this.abort.signal).then(
      (j) => {
        const p = decodePins(j);
        if (p && !this.pinSeries) this.pinSeries = p.series;
        return p?.frames ?? null;
      },
      (e: unknown) => {
        if (this.abort.signal.aborted || retryable(failureStatus(e))) throw e;
        this.askPins = false;
        this.pinsError ??= e instanceof Error ? e.message : String(e);
        console.warn(`pins refused, their reactions not read: ${this.pinsError}`);
        return null;
      },
    );
  }

  /** One chunk's screws and joint springs (rung X.7), or null: none
   *  asked, or refused (`screwsError`); a failure worth asking again fails
   *  the chunk. */
  private screwsOf(start: number, count: number): Promise<{ screws: FrameScrews[] | null; jointSprings: FrameJointSprings[] | null } | null> {
    if (!this.askScrews) return Promise.resolve(null);
    return getJson(turnsUrl(this.runId, start, count, false, false, false, false, false, false, true), this.abort.signal).then(
      (j) => {
        const p = decodeScrewParts(j);
        if (p?.screws && !this.screwNames) this.screwNames = p.screws.names;
        if (p?.jointSprings && !this.jointSpringNames) this.jointSpringNames = p.jointSprings.names;
        return p ? { screws: p.screws?.frames ?? null, jointSprings: p.jointSprings?.frames ?? null } : null;
      },
      (e: unknown) => {
        if (this.abort.signal.aborted || retryable(failureStatus(e))) throw e;
        this.askScrews = false;
        this.screwsError ??= e instanceof Error ? e.message : String(e);
        console.warn(`screws and joint springs refused, their series not read: ${this.screwsError}`);
        return null;
      },
    );
  }

  /** One chunk's contacts (rung Y.8), or null: none asked, or refused
   *  (`contactsError`); a failure worth asking again fails the chunk. */
  private contactsOf(start: number, count: number): Promise<FrameContacts[] | null> {
    if (!this.askContacts) return Promise.resolve(null);
    return getJson(turnsUrl(this.runId, start, count, false, false, false, false, false, false, false, true), this.abort.signal).then(
      (j) => {
        const c = decodeContacts(j);
        if (c && !this.contactNames) this.contactNames = c.names;
        return c?.frames ?? null;
      },
      (e: unknown) => {
        if (this.abort.signal.aborted || retryable(failureStatus(e))) throw e;
        this.askContacts = false;
        this.contactsError ??= e instanceof Error ? e.message : String(e);
        console.warn(`contacts refused, their series not read: ${this.contactsError}`);
        return null;
      },
    );
  }

  /** One chunk's laws (rung Z.7), or null: none asked, or refused
   *  (`lawsError`); a failure worth asking again fails the chunk. */
  private lawsOf(start: number, count: number): Promise<FrameLaws[] | null> {
    if (!this.askLaws) return Promise.resolve(null);
    return getJson(turnsUrl(this.runId, start, count, false, false, false, false, false, false, false, false, true), this.abort.signal).then(
      (j) => {
        const c = decodeLaws(j);
        if (c && !this.lawNames) this.lawNames = c.names;
        return c?.frames ?? null;
      },
      (e: unknown) => {
        if (this.abort.signal.aborted || retryable(failureStatus(e))) throw e;
        this.askLaws = false;
        this.lawsError ??= e instanceof Error ? e.message : String(e);
        console.warn(`laws refused, their series not read: ${this.lawsError}`);
        return null;
      },
    );
  }

  /** One chunk's joint reactions (rung AA.7), or null: none asked, a run
   *  that wrote none (no more asked), or refused (`reactionsError`); a
   *  failure worth asking again fails the chunk. */
  private reactionsOf(start: number, count: number): Promise<FrameReactions[] | null> {
    if (!this.askReactions) return Promise.resolve(null);
    return getJson(turnsUrl(this.runId, start, count, false, false, false, false, false, false, false, false, false, true), this.abort.signal).then(
      (j) => {
        const c = decodeReactions(j);
        if (!c || c.names.length === 0) {
          // a run that wrote none (`[]`), or an answer without the list:
          // nothing to plot or name, and nothing to ask again
          this.askReactions = false;
          return null;
        }
        if (!this.reactionNames) this.reactionNames = c.names;
        return c.frames;
      },
      (e: unknown) => {
        if (this.abort.signal.aborted || retryable(failureStatus(e))) throw e;
        this.askReactions = false;
        this.reactionsError ??= e instanceof Error ? e.message : String(e);
        console.warn(`reactions refused, their series not read: ${this.reactionsError}`);
        return null;
      },
    );
  }

  /** One chunk's force laws (rung AD.7), or null: none asked, or refused
   *  (`forcesError`); a failure worth asking again fails the chunk. */
  private forcesOf(start: number, count: number): Promise<FrameForces[] | null> {
    if (!this.askForces) return Promise.resolve(null);
    return getJson(turnsUrl(this.runId, start, count, false, false, false, false, false, false, false, false, false, false, false, true), this.abort.signal).then(
      (j) => {
        const c = decodeForces(j);
        if (c && !this.forceNames) this.forceNames = c.names;
        return c?.frames ?? null;
      },
      (e: unknown) => {
        if (this.abort.signal.aborted || retryable(failureStatus(e))) throw e;
        this.askForces = false;
        this.forcesError ??= e instanceof Error ? e.message : String(e);
        console.warn(`forces refused, their series not read: ${this.forcesError}`);
        return null;
      },
    );
  }

  /** One chunk's coordinates (rung AC.9), or null: none asked, or refused
   *  (`coordsError`); a failure worth asking again fails the chunk. */
  private coordsOf(start: number, count: number): Promise<FrameCoords[] | null> {
    if (!this.askCoords) return Promise.resolve(null);
    return getJson(turnsUrl(this.runId, start, count, false, false, false, false, false, false, false, false, false, false, true), this.abort.signal).then(
      (j) => {
        const c = decodeCoords(j);
        if (c && !this.coordsBodies) this.coordsBodies = c.bodies;
        return c?.frames ?? null;
      },
      (e: unknown) => {
        if (this.abort.signal.aborted || retryable(failureStatus(e))) throw e;
        this.askCoords = false;
        this.coordsError ??= e instanceof Error ? e.message : String(e);
        console.warn(`coords refused, their series not read: ${this.coordsError}`);
        return null;
      },
    );
  }

  /** One chunk's couplings (rung U.7), or null: none asked, or refused
   *  (`couplingsError`); a failure worth asking again fails the chunk. */
  private couplingsOf(start: number, count: number): Promise<FrameCouplings[] | null> {
    if (!this.askCouplings) return Promise.resolve(null);
    return getJson(turnsUrl(this.runId, start, count, false, false, false, false, true), this.abort.signal).then(
      (j) => {
        const c = decodeCouplings(j);
        if (c && !this.couplingNames) this.couplingNames = c.names;
        return c?.frames ?? null;
      },
      (e: unknown) => {
        if (this.abort.signal.aborted || retryable(failureStatus(e))) throw e;
        this.askCouplings = false;
        this.couplingsError ??= e instanceof Error ? e.message : String(e);
        console.warn(`couplings refused, their numbers not read: ${this.couplingsError}`);
        return null;
      },
    );
  }

  private refuseSprings(e: unknown): void {
    this.askSprings = false;
    this.springsError ??= e instanceof Error ? e.message : String(e);
    console.warn(`springs refused, turns asked without them: ${this.springsError}`);
  }

  private pump(): void {
    while (this.inFlight < PARALLEL && this.order.length && !this.abort.signal.aborted) {
      const c = this.order.shift()!;
      if (this.chunkState[c] !== 0) continue;
      this.chunkState[c] = 1;
      this.inFlight++;
      const start = c * this.chunkFrames;
      const count = Math.min(this.chunkFrames, this.total - start);
      const names = this.turnsFor;
      const turns = names
        ? this.turnsAndJoints(start, count, names)
            .catch((e: unknown) => {
              // a failure the server may get over (a 503: `involve serve`
              // past its response time) fails the chunk, asked again as
              // its frames are, as every other side request's does (rung
              // AE.3, issue 0005: kept here as a refusal, the chunk was
              // counted loaded without its turns and joints, `complete`
              // was true and F-2's stop force was null over it for good)
              if (this.abort.signal.aborted || retryable(failureStatus(e))) throw e;
              this.turnsError = `turns ${start}..${start + count - 1}: ${e instanceof Error ? e.message : String(e)}`;
              console.warn(this.turnsError); // drawn through its points: data, not a bug
              return null;
            })
        : Promise.resolve(null);
      Promise.all([getBinary(framesUrl(this.runId, start, count), this.abort.signal), turns, this.twistsOf(start, count), this.couplingsOf(start, count), this.pinsOf(start, count), this.screwsOf(start, count), this.contactsOf(start, count), this.lawsOf(start, count), this.reactionsOf(start, count), this.coordsOf(start, count), this.forcesOf(start, count)])
        .then(([buf, tt, tw, cp, pn, sc, ct, lw, re, co, fo]) => {
          this.add(buf, tt?.turns ?? null, tt?.joints ?? null, tt?.springs ?? null, tw?.twists ?? null, tw?.runners ?? null, cp, pn, sc, ct, lw, re, co, fo);
          this.chunkState[c] = 2;
          this.failed.delete(c);
          if (this.failing.delete(c) && this.failing.size === 0) this.error = null;
        })
        .catch((e: unknown) => {
          if (this.abort.signal.aborted) return;
          this.chunkState[c] = 0;
          this.failed.add(c);
          this.error = `frames ${start}..${start + count - 1}: ${e instanceof Error ? e.message : String(e)}`;
          // a refusal is not asked again in a loop: a broken file stays
          // broken; the message is shown, and a scrub there asks again.  A
          // server away or busy is (B-12)
          if (!retryable(failureStatus(e))) return;
          const n = this.failing.get(c) ?? 0;
          this.failing.set(c, n + 1);
          const h = setTimeout(() => {
            this.timers.delete(h);
            if (this.abort.signal.aborted || this.chunkState[c] !== 0) return;
            if (!this.order.includes(c)) this.order.push(c);
            this.pump();
          }, retryDelay(n));
          this.timers.add(h);
        })
        .finally(() => {
          this.inFlight--;
          if (!this.abort.signal.aborted) {
            this.onChange();
            this.pump();
          }
        });
    }
  }
}
