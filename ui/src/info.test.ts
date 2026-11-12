import { describe, expect, it } from "vitest";
import { bodiesLine, cablesLine, detailLabel, emptyRootText, meshFailure, meshProgress } from "./info";

describe("the info panel's lines (B-9)", () => {
  it("counts what is shown, not what is hidden", () => {
    expect(bodiesLine(5, 5, 7922, 0)).toBe("Bodies: 5 (7,922 faces drawn)");
    expect(bodiesLine(5, 0, 0, 0)).toBe("Bodies: 5 (0 of 5 shown, 0 faces drawn)");
    expect(bodiesLine(5, 2, 100, 1)).toBe("Bodies: 5 (2 of 5 shown, 100 faces drawn, 1 mesh loading)");
    expect(cablesLine(3, 3, 15)).toBe("Cables: 3 (15 points)");
    expect(cablesLine(3, 0, 0)).toBe("Cables: 3 (0 of 3 shown)");
  });
});

describe("the mesh words (U-10, U-11, B-8)", () => {
  it("names a level short enough for its menu", () => {
    expect(detailLabel(50000, true)).toBe("50,000 faces (full)");
    expect(detailLabel(5000, false)).toBe("5,000 faces");
    expect(detailLabel(null, false)).toBe("-");
    expect(detailLabel(50000, true).length).toBeLessThanOrEqual(20);
  });
  it("gives progress as n of m, and says what is drawn after a failure", () => {
    expect(meshProgress(3, 5, "5,000 faces")).toContain("3 of 5");
    const f = meshFailure(5, 5, "20,000 faces", "50,000 faces (full)", true);
    expect(f).toContain("5 meshes not loaded at 20,000 faces");
    expect(f).toContain("drawn as before (50,000 faces (full))");
    expect(f).toContain("menu is back");
    expect(meshFailure(1, 0, "5,000 faces", null, false)).toContain("drawn as markers");
  });
});

describe("the empty root (U-12)", () => {
  it("names the roots and says what to put there", () => {
    const t = emptyRootText(["/data/runs"]);
    expect(t).toContain("/data/runs");
    expect(t).toContain(".isim");
    expect(t).toContain("refresh");
    expect(emptyRootText(["/a", "/b"])).toContain("roots: /a, /b");
  });
});
