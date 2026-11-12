import { describe, expect, it } from "vitest";
import { BIG_STEP, cameraKey, keyOwner, timelineKey } from "./keys";

// B-2 and U-5: the timeline took the keys of a focused slider, checkbox or
// button.
describe("keyOwner (B-2, U-5)", () => {
  it("gives a slider its arrows, Home, End and pages", () => {
    for (const k of ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "Home", "End", "PageUp", "PageDown"])
      expect(keyOwner({ tag: "INPUT", type: "range" }, k)).toBe("control");
    expect(keyOwner({ tag: "input", type: "range" }, " ")).toBe("timeline");
  });
  it("gives a checkbox its Space and a button its Space and Enter", () => {
    expect(keyOwner({ tag: "input", type: "checkbox" }, " ")).toBe("control");
    expect(keyOwner({ tag: "input", type: "checkbox" }, "ArrowRight")).toBe("timeline");
    expect(keyOwner({ tag: "button" }, " ")).toBe("control");
    expect(keyOwner({ tag: "button" }, "Enter")).toBe("control");
    expect(keyOwner({ tag: "button" }, "ArrowLeft")).toBe("timeline");
  });
  it("gives fields, menus and the tree every key", () => {
    for (const k of [" ", "ArrowLeft", "Home"]) {
      expect(keyOwner({ tag: "input", type: "text" }, k)).toBe("control");
      expect(keyOwner({ tag: "input", type: "number" }, k)).toBe("control");
      expect(keyOwner({ tag: "input", type: "search" }, k)).toBe("control");
      expect(keyOwner({ tag: "select" }, k)).toBe("control");
      expect(keyOwner({ tag: "div", inTree: true }, k)).toBe("control");
      expect(keyOwner({ tag: "div", editable: true }, k)).toBe("control");
    }
  });
  it("gives the timeline the page's keys, and the camera the 3-D view's", () => {
    for (const k of ["ArrowLeft", "ArrowRight", "Home", "End", " "]) expect(keyOwner({ tag: "body" }, k)).toBe("timeline");
    expect(keyOwner({ tag: "div" }, "ArrowLeft")).toBe("timeline");
    for (const k of ["ArrowLeft", "ArrowUp", "+", "-", "PageUp"]) expect(keyOwner({ tag: "canvas" }, k)).toBe("camera");
    for (const k of [" ", "Home", "End"]) expect(keyOwner({ tag: "canvas" }, k)).toBe("timeline");
  });
});

describe("timelineKey and cameraKey", () => {
  it("steps, jumps and toggles", () => {
    expect(timelineKey("ArrowRight", false)).toEqual({ kind: "step", frames: 1 });
    expect(timelineKey("ArrowLeft", true)).toEqual({ kind: "step", frames: -BIG_STEP });
    expect(timelineKey("End", false)).toEqual({ kind: "step", frames: Infinity });
    expect(timelineKey(" ", false)).toEqual({ kind: "toggle" });
    expect(timelineKey("x", false)).toBeNull();
  });
  it("orbits on arrows, pans on Shift + arrows, zooms on + and -", () => {
    expect(cameraKey("ArrowLeft", false)?.kind).toBe("orbit");
    expect(cameraKey("ArrowUp", true)?.kind).toBe("pan");
    const zin = cameraKey("+", false);
    const zout = cameraKey("-", false);
    expect(zin?.kind === "zoom" && zin.factor < 1).toBe(true);
    expect(zout?.kind === "zoom" && zout.factor > 1).toBe(true);
    expect(cameraKey("Home", false)).toBeNull();
  });
});
