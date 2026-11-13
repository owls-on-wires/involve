import { afterEach, describe, expect, it } from "vitest";
import { STANDARD_UNITS, SMALL_FIXED, clockTime, fmtCell, fmtDuration, fmtForce, fmtLength, fmtLengthNumber, fmtNumber, fmtTime, fmtTorque, setUnits, units, type Units } from "./units";
import { formatNewtons } from "./tension";
import { fmtMm } from "./section";
import { gridText } from "./info";
import { fmtDrive, readout, shownCoordinate } from "./readout";

const U = (o: Partial<Units>): Units => ({ ...STANDARD_UNITS, ...o });

afterEach(() => setUnits(STANDARD_UNITS));

describe("the standard units say what the viewer always said", () => {
  it("forces: three figures, mN under 1 N", () => {
    expect(fmtForce(12.345)).toBe("12.3 N");
    expect(fmtForce(0.05)).toBe("50.0 mN");
    expect(fmtForce(0)).toBe("0 N");
    expect(fmtForce(NaN)).toBe("-");
    expect(fmtTorque(0.0123)).toBe("12.3 mN m");
    expect(fmtTorque(4)).toBe("4.00 N m");
  });

  it("lengths: the section's millimetres, the grid's cell", () => {
    for (const m of [0.1234, 0.004, 0.0000123, -0.25, 0]) expect(fmtLengthNumber(m)).toBe(fmtMm(m));
    expect(fmtLength(0.004)).toBe("4.00 mm");
    expect(fmtCell(0.25)).toBe("250");
    expect(fmtCell(0.025)).toBe("25.0");
    expect(fmtCell(0.0025)).toBe("2.50");
  });

  it("times: ms for a run under a second, s otherwise; a duration in the tree", () => {
    expect(fmtTime(0.0123, 0.5)).toBe("12.300 ms");
    expect(fmtTime(1.5, 2.6)).toBe("1.5000 s");
    expect(fmtDuration(0.03)).toBe("30 ms");
    expect(fmtDuration(2.6)).toBe("2.6 s");
  });
});

describe("a unit or digits chosen", () => {
  it("forces in N always, or lbf, and more figures", () => {
    expect(fmtForce(0.05, U({ force: "N" }))).toBe("0.0500 N");
    expect(fmtForce(4.4482216152605, U({ force: "lbf" }))).toBe("1.00 lbf");
    expect(fmtForce(12.345, U({ forceDigits: 1 }))).toBe("12.35 N");
    expect(fmtForce(12.345, U({ forceDigits: -1 }))).toBe("12 N");
    expect(fmtTorque(0.0254 * 4.4482216152605, U({ force: "lbf" }))).toBe("1.00 lbf in");
  });

  it("lengths in m or inches", () => {
    expect(fmtLength(0.004, U({ length: "m" }))).toBe("0.00400 m");
    expect(fmtLength(0.0254, U({ length: "in" }))).toBe("1.000 in");
    expect(fmtLength(0.004, U({ lengthDigits: 1 }))).toBe("4.000 mm");
    expect(fmtCell(0.0254, U({ length: "in" }))).toBe("1.00");
  });

  it("times always in s or in ms", () => {
    expect(fmtTime(0.0123, 0.5, U({ time: "s" }))).toBe("0.0123 s");
    expect(fmtTime(1.5, 2.6, U({ time: "ms" }))).toBe("1500.000 ms");
    expect(fmtTime(1.5, 2.6, U({ timeDigits: -1 }))).toBe("1.500 s");
  });

  it("the read-out, the legend, the grid and the drive follow the choice in force", () => {
    setUnits(U({ length: "in", force: "lbf" }));
    expect(units().length).toBe("in");
    expect(formatNewtons(4.4482216152605)).toBe("1.00 lbf");
    expect(fmtDrive("slide", 4.4482216152605)).toBe("1.00 lbf");
    expect(gridText(0.0254)).toBe("Grid: one square is 1.00 in across.");
    expect(shownCoordinate("slide", 0.0254)).toBeCloseTo(1, 12);
    const slide = { name: "Car", kind: "slide", axis: [1, 0, 0] as [number, number, number], position: [0, 0, 0] as [number, number, number], quaternion: [0, 0, 0, 1] as [number, number, number, number], com: null };
    expect(readout(slide, 0.0254, 0.0254, null, "x").lines.slice(0, 2)).toEqual(["travel from frame 0: 1.0000 in", "speed: 1.0000 in/s"]);
  });

  it("digits never go below none or past what a number can hold", () => {
    expect(fmtNumber(1.5, -9)).toBe("2");
    expect(fmtLengthNumber(1, U({ lengthDigits: -9 }))).toBe("1000");
    expect(fmtForce(1, U({ forceDigits: -9 }))).toBe("1 N");
  });
});

describe("rung M.3: small numbers and the clock", () => {
  it("writes a number under a thousandth as a plain decimal of four figures", () => {
    expect(fmtNumber(-3.785e-4)).toBe("-0.0003785");
    expect(fmtNumber(9.99996e-4)).toBe("0.001000");
    expect(fmtNumber(1.234567e-6)).toBe("0.000001235");
    expect(fmtNumber(1e-6)).toBe("0.000001000");
    expect(fmtNumber(9.9e-7)).toBe("9.900e-7");
    expect(fmtNumber(0.00012, 1)).toBe("0.00012000");
    expect(SMALL_FIXED).toBe(1e-6);
    for (const v of [3.785e-4, 1.5e-5, 2.2e-6, -7.77e-4]) expect(fmtNumber(v)).not.toMatch(/e/);
  });
  it("drops a time's trailing zeros on the clock and keeps its width", () => {
    const u = U({});
    // the arm: 1761 frames over 4.4 s, 2.5 ms apart (walk 6)
    const step = 0.0025;
    expect(clockTime(0, 4.4, u, step)).toBe("0 s\u2007\u2007\u2007\u2007\u2008");
    expect(clockTime(4.4, 4.4, u, step, true)).toBe("4.4 s");
    expect(clockTime(1.2375, 4.4, u, step)).toBe("1.2375 s");
    expect(clockTime(1.25, 4.4, u, step)).toBe("1.25 s\u2007\u2007");
    // every time takes the same room in tabular figures: the padding is
    // what was dropped
    const width = (s: string): number => s.replace(/\u2008/g, ".").replace(/\u2007/g, "0").length;
    for (const t of [0, 0.0025, 0.1, 1.25, 4.4]) expect(width(clockTime(t, 4.4, u, step))).toBe(width(fmtTime(t, 4.4, u, step)));
    // a step that needs no decimals: the time as fmtTime gives it
    expect(clockTime(0.25, 0.2, u, 0.005)).toBe("250 ms");
    expect(clockTime(1.55, 3.09, u, 0.01, true)).toBe("1.55 s");
  });
});

