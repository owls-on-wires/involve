import { describe, expect, it } from "vitest";
import { BIG_STEP, cameraKey, keyOwner, pageStep, timelineKey, wrapFocus } from "./keys";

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

// The closing walk-through, round 2, item 3: the timeline's track took no
// focus; now it is a slider in the Tab order, with a slider's keys.
describe("the track as a slider", () => {
  it("is the timeline's: a div takes the keys as the page does", () => {
    for (const k of ["ArrowUp", "ArrowDown", "PageUp", "PageDown", "Home", "End", " "]) expect(keyOwner({ tag: "DIV" }, k)).toBe("timeline");
  });
  it("steps up and right forward, down and left back, the page keys a page", () => {
    const s = { page: 176 };
    expect(timelineKey("ArrowUp", false, s)).toEqual({ kind: "step", frames: 1 });
    expect(timelineKey("ArrowDown", true, s)).toEqual({ kind: "step", frames: -BIG_STEP });
    expect(timelineKey("ArrowRight", false, s)).toEqual({ kind: "step", frames: 1 });
    expect(timelineKey("PageUp", false, s)).toEqual({ kind: "step", frames: 176 });
    expect(timelineKey("PageDown", false, s)).toEqual({ kind: "step", frames: -176 });
    expect(timelineKey("End", false, s)).toEqual({ kind: "step", frames: Infinity });
    expect(timelineKey(" ", false, s)).toEqual({ kind: "toggle" });
  });
  it("leaves the page keys and up and down alone off the track", () => {
    for (const k of ["ArrowUp", "ArrowDown", "PageUp", "PageDown"]) expect(timelineKey(k, false)).toBeNull();
  });
  it("pages a tenth of the run, never less than Shift's step", () => {
    expect(pageStep(1761)).toBe(176);
    expect(pageStep(261)).toBe(26);
    expect(pageStep(20)).toBe(BIG_STEP);
    expect(pageStep(0)).toBe(BIG_STEP);
  });
});

// Item 4 of the same: Tab past the settings' last control left the panel.
describe("wrapFocus", () => {
  it("wraps at the ends and leaves the middle to the browser", () => {
    expect(wrapFocus(4, 5, false)).toBe(0);
    expect(wrapFocus(0, 5, true)).toBe(4);
    expect(wrapFocus(2, 5, false)).toBeNull();
    expect(wrapFocus(2, 5, true)).toBeNull();
    expect(wrapFocus(0, 5, false)).toBeNull();
    expect(wrapFocus(4, 5, true)).toBeNull();
  });
  it("brings a focus from outside in", () => {
    expect(wrapFocus(-1, 5, false)).toBe(0);
    expect(wrapFocus(-1, 5, true)).toBe(4);
    expect(wrapFocus(-1, 0, false)).toBeNull();
    expect(wrapFocus(0, 1, false)).toBe(0);
  });
});
