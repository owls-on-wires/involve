import { describe, expect, it } from "vitest";
import { RULER_OFF, cordSnapPoints, SNAP_PX, addPoint, angle, complete, distance, measure, needed, rulerText, setMode, snap, type Candidate, type Snap } from "./ruler";

const at = (x: number, y: number, z: number, kind: Snap["kind"] = "frame", body: number | null = 0): Snap => ({ kind, world: [x, y, z], body, label: `p(${x},${y},${z})` });
const cand = (sx: number, sy: number, s: Snap): Candidate => ({ ...s, x: sx, y: sy });

describe("the ruler's modes and points (1.2.0)", () => {
  it("a distance takes two points, an angle three; a click after a full measure starts anew", () => {
    expect(needed("distance")).toBe(2);
    expect(needed("angle")).toBe(3);
    let r = setMode(RULER_OFF, "distance");
    r = addPoint(r, at(0, 0, 0));
    expect(complete(r)).toBe(false);
    r = addPoint(r, at(1, 0, 0));
    expect(complete(r)).toBe(true);
    r = addPoint(r, at(2, 0, 0));
    expect(r.points.map((p) => p.world[0])).toEqual([2]);
  });
  it("the same mode again puts the ruler away; another mode clears the points", () => {
    let r = addPoint(setMode(RULER_OFF, "angle"), at(0, 0, 0));
    expect(setMode(r, "angle")).toEqual(RULER_OFF);
    r = setMode(r, "distance");
    expect(r).toEqual({ mode: "distance", points: [] });
    // off, a click picks nothing
    expect(addPoint(RULER_OFF, at(0, 0, 0))).toEqual(RULER_OFF);
  });
});

describe("snap", () => {
  const frame = at(1, 2, 3);
  const cord = at(4, 5, 6, "cord", null);
  const surface = at(7, 8, 9, "surface", 2);
  it("takes the nearest frame or cord point within SNAP_PX", () => {
    expect(snap(100, 100, [cand(105, 100, frame), cand(103, 100, cord)], surface)!.world).toEqual([4, 5, 6]);
    expect(snap(100, 100, [cand(100 + SNAP_PX - 0.1, 100, frame)], surface)!.kind).toBe("frame");
  });
  it("a frame before a cord's point at the same distance", () => {
    expect(snap(100, 100, [cand(104, 100, cord), cand(96, 100, frame)], null)!.kind).toBe("frame");
  });
  it("else the surface under the pointer, else nothing", () => {
    expect(snap(100, 100, [cand(100 + SNAP_PX, 100, frame)], surface)!.kind).toBe("surface");
    expect(snap(100, 100, [cand(Number.NaN, 100, frame)], null)).toBeNull();
    expect(snap(100, 100, [], null)).toBeNull();
  });
});

describe("the measures", () => {
  it("a distance and its parts", () => {
    const d = distance([0.1, 0.2, 0.3], [0.4, 0.6, 0.3]);
    expect(d.length).toBeCloseTo(0.5, 15);
    expect(d.delta[0]).toBeCloseTo(0.3, 15);
    expect(d.delta[1]).toBeCloseTo(0.4, 15);
  });
  it("an angle at the middle point, exact near 0 and 180 deg", () => {
    expect(angle([1, 0, 0], [0, 0, 0], [0, 1, 0])).toBeCloseTo(90, 12);
    expect(angle([1, 0, 0], [0, 0, 0], [1, 1, 0])).toBeCloseTo(45, 12);
    expect(angle([1, 0, 0], [0, 0, 0], [-1, 1e-9, 0])).toBeCloseTo(180, 6);
    expect(angle([1, 0, 0], [0, 0, 0], [1, 1e-9, 0])).toBeGreaterThan(0);
    expect(angle([1, 0, 0], [1, 0, 0], [0, 1, 0])).toBeNaN();
  });
  it("measures only when its points are there", () => {
    expect(measure("distance", [[0, 0, 0]])).toBeNull();
    expect(measure("angle", [[1, 0, 0], [0, 0, 0], [0, 0, 1]])).toEqual({ kind: "angle", value: 90 });
    expect(measure("angle", [[1, 0, 0], [1, 0, 0], [0, 0, 1]])).toBeNull();
  });
  it("reads in the units given, and says what to do next", () => {
    const mm = (m: number): string => `${(m * 1000).toFixed(2)} mm`;
    const deg = (d: number): string => d.toFixed(1);
    let r = setMode(RULER_OFF, "distance");
    expect(rulerText(r, [], mm, deg).prompt).toContain("the first point");
    r = addPoint(addPoint(r, at(0, 0, 0)), at(0.003, 0.004, 0));
    const t = rulerText(r, [[0, 0, 0], [0.003, 0.004, 0]], mm, deg);
    expect(t.reading).toBe("distance 5.00 mm");
    expect(t.title).toContain("along X 3.00 mm, Y 4.00 mm, Z 0.00 mm");
    let a = setMode(RULER_OFF, "angle");
    expect(rulerText(a, [], mm, deg).prompt).toContain("first line's end");
    a = addPoint(addPoint(addPoint(a, at(1, 0, 0)), at(0, 0, 0)), at(0, 1, 0));
    expect(rulerText(a, [[1, 0, 0], [0, 0, 0], [0, 1, 0]], mm, deg).reading).toBe("angle 90.0 deg");
    expect(rulerText(RULER_OFF, [], mm, deg)).toEqual({ reading: "", title: "", prompt: "" });
  });
  it("an angle whose corner is on an end says it is undefined, not 'click a point' (1.2.0)", () => {
    const mm = (m: number): string => `${(m * 1000).toFixed(2)} mm`;
    const deg = (d: number): string => d.toFixed(1);
    // three clicks on one frame (a case found in 1.2.0): no line, no angle
    const a = addPoint(addPoint(addPoint(setMode(RULER_OFF, "angle"), at(1, 0, 0)), at(1, 0, 0)), at(1, 0, 0));
    const t = rulerText(a, [[1, 0, 0], [1, 0, 0], [1, 0, 0]], mm, deg);
    expect(t.reading).toBe("angle undefined");
    expect(t.prompt).toContain("its corner is on one of its ends");
    expect(t.prompt).not.toContain("Click a point");
    // one end on the corner alone
    const b = addPoint(addPoint(addPoint(setMode(RULER_OFF, "angle"), at(0, 0, 0)), at(0, 0, 0)), at(0, 1, 0));
    expect(rulerText(b, [[0, 0, 0], [0, 0, 0], [0, 1, 0]], mm, deg).reading).toBe("angle undefined");
  });
});

describe("a cord's points offered to snap to, a closed cord's repeated point once (1.21.0)", () => {
  // three points, x, y, z in a row as a frame gives them
  const open = [0, 0, 0, 1, 0, 0, 1, 1, 0];
  // the same cord laid closed: its polyline holds its first point again
  const closed = [...open, open[0]!, open[1]!, open[2]!];
  it("a closed cord's points each once, without the repeated last one", () => {
    const pts = cordSnapPoints(closed, true);
    expect(pts).toEqual([[0, 0, 0], [1, 0, 0], [1, 1, 0]]);
    expect(pts.filter((p) => p.join() === "0,0,0").length, "point 0 offered once").toBe(1);
  });
  it("an open cord's points all, its last kept", () => {
    expect(cordSnapPoints(open, false)).toEqual([[0, 0, 0], [1, 0, 0], [1, 1, 0]]);
    // an open cord whose ends meet is still open: both ends offered
    expect(cordSnapPoints(closed, false)).toHaveLength(closed.length / 3);
  });
  it("a closed cord of one point keeps it; no points, none", () => {
    expect(cordSnapPoints([2, 3, 4], true)).toEqual([[2, 3, 4]]);
    expect(cordSnapPoints([], true)).toEqual([]);
  });
});
