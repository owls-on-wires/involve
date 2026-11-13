import { describe, expect, it } from "vitest";
import { COLUMN_DEFAULT_PX, COLUMN_MIN_PX, NARROW_LAYOUT_PX, PLAYER_MIN_PX, activeOf, activityKey, columnWidth, isNarrow, only, placeCorner, placeTip, relayout, startPanels, startView, tapTipStays, togglePanel } from "./layout";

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
// clock; they folded to strips and opened one at a time.  Rung M.1: the
// workbench shell - one view in the side column at a time at every width,
// chosen on the activity bar, the column closed to start in a narrow window.
describe("the shell's views (U-1, U-14; M.1)", () => {
  it("is narrow under the stated width, which holds the VS Code pane", () => {
    expect(isNarrow(360)).toBe(true);
    expect(isNarrow(950)).toBe(true);
    expect(isNarrow(NARROW_LAYOUT_PX)).toBe(false);
    expect(isNarrow(1400)).toBe(false);
  });
  it("starts closed when narrow, with the view given when wide", () => {
    expect(startPanels(true, "files")).toEqual({ files: false, bodies: false, controls: false, settings: false });
    expect(startPanels(false, "bodies")).toEqual({ files: false, bodies: true, controls: false, settings: false });
    expect(startPanels(false, null)).toEqual(only(null));
  });
  it("starts on the view this browser left, else the files for a tree, else the bodies", () => {
    expect(startView(null, 9)).toBe("files");
    expect(startView(null, 1)).toBe("bodies");
    expect(startView("controls", 9)).toBe("controls");
    expect(startView("none", 9)).toBeNull();
    // anything else stored (an old or garbled value) is not trusted
    expect(startView("components", 9)).toBe("files");
    expect(startView("", 0)).toBe("bodies");
  });
  it("closes going narrow and, going wide, gives back the view shown when last wide", () => {
    // the files shown wide, through a narrow window, wide again
    const n = relayout(true, only("files"), null);
    expect(n.panels).toEqual(only(null));
    expect(n.wide).toBe("files");
    // a view opened while narrow is not what comes back
    const w = relayout(false, togglePanel(n.panels, "controls"), n.wide);
    expect(w.panels).toEqual(only("files"));
    // closed wide, closed again after the trip
    const n2 = relayout(true, only(null), "files");
    expect(n2.wide).toBeNull();
    expect(relayout(false, togglePanel(n2.panels, "files"), n2.wide).panels).toEqual(only(null));
  });
  it("shows one view at a time at every width; the active icon closes the column", () => {
    let o = startPanels(true, null);
    o = togglePanel(o, "bodies");
    expect(o).toEqual({ files: false, bodies: true, controls: false, settings: false });
    o = togglePanel(o, "controls");
    expect(o).toEqual({ files: false, bodies: false, controls: true, settings: false });
    o = togglePanel(o, "controls");
    expect(o).toEqual(only(null));
    expect(activeOf(o)).toBeNull();
    let w = startPanels(false, "files");
    w = togglePanel(w, "settings");
    expect(activeOf(w)).toBe("settings");
    expect(Object.values(w).filter((x) => x)).toHaveLength(1);
    w = togglePanel(w, "settings");
    expect(activeOf(w)).toBeNull();
  });
});

describe("the column's width and the activity bar's keys (M.1)", () => {
  it("holds the sash's width between a floor and the room the player keeps", () => {
    // the default at the standard text size and at "Larger"
    expect(columnWidth(null, 1400, 48, 1, false)).toBe(COLUMN_DEFAULT_PX);
    expect(columnWidth(null, 1400, 48, 1.3, false)).toBe(Math.round(COLUMN_DEFAULT_PX * 1.3));
    // dragged narrower than the floor, wider than the player allows
    expect(columnWidth(50, 1400, 48, 1, false)).toBe(COLUMN_MIN_PX);
    expect(columnWidth(5000, 1400, 48, 1, false)).toBe(1400 - 48 - PLAYER_MIN_PX);
    // at 1000 px the default still leaves the player its room
    expect(1000 - 48 - columnWidth(null, 1000, 48, 1, false)).toBeGreaterThanOrEqual(PLAYER_MIN_PX);
    // narrow: over the player, never wider than the window less the bar
    expect(columnWidth(null, 360, 48, 1, true)).toBe(360 - 48);
    expect(columnWidth(null, 700, 48, 1, true)).toBe(COLUMN_DEFAULT_PX);
    // a garbled stored width is the default
    expect(columnWidth(Number.NaN, 1400, 48, 1, false)).toBe(COLUMN_DEFAULT_PX);
  });
  it("moves between the icons with the arrows, round the ends, and to the ends with Home and End", () => {
    expect(activityKey("ArrowDown", 0, 4)).toBe(1);
    expect(activityKey("ArrowRight", 3, 4)).toBe(0);
    expect(activityKey("ArrowUp", 0, 4)).toBe(3);
    expect(activityKey("ArrowLeft", 2, 4)).toBe(1);
    expect(activityKey("Home", 2, 4)).toBe(0);
    expect(activityKey("End", 0, 4)).toBe(3);
    // Enter and Space are the button's; other keys are not the bar's
    expect(activityKey("Enter", 0, 4)).toBeNull();
    expect(activityKey(" ", 0, 4)).toBeNull();
    expect(activityKey("ArrowDown", 0, 0)).toBeNull();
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
