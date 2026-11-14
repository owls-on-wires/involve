// The playback clock: simulated time against wall time, pure logic (the
// timeline's DOM is wired in main.ts).  Kept apart so it is testable without
// a browser.

/** A playback speed: simulated seconds per wall second, or one frame per
 *  screen refresh ("every frame": nothing skipped, however fast or slow the
 *  run's output rate). */
export interface Speed {
  /** The menu's words, short enough to read whole in the player's menu
   *  at every width and text size (rung M.6, the stranger's walk 1: "1/100
   *  slow mo..." on every run at 1400 px, A-15 before it). */
  label: string;
  /** The same speed in full: the menu's title and the Settings' choice. */
  words: string;
  factor: number | null; // null: every frame
}

// Real time down to 1/10000: a 30 ms run of r4 at 1/1000 lasts 30 s.
export const SPEEDS: readonly Speed[] = [
  { label: "1x", words: "real time (1x)", factor: 1 },
  { label: "1/10x", words: "1/10 slow motion", factor: 0.1 },
  { label: "1/100x", words: "1/100 slow motion", factor: 0.01 },
  { label: "1/1000x", words: "1/1000 slow motion", factor: 0.001 },
  { label: "1/10000x", words: "1/10000 slow motion", factor: 0.0001 },
  { label: "every frame", words: "every frame (one per refresh)", factor: null },
];
// The default speed is the one that makes a run's playback last closest
// (in ratio) to this long: long enough to follow, short enough to wait for.
export const TARGET_PLAY_SECONDS = 8;

export function defaultSpeed(duration: number): number {
  let best = 0;
  let err = Infinity;
  SPEEDS.forEach((s, i) => {
    if (s.factor === null || !(duration > 0)) return;
    const e = Math.abs(Math.log(duration / s.factor / TARGET_PLAY_SECONDS));
    if (e < err) {
      err = e;
      best = i;
    }
  });
  return best;
}

/** The time axis: the server's t[] when it sent it, else evenly spaced at
 *  the output rate from t0. */
export class TimeAxis {
  constructor(
    readonly frames: number,
    private readonly t: number[] | null,
    readonly t0: number,
    readonly t1: number,
  ) {}

  time(i: number): number {
    if (this.frames <= 1) return this.t0;
    if (this.t) return this.t[Math.min(Math.max(i, 0), this.frames - 1)]!;
    return this.t0 + ((this.t1 - this.t0) * i) / (this.frames - 1);
  }

  /** The last frame at or before time s (clamped to the run). */
  frameAt(s: number): number {
    if (this.frames <= 1) return 0;
    let lo = 0;
    let hi = this.frames - 1;
    if (s <= this.time(0)) return 0;
    if (s >= this.time(hi)) return hi;
    while (hi - lo > 1) {
      const mid = (lo + hi) >> 1;
      if (this.time(mid) <= s) lo = mid;
      else hi = mid;
    }
    return lo;
  }

  /** The first frame at or after time s (where an event lands), a frame
   *  within tol before s counting as at it. */
  frameAtOrAfter(s: number, tol = 0): number {
    const i = this.frameAt(s);
    return this.time(i) < s - tol && i < this.frames - 1 ? i + 1 : i;
  }
}

// An event's time as events.csv gives it back is rounded: the Rust writer
// prints it with 6 decimals (`{:.6}`, crates/output/src/events.rs), the
// Python one (involve-py's monitors.py, which wrote the reference runs) at 6
// significant digits.  An event at a frame's time reads back up to half a
// unit in the last place away from it, either side; its frame is the first
// at or after it within that.  Both readings are allowed: the larger of
// half a unit in the 6th decimal and half a unit in the 6th significant
// digit.  Which one wrote a time is read from the time itself: one with
// no more than 6 decimals may be the Rust writer's, and takes the larger
// of the two; one with more was written to 6 significant digits, and
// takes that alone (a Python time 0.0123458 is 1.2e-7 s after a frame at
// 0.0123456789 and lands on the next).  The tolerance was the significant
// digits' alone until N.6 (N.1's finding 2): an event below 0.1 s off a
// frame time by more than a millionth of its time but less than half a
// microsecond (as `{:.6}` writes it) landed a frame late.  A part in 1e9
// over, so a reading exactly half a unit off is in.
export const EVENT_TIME_DIGITS = 6;
export const EVENT_TIME_DECIMALS = 6;
export function eventTolerance(t: number): number {
  const sig = 0.5 * Math.pow(10, Math.floor(Math.log10(Math.abs(t) || 1)) - (EVENT_TIME_DIGITS - 1));
  const unit = Math.pow(10, EVENT_TIME_DECIMALS);
  const decimals = Math.abs(t * unit - Math.round(t * unit)) < 1e-6;
  return (decimals ? Math.max(sig, 0.5 / unit) : sig) * (1 + 1e-9);
}

/** What playback does on reaching the run's last frame (rung M.3, the
 *  loop): pause there, or with the loop on go back to the first frame and
 *  play on.  Null while short of the end. */
export function endAction(frame: number, last: number, loop: boolean): "pause" | "wrap" | null {
  if (frame < last) return null;
  return loop && last > 0 ? "wrap" : "pause";
}
