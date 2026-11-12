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
// without them.  A turns request that fails leaves its frames drawn through
// their points (the message kept in `turnsError`), never unshown.  The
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
import { failureStatus, retryDelay, retryable, turnsWithoutJoints } from "./retry";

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

  constructor(
    readonly runId: string,
    readonly total: number,
    readonly chunkFrames: number,
    startAt = 0,
    readonly turnsFor: string[] | null = null,
  ) {
    this.frames = new Array<Frame | undefined>(total);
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
  add(buf: ArrayBuffer, turns: (CordTurns | null)[][] | null = null, joints: FrameJoints[] | null = null): void {
    const { header, frames } = decodeChunk(buf);
    frames.forEach((f, k) => {
      const i = header.first + k;
      if (turns?.[k]) f.turns = turns[k];
      if (joints?.[k]) f.joints = joints[k];
      if (i < this.total && this.frames[i] === undefined) {
        this.frames[i] = f;
        this.loaded++;
      }
    });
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

  /** One chunk's turns, with the joints while the server has not refused
   *  them; on a refusal of a joints request, the turns again without. */
  private turnsAndJoints(start: number, count: number, names: string[]): Promise<{ turns: (CordTurns | null)[][]; joints: FrameJoints[] | null }> {
    const plain = (): Promise<{ turns: (CordTurns | null)[][]; joints: null }> =>
      getJson(turnsUrl(this.runId, start, count), this.abort.signal).then((j) => ({ turns: parseTurns(j, names), joints: null }));
    if (!this.askJoints) return plain();
    return getJson(turnsUrl(this.runId, start, count, true), this.abort.signal).then(
      (j) => {
        const jt = parseJoints(j);
        if (jt && !this.jointsMeta) this.jointsMeta = jt.meta;
        return { turns: parseTurns(j, names), joints: jt?.frames ?? null };
      },
      (e: unknown) => {
        if (this.abort.signal.aborted || !turnsWithoutJoints(failureStatus(e))) throw e;
        this.askJoints = false;
        this.jointsError ??= e instanceof Error ? e.message : String(e);
        console.warn(`joints refused, turns asked without them: ${this.jointsError}`);
        return plain();
      },
    );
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
              if (this.abort.signal.aborted) throw e;
              this.turnsError = `turns ${start}..${start + count - 1}: ${e instanceof Error ? e.message : String(e)}`;
              console.warn(this.turnsError); // drawn through its points: data, not a bug
              return null;
            })
        : Promise.resolve(null);
      Promise.all([getBinary(framesUrl(this.runId, start, count), this.abort.signal), turns])
        .then(([buf, tt]) => {
          this.add(buf, tt?.turns ?? null, tt?.joints ?? null);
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
