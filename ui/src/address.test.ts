import { describe, expect, it } from "vitest";
import { ADDRESS_INTERVAL_MS, addressDue, clampFrame, frameParam, historyAction, readAddress, runAddress } from "./address";

// B-1: `frame=abc` and `frame=12.7` never opened the run (NaN and a
// fraction passed the clamp); -5 and 99999 already worked.
describe("frameParam and clampFrame (B-1)", () => {
  it("reads a garbled frame as 0 and a fraction as the nearest frame", () => {
    expect(frameParam("abc")).toBe(0);
    expect(frameParam("")).toBe(0);
    expect(frameParam(null)).toBe(0);
    expect(frameParam("12.7")).toBe(13);
    expect(frameParam("12.2")).toBe(12);
    expect(frameParam("1e2")).toBe(100);
    expect(frameParam("-5")).toBe(0);
    expect(frameParam("NaN")).toBe(0);
  });
  it("clamps to a whole frame of the run", () => {
    expect(clampFrame(99999, 261)).toBe(260);
    expect(clampFrame(frameParam("Infinity"), 261)).toBe(260);
    expect(clampFrame(NaN, 261)).toBe(0);
    expect(clampFrame(12.7, 261)).toBe(13);
    expect(clampFrame(-3, 261)).toBe(0);
    expect(clampFrame(5, 0)).toBe(0);
    for (const raw of ["abc", "12.7", "-5", "99999", "", "1e300", "0x10"]) {
      const f = clampFrame(frameParam(raw), 261);
      expect(Number.isInteger(f) && f >= 0 && f <= 260).toBe(true);
    }
  });
  it("round-trips an id that needs escaping", () => {
    const id = "0/odd & #1 %20 'q'/trajectory.npz";
    expect(readAddress(runAddress(id, 7))).toEqual({ run: id, frame: 7, theme: null });
    expect(readAddress("?run=0%2Fa.isim&frame=abc")).toEqual({ run: "0/a.isim", frame: 0, theme: null });
  });
  // N.6's second pass, S-1: `?run=` opened nothing beside a full tree
  it("reads an empty run as none named (the first run opens)", () => {
    expect(readAddress("?run=").run).toBeNull();
    expect(readAddress("?run=&frame=3")).toEqual({ run: null, frame: 3, theme: null });
  });
  // rung N.7: the VS Code pane names the editor's theme; a reload keeps it
  it("reads and keeps a theme, light or dark only", () => {
    expect(readAddress("?run=a&theme=light").theme).toBe("light");
    expect(readAddress("?run=a&theme=dark").theme).toBe("dark");
    expect(readAddress("?run=a&theme=blue").theme).toBeNull();
    expect(readAddress(runAddress("a", 2, "light"))).toEqual({ run: "a", frame: 2, theme: "light" });
    expect(runAddress("a", 2)).toBe("?run=a&frame=2");
  });
});

// U-7 and U-19: opening a run replaced the history entry, so Back left
// the viewer.
describe("historyAction (U-7, U-19)", () => {
  it("adds an entry for a run opened by the user, and only then", () => {
    expect(historyAction("user", false)).toBe("push");
    expect(historyAction("user", true)).toBe("replace");
    expect(historyAction("start", false)).toBe("replace");
    expect(historyAction("retry", true)).toBe("replace");
    expect(historyAction("history", false)).toBe("none");
  });
});

// B-11: the address was not written while playing.
describe("addressDue (B-11)", () => {
  it("writes when paused, and while playing once a second", () => {
    expect(addressDue(false, 0, 1)).toBe(true);
    expect(addressDue(true, 1000, 1000 + ADDRESS_INTERVAL_MS - 1)).toBe(false);
    expect(addressDue(true, 1000, 1000 + ADDRESS_INTERVAL_MS)).toBe(true);
  });
});
