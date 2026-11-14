// Rung M.6's fourth fix round, after the stranger's walk 4 (GOAL.md, the
// record's "M.6, walk 4" and "M.6, fix round 4"): the pure parts of its
// viewer fixes, with the values the walk saw.
import { describe, expect, it } from "vitest";
import { currentRow } from "./events";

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
