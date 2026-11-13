import { describe, expect, it } from "vitest";
import { GRID_CELLS, gridPlan, isRound, roundCell } from "./grid";

const MM = 1e-3;
const IN = 0.0254;

describe("the grid's squares in round numbers (M.2)", () => {
  it("rounds to 1, 2 or 5 times a power of ten in the unit, nearest on a log scale", () => {
    expect(roundCell(0.0237, MM)).toBeCloseTo(0.02, 12); // F-5's 23.7 mm square
    expect(roundCell(0.00481, MM)).toBeCloseTo(0.005, 12);
    // the boundary between 2 and 5 is sqrt(10) = 3.162 on a log scale
    expect(roundCell(0.0031, MM)).toBeCloseTo(0.002, 12);
    expect(roundCell(0.0032, MM)).toBeCloseTo(0.005, 12);
    expect(roundCell(0.14, MM)).toBeCloseTo(0.1, 12);
    expect(roundCell(0.15, MM)).toBeCloseTo(0.2, 12);
    expect(roundCell(0.7, MM)).toBeCloseTo(0.5, 12);
    expect(roundCell(0.75, MM)).toBeCloseTo(1, 12);
    expect(roundCell(0.0237, 1)).toBeCloseTo(0.02, 12);
    // inches: a square of 1 in (25.4 mm), not 20 mm
    expect(roundCell(0.0237, IN)).toBeCloseTo(IN, 12);
    expect(roundCell(0.006, IN)).toBeCloseTo(0.2 * IN, 12);
  });
  it("is exact in decimal: 0.3 m is not 0.30000000000000004", () => {
    expect(roundCell(2e-4, MM) / MM).toBeCloseTo(0.2, 12);
    expect(String(roundCell(0.2, 1))).toBe("0.2");
    expect(String(roundCell(5e-7, 1))).toBe("5e-7");
  });
  it("tells a round length from another", () => {
    for (const c of [1, 2, 5, 10, 20, 50, 0.1, 0.2, 0.5, 1000]) expect(isRound(c * MM, MM), String(c)).toBe(true);
    for (const c of [3, 4, 23.7, 0.25, 15]) expect(isRound(c * MM, MM), String(c)).toBe(false);
    expect(isRound(IN, IN)).toBe(true);
    expect(isRound(0.02, IN)).toBe(false);
  });
  it("never gives a length that is not one", () => {
    expect(roundCell(0, MM)).toBe(MM);
    expect(roundCell(Number.NaN, MM)).toBe(MM);
    expect(roundCell(Infinity, MM)).toBe(MM);
    expect(roundCell(-1, IN)).toBe(IN);
  });
  it("plans about ten squares across the model and twice its size, an even count", () => {
    for (const size of [0.237, 0.0481, 0.31, 1.7, 12, 3e-3, 0.95]) {
      for (const u of [MM, 1, IN]) {
        const g = gridPlan(size, u);
        expect(isRound(g.cell, u), `${size} m in ${u}`).toBe(true);
        expect(g.divisions % 2).toBe(0);
        expect(g.divisions).toBeGreaterThanOrEqual(2);
        expect(g.divisions).toBeLessThanOrEqual(4 * GRID_CELLS);
        expect(g.extent).toBeCloseTo(g.divisions * g.cell, 12);
        expect(g.extent).toBeGreaterThanOrEqual(2 * size - 1e-12);
        // a square within a factor of sqrt(10) / 2 of a tenth of the model
        expect(g.cell / (size / GRID_CELLS)).toBeGreaterThan(0.6);
        expect(g.cell / (size / GRID_CELLS)).toBeLessThan(1.6);
      }
    }
  });
});
