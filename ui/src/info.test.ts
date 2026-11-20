import { describe, expect, it } from "vitest";
import { bodiesLine, brandText, cablesLine, detailLabel, emptyRootText, meshFailure, meshProgress, springsLine, widthNote } from "./info";

describe("the info panel's lines (B-9)", () => {
  it("counts what is shown, not what is hidden", () => {
    expect(bodiesLine(5, 5, 7922, 0)).toBe("Bodies: 5 (7,922 faces drawn)");
    expect(bodiesLine(5, 0, 0, 0)).toBe("Bodies: 5 (0 of 5 shown, 0 faces drawn)");
    expect(bodiesLine(5, 2, 100, 1)).toBe("Bodies: 5 (2 of 5 shown, 100 faces drawn, 1 mesh loading)");
    expect(cablesLine(3, 3, 15)).toBe("Cables: 3 (15 points drawn)");
    expect(cablesLine(3, 0, 0)).toBe("Cables: 3 (0 of 3 shown)");
  });
  // rung F.5 (1.7.0): the springs counted as the cables are, the shown
  // ones only when some are hidden; no line for a run without a spring
  it("counts the springs shown, as the cables", () => {
    expect(springsLine(2, 2)).toBe("Springs: 2");
    expect(springsLine(2, 1)).toBe("Springs: 2 (1 of 2 shown)");
    expect(springsLine(2, 0)).toBe("Springs: 2 (0 of 2 shown)");
    expect(springsLine(0, 0)).toBe("");
  });

  // rung F.7: every cable and spring at its true size; the card says so
  // when the width control draws them wider
  it("says when the width control draws the cables and the springs' wire wider than they are", () => {
    expect(cablesLine(3, 3, 15, 1)).toBe("Cables: 3 (15 points drawn)");
    expect(cablesLine(3, 3, 15, 3)).toBe("Cables: 3 (15 points drawn), drawn 3× their diameter");
    expect(cablesLine(1, 1, 0, 1.5)).toBe("Cables: 1, drawn 1.5× its diameter");
    expect(cablesLine(0, 0, 0, 4)).toBe("Cables: 0");
    expect(springsLine(2, 2, 1)).toBe("Springs: 2");
    expect(springsLine(2, 1, 8)).toBe("Springs: 2 (1 of 2 shown), wire drawn 8× its diameter");
    expect(springsLine(0, 0, 8)).toBe("");
    expect(widthNote(2, 1)).toBe("");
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
    expect(t).toContain("Refresh");
    expect(emptyRootText(["/a", "/b"])).toContain("roots: /a, /b");
  });
});

import { bodyTip, gridText } from "./info";

describe("bodyTip and gridText (F-3, F-5)", () => {
  it("names a body and its kind, and says when it has no mesh", () => {
    expect(bodyTip("LoadB", "slide", true)).toEqual({ name: "LoadB", detail: "slide" });
    expect(bodyTip("Post", "fixed", false).detail).toBe("fixed (no mesh: drawn from the scene)");
  });
  it("gives the grid's square in mm", () => {
    expect(gridText(0.048)).toBe("Grid: one square is 48.0 mm across.");
    expect(gridText(0.25)).toBe("Grid: one square is 250 mm across.");
    expect(gridText(0.00123)).toBe("Grid: one square is 1.23 mm across.");
    expect(gridText(0)).toBe("");
  });
});

// rung N.7: the title's version is the server's, never the app's own
describe("brandText", () => {
  it("names the version and the commit; says when the server did not", () => {
    expect(brandText("1.1.0", "abc123def456")).toEqual({ version: "1.1.0", title: "Involve 1.1.0, commit abc123def456" });
    expect(brandText("1.1.0", null)).toEqual({ version: "1.1.0", title: "Involve 1.1.0" });
    expect(brandText(null, null).version).toBe("");
  });
});
