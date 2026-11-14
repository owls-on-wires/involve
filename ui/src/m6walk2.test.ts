// Rung M.6's second fix round, after the stranger's walk 2 (GOAL.md, the
// record's "M.6, walk 2" and "M.6, fix round 2"): the pure parts of its
// viewer fixes, with the numbers the walk saw.  (Finding 1's framing is in
// eventframe.test.ts.)
import { describe, expect, it } from "vitest";
import { compareLines } from "./compare";
import { readout, type JointBody } from "./readout";
import { STANDARD_UNITS, setUnits } from "./units";

const car: JointBody = { name: "Car", kind: "slide", axis: [1, 0, 0], X0: [0, 0, 0], Q0: [1, 0, 0, 0] } as unknown as JointBody;

describe("no drive compared for a body nothing drives (finding 7)", () => {
  it("leaves the pinned block's drive line out when neither frame's body is driven", () => {
    setUnits({ ...STANDARD_UNITS });
    // the counterweight's car: the run's file holds a drive column of
    // zeros for it, and nothing drives it
    const now = readout(car, 0.06, 0, { drive: 0, driven: false, stops: [{ name: "floor", force: 0 }] }, "");
    const then = readout(car, -0.08, 0, { drive: 0, driven: false, stops: [{ name: "floor", force: 0 }] }, "");
    expect(now.lines).toContain("drive: none (nothing drives it)");
    expect(now.driven).toBe(false);
    const lines = compareLines(car, now, then, "frame 0");
    expect(lines.some((l) => l.startsWith("drive"))).toBe(false);
    expect(lines.some((l) => l.startsWith("travel"))).toBe(true);
    expect(lines.some((l) => l.startsWith("stop floor"))).toBe(true);
  });
  it("keeps it for a driven body, and for one whose drive reads other than 0 at either frame", () => {
    setUnits({ ...STANDARD_UNITS });
    const driven = readout(car, 0.06, 0, { drive: 0, driven: true, stops: [] }, "");
    const idle = readout(car, 0, 0, { drive: 0, driven: false, stops: [] }, "");
    expect(compareLines(car, driven, idle, "frame 0").find((l) => l.startsWith("drive"))).toBe("drive: 0 N now, 0 N pinned, difference 0 N");
    const pushed = readout(car, 0, 0, { drive: 1.5, driven: false, stops: [] }, "");
    expect(pushed.driven).toBe(true);
    expect(compareLines(car, idle, pushed, "frame 0").find((l) => l.startsWith("drive"))).toBe("drive: 0 N now, 1.50 N pinned, difference -1.50 N");
  });
});
