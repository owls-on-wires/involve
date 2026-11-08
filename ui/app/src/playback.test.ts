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
});
