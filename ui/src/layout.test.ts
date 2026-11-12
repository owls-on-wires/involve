import { describe, expect, it } from "vitest";
import { NARROW_LAYOUT_PX, isNarrow, placeCorner, placeTip, relayout, startPanels, tapTipStays, togglePanel } from "./layout";

// U-6: the tooltip stays in the window.
describe("placeTip (U-6)", () => {
  it("goes below and right of the pointer, or to its other side at an edge", () => {
    expect(placeTip(100, 100, 200, 50, 800, 600)).toEqual({ left: 114, top: 114 });
    expect(placeTip(700, 100, 200, 50, 800, 600)).toEqual({ left: 486, top: 114 });
    expect(placeTip(100, 580, 200, 50, 800, 600)).toEqual({ left: 114, top: 516 });
    // wider than the window: at its left edge
    expect(placeTip(100, 100, 900, 50, 800, 600).left).toBe(0);
  });
});

// U-1 and U-14: in a narrow window the panels covered each other and the
// clock; they fold to strips and open one at a time.
describe("the panels (U-1, U-14)", () => {
  it("is narrow under the stated width, which holds the VS Code pane", () => {
    expect(isNarrow(360)).toBe(true);
    expect(isNarrow(950)).toBe(true);
    expect(isNarrow(NARROW_LAYOUT_PX)).toBe(false);
    expect(isNarrow(1400)).toBe(false);
  });
  it("starts folded when narrow, open when wide", () => {
    expect(startPanels(true, true)).toEqual({ files: false, bodies: false, controls: false });
    expect(startPanels(false, false)).toEqual({ files: false, bodies: true, controls: true });
  });
  it("folds going narrow and, going wide, gives the files panel back as it was", () => {
    // the files panel open wide, through a narrow window, wide again
    const wide = { files: true, bodies: true, controls: true };
    const n = relayout(true, wide, false);
    expect(n.panels).toEqual({ files: false, bodies: false, controls: false });
    expect(n.filesWide).toBe(true);
    // a panel opened while narrow is not what comes back
    const w = relayout(false, togglePanel(n.panels, "controls", true), n.filesWide);
    expect(w.panels).toEqual({ files: true, bodies: true, controls: true });
    // folded wide, folded again after the trip
    const n2 = relayout(true, { files: false, bodies: true, controls: false }, true);
    expect(relayout(false, togglePanel(n2.panels, "files", true), n2.filesWide).panels).toEqual({ files: false, bodies: true, controls: true });
  });
  it("opens one at a time when narrow, each alone when wide", () => {
    let o = startPanels(true, false);
    o = togglePanel(o, "bodies", true);
    expect(o).toEqual({ files: false, bodies: true, controls: false });
    o = togglePanel(o, "controls", true);
    expect(o).toEqual({ files: false, bodies: false, controls: true });
    o = togglePanel(o, "controls", true);
    expect(o).toEqual({ files: false, bodies: false, controls: false });
    let w = startPanels(false, true);
    w = togglePanel(w, "files", false);
    expect(w).toEqual({ files: false, bodies: true, controls: true });
    w = togglePanel(w, "bodies", false);
    expect(w).toEqual({ files: false, bodies: false, controls: true });
  });
});

// rung N.7: N.6's second pass found the triad over the info panel at 360
// and 420 px (S-2) and a tap's tip over the read-out at 390 px
describe("placeCorner and placeTip's avoid (N.7)", () => {
  it("puts the corner mark in the free part's lower right, clear of the info panel", () => {
    const free = { x: 54, y: 10, w: 252, h: 500 };
    expect(placeCorner(free, 88, 6, null)).toEqual({ left: 212, top: 416 });
    // the info panel at the lower left, reaching under the corner
    const info = { x: 54, y: 430, w: 232, h: 100 };
    const at = placeCorner(free, 88, 6, info);
    expect(at).toEqual({ left: 212, top: 336 });
    expect(at.top + 88).toBeLessThanOrEqual(info.y);
    // clear of it already: unmoved
    expect(placeCorner(free, 88, 6, { x: 54, y: 430, w: 100, h: 100 })).toEqual({ left: 212, top: 416 });
    // no room above it inside the free part: left where it was
    expect(placeCorner({ x: 0, y: 400, w: 300, h: 100 }, 88, 6, { x: 0, y: 420, w: 300, h: 80 })).toEqual({ left: 206, top: 406 });
  });

  it("moves a tip above the pointer when it would lie over the panel to avoid", () => {
    const avoid = { x: 50, y: 400, w: 300, h: 150 };
    expect(placeTip(100, 380, 200, 50, 400, 800)).toEqual({ left: 114, top: 394 });
    expect(placeTip(100, 380, 200, 50, 400, 800, 14, avoid)).toEqual({ left: 114, top: 316 });
    // not over it: as before
    expect(placeTip(100, 100, 200, 50, 400, 800, 14, avoid)).toEqual({ left: 114, top: 114 });
    // the pointer under the panel (a tap whose read-out opened over it):
    // above the panel; with no room above, below it
    expect(placeTip(100, 480, 200, 50, 400, 800, 14, avoid)).toEqual({ left: 114, top: 336 });
    const high = { x: 50, y: 30, w: 300, h: 150 };
    expect(placeTip(100, 60, 200, 50, 400, 800, 14, high)).toEqual({ left: 114, top: 194 });
  });
});

// The closing walk-through, round 2, item 5: a tap's tooltip stayed after
// a tap on the timeline.
describe("tapTipStays", () => {
  it("keeps a tap's tip for a press in the view (the next tap picks again) and drops it for any other", () => {
    expect(tapTipStays(true, true)).toBe(true);
    expect(tapTipStays(true, false)).toBe(false);
  });
  it("has no tap's tip to keep when the last was a mouse", () => {
    expect(tapTipStays(false, true)).toBe(false);
    expect(tapTipStays(false, false)).toBe(false);
  });
});
