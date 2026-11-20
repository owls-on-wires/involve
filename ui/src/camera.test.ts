import * as fs from "node:fs";
import * as path from "node:path";
import * as THREE from "three";
import { describe, expect, it } from "vitest";
import { OrbitControls } from "./vendor/OrbitControls";
import {
  HAIRLINE_BELOW_PX,
  HAIRLINE_PX,
  cordRadius,
  hairlineShown,
  dolly,
  farPlane,
  homeDistance,
  largestFree,
  orbit,
  alongRayToDepth,
  orbitAbout,
  overlap,
  pan,
  pixelSize,
  viewOffset,
  zoomBounds,
  zoomStep,
  axisStep,
  grabPanDepth,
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

// U-3: a cord thinner than a pixel showed no colour. Rung F.7: the tube is
// at its true size at any distance, and a hairline carries the colour
// where the tube is under HAIRLINE_BELOW_PX on screen.
describe("cordRadius (rung F.7: the true radius at any distance)", () => {
  it("is the cord's own radius times the width factor, whatever a pixel's size", () => {
    const px = pixelSize(100, 75, 900);
    expect(px).toBeCloseTo((2 * 100 * Math.tan((75 * Math.PI) / 360)) / 900, 12);
    // the radiant-strike case (the goal's numbers): a 0.36 mm cord, 1.3 m
    // across about 900 px, was drawn 12 times too thick by the floor; it is
    // its own 0.18 mm now
    for (const r of [0.00018, 0.01, 0.5]) {
      expect(cordRadius(r, 1)).toBe(r);
      expect(cordRadius(r, 4)).toBe(4 * r);
    }
    // the radius takes no pixel: the same at every distance, so the same
    // where a pixel is a micrometre or a metre
    expect(cordRadius.length).toBe(2);
    expect(cordRadius(0, 1)).toBe(0);
    expect(cordRadius(-1, 1)).toBe(0);
    expect(cordRadius(NaN, 1)).toBe(0);
  });
});

describe("the guide's hairline sentence (rung F.7)", () => {
  it("states the threshold and the width from the constants", () => {
    const text = fs.readFileSync(path.resolve(__dirname, "..", "README.md"), "utf8").replace(/\s+/g, " ");
    expect(text).toContain(`Where a tube would be under ${HAIRLINE_BELOW_PX} px across on screen, a hairline ${HAIRLINE_PX} px wide`);
    expect(text).toContain(`wherever it is under ${HAIRLINE_BELOW_PX} px across on screen`);
  });
});

describe("hairlineShown (rung F.7)", () => {
  it("is drawn exactly while the tube is under HAIRLINE_BELOW_PX across on screen", () => {
    expect(HAIRLINE_PX).toBeLessThan(HAIRLINE_BELOW_PX);
    const r = 0.001;
    // the pixel at which the tube is exactly the threshold across
    const edge = (2 * r) / HAIRLINE_BELOW_PX;
    expect(hairlineShown(r, edge * 1.001)).toBe(true); // a pixel larger: the tube under it
    expect(hairlineShown(r, edge * 0.999)).toBe(false); // a pixel smaller: the tube over it
    expect(hairlineShown(r, edge)).toBe(false); // at the threshold, the tube alone
    // at a distance: the same cord moves from tube to hairline as the
    // camera backs off, at the distance its diameter covers 2 px
    const fov = 75;
    const H = 900;
    const dEdge = (2 * r * H) / (HAIRLINE_BELOW_PX * 2 * Math.tan((fov * Math.PI) / 360));
    expect(hairlineShown(r, pixelSize(dEdge * 0.99, fov, H))).toBe(false);
    expect(hairlineShown(r, pixelSize(dEdge * 1.01, fov, H))).toBe(true);
    // the width factor widens the tube, so the hairline goes sooner
    expect(hairlineShown(cordRadius(r, 4), pixelSize(dEdge * 1.01, fov, H))).toBe(false);
    expect(hairlineShown(cordRadius(r, 4), pixelSize(dEdge * 4.01, fov, H))).toBe(true);
    // a cord with no diameter has no tube: the hairline always
    expect(hairlineShown(0, edge)).toBe(true);
    expect(hairlineShown(0, 1e-12)).toBe(true);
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

// Rung B.3: the orbit about a pivot the user fixes.  The pivot is
// projected by three's own camera (lookAt with +y up, as OrbitControls
// leaves it, and a view offset as U-2's framing sets one) before and
// after each turn: it may not move by a pixel (the pass line); the
// rotation is exact, so the bound held is a millionth of one.
describe("the orbit about a fixed pivot (B.3)", () => {
  const W = 1000;
  const H = 800;
  const shoot = (pos: V3, target: V3, p: V3): [number, number] => {
    const cam = new THREE.PerspectiveCamera(75, W / H, 0.1, 1e4);
    cam.setViewOffset(W, H, 140, -35, W, H);
    cam.position.set(...pos);
    cam.lookAt(new THREE.Vector3(...target));
    cam.updateMatrixWorld();
    const v = new THREE.Vector3(...p).project(cam);
    return [((v.x + 1) / 2) * W, ((1 - v.y) / 2) * H];
  };
  const polar = (pos: V3, target: V3): number => Math.acos((pos[1] - target[1]) / dist(pos, target));

  it("keeps the pivot on the same pixel through a sequence of turns, to the poles and back", () => {
    let pos: V3 = [60, 45, 110];
    let target: V3 = [5, -3, 2];
    const pivot: V3 = [-22, 14, 9];
    const at0 = shoot(pos, target, pivot);
    const r0 = dist(pos, target);
    const turns: [number, number][] = [[0.3, 0], [0, 0.2], [-1.1, -0.4], [2.5, 1.3], [0, -3], [0.7, 3], [-0.05, 0.01], [Math.PI, 0]];
    let worst = 0;
    for (const [a, b] of turns) {
      const r = orbitAbout(pos, target, pivot, a, b);
      pos = r.pos;
      target = r.target;
      const at = shoot(pos, target, pivot);
      worst = Math.max(worst, Math.hypot(at[0] - at0[0], at[1] - at0[1]));
      // a rigid turn: the camera's distance to its target and to the pivot kept
      expect(dist(pos, target)).toBeCloseTo(r0, 9);
      // never over a pole (the keys' margin)
      expect(polar(pos, target)).toBeGreaterThanOrEqual(1e-3 - 1e-12);
      expect(polar(pos, target)).toBeLessThanOrEqual(Math.PI - 1e-3 + 1e-12);
    }
    expect(worst).toBeLessThan(1e-6);
  });

  it("is the keys' orbit about the target when the pivot is the target", () => {
    const pos: V3 = [10, 7, -4];
    const target: V3 = [1, 2, 3];
    for (const [across, up] of [[0.4, 0.2], [-1, -0.7], [0, 10]] as const) {
      const r = orbitAbout(pos, target, target, -across, -up);
      const k = orbit(pos, target, across, up);
      expect(dist(r.pos, k)).toBeLessThan(1e-9);
      expect(r.target).toEqual(target);
    }
  });

  it("moves the target with the camera when the pivot is elsewhere, and turns the view by the asked angle", () => {
    const pos: V3 = [0, 0, 100];
    const target: V3 = [0, 0, 0];
    const pivot: V3 = [30, 0, 0];
    const r = orbitAbout(pos, target, pivot, Math.PI / 2, 0);
    // a quarter turn about +y through (30, 0, 0): the target to (30, 0, 30)
    expect(dist(r.target, [30, 0, 30])).toBeLessThan(1e-9);
    expect(dist(r.pos, [130, 0, 30])).toBeLessThan(1e-9);
    // the pitch at the clamp: asked past the pole, stopped at the margin
    const top = orbitAbout(pos, target, pivot, 0, -10);
    expect(polar(top.pos, top.target)).toBeCloseTo(1e-3, 12);
    const a = shoot(pos, target, pivot);
    const b = shoot(top.pos, top.target, pivot);
    expect(Math.hypot(a[0] - b[0], a[1] - b[1])).toBeLessThan(1e-6);
  });
});

// rung B.3, attempt 3: a double-click on a cord fixes the pivot under the
// pointer at the cord's depth.  Held through three's own Raycaster and
// projection, perspective and orthographic, each with a view offset (U-2):
// the point is on the pixel it was asked for and at the depth asked.
describe("alongRayToDepth", () => {
  const cameras = (): THREE.Camera[] => {
    const persp = new THREE.PerspectiveCamera(40, 1.6, 0.1, 5000);
    persp.setViewOffset(1600, 1000, 120, -40, 1600, 1000);
    const ortho = new THREE.OrthographicCamera(-80, 80, 50, -50, 0.1, 5000);
    for (const c of [persp, ortho]) {
      c.position.set(140, 90, 210);
      c.lookAt(10, -5, 20);
      c.updateMatrixWorld();
      c.updateProjectionMatrix();
    }
    return [persp, ortho];
  };
  it("is the point on the pointer's pixel at the asked depth, perspective and orthographic", () => {
    const ray = new THREE.Raycaster();
    let worst = 0;
    for (const cam of cameras())
      for (const [x, y] of [[0, 0], [0.7, -0.3], [-0.95, 0.9]] as const)
        for (const depth of [5, 180, 900]) {
          const ndc = new THREE.Vector2(x, y);
          ray.setFromCamera(ndc, cam);
          const eye = new THREE.Vector3().setFromMatrixPosition(cam.matrixWorld).toArray() as V3;
          const fwd = cam.getWorldDirection(new THREE.Vector3()).toArray() as V3;
          const p = alongRayToDepth(ray.ray.origin.toArray() as V3, ray.ray.direction.toArray() as V3, eye, fwd, depth);
          expect(p).not.toBeNull();
          const v = new THREE.Vector3(...p!);
          // its depth: minus its z in the camera's frame (viewer.ts pick's)
          const z = -v.clone().applyMatrix4(cam.matrixWorldInverse).z;
          expect(Math.abs(z - depth) / depth).toBeLessThan(1e-12);
          const back = v.project(cam);
          worst = Math.max(worst, Math.abs(back.x - x), Math.abs(back.y - y));
        }
    // to a millionth of the half-width: under a thousandth of a pixel
    expect(worst).toBeLessThan(1e-6);
  });
  it("is null for a ray along the image plane", () => {
    expect(alongRayToDepth([0, 0, 0], [1, 0, 0], [0, 0, 0], [0, 0, -1], 10)).toBeNull();
  });
});

// ---- rung F.2: every zoom path keeps U-8's promise; the grab -----------------
//
// These drive Involve's copy of OrbitControls itself (src/vendor/), on a
// stand-in for the canvas: its pointer and wheel events are handed to the
// listeners it registers, as a browser would, so the patched arithmetic is
// what is held, not a copy of it.

/** The canvas as OrbitControls reads it: listeners, a size, a rectangle. */
class FakeCanvas {
  readonly style: Record<string, string> = {};
  readonly clientWidth = 800;
  readonly clientHeight = 600;
  private readonly on = new Map<string, ((e: unknown) => void)[]>();
  addEventListener(t: string, f: (e: unknown) => void): void {
    this.on.set(t, [...(this.on.get(t) ?? []), f]);
  }
  removeEventListener(t: string, f: (e: unknown) => void): void {
    this.on.set(t, (this.on.get(t) ?? []).filter((g) => g !== f));
  }
  setPointerCapture(): void {}
  releasePointerCapture(): void {}
  getBoundingClientRect(): { left: number; top: number; width: number; height: number } {
    return { left: 0, top: 0, width: this.clientWidth, height: this.clientHeight };
  }
  fire(t: string, e: Record<string, unknown>): void {
    for (const f of [...(this.on.get(t) ?? [])]) f({ preventDefault: () => {}, ctrlKey: false, metaKey: false, shiftKey: false, ...e });
  }
}

const FOV = 75; // viewer.ts's CAMERA_FOV

function rig(pos: V3, target: V3, min: number, max: number): { cam: THREE.PerspectiveCamera; ctl: OrbitControls; el: FakeCanvas } {
  const el = new FakeCanvas();
  const cam = new THREE.PerspectiveCamera(FOV, el.clientWidth / el.clientHeight, 0.01, 1e5);
  cam.position.set(...pos);
  const ctl = new OrbitControls(cam, el as unknown as HTMLElement);
  ctl.target.set(...target);
  ctl.minDistance = min;
  ctl.maxDistance = max;
  ctl.zoomToCursor = true;
  ctl.update();
  return { cam, ctl, el };
}

/** A world point's place on the stand-in canvas (pixels). */
function toPx(cam: THREE.PerspectiveCamera, p: V3): [number, number] {
  cam.updateMatrixWorld();
  const v = new THREE.Vector3(...p).project(cam);
  return [((v.x + 1) / 2) * 800, ((1 - v.y) / 2) * 600];
}

/** A wall facing the camera at z = `z`: the depth along the view (the
 *  camera looks down -z) of the wall under any pixel, null behind it, as
 *  viewer.ts's pick reads a surface. */
function wall(cam: THREE.PerspectiveCamera, z: number): () => number | null {
  return () => {
    const d = cam.position.z - z;
    return d > 0 ? d : null;
  };
}

/** The wall's point under a pixel. */
function wallPoint(cam: THREE.PerspectiveCamera, x: number, y: number, z: number): V3 {
  cam.updateMatrixWorld();
  const o = cam.position.clone();
  const dir = new THREE.Vector3((x / 800) * 2 - 1, -(y / 600) * 2 + 1, 0.5).unproject(cam).sub(o).normalize();
  const s = (z - o.z) / dir.z;
  return o.addScaledVector(dir, s).toArray() as V3;
}

const wheel = (el: FakeCanvas, x: number, y: number, deltaY: number): void => el.fire("wheel", { clientX: x, clientY: y, deltaY, deltaMode: 0 });

describe("zoomStep: every zoom path's step (rung F.2, U-8)", () => {
  it("is OrbitControls' own step within the bounds, and the keys' dolly agrees with it", () => {
    const s = zoomStep(10, 0.95, 0.5, 1000);
    expect(s.radius).toBe(10 * 0.95);
    expect(s.travel).toBe(10 - 10 * 0.95);
    expect(s.ahead).toBe(0);
    // out, clamped at the outer bound: travels to it and stops there
    expect(zoomStep(990, 1 / 0.95, 0.5, 1000)).toEqual({ radius: 1000, ahead: 0, travel: 990 - 1000 });
    expect(zoomStep(1000, 1 / 0.95, 0.5, 1000).travel).toBe(0);
    // the keys' dolly is the same step toward the target
    const r = dolly([0, 0, 0.6], [0, 0, 0], 0.5, 0.5, 1000);
    expect(r.pos[2] - r.target[2]).toBeCloseTo(0.5, 12);
    expect(0.6 - r.pos[2]).toBeCloseTo(0.6 - 0.3, 12);
  });
  it("at the inner bound travels all the zoom asked and carries the target ahead", () => {
    const s = zoomStep(0.5, 0.95, 0.5, 1000);
    expect(s.radius).toBe(0.5);
    expect(s.travel).toBeCloseTo(0.5 * 0.05, 15);
    expect(s.ahead).toBeCloseTo(0.5 * 0.05, 15);
  });
  it("over a surface closes on it by the zoom's factor, down the pointer's ray", () => {
    // the target 1 ahead, the surface 40 ahead, the ray 0.8 off the view
    const s = zoomStep(1, 0.95, 0.5, 1000, { depth: 40, cos: 0.8 });
    expect(s.travel * 0.8).toBeCloseTo(40 * 0.05, 12);
    expect(s.radius).toBe(0.95);
    // within the inner bound it goes on at min (1 - factor) a step
    expect(zoomStep(0.5, 0.95, 0.5, 1000, { depth: 0.1, cos: 1 }).travel).toBeCloseTo(0.5 * 0.05, 15);
    // zooming out ignores the grab: the outer bound is the target's
    expect(zoomStep(10, 1 / 0.95, 0.5, 1000, { depth: 40, cos: 1 })).toEqual(zoomStep(10, 1 / 0.95, 0.5, 1000));
  });
  it("the middle-drag's step: zoomStep's without a grab, the grabbed part's rate with one", () => {
    // no grab, or zooming out: exactly zoomStep's
    expect(axisStep(10, 0.95, 0.5, 1000, null)).toEqual(zoomStep(10, 0.95, 0.5, 1000));
    expect(axisStep(0.5, 0.95, 0.5, 1000, null)).toEqual(zoomStep(0.5, 0.95, 0.5, 1000));
    expect(axisStep(10, 1 / 0.95, 0.5, 1000, 40)).toEqual(zoomStep(10, 1 / 0.95, 0.5, 1000));
    expect(axisStep(10, 0.95, 0.5, 1000, Number.NaN)).toEqual(zoomStep(10, 0.95, 0.5, 1000));
    // the target 10 ahead, the part 40: the camera closes 40 (1 - 0.95),
    // the target stays (ahead 0) while the camera is outside the bound
    const s = axisStep(10, 0.95, 0.5, 1000, 40);
    expect(s.travel).toBeCloseTo(40 * 0.05, 12);
    expect(s.radius).toBeCloseTo(10 - 40 * 0.05, 12);
    expect(s.ahead).toBe(0);
    // past the bound the target is carried by what the step overshoots
    const t = axisStep(1, 0.95, 0.5, 1000, 40);
    expect(t.radius).toBe(0.5);
    expect(t.ahead).toBeCloseTo(0.5 - (1 - 40 * 0.05), 12);
    expect(t.travel).toBeCloseTo(40 * 0.05, 12);
    // a part within the bound: min (1 - factor) a step, never 0
    expect(axisStep(0.5, 0.95, 0.5, 1000, 0.1).travel).toBeCloseTo(0.5 * 0.05, 15);
  });
  it("a pan's depth is the grab's, the target's distance without one", () => {
    expect(grabPanDepth(0.5, 40)).toBe(40);
    expect(grabPanDepth(0.5, null)).toBe(0.5);
    expect(grabPanDepth(0.5, Number.NaN)).toBe(0.5);
  });
});

describe("the vendored OrbitControls never stuck at a bound (rung F.2)", () => {
  const MIN = 0.5;
  // the wheel 50 notches in, starting a few notches off the inner bound:
  // the camera moves on every notch, the distance stays on the bound
  for (const grabbed of [false, true]) {
    it(`the wheel: 50 notches in move the camera every notch${grabbed ? ", over a surface" : ""}`, () => {
      const { cam, ctl, el } = rig([0, 0, 0.7], [0, 0, 0], MIN, 1000);
      ctl.enableDamping = false;
      if (grabbed) ctl.onGrab = wall(cam, -3);
      const travel: number[] = [];
      for (let k = 0; k < 50; k++) {
        const z0 = cam.position.z;
        wheel(el, 400, 300, -100);
        travel.push(z0 - cam.position.z);
        expect(cam.position.distanceTo(ctl.target)).toBeGreaterThanOrEqual(MIN * (1 - 1e-12));
      }
      const least = Math.min(...travel);
      console.log(`F.2: the wheel at the inner bound${grabbed ? " over a wall" : ""}: least travel a notch ${least.toExponential(3)} (min x 0.05 = ${(MIN * 0.05).toExponential(3)}), the camera at z ${cam.position.z.toFixed(3)} from 0.7`);
      // every notch moves the camera forward, at least min (1 - 0.95)
      expect(least).toBeGreaterThan(MIN * 0.05 * (1 - 1e-9));
    });
  }
  it("an update with no zoom asked clamps a pose set inside the bound as the original did", () => {
    // the app's own poses (a test's focus, a framing) set the camera and
    // update: the camera goes back to the bound, the target stays
    const { cam, ctl } = rig([0, 0, 0.3], [0, 0, 0], MIN, 1000);
    expect(cam.position.z).toBeCloseTo(MIN, 12);
    expect(ctl.target.z).toBe(0);
  });
  it("the wheel out stops at the outer bound (U-8 bounds it that way)", () => {
    const { cam, ctl, el } = rig([0, 0, 900], [0, 0, 0], MIN, 1000);
    ctl.enableDamping = false;
    for (let k = 0; k < 50; k++) wheel(el, 400, 300, 100);
    expect(cam.position.distanceTo(ctl.target)).toBeCloseTo(1000, 6);
  });
  it("a pinch: 50 squeezes in move the camera every time", () => {
    const { cam, ctl, el } = rig([0, 0, 0.6], [0, 0, 0], MIN, 1000);
    ctl.enableDamping = false;
    const t = (id: number, x: number, y: number): Record<string, unknown> => ({ pointerId: id, pointerType: "touch", clientX: x, clientY: y, pageX: x, pageY: y });
    el.fire("pointerdown", t(1, 300, 300));
    el.fire("pointerdown", t(2, 500, 300));
    let least = Infinity;
    for (let k = 1; k <= 50; k++) {
      const z0 = cam.position.z;
      el.fire("pointermove", t(2, 500 + 4 * k, 300));
      least = Math.min(least, z0 - cam.position.z);
    }
    el.fire("pointerup", t(1, 300, 300));
    el.fire("pointerup", t(2, 700, 300));
    expect(cam.position.distanceTo(ctl.target)).toBeGreaterThanOrEqual(MIN * (1 - 1e-12));
    expect(least).toBeGreaterThan(0);
  });
  it("a middle-drag: dollies toward the target past the inner bound", () => {
    const { cam, ctl, el } = rig([0, 0, 0.6], [0, 0, 0], MIN, 1000);
    ctl.enableDamping = false;
    ctl.zoomToCursor = false; // viewer.ts: that drag zooms to the target
    const m = (x: number, y: number): Record<string, unknown> => ({ pointerId: 1, pointerType: "mouse", button: 1, clientX: x, clientY: y, pageX: x, pageY: y });
    el.fire("pointerdown", m(400, 300));
    let least = Infinity;
    for (let k = 1; k <= 50; k++) {
      const z0 = cam.position.z;
      // 30 px a move: 0.95^0.3 of the distance (wheel.ts reads a drag's
      // pixels as a wheel's), 50 moves 0.46: past the bound from 0.6
      el.fire("pointermove", m(400, 300 - 30 * k));
      least = Math.min(least, z0 - cam.position.z);
    }
    el.fire("pointerup", m(400, 300 - 30 * 50));
    expect(cam.position.distanceTo(ctl.target)).toBeCloseTo(MIN, 12);
    expect(least).toBeGreaterThan(0);
    // straight ahead: the camera and the target stay on the axis
    expect(Math.hypot(cam.position.x, cam.position.y, ctl.target.x, ctl.target.y)).toBeLessThan(1e-12);
  });
});

describe("the grab: the point grabbed stays under the pointer (rung F.2)", () => {
  // after a deep zoom toward the pointer the target sits 0.5 ahead of the
  // camera, and the part the pointer is on (a wall) 50 ahead
  const right = (x: number, y: number, id = 1): Record<string, unknown> => ({ pointerId: id, pointerType: "mouse", button: 2, clientX: x, clientY: y, pageX: x, pageY: y });
  const drag = (el: FakeCanvas, from: [number, number], to: [number, number], steps: number): void => {
    el.fire("pointerdown", right(...from));
    for (let k = 1; k <= steps; k++) el.fire("pointermove", right(from[0] + ((to[0] - from[0]) * k) / steps, from[1] + ((to[1] - from[1]) * k) / steps));
    el.fire("pointerup", right(...to));
  };
  for (const damping of [false, true]) {
    it(`a right-drag over a surface keeps its point under the pointer to a pixel${damping ? ", with the damping" : ""}`, () => {
      const { cam, ctl, el } = rig([0, 0, 10], [0, 0, 9.5], 0.05, 1000);
      ctl.enableDamping = damping;
      ctl.onGrab = wall(cam, -40);
      const from: [number, number] = [520, 250];
      const to: [number, number] = [740, 430];
      const P = wallPoint(cam, from[0], from[1], -40);
      const p0 = toPx(cam, P);
      expect(Math.hypot(p0[0] - from[0], p0[1] - from[1])).toBeLessThan(1e-6);
      // through the drag, a step at a time (without the damping, each step
      // lands where the pointer is)
      el.fire("pointerdown", right(...from));
      let worst = 0;
      for (let k = 1; k <= 20; k++) {
        const at: [number, number] = [from[0] + ((to[0] - from[0]) * k) / 20, from[1] + ((to[1] - from[1]) * k) / 20];
        el.fire("pointermove", right(...at));
        if (!damping) {
          const q = toPx(cam, P);
          worst = Math.max(worst, Math.hypot(q[0] - at[0], q[1] - at[1]));
        }
      }
      el.fire("pointerup", right(...to));
      for (let k = 0; k < 2000 && damping; k++) ctl.update();
      const q = toPx(cam, P);
      const off = Math.hypot(q[0] - to[0], q[1] - to[1]);
      console.log(`F.2: a ${Math.hypot(to[0] - from[0], to[1] - from[1]).toFixed(0)} px pan over a wall 100 target distances away${damping ? " (damped)" : ""}: the grabbed point ${off.toExponential(2)} px off the pointer at the end, ${worst.toExponential(2)} px at worst through it`);
      expect(off).toBeLessThan(1);
      expect(worst).toBeLessThan(1);
    });
  }
  it("with nothing under the pointer the pan is OrbitControls' own (the crawl it measured)", () => {
    const { cam, ctl, el } = rig([0, 0, 10], [0, 0, 9.5], 0.05, 1000);
    ctl.enableDamping = false;
    ctl.onGrab = () => null;
    const P = wallPoint(cam, 520, 250, -40);
    drag(el, [520, 250], [740, 430], 20);
    const q = toPx(cam, P);
    const moved = Math.hypot(q[0] - 520, q[1] - 250);
    // a point 100 times the target's distance away moves a hundredth of
    // the pointer's 284 px
    const asked = Math.hypot(220, 180);
    console.log(`F.2: the same pan without a grab moves the wall's point ${moved.toFixed(2)} px of the pointer's ${asked.toFixed(0)}`);
    expect(moved / asked).toBeCloseTo(0.5 / 50, 3);
    // and the target, as the original: a pixel is the target distance's
    // pixel, 2 r tan(fov / 2) / H
    const px = (2 * 0.5 * Math.tan((FOV * Math.PI) / 360)) / 600;
    expect(Math.hypot(ctl.target.x, ctl.target.y)).toBeCloseTo(asked * px, 9);
  });
  it("a wheel zoom over a surface keeps its point under the pointer and closes on it by the factor", () => {
    const { cam, ctl, el } = rig([0, 0, 10], [0, 0, 9.5], 0.05, 1000);
    ctl.enableDamping = false;
    ctl.onGrab = wall(cam, -40);
    const at: [number, number] = [620, 180];
    const P = wallPoint(cam, at[0], at[1], -40);
    for (let k = 0; k < 30; k++) wheel(el, at[0], at[1], -100);
    const q = toPx(cam, P);
    const depth = cam.position.z + 40;
    console.log(`F.2: 30 notches over a wall 50 ahead: its depth ${depth.toFixed(3)} (50 x 0.95^30 = ${(50 * 0.95 ** 30).toFixed(3)}), its point ${Math.hypot(q[0] - at[0], q[1] - at[1]).toExponential(2)} px off the pointer`);
    expect(Math.hypot(q[0] - at[0], q[1] - at[1])).toBeLessThan(1e-6);
    expect(depth).toBeCloseTo(50 * 0.95 ** 30, 6);
    // the target's distance as the wheel always took it: x0.95 a notch
    expect(cam.position.distanceTo(ctl.target)).toBeCloseTo(0.5 * 0.95 ** 30 > 0.05 ? 0.5 * 0.95 ** 30 : 0.05, 9);
  });
});

describe("the middle-drag over a surface (rung F.2, attempt 3)", () => {
  const mid = (x: number, y: number): Record<string, unknown> => ({ pointerId: 1, pointerType: "mouse", button: 1, clientX: x, clientY: y, pageX: x, pageY: y });
  // 30 px up a move: dollyIn by 0.95^0.3 (wheel.ts reads a drag's pixels
  // as a wheel's), the factor each move asks of the distance
  const F = 0.95 ** 0.3;
  it("closes on the part under the pointer at its rate, straight ahead, the target kept until the bound", () => {
    // after cursor zooms: the target 5 ahead, the wall 50 ahead
    const { cam, ctl, el } = rig([0, 0, 10], [0, 0, 5], 0.05, 1000);
    ctl.enableDamping = false;
    ctl.zoomToCursor = false; // viewer.ts: that drag zooms to the target
    ctl.onGrab = wall(cam, -40);
    el.fire("pointerdown", mid(620, 180));
    const t0 = ctl.target.clone();
    let moves = 0;
    for (let k = 1; k <= 4; k++) {
      el.fire("pointermove", mid(620, 180 - 30 * k));
      moves = k;
      // the camera stays outside the bound for these four (50 (1 - F^4)
      // under 5 - 0.05): the target has not moved, the camera on the axis
      expect(ctl.target.distanceTo(t0)).toBeLessThan(1e-12);
    }
    const depth = cam.position.z + 40;
    console.log(`F.2: a middle-drag of ${moves} moves over a wall 50 ahead: its depth ${depth.toFixed(4)} (50 x ${F.toFixed(4)}^${moves} = ${(50 * F ** moves).toFixed(4)}); without the grab the camera would have closed ${(5 * (1 - F ** moves)).toFixed(4)}`);
    expect(Math.abs(depth / (50 * F ** moves) - 1)).toBeLessThan(1e-9);
    expect(Math.hypot(cam.position.x, cam.position.y)).toBeLessThan(1e-12);
    // on: past the inner bound the target is carried, the camera never stops
    let least = Infinity;
    for (let k = 5; k <= 50; k++) {
      const z0 = cam.position.z;
      el.fire("pointermove", mid(620, 180 - 30 * k));
      least = Math.min(least, z0 - cam.position.z);
      expect(cam.position.distanceTo(ctl.target)).toBeGreaterThanOrEqual(0.05 * (1 - 1e-12));
    }
    el.fire("pointerup", mid(620, 180 - 30 * 50));
    expect(least).toBeGreaterThan(0.05 * (1 - F) * (1 - 1e-9));
    expect(Math.hypot(cam.position.x, cam.position.y, ctl.target.x, ctl.target.y)).toBeLessThan(1e-12);
  });
  it("with nothing under the pointer it is the target's dolly, as before", () => {
    const run = (grab: (() => number | null) | null): [number, number] => {
      const { cam, ctl, el } = rig([0, 0, 10], [0, 0, 9.5], 0.05, 1000);
      ctl.enableDamping = false;
      ctl.zoomToCursor = false;
      ctl.onGrab = grab;
      el.fire("pointerdown", mid(620, 180));
      for (let k = 1; k <= 4; k++) el.fire("pointermove", mid(620, 180 - 30 * k));
      el.fire("pointerup", mid(620, 180 - 120));
      return [cam.position.z, ctl.target.z];
    };
    const none = run(null);
    expect(run(() => null)).toEqual(none);
    // the original's arithmetic: the distance 0.5 F^4, the target kept
    expect(none[0] - none[1]).toBeCloseTo(0.5 * F ** 4, 12);
    expect(none[1]).toBe(9.5);
  });
});
