import { describe, expect, it } from "vitest";
import { fmtValue, frameAtX, plotExtent, plotPath, plotRange, quantityKey, quantityOptions, series, valueAt, xOfFrame, type PlotFrame } from "./plot";
import type { JointBody } from "./readout";

const bodies: JointBody[] = [
  { name: "Frame", kind: "fixed", axis: null, position: [0, 0, 0], quaternion: [0, 0, 0, 1], com: null },
  { name: "Car", kind: "slide", axis: [0, 0, 1], position: [0, 0, 0], quaternion: [0, 0, 0, 1], com: [0, 0, 0] },
  { name: "Arm", kind: "hinge", axis: [0, 1, 0], position: [0, 0, 0], quaternion: [0, 0, 0, 1], com: [0, 0, 0] },
];
const meta = {
  dofs: [{ body: "Car", driven: false }, { body: "Arm", driven: true }],
  stops: [{ name: "Frame.buffer|Car.floor", body_a: "Frame", body_b: "Car" }],
};

// four frames 0.1 s apart: the car rises 1 mm a frame, the arm turns 0.1 rad
const frames: PlotFrame[] = [0, 1, 2, 3].map((k) => ({
  X: [0, 0, 0, 0, 0, 0.001 * k, 0, 0, 0],
  angle: [0, 0, 0.1 * k],
  cables: [{ tension: [1 + k, 5 - k, 0.5] }],
  joints: { drive: [0, 2 * k], force: [k === 2 ? 7 : 0] },
}));
const time = (k: number): number => 0.1 * k;

describe("quantityOptions (F-2)", () => {
  it("offers each cord's tension and each moving body's coordinate and speed", () => {
    const o = quantityOptions(bodies, [{ name: "rope" }], null);
    expect(o.map((x) => x.key)).toEqual(["tension:0", "coordinate:1", "speed:1", "coordinate:2", "speed:2"]);
    expect(o.map((x) => x.label)).toEqual([
      "rope: tension, the largest along it, N", "Car: travel, mm", "Car: speed, mm/s", "Arm: angle, deg", "Arm: speed, deg/s",
    ]);
  });
  it("adds the driven bodies' drives and the stops when the run's joints are known", () => {
    const o = quantityOptions(bodies, [], meta);
    expect(o.map((x) => x.key)).toEqual(["coordinate:1", "speed:1", "coordinate:2", "speed:2", "drive:2", "stop:0"]);
    expect(o[4]!.label).toBe("Arm: drive, N m");
    expect(o[5]!.label).toBe("stop Frame.buffer|Car.floor: force, N");
    expect(quantityKey(o[4]!.quantity)).toBe("drive:2");
  });
});

describe("valueAt and series (F-2)", () => {
  const at = (k: number): PlotFrame | undefined => frames[k];
  it("reads each quantity in the units shown", () => {
    // the most along the cord: max(1 + k, 5 - k, 0.5)
    expect(valueAt({ kind: "tension", cable: 0 }, 1, 4, at, time, bodies)).toBe(4);
    expect(valueAt({ kind: "tension", cable: 0 }, 3, 4, at, time, bodies)).toBe(4);
    expect(valueAt({ kind: "coordinate", body: 1 }, 2, 4, at, time, bodies)).toBeCloseTo(2, 12); // mm
    expect(valueAt({ kind: "speed", body: 1 }, 2, 4, at, time, bodies)).toBeCloseTo(10, 9); // mm/s
    expect(valueAt({ kind: "coordinate", body: 2 }, 3, 4, at, time, bodies)).toBeCloseTo((0.3 * 180) / Math.PI, 12);
    expect(valueAt({ kind: "drive", body: 2, dof: 1 }, 3, 4, at, time, bodies)).toBe(6);
    expect(valueAt({ kind: "stop", stop: 0 }, 2, 4, at, time, bodies)).toBe(7);
  });
  it("leaves a frame not loaded as a gap, never a zero", () => {
    const some = (k: number): PlotFrame | undefined => (k === 1 ? undefined : frames[k]);
    const v = series({ kind: "coordinate", body: 1 }, 4, some, time, bodies);
    expect(Number.isNaN(v[1])).toBe(true);
    expect(v[2]).toBeCloseTo(2, 12);
    const noJoints = (k: number): PlotFrame | undefined => ({ ...frames[k]!, joints: undefined });
    expect(valueAt({ kind: "stop", stop: 0 }, 2, 4, noJoints, time, bodies)).toBeNull();
  });
});

describe("the strip (F-2)", () => {
  it("ranges over the known values, padded, a constant mid-strip", () => {
    expect(plotExtent([NaN, 2, -1, NaN])).toEqual([-1, 2]);
    expect(plotRange([NaN, 2, -1, NaN])).toEqual([-1.15, 2.15]);
    expect(plotRange([3, 3])).toEqual([2.7, 3.3]);
    expect(plotRange([0, 0])).toEqual([-1, 1]);
    expect(plotRange([NaN])).toBeNull();
  });
  it("draws a path with a gap where frames are missing", () => {
    expect(plotPath([0, 1, NaN, 1], [0, 1], 300, 100)).toBe("M0.00 100.00L100.00 0.00M300.00 0.00");
  });
  it("puts a frame where the timeline does, and back", () => {
    expect(xOfFrame(0, 11, 1000)).toBe(0);
    expect(xOfFrame(10, 11, 1000)).toBe(1000);
    expect(frameAtX(504, 11, 1000)).toBe(5);
    expect(frameAtX(-20, 11, 1000)).toBe(0);
    expect(frameAtX(5000, 11, 1000)).toBe(10);
    expect(frameAtX(10, 1, 1000)).toBe(0);
  });
  it("words a value with its unit", () => {
    expect(fmtValue({ kind: "tension", cable: 0 }, 12.345, bodies)).toBe("12.3 N");
    expect(fmtValue({ kind: "speed", body: 2 }, 90, bodies)).toBe("90.000 deg/s");
    expect(fmtValue({ kind: "coordinate", body: 1 }, null, bodies)).toBe("-");
  });
});
