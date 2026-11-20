import { describe, expect, it } from "vitest";
import { fmtValue, frameAtX, limitLabelPlace, plotExtent, plotLimits, plotPath, plotRange, quantityKey, quantityOptions, series, valueAt, xOfFrame, type PlotFrame } from "./plot";
import type { JointBody } from "./readout";
import { tableColumns } from "./export";
import { M_PER_IN, N_PER_LBF, STANDARD_UNITS, setUnits } from "./units";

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

// ---- a spring's force and length (rung F.6, 1.7.0) ----------------------------

describe("a spring's force and length (F.6)", () => {
  const springs = { names: ["hang", "side"] };
  // the springs a frame: hang's force rises 0.5 N a frame, its length 0.1 m + 2 mm a frame
  const sf = (k: number): PlotFrame => ({ ...frames[k]!, springs: { force: [0.5 * k, -1], length: [0.1 + 0.002 * k, 0.05] } });
  it("offers each spring's force and length beside the cords, once the run's springs are named", () => {
    const o = quantityOptions(bodies, [{ name: "rope" }], null, springs);
    expect(o.slice(0, 5).map((x) => x.key)).toEqual(["tension:0", "spring_force:0", "spring_length:0", "spring_force:1", "spring_length:1"]);
    expect(o[1]!.label).toBe("hang: spring force, N");
    expect(o[2]!.label).toBe("hang: spring length, mm");
    // none before the first chunk has named them, or when they were refused
    expect(quantityOptions(bodies, [{ name: "rope" }], null, null).some((x) => x.key.startsWith("spring"))).toBe(false);
  });
  it("reads the file's force in N and the length in the settings' unit; a frame without them a gap", () => {
    expect(valueAt({ kind: "spring_force", spring: 0 }, 3, 4, sf, time, bodies)).toBe(1.5);
    expect(valueAt({ kind: "spring_force", spring: 1 }, 3, 4, sf, time, bodies)).toBe(-1);
    expect(valueAt({ kind: "spring_length", spring: 0 }, 2, 4, sf, time, bodies)).toBeCloseTo(104, 10); // mm
    const v = series({ kind: "spring_force", spring: 0 }, 4, (k) => (k === 1 ? frames[k] : sf(k)), time, bodies);
    expect(Number.isNaN(v[1])).toBe(true);
    expect(v[2]).toBe(1);
    const nan = (k: number): PlotFrame => ({ ...frames[k]!, springs: { force: [NaN], length: [NaN] } });
    expect(valueAt({ kind: "spring_length", spring: 0 }, 0, 4, nan, time, bodies)).toBeNull();
  });
  it("words them with their units and keys them apart", () => {
    expect(fmtValue({ kind: "spring_force", spring: 0 }, 2.5, bodies)).toBe("2.50 N");
    expect(fmtValue({ kind: "spring_length", spring: 0 }, 104, bodies)).toMatch(/^104(\.0+)? mm$/);
    expect(quantityKey({ kind: "spring_length", spring: 1 })).toBe("spring_length:1");
  });
  it("is a column of the plotted quantity's table in the settings' units, and not of the read-out's", () => {
    const opts = quantityOptions(bodies, [{ name: "rope" }], meta, springs);
    const [f] = tableColumns("plot", opts, "spring_force:0", bodies, STANDARD_UNITS);
    expect(f!.header).toBe("hang: spring force (N)");
    expect(f!.convert(N_PER_LBF)).toBe(N_PER_LBF);
    // in pounds and inches (the menu's words are made in the units shown)
    const lbf = { ...STANDARD_UNITS, force: "lbf" as const, length: "in" as const };
    setUnits(lbf);
    try {
      const o = quantityOptions(bodies, [], null, springs);
      const [g] = tableColumns("plot", o, "spring_force:0", bodies, lbf);
      expect(g!.header).toBe("hang: spring force (lbf)");
      expect(g!.convert(N_PER_LBF)).toBe(1);
      const [h] = tableColumns("plot", o, "spring_length:0", bodies, lbf);
      expect(h!.header).toBe("hang: spring length (in)");
      expect(valueAt({ kind: "spring_length", spring: 0 }, 0, 4, sf, time, bodies)).toBeCloseTo(0.1 / M_PER_IN, 12);
    } finally {
      setUnits({ ...STANDARD_UNITS });
    }
    const [l] = tableColumns("plot", opts, "spring_length:1", bodies, STANDARD_UNITS);
    expect(l!.header).toBe("side: spring length (mm)");
    expect(l!.convert(50)).toBe(50);
    expect(tableColumns("readout", opts, null, bodies, STANDARD_UNITS).map((c) => c.quantity.kind)).not.toContain("spring_force");
  });
});

// ---- a spring's travel across its length's strip (F.6, the owner's ruling on attempt 1)

describe("the ratings drawn across the strip (F.6)", () => {
  const meta = { names: ["hang", "side"] };
  // the scene's springs in another order than the file's: matched by name
  const info = [
    { name: "side", min_length: null, max_length: 0.08 },
    { name: "hang", min_length: 0.02, max_length: 0.3 },
  ];
  const cords = [{ break_load: 33.4, safety_factor: 3 }, { break_load: null, safety_factor: null }];
  it("draws a spring's min_length and max_length across its length, in the settings' unit", () => {
    const l = plotLimits({ kind: "spring_length", spring: 0 }, cords, info, meta);
    expect(l.map((x) => [x.value, x.lower])).toEqual([
      [0.02 * 1000, true],
      [0.3 * 1000, false],
    ]);
    expect(l.map((x) => x.label)).toEqual([`min_length ${fmtValue({ kind: "spring_length", spring: 0 }, 20, [])}`, `max_length ${fmtValue({ kind: "spring_length", spring: 0 }, 300, [])}`]);
    // only the bound the scene gives
    expect(plotLimits({ kind: "spring_length", spring: 1 }, cords, info, meta).map((x) => x.label)).toEqual([`max_length ${fmtValue({ kind: "spring_length", spring: 1 }, 80, [])}`]);
    const inch = { ...STANDARD_UNITS, length: "in" as const };
    setUnits(inch);
    try {
      const v = plotLimits({ kind: "spring_length", spring: 0 }, cords, info, meta).map((x) => x.value);
      expect(v[0]).toBeCloseTo(0.02 / M_PER_IN, 12);
      expect(v[1]).toBeCloseTo(0.3 / M_PER_IN, 12);
    } finally {
      setUnits({ ...STANDARD_UNITS });
    }
  });
  it("draws none across a spring's force (no rating judges it), and the cord's overload limit as before", () => {
    expect(plotLimits({ kind: "spring_force", spring: 0 }, cords, info, meta)).toEqual([]);
    // not named yet (the first chunk not in) or a spring the scene does not list: none
    expect(plotLimits({ kind: "spring_length", spring: 0 }, cords, info, null)).toEqual([]);
    expect(plotLimits({ kind: "spring_length", spring: 0 }, cords, [], meta)).toEqual([]);
    const t = plotLimits({ kind: "tension", cable: 0 }, cords, info, meta);
    expect(t).toHaveLength(1);
    expect(t[0]!.value).toBeCloseTo(33.4 / 3, 12);
    expect(t[0]!.label).toMatch(/^limit 11\.1 N$/);
    expect(plotLimits({ kind: "tension", cable: 1 }, cords, info, meta)).toEqual([]);
    expect(plotLimits({ kind: "coordinate", body: 1 }, cords, info, meta)).toEqual([]);
  });
  it("holds every line in the strip's range, and puts a lower bound's label below its line first", () => {
    const shown = [100, 120, 110];
    const r = plotRange(shown, [20, 300])!;
    expect(r[0]).toBeLessThanOrEqual(20);
    expect(r[1]).toBeGreaterThanOrEqual(300);
    expect(limitLabelPlace(shown, r, 20, 0.2, 0.15, true)).toMatchObject({ side: "right", above: false, crossings: 0 });
    expect(limitLabelPlace(shown, r, 300, 0.2, 0.15)).toMatchObject({ side: "right", above: true, crossings: 0 });
  });
});
