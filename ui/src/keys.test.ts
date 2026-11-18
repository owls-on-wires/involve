import { describe, expect, it } from "vitest";
import { BIG_STEP, CAMERA_SCHEMES, DOUBLE_MS, DoubleClick, DOUBLE_PX, TOUCH_BINDINGS, bindingsText, cameraKey, dragAction, isDouble, keyOwner, mouseButtons, pageStep, timelineKey, touchText, wrapFocus, type MouseScheme } from "./keys";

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

// Rung B.3: the mouse's two schemes and the double-click, from one table.
describe("the mouse's schemes (B.3)", () => {
  const schemes = Object.keys(CAMERA_SCHEMES) as MouseScheme[];
  it("offers Involve's (1.4.1's bindings) and Fusion 360's", () => {
    expect(schemes).toEqual(["involve", "fusion"]);
  });
  it("sets the controls so that every drag in the table does what its row says", () => {
    for (const s of schemes)
      for (const b of CAMERA_SCHEMES[s].bindings.filter((x) => x.kind === "drag"))
        for (const held of b.mod === "either" ? [false, true] : [b.mod === "held"]) expect(dragAction(s, b.button!, held), `${s}: ${b.words}`).toBe(b.action);
  });
  it("writes every drag the controls make: each button with and without a modifier is exactly one row", () => {
    for (const s of schemes)
      for (const button of [0, 1, 2] as const)
        for (const held of [false, true]) {
          const rows = CAMERA_SCHEMES[s].bindings.filter((b) => b.kind === "drag" && b.button === button && (b.mod === "either" || (b.mod === "held") === held));
          expect(rows.length, `${s}: button ${button}, modifier ${held}`).toBe(1);
          expect(rows[0]!.action, `${s}: ${rows[0]!.words}`).toBe(dragAction(s, button, held));
        }
  });
  it("keeps 1.4.1's buttons in Involve's: three's OrbitControls defaults", () => {
    // OrbitControls r160: LEFT ROTATE, MIDDLE DOLLY, RIGHT PAN
    expect(mouseButtons("involve")).toEqual({ LEFT: "orbit", MIDDLE: "zoom", RIGHT: "pan" });
    expect(dragAction("involve", 0, true)).toBe("pan");
  });
  it("gives Fusion 360's: middle-drag pans, Shift and middle-drag orbits, the left button chooses", () => {
    expect(mouseButtons("fusion")).toEqual({ LEFT: "none", MIDDLE: "pan", RIGHT: "none" });
    expect(dragAction("fusion", 1, false)).toBe("pan");
    expect(dragAction("fusion", 1, true)).toBe("orbit");
    expect(dragAction("fusion", 0, false)).toBe("none");
    expect(dragAction("fusion", 0, true)).toBe("none");
  });
  it("zooms toward the pointer by the wheel and fixes the pivot by a double-click in both", () => {
    for (const s of schemes) {
      const b = CAMERA_SCHEMES[s].bindings;
      expect(b.find((x) => x.kind === "wheel")?.action, s).toBe("zoomCursor");
      expect(b.find((x) => x.kind === "double" && x.on === "model")?.action, s).toBe("pivot");
      expect(b.find((x) => x.kind === "double" && x.on === "empty")?.action, s).toBe("pivotCentre");
    }
    expect(TOUCH_BINDINGS.find((x) => x.on === "doubleTap")?.action).toBe("pivot");
  });
  it("writes each scheme in a sentence holding every row's words", () => {
    for (const s of schemes) {
      const t = bindingsText(s);
      expect(t.startsWith(`${CAMERA_SCHEMES[s].label}: `)).toBe(true);
      for (const b of CAMERA_SCHEMES[s].bindings) expect(t).toContain(b.words);
    }
    for (const b of TOUCH_BINDINGS) expect(touchText()).toContain(b.words);
    expect(bindingsText("fusion")).toContain("a middle-drag pans; Shift and a middle-drag orbits");
    expect(bindingsText("involve")).not.toContain("orbit's centre");
  });
  it("tells a double-click from two clicks by time and place", () => {
    const a = { x: 100, y: 100, t: 1000 };
    expect(isDouble(null, a)).toBe(false);
    expect(isDouble(a, { x: 104, y: 103, t: 1000 + DOUBLE_MS })).toBe(true);
    expect(isDouble(a, { x: 100, y: 100, t: 1001 + DOUBLE_MS })).toBe(false);
    expect(isDouble(a, { x: 100 + DOUBLE_PX + 1, y: 100, t: 1100 })).toBe(false);
    expect(isDouble(a, { x: 100, y: 100, t: 999 })).toBe(false);
  });
  it("takes no drag between two clicks for a double-click (attempt 1's note 7)", () => {
    const d = new DoubleClick();
    expect(d.click(100, 100, 1000)).toBe(false);
    expect(d.click(102, 101, 1200)).toBe(true);
    // a third click after a double is a first one again
    expect(d.click(102, 101, 1300)).toBe(false);
    const e = new DoubleClick();
    e.click(100, 100, 1000);
    e.cancel(); // an orbit, or a right-drag, between
    expect(e.click(100, 100, 1300)).toBe(false);
    expect(e.click(100, 100, 1400)).toBe(true);
  });
});
