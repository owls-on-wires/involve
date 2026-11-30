import { describe, expect, it } from "vitest";
import type { Box } from "./layout";
import { POPUP_GAP_PX, POPUP_KINDS, boxCorner, seenBox, within, placePopup, popupAfter, popupContent, tabIntoPopup, type PopupAnchor, type PopupState } from "./popup";

// Rung L.3 (1.8.0's item 3): the selection popup's logic.
const G = POPUP_GAP_PX;
const VIEW: Box = { x: 0, y: 0, w: 1400, h: 800 };
const W = 200;
const H = 100;

describe("placePopup: where the popup goes (rung L.3)", () => {
  it("by mouse, wholly up and right of the pointer: its left edge the gap right, its bottom the gap above", () => {
    const p = placePopup({ x: 600, y: 400 }, W, H, VIEW, VIEW, null, "mouse")!;
    expect(p).toEqual({ left: 600 + G, top: 400 - G - H });
    // its top-left corner is up and right of the pointer, and the box does
    // not reach the pointer's row
    expect(p.left).toBeGreaterThan(600);
    expect(p.top + H).toBeLessThan(400);
  });
  it("flips to the left at the free box's right edge, below at its top, both at the top-right corner", () => {
    expect(placePopup({ x: 1300, y: 400 }, W, H, VIEW, VIEW, null, "mouse")).toEqual({ left: 1300 - G - W, top: 400 - G - H });
    expect(placePopup({ x: 600, y: 50 }, W, H, VIEW, VIEW, null, "mouse")).toEqual({ left: 600 + G, top: 50 + G });
    expect(placePopup({ x: 1300, y: 50 }, W, H, VIEW, VIEW, null, "mouse")).toEqual({ left: 1300 - G - W, top: 50 + G });
  });
  it("flips against the free box, not the view: a column covering the view's left is a bound", () => {
    const free: Box = { x: 300, y: 0, w: 1100, h: 800 };
    // right of the column, the pointer near its edge: up-right as usual
    expect(placePopup({ x: 320, y: 400 }, W, H, VIEW, free, null, "mouse")).toEqual({ left: 320 + G, top: 400 - G - H });
    // free box's right edge at 1000 (a panel to the right): flipped left
    const narrowFree: Box = { x: 0, y: 0, w: 1000, h: 800 };
    expect(placePopup({ x: 900, y: 400 }, W, H, VIEW, narrowFree, null, "mouse")).toEqual({ left: 900 - G - W, top: 400 - G - H });
  });
  it("slides along the horizontal where neither side fits (a narrow window), its vertical side kept", () => {
    const narrow: Box = { x: 0, y: 0, w: 360, h: 600 };
    const p = placePopup({ x: 180, y: 300 }, 220, H, narrow, narrow, null, "mouse")!;
    expect(p).toEqual({ left: 360 - 220, top: 300 - G - H });
    expect(p.top + H).toBeLessThan(300);
  });
  it("by touch, centred above the tap; below where there is no room; slid inside", () => {
    expect(placePopup({ x: 600, y: 400 }, W, H, VIEW, VIEW, null, "touch")).toEqual({ left: 600 - W / 2, top: 400 - G - H });
    expect(placePopup({ x: 600, y: 60 }, W, H, VIEW, VIEW, null, "touch")).toEqual({ left: 600 - W / 2, top: 60 + G });
    expect(placePopup({ x: 30, y: 400 }, W, H, VIEW, VIEW, null, "touch")).toEqual({ left: 0, top: 400 - G - H });
    expect(placePopup({ x: 1390, y: 400 }, W, H, VIEW, VIEW, null, "touch")).toEqual({ left: 1400 - W, top: 400 - G - H });
  });
  it("keeps clear of the info panel when another side allows", () => {
    // the info panel at the view's bottom right; a pointer under its top
    // left corner: up-right would lie over it
    const info: Box = { x: 1000, y: 500, w: 400, h: 300 };
    const p = placePopup({ x: 900, y: 650 }, W, H, VIEW, VIEW, info, "mouse")!;
    expect(p).toEqual({ left: 900 - G - W, top: 650 - G - H });
    const overlap = p.left < info.x + info.w && p.left + W > info.x && p.top < info.y + info.h && p.top + H > info.y;
    expect(overlap).toBe(false);
    // by touch: above the tap, slid clear where it can be; a tap under the
    // panel's top (a box's corner projected there), above the panel
    const t = placePopup({ x: 1100, y: 700 }, W, H, VIEW, VIEW, info, "touch")!;
    expect(t).toEqual({ left: 1000, top: info.y - G - H });
  });
  it("lies over the info panel only when nothing else fits, and is then clamped inside", () => {
    const small: Box = { x: 0, y: 0, w: 220, h: 120 };
    const info: Box = { x: 0, y: 0, w: 220, h: 120 };
    const p = placePopup({ x: 110, y: 60 }, W, H, small, small, info, "mouse")!;
    expect(p.left).toBeGreaterThanOrEqual(0);
    expect(p.top).toBeGreaterThanOrEqual(0);
    expect(p.left + W).toBeLessThanOrEqual(220);
    expect(p.top + H).toBeLessThanOrEqual(120);
  });
  it("is clamped into the view where the free box cannot hold it", () => {
    const tiny: Box = { x: 100, y: 100, w: 50, h: 50 };
    const p = placePopup({ x: 120, y: 120 }, W, H, VIEW, tiny, null, "mouse")!;
    expect(p).toEqual({ left: 120 + G, top: 120 - G - H });
  });
  it("is hidden while its anchor is off the view (the part turned out of sight)", () => {
    expect(placePopup({ x: -5, y: 400 }, W, H, VIEW, VIEW, null, "mouse")).toBeNull();
    expect(placePopup({ x: 600, y: 801 }, W, H, VIEW, VIEW, null, "touch")).toBeNull();
    expect(placePopup({ x: NaN, y: 400 }, W, H, VIEW, VIEW, null, "mouse")).toBeNull();
  });
  it("at 360 x 740, a grid of taps: every popup inside the view, above the tap where it fits, never over the tap", () => {
    // the view's box at 360 x 740 with the player under it (about 640 px
    // tall); the info card docked at its bottom right
    const view: Box = { x: 0, y: 0, w: 360, h: 640 };
    const free: Box = { x: 0, y: 0, w: 360, h: 560 };
    const info: Box = { x: 160, y: 560, w: 200, h: 80 };
    const w = 230;
    const h = 120;
    for (let y = 10; y < 640; y += 30) {
      for (let x = 10; x < 360; x += 30) {
        const p = placePopup({ x, y }, w, h, view, free, info, "touch")!;
        expect(p.left).toBeGreaterThanOrEqual(view.x);
        expect(p.left + w).toBeLessThanOrEqual(view.x + view.w);
        expect(p.top).toBeGreaterThanOrEqual(view.y);
        expect(p.top + h).toBeLessThanOrEqual(view.y + view.h);
        if (y - G - h >= free.y && y <= free.y + free.h) expect(p.top + h, `(${x}, ${y})`).toBe(y - G);
        const covers = x >= p.left && x <= p.left + w && y >= p.top && y <= p.top + h;
        if (y <= free.y + free.h) expect(covers, `(${x}, ${y}) covered`).toBe(false);
      }
    }
  });
});

describe("seenBox and within: the view less the open column (rung L.3)", () => {
  it("takes the column's width off the view's left; closed, the view whole", () => {
    expect(seenBox(VIEW, null)).toEqual(VIEW);
    expect(seenBox(VIEW, { x: 48, y: 0, w: 300, h: 800 })).toEqual({ x: 348, y: 0, w: 1052, h: 800 });
    // narrow: the column over all but a strip
    expect(seenBox({ x: 0, y: 0, w: 360, h: 640 }, { x: 0, y: 0, w: 200, h: 640 })).toEqual({ x: 200, y: 0, w: 160, h: 640 });
  });
  it("a part under the column has its popup hidden", () => {
    const seen = seenBox(VIEW, { x: 0, y: 0, w: 300, h: 800 });
    expect(placePopup({ x: 250, y: 400 }, W, H, seen, seen, null, "mouse")).toBeNull();
    expect(placePopup({ x: 350, y: 400 }, W, H, seen, seen, null, "mouse")).toEqual({ left: 350 + G, top: 400 - G - H });
  });
  it("where the seen strip is narrower than the popup, its right edge is the strip's (the window's), never past it", () => {
    const strip = seenBox({ x: 0, y: 0, w: 360, h: 640 }, { x: 0, y: 0, w: 200, h: 640 });
    const p = placePopup({ x: 300, y: 300 }, 220, H, strip, strip, null, "mouse")!;
    expect(p.left + 220).toBe(360);
  });
  it("within: the common part of two boxes", () => {
    expect(within({ x: 0, y: 0, w: 100, h: 100 }, { x: 50, y: 20, w: 100, h: 50 })).toEqual({ x: 50, y: 20, w: 50, h: 50 });
    expect(within({ x: 0, y: 0, w: 10, h: 10 }, { x: 50, y: 50, w: 10, h: 10 })).toEqual({ x: 50, y: 50, w: 0, h: 0 });
  });
});

describe("popupContent: what the popup shows for each kind (rung L.3)", () => {
  it("a body: its name, the opacity slider with the row's value and words, the show box, Hide", () => {
    const c = popupContent({ kind: "body", name: "Drum", shown: true, opacity: 0.35 });
    expect(c.title).toBe("Drum");
    expect(c.opacity).toEqual({ value: 0.35, text: "35%", label: "Drum opacity" });
    expect(c.shown).toEqual({ checked: true, label: "show Drum" });
    expect(c.hide).toEqual({ label: "Hide Drum" });
  });
  it("a body hidden: the box unticked; an opacity out of range read inside it", () => {
    expect(popupContent({ kind: "body", name: "B", shown: false, opacity: 1 }).shown.checked).toBe(false);
    expect(popupContent({ kind: "body", name: "B", shown: true, opacity: 1.5 }).opacity?.value).toBe(1);
    expect(popupContent({ kind: "body", name: "B", shown: true, opacity: -1 }).opacity?.text).toBe("0%");
  });
  it("a cable and a spring: the show box and Hide, no opacity (a cord has a thickness, not an opacity)", () => {
    for (const kind of ["cable", "spring"] as const) {
      const c = popupContent({ kind, name: "hang", shown: true, opacity: 0.5 });
      expect(c.opacity).toBeNull();
      expect(c.shown.label).toBe("show hang");
      expect(c.hide.label).toBe("Hide hang");
    }
  });
});

describe("popupAfter: when the popup comes and goes (rung L.3)", () => {
  const at: PopupAnchor = { kind: "point", local: [1, 2, 3] };
  const open: PopupState = { sel: { kind: "body", index: 2 }, anchor: at, pointer: "mouse" };
  it("comes with a body chosen, at the anchor asked, and again with the next", () => {
    expect(popupAfter(null, { kind: "body", index: 2 }, "chosen", at, "touch")).toEqual({ sel: { kind: "body", index: 2 }, anchor: at, pointer: "touch" });
    expect(popupAfter(open, { kind: "body", index: 3 }, "chosen")).toEqual({ sel: { kind: "body", index: 3 }, anchor: { kind: "box" }, pointer: "mouse" });
  });
  it("goes with the selection, whichever way it went", () => {
    expect(popupAfter(open, null, "chosen")).toBeNull();
    expect(popupAfter(open, null, "kept")).toBeNull();
  });
  it("is left as it is by a kept choice of the same element; a kept choice of another opens it at its box", () => {
    expect(popupAfter(open, { kind: "body", index: 2 }, "kept")).toBe(open);
    expect(popupAfter(null, { kind: "body", index: 4 }, "kept")).toEqual({ sel: { kind: "body", index: 4 }, anchor: { kind: "box" }, pointer: "mouse" });
  });
  it("only for the kinds wired (bodies at L.3)", () => {
    expect(POPUP_KINDS).toEqual(["body"]);
    expect(popupAfter(open, { kind: "cable", index: 0 }, "chosen")).toBeNull();
    expect(popupAfter(null, { kind: "spring", index: 0 }, "chosen")).toBeNull();
  });
});

describe("tabIntoPopup and boxCorner (rung L.3)", () => {
  it("the first Tab after the popup opens moves into it; Shift+Tab, a modifier or the focus already in it do not", () => {
    const none = { shift: false, other: false };
    expect(tabIntoPopup(true, "Tab", none, false)).toBe(true);
    expect(tabIntoPopup(false, "Tab", none, false)).toBe(false);
    expect(tabIntoPopup(true, "Tab", { shift: true, other: false }, false)).toBe(false);
    expect(tabIntoPopup(true, "Tab", { shift: false, other: true }, false)).toBe(false);
    expect(tabIntoPopup(true, "Tab", none, true)).toBe(false);
    expect(tabIntoPopup(true, "Enter", none, false)).toBe(false);
  });
  it("a box's top-right on screen: the largest x and the smallest y of its corners", () => {
    expect(boxCorner([{ x: 10, y: 50 }, { x: 40, y: 20 }, { x: 30, y: 70 }])).toEqual({ x: 40, y: 20 });
    expect(boxCorner([])).toBeNull();
  });
});
