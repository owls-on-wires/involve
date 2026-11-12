import { describe, expect, it } from "vitest";
import { SPEEDS, TARGET_PLAY_SECONDS, TimeAxis, defaultSpeed, eventTolerance } from "./playback";

describe("defaultSpeed", () => {
  it("picks the speed whose playback lasts closest to the target", () => {
    for (const d of [0.03, 0.238, 0.7, 5]) {
      const f = SPEEDS[defaultSpeed(d)]!.factor!;
      const ratio = d / f / TARGET_PLAY_SECONDS;
      expect(Math.abs(Math.log(ratio))).toBeLessThanOrEqual(Math.log(10) / 2 + 1e-9);
    }
  });
});

describe("TimeAxis", () => {
  const ax = new TimeAxis(5, [0, 0.1, 0.2, 0.3, 0.4], 0, 0.4);
  it("finds the frame at or before a time, and at or after", () => {
    expect(ax.frameAt(0.25)).toBe(2);
    expect(ax.frameAtOrAfter(0.25)).toBe(3);
    expect(ax.frameAtOrAfter(0.2)).toBe(2);
    expect(ax.frameAt(-1)).toBe(0);
    expect(ax.frameAt(9)).toBe(4);
  });
  it("spaces frames evenly when the server sent no time axis", () => {
    const e = new TimeAxis(11, null, 0, 1);
    expect(e.time(5)).toBeCloseTo(0.5);
    expect(e.frameAt(0.55)).toBe(5);
  });
});

describe("eventTolerance", () => {
  it("lands an event printed at 6 digits on its frame, either side", () => {
    const ax = new TimeAxis(3, [0, 0.0123456789, 0.0246913578], 0, 0.0246913578);
    for (const printed of [0.0123457, 0.0123456]) expect(ax.frameAtOrAfter(printed, eventTolerance(printed))).toBe(1);
    expect(ax.frameAtOrAfter(0.0123458, eventTolerance(0.0123458))).toBe(2);
  });
  it("lands an event below 0.1 s written with 6 decimals on its frame (N.1's finding 2)", () => {
    // frames every 1/30000 s: frame 1 at 3.333...e-5 s, written "0.000033"
    // by events.csv ({:.6}): 0.33e-6 s before the frame, 1 % of the time,
    // far past six significant digits' 0.5e-10 s
    const t = [0, 1 / 30000, 2 / 30000, 3 / 30000];
    const ax = new TimeAxis(4, t, 0, t[3]!);
    for (const [printed, frame] of [[0.000033, 1], [0.000067, 2], [0.0001, 3], [0, 0]] as const) {
      expect(ax.frameAtOrAfter(printed, eventTolerance(printed))).toBe(frame);
    }
    // a reading exactly half a unit off is still on its frame; past it,
    // the next frame
    const ax2 = new TimeAxis(3, [0, 0.0499995, 0.06], 0, 0.06);
    expect(ax2.frameAtOrAfter(0.05, eventTolerance(0.05))).toBe(1);
    const ax3 = new TimeAxis(3, [0, 0.0499994, 0.06], 0, 0.06);
    expect(ax3.frameAtOrAfter(0.05, eventTolerance(0.05))).toBe(2);
  });
});
