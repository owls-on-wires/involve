// The playback clock: simulated time against wall time, pure logic (the
// timeline's DOM is wired in main.ts).  Kept apart so it is testable without
// a browser.

/** A playback speed: simulated seconds per wall second, or one frame per
 *  screen refresh ("every frame": nothing skipped, however fast or slow the
 *  run's output rate). */
export interface Speed {
  label: string;
  factor: number | null; // null: every frame
}

// Real time down to 1/10000: a 30 ms run of r4 at 1/1000 lasts 30 s.
export const SPEEDS: readonly Speed[] = [
  { label: "real time (1x)", factor: 1 },
  { label: "1/10 slow motion", factor: 0.1 },
  { label: "1/100 slow motion", factor: 0.01 },
  { label: "1/1000 slow motion", factor: 0.001 },
  { label: "1/10000 slow motion", factor: 0.0001 },
  { label: "every frame (one per refresh)", factor: null },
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

// events.csv prints times at 6 significant digits (monitors.py): an event
// at a frame's time reads back up to half a unit in the 6th digit away from
// it, either side.  Its frame is the first at or after it within that.
export const EVENT_TIME_DIGITS = 6;
export function eventTolerance(t: number): number {
  return 0.5 * Math.pow(10, Math.floor(Math.log10(Math.abs(t) || 1)) - (EVENT_TIME_DIGITS - 1));
}
