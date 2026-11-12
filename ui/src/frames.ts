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
// their points (the message kept in `turnsError`), never unshown.

import { decodeChunk, type Frame } from "./decode";
import { getBinary, framesUrl, getJson, turnsUrl } from "./api";
import { parseTurns, type CordTurns } from "./rope";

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
  onChange: () => void = () => {};

  turnsError: string | null = null;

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
  add(buf: ArrayBuffer, turns: (CordTurns | null)[][] | null = null): void {
    const { header, frames } = decodeChunk(buf);
    frames.forEach((f, k) => {
      const i = header.first + k;
      if (turns?.[k]) f.turns = turns[k];
      if (i < this.total && this.frames[i] === undefined) {
        this.frames[i] = f;
        this.loaded++;
      }
    });
  }

  dispose(): void {
    this.abort.abort();
    this.order.length = 0;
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
        ? getJson(turnsUrl(this.runId, start, count), this.abort.signal)
            .then((j) => parseTurns(j, names))
            .catch((e: unknown) => {
              if (this.abort.signal.aborted) throw e;
              this.turnsError = `turns ${start}..${start + count - 1}: ${e instanceof Error ? e.message : String(e)}`;
              console.warn(this.turnsError); // drawn through its points: data, not a bug
              return null;
            })
        : Promise.resolve(null);
      Promise.all([getBinary(framesUrl(this.runId, start, count), this.abort.signal), turns])
        .then(([buf, tt]) => {
          this.add(buf, tt);
          this.chunkState[c] = 2;
        })
        .catch((e: unknown) => {
          if (this.abort.signal.aborted) return;
          this.chunkState[c] = 0;
          this.error = `frames ${start}..${start + count - 1}: ${e instanceof Error ? e.message : String(e)}`;
          // not retried in a loop: a broken file stays broken; the
          // message is shown, and a scrub there asks again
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
