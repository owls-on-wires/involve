// Rung M.2's smaller pieces, each pure: Escape's order (keys.ts), Settings'
// Up warning (settings.ts), a drum with cord on it picked (pick.ts), the
// markers' least size and the orthographic picture (camera.ts), the
// view kept across a reload (viewmemory.ts).
import { describe, expect, it } from "vitest";
import { MIN_MARKER_PX, markerScale, orthoHalfHeight, pixelAt, pixelSize } from "./camera";
import { ZOOM_STEP, cameraKey, escapeAction } from "./keys";
import { clickChooses, pickWinner } from "./pick";
import { upWarning } from "./settings";
import { MEMORY_MAX_CHARS, MEMORY_NAMES, readMemory, restores, writeMemory, type ViewMemory } from "./viewmemory";

describe("escapeAction (M.2: Escape clears the selection)", () => {
  const s = { inColumn: false, columnOpen: false, rulerOn: false, rulerPoints: 0, selected: false };
  it("lets the chosen body go before it closes the column", () => {
    expect(escapeAction({ ...s, selected: true, columnOpen: true })).toBe("selection");
    expect(escapeAction({ ...s, columnOpen: true })).toBe("column");
    expect(escapeAction(s)).toBeNull();
  });
  it("inside the column it closes the column, as M.1's did", () => {
    expect(escapeAction({ ...s, inColumn: true, columnOpen: true, selected: true, rulerOn: true, rulerPoints: 1 })).toBe("column");
  });
  it("a measure's points first, then the ruler, then the body", () => {
    expect(escapeAction({ ...s, rulerOn: true, rulerPoints: 2, selected: true })).toBe("rulerPoints");
    expect(escapeAction({ ...s, rulerOn: true, selected: true })).toBe("rulerOff");
  });
});

describe("the + key: a fixed fraction a press (M.2, walk 6)", () => {
  it("is the distance times ZOOM_STEP, a tenth closer, - its inverse", () => {
    expect(ZOOM_STEP).toBe(0.9);
    expect(cameraKey("+", true)).toEqual({ kind: "zoom", factor: ZOOM_STEP });
    expect(cameraKey("=", false)).toEqual({ kind: "zoom", factor: ZOOM_STEP });
    expect(cameraKey("-", false)).toEqual({ kind: "zoom", factor: 1 / ZOOM_STEP });
  });
});

describe("upWarning (M.2, walk 6: +Y up on a Z-up scene)", () => {
  it("says so beside a world axis that is not gravity's", () => {
    const w = upWarning("y", [0, 0, -9.81]);
    expect(w).toContain("along -Z");
    expect(w).toContain("not along Y");
    expect(upWarning("x", [0, -9.81, 0])).toContain("along -Y");
  });
  it("nothing when Up follows gravity or is its axis either way, or there is no gravity", () => {
    expect(upWarning("gravity", [0, 0, -9.81])).toBeNull();
    expect(upWarning("z", [0, 0, -9.81])).toBeNull();
    expect(upWarning("z", [0, 0, 9.81])).toBeNull();
    expect(upWarning("y", [0, 0, 0])).toBeNull();
    expect(upWarning("y", null)).toBeNull();
    expect(upWarning("y", [Number.NaN, 0, 0])).toBeNull();
  });
  it("names gravity between axes as a direction", () => {
    expect(upWarning("z", [0, -1, -1])).toContain("(0, -0.707, -0.707)");
  });
});

describe("a drum with cord on it (M.2, rounds 1 and 3)", () => {
  const drum = { body: 3, depth: 50 };
  const turn = (offPx: number, radiusPx = 1.5) => ({ depth: 49.6, radius: 0.2, ends: [] as number[], drum: 3, offPx, radiusPx });
  it("the drum's own surface off the turn as drawn is the drum's", () => {
    expect(pickWinner(turn(4), drum)).toBe("body");
    expect(pickWinner(turn(1.6), drum)).toBe("body");
  });
  it("on the turn as drawn, the turn (its hover names its place)", () => {
    expect(pickWinner(turn(1.4), drum)).toBe("cord");
    expect(pickWinner(turn(0), drum)).toBe("cord");
    // another body under the pointer, behind the turn: the turn, as any
    // cord over a part
    expect(pickWinner(turn(4), { body: 1, depth: 60 })).toBe("cord");
    // rung L.1: another body in front of the turn hides it, and is what
    // the pointer is on (1.7.1 gave the turn the pointer here: a body at
    // depth 10 in front of it, and the test said "cord")
    expect(pickWinner(turn(4), { body: 1, depth: 10 })).toBe("body");
    expect(pickWinner(turn(4), null)).toBe("cord");
  });
  it("a click on a turn wound on a drum chooses the drum; on another cord nothing", () => {
    expect(clickChooses("cord", turn(0), null)).toBe(3);
    expect(clickChooses("body", turn(4), drum)).toBe(3);
    expect(clickChooses("cord", { depth: 1, radius: 0.1, ends: [] }, null)).toBeNull();
    expect(clickChooses(null, null, null)).toBeNull();
    // round 4's markers unchanged: the buried end is the body's
    expect(pickWinner({ depth: 160, radius: 0.5, ends: [2] }, { body: 2, depth: 155 })).toBe("body");
    expect(pickWinner({ depth: 160, radius: 0.5, ends: [2] }, { body: 2, depth: 159.6 })).toBe("cord");
  });
});

describe("the markers' least size and the orthographic picture (M.2)", () => {
  it("a marker is drawn at least MIN_MARKER_PX in radius, else its true size", () => {
    expect(MIN_MARKER_PX).toBe(4);
    // round 4's faults markers: 0.3 display units where a pixel is 0.15
    expect(markerScale(0.3, 0.15) * 0.3).toBeCloseTo(MIN_MARKER_PX * 0.15, 12);
    expect(markerScale(1, 0.1)).toBe(1);
    expect(markerScale(0, 0.1)).toBe(1);
    expect(markerScale(1, Number.NaN)).toBe(1);
  });
  it("the orthographic picture is the perspective one's at the target, the same size at any depth", () => {
    const H = 800;
    const d = 120;
    const half = orthoHalfHeight(d, 75);
    expect(pixelAt(d, 75, H, { half })).toBeCloseTo(pixelSize(d, 75, H), 12);
    expect(pixelAt(3 * d, 75, H, { half })).toBe(pixelAt(d, 75, H, { half }));
    expect(pixelAt(3 * d, 75, H, null)).toBeCloseTo(3 * pixelSize(d, 75, H), 12);
  });
});

describe("the view kept across a reload (M.2, U-7's deferral)", () => {
  const m: ViewMemory = { run: "0/a/run.isim", hiddenBodies: ["Frame"], hiddenCables: [], camera: { position: [0.1, 0.2, 0.3], target: [0, 0, 0.05] }, orthographic: true };
  it("reads back what it wrote, for its run only", () => {
    expect(readMemory(writeMemory(m), m.run)).toEqual(m);
    expect(readMemory(writeMemory(m), "0/b/run.isim")).toBeNull();
    expect(readMemory(writeMemory({ ...m, camera: null }), m.run)!.camera).toBeNull();
  });
  it("anything else is no memory, never an error", () => {
    for (const raw of [null, "", "{", "[]", "42", "null", JSON.stringify({ ...m, hiddenBodies: [1] }), JSON.stringify({ ...m, orthographic: "yes" }),
      JSON.stringify({ ...m, camera: { position: [0, 0, "x"], target: [0, 0, 0] } }), JSON.stringify({ ...m, camera: { position: [0, 0, 0], target: [0, 0, 0] } }),
      JSON.stringify({ ...m, camera: { position: [0, 0, 1e400], target: [0, 0, 0] } }), JSON.stringify({ ...m, hiddenBodies: new Array(MEMORY_NAMES + 1).fill("a") }),
      JSON.stringify({ ...m, hiddenCables: "x".repeat(MEMORY_MAX_CHARS) })])
      expect(readMemory(raw, m.run), String(raw).slice(0, 40)).toBeNull();
  });
  it("a reload of the same run takes it; a new tab, a link, another run does not", () => {
    expect(restores("reload", m.run, m.run)).toBe(true);
    expect(restores("navigate", m.run, m.run)).toBe(false);
    expect(restores("back_forward", m.run, m.run)).toBe(false);
    expect(restores("reload", "0/b", m.run)).toBe(false);
    expect(restores("reload", null, m.run)).toBe(false);
  });
});
