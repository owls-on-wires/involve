import { describe, expect, it } from "vitest";
import {
  MIN_CORD_PX,
  cordRadius,
  dolly,
  farPlane,
  homeDistance,
  largestFree,
  orbit,
  overlap,
  pan,
  pixelSize,
  viewOffset,
  zoomBounds,
  type Rect,
  type V3,
} from "./camera";

const dist = (a: V3, b: V3): number => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);

// U-2: the home view centred the model behind the panels.
describe("largestFree and viewOffset (U-2)", () => {
  // the wide layout at 1400 x 900: files 10..290, bodies 300..550 (to 330
  // down), controls 1120..1390 (to 600 down), timeline 10..1390 from 810
  const panels: Rect[] = [
    { x: 10, y: 10, w: 280, h: 794 },
    { x: 300, y: 10, w: 250, h: 330 },
    { x: 1120, y: 10, w: 270, h: 590 },
    { x: 10, y: 810, w: 1380, h: 80 },
  ];
  it("finds the free part that holds the largest circle", () => {
    const f = largestFree(1400, 900, panels);
    for (const p of panels) expect(overlap(p, f)).toBe(0);
    // between the bodies and the controls, down to the timeline: 570 px
    // across holds a larger circle than the 830 x 470 under the bodies
    expect(f).toEqual({ x: 550, y: 0, w: 570, h: 810 });
  });
  it("gives the whole view when nothing covers it, and when everything does", () => {
    expect(largestFree(800, 600, [])).toEqual({ x: 0, y: 0, w: 800, h: 600 });
    expect(largestFree(800, 600, [{ x: -5, y: -5, w: 900, h: 700 }])).toEqual({ x: 0, y: 0, w: 800, h: 600 });
  });
  it("moves the picture's centre to the free part's, in whole pixels", () => {
    const o = viewOffset(1400, 900, { x: 290, y: 340, w: 830, h: 470 });
    expect(o).toEqual({ x: 700 - 705, y: 450 - 575 });
    expect(viewOffset(1400, 900, { x: 0, y: 0, w: 1400, h: 900 })).toEqual({ x: 0, y: 0 });
  });
  it("fits a sphere into the free part's shorter way", () => {
    const fov = 75;
    const H = 900;
    const free = { x: 0, y: 0, w: 1400, h: 450 };
    const d = homeDistance(50, fov, H, free, 1);
    // the sphere's angular radius is the half-height the free part spans
    const half = Math.atan((Math.tan((fov * Math.PI) / 360) * 450) / H);
    expect(Math.asin(50 / d)).toBeCloseTo(half, 12);
    // a narrower free part puts the camera further away
    expect(homeDistance(50, fov, H, { x: 0, y: 0, w: 300, h: 900 }, 1)).toBeGreaterThan(d);
  });
});

// U-8: the zoom had no bounds.
describe("zoomBounds and dolly (U-8)", () => {
  it("bounds the distance by the model's size, the far plane past the outer bound", () => {
    const b = zoomBounds(100, 120);
    expect(b.min).toBeCloseTo(0.5, 12);
    expect(b.max).toBe(2400);
    expect(farPlane(b.max, 87, 100)).toBeGreaterThan(b.max + 100);
  });
  it("stops zooming out at the outer bound", () => {
    const r = dolly([0, 0, 2000], [0, 0, 0], 10, 0.1, 2400);
    expect(dist(r.pos, r.target)).toBeCloseTo(2400, 9);
  });
  it("carries the target forward at the inner bound instead of stopping", () => {
    let pos: V3 = [0, 0, 1];
    let target: V3 = [0, 0, 0];
    for (let k = 0; k < 40; k++) ({ pos, target } = dolly(pos, target, 0.8, 0.1, 2400));
    expect(dist(pos, target)).toBeCloseTo(0.1, 9);
    // it went on forward, along the view (-z), past the old target
    expect(pos[2]).toBeLessThan(0);
    expect(target[2]).toBeLessThan(pos[2]);
    expect(Math.abs(pos[0]) + Math.abs(pos[1])).toBeLessThan(1e-12);
  });
  it("moves the camera forward by what the zoom asked, across the bound", () => {
    const r = dolly([0, 0, 0.12], [0, 0, 0], 0.5, 0.1, 2400);
    expect(r.pos[2]).toBeCloseTo(0.06, 12);
    expect(dist(r.pos, r.target)).toBeCloseTo(0.1, 12);
  });
});

// U-4: the camera from the keyboard.
describe("orbit and pan (U-4)", () => {
  it("turns about the target at the same distance", () => {
    const t: V3 = [1, 2, 3];
    const p: V3 = [1, 2, 13];
    const q = orbit(p, t, Math.PI / 2, 0);
    expect(dist(q, t)).toBeCloseTo(10, 9);
    expect(q[1]).toBeCloseTo(2, 9);
    expect(Math.abs(q[0] - 1)).toBeCloseTo(10, 9);
    const up = orbit(p, t, 0, 0.3);
    expect(up[1]).toBeGreaterThan(2);
    // never over the pole
    const top = orbit(p, t, 0, 10);
    expect(dist(top, t)).toBeCloseTo(10, 9);
    expect(top[1] - 2).toBeLessThan(10);
  });
  it("pans camera and target together", () => {
    const r = pan([0, 0, 10], [0, 0, 0], [1, 0, 0], [0, 1, 0], 0.1, -0.2);
    expect(r.target).toEqual([1, -2, 0]);
    expect(r.pos).toEqual([1, -2, 10]);
  });
});

// U-3: a cord thinner than a pixel showed no colour.
describe("cordRadius (U-3)", () => {
  it("is never under MIN_CORD_PX pixels across, and true size close up", () => {
    const px = pixelSize(100, 75, 900);
    expect(px).toBeCloseTo((2 * 100 * Math.tan((75 * Math.PI) / 360)) / 900, 12);
    const far = cordRadius(0.01, px, 1);
    expect((2 * far) / px).toBeCloseTo(MIN_CORD_PX, 9);
    const near = cordRadius(0.5, pixelSize(1, 75, 900), 1);
    expect(near).toBe(0.5);
    expect(cordRadius(0.01, px, 4)).toBeCloseTo(4 * far, 12);
    expect(cordRadius(0, px, 1)).toBe(0);
  });
});

import { VIEW_POLE_TILT, standardOffset, triad, triadMarks } from "./camera";

describe("standardOffset (F-4)", () => {
  const up: V3 = [0, 0, 1];
  it("puts the camera on the axis's + side, looking along -X, -Y", () => {
    expect(standardOffset(0, up)).toEqual([1, 0, 0]);
    expect(standardOffset(1, up)).toEqual([0, 1, 0]);
  });
  it("tilts the view along gravity off its pole so the world's +Y is up on the screen", () => {
    const o = standardOffset(2, up);
    expect(Math.hypot(...o)).toBeCloseTo(1, 12);
    // on the +Z side, a little toward -Y: looking down, +Y at the screen's top
    expect(o[2]).toBeCloseTo(Math.cos(VIEW_POLE_TILT), 12);
    expect(o[1]).toBeCloseTo(-Math.sin(VIEW_POLE_TILT), 12);
    expect(o[0]).toBe(0);
    // gravity on -y: the -Y view is the one along it, +X up on the screen
    const p = standardOffset(1, [0, 1, 0]);
    expect(p[0]).toBeCloseTo(-Math.sin(VIEW_POLE_TILT), 12);
    expect(standardOffset(2, [0, 1, 0])).toEqual([0, 0, 1]);
  });
});

describe("triad (F-5)", () => {
  // the camera looking along -Y from +Y with z up: x to the screen's left
  // (the camera's right is -x), z up, y toward the viewer
  const rot = [-1, 0, 0, 0, 0, 1, 0, 1, 0];
  it("projects the world's axes as the camera sees them, back to front", () => {
    const t = triad(rot, [0, 0, -9.81]);
    expect(t.axes.map((a) => a.name)).toEqual(["X", "Z", "Y"]);
    const by = Object.fromEntries(t.axes.map((a) => [a.name, a]));
    expect([by.X!.x, by.X!.y, by.X!.z]).toEqual([-1, -0, 0]);
    expect([by.Z!.x, by.Z!.y]).toEqual([0, -1]); // up on the screen is -y in pixels
    expect(by.Y!.z).toBe(1);
    expect([t.gravity!.x, t.gravity!.y]).toEqual([0, 1]); // down the screen
    expect(triad(rot, [0, 0, 0]).gravity).toBeNull();
  });
  it("marks an arrow at or away from the viewer and sets its label aside", () => {
    const m = triadMarks(triad(rot, [0, 9.81, 0]), 28);
    const y = m.find((x) => x.name === "Y")!;
    expect(y.toward).toBe(true);
    expect([y.lx, y.ly]).toEqual([-12, 12]);
    const g = m.find((x) => x.name === "g")!;
    expect(g.toward).toBe(true);
    expect([g.lx, g.ly]).toEqual([12, 12]);
    const x = m.find((q) => q.name === "X")!;
    expect(x.toward).toBeNull();
    expect(x.x).toBeCloseTo(-28, 12);
    expect(x.lx).toBeCloseTo(-28 * 1.3, 12);
  });
});
