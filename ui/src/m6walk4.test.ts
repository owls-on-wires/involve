// Rung M.6's fourth fix round, after the stranger's walk 4 (GOAL.md, the
// record's "M.6, walk 4" and "M.6, fix round 4"): the pure parts of its
// viewer fixes, with the values the walk saw.
import { describe, expect, it } from "vitest";
import { currentRow } from "./events";
import { offsetValueText } from "./section";
import { STANDARD_UNITS, type Units } from "./units";

describe("the chosen event's row is marked (finding 3)", () => {
  it("marks the chosen event's row while its line is under the track", () => {
    expect(currentRow(6, 3, true)).toBe(3);
    expect(currentRow(6, 0, true)).toBe(0);
  });
  it("marks none while no event is chosen, or before its frame is shown", () => {
    expect(currentRow(6, null, true)).toBeNull();
    expect(currentRow(6, 3, false)).toBeNull();
    expect(currentRow(0, null, false)).toBeNull();
  });
  it("marks none for an index the list does not hold", () => {
    expect(currentRow(6, 6, true)).toBeNull();
    expect(currentRow(6, -1, true)).toBeNull();
    expect(currentRow(6, 1.5, true)).toBeNull();
  });
});

describe("the section slider's value in words (finding 5)", () => {
  const mm: Units = { ...STANDARD_UNITS };
  it("says the walk's 2e-15 mm as the offset's box writes it", () => {
    // the slider's value was 2e-15 (mm): an offset of 2e-18 m
    expect(offsetValueText(2e-18, mm)).toBe("0.000 mm");
    expect(offsetValueText(-2e-18, mm)).toBe("0.000 mm");
    expect(offsetValueText(0, mm)).toBe("0.000 mm");
    expect(offsetValueText(-0.01656, mm)).toBe("-16.56 mm");
    expect(offsetValueText(0.01653, mm)).toBe("16.53 mm");
  });
  it("in the settings' length unit", () => {
    expect(offsetValueText(0.0254, { ...mm, length: "in" })).toMatch(/^1\.0+ in$/);
    expect(offsetValueText(1.5, { ...mm, length: "m" })).toMatch(/^1\.50* m$/);
    expect(offsetValueText(1e-9, { ...mm, length: "m" })).not.toMatch(/e-/);
  });
});
