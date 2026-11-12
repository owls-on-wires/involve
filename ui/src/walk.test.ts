// The closing walk-through's round 1 (GOAL.md, rung N.7): the pure parts
// of its fixes - the solver's residue read as 0 (item 1), the detail
// menu's counts (item 2), an event's values in words and a cord's limit
// (item 3).  The numbers in the tests are the ones the walk-through saw.
import { afterEach, describe, expect, it } from "vitest";
import { NOISE_FRACTION, STANDARD_UNITS, quiet, setUnits } from "./units";
import { overloadLimit, plotRange, quantityScale, runForceScale, yOfValue, type PlotFrame, type RunScale } from "./plot";
import { readout, type JointBody } from "./readout";
import { eventLine, eventValueWords, eventValues } from "./events";
import { detailLabel, facesAt } from "./info";

afterEach(() => setUnits(STANDARD_UNITS));

const bodies: JointBody[] = [
  { name: "Frame", kind: "fixed", axis: null, position: [0, 0, 0], quaternion: [0, 0, 0, 1], com: null },
  { name: "Car", kind: "slide", axis: [0, 0, 1], position: [0, 0, 0], quaternion: [0, 0, 0, 1], com: [0, 0, 0] },
  { name: "Drum", kind: "hinge", axis: [0, 1, 0], position: [0, 0, 0], quaternion: [0, 0, 0, 1], com: [0, 0, 0] },
];
// a model 0.4 m across, a 2 s run, its largest force 20 N
const run: RunScale = { size: 0.4, duration: 2, force: 20 };

describe("quiet: the solver's residue reads 0 (item 1)", () => {
  it("is 0 within a millionth of the scale, the value itself past it", () => {
    expect(quiet(1e-7, 1)).toBe(0);
    expect(quiet(-1e-6, 1)).toBe(0);
    expect(quiet(1.01e-6, 1)).toBe(1.01e-6);
    expect(quiet(-3, 1)).toBe(-3);
    expect(NOISE_FRACTION).toBe(1e-6);
  });
  it("leaves a value alone with no scale, and a non-number as it is", () => {
    expect(quiet(1e-20, 0)).toBe(1e-20);
    expect(quiet(1e-20, NaN)).toBe(1e-20);
    expect(quiet(NaN, 1)).toBeNaN();
  });
  it("never gives -0 (it would read \"-0\")", () => {
    expect(Object.is(quiet(-1e-21, 1), 0)).toBe(true);
  });
});

describe("quantityScale: a quantity's size in the run, in its shown units", () => {
  it("a slide's travel is the model's size in mm; its speed that over the run", () => {
    expect(quantityScale({ kind: "coordinate", body: 1 }, bodies, run)).toBeCloseTo(400, 9);
    expect(quantityScale({ kind: "speed", body: 1 }, bodies, run)).toBeCloseTo(200, 9);
  });
  it("a hinge's angle is half a turn; a torque the run's force at the model's size", () => {
    expect(quantityScale({ kind: "coordinate", body: 2 }, bodies, run)).toBe(180);
    expect(quantityScale({ kind: "speed", body: 2 }, bodies, run)).toBe(90);
    expect(quantityScale({ kind: "drive", body: 2, dof: 1 }, bodies, run)).toBeCloseTo(8, 9);
    expect(quantityScale({ kind: "drive", body: 1, dof: 0 }, bodies, run)).toBe(20);
    expect(quantityScale({ kind: "stop", stop: 0 }, bodies, run)).toBe(20);
    expect(quantityScale({ kind: "tension", cable: 0 }, bodies, run)).toBe(20);
  });
  it("is the values' own largest where that is larger", () => {
    expect(quantityScale({ kind: "coordinate", body: 2 }, bodies, run, [10, -720, NaN])).toBe(720);
  });
  it("is in the length unit chosen", () => {
    setUnits({ ...STANDARD_UNITS, length: "m" });
    expect(quantityScale({ kind: "coordinate", body: 1 }, bodies, run)).toBeCloseTo(0.4, 12);
  });
  it("turns the walk-through's residue into 0", () => {
    // carriage at End, Drum: "speed: -1.272e-13 deg/s"
    expect(quiet(-1.272e-13, quantityScale({ kind: "speed", body: 2 }, bodies, run))).toBe(0);
    // counterweight at End: "stop Frame.buffer|Car.floor: -1.14e-21 mN", the plot's "-1.56e-14 mN"
    expect(quiet(-1.14e-24, quantityScale({ kind: "stop", stop: 0 }, bodies, run))).toBe(0);
    expect(quiet(-1.56e-17, quantityScale({ kind: "stop", stop: 0 }, bodies, run))).toBe(0);
    // shipped stop.isim, B: "5.282e-9 mm/s"; carriage's plot "2.086e-20 mm"; arm's "1.768e-6 deg"
    expect(quiet(5.282e-9, quantityScale({ kind: "speed", body: 1 }, bodies, run))).toBe(0);
    expect(quiet(2.086e-20, quantityScale({ kind: "coordinate", body: 1 }, bodies, run))).toBe(0);
    expect(quiet(1.768e-6, quantityScale({ kind: "coordinate", body: 2 }, bodies, run))).toBe(0);
    // ... and a real reading stays: a tenth of a mm, a hundredth of a degree, a millinewton
    expect(quiet(0.1, quantityScale({ kind: "coordinate", body: 1 }, bodies, run))).toBe(0.1);
    expect(quiet(0.01, quantityScale({ kind: "coordinate", body: 2 }, bodies, run))).toBe(0.01);
    expect(quiet(1e-3, quantityScale({ kind: "stop", stop: 0 }, bodies, run))).toBe(1e-3);
  });
});

describe("runForceScale", () => {
  it("is the largest of the peak tension, every stop and every slide's drive", () => {
    const f = (force: number[], drive: number[]): PlotFrame => ({ X: [], angle: [], cables: [], joints: { force, drive } });
    expect(runForceScale(3, [f([-5, 1], [2, 900]), undefined, f([NaN, 0], [-7, 0])], [true, false])).toBe(7);
    expect(runForceScale(NaN, [], [])).toBe(0);
  });
});

describe("the read-out with its scales", () => {
  const meta = { drive: 1.11e-11, driven: false, stops: [{ name: "Frame.buffer|Car.floor", force: -1.14e-24 }] };
  it("reads the residue as 0 and an undriven body's residue drive as none, in its words", () => {
    const r = readout(bodies[1]!, 0.25, 1.272e-13, meta, "", false, { coordinate: 400, speed: 200, drive: 20, force: 20 });
    expect(r.lines).toEqual(["travel from frame 0: 250.00 mm", "speed: 0 mm/s", "drive: none (nothing drives it)", "stop Frame.buffer|Car.floor: 0 N"]);
  });
  it("returns the numbers as given (the e2e suite holds them to the files)", () => {
    const r = readout(bodies[1]!, 0.25, 1.272e-13, meta, "", false, { coordinate: 400, speed: 200, drive: 20, force: 20 });
    expect(r.speed).toBeCloseTo(1.272e-10, 22);
    expect(r.drive).toBe(1.11e-11);
    expect(r.stops[0]!.force).toBe(-1.14e-24);
  });
  it("without scales says what it always said", () => {
    const r = readout(bodies[1]!, 0.25, 1.272e-13, meta, "");
    expect(r.lines[1]).toBe("speed: 1.272e-10 mm/s");
    expect(r.lines[2]).toBe("drive: 1.11e-8 mN");
  });
});

describe("the detail menu counts what is drawn (item 2)", () => {
  // tackle's five meshes and relay's, as the server lists them
  const tackle = [5104, 1548, 1416, 3052, 1416];
  const relay = [4372, 12, 12, 276, 1092];
  it("sums each mesh at no more than the cap", () => {
    expect(facesAt(tackle, 50000)).toBe(12536);
    expect(facesAt(tackle, 5000)).toBe(12432);
    expect(facesAt(relay, 5000)).toBe(5764);
    expect(facesAt([], 5000)).toBe(0);
  });
  it("names the level by that sum", () => {
    expect(detailLabel(facesAt(tackle, 5000), false)).toBe("12,432 faces");
  });
});

describe("an event's values in words (item 3)", () => {
  it("forces and lengths in the viewer's units, indices and names as they are", () => {
    expect(eventValues({ segment: 0, tension: 13.2092, limit: 11.1333 })).toBe("segment 0, tension 13.2 N, limit 11.1 N");
    expect(eventValues({ segment: 0, depth: 0.000505252, clearance: 0.0005 })).toBe("segment 0, depth 0.505 mm, clearance 0.500 mm");
    expect(eventValues({ stop: "A.land|B.collar", gap: -0.001 })).toBe("stop A.land|B.collar, gap -1.00 mm");
    expect(eventValueWords("wrap_deg", 181.25)).toBe("wrap 181.25 deg");
    expect(eventValueWords("node", 2)).toBe("node 2");
  });
  it("a key it does not know, or a value that is not a finite number, as the file gives it", () => {
    expect(eventValueWords("ratio", 0.5)).toBe("ratio 0.50000");
    // (an infinite depth is worded since round 4, item 3: walk4.test.ts;
    // any other key's infinity, and a depth that is not a number, stay
    // as the file gives them)
    expect(eventValueWords("gap", "inf")).toBe("gap inf");
    expect(eventValueWords("depth", "nan")).toBe("depth nan");
    // (a flag is worded since round 5, item 1: walk5.test.ts; a word
    // that is not one stays as the file gives it)
    expect(eventValueWords("side", "left")).toBe("side left");
  });
  it("in the settings' units", () => {
    setUnits({ ...STANDARD_UNITS, force: "lbf", length: "in" });
    expect(eventValues({ tension: 13.2092, depth: 0.000505252 })).toBe("tension 2.97 lbf, depth 0.0199 in");
  });
  it("in one line with its time, kind and place", () => {
    expect(eventLine("230.000 ms", { kind: "cable_overload", where: "lift", values: { segment: 0, tension: 13.2092, limit: 11.1333 } })).toBe(
      "230.000 ms  cable_overload  lift: segment 0, tension 13.2 N, limit 11.1 N",
    );
    expect(eventLine("1.0000 s", { kind: "route_unwrap", where: "a", values: {} })).toBe("1.0000 s  route_unwrap  a");
  });
});

describe("a cord's overload limit (item 3)", () => {
  it("is the break load over the safety factor, 1 when none", () => {
    expect(overloadLimit({ break_load: 33.4, safety_factor: 3 })).toBeCloseTo(11.1333, 4);
    expect(overloadLimit({ break_load: 5, safety_factor: null })).toBe(5);
    expect(overloadLimit({ break_load: null, safety_factor: 2 })).toBeNull();
  });
  it("is held in the plot's range and drawn at its height", () => {
    expect(plotRange([1, 2], 11)).toEqual([1 - 0.5, 11 + 0.5]);
    expect(plotRange([1, 2], null)).toEqual(plotRange([1, 2]));
    expect(yOfValue(5, [0, 10], 100)).toBe(50);
    expect(yOfValue(10, [0, 10], 100)).toBe(0);
  });
});
